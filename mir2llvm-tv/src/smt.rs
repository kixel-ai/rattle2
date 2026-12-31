//! Asks Z3 and Bitwuzla whether a goal follows from facts. Both get every question, and the first that answers wins.
//!
//! A question has only the facts that share an unknown with the goal, and numbers its unknowns in the order in which they come. So two
//! functions that ask the same get one answer.

use crate::term::{Arithmetic, Count, Float, Node, Op, T, Terms, mask};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Read, Write as _};
use std::num::NonZeroUsize;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::Duration;

#[cfg(test)]
mod test;

/// Whether the facts and the opposite of a goal have a solution.
#[derive(Clone, Debug)]
pub struct Question {
    /// Everything but `(check-sat)`.
    pub text: String,
    /// The terms that its unknowns stand for, by their numbers.
    pub unknowns: Vec<T>,
}

impl Question {
    /// All that a solver has to read. If there is a solution, it can also ask for the numbers in one.
    pub fn script(&self, asks_numbers: bool) -> String {
        let mut text = String::new();
        let asks_numbers = asks_numbers && !self.unknowns.is_empty();
        if asks_numbers {
            text.push_str("(set-option :produce-models true)\n");
        }
        let _ = write!(text, "(set-logic ALL)\n{}(check-sat)\n", self.text);
        if asks_numbers {
            let _ = writeln!(text, "(get-value ({}))", self.names().join(" "));
        }
        text
    }

    /// What its text calls the unknowns.
    fn names(&self) -> Vec<String> {
        let all = 0..self.unknowns.len();
        all.map(|it| format!("x{it}")).collect()
    }
}

/// A number for each unknown, or why the solver gave none.
pub type Model = Result<Vec<String>, String>;

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// Who proved it.
    Proved(Solver),
    /// Who found numbers for which it is wrong, and those.
    Refuted(Solver, Model),
    /// Neither gave an answer in time.
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Solver {
    Z3,
    Bitwuzla,
}

struct Writer<'t> {
    terms: &'t Terms,
    text: String,
    /// The name of each term that is written.
    names: HashMap<T, String>,
    unknowns: Vec<T>,
    functions: HashSet<String>,
    next: usize,
    runs: HashMap<T, Run>,
    /// The names of those unknowns, by their first loads.
    whole: HashMap<T, String>,
}

/// Bytes that several loads read, some of them twice. They are one unknown.
#[derive(Clone, Copy)]
struct Run {
    /// The first of these loads.
    of: T,
    bits: u32,
    /// Where this load is in it.
    low: u32,
}

/// The loads of one address that share bytes with others.
fn runs(terms: &Terms, atoms: &HashSet<T>) -> HashMap<T, Run> {
    let mut by_address: HashMap<_, Vec<(i64, i64, T)>> = HashMap::new();
    for &it in atoms {
        if let Node::Load(space, address, offset) = *terms.node(it) {
            let end = offset + i64::from(terms.width(it) / 8);
            by_address
                .entry((space, address))
                .or_default()
                .push((offset, end, it));
        }
    }
    let mut found = HashMap::new();
    for mut all in by_address.into_values() {
        all.sort_unstable();
        let mut left = &all[..];
        while let Some(&(start, first_end, of)) = left.first() {
            let mut end = first_end;
            let mut count = 1;
            while let Some(it) = left.get(count).filter(|it| it.0 < end) {
                end = end.max(it.1);
                count += 1;
            }
            if count > 1 {
                for &(offset, _, it) in &left[..count] {
                    let run = Run {
                        of,
                        bits: 8 * (end - start) as u32,
                        low: 8 * (offset - start) as u32,
                    };
                    found.insert(it, run);
                }
            }
            left = &left[count..];
        }
    }
    found
}

/// What a term's node is made of.
fn parts(node: &Node) -> Vec<T> {
    match node {
        Node::Constant(_) | Node::Variable(_) | Node::Address(_) => Vec::new(),
        // It is an unknown of its own, whatever its address is. That leaves more solutions, so a proof stays one.
        Node::Load(..) => Vec::new(),
        Node::Unknown(_, all) | Node::Concat(all) | Node::Float(_, all) => all.clone(),
        Node::Sum(all, _) => all.iter().map(|it| it.0).collect(),
        Node::Binary(_, a, b)
        | Node::Overflows(_, _, a, b)
        | Node::Equal(a, b)
        | Node::Less(_, a, b) => vec![*a, *b],
        Node::Extract(a, _) | Node::SignExtend(a) | Node::Count(_, a) => vec![*a],
        Node::If(a, b, c) => vec![*a, *b, *c],
    }
}

