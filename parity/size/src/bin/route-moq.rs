//! kixel-net's own route layer, with what `route-port` does. The last part is moq-net's.

use kixel_net::open;

fn main() {
    parity_size::answer(|first, rest| {
        Some(match first {
            0 => open::mesh::run(rest),
            1 => open::hub::run(rest),
            2 => open::drain::run(rest),
            3 => open::tree::run(rest),
            _ => moq_net::open::moved::run(rest),
        })
    });
}
