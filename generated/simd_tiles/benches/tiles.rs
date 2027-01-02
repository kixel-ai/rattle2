//! `simd_tiles` beside hand-written Rust, for `just rs-bench`. `loop_port` picks its registers once, outside the loop, and
//! `tile_port` at each tile.

use simd_tiles::{turn_all, turned};
use std::fmt;
use std::hint::black_box;
use swole::bench;

#[derive(Clone, Copy)]
struct Tiles(usize);

impl fmt::Display for Tiles {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

const TILES: [Tiles; 3] = [Tiles(1), Tiles(3), Tiles(64)];

#[derive(Clone, Copy)]
enum Way {
    Clockwise,
    Counterclockwise,
}

impl fmt::Display for Way {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Way::Clockwise => "clockwise",
            Way::Counterclockwise => "counterclockwise",
        })
    }
}

const WAYS: [Way; 2] = [Way::Clockwise, Way::Counterclockwise];

fn turned_by_hand(tile: &[u8; 64], is_clockwise: bool) -> [u8; 64] {
    std::array::from_fn(|at| {
        let (row, column) = (at / 8, at % 8);
        match is_clockwise {
            true => tile[(7 - column) * 8 + row],
            false => tile[column * 8 + (7 - row)],
        }
    })
}

fn turn_all_by_hand(bytes: &mut [u8]) {
    for tile in bytes.as_chunks_mut::<64>().0 {
        *tile = turned_by_hand(tile, true);
    }
}

fn numbered(tiles: Tiles) -> Box<[u8]> {
    let bytes: Box<[u8]> = (0..tiles.0 * 64).map(|it| (it * 73 + 19) as u8).collect();
    let (mut port, mut by_hand) = (bytes.clone(), bytes.clone());
    turn_all(&mut port);
    turn_all_by_hand(&mut by_hand);
    assert_eq!(port, by_hand);
    bytes
}

fn tile(way: Way) -> ([u8; 64], bool) {
    let bytes = std::array::from_fn(|it| (it * 73 + 19) as u8);
    let is_clockwise = matches!(way, Way::Clockwise);
    assert_eq!(
        turned(bytes, is_clockwise),
        turned_by_hand(&bytes, is_clockwise)
    );
    (bytes, is_clockwise)
}

#[bench(args = TILES, setup = numbered)]
fn loop_port(bytes: &mut Box<[u8]>) {
    turn_all(bytes);
}

#[bench(args = TILES, setup = numbered)]
fn loop_by_hand(bytes: &mut Box<[u8]>) {
    turn_all_by_hand(bytes);
}

#[bench(args = WAYS, setup = tile)]
fn tile_port(it: &mut ([u8; 64], bool)) -> [u8; 64] {
    turned(it.0, black_box(it.1))
}

#[bench(args = WAYS, setup = tile)]
fn tile_by_hand(it: &mut ([u8; 64], bool)) -> [u8; 64] {
    turned_by_hand(&it.0, black_box(it.1))
}

fn main() {
    swole::main();
}
