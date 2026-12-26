//! `kuic`'s own simulated network, for the scripts to run over instead of theirs.

use std::cell::RefCell;

use kio::clock::Instant;
use rand::{SeedableRng, rngs::StdRng};

use crate::{
    Duration,
    sim::{Bottleneck, Link},
};

/// A path in both directions.
pub struct Links {
    rng: StdRng,
    latency: Duration,
    up: Link,
    down: Link,
}

fn pick<T: Copy>(from: &[T], byte: u8) -> T {
    from[usize::from(byte) % from.len()]
}

fn link(bytes: &[u8; 8]) -> Link {
    let [rate, queue, bad, jitter, late, mtu, grant, marks] = *bytes;
    let mut link = Link::default();
    // From a modem's to more than the scripts can fill, behind a short or a long queue.
    let rate = pick(&[0, 20_000, 125_000, 1_250_000, 12_500_000], rate);
    if rate != 0 {
        let size = pick(&[3_000, 20_000, 100_000, 1_000_000], queue);
        link.bottleneck = Some(Bottleneck::new(rate, size, marks % 2 == 1));
    }
    (link.loss, link.duplicate) = pick(
        &[(0.0, 0.0), (0.01, 0.0), (0.1, 0.0), (0.3, 0.05), (0.0, 0.2)],
        bad,
    );
    link.jitter = Duration::from_millis(pick(&[0, 0, 1, 20], jitter));
    (link.reorder, link.reorder_delay) = pick(
        &[
            (0.0, Duration::ZERO),
            (0.0, Duration::ZERO),
            (0.05, Duration::from_millis(5)),
            (0.3, Duration::from_millis(60)),
        ],
        late,
    );
    link.set_mtu(pick(&[None, None, Some(1200), Some(1300), Some(1400)], mtu));
    link.grant = pick(&[None, None, None, Some(Duration::from_millis(10))], grant);
    link
}

thread_local! {
    static LINKS: RefCell<Vec<Links>> = const { RefCell::new(Vec::new()) };
}

/// Has the scripts of this thread run over links that this seed picks, or over their own network again. The first is the same as of one
/// path.
pub fn set(seed: Option<u64>) {
    let each = |index: u64, seed: u64| {
        use rand::RngExt;
        let mut rng = StdRng::seed_from_u64(seed ^ index << 56);
        let (up, down) = (link(&rng.random()), link(&rng.random()));
        let latency = Duration::from_millis(pick(&[1, 10, 40, 300], rng.random()));
        Links {
            rng,
            latency,
            up,
            down,
        }
    };
    LINKS.set(seed.map_or(Vec::new(), |seed| {
        (0..4).map(|index| each(index, seed)).collect()
    }));
}

/// When each copy of a datagram on this link arrives, and whether it's marked. None if the scripts' own network is to carry it.
pub fn carry(up: bool, link: u8, now: u64, bytes: usize) -> Option<(bool, Vec<u64>)> {
    LINKS.with_borrow_mut(|links| {
        let Links {
            rng,
            latency,
            up: there,
            down: back,
        } = links.get_mut(usize::from(link))?;
        let now = Instant::ZERO.saturating_add(Duration::from_nanos(now));
        let link = if up { there } else { back };
        let (marked, arrivals) = link.transmit(rng, now, *latency, bytes);
        let nanos = |at: Instant| (at - Instant::ZERO).as_nanos() as u64;
        Some((marked, arrivals.into_iter().map(nanos).collect()))
    })
}
