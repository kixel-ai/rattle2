//! The `snek init` command, which starts a repository with one small crate.
//!
//! What it writes is only tested. Rattle proves the crate once somebody runs `snek prove` there.

use super::super::*;
use crate::repo::{output, write};
use snek::manifest::{Entry, check_name, check_repository, crates_dir};
use std::fmt::Write as _;

#[cfg(test)]
mod test;

/// Words of Rattle's, or of Rust's, that no crate can be called.
const KEYWORDS: [&str; 56] = [
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "ensures", "enum", "extern", "false", "final", "fn", "for", "gen",
    "ghost", "if", "impl", "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override",
    "priv", "pub", "ref", "requires", "return", "self", "static", "struct", "super", "trait",
    "true", "try", "type", "typeof", "union", "unsafe", "unsized", "use", "virtual", "where",
    "while", "yield", "yeet",
];

/// The crates in Rattle's own `library/`.
const LIBRARY: [&str; 9] = [
    "access", "alloc", "arena", "bump", "core", "global", "heap", "os", "std",
];

/// The crate's name if the folder's own gives none.
const FALLBACK: &str = "hello";

/// The library, which the functions of `snek ffi` call.
const LIB: &str = "\
//! A first crate. Rattle proves that each function does what its `ensures` says, for every input.

pub mod numbers;
";

const NUMBERS: &str = "\
//! What other languages can call.

/// Twice the number, which always fits.
#[total]
pub fn double(x: u32) -> u64
    ensures { result ≡ 2 * x }
{
    x as u64 * 2
}
";

/// The program, as only one of those gets a verdict and MIR to translate.
const MAIN: &str = "\
//! The program that Rattle proves the library with, and whose MIR is translated.

mod calls;
pub mod numbers;

/// Prints the calls that the tests of the translated code compare with.
#[unconfined]
fn recorded() {
    record::print(&calls::script());
}

#[unconfined]
fn main() -> u8 {
    recorded();
    if numbers::double(3) == 6 { 0 } else { 1 }
}
";

const CALLS: &str = "\
//! Calls of what the crate exports. Rattle's interpreter runs them, and `mir/calls.txt` keeps the answers.

use crate::numbers::double;
use record::{Log, call};

struct Here;

pub fn script() -> String {
    let mut log: Log<Here> = Log::empty();
    call!(log, double(0));
    call!(log, double(21));
    call!(log, double(4294967295));
    log.into_text()
}
";

const PROOFS: &str = "pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic\n";

#[derive(Args)]
pub(crate) struct Init {
    /// The folder of the repository, which this makes if it isn't there
    #[arg(value_name = "DIR", default_value = ".")]
    dir: PathBuf,
    /// The name of the crate. Without this, it is the folder's in lower case, or `hello` if that can't be one
    #[arg(long, value_name = "CRATE")]
    name: Option<String>,
    /// The repository on GitHub. Without this, it is the one of Git's `origin`, or local/CRATE if there is none
    #[arg(long, value_name = "OWNER/NAME")]
    repository: Option<String>,
    /// Where the MIR of the crates is kept, a public HTTPS store. Without this, it is the one of `snek`
    #[arg(long, value_name = "URL")]
    mir_url: Option<String>,
}

pub(crate) fn run(words: &Init) -> Result<ExitCode> {
    let made = init(words)?;
    print!("{}", next_steps(&words.dir, &made, can_prove()));
    Ok(ExitCode::SUCCESS)
}

/// What it settled on.
#[derive(Debug, PartialEq)]
struct Made {
    name: String,
    repository: String,
}