fn is_unknown(node: &Node) -> bool {
    matches!(node, Node::Variable(_) | Node::Address(_) | Node::Load(..))
}

/// The unknowns in a term.
pub fn unknowns(terms: &Terms, it: T) -> Vec<T> {
    let (mut seen, mut left, mut found) = (HashSet::new(), vec![it], Vec::new());
    while let Some(it) = left.pop() {
        if seen.insert(it) {
            let node = terms.node(it);
            if is_unknown(node) {
                found.push(it);
            }
            left.extend(parts(node));
        }
    }
    found
}

fn literal(value: u128, width: u32) -> String {
    match width % 4 {
        0 => format!("#x{value:0digits$x}", digits = width as usize / 4),
        _ => format!("#b{value:0digits$b}", digits = width as usize),
    }
}

impl Writer<'_> {
    fn name(&mut self, it: T) -> String {
        let mut left = vec![(it, false)];
        while let Some((it, is_ready)) = left.pop() {
            if self.names.contains_key(&it) {
                continue;
            }
            let node = self.terms.node(it).clone();
            let width = self.terms.width(it);
            if is_unknown(&node) {
                let name = match self.runs.get(&it).copied() {
                    None => self.unknown(it, width),
                    Some(run) => {
                        let whole = match self.whole.get(&run.of) {
                            Some(it) => it.clone(),
                            None => self.unknown(run.of, run.bits),
                        };
                        self.whole.insert(run.of, whole.clone());
                        let high = run.low + width - 1;
                        format!("((_ extract {high} {}) {whole})", run.low)
                    }
                };
                self.names.insert(it, name);
            } else if is_ready || parts(&node).is_empty() {
                let text = self.expression(&node, width);
                let name = match node {
                    Node::Constant(_) => text,
                    _ => {
                        self.next += 1;
                        let name = format!("t{}", self.next);
                        let _ = writeln!(
                            self.text,
                            "(define-fun {name} () (_ BitVec {width}) {text})"
                        );
                        name
                    }
                };
                self.names.insert(it, name);
            } else {
                left.push((it, true));
                left.extend(parts(&node).into_iter().rev().map(|it| (it, false)));
            }
        }
        self.names[&it].clone()
    }

    fn unknown(&mut self, it: T, width: u32) -> String {
        let name = format!("x{}", self.unknowns.len());
        let _ = writeln!(self.text, "(declare-const {name} (_ BitVec {width}))");
        self.unknowns.push(it);
        name
    }

    fn of(&self, it: &T) -> &str {
        &self.names[it]
    }

    /// The parts have names already.
    fn expression(&mut self, node: &Node, width: u32) -> String {
        let bit = |condition: String| format!("(ite {condition} #b1 #b0)");
        match node {
            Node::Constant(value) => literal(*value, width),
            Node::Variable(_) | Node::Address(_) | Node::Load(..) => String::new(),
            Node::Unknown(name, all) => self.function(name, all, width),
            Node::Float(op, all) => self.function(name_of(*op), all, width),
            Node::Sum(all, constant) => {
                let mut sum = String::new();
                for (it, factor) in all {
                    let own = match *factor {
                        1 => self.of(it).to_string(),
                        _ => format!("(bvmul {} {})", self.of(it), literal(*factor, width)),
                    };
                    sum = match sum.is_empty() {
                        true => own,
                        false => format!("(bvadd {sum} {own})"),
                    };
                }
                match constant {
                    0 => sum,
                    _ => format!("(bvadd {sum} {})", literal(*constant, width)),
                }
            }
            Node::Binary(op, a, b) => {
                let name = match op {
                    Op::Mul => "bvmul",
                    Op::UDiv => "bvudiv",
                    Op::SDiv => "bvsdiv",
                    Op::URem => "bvurem",
                    Op::SRem => "bvsrem",
                    Op::And => "bvand",
                    Op::Or => "bvor",
                    Op::Xor => "bvxor",
                    Op::Shl => "bvshl",
                    Op::LShr => "bvlshr",
                    Op::AShr => "bvashr",
                };
                format!("({name} {} {})", self.of(a), self.of(b))
            }
            Node::Overflows(how, is_signed, a, b) => {
                let name = match (how, is_signed) {
                    (Arithmetic::Add, false) => "bvuaddo",
                    (Arithmetic::Add, true) => "bvsaddo",
                    (Arithmetic::Sub, false) => "bvusubo",
                    (Arithmetic::Sub, true) => "bvssubo",
                    (Arithmetic::Mul, false) => "bvumulo",
                    (Arithmetic::Mul, true) => "bvsmulo",
                };
                bit(format!("({name} {} {})", self.of(a), self.of(b)))
            }
            Node::Extract(a, low) => {
                format!("((_ extract {} {low}) {})", low + width - 1, self.of(a))
            }
            // SMT-LIB has the highest first.
            Node::Concat(all) => {
                let mut whole = String::new();
                for it in all {
                    whole = match whole.is_empty() {
                        true => self.of(it).to_string(),
                        false => format!("(concat {} {whole})", self.of(it)),
                    };
                }
                whole
            }
            Node::SignExtend(a) => {
                let more = width - self.terms.width(*a);
                format!("((_ sign_extend {more}) {})", self.of(a))
            }
            Node::If(a, b, c) => {
                format!("(ite (= {} #b1) {} {})", self.of(a), self.of(b), self.of(c))
            }
            Node::Equal(a, b) => bit(format!("(= {} {})", self.of(a), self.of(b))),
            Node::Less(is_signed, a, b) => {
                let name = if *is_signed { "bvslt" } else { "bvult" };
                bit(format!("({name} {} {})", self.of(a), self.of(b)))
            }
            Node::Count(what, a) => {
                let own = self.of(a);
                let at = |it: u32| format!("((_ extract {it} {it}) {own})");
                let mut text = match what {
                    Count::Ones => literal(0, width),
                    _ => literal(width.into(), width),
                };
                for step in 0..width {
                    text = match what {
                        Count::Ones => {
                            let more = width - 1;
                            format!("(bvadd {text} ((_ zero_extend {more}) {}))", at(step))
                        }
                        // The last one that is written decides first.
                        Count::Leading => {
                            let count = literal((width - 1 - step).into(), width);
                            format!("(ite (= {} #b1) {count} {text})", at(step))
                        }
                        Count::Trailing => {
                            let step = width - 1 - step;
                            let count = literal(step.into(), width);
                            format!("(ite (= {} #b1) {count} {text})", at(step))
                        }
                    };
                }
                text
            }
        }
    }

    /// A function that nothing is known of. What holds for all of them holds for the real one.
    fn function(&mut self, name: &str, all: &[T], width: u32) -> String {
        let widths: Vec<u32> = all.iter().map(|&it| self.terms.width(it)).collect();
        let mut full = format!("{}_{width}", name.replace([' ', '.'], "_"));
        for it in &widths {
            let _ = write!(full, "_{it}");
        }
        if self.functions.insert(full.clone()) {
            let own: Vec<String> = widths.iter().map(|it| format!("(_ BitVec {it})")).collect();
            let _ = writeln!(
                self.text,
                "(declare-fun {full} ({}) (_ BitVec {width}))",
                own.join(" ")
            );
        }
        let own: Vec<&str> = all.iter().map(|it| self.of(it)).collect();
        format!("({full} {})", own.join(" "))
    }
}

