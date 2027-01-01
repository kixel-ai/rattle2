//! Compares what the backends make of the same functions.

use crate::backend::{
    Backend, Call, Inputs, Job, Ran, Result, TRAP, Tamper, own_machine, wasm_simd, with_features,
};
use crate::rt;
use crate::tree::{Case, Wasm};
use mir2llvm::{
    Facts, Machine, NativeOptions, NativeTarget, Options, Request, UnprovedProgram, Wasm32Options,
    web,
};
use mir2llvm_tv::module::Report;
use mir2llvm_tv::subject;
use mir2llvm_tv::verdict::{self, Kind, Verdict};
use rattle_ir::syntax::Program;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// How long each solver has for a goal.
const SECONDS: u64 = 1;
/// The same where each function has to be validated. None needs a second on a free host, and a busy one shouldn't fail for that.
const PATIENT: u64 = 5;

/// What was wrong, by who found it. A reduction keeps this the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wrong {
    /// `mir2llvm-tv` didn't validate the module of this [`Build`].
    Validation(&'static str),
    /// This backend refused, didn't compile, or stopped.
    Stopped(&'static str),
    /// This backend's answer is another one.
    Answer(&'static str),
    /// Rattle, or a tool that reads its MIR, refused the program.
    Frontend,
}

#[derive(Clone, Debug)]
pub struct Failure {
    /// The number of the function, if it is known.
    pub case: Option<usize>,
    /// The number of the input.
    pub input: Option<usize>,
    pub wrong: Wrong,
    pub details: String,
}

impl Failure {
    pub fn new(wrong: Wrong, details: String) -> Self {
        Failure {
            case: None,
            input: None,
            wrong,
            details,
        }
    }

    fn at(self, case: usize, input: usize) -> Self {
        Failure {
            case: Some(case),
            input: Some(input),
            ..self
        }
    }
}

/// A module that `mir2llvm-tv` gets. It only reads the text, so any host can look at those for each target.
struct Build {
    name: &'static str,
    options: Options,
    /// In how many modules, if not in one.
    units: Option<NonZeroUsize>,
}

impl Build {
    fn native(name: &'static str, machine: impl Into<Machine>) -> Self {
        Build {
            name,
            // Rattle proves each fact for 64 bits alone.
            options: NativeOptions {
                facts: Facts::ALL,
                ..NativeOptions::new(machine)
            }
            .into(),
            units: None,
        }
    }

    fn wasm(name: &'static str, options: Wasm32Options) -> Self {
        Build {
            name,
            options: options.into(),
            units: None,
        }
    }

    /// For this host and wasm32. With `is_strict` also for each other architecture, with the features that have instructions of their
    /// own, and in several units.
    fn all(is_strict: bool) -> Result<Vec<Build>> {
        let own = NativeTarget::host().ok_or("mir2llvm has no target for this host")?;
        let mut all = vec![
            Build::native(own.name(), own),
            Build::wasm("wasm32", Wasm32Options::default()),
        ];
        if !is_strict {
            return Ok(all);
        }
        let (x64, arm64) = (NativeTarget::LinuxX64, NativeTarget::LinuxArm64);
        for other in [x64, arm64] {
            if other != own {
                all.push(Build::native(other.name(), other));
            }
        }
        all.extend([
            Build::native(
                "linux-x64 as x86-64-v3",
                Machine::parse(x64, "x86-64-v3", "")?,
            ),
            Build::native("linux-x64 with its features", with_features(x64)?),
            Build::native("linux-arm64 with its features", with_features(arm64)?),
            Build {
                units: Some(UNITS),
                ..Build::native("this host in units", own)
            },
            Build::wasm("wasm32 with simd128", wasm_simd()),
        ]);
        Ok(all)
    }

    fn is_wasm(&self) -> bool {
        self.options.target().is_wasm()
    }
}

/// How many modules a program in units has. With more than two, one uses what two others have.
const UNITS: NonZeroUsize = NonZeroUsize::new(3).unwrap();

pub struct Setup {
    /// Where all files go.
    pub folder: PathBuf,
    /// Whether there is a wasm32 to compare with.
    pub has_wasm: bool,
    pub tamper: Option<Tamper>,
    /// Whether each function has to be validated, so that one that isn't settled in time is a failure too.
    pub is_strict: bool,
    /// How many functions no solver settled in time. **Nothing is known of them**, and it isn't a failure.
    pub undecided: AtomicUsize,
    /// Why `mir2llvm` refuses wasm32 with `simd128` with this `llc`, if it does. Then nothing runs there, though `mir2llvm-tv` still looks
    /// at what `mir2llvm` writes for it, as that is right. It does run as soon as `llc` has the bug fixed.
    pub simd128_bug: Option<web::Simd128Bug>,
    builds: Vec<Build>,
    /// This host with more than the least of its target, if it has that.
    pub machine: Option<Machine>,
}

/// Some functions of a program to check.
#[derive(Clone, Copy)]
pub struct Task<'t> {
    pub program: &'t Program,
    pub cases: &'t [&'t Case],
    /// One for each case, or only one that calls all of them.
    pub exports: &'t [String],
    pub inputs: &'t Inputs,
    /// What another implementation of MIR answers.
    pub known: Option<&'t [String]>,
    /// Leave out all that can't show this again.
    pub only: Option<&'t Wrong>,
}

