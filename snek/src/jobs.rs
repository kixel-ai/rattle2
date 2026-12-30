//! Concurrency settings shared by the proof, test, and binding drivers.

use anyhow::{Result, ensure};
use std::num::NonZeroUsize;
use std::sync::OnceLock;

static CLI: OnceLock<Option<NonZeroUsize>> = OnceLock::new();

/// Records the explicit command-line value before a subcommand opens its host.
pub fn configure(value: Option<NonZeroUsize>) -> Result<()> {
    CLI.set(value)
        .map_err(|_| anyhow::anyhow!("concurrency settings were configured twice"))?;
    let _ = ambient("QUEST_WORKERS")?;
    Ok(())
}

pub fn explicit() -> Result<Option<NonZeroUsize>> {
    if let Some(value) = CLI.get().copied().flatten() {
        return Ok(Some(value));
    }
    std::env::var("SNEK_JOBS")
        .map(|it| parse(&it).map(Some))
        .unwrap_or(Ok(None))
}

fn parse(value: &str) -> Result<NonZeroUsize> {
    let value = value.trim();
    ensure!(
        !value.is_empty(),
        "SNEK_JOBS/QUEST_WORKERS must not be empty"
    );
    let value = value
        .parse::<usize>()
        .map_err(|_| anyhow::anyhow!("invalid concurrency value `{value}`"))?;
    NonZeroUsize::new(value).ok_or_else(|| anyhow::anyhow!("concurrency must be greater than zero"))
}

fn ambient(name: &str) -> Result<Option<usize>> {
    let Some(value) = std::env::var_os(name) else {
        return Ok(None);
    };
    let value = value
        .into_string()
        .map_err(|_| anyhow::anyhow!("{name} is not valid UTF-8"))?;
    Ok(Some(parse(&value)?.get()))
}

fn available() -> usize {
    std::thread::available_parallelism().map_or(1, NonZeroUsize::get)
}

/// A proof budget. Explicit jobs scale the weighted scheduler, while QUEST_WORKERS is only a
/// lower cap on the historical default.
pub fn proof_budget(heavy: usize, default: usize) -> Result<usize> {
    let explicit = explicit()?;
    let workers = ambient("QUEST_WORKERS")?;
    proof_budget_for(explicit, workers, available(), heavy, default)
}

fn proof_budget_for(
    explicit: Option<NonZeroUsize>,
    workers: Option<usize>,
    available: usize,
    heavy: usize,
    default: usize,
) -> Result<usize> {
    if let Some(jobs) = explicit {
        return jobs
            .get()
            .checked_mul(heavy)
            .ok_or_else(|| anyhow::anyhow!("SNEK_JOBS is too large"));
    }
    Ok(workers
        .map(|workers| workers.min(available).clamp(1, default))
        .unwrap_or(default))
}

/// The number of interpreter workers. With no explicit setting it never exceeds the host or
/// the ambient share.
pub fn workers(default: usize) -> Result<usize> {
    let default = default.max(1);
    if let Some(jobs) = explicit()? {
        return Ok(jobs.get());
    }
    let mut result = available().min(default);
    for name in ["QUEST_WORKERS", "CARGO_BUILD_JOBS"] {
        if let Some(value) = ambient(name)? {
            result = result.min(value.max(1));
        }
    }
    Ok(result.max(1))
}

/// How many interpreters may run at once, each of which takes a core. Explicit jobs are that many, as in [`workers`], not the
/// weight that [`proof_budget`] gives them. QUEST_WORKERS only lowers the host's cores.
pub fn interpreter_cores() -> Result<usize> {
    Ok(interpreter_cores_for(
        explicit()?,
        ambient("QUEST_WORKERS")?,
        available(),
    ))
}

fn interpreter_cores_for(
    explicit: Option<NonZeroUsize>,
    workers: Option<usize>,
    available: usize,
) -> usize {
    match (explicit, workers) {
        (Some(jobs), _) => jobs.get(),
        (None, Some(workers)) => workers.min(available),
        (None, None) => available,
    }
}

/// A bounded default for tools whose callers already choose a worker count.
pub fn bounded(default: usize) -> Result<usize> {
    workers(default)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn default_budget_is_weighted() {
        assert_eq!(proof_budget_for(None, None, 128, 4, 20).unwrap(), 20);
    }

    #[test]
    fn explicit_jobs_are_interpreter_cores() {
        let jobs = NonZeroUsize::new(2);
        assert_eq!(proof_budget_for(jobs, None, 128, 4, 20).unwrap(), 8);
        assert_eq!(interpreter_cores_for(jobs, None, 128), 2);
        // It outranks the ambient share, as it does for the proofs.
        assert_eq!(interpreter_cores_for(jobs, Some(1), 128), 2);
    }

    #[test]
    fn the_ambient_share_only_lowers_interpreter_cores() {
        assert_eq!(interpreter_cores_for(None, Some(3), 128), 3);
        assert_eq!(interpreter_cores_for(None, Some(256), 128), 128);
        assert_eq!(interpreter_cores_for(None, None, 128), 128);
    }

    #[test]
    fn invalid_values_fail_loudly() {
        assert!(parse("").is_err());
        assert!(parse("0").is_err());
        assert!(parse("nope").is_err());
    }
}