fn name_of(op: Float) -> &'static str {
    match op {
        Float::Add => "f_add",
        Float::Sub => "f_sub",
        Float::Mul => "f_mul",
        Float::Div => "f_div",
        Float::Rem => "f_rem",
        Float::MulAdd => "f_mul_add",
        Float::Sqrt => "f_sqrt",
        Float::Equal => "f_equal",
        Float::Less => "f_less",
        Float::LessOrEqual => "f_less_or_equal",
        Float::IsNan => "f_is_nan",
        Float::OfUnsigned => "f_of_unsigned",
        Float::OfSigned => "f_of_signed",
        Float::Convert => "f_convert",
        Float::ToUnsigned => "f_to_unsigned",
        Float::ToSigned => "f_to_signed",
    }
}

/// Whether the goal follows from the facts, of which it takes those that say something of the goal's unknowns.
pub fn question(terms: &Terms, facts: &[T], goal: T) -> Question {
    let mut left: Vec<(T, Vec<T>)> = facts.iter().map(|&it| (it, unknowns(terms, it))).collect();
    let mut own = unknowns(terms, goal);
    let loads = same_places(terms, &mut own);
    own.sort_unstable();
    let atoms = left
        .iter()
        .flat_map(|it| &it.1)
        .chain(&own)
        .copied()
        .collect();
    let runs = runs(terms, &atoms);
    // Loads that share bytes count as one.
    let one = |it: T| runs.get(&it).map_or(it, |run| run.of);
    for (_, own) in &mut left {
        own.iter_mut().for_each(|it| *it = one(*it));
    }
    let mut reached: HashSet<T> = own.into_iter().map(one).collect();
    let mut used = Vec::new();
    loop {
        let before = left.len();
        left.retain(|(fact, own)| {
            // One about nothing is a contradiction, or it wouldn't be here.
            if !own.is_empty() && !own.iter().any(|it| reached.contains(it)) {
                return true;
            }
            reached.extend(own);
            used.push(*fact);
            false
        });
        if left.len() == before {
            break;
        }
    }
    let mut writer = Writer {
        terms,
        text: String::new(),
        names: HashMap::new(),
        unknowns: Vec::new(),
        functions: HashSet::new(),
        next: 0,
        runs,
        whole: HashMap::new(),
    };
    let goal = writer.name(goal);
    let _ = writeln!(writer.text, "(assert (= {goal} #b0))");
    for fact in used {
        let fact = writer.name(fact);
        let _ = writeln!(writer.text, "(assert (= {fact} #b1))");
    }
    for (one, other) in loads {
        let (Node::Load(_, a, from), Node::Load(_, b, to)) = (terms.node(one), terms.node(other))
        else {
            continue;
        };
        let width = terms.width(*a);
        let (one, other) = (writer.name(one), writer.name(other));
        let (a, b) = (writer.name(*a), writer.name(*b));
        let (from, to) = [from, to]
            .map(|it| literal(*it as u128 & mask(width), width))
            .into();
        let _ = writeln!(
            writer.text,
            "(assert (=> (= (bvadd {a} {from}) (bvadd {b} {to})) (= {one} {other})))"
        );
    }
    Question {
        text: writer.text,
        unknowns: writer.unknowns,
    }
}