static NEXT: AtomicUsize = AtomicUsize::new(0);

impl Setup {
    /// Without a tamper.
    pub fn new(folder: PathBuf, has_wasm: bool, is_strict: bool) -> Result<Setup> {
        let simd128_bug = match has_wasm {
            true => web::simd128_bug(&folder)?,
            false => None,
        };
        Ok(Setup {
            folder,
            simd128_bug,
            has_wasm,
            tamper: None,
            is_strict,
            undecided: AtomicUsize::new(0),
            builds: Build::all(is_strict)?,
            machine: own_machine()?,
        })
    }

    /// Names the backend that didn't run, so that a run without it never looks like one with it.
    pub fn say_what_is_left_out(&self) {
        if let Some(why) = &self.simd128_bug {
            println!(
                "NOT RUN: `{}`. It runs again with an `llc` that gets it right. {why}",
                Backend::WasmSimd.name()
            );
        }
    }

    /// A new folder, which nothing else uses.
    pub fn work(&self) -> Result<PathBuf> {
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let folder = self.folder.join(format!("work{number}"));
        std::fs::create_dir_all(&folder).map_err(|it| format!("{folder:?}: {it}"))?;
        Ok(folder)
    }

    pub fn check(&self, task: Task) -> std::result::Result<(), Failure> {
        let folder = self
            .work()
            .map_err(|it| Failure::new(Wrong::Frontend, it))?;
        let done = self.compare(&folder, task);
        let _ = std::fs::remove_dir_all(folder);
        done
    }

