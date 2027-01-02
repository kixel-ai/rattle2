//! Concurrency settings shared by the proof, test, and binding drivers.

use anyhow::{Context, Result, ensure};
use std::ffi::OsString;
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
    setting("SNEK_JOBS", std::env::var_os("SNEK_JOBS"))
}

fn parse(value: &str) -> Result<NonZeroUsize> {
    let value = value.trim();
    ensure!(!value.is_empty(), "concurrency must not be empty");
    let value = value
        .parse::<usize>()
        .map_err(|_| anyhow::anyhow!("invalid concurrency value `{value}`"))?;
    NonZeroUsize::new(value).ok_or_else(|| anyhow::anyhow!("concurrency must be greater than zero"))
}

/// The value of a variable, which is an error unless it is a positive integer.
fn setting(name: &str, value: Option<OsString>) -> Result<Option<NonZeroUsize>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value
        .into_string()
        .map_err(|_| anyhow::anyhow!("{name} is not valid UTF-8"))?;
    parse(&value).with_context(|| name.to_owned()).map(Some)
}

fn ambient(name: &str) -> Result<Option<usize>> {
    Ok(setting(name, std::env::var_os(name))?.map(NonZeroUsize::get))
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
    Ok(workers_for(
        explicit()?,
        ambient("QUEST_WORKERS")?,
        ambient("CARGO_BUILD_JOBS")?,
        available(),
        default,
    ))
}

fn workers_for(
    explicit: Option<NonZeroUsize>,
    quest_workers: Option<usize>,
    cargo_build_jobs: Option<usize>,
    available: usize,
    default: usize,
) -> usize {
    let default = default.max(1);
    if let Some(jobs) = explicit {
        return jobs.get();
    }
    let mut result = available.min(default);
    for value in [quest_workers, cargo_build_jobs].into_iter().flatten() {
        result = result.min(value.max(1));
    }
    result.max(1)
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

/// What the Miri interpreters of one run may use together.
#[cfg(all(unix, feature = "rs"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Miri {
    /// How many run at once, over all targets.
    pub interpreters: usize,
    /// The memory to reserve for them and for what starts them.
    pub mib: u64,
}

/// The `VmHWM` of each of Miri's 2,282 processes in a whole `just miri`, on x86-64 Linux, 2027-01-01, where the N largest have
/// at most this much each and [`MIRI_REST_MIB`] together, for every N. That is for the interpreters, and less for the compilers. Most
/// are far smaller: the median test has 227 MiB, and 99% have at most 481, but `real_crates_agree` of `recorded` has 1,824, and nextest
/// lists the tests of `moq_quic_checks` with two of 2,896. They share the files that they map, so this leaves room for Cargo and
/// nextest: with 204 of them at once, for which this says 213 GiB, that whole run never had more than 22.
#[cfg(all(unix, feature = "rs"))]
const MIRI_MIB: u64 = 1024;
#[cfg(all(unix, feature = "rs"))]
const MIRI_REST_MIB: u64 = 9 * 1024;

/// That run's tests take 16 hours of CPU time, but one alone takes 33 minutes. In the order that nextest starts them, 32 at once keep
/// 55% of their cores busy and are done in 54 minutes. With 48 it is 43% and 46 minutes, and others could use those cores.
#[cfg(all(unix, feature = "rs"))]
const MIRI_MOST: usize = 32;

/// SNEK_MIRI_JOBS, or else explicit jobs, or else as many as have both a core and their memory.
/// On hosts or cgroups with less than `MIRI_MIB + MIRI_REST_MIB` (10 GiB) available, reserves
/// all available memory for one interpreter instead of more than the host allows, and fails below
/// `MIRI_MIB` (1 GiB).
#[cfg(all(unix, feature = "rs"))]
pub fn miri() -> Result<Miri> {
    let own = setting("SNEK_MIRI_JOBS", std::env::var_os("SNEK_MIRI_JOBS"))?;
    let asked = match own {
        Some(own) => Some(own),
        None => explicit()?,
    };
    miri_for(asked, workers(usize::MAX)?, crate::heavy::memory_limit)
}