/// The most pairs of a goal's loads that a question says something of.
const PLACES: usize = 32;

/// Loads of the same memory whose addresses are other terms, which a solver may still find to be the same. Then their bytes are too.
/// Leaving one out only makes a goal harder.
///
/// Whether two addresses are the same depends on their unknowns, so it adds those. **They may be loads themselves**, whose addresses
/// can be the same too: an index that was read at an index that was read. Without those pairs a solver could take two values for one byte.
fn same_places(terms: &Terms, atoms: &mut Vec<T>) -> Vec<(T, T)> {
    let mut seen: HashSet<T> = atoms.iter().copied().collect();
    let mut found = Vec::new();
    let mut at = 0;
    // Those that the goal has itself come first.
    while at < atoms.len() {
        for before in 0..at {
            let (one, other) = (atoms[before], atoms[at]);
            if let (&Node::Load(space, a, _), &Node::Load(same, b, _)) =
                (terms.node(one), terms.node(other))
                && space == same
                && a != b
                && terms.width(one) == terms.width(other)
                && terms.width(a) == terms.width(b)
            {
                found.push((one, other));
                let inner = [a, b].into_iter().flat_map(|it| unknowns(terms, it));
                atoms.extend(inner.filter(|it| seen.insert(*it)));
                if found.len() == PLACES {
                    return found;
                }
            }
        }
        at += 1;
    }
    found
}

const SOLVERS: [Solver; 2] = [Solver::Z3, Solver::Bitwuzla];