    fn compare(&self, folder: &Path, task: Task) -> std::result::Result<(), Failure> {
        let Task {
            program,
            cases,
            exports,
            inputs,
            known,
            only,
        } = task;
        let pick = |wanted: &dyn Fn(&Case) -> bool| -> (Vec<usize>, Vec<String>) {
            let all = cases.iter().enumerate();
            all.filter(|(_, it)| wanted(it))
                .map(|(at, it)| (at, it.name.clone()))
                .unzip()
        };
        // The first native answers are what all others are compared with.
        let is_wanted = |it: Backend| match only {
            None => true,
            Some(Wrong::Stopped(name)) => *name == it.name(),
            Some(Wrong::Answer(name)) => {
                *name == it.name() || (known.is_none() && it == Backend::Checked)
            }
            Some(Wrong::Validation(_) | Wrong::Frontend) => false,
        };
        let is_validated = |it: &Build| match only {
            None => true,
            Some(Wrong::Validation(name)) => *name == it.name,
            Some(_) => false,
        };
        let (_, modeled) = pick(&|it| it.is_modeled);
        let (_, modeled_on_wasm) = pick(&|it| it.is_modeled && self.runs_on_wasm(it));
        let (on_wasm, wasm_exports) = pick(&|it| self.runs_on_wasm(it));
        let calls = calls(cases, &on_wasm, inputs);
        let run = |backend: Backend, exports: &[String]| {
            let job = Job {
                program,
                exports,
                calls: &calls,
                machine: self.machine,
                inputs,
                folder: &folder.join(format!("{backend:?}")),
                tamper: self.tamper,
            };
            job.run(backend)
        };
        let mut natives = vec![
            Backend::Checked,
            Backend::Optimized,
            Backend::Featured,
            Backend::RustDebug,
            Backend::RustRelease,
        ];
        natives.retain(|it| is_wanted(*it) && (*it != Backend::Featured || self.machine.is_some()));
        let mut wasms = vec![
            Backend::WasmPlain,
            Backend::WasmOptimized,
            Backend::WasmSimd,
        ];
        wasms.retain(|it| *it != Backend::WasmSimd || self.simd128_bug.is_none());
        // All, as they may only differ from each other.
        if calls.is_empty() || !wasms.iter().any(|it| is_wanted(*it)) {
            wasms.clear();
        }
        let (validated, native, wasm) = std::thread::scope(|scope| {
            // What stops a thread is a panic, which is a bug of ours.
            let failed = |_| Err("a thread of the fuzzer stopped".to_string());
            let start = |backends: &[Backend], exports| {
                let all = backends
                    .iter()
                    .map(|&it| scope.spawn(move || run(it, exports)));
                all.collect::<Vec<_>>()
            };
            let native = start(&natives, exports);
            let wasm = start(&wasms, &wasm_exports);
            let mut builds: Vec<(&Build, &[String])> = Vec::new();
            for it in self.builds.iter().filter(|it| is_validated(it)) {
                let own = match it.is_wasm() {
                    true => &modeled_on_wasm,
                    false => &modeled,
                };
                if !own.is_empty() {
                    builds.push((it, own));
                }
            }
            let validated = self.validate(program, &builds);
            let join = |all: Vec<std::thread::ScopedJoinHandle<Result<Ran>>>| -> Vec<_> {
                all.into_iter()
                    .map(|it| it.join().unwrap_or_else(failed))
                    .collect()
            };
            (validated, join(native), join(wasm))
        });
        validated?;

        let columns = inputs.len();
        let mut reference: Option<Vec<String>> = known.map(<[String]>::to_vec);
        for (backend, ran) in natives.into_iter().zip(native) {
            let answers = complete(backend, ran, exports.len() * columns, columns, &|it| it)?;
            let Some(right) = &reference else {
                reference = Some(answers);
                continue;
            };
            differs(backend, &answers, right, inputs, &|it| it)?;
        }
        // Without it, a program for wasm32 only has to run at all.
        let right = reference.unwrap_or_else(|| vec![String::new(); exports.len() * columns]);
        let is_known = !right.iter().any(String::is_empty);
        // Where the answers of all calls have that of this one.
        let place = |it: usize| match inputs {
            Inputs::Numbers(_) => calls[it].case * columns + calls[it].input,
            // One function that calls all of them.
            Inputs::Bytes(_) => calls[it].input,
        };
        let mut first: Option<Vec<String>> = None;
        for (backend, ran) in wasms.into_iter().zip(wasm) {
            let answers = complete(backend, ran, calls.len(), columns, &place)?;
            let mut wanted = Vec::new();
            for (index, own) in answers.iter().enumerate() {
                let native = &right[place(index)];
                let case = cases[calls[index].case];
                wanted.push(match case.wasm {
                    Wasm::Same | Wasm::Refused => native.clone(),
                    Wasm::Word => first.as_ref().map_or(own, |it| &it[index]).clone(),
                    Wasm::TrapsUnsigned => match native.parse::<u32>() {
                        Ok(_) => native.clone(),
                        Err(_) => TRAP.into(),
                    },
                    Wasm::TrapsSigned => {
                        let number = native.parse::<u64>().map(u64::cast_signed);
                        match number.map(i32::try_from) {
                            Ok(Ok(_)) => native.clone(),
                            _ => TRAP.into(),
                        }
                    }
                    Wasm::TrapsOutside(least, most) => match native.parse::<u64>() {
                        Ok(it)
                            if it >> 32 != 0
                                && !(least..=most).contains(&(it & u64::from(u32::MAX))) =>
                        {
                            TRAP.into()
                        }
                        _ => native.clone(),
                    },
                });
            }
            if is_known {
                differs(backend, &answers, &wanted, inputs, &place)?;
            }
            first = Some(answers);
        }
        Ok(())
    }

    fn runs_on_wasm(&self, case: &Case) -> bool {
        self.has_wasm && case.wasm != Wasm::Refused
    }

    /// Has `mir2llvm-tv` look at what `mir2llvm` writes, as `snek` ships it.
    fn validate(
        &self,
        program: &Program,
        builds: &[(&Build, &[String])],
    ) -> std::result::Result<(), Failure> {
        let wrong = |it: &Build, why: String| Failure::new(Wrong::Validation(it.name), why);
        let walks: Vec<_> = std::thread::scope(|scope| {
            let all: Vec<_> = builds
                .iter()
                .map(|&(it, exports)| scope.spawn(move || walk(program, it, exports)))
                .collect();
            let stopped = |_| Err("a thread of the fuzzer stopped".to_string());
            all.into_iter()
                .map(|it| it.join().unwrap_or_else(stopped))
                .collect()
        });
        let mut reports = Vec::new();
        for (it, &(build, _)) in walks.into_iter().zip(builds) {
            reports.push(it.map_err(|why| wrong(build, why))?);
        }
        let Some(&(first, _)) = builds.first() else {
            return Ok(());
        };
        // All at once, as most goals of one build are those of another too.
        let seconds = if self.is_strict { PATIENT } else { SECONDS };
        let (all, _) = verdict::settle(&reports, seconds, None).map_err(|why| wrong(first, why))?;
        for (verdicts, &(build, exports)) in all.iter().zip(builds) {
            let found = self.findings(verdicts, exports);
            if !found.is_empty() {
                return Err(wrong(build, found.join("\n")));
            }
        }
        Ok(())
    }

