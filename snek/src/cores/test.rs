use super::*;
use std::sync::{
    Barrier,
    atomic::{AtomicUsize, Ordering},
};

#[test]
fn failures_release_the_slot_and_a_bad_descriptor_never_runs() -> Result<()> {
    assert!(Cores::new(0).is_err());
    let cores = Cores::new(1)?;
    assert!(using::<()>(&cores.descriptor, || anyhow::bail!("failed")).is_err());
    let mut descriptor = File::options().read(true).write(true).open(cores.path())?;
    let slot = File::options()
        .read(true)
        .write(true)
        .open(cores.path().with_file_name("0"))?;
    slot.try_lock()?;
    slot.unlock()?;
    descriptor.set_len(0)?;
    assert!(using::<()>(&descriptor, || panic!()).is_err());
    descriptor.write_all(&0u64.to_le_bytes())?;
    descriptor.write_all(b"/")?;
    assert!(using::<()>(&descriptor, || panic!()).is_err());
    Ok(())
}

#[test]
fn chunks_share_the_offset_but_hold_distinct_slots() -> Result<()> {
    let cores = Cores::new(2)?;
    // Do not seek back from EOF, including on the shared clones.
    let together = Barrier::new(2);
    let active = AtomicUsize::new(0);
    let peak = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                let descriptor = cores.descriptor.try_clone().unwrap();
                using(&descriptor, || {
                    let n = active.fetch_add(1, Ordering::SeqCst) + 1;
                    peak.fetch_max(n, Ordering::SeqCst);
                    together.wait();
                    active.fetch_sub(1, Ordering::SeqCst);
                    Ok(())
                })
                .unwrap();
            });
        }
    });
    assert_eq!(peak.into_inner(), 2);
    Ok(())
}