fn command(solver: Solver, seconds: u64) -> Command {
    let mut command = match solver {
        Solver::Z3 => {
            let mut it = Command::new("z3");
            it.arg("-in").arg(format!("-t:{}", 1000 * seconds));
            it
        }
        Solver::Bitwuzla => {
            let mut it = Command::new("bitwuzla");
            it.arg("--time-limit-per")
                .arg((1000 * seconds).to_string())
                .args(["--lang", "smt2", "-m"]);
            it
        }
    };
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

/// The most that a message has of what a solver writes to its stderr.
const COMPLAINT: usize = 4096;

/// What a solver writes to its stderr. It reads all, so that the solver never waits for that, and keeps the start.
fn complaint(from: Option<impl Read>) -> String {
    let mut kept = Vec::new();
    if let Some(mut from) = from {
        let _ = from.by_ref().take(COMPLAINT as u64).read_to_end(&mut kept);
        let _ = std::io::copy(&mut from, &mut std::io::sink());
    }
    String::from_utf8_lossy(&kept).trim().to_string()
}

/// An error of a solver's with what it wrote to its stderr.
fn complains(why: &str, solver: Solver, complaint: &str) -> String {
    match complaint {
        "" => why.to_string(),
        _ => format!("{why}\n{solver:?} wrote to its stderr: {complaint}"),
    }
}

/// What one of them says of each, in the order in which it is asked.
enum Said {
    Line(Solver, String),
    Ended(Solver),
}

/// Both solvers at once on some questions. Bitwuzla starts with the last, so that they meet in the middle.
fn race(
    texts: &[&str],
    seconds: u64,
    solvers: &[Solver],
) -> Result<Vec<Option<(Solver, bool)>>, String> {
    let mut found = vec![None; texts.len()];
    let mut children = Vec::new();
    let mut threads = Vec::new();
    let mut complaints = Vec::new();
    let (sender, said) = mpsc::channel();
    let mut orders: HashMap<Solver, Vec<usize>> = HashMap::new();
    for &solver in solvers {
        let mut order: Vec<usize> = (0..texts.len()).collect();
        if solver == Solver::Bitwuzla {
            order.reverse();
        }
        let mut input = String::from("(set-logic ALL)\n");
        for &it in &order {
            let _ = write!(input, "(push 1)\n{}(check-sat)\n(pop 1)\n", texts[it]);
        }
        orders.insert(solver, order);
        let child = command(solver, seconds).spawn();
        let mut child = child.map_err(|it| {
            format!("can't run {solver:?}: {it}. `nix develop .#tv` has both solvers")
        })?;
        let (stdin, stdout) = (child.stdin.take(), child.stdout.take());
        let stderr = child.stderr.take();
        children.push((solver, child));
        complaints.push((solver, std::thread::spawn(move || complaint(stderr))));
        threads.push(std::thread::spawn(move || {
            // It fails if the solver is stopped, as the other has all answers.
            if let Some(mut it) = stdin {
                let _ = it.write_all(input.as_bytes());
            }
        }));
        let sender = sender.clone();
        threads.push(std::thread::spawn(move || {
            for line in stdout.into_iter().flat_map(|it| BufReader::new(it).lines()) {
                let Ok(line) = line else { break };
                if sender.send(Said::Line(solver, line)).is_err() {
                    break;
                }
            }
            let _ = sender.send(Said::Ended(solver));
        }));
    }
    drop(sender);
    let mut next: HashMap<Solver, usize> = HashMap::new();
    let mut error = None;
    let mut ended = HashSet::new();
    // Once one has tried all, the other only has to try what is still open.
    while found.iter().any(Option::is_none) && ended.is_empty() {
        // A solver doesn't always keep to its own limit. If neither says anything for this long, then all that is left stays open.
        match said.recv_timeout(Duration::from_secs(2 * seconds + 2)) {
            Ok(Said::Line(solver, line)) => {
                let at = next.entry(solver).or_default();
                let answer = match line.as_str() {
                    "sat" => Some(false),
                    "unsat" => Some(true),
                    "unknown" | "timeout" => None,
                    _ => {
                        error.get_or_insert(format!("{solver:?} said: {line}"));
                        break;
                    }
                };
                let Some(&question) = orders[&solver].get(*at) else {
                    break;
                };
                *at += 1;
                match (found[question], answer) {
                    (None, Some(it)) => found[question] = Some((solver, it)),
                    (Some((_, old)), Some(it)) if old != it => {
                        error.get_or_insert("the solvers contradict each other".to_string());
                        break;
                    }
                    _ => {}
                }
            }
            Ok(Said::Ended(solver)) => _ = ended.insert(solver),
            Err(_) => break,
        }
    }
    let is_open = found.iter().any(Option::is_none);
    for (solver, child) in &mut children {
        // One that has closed its stdout ends by itself, and how it does so says why.
        if !ended.contains(solver) {
            let _ = child.kill();
        }
        let status = child.wait();
        let count = next.get(solver).copied().unwrap_or_default();
        // The other has no answer either, and this one never tried. That isn't a goal that is too hard.
        if error.is_none() && is_open && ended.contains(solver) && count < texts.len() {
            let how = how_it_ended(status);
            let all = texts.len();
            error = Some(format!(
                "{solver:?} ended after {count} of {all} answers, {how}"
            ));
        }
    }
    for it in threads {
        let _ = it.join();
    }
    let complaints = complaints
        .into_iter()
        .map(|(solver, it)| (solver, it.join().unwrap_or_default()));
    let complaints: Vec<(Solver, String)> = complaints.collect();
    let left: Vec<usize> = (0..texts.len()).filter(|&it| found[it].is_none()).collect();
    let other = solvers.iter().find(|it| !ended.contains(it));
    if let (None, false, Some(&other)) = (&error, ended.is_empty(), other) {
        let tried = &orders[&other][..next.get(&other).copied().unwrap_or_default()];
        let left: Vec<usize> = left.into_iter().filter(|it| !tried.contains(it)).collect();
        let own: Vec<&str> = left.iter().map(|&it| texts[it]).collect();
        if !own.is_empty() {
            let answers = race(&own, seconds, &[other])?;
            left.into_iter()
                .zip(answers)
                .for_each(|(at, it)| found[at] = it);
        }
    }
    match error {
        Some(why) => Err(complaints
            .iter()
            .fold(why, |why, (solver, it)| complains(&why, *solver, it))),
        None => Ok(found),
    }
}

fn how_it_ended(status: std::io::Result<ExitStatus>) -> String {
    status.map_or_else(|it| it.to_string(), |it| it.to_string())
}

/// Numbers for which a goal is wrong.
fn model(question: &Question, solver: Solver, seconds: u64) -> Model {
    let names = question.names();
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let child = command(solver, seconds).spawn();
    let mut child = child.map_err(|it| format!("can't run {solver:?}: {it}"))?;
    if let Some(mut it) = child.stdin.take() {
        // If it fails, then the solver has ended, and says why below.
        let _ = it.write_all(question.script(true).as_bytes());
    }
    let output = child.wait_with_output().map_err(|it| it.to_string())?;
    values(&String::from_utf8_lossy(&output.stdout), &names).map_err(|why| {
        let how = how_it_ended(Ok(output.status));
        let why = format!("{solver:?} gave no numbers, {how}: {why}");
        complains(&why, solver, &complaint(Some(&output.stderr[..])))
    })
}

/// What a solver writes: a word or a list.
#[derive(Clone, Debug, PartialEq)]
enum Expression {
    Word(String),
    List(Vec<Expression>),
}

impl std::fmt::Display for Expression {
    fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Expression::Word(it) => to.write_str(it),
            Expression::List(all) => {
                let all: Vec<String> = all.iter().map(ToString::to_string).collect();
                write!(to, "({})", all.join(" "))
            }
        }
    }
}

