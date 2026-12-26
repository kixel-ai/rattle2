//! What both are asked, as `rattle/snek_standing/src/replay.rt` reads it, and what they answer, as text.

use crate::crates::{Subject, made_again, proving, tells};
use crate::ledger::{Standing, settle, standing};
use crate::plan::{Aim, Claim, Kind, Mode, Plan, StepId};
use crate::run::{Run, World, even};
use crate::session::State;
use crate::simulate::Random;
use crate::transcript::Transcript;
use snek::Digest;
use snek::explain::{Record, Was, Why, record};

/// The stack that `snek` gives foreign code if nothing says how much.
const STACK: u32 = 1 << 20;
/// What is said of a plan that claims what its steps can't show.
const WRONG: &str = "wrong";

/// A session that is over, and what it is asked.
pub struct Question<'a> {
    run: Run<'a>,
    /// What comes before what the session was told.
    head: Vec<u8>,
    wanted: Vec<String>,
}

fn flag(transcript: &mut Transcript<'_>, it: bool) {
    transcript.bytes.push(it.into());
}

fn digest(transcript: &mut Transcript<'_>, it: Digest) {
    transcript.bytes.extend(it.as_bytes());
}

fn stack(transcript: &mut Transcript<'_>, bytes: u32) {
    assert_eq!(bytes % 4096, 0);
    transcript.number(usize::try_from(bytes / 4096).expect("few"));
}

fn number_of(it: Was) -> u8 {
    let all = [
        Was::Proven,
        Was::Conditional,
        Was::Tested,
        Was::Trial,
        Was::Failed,
    ];
    let at = all.iter().position(|other| *other == it);
    u8::try_from(at.expect("a new word")).expect("few")
}

impl<'a> Question<'a> {
    /// Takes a run that is over, whose transcript had this many bytes before it began.
    pub fn new(mut run: Run<'a>, start: usize) -> Self {
        let events = run.transcript.bytes.split_off(start);
        // The Rattle is told how each step is called, and what the shell found wrong with its entry.
        for (id, step) in run.plan.steps() {
            run.transcript.text(&step.name());
            flag(&mut run.transcript, step.kind == Kind::Trial);
            let damage = run.session.damage(id);
            flag(&mut run.transcript, damage.is_some());
            damage.iter().for_each(|it| run.transcript.text(it));
        }
        let head = std::mem::replace(&mut run.transcript.bytes, events);
        Question {
            run,
            head,
            wanted: Vec::new(),
        }
    }

