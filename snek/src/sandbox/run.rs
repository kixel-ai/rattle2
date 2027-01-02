//! Direct helper operations that the plan can request.
use super::*;
pub(super) fn entry(
    work: &Work<'_>,
    args: &[String],
    outputs: &[String],
    hosted: bool,
    text: &mut String,
) -> Result<u8> {
    let ([name, path, bodies @ ..], [_]) = (args, outputs) else {
        bail!("invalid entry command")
    };
    let result = process::output(
        work.executable("proofs/join")?
            .args(["tmp/whole", name])
            .args(bodies),
    )?;
    if !result.status.success() {
        return finish(result, text);
    }
    let mut roots = vec!["program".to_owned(), "tmp/whole".to_owned(), path.clone()];
    if hosted {
        roots.push("os::thread_local::destroy_all".to_owned());
    }
    mirtext(work, &roots, outputs, text)
}

pub(super) fn mirtext(
    work: &Work<'_>,
    args: &[String],
    outputs: &[String],
    text: &mut String,
) -> Result<u8> {
    let [file] = outputs else {
        bail!("invalid mirtext output")
    };
    let result = process::output(work.executable("proofs/mirtext")?.args(args))?;
    if !result.status.success() {
        return finish(result, text);
    }
    fs::write(work.path(destination(file)?), result.stdout)?;
    Ok(0)
}
pub(super) fn axioms(work: &Work<'_>, args: &[String], text: &mut String) -> Result<u8> {
    let (committed, listed) = match args {
        [committed, list] => (committed, fs::read_to_string(work.path(relative(list)?))?),
        [committed] => (committed, String::new()),
        _ => bail!("invalid axioms command"),
    };
    let path = work.path(relative(committed)?);
    let present = path.try_exists()?;
    let expected = if present {
        fs::read_to_string(path)?
            .split_inclusive('\n')
            .filter(|s| !s.starts_with("    // Why: "))
            .collect::<String>()
    } else {
        String::new()
    };
    if !present {
        text.push_str(&format!(
            "error: the committed axiom list {committed} is missing\n"
        ));
    }
    if listed == expected {
        return Ok(u8::from(!present));
    }
    text.push_str(&format!("error: the verdict rests on other axioms than this file has. Read each that is new, say why it holds, and test it\n --> {committed}:1:1\n"));
    let expected: std::collections::BTreeSet<_> = expected.lines().collect();
    let listed_lines: std::collections::BTreeSet<_> = listed.lines().collect();
    for line in listed_lines.difference(&expected) {
        text.push_str(&format!("> {line}\n"));
    }
    for line in expected.difference(&listed_lines) {
        text.push_str(&format!("< {line}\n"));
    }
    Ok(1)
}
/// The pinned harness accepts the last panic at a line boundary, otherwise
/// the first embedded panic. Compare whole bytes, including non-UTF-8 stderr.
pub(super) fn panic_matches(errors: &[u8], wanted: &str) -> bool {
    let errors = errors.strip_suffix(b"\n").unwrap_or(errors);
    let mut first = None;
    let mut last_line = None;
    for (i, _) in errors
        .windows(8)
        .enumerate()
        .filter(|(_, s)| *s == b"panicked")
    {
        let Some(tail) = errors.get(i..) else {
            continue;
        };
        let message = tail.strip_prefix(b"panicked: ").or_else(|| {
            let location = tail.strip_prefix(b"panicked at ")?;
            let end = location.iter().position(|b| *b == b'\n')?;
            location
                .get(..end)?
                .ends_with(b":")
                .then(|| location.get(end.saturating_add(1)..))
                .flatten()
        });
        if let Some(message) = message {
            first.get_or_insert(message);
            if i == 0 || errors.get(i.saturating_sub(1)) == Some(&b'\n') {
                last_line = Some(message);
            }
        }
    }
    let Some(message) = last_line.or(first) else {
        return false;
    };
    if wanted.is_empty() {
        return true;
    }
    let Ok(bytes) = (0..wanted.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(wanted.get(i..i.saturating_add(2)).unwrap_or(""), 16))
        .collect::<Result<Vec<_>, _>>()
    else {
        return false;
    };
    message.windows(bytes.len()).any(|part| part == bytes)
}

pub(super) fn tests(
    work: &Work<'_>,
    args: &[String],
    outputs: &[String],
    hosted: bool,
    text: &mut String,
) -> Result<u8> {
    let ([exe, list], [report]) = (args, outputs) else {
        bail!("invalid test command")
    };
    // Rattle traps with SIGILL on x86. mir2llvm_abort calls abort() (SIGABRT).
    let panic_status = if hosted { 134 } else { 132 };
    let tests = fs::read_to_string(work.path(relative(list)?))?;
    let (mut passed, mut failed) = (0u64, 0u64);
    let mut report_text = String::new();
    if tests.trim().is_empty() {
        text.push_str("there are no tests\n");
        return Ok(1);
    }
    for line in tests.lines() {
        let mut words = line.split_whitespace();
        let id = words.next().context("missing test id")?;
        let name = words.next().context("missing test name")?;
        let expected = words.next().unwrap_or_default();
        if expected == "ignored" {
            report_text.push_str(&format!("ignored {name}\n"));
            continue;
        }
        let result = process::test_output(work.executable(exe)?.arg(id))?;
        let status = code(&result);
        text.push_str(&String::from_utf8_lossy(&result.stderr));
        let ok = match (expected, status) {
            ("", 50) => true,
            ("panics", code) if code == panic_status => {
                let wanted = words.next().unwrap_or_default();
                panic_matches(&result.stderr, wanted)
            }
            _ => false,
        };
        if ok {
            passed = passed.checked_add(1).context("too many passed tests")?;
            report_text.push_str(&format!("ok      {name}\n"));
        } else {
            failed = failed.checked_add(1).context("too many failed tests")?;
            report_text.push_str(&format!("FAILED  {name}: status {status}\n"));
        }
    }
    report_text.push_str(&format!("{passed} passed, {failed} failed\n"));
    text.push_str(&report_text);
    fs::write(work.path(destination(report)?), report_text)?;
    Ok(u8::from(failed > 0 || passed == 0))
}

