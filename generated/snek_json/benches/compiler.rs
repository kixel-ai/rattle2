//! Decode the same scalars, keys and delimiters without building a DOM on either path.
use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use std::hint::black_box;
use swole::bench;

struct Events(u64);

impl<'de> Deserialize<'de> for Events {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(Count)
    }
}

struct Count;

impl<'de> Visitor<'de> for Count {
    type Value = Events;
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("JSON")
    }
    fn visit_unit<E>(self) -> Result<Events, E> {
        Ok(Events(1))
    }
    fn visit_bool<E>(self, _: bool) -> Result<Events, E> {
        Ok(Events(1))
    }
    fn visit_u64<E>(self, _: u64) -> Result<Events, E> {
        Ok(Events(1))
    }
    fn visit_i64<E>(self, _: i64) -> Result<Events, E> {
        Ok(Events(1))
    }
    fn visit_f64<E>(self, _: f64) -> Result<Events, E> {
        Ok(Events(1))
    }
    fn visit_str<E>(self, _: &str) -> Result<Events, E> {
        Ok(Events(1))
    }
    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<Events, S::Error> {
        let mut n = 2;
        while let Some(Events(items)) = seq.next_element()? {
            n += items;
        }
        Ok(Events(n))
    }
    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Events, M::Error> {
        let mut n = 2;
        while let Some((Events(key), Events(value))) = map.next_entry()? {
            n += key + value;
        }
        Ok(Events(n))
    }
}

fn count(bytes: &[u8]) -> u64 {
    let mut parser = serde_json::Deserializer::from_slice(bytes);
    parser.disable_recursion_limit();
    let Events(n) = Events::deserialize(&mut parser).unwrap();
    parser.end().unwrap();
    n
}

fn input() -> Box<[u8]> {
    let path = std::env::var_os("SNEK_COMPILER_JSON")
        .expect("set SNEK_COMPILER_JSON to rattle.hosted.json from just packages");
    let bytes = std::fs::read(path).unwrap();
    assert_eq!(snek_json::scan(&bytes), count(&bytes));
    bytes.into_boxed_slice()
}

#[bench(setup = input)]
fn rattle(bytes: &mut [u8]) -> u64 {
    snek_json::scan(black_box(bytes))
}

#[bench(setup = input)]
fn serde_json_events(bytes: &mut [u8]) -> u64 {
    count(black_box(bytes))
}

fn main() {
    swole::main();
}