fn init(words: &Init) -> Result<Made> {
    // All that can be refused is, before it writes anything.
    let name = match &words.name {
        Some(it) => {
            check_new(it)?;
            it.clone()
        }
        None => named_as(&std::path::absolute(&words.dir)?),
    };
    if let Some(it) = &words.repository {
        check_repository(it)?;
    }
    let mir_url = match &words.mir_url {
        Some(it) => it.clone(),
        None => bundle::root()?.mir_url.context("ours has a mir-url")?,
    };
    let mir_url = http::base(&mir_url).context("invalid --mir-url")?;
    let crates = crates_dir();
    let own = words.dir.join(&crates).join(&name);
    for path in [words.dir.join("snek.toml"), own.clone()] {
        ensure!(
            is_free(&path)?,
            "{} is there already, and `snek init` replaces nothing",
            path.display()
        );
    }
    let ignored = with_line(&words.dir.join(".gitignore"), ".tmp/", |it| {
        it.trim_matches('/') == ".tmp"
    })?;
    let attributes = format!("{crates}/** -text");
    let attributes = with_line(&words.dir.join(".gitattributes"), &attributes, |it| {
        it.split_whitespace().eq(attributes.split_whitespace())
    })?;

    let is_new = !words.dir.exists();
    fs::create_dir_all(&words.dir)
        .with_context(|| format!("can't make {}", words.dir.display()))?;
    let settled = settle(words, &name);
    if settled.is_err() && is_new {
        // Only if it is still empty.
        let _ = fs::remove_dir(&words.dir);
    }
    let (repository, is_in_git) = settled?;
    let root = format!(
        "# The repository on GitHub, and where the MIR of its crates is kept.\n\
         repository = \"{repository}\"\n\
         mir-url = \"{mir_url}\"\n\
         # The folder with the crates, each with a snek.toml of its own.\n\
         crates = [\"{crates}/*\"]\n"
    );
    let entry = format!(
        "deps = [\"record\"]\n\
         \n\
         # What other languages can call, and the function that records some calls for the tests.\n\
         [rs]\n\
         exports = [\"{name}::numbers::double\"]\n\
         calls = \"{name}::recorded\"\n"
    );
    let read = snek_manifest::repository(&root)?.context("it is a root")?;
    ensure!(read.repository.is_some(), "the root has a repository");
    toml::from_str::<Entry>(&entry)?;

    if !is_in_git {
        output(
            toolchain::git()
                .arg("-C")
                .arg(&words.dir)
                .args(["init", "-q"]),
        )?;
    }
    for (path, text) in [
        ("snek.toml", entry.as_str()),
        ("src/lib.rt", LIB),
        ("src/numbers.rt", NUMBERS),
        ("src/main.rt", MAIN),
        ("src/calls.rt", CALLS),
        ("proofs/Lib.antt", PROOFS),
    ] {
        write(&own.join(path), text.as_bytes())?;
    }
    for (path, text) in [(".gitignore", ignored), (".gitattributes", attributes)] {
        if let Some(text) = text {
            append(&words.dir.join(path), &text)?;
        }
    }
    // Last, so that a run that failed before this leaves no repository of `snek`'s.
    write(&words.dir.join("snek.toml"), root.as_bytes())?;
    Ok(Made { name, repository })
}

/// The `repository`, and whether Git has a work tree here already.
fn settle(words: &Init, name: &str) -> Result<(String, bool)> {
    let folder = fs::canonicalize(&words.dir)?;
    let above = folder.parent().map(Repo::any_above).transpose()?.flatten();
    if let Some(above) = above {
        let inside = folder
            .strip_prefix(&above.root)
            .ok()
            .and_then(|it| it.to_str())
            .map(|it| it.replace(std::path::MAIN_SEPARATOR, "/"));
        let in_crate_root = inside.as_deref().is_some_and(|inside| {
            above.crates.iter().any(|pattern| {
                if let snek_manifest::CratePattern::Glob { parent, .. } = pattern
                    && parent == inside
                {
                    return true;
                }
                let mut candidate = Some(inside);
                while let Some(path) = candidate {
                    if pattern.matches(path) {
                        return true;
                    }
                    candidate = path.rsplit_once('/').map(|(parent, _)| parent);
                }
                false
            })
        });
        ensure!(
            !in_crate_root,
            "{} is in the folder with the crates of {}, where each snek.toml is a crate's",
            words.dir.display(),
            above.root.display()
        );
    }
    let is_in_git = is_in_git(&words.dir)?;
    let own = format!("{}/{name}/snek.toml", crates_dir());
    ensure!(
        !is_in_git || !is_ignored(&words.dir, &own)?,
        "the Git repository around {} ignores {own}, so `snek` wouldn't see the crate",
        words.dir.display()
    );
    let repository = match &words.repository {
        Some(it) => it.clone(),
        None => is_in_git
            .then(|| origin(&words.dir))
            .transpose()?
            .flatten()
            .unwrap_or_else(|| format!("local/{name}")),
    };
    check_repository(&repository)?;
    Ok((repository, is_in_git))
}

