use super::*;
use anyhow::{Context, Result, ensure};
use std::io::Write;
#[cfg(unix)]
use std::os::fd::FromRawFd;
use std::path::PathBuf;

// The bundled runner scans for this marker. Never embed the bare prefix.
#[used]
static WORKER_MARKER: &[u8] =
    concat!("SNEK_WORKER_", "DIGEST=", env!("SNEK_WORKER_DIGEST")).as_bytes();

pub(super) fn digest() -> Result<Digest> {
    let hex = std::hint::black_box(WORKER_MARKER)
        .strip_prefix(b"SNEK_WORKER_")
        .and_then(|rest| rest.strip_prefix(b"DIGEST="))
        .context("invalid worker digest marker")?;
    std::str::from_utf8(hex)?
        .parse()
        .context("invalid worker digest")
}

pub(crate) fn dispatch() -> Option<std::process::ExitCode> {
    use std::process::ExitCode;
    if std::env::args_os().nth(1)? != "__step" {
        return None;
    }
    Some(match main() {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("error: snek worker: {error:#}");
            ExitCode::from(2)
        }
    })
}

/// The native runner is a process group leader. process.c passes the step
/// over stdin so only the worker's fixed name appears in the argument list.
fn main() -> Result<u8> {
    use std::io::Read;
    #[cfg(target_os = "linux")]
    // SAFETY: getpgrp has no arguments or preconditions. If our parent
    // already died, the inherited group still identifies it.
    process::follow(unsafe { libc::getpgrp() } as u32)?;
    process::inherit_process_group()?;
    let mut request = String::new();
    std::io::stdin().read_to_string(&mut request)?;
    let mut args = request
        .strip_suffix('\0')
        .context("truncated step")?
        .split('\0')
        .map(String::from);
    let stdlib = PathBuf::from(args.next().context("missing stdlib")?);
    let checkout = PathBuf::from(args.next().context("missing checkout")?);
    let commit = args.next().context("missing commit")?;
    let image = match args.next().context("missing image")?.as_str() {
        "-" => None,
        it => Some(it.to_owned()),
    };
    let has_checkout = args.next().context("missing checkout flag")? == "1";
    let kept = match args.next().context("missing kept")?.as_str() {
        "" | "-" => None,
        it => Some(it.to_owned()),
    };
    let before = match args.next().context("missing trial cache")?.as_str() {
        "" | "-" => None,
        it => Some(PathBuf::from(it)),
    };
    let output_count: usize = args.next().context("missing output count")?.parse()?;
    let outputs = (0..output_count)
        .map(|_| args.next().context("missing output"))
        .collect::<Result<Vec<_>>>()?;
    let input_count: usize = args.next().context("missing input count")?.parse()?;
    let mut files = Vec::with_capacity(input_count);
    for _ in 0..input_count {
        let from = PathBuf::from(args.next().context("missing input source")?);
        let name = args.next().context("missing input name")?;
        files.push((name, from));
    }
    ensure!(
        args.next().as_deref() == Some("--"),
        "missing step command separator"
    );
    let command = args.collect::<Vec<_>>();
    let work_root = stdlib
        .ancestors()
        .nth(3)
        .context("missing toolchain cache")?
        .join("work");
    let sealed = Sealed {
        stdlib,
        checkout,
        commit,
        work_root,
        worker: digest()?,
        image_tools: Digest::of(&[]),
        source: source()?,
    };
    #[cfg(unix)]
    let cores = if command.first().is_some_and(|op| op == "answers") {
        // The parent supplied descriptor 5 for the worker protocol. Mark and
        // close that original descriptor after duplicating it so it cannot
        // leak into Rattle or an interpreted child.
        // SAFETY: descriptor 5 is supplied by process.c for this worker.
        if unsafe { libc::fcntl(5, libc::F_SETFD, libc::FD_CLOEXEC) } < 0 {
            return Err(io::Error::last_os_error().into());
        }
        // SAFETY: duplicate the slot descriptor supplied by process.c, take ownership
        // only of the new descriptor and never lend it to subprocesses.
        let fd = unsafe { libc::fcntl(5, libc::F_DUPFD_CLOEXEC, 0) };
        if fd < 0 {
            return Err(io::Error::last_os_error().into());
        }
        // SAFETY: fcntl returned a new owned file descriptor above.
        let file = unsafe { File::from_raw_fd(fd) };
        // SAFETY: fd 5 was supplied for this worker and is now owned by `file`.
        unsafe { libc::close(5) };
        Some(file)
    } else {
        None
    };
    #[cfg(not(unix))]
    let cores = None;
    let work = sealed.stage(
        files
            .iter()
            .map(|(name, path)| (name.as_str(), path.clone()))
            .collect(),
        image.as_deref(),
        has_checkout,
    )?;
    let done = work.run(
        &command,
        &outputs,
        kept.as_deref(),
        before.as_deref(),
        image.as_deref(),
        cores.as_ref(),
    )?;
    eprint!("{}", done.text);
    let mut stdout = std::io::BufWriter::new(std::io::stdout().lock());
    writeln!(stdout, "status {}", done.status)?;
    if let Some(archive) = done.kept {
        let name = kept.as_deref().context("kept name missing")?;
        send(&mut stdout, archive.reopen()?, name)?;
    }
    if done.status == 0 {
        for name in &outputs {
            send(&mut stdout, work.output(name)?, name)?;
        }
    }
    writeln!(stdout, "end")?;
    stdout.flush()?;
    Ok(0)
}

fn send(out: &mut impl Write, mut file: File, name: &str) -> Result<()> {
    writeln!(out, "{} {name}", file.metadata()?.len())?;
    io::copy(&mut file, out)?;
    Ok(())
}