#[cfg(unix)]
fn time(work: &Work<'_>, program: usize, entry: usize, passes: u64) -> Result<(u128, u128)> {
    use std::time::Instant;
    let mut cmd = work.executable(&format!("programs/{program}"))?;
    cmd.args([
        format!("cases/{entry}.txt"),
        entry.to_string(),
        passes.to_string(),
    ])
    .stdout(File::create(work.path("tmp/total"))?);
    let start = Instant::now();
    let (child, mut group) = process::spawn(&mut cmd)?;
    let mut status = 0;
    let mut used = std::mem::MaybeUninit::uninit();
    let pid = i32::try_from(child.id())?;
    loop {
        // SAFETY: wait only for our child and pass valid output pointers.
        if unsafe { libc::wait4(pid, &mut status, 0, used.as_mut_ptr()) } == pid {
            break;
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error.into());
        }
    }
    // wait4 reaped it, so its PID may already be another process.
    group.reaped();
    let elapsed = start.elapsed().as_nanos();
    ensure!(
        status == 0,
        "program {program} failed on entry {entry}: {status}"
    );
    // SAFETY: wait4 returned the requested PID and filled the usage record.
    let used = unsafe { used.assume_init() };
    let ns = |t: libc::timeval| {
        (t.tv_sec as u128)
            .saturating_mul(1_000_000_000)
            .saturating_add((t.tv_usec as u128).saturating_mul(1000))
    };
    Ok((ns(used.ru_utime).saturating_add(ns(used.ru_stime)), elapsed))
}

#[cfg(unix)]
pub(super) fn measure(work: &Work<'_>, op: &str, args: &[String], _: &mut String) -> Result<u8> {
    let [first, entries, lacked @ ..] = args else {
        bail!("invalid measurement")
    };
    let mut file = File::create(work.path("tmp/measured"))?;
    for entry in 0..entries.parse::<usize>()? {
        let total = || fs::read_to_string(work.path("tmp/total"));
        if op == "count" {
            work.executable("programs/0")?;
            let count = |passes: &str| -> Result<u64> {
                let mut cmd = work.command(first);
                cmd.args([
                    "--command-line-only=yes",
                    "--tool=callgrind",
                    "--dump-line=no",
                    "--enable-debuginfod=no",
                    "--main-stacksize=16777216",
                    "--callgrind-out-file=/dev/null",
                    "programs/0",
                    &format!("cases/{entry}.txt"),
                    &entry.to_string(),
                    passes,
                ]);
                let result = process::output(&mut cmd)?;
                let said = String::from_utf8(result.stderr)?;
                ensure!(result.status.success(), "{said}");
                fs::write(work.path("tmp/total"), result.stdout)?;
                Ok(said
                    .lines()
                    .find_map(|it| it.split_once("Collected : "))
                    .context("missing Callgrind count")?
                    .1
                    .trim()
                    .parse()?)
            };
            let idle = count("0")?;
            let cost = count("1")?;
            writeln!(file, "0 {entry} 1 {cost} {idle} {}", total()?.trim())?;
            continue;
        }
        let programs = if lacked.contains(&entry.to_string()) {
            1
        } else {
            first.parse()?
        };
        let mut passes = 1_u64;
        // Preserve the wall benchmark's ten alternating rounds and 20ms minimum CPU time.
        while time(work, 0, entry, passes)?.0 < 20_000_000 {
            passes = passes.checked_mul(2).context("too many passes")?;
        }
        let mut best = vec![[(u128::MAX, u128::MAX); 2]; programs];
        for _ in 0..10 {
            for (program, modes) in best.iter_mut().enumerate() {
                for (ms, n) in modes.iter_mut().zip([0, passes]) {
                    let (cpu, wall) = time(work, program, entry, n)?;
                    *ms = (ms.0.min(cpu), ms.1.min(wall));
                }
            }
        }
        for (program, [(idle, start), (cpu, wall)]) in best.into_iter().enumerate() {
            time(work, program, entry, 1)?;
            writeln!(
                file,
                "{program} {entry} {passes} {cpu} {idle} {} {wall} {start}",
                total()?.trim()
            )?;
        }
    }
    Ok(0)
}
#[cfg(not(unix))]
pub(super) fn measure(_: &Work<'_>, _: &str, _: &[String], _: &mut String) -> Result<u8> {
    bail!("benchmarks require Unix")
}