/// Checks that a new crate can have this name.
fn check_new(name: &str) -> Result<()> {
    check_name(name)?;
    ensure!(
        name.starts_with(|it: char| it.is_ascii_lowercase()),
        "a crate's name starts with a letter, unlike `{name}`"
    );
    ensure!(
        !KEYWORDS.contains(&name) && !LIBRARY.contains(&name) && !bundle::is_taken(name),
        "`{name}` is a word or a crate of Rattle or snek, so no new crate can have that name"
    );
    Ok(())
}

/// The name of a crate for this folder.
fn named_as(folder: &Path) -> String {
    let own = folder.file_name().unwrap_or_default().to_string_lossy();
    let plain = |it: char| match it.to_ascii_lowercase() {
        it if it.is_ascii_alphanumeric() => it,
        _ => '_',
    };
    let name: String = own.chars().map(plain).collect();
    let name = name
        .trim_start_matches(|it: char| !it.is_ascii_lowercase())
        .trim_end_matches('_');
    match check_new(name) {
        Ok(()) => name.to_owned(),
        Err(_) => FALLBACK.to_owned(),
    }
}

/// Whether there is nothing here to lose: no such path, or an empty file or folder. A link is something.
fn is_free(path: &Path) -> Result<bool> {
    let failed = || format!("can't read {}", path.display());
    let found = match fs::symlink_metadata(path) {
        Ok(it) => it,
        Err(it) if it.kind() == std::io::ErrorKind::NotFound => return Ok(true),
        Err(it) => return Err(it).with_context(failed),
    };
    if found.is_dir() {
        return Ok(fs::read_dir(path).with_context(failed)?.next().is_none());
    }
    Ok(found.is_file() && found.len() == 0)
}

/// What to add to the file for it to have this line, or nothing if one of its lines is the same.
fn with_line(path: &Path, line: &str, is_same: impl Fn(&str) -> bool) -> Result<Option<String>> {
    let bytes = match fs::read(path) {
        Ok(it) => it,
        Err(it) if it.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(it) => return Err(it).with_context(|| format!("can't read {}", path.display())),
    };
    if String::from_utf8_lossy(&bytes)
        .lines()
        .any(|it| is_same(it.trim()))
    {
        return Ok(None);
    }
    let is_open = !bytes.is_empty() && !bytes.ends_with(b"\n");
    let before = if is_open { "\n" } else { "" };
    Ok(Some(format!("{before}{line}\n")))
}

/// Adds this to the end of a file, which stays the same one, with its mode and behind any link to it.
fn append(path: &Path, text: &str) -> Result<()> {
    let failed = || format!("can't write {}", path.display());
    let mut options = fs::OpenOptions::new();
    let mut file = options
        .append(true)
        .create(true)
        .open(path)
        .with_context(failed)?;
    file.write_all(text.as_bytes()).with_context(failed)
}