/// Reads all of SMT-LIB's expressions in a text.
fn expressions(text: &str) -> Result<Vec<Expression>, String> {
    // The lists that have no end yet, after what is in none.
    let mut open = vec![Vec::new()];
    let mut left = text.chars().peekable();
    while let Some(first) = left.next() {
        let next = match first {
            it if it.is_whitespace() => continue,
            ';' => {
                left.by_ref().find(|it| *it == '\n');
                continue;
            }
            '(' => {
                open.push(Vec::new());
                continue;
            }
            ')' => match open.pop() {
                Some(it) if !open.is_empty() => Expression::List(it),
                _ => return Err("a list ends that has no start".into()),
            },
            // Text has `""` for a quote. As two words it still ends in the right place.
            '"' | '|' => {
                let mut word = String::from(first);
                loop {
                    let it = left.next().ok_or("a quoted word has no end")?;
                    word.push(it);
                    if it == first {
                        break;
                    }
                }
                Expression::Word(word)
            }
            _ => {
                let mut word = String::from(first);
                let is_in = |it: &char| !it.is_whitespace() && !"();\"|".contains(*it);
                while let Some(it) = left.next_if(is_in) {
                    word.push(it);
                }
                Expression::Word(word)
            }
        };
        let list = open.last_mut();
        list.ok_or("a list ends that has no start")?.push(next);
    }
    match open.pop() {
        Some(all) if open.is_empty() => Ok(all),
        _ => Err("a list has no end".into()),
    }
}