    pub fn plan(&self) -> &'a Plan {
        self.run.plan
    }

    pub fn state(&self, id: StepId) -> &State {
        self.run.session.state(id)
    }

    /// What `snek` shows of a claim.
    pub fn settled(&self, aim: &Aim) -> Standing {
        settle(&self.run.session, aim).unwrap_or(Standing::Failed {
            steps: Vec::new(),
            blocked: Vec::new(),
        })
    }

    /// What `snek` knows of a claim with this record.
    pub fn known(&self, aim: &Aim, last: Option<&Record>) -> Standing {
        standing(&self.run.session, aim, last).unwrap_or(Standing::Failed {
            steps: Vec::new(),
            blocked: Vec::new(),
        })
    }

    fn claim(&mut self, tag: u8, aim: &Aim, of: &Subject, role: Option<&Mode>) {
        let to = &mut self.run.transcript;
        to.bytes.push(tag);
        tells(to, of);
        match role {
            None => to.bytes.push(0),
            Some(Mode::Linked(it)) => {
                to.bytes.push(1);
                to.text(&it.image);
                to.number(it.sources.len());
                for (path, hash) in &it.sources {
                    to.text(path);
                    digest(to, *hash);
                    flag(to, false);
                }
                to.text(&it.axioms.0);
                flag(to, it.axioms.1.is_some());
                it.axioms.1.iter().for_each(|it| digest(to, *it));
                stack(to, it.stack);
            }
            Some(Mode::Joined { image, axioms }) => {
                to.bytes.push(2);
                digest(to, *image);
                stack(to, STACK);
                to.texts(axioms.as_ref().expect("its axioms"));
            }
            _ => panic!("no role"),
        }
        to.aim(aim);
    }

    /// What the Rattle has to say if `snek` shows this: the same, or that the plan isn't the one for these crates.
    fn checked(&self, shown: &Standing, aim: &Aim, of: &Subject, role: Option<&Mode>) -> String {
        let same = |modes: &[Mode]| made_again(self.plan(), aim, of, modes);
        match shown {
            Standing::Proven(_) if same(&proving(of)).is_none() => WRONG.to_owned(),
            Standing::Conditional(it) => {
                let role = role.cloned().unwrap_or(Mode::Prove { executable: None });
                match same(&[role]) {
                    // The plan may name others, which the Rattle doesn't ask.
                    Some(Claim::Conditional { foreign, .. }) => {
                        format!("conditional {foreign:?} {:?}", it.list())
                    }
                    _ => WRONG.to_owned(),
                }
            }
            Standing::Failed { steps, blocked } if steps.is_empty() && blocked.is_empty() => {
                WRONG.to_owned()
            }
            _ => said(shown),
        }
    }

    /// Asks what this run shows of a claim, for these crates in this role. Returns whether the Rattle has to believe the plan.
    pub fn settles(&mut self, aim: &Aim, of: &Subject, role: Option<&Mode>) -> bool {
        self.claim(8, aim, of, role);
        let wanted = self.checked(&self.settled(aim), aim, of, role);
        let is_right = wanted != WRONG;
        self.wanted.push(wanted);
        is_right
    }

    /// Asks what is known of it, with this record of an earlier run.
    pub fn looks(&mut self, aim: &Aim, of: &Subject, role: Option<&Mode>, last: Option<&Record>) {
        self.claim(7, aim, of, role);
        self.last(last);
        let now = self.settled(aim);
        let wanted = self.checked(&now, aim, of, role);
        self.wanted.push(match now.is_good() || wanted == WRONG {
            true => wanted,
            false => said(&self.known(aim, last)),
        });
    }

    /// Asks for the record of this run, and says what `snek` writes.
    pub fn records(
        &mut self,
        aim: &Aim,
        was: Was,
        only: &[String],
        last: Option<&Record>,
        is_afresh: bool,
    ) -> Record {
        let to = &mut self.run.transcript;
        to.bytes.push(10);
        to.aim(aim);
        flag(to, is_afresh);
        to.bytes.push(number_of(was));
        to.texts(only);
        self.last(last);
        let made = record(&self.run.session, aim, was, only.to_vec(), last, is_afresh);
        self.wanted.push(format!("{made:?}"));
        made
    }

    /// Asks for the names in a list, if it is the one with this hash.
    pub fn names(&mut self, standing: Standing, list: &str) {
        let hash = match &standing {
            Standing::Conditional(it) => it.list(),
            _ => None,
        };
        let to = &mut self.run.transcript;
        to.bytes.push(9);
        flag(to, hash.is_some());
        hash.iter().for_each(|it| digest(to, *it));
        to.text(list);
        let named = match standing.named(list) {
            Ok(Standing::Conditional(it)) => Some(it.axioms().to_vec()),
            _ => None,
        };
        self.wanted.push(format!("names {named:?}"));
    }

    fn last(&mut self, last: Option<&Record>) {
        let to = &mut self.run.transcript;
        flag(to, last.is_some());
        let Some(it) = last else { return };
        to.bytes.push(number_of(it.was));
        to.texts(&it.only);
        to.number(it.steps.len());
        for one in &it.steps {
            to.text(&one.name);
            [one.toolchain, one.command, one.key]
                .iter()
                .for_each(|it| digest(to, *it));
            to.files(&one.inputs);
            flag(to, one.has_failed);
        }
    }

    /// What the Rattle says of a claim, whatever `snek` does. Nothing else was asked.
    pub fn verdict(mut self, aim: &Aim, of: &Subject, role: Option<&Mode>) -> String {
        self.claim(8, aim, of, role);
        let mut bytes = self.head;
        bytes.extend(&self.run.transcript.bytes);
        let out = snek_standing::replay(&bytes);
        let left = out.get(self.run.wanted.len()..).expect("the session's");
        let plan = self.run.plan;
        Answers { left, plan }.next(false, false)
    }

    /// Asks the Rattle all of it, and compares each answer.
    pub fn compare(self) {
        let mut bytes = self.head;
        bytes.extend(&self.run.transcript.bytes);
        let out = snek_standing::replay(&bytes);
        let (session, rest) = out
            .split_at_checked(self.run.wanted.len())
            .expect("the session's answers");
        assert_eq!(session, self.run.wanted, "of the session");
        let mut answers = Answers {
            left: rest,
            plan: self.run.plan,
        };
        for wanted in &self.wanted {
            let answer = answers.next(wanted.starts_with("Record"), wanted.starts_with("names"));
            assert_eq!(answer, *wanted);
        }
        assert!(answers.left.is_empty(), "{:?}", answers.left);
    }
}