#[cfg(all(unix, feature = "rs"))]
fn miri_for(
    asked: Option<NonZeroUsize>,
    cores: usize,
    memory: impl FnOnce() -> Result<u64>,
) -> Result<Miri> {
    let (interpreters, limit_mib) = match asked {
        Some(asked) => (asked.get(), None),
        None => {
            let limit_mib = memory()? >> 20;
            ensure!(
                limit_mib >= MIRI_MIB,
                "Miri needs at least {MIRI_MIB} MiB of memory, but this host or cgroup only allows {limit_mib} MiB (set SNEK_MIRI_JOBS to override)"
            );
            let room = limit_mib.saturating_sub(MIRI_REST_MIB) / MIRI_MIB;
            let interpreters = usize::try_from(room)
                .unwrap_or(usize::MAX)
                .min(cores)
                .clamp(1, MIRI_MOST);
            (interpreters, Some(limit_mib))
        }
    };
    let mib = u64::try_from(interpreters)?
        .checked_mul(MIRI_MIB)
        .and_then(|it| it.checked_add(MIRI_REST_MIB))
        .context("SNEK_MIRI_JOBS is too large")?;
    let mib = match limit_mib {
        Some(limit) => mib.min(limit),
        None => mib,
    };
    Ok(Miri { interpreters, mib })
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

    #[cfg(unix)]
    #[test]
    fn a_setting_that_is_no_positive_integer_is_named() {
        use std::os::unix::ffi::OsStringExt;
        let read = |value: OsString| setting("SNEK_MIRI_JOBS", Some(value));
        assert_eq!(setting("SNEK_MIRI_JOBS", None).unwrap(), None);
        assert_eq!(read("7".into()).unwrap(), NonZeroUsize::new(7));
        let bytes = OsString::from_vec(vec![0xff]);
        for wrong in [
            "".into(),
            " ".into(),
            "0".into(),
            "-1".into(),
            "4.5".into(),
            bytes,
        ] {
            let error = format!("{:#}", read(wrong).unwrap_err());
            assert!(error.contains("SNEK_MIRI_JOBS"), "{error}");
        }
    }

    #[test]
    fn workers_honors_ambient_quest_workers_and_cargo_build_jobs() {
        assert_eq!(workers_for(None, None, None, 128, usize::MAX), 128);
        assert_eq!(workers_for(None, Some(4), None, 128, usize::MAX), 4);
        assert_eq!(workers_for(None, Some(256), None, 128, usize::MAX), 128);
        assert_eq!(workers_for(None, Some(16), Some(6), 128, usize::MAX), 6);
        // Explicit jobs outrank ambient worker limits.
        assert_eq!(
            workers_for(NonZeroUsize::new(12), Some(4), Some(2), 128, usize::MAX),
            12
        );
    }

    #[test]
    fn invalid_values_fail_loudly() {
        assert!(parse("").is_err());
        assert!(parse("0").is_err());
        assert!(parse("nope").is_err());
    }
}

#[cfg(all(test, unix, feature = "rs"))]
mod miri_test {
    use super::*;

    const MIB: u64 = 1 << 20;
    const GIB: u64 = 1 << 30;

    fn derived(cores: usize, gib: u64) -> Miri {
        miri_for(None, cores, || Ok(gib * GIB)).unwrap()
    }

    #[test]
    fn miri_has_a_core_and_memory_for_each_interpreter() {
        for cores in [1, 4, 24, 32, 128] {
            for gib in [1, 4, 8, 9, 10, 16, 31, 64, 502] {
                let it = derived(cores, gib);
                assert!((1..=cores.min(MIRI_MOST)).contains(&it.interpreters));
                // Even the single interpreter on a < 10 GiB host never reserves more than the host has.
                assert!(it.mib <= gib * 1024, "{it:?} on {gib} GiB");
                assert!(it.mib >= MIRI_MIB, "{it:?} on {gib} GiB");
                assert!(it.interpreters <= derived(cores, gib + 1).interpreters);
            }
        }
        // Neither bound hides the other.
        assert_eq!(derived(4, 502).interpreters, 4);
        assert!(derived(32, 8).interpreters < derived(32, 64).interpreters);
        // Small hosts (< 10 GiB) run one interpreter and cap memory to what is available.
        assert_eq!(
            derived(32, 8),
            Miri {
                interpreters: 1,
                mib: 8 * 1024,
            }
        );
        assert_eq!(
            derived(32, 4),
            Miri {
                interpreters: 1,
                mib: 4 * 1024,
            }
        );
        assert_eq!(
            derived(32, 1),
            Miri {
                interpreters: 1,
                mib: 1024,
            }
        );
    }

    #[test]
    fn miri_fails_clearly_below_minimum_memory() {
        for bytes in [0, 512 * MIB, 1023 * MIB, GIB - 1] {
            let error = format!("{:#}", miri_for(None, 32, || Ok(bytes)).unwrap_err());
            assert!(
                error.contains("1024 MiB") && error.contains("SNEK_MIRI_JOBS"),
                "{bytes}: {error}"
            );
        }
    }

    #[test]
    fn ambient_quest_workers_caps_derived_miri_budget() {
        let cores = workers_for(None, Some(4), None, 128, usize::MAX);
        assert_eq!(
            miri_for(None, cores, || Ok(502 * GIB)).unwrap(),
            Miri {
                interpreters: 4,
                mib: 4 * MIRI_MIB + MIRI_REST_MIB,
            }
        );
        // Explicit SNEK_MIRI_JOBS outranks ambient QUEST_WORKERS.
        assert_eq!(
            miri_for(NonZeroUsize::new(16), cores, || Ok(502 * GIB)).unwrap(),
            Miri {
                interpreters: 16,
                mib: 16 * MIRI_MIB + MIRI_REST_MIB,
            }
        );
    }

    #[test]
    fn explicit_miri_jobs_need_no_host() {
        let asked = miri_for(NonZeroUsize::new(300), 4, || {
            anyhow::bail!("the memory is unknown")
        });
        let asked = asked.unwrap();
        assert_eq!(asked.interpreters, 300);
        assert_eq!(asked.mib, 300 * MIRI_MIB + MIRI_REST_MIB);
        assert!(miri_for(None, 4, || anyhow::bail!("the memory is unknown")).is_err());
        assert!(miri_for(NonZeroUsize::new(usize::MAX), 4, || Ok(GIB)).is_err());
    }
}