/// The numbers for these names in what a solver answers to `(check-sat)` and `(get-value ...)`.
fn values(text: &str, names: &[String]) -> Model {
    let all = expressions(text).map_err(|it| format!("{it}: {text}"))?;
    let [Expression::Word(answer), Expression::List(pairs)] = &all[..] else {
        return Err(format!("it said: {}", text.trim()));
    };
    if answer != "sat" {
        return Err(format!("it said: {}", text.trim()));
    }
    let mut found = HashMap::new();
    for it in pairs {
        if let Expression::List(pair) = it
            && let [Expression::Word(name), value] = &pair[..]
        {
            found.insert(name.as_str(), value.to_string());
        }
    }
    let value = |name: &String| {
        let it = found.remove(name.as_str());
        it.ok_or_else(|| format!("it has no {name}: {}", text.trim()))
    };
    names.iter().map(value).collect()
}

/// The most questions that one pair of processes gets, and the fewest that are worth another pair.
const BATCH: (usize, usize) = (200, 16);

/// How many pairs of solvers run at once.
const PAIRS: usize = 4;

fn pairs(jobs: Option<NonZeroUsize>) -> usize {
    let value = |name: &str| {
        std::env::var(name)
            .ok()
            .and_then(|it| it.parse::<usize>().ok())
            .filter(|it| *it > 0)
    };
    if let Some(jobs) = jobs.map(usize::from).or_else(|| value("SNEK_JOBS")) {
        return jobs.div_ceil(2);
    }
    ["QUEST_WORKERS", "CARGO_BUILD_JOBS"]
        .into_iter()
        .filter_map(value)
        .map(|it| (it / 2).max(1))
        .fold(PAIRS, usize::min)
}

/// Answers all of them, each within this time. An explicit job count takes
/// precedence over the environment, with one solver pair per two jobs.
pub fn solve(
    questions: &[Question],
    seconds: u64,
    jobs: Option<NonZeroUsize>,
) -> Result<Vec<Answer>, String> {
    let pairs = pairs(jobs);
    let batches: Vec<&[Question]> = questions
        .chunks(questions.len().div_ceil(pairs).clamp(BATCH.1, BATCH.0))
        .collect();
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..pairs.min(batches.len()) {
            scope.spawn(|| {
                while let Some(batch) = batches.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let index = batches.iter().position(|it| std::ptr::eq(*it, *batch));
                    let texts: Vec<&str> = batch.iter().map(|it| it.text.as_str()).collect();
                    let answers = race(&texts, seconds, &SOLVERS).map(|found| {
                        let each = found.into_iter().zip(*batch);
                        each.map(|(it, question)| match it {
                            Some((solver, true)) => Answer::Proved(solver),
                            Some((solver, false)) => {
                                Answer::Refuted(solver, model(question, solver, seconds))
                            }
                            None => Answer::Unknown,
                        })
                        .collect::<Vec<_>>()
                    });
                    if let Ok(mut done) = done.lock() {
                        done.push((index, answers));
                    }
                }
            });
        }
    });
    let mut done = done.into_inner().map_err(|it| it.to_string())?;
    done.sort_by_key(|it| it.0);
    let mut all = Vec::new();
    for (_, answers) in done {
        all.extend(answers?);
    }
    match all.len() == questions.len() {
        true => Ok(all),
        false => Err("a solver's thread stopped".into()),
    }
}