fn said(it: &Standing) -> String {
    match it {
        Standing::Proven(it) => format!("proven {:?}", it.mir()),
        Standing::Conditional(it) => format!("conditional {:?} {:?}", it.foreign(), it.list()),
        Standing::Tested(it) => format!("tested {:?}", it.report()),
        Standing::Trial(_) => "trial".to_owned(),
        Standing::Stale(it) => format!("stale {:?} {} {:?}", it.was(), it.step(), it.changed()),
        Standing::Unproved => "unproved".to_owned(),
        Standing::Answered => "answered".to_owned(),
        Standing::Failed { steps, blocked } => format!("failed {steps:?} {blocked:?}"),
        Standing::Unknown => "unknown".to_owned(),
        _ => panic!("a new standing"),
    }
}

/// Reads what `replay` answered.
struct Answers<'a> {
    left: &'a [u8],
    plan: &'a Plan,
}

impl Answers<'_> {
    fn byte(&mut self) -> u8 {
        let (first, rest) = self.left.split_first().expect("an answer");
        self.left = rest;
        *first
    }

    fn number(&mut self) -> usize {
        usize::from(u16::from_le_bytes([self.byte(), self.byte()]))
    }

    fn digest(&mut self) -> Digest {
        let (first, rest) = self.left.split_first_chunk().expect("a hash");
        self.left = rest;
        Digest::from_hash(*first)
    }

    fn maybe(&mut self) -> Option<Digest> {
        (self.byte() == 1).then(|| self.digest())
    }

    fn text(&mut self) -> String {
        let count = self.number();
        let (text, rest) = self.left.split_at(count);
        self.left = rest;
        String::from_utf8(text.to_vec()).expect("UTF-8")
    }

    fn texts(&mut self) -> Vec<String> {
        (0..self.number()).map(|_| self.text()).collect()
    }

    /// The names of steps by their numbers in the plan.
    fn steps(&mut self) -> Vec<String> {
        let count = self.number();
        let names = (0..count).map(|_| {
            let step = self.plan.steps().nth(self.number());
            step.expect("a step").1.name()
        });
        names.collect()
    }

    fn was(&mut self) -> Was {
        match self.byte() {
            0 => Was::Proven,
            1 => Was::Conditional,
            2 => Was::Tested,
            3 => Was::Trial,
            4 => Was::Failed,
            it => panic!("{it} is no word"),
        }
    }

    fn record(&mut self) -> Record {
        let (was, only) = (self.was(), self.texts());
        let steps = (0..self.number()).map(|_| {
            let name = self.text();
            let (toolchain, command, key) = (self.digest(), self.digest(), self.digest());
            let count = self.number();
            let inputs = (0..count).map(|_| (self.text(), self.digest())).collect();
            let has_failed = self.byte() == 1;
            let why = match self.byte() {
                0 => Why::Reused,
                1 => Why::New,
                2 => Why::Changed {
                    inputs: self.texts(),
                },
                3 => Why::Damaged {
                    reason: self.text(),
                },
                4 => Why::Absent,
                5 => Why::Asked,
                6 => Why::Trial,
                it => panic!("{it} is no reason"),
            };
            snek::explain::StepRecord {
                name,
                key,
                toolchain,
                command,
                inputs,
                has_failed,
                why,
            }
        });
        let steps = steps.collect();
        Record { was, only, steps }
    }

    fn next(&mut self, is_record: bool, is_names: bool) -> String {
        if is_record {
            return format!("{:?}", self.record());
        }
        if is_names {
            let names = (self.byte() == 1).then(|| self.texts());
            return format!("names {names:?}");
        }
        match self.byte() {
            10 => format!("proven {:?}", self.maybe()),
            11 => format!("conditional {:?} {:?}", self.texts(), self.maybe()),
            12 => format!("tested {:?}", self.digest()),
            13 => "trial".to_owned(),
            14 => "unproved".to_owned(),
            15 => "answered".to_owned(),
            16 => format!("failed {:?} {:?}", self.steps(), self.steps()),
            17 => "unknown".to_owned(),
            18 => WRONG.to_owned(),
            20 => format!("stale {:?} {} {:?}", self.was(), self.text(), self.texts()),
            it => panic!("{it} is no standing"),
        }
    }
}

/// Runs a session to its end, whose steps end in any order.
pub fn over<'a>(plan: &'a Plan, world: &World, random: &mut Random) -> Question<'a> {
    let mut run = Run::new(plan, world, &even(plan));
    let start = run.transcript.bytes.len();
    loop {
        // It may as well ask later.
        if (run.busy.is_empty() || random.below(3) > 0) && run.next() {
            continue;
        }
        if run.busy.is_empty() {
            break;
        }
        run.answer(world, random);
    }
    Question::new(run, start)
}
