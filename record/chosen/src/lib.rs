//! Which cases of a test Miri runs, where all would take it hours. `just miri-cases` picks the cheapest that reach the same
//! code, by [`choose.py`](../choose.py), and writes them to a list in Git. Every other target runs them all, and fails if the
//! list is of other cases.

#[cfg(test)]
mod test;

/// What `choose.py` builds the tests with. Only then do they read [`VARIABLE`], so that nothing else can leave a case out.
const IS_CHOOSING: bool = cfg!(mir2rs_choosing);

/// The cases to run in place of all, by index, with a comma between.
const VARIABLE: &str = "MIR2RS_CASES";

/// A list that `choose.py` wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
struct List {
    /// How to write it again.
    command: String,
    /// The hash of the recorded files that it was made from.
    recorded: String,
    /// How many cases there were.
    count: usize,
    /// The cases that Miri runs, by index, and where each of their lines starts.
    rows: Vec<(usize, Vec<usize>)>,
}

impl List {
    #[track_caller]
    fn new(text: &str) -> Self {
        let mut lines = text.lines().filter(|it| !it.starts_with('#'));
        let mut field = |name: &str| {
            let line = lines.next().and_then(|it| it.strip_prefix(name));
            let line =
                line.unwrap_or_else(|| panic!("a list of `just miri-cases` says its {name}"));
            line.trim().to_owned()
        };
        let (command, recorded, count) = (field("command"), field("recorded"), field("cases"));
        let number = |it: &str| it.parse::<usize>().expect("a number");
        let rows = lines.map(|it| {
            let mut words = it.split(' ');
            let index = number(words.next().expect("an index"));
            // The second is a hash of the input, by which `choose.py` finds the case again when others come before it.
            (index, words.skip(1).map(number).collect())
        });
        List {
            command,
            recorded,
            count: number(&count),
            rows: rows.collect(),
        }
    }

    /// What is wrong with the list, unless it is of these recorded files and of cases that start there.
    fn check(&self, recorded: &str, starts: &[Vec<usize>]) -> Result<(), String> {
        let problem = if (self.recorded.as_str(), self.count) != (recorded, starts.len()) {
            "the recorded cases or answers changed since Miri's cases were chosen"
        } else if self.rows.is_empty()
            || !self.rows.is_sorted_by(|one, next| one.0 < next.0)
            || self.rows.iter().any(|it| starts.get(it.0) != Some(&it.1))
        {
            "the list of Miri's cases isn't as it was written"
        } else {
            return Ok(());
        };
        Err(format!("{problem}, so run `{}`", self.command))
    }
}

/// A test's recorded cases: the lines of one or more files that have a line for each. With several `tables`, those of the next
/// come after those of the first.
///
/// All of them, but in Miri only those of `list`, which it finds without reading the others, as that would take it longer than
/// to run them. `about` says of a case what kind it is, and its input.
#[track_caller]
pub fn lines<const N: usize>(
    list: &str,
    tables: &[[&'static str; N]],
    about: impl Fn(&[&'static str; N]) -> (&'static str, &'static str),
) -> Vec<[&'static str; N]> {
    if cfg!(miri) {
        let rows = List::new(list).rows;
        return rows.iter().map(|it| at(tables, &it.1)).collect();
    }
    let (mut all, mut starts) = (Vec::new(), Vec::new());
    // How long the files of the tables before are.
    let mut before = [0; N];
    for files in tables {
        let counts = files.map(|it| it.lines().count());
        let count = counts.first().copied().unwrap_or(0);
        assert_eq!(counts, [count; N], "each file has a line for each case");
        let mut columns = files.map(str::lines);
        for _ in 0..count {
            let case = columns.each_mut().map(|it| it.next().expect("a line"));
            let start =
                |it: usize| before[it] + case[it].as_ptr().addr() - files[it].as_ptr().addr();
            starts.push((0..N).map(start).collect());
            all.push(case);
        }
        for (before, file) in before.iter_mut().zip(files) {
            *before += file.len();
        }
    }
    run(list, &hash(tables.as_flattened()), all, &starts, |_, it| {
        let (kind, input) = about(it);
        format!("{} {kind} {input}", input.len())
    })
}

/// The same for cases that a test makes itself, and not from a file. `size` says how large one is.
#[track_caller]
pub fn made<T>(list: &str, all: impl IntoIterator<Item = T>, size: impl Fn(&T) -> usize) -> Vec<T> {
    let all = all.into_iter();
    if cfg!(miri) {
        let rows = List::new(list).rows;
        return picked(all, rows.iter().map(|it| it.0));
    }
    let all: Vec<T> = all.collect();
    let starts = vec![Vec::new(); all.len()];
    run(list, &hash(&[]), all, &starts, |index, it| {
        format!("{}  {index}", size(it))
    })
}

/// The script and the input of a line that has those and the answer.
pub fn of_script(line: &[&'static str; 1]) -> (&'static str, &'static str) {
    let mut parts = line[0].split(' ');
    let mut part = || parts.next().unwrap_or("");
    (part(), part())
}

/// The cases that run elsewhere than in Miri: all, once the list is checked. For `choose.py` it is those that it asks for, and if
/// it asks for none, this says what it has to know of all: where each starts, and `about`, its size, kind and input.
#[track_caller]
fn run<T>(
    list: &str,
    recorded: &str,
    all: Vec<T>,
    starts: &[Vec<usize>],
    about: impl Fn(usize, &T) -> String,
) -> Vec<T> {
    if !IS_CHOOSING {
        if let Err(problem) = List::new(list).check(recorded, starts) {
            panic!("{problem}");
        }
        return all;
    }
    if let Ok(wanted) = std::env::var(VARIABLE) {
        let wanted = wanted.split(',').filter(|it| !it.is_empty());
        return picked(
            all.into_iter(),
            wanted.map(|it| it.parse().expect("a number")),
        );
    }
    println!("\nrecorded {recorded}");
    for (index, (it, starts)) in all.iter().zip(starts).enumerate() {
        let starts: String = starts.iter().map(|it| format!(" {it}")).collect();
        println!("case {}:{starts}", about(index, it));
    }
    Vec::new()
}

/// The lines that start there, where `lines` counts on through the files of all tables.
#[track_caller]
fn at<const N: usize>(tables: &[[&'static str; N]], starts: &[usize]) -> [&'static str; N] {
    std::array::from_fn(|column| {
        let mut start = starts[column];
        for files in tables {
            if let Some(line) = files[column].get(start..).and_then(|it| it.lines().next()) {
                return line;
            }
            start -= files[column].len();
        }
        panic!("no file has a line at {}", starts[column])
    })
}

/// Those at these indices, which are in order.
#[track_caller]
fn picked<T>(mut all: impl Iterator<Item = T>, indices: impl Iterator<Item = usize>) -> Vec<T> {
    let mut next = 0;
    let picked = indices.map(|index| {
        let skipped = index.checked_sub(next).expect("indices in order");
        next = index + 1;
        all.nth(skipped).expect("a case at each index")
    });
    picked.collect()
}

/// FNV-1a of these texts and their lengths.
fn hash(texts: &[&str]) -> String {
    let add = |hash: u64, bytes: &[u8]| {
        bytes.iter().fold(hash, |hash, it| {
            (hash ^ u64::from(*it)).wrapping_mul(0x100_0000_01b3)
        })
    };
    let hash = texts.iter().fold(0xcbf2_9ce4_8422_2325, |hash, it| {
        let len = u64::try_from(it.len()).expect("64 bits");
        add(add(hash, &len.to_le_bytes()), it.as_bytes())
    });
    format!("{hash:016x}")
}
