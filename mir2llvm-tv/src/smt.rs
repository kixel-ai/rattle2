//! Asks Z3 and Bitwuzla whether a goal follows from facts. Both get every question, and the first that answers wins.
//!
//! A question has only the facts that share an unknown with the goal, and numbers its unknowns in the order in which they come. So two
//! functions that ask the same get one answer.

use crate::term::{Arithmetic, Count, Float, Node, Op, T, Terms};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Write as _};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, mpsc};

/// Whether the facts and the opposite of a goal have a solution.
#[derive(Clone, Debug)]
pub struct Question {
    /// Everything but `(check-sat)`.
    pub text: String,
    /// The terms that its unknowns stand for, by their numbers.
    pub unknowns: Vec<T>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// Who proved it.
    Proved(Solver),
    /// Who found numbers for which it is wrong, and those.
    Refuted(Solver, Vec<String>),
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
        Float::FitsUnsigned => "f_fits_unsigned",
        Float::FitsSigned => "f_fits_signed",
    }
}

/// Whether the goal follows from the facts, of which it takes those that say something of the goal's unknowns.
pub fn question(terms: &Terms, facts: &[T], goal: T) -> Question {
    let mut left: Vec<(T, Vec<T>)> = facts.iter().map(|&it| (it, unknowns(terms, it))).collect();
    let own = unknowns(terms, goal);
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
    Question {
        text: writer.text,
        unknowns: writer.unknowns,
    }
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
        .stderr(Stdio::null());
    command
}

/// What one of them says of each, in the order in which it is asked.
enum Said {
    Line(Solver, String),
    Ended,
}

/// Both solvers at once on some questions. Bitwuzla starts with the last, so that they meet in the middle.
fn race(texts: &[&str], seconds: u64) -> Result<Vec<Option<(Solver, bool)>>, String> {
    let mut found = vec![None; texts.len()];
    let mut children = Vec::new();
    let mut threads = Vec::new();
    let (sender, said) = mpsc::channel();
    let mut orders: HashMap<Solver, Vec<usize>> = HashMap::new();
    for solver in SOLVERS {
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
        children.push(child);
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
            let _ = sender.send(Said::Ended);
        }));
    }
    drop(sender);
    let mut next: HashMap<Solver, usize> = HashMap::new();
    let mut error = None;
    let mut ended = 0;
    while found.iter().any(Option::is_none) && ended < SOLVERS.len() {
        match said.recv() {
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
            Ok(Said::Ended) => ended += 1,
            Err(_) => break,
        }
    }
    for child in &mut children {
        let _ = child.kill();
        let _ = child.wait();
    }
    for it in threads {
        let _ = it.join();
    }
    match error {
        Some(it) => Err(it),
        None => Ok(found),
    }
}

/// Numbers for which a goal is wrong.
fn model(question: &Question, solver: Solver, seconds: u64) -> Vec<String> {
    let names: Vec<String> = (0..question.unknowns.len())
        .map(|it| format!("x{it}"))
        .collect();
    if names.is_empty() {
        return Vec::new();
    }
    let input = format!(
        "(set-option :produce-models true)\n(set-logic ALL)\n{}(check-sat)\n(get-value ({}))\n",
        question.text,
        names.join(" ")
    );
    let Ok(mut child) = command(solver, seconds).spawn() else {
        return Vec::new();
    };
    if let Some(mut it) = child.stdin.take() {
        let _ = it.write_all(input.as_bytes());
    }
    let Ok(output) = child.wait_with_output() else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let mut values = Vec::new();
    for name in &names {
        let value = text
            .split(&format!("({name} "))
            .nth(1)
            .and_then(|it| it.split(')').next());
        values.push(value.unwrap_or("?").to_string());
    }
    values
}

/// The most questions that one pair of processes gets.
const BATCH: usize = 200;

/// How many pairs of solvers run at once.
const PAIRS: usize = 4;

/// Answers all of them, each within this time.
pub fn solve(questions: &[Question], seconds: u64) -> Result<Vec<Answer>, String> {
    let batches: Vec<&[Question]> = questions.chunks(BATCH).collect();
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..PAIRS.min(batches.len()) {
            scope.spawn(|| {
                while let Some(batch) = batches.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let index = batches.iter().position(|it| std::ptr::eq(*it, *batch));
                    let texts: Vec<&str> = batch.iter().map(|it| it.text.as_str()).collect();
                    let answers = race(&texts, seconds).map(|found| {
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