    /// What is wrong with a build, by function.
    fn findings(&self, verdicts: &[Verdict], exports: &[String]) -> Vec<String> {
        let mut found = Vec::new();
        for it in verdicts {
            // Nothing that is validated reaches it, such as a branch that a generic argument rules out.
            if it.kind == Kind::Timeout && !self.is_strict {
                self.undecided.fetch_add(1, Ordering::Relaxed);
            } else if !matches!(it.kind, Kind::Validated | Kind::Unreached) {
                let why: Vec<&str> = it.findings.iter().map(|it| it.why.as_str()).collect();
                found.push(format!("{:?}: {}: {}", it.kind, it.path, why.join("; ")));
            }
        }
        // Each export has to be there, or nothing was checked.
        for export in exports {
            let mut own = verdicts.iter().filter(|it| it.path == *export);
            let is_found = match self.is_strict {
                true => own.any(|it| it.kind == Kind::Validated),
                false => own.next().is_some(),
            };
            if !is_found {
                found.push(format!("{export} has no such verdict"));
            }
        }
        found
    }
}

/// What the validator has to settle of a build.
fn walk(program: &Program, build: &Build, exports: &[String]) -> Result<Vec<Report>> {
    let request = Request {
        exports,
        ..Request::default()
    };
    let proven = UnprovedProgram::new(program).assume_proven_for_testing();
    match (build.units, &build.options) {
        (Some(count), Options::Native(options)) => {
            let units = mir2llvm::translate_units(proven, &request, options, count)?;
            if units.len() != count.get() {
                return Err(format!("{} units and not {count}", units.len()));
            }
            let texts: Vec<String> = units.into_iter().map(|it| it.text).collect();
            subject::walk_units(program, &texts, exports)
        }
        (Some(_), Options::Wasm32(_)) => Err("nothing links units for wasm32".into()),
        (None, options) => {
            let module = mir2llvm::translate(proven, &request, options)?;
            subject::walk(program, &module.text, exports)
        }
    }
}

/// What to call on wasm32 of the cases with these numbers.
fn calls(cases: &[&Case], on_wasm: &[usize], inputs: &Inputs) -> Vec<Call> {
    let call = |case: usize, input| Call {
        case,
        export: cases[case].name.clone(),
        input,
    };
    match inputs {
        Inputs::Numbers(all) => on_wasm
            .iter()
            .flat_map(|&case| (0..all.len()).map(move |input| call(case, input)))
            .collect(),
        Inputs::Bytes(all) => {
            let named = |input: &Vec<u8>| {
                let path = rt::path((*input.first()?).into());
                on_wasm.iter().copied().find(|&it| cases[it].name == path)
            };
            let own = all.iter().enumerate();
            own.filter_map(|(at, it)| Some(call(named(it)?, at)))
                .collect()
        }
    }
}

/// All answers of a program, or at which call it stopped.
fn complete(
    backend: Backend,
    ran: Result<Ran>,
    count: usize,
    columns: usize,
    place: &dyn Fn(usize) -> usize,
) -> std::result::Result<Vec<String>, Failure> {
    let wrong = Wrong::Stopped(backend.name());
    let ran = ran.map_err(|it| Failure::new(wrong.clone(), it))?;
    let at = ran.answers.len();
    match ran.stopped {
        None if at == count => Ok(ran.answers),
        None => Err(Failure::new(
            wrong,
            format!("it gave {at} answers of {count}"),
        )),
        Some(why) if at < count => {
            let at = place(at);
            Err(Failure::new(wrong, why).at(at / columns, at % columns))
        }
        // Such as a leak, which AddressSanitizer reports at the end.
        Some(why) => Err(Failure::new(wrong, why)),
    }
}

fn differs(
    backend: Backend,
    found: &[String],
    wanted: &[String],
    inputs: &Inputs,
    place: &dyn Fn(usize) -> usize,
) -> std::result::Result<(), Failure> {
    if found.len() != wanted.len() {
        let why = format!("{} answers and not {}", found.len(), wanted.len());
        return Err(Failure::new(Wrong::Answer(backend.name()), why));
    }
    let Some(index) = (0..found.len()).find(|&it| found[it] != wanted[it]) else {
        return Ok(());
    };
    let columns = inputs.len();
    let at = place(index);
    let why = format!("it gives {} and not {}", found[index], wanted[index]);
    Err(Failure::new(Wrong::Answer(backend.name()), why).at(at / columns, at % columns))
}
