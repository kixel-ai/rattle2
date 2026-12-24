//! What the port and moq-auth are asked: every short text, moq-auth's own cases, and random ones.

use std::path::Path;

use rand::RngExt;
use rand_pcg::Pcg64Mcg;
use serde_json::Value;

/// Every text of these characters up to a length.
pub fn every(alphabet: &str, longest: usize) -> Vec<String> {
    let mut all = vec![String::new()];
    let mut from = 0;
    for _ in 0..longest {
        let until = all.len();
        for index in from..until {
            for it in alphabet.chars() {
                let mut text = all[index].clone();
                text.push(it);
                all.push(text);
            }
        }
        from = until;
    }
    all
}

/// A list's items, as `cases.rt` reads them.
fn list(items: &[&str]) -> String {
    items.iter().map(|it| format!("{it},")).collect()
}

/// A token without a scope, and one path. The roles have different prefixes, so that swapping them shows.
pub fn authorize(root: &str, prefix: &str, path: &str) -> String {
    format!("\n,\n,\n{root}\n{prefix},\n{path},\n{path}")
}

/// The same prefixes to a scope and a token, one in each role.
pub fn delegate(scope: [&str; 3], claims: [&str; 3], path: &str) -> String {
    let [root, publish, subscribe] = scope;
    let [claimed, publishes, subscribes] = claims;
    format!("{root}\n{publish}\n{subscribe}\n{claimed}\n{publishes}\n{subscribes}\n{path}")
}

/// Every set of up to two of these texts.
pub fn sets(texts: &[String]) -> Vec<String> {
    let mut all = vec![String::new()];
    for (index, one) in texts.iter().enumerate() {
        all.push(list(&[one]));
        all.extend(texts[index + 1..].iter().map(|other| list(&[other, one])));
    }
    all
}

/// The tree of moq-auth's `claims/algebra.rs`.
pub const TREE: [&str; 8] = [
    "",
    "live",
    "live/cam",
    "live/.meta",
    "lively",
    r"live\/cam",
    r"live\\",
    r"live\\/cam",
];

/// Its two tests of delegation: every scope, token and path of the tree.
pub fn tree() -> Vec<String> {
    let mut all = Vec::new();
    for one in TREE {
        for other in TREE {
            for path in TREE {
                let (one, other) = (list(&[one]), list(&[other]));
                all.push(delegate(["", &one, &other], ["", &one, &other], path));
                for (root, rest) in [(path, ""), path.rsplit_once('/').unwrap_or(("", path))] {
                    let asked = list(&[rest]);
                    for roles in [[&*asked, ""], ["", &asked], [&asked, &asked]] {
                        let claims = [root, roles[0], roles[1]];
                        all.push(delegate(["", &one, &other], claims, path));
                    }
                }
            }
        }
    }
    all.sort();
    all.dedup();
    all
}

/// The parts of moq-auth's `corpus.json` that need no key: roots, details, and what its tokens and grants say.
pub fn corpus() -> Vec<(&'static str, String)> {
    let file = Path::new(".tmp/auth/moq/rs/moq-auth/tests/corpus.json");
    let corpus: Value =
        serde_json::from_slice(&std::fs::read(file).expect("a file")).expect("JSON");
    let each = |name: &str| corpus[name].as_array().expect("a list").clone();
    let text = |it: &Value| it.as_str().unwrap_or("").to_string();
    let items = |it: &Value| -> String {
        // A capped role has its list in `path`.
        let it = if it.is_object() { &it["path"] } else { it };
        let items = it.as_array().map_or(&[][..], |it| &it[..]);
        items.iter().map(|it| text(it) + ",").collect()
    };
    let pairs = |it: &Value| -> String {
        let pairs = it.as_object().into_iter().flatten();
        pairs
            .map(|(key, it)| format!("{key}={},", text(it)))
            .collect()
    };
    let mut all = Vec::new();
    for case in each("roots") {
        all.push(("text", text(&case["root"])));
    }
    for case in each("details") {
        all.push(("text", text(&case["detail"])));
    }
    for case in each("tokens") {
        for it in [&case["claims"], &case["payload"]] {
            let field = |name: &str| {
                it.get(name)
                    .map_or(String::new(), |it| format!("={}", items(it)))
            };
            let (publish, subscribe) = (items(&it["publish"]), items(&it["subscribe"]));
            let root = text(&it["root"]);
            all.push((
                "claims",
                delegate(
                    [&root, &publish, &subscribe],
                    [&root, &publish, &subscribe],
                    &root,
                ),
            ));
            let fields = ["put", "get", "publish", "subscribe"].map(field);
            let number = |name: &str| it[name].as_u64().map_or(String::new(), |it| it.to_string());
            all.push((
                "wire",
                format!("{}\n\n\n{}", fields.join("\n"), number("exp")),
            ));
        }
    }
    for case in each("grants") {
        let it = &case["grant"];
        let there = |name: &str| {
            it[name]
                .as_str()
                .map_or(String::new(), |it| format!("={it}"))
        };
        let nanos = |name: &str| {
            let nanos = it[name]
                .as_u64()
                .and_then(|it| it.checked_mul(1_000_000_000));
            nanos.map_or(String::new(), |it| it.to_string())
        };
        let lists = ["publish", "subscribe", "dial", "accept"].map(|name| items(&it[name]));
        let grant = [
            lists.join("\n"),
            there("root"),
            pairs(&it["mounts"]),
            nanos("expires"),
            nanos("revalidate"),
            there("tier"),
            there("label"),
            pairs(&it["metadata"]),
            "1735689600000000000".to_string(),
        ];
        all.push(("grant", grant.join("\n")));
        let peer = it["peer"]
            .as_bool()
            .map_or("", |it| if it { "true" } else { "false" });
        all.push(("wire", format!("\n\n\n\n{}\n{peer}", text(&it["link"]))));
    }
    all.sort();
    all.dedup();
    all
}

