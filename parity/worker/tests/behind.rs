//! A run ends once each reader has each group, so no design may skip one for a reader that is within the window.

use parity_worker::{DESIGNS, MESSAGE, WINDOW, sides};
use std::time::Duration;

#[test]
fn readers_behind_get_every_group() {
    for design in DESIGNS {
        // moq judges a group's age by the clock too.
        for late in [Duration::ZERO, Duration::from_millis(20)] {
            let mut all = sides(design, 2, 4, WINDOW as usize);
            for _ in 0..WINDOW {
                all[0].publish(&[7; MESSAGE]);
                std::thread::sleep(late);
            }
            let mut counts = [0; 2];
            while counts.iter().sum::<u64>() < 4 * WINDOW {
                let mut is_any = false;
                for (count, side) in counts.iter_mut().zip(&mut all) {
                    let more = side.serve(&mut |_| ());
                    *count += more;
                    is_any |= more > 0;
                }
                assert!(is_any, "{design} with {late:?} between groups: {counts:?}");
            }
        }
    }
}