/// Whether this folder is in a work tree of Git's. If Git can't tell, such as in one of another user, that is an error.
fn is_in_git(folder: &Path) -> Result<bool> {
    let done = toolchain::git()
        .env("LC_ALL", "C")
        .arg("-C")
        .arg(folder)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .context("`snek init` needs `git` on PATH")?;
    if done.status.success() {
        return Ok(done.stdout.trim_ascii() == b"true");
    }
    let said = String::from_utf8_lossy(&done.stderr);
    ensure!(
        said.contains("not a git repository"),
        "Git can't tell whether {} is in a repository: {}",
        folder.display(),
        said.trim()
    );
    Ok(false)
}

/// Whether Git ignores this path in the folder, which needn't be there.
fn is_ignored(folder: &Path, path: &str) -> Result<bool> {
    let done = toolchain::git()
        .arg("-C")
        .arg(folder)
        .args(["check-ignore", "-q", "--", path])
        .output()?;
    match done.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => bail!(
            "Git can't tell whether it ignores {path}: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        ),
    }
}

/// The owner and name of the `origin` here, if it has one that names both.
fn origin(folder: &Path) -> Result<Option<String>> {
    let done = toolchain::git()
        .arg("-C")
        .arg(folder)
        .args(["remote", "get-url", "origin"])
        .output()?;
    if !done.status.success() {
        return Ok(None);
    }
    Ok(repository_of(str::from_utf8(&done.stdout)?.trim()))
}

/// That of a URL such as `https://github.com/o/r.git`, or of `git@github.com:o/r.git`. A path on this host has none.
fn repository_of(url: &str) -> Option<String> {
    let path = match url.split_once("://") {
        Some(("file", _)) => return None,
        Some((_, rest)) => rest.split_once('/')?.1,
        None => {
            let (host, path) = url.split_once(':')?;
            // As Git does, which takes a path before a colon. One letter is a drive of Windows.
            if host.contains('/') || host.len() < 2 {
                return None;
            }
            path
        }
    };
    let path = path.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    check_repository(path).ok()?;
    Some(path.to_owned())
}

/// A path as a word for a shell.
fn quoted(path: &str) -> String {
    let is_plain = |it: char| it.is_alphanumeric() || "/\\:._-".contains(it);
    if path.chars().all(is_plain) && !path.starts_with('-') && !(cfg!(unix) && path.contains('\\'))
    {
        return path.to_owned();
    }
    format!("'{}'", path.replace('\'', "'\\''"))
}

/// What to run now.
fn next_steps(folder: &Path, made: &Made, can_prove: bool) -> String {
    let Made { name, repository } = made;
    let mut text = format!(
        "Started {repository} with the crate `{name}`, in {}.\n\nNext:\n",
        folder.join(crates_dir()).join(name).display()
    );
    let mut steps = Vec::new();
    let to = format!("cd {}", quoted(&folder.display().to_string()));
    if folder != Path::new(".") {
        steps.push((to, "go there"));
    }
    steps.extend([
        (
            "snek toolchain".to_owned(),
            "get the pinned Rattle, about 450 MB, once",
        ),
        (
            format!("snek check {name}"),
            "try the proofs in seconds, which proves nothing yet",
        ),
        (
            format!("snek prove --write {name}"),
            "prove the crate, and keep the hash of its MIR",
        ),
        (
            format!("snek rs emit {name}"),
            "translate that MIR to Rust, which is tested and not proven",
        ),
        (
            format!("snek ffi {name} --lang python"),
            "write bindings for another language; keep generated .rt and .antt glue out of Git",
        ),
    ]);
    let width = steps.iter().map(|it| it.0.len()).max().unwrap_or_default();
    for (command, what) in steps {
        let _ = writeln!(text, "  {command:width$}  # {what}");
    }
    if !can_prove {
        text.push_str(
            "\nRattle can't prove on this host, so run `toolchain`, `check` and `prove` on x86-64 Linux, ARM64 Linux or ARM64 macOS.\n",
        );
    }
    text
}
