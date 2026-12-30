//! Compares what the backends make of the same functions.

use crate::backend::{Backend, Inputs, Job, Ran, Result, TRAP, Tamper};
use crate::tree::{Case, Wasm};
use mir2llvm::{
    Facts, NativeOptions, NativeTarget, Options, Request, Target, UnprovedProgram, Wasm32Options,
};
use mir2llvm_tv::subject;
use mir2llvm_tv::verdict::{self, Kind};
use rattle_ir::syntax::Program;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// How long each solver has for a goal.
const SECONDS: u64 = 1;
/// The same where each function has to be validated. None needs a second on a free host, and a busy one shouldn't fail for that.
const PATIENT: u64 = 5;

/// What was wrong, by who found it. A reduction keeps this the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wrong {
    /// `mir2llvm-tv` didn't validate the module for this target.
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
        let is_validated = |it: Target| match only {
            None => true,
            Some(Wrong::Validation(name)) => *name == it.name(),
            Some(_) => false,
        };
        let modeled = pick(&|it| it.is_modeled);
        let on_wasm = match self.has_wasm {
            true => pick(&|it| it.wasm != Wasm::Refused),
            false => Default::default(),
        };
        let both = pick(&|it| it.is_modeled && it.is_modeled_on_wasm && it.wasm != Wasm::Refused);
        let run = |backend: Backend, exports: &[String]| {
            let job = Job {
                program,
                exports,
                inputs,
                folder: &folder.join(format!("{backend:?}")),
                tamper: self.tamper,
            };
            job.run(backend)
        };
        let mut natives = vec![
            Backend::Checked,
            Backend::Optimized,
            Backend::RustDebug,
            Backend::RustRelease,
        ];
        natives.retain(|it| is_wanted(*it));
        let mut wasms = vec![Backend::WasmPlain, Backend::WasmOptimized];
        // Both, as they may only differ from each other.
        if on_wasm.1.is_empty() || !wasms.iter().any(|it| is_wanted(*it)) {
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
            let wasm = start(&wasms, &on_wasm.1);
            let mut validated = Ok(());
            for (target, own) in [
                (NativeTarget::LinuxX64.into(), &modeled.1),
                (Target::Wasm32, &both.1),
            ] {
                if validated.is_ok() && !own.is_empty() && is_validated(target) {
                    validated = self.validate(program, own, target);
                }
            }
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
        let place = |it: usize| on_wasm.0[it / columns] * columns + it % columns;
        let mut first: Option<Vec<String>> = None;
        for (backend, ran) in wasms.into_iter().zip(wasm) {
            let answers = complete(backend, ran, on_wasm.0.len() * columns, columns, &place)?;
            let mut wanted = Vec::new();
            for (index, own) in answers.iter().enumerate() {
                let native = &right[place(index)];
                let case = cases[place(index) / columns];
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
                });
            }
            if is_known {
                differs(backend, &answers, &wanted, inputs, &place)?;
            }
            first = Some(answers);
        }
        Ok(())
    }

    /// Has `mir2llvm-tv` look at what `mir2llvm` writes, as `snek` ships it.
    fn validate(
        &self,
        program: &Program,
        exports: &[String],
        target: Target,
    ) -> std::result::Result<(), Failure> {
        if exports.is_empty() {
            return Ok(());
        }
        let wrong = |why: String| Failure::new(Wrong::Validation(target.name()), why);
        // Rattle proves each fact for 64 bits alone.
        let options: Options = match target {
            Target::Native(it) => NativeOptions {
                facts: Facts::ALL,
                ..NativeOptions::new(it)
            }
            .into(),
            Target::Wasm32 => Wasm32Options::default().into(),
        };
        let request = Request {
            exports,
            ..Request::default()
        };
        let seconds = if self.is_strict { PATIENT } else { SECONDS };
        let module = mir2llvm::translate(
            UnprovedProgram::new(program).assume_proven_for_testing(),
            &request,
            options,
        )
        .map_err(wrong)?;
        let reports = subject::walk(program, &module.text, exports).map_err(wrong)?;
        let (all, _) = verdict::settle(&[reports], seconds, None).map_err(wrong)?;
        let mut found = Vec::new();
        for it in all.iter().flatten() {
            // Nothing that is validated reaches it, such as a branch that a generic argument rules out.
            if it.kind == Kind::Timeout && !self.is_strict {
                self.undecided.fetch_add(1, Ordering::Relaxed);
            } else if !matches!(it.kind, Kind::Validated | Kind::Unreached) {
                let why: Vec<&str> = it.findings.iter().map(|it| it.why.as_str()).collect();
                found.push((
                    it.path.clone(),
                    format!("{:?}: {}: {}", it.kind, it.path, why.join("; ")),
                ));
            }
        }
        // Each export has to be there, or nothing was checked.
        for export in exports {
            let mut own = all.iter().flatten().filter(|it| it.path == *export);
            let is_found = match self.is_strict {
                true => own.any(|it| it.kind == Kind::Validated),
                false => own.next().is_some(),
            };
            if !is_found {
                found.push((export.clone(), format!("{export} has no such verdict")));
            }
        }
        match found.is_empty() {
            true => Ok(()),
            false => {
                let lines: Vec<String> = found.into_iter().map(|it| it.1).collect();
                Err(wrong(lines.join("\n")))
            }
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