/// The most prefixes that moq-auth takes in one list.
const LIMIT: usize = 1024;

/// A list of that many prefixes, none beneath another.
fn distinct(count: usize) -> String {
    let digit = |it: usize| char::from_digit(it as u32, 36).expect("a digit");
    (0..count)
        .map(|it| format!("{}{},", digit(it / 36), digit(it % 36)))
        .collect()
}

/// Each list that moq-auth bounds, with as many prefixes as it takes and with one more.
pub fn limits() -> Vec<(&'static str, String)> {
    let mut all = Vec::new();
    for count in [LIMIT, LIMIT + 1] {
        for field in 0..4 {
            let line = "\n".repeat(field);
            // A document's are counted as they are listed, and a grant's as what is left of them.
            all.push(("wire", format!("{line}={}", "a,".repeat(count))));
            all.push(("grant", format!("{line}{}", distinct(count))));
        }
        all.push(("grant", "a,".repeat(count)));
    }
    all
}

struct Pick<'a>(&'a mut Pcg64Mcg);

impl Pick<'_> {
    fn below(&mut self, count: usize) -> usize {
        self.0.random_range(0..count)
    }

    fn of<'a>(&mut self, all: &[&'a str]) -> &'a str {
        all[self.below(all.len())]
    }

    /// Mostly a path of a few names, and now and then anything.
    fn path(&mut self) -> String {
        let mut text = String::new();
        for index in 0..self.below(5) {
            if index > 0 {
                text.push('/');
            }
            text.push_str(self.of(&["a", "a", "b", "ab", ".a", r"a\/b", r"\\", "é"]));
        }
        if self.below(6) == 0 {
            text.push_str(self.of(&["/", "/**", "**", "*", r"\", r"\/", "//a", "/a/**"]));
        }
        if self.below(80) == 0 {
            // At the limit of the segments, or past it.
            text = vec!["a"; 30 + self.below(5)].join("/") + &text;
        }
        if self.below(200) == 0 {
            // The same of the bytes.
            text = "a".repeat(4090 + self.below(10)) + &text;
        }
        text
    }

    fn list(&mut self) -> String {
        if self.below(4000) == 0 {
            // At the limit of the prefixes, or past it, whether they are one or many.
            let count = LIMIT - 2 + self.below(5);
            return if self.below(2) == 0 {
                "a,".repeat(count)
            } else {
                distinct(count)
            };
        }
        (0..self.below(5)).map(|_| self.path() + ",").collect()
    }

    fn number(&mut self) -> String {
        let small = self.0.random_range(0..4_u64);
        let second = 1_000_000_000_u64;
        let number = match self.below(12) {
            0 => return String::new(),
            1 => small,
            2 => u64::MAX - small,
            3 => (1 << 53) - 2 + small,
            4 => (u64::MAX / second).wrapping_add(small).wrapping_sub(2),
            5..=8 => {
                (small * second + small * second / 2 + self.0.random_range(0..4)).wrapping_sub(2)
            }
            9 => self.0.random_range(0..100 * second),
            10 => small * second,
            _ => self.0.random_range(0..=u64::MAX),
        };
        number.to_string()
    }

    /// Whole microseconds. A jitter in thousandths of those is whole nanoseconds, while moq-auth's `f64` may round half of
    /// one to the other side.
    fn cadence(&mut self) -> String {
        match self.number().parse::<u64>() {
            Ok(number) => (number / 1000 * 1000).to_string(),
            Err(_) => String::new(),
        }
    }

    /// Characters that names, tiers and metadata take or refuse.
    fn name(&mut self) -> String {
        let of = [
            "a", "z", "0", "-", "_", ".", "/", "A", " ", "\t", "~", "\u{7f}", "é", "peer",
            "upstream", "\u{85}",
        ];
        let plain = self.below(4) > 0;
        let count = if self.below(30) == 0 {
            30 + self.below(100)
        } else {
            self.below(6)
        };
        (0..count)
            .map(|_| {
                if plain {
                    self.of(&of[..5])
                } else {
                    self.of(&of)
                }
            })
            .collect()
    }

    fn there(&mut self, text: String) -> String {
        if self.below(3) == 0 {
            String::new()
        } else {
            format!("={text}")
        }
    }

    fn pairs(&mut self, names: bool) -> String {
        let count = if self.below(60) == 0 {
            60 + self.below(10)
        } else {
            self.below(3)
        };
        let mut all = String::new();
        for index in 0..count {
            let (mut key, mut value) = if names {
                (self.name(), self.name())
            } else {
                (self.path(), self.path())
            };
            if count > 3 {
                (key, value) = (format!("{key}{index}"), String::new());
            } else if names && self.below(40) == 0 {
                value = "a".repeat(4080 + self.below(20));
            }
            all.push_str(&format!("{key}={value},"));
        }
        all
    }

    fn claims(&mut self) -> String {
        let lists: Vec<String> = (0..4).map(|_| self.list()).collect();
        let root = self.path();
        // Often what overlaps, or the interesting cases are rare.
        let (claimed, path) = match self.below(3) {
            0 => (root.clone(), root.clone()),
            1 => (self.path(), root.clone()),
            _ => (self.path(), self.path()),
        };
        delegate(
            [&root, &lists[0], &lists[1]],
            [&claimed, &lists[2], &lists[3]],
            &path,
        )
    }

    fn grant(&mut self) -> String {
        let mut lines: Vec<String> = (0..4).map(|_| self.list()).collect();
        let root = self.path();
        lines.push(self.there(root));
        lines.push(self.pairs(false));
        lines.extend([self.number(), self.number()]);
        let (tier, label) = (self.name(), self.path());
        lines.extend([self.there(tier), self.there(label)]);
        lines.extend([self.pairs(true), self.number()]);
        lines.join("\n")
    }

    fn wire(&mut self) -> String {
        let mut lines = Vec::new();
        for _ in 0..4 {
            let list = self.list();
            lines.push(if self.below(2) == 0 {
                String::new()
            } else {
                format!("={list}")
            });
        }
        lines.push(self.of(&["", "peer", "upstream"]).to_string());
        lines.push(self.of(&["", "true", "false"]).to_string());
        lines.extend((0..4).map(|_| self.number()));
        lines.join("\n")
    }

    fn lease(&mut self) -> String {
        let (expires, cadence) = (self.number(), self.cadence());
        let mut lines = vec![format!(
            "{expires} {cadence} {} {}",
            self.number(),
            self.number()
        )];
        for _ in 0..self.below(12) {
            lines.push(match self.below(12) {
                0..=3 => format!("after {}", self.number()),
                4 | 5 => "due".to_string(),
                6 => format!("failed {}", self.below(501)),
                7 => "ask".to_string(),
                8 => "immediate".to_string(),
                9 | 10 => format!("renew {} {}", self.number(), self.cadence()),
                _ => match self.below(3) {
                    0 => format!(
                        "close {} {}",
                        self.of(&["done", "forbidden", "expired", "narrowed"]),
                        self.below(9)
                    ),
                    1 => format!("forbid {}", self.of(&["plan", "Plan", ""])),
                    _ => format!(
                        "refuse {} {}",
                        self.of(&["forbidden", "expired", "malformed", "limit", "refused"]),
                        self.of(&["plan", "Plan", ""])
                    ),
                },
            });
        }
        lines.join("\n")
    }
}

pub fn random(target: &str, random: &mut Pcg64Mcg) -> String {
    let mut pick = Pick(random);
    match target {
        "claims" => pick.claims(),
        "text" => {
            if pick.below(2) == 0 {
                pick.path()
            } else {
                pick.name()
            }
        }
        "grant" => pick.grant(),
        "wire" => pick.wire(),
        _ => pick.lease(),
    }
}
