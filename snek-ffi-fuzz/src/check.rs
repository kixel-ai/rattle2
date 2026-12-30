//! Compiles a case, has the interpreter answer it, and has each language agree.

use crate::bind::{self, Bound, Extra, Tamper, Validated};
use crate::language::Language;
use crate::model::Case;
use crate::rattle::{Compiled, Crates, Rattle};
use crate::run::{At, Done, Stage, Task, Tools};
use crate::{Error, write};
use serde_json::Value as Json;
use snek_ffi::Caller;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// The name of every generated crate.
pub const NAME: &str = "fuzzed";

pub struct Setup {
    pub rattle: Rattle,
    pub tools: Tools,
    /// Each case has a folder of its own in it.
    pub folder: PathBuf,
    pub languages: Vec<Language>,
    /// A bug for a test to find.
    pub tamper: Option<Tamper>,
    count: AtomicUsize,
    pub seen: Seen,
}

/// What all cases had so far.
#[derive(Default)]
pub struct Seen {
    pub calls: AtomicUsize,
    pub refused: AtomicUsize,
    pub validated: AtomicUsize,
    /// Those of which no solver knew.
    pub open: AtomicUsize,
}

/// A smaller case has to fail in the same way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kind {
    /// None if no language got that far.
    pub language: Option<Language>,
    pub stage: Stage,
    /// The words of the reason, without the names, numbers and types of the case: such as those of one error of a compiler, or
    /// what AddressSanitizer calls a mistake. So a smaller case never has another failure of the same stage instead.
    pub words: String,
}

impl Kind {
    pub fn new(language: Option<Language>, stage: Stage, why: &str) -> Kind {
        let line = match stage {
            Stage::Validate => why.lines().next().unwrap_or_default(),
            // The first line has the command. A sanitizer's says more than what a program made of it.
            Stage::Rattle | Stage::Bind | Stage::Compile | Stage::Run => told(why),
        };
        // Between those are only names and types.
        let words = line.split(['`', '"']).step_by(2);
        let words = words.flat_map(|it| it.split([' ', ':', ',', '(', ')', ';']));
        let is_word = |it: &&str| {
            it.starts_with("SIG")
                || it.contains(|it: char| it.is_ascii_lowercase())
                    && it.chars().all(|it| it.is_ascii_lowercase() || it == '-')
        };
        let words = words.filter(is_word).collect::<Vec<_>>().join(" ");
        Kind {
            language,
            stage,
            words,
        }
    }
}

/// The line that says what went wrong, of all that a command wrote.
fn told(why: &str) -> &str {
    let line = |marks: &[&str]| {
        why.lines()
            .find(|line| marks.iter().any(|it| line.contains(it)))
    };
    line(&[
        "AddressSanitizer: ",
        "LeakSanitizer: ",
        "ERROR in native method",
        "WARNING in native method",
    ])
    .or_else(|| line(&["not refused as", "accepted, though"]))
    .or_else(|| {
        line(&[
            "error:",
            "Error:",
            "panic:",
            "Fatal error",
            "ssert",
            "Exception",
        ])
    })
    .or_else(|| why.lines().next())
    .unwrap_or_default()
}

#[derive(Debug)]
pub struct Failure {
    pub kind: Kind,
    pub why: String,
}

impl Setup {
    /// `root` is the repository, and `folder` one for all that this writes.
    pub fn new(
        root: PathBuf,
        folder: PathBuf,
        languages: Vec<Language>,
        tamper: Option<Tamper>,
    ) -> Result<Setup, Error> {
        Ok(Setup {
            rattle: Rattle::find(&root, folder.join("shared"))?,
            tools: Tools::of(root),
            folder,
            languages,
            tamper,
            count: AtomicUsize::new(0),
            seen: Seen::default(),
        })
    }

    /// Checks a case, in only this language if there is one.
    pub fn check(&self, case: &Case, only: Option<&Kind>) -> Result<(), Failure> {
        let work = self
            .folder
            .join(self.count.fetch_add(1, Ordering::Relaxed).to_string());
        let done = self.check_in(case, only, &work);
        // A failure has all that it needs in its text.
        let _ = std::fs::remove_dir_all(&work);
        done
    }

    /// The same in this folder, which has all of it then.
    pub fn check_in(&self, case: &Case, only: Option<&Kind>, work: &Path) -> Result<(), Failure> {
        let failed = |language| {
            move |(stage, why): (Stage, Error)| {
                let why = why.to_string();
                Failure {
                    kind: Kind::new(language, stage, &why),
                    why,
                }
            }
        };
        // Go and the linker take only whole paths.
        let work = &std::path::absolute(work)
            .at(Stage::Rattle)
            .map_err(failed(None))?;
        let (crates, own, lines) = self
            .compile(case, work)
            .at(Stage::Rattle)
            .map_err(failed(None))?;
        let languages: Vec<Language> = match only {
            Some(it) => it.language.into_iter().collect(),
            None => self.languages.clone(),
        };
        // Those with the same glue share a library.
        let mut groups: BTreeMap<&str, Vec<Language>> = BTreeMap::new();
        for it in languages {
            groups.entry(it.group()).or_default().push(it);
        }
        let validates = |of: Language| {
            only.is_none_or(|it| (it.language, it.stage) == (Some(of), Stage::Validate))
        };
        let mut all: Vec<(Language, Done<()>)> = std::thread::scope(|scope| {
            let running: Vec<_> = (groups.values())
                .map(|group| {
                    let (crates, own, lines) = (&crates, &own, &lines);
                    let first = group[0];
                    let run =
                        move || self.group(case, group, crates, own, lines, work, validates(first));
                    (first, scope.spawn(run))
                })
                .collect();
            let joined = running.into_iter().map(|(first, it)| {
                it.join()
                    .unwrap_or_else(|_| vec![(first, Err("a thread failed").at(Stage::Bind))])
            });
            joined.flatten().collect()
        });
        // The same one for the same case, whichever was the fastest.
        all.sort_by_key(|it| it.0);
        all.into_iter()
            .try_for_each(|(language, it)| it.map_err(failed(Some(language))))
    }

    fn compile(&self, case: &Case, work: &Path) -> Result<(Crates, Compiled, Vec<Json>), Error> {
        let mut crates = Crates {
            folder: work.join("crates"),
            made: work.join("made"),
            libraries: BTreeMap::new(),
        };
        std::fs::create_dir_all(&crates.made)?;
        for (path, text) in case.files() {
            write(&crates.folder.join(NAME).join(path), &text)?;
        }
        let below = self.rattle.library(NAME, &crates)?;
        crates.libraries.insert(NAME.into(), below);
        let own = self
            .rattle
            .program(NAME, &crates, &["record"], bind::exports)?;
        let lines = case.replayed(&self.rattle.answers(NAME, &crates)?)?;
        Ok((crates, own, lines))
    }

    /// Checks the languages that share a library.
    #[allow(clippy::too_many_arguments)]
    fn group(
        &self,
        case: &Case,
        group: &[Language],
        crates: &Crates,
        own: &Compiled,
        lines: &[Json],
        work: &Path,
        validates: bool,
    ) -> Vec<(Language, Done<()>)> {
        let first = group[0];
        let mut callees = BTreeSet::new();
        let mut tasks = Vec::new();
        for &it in group {
            let (calls, called) = it.picks(case, lines);
            let refused = calls.iter().map(refusals).sum();
            self.seen.refused.fetch_add(refused, Ordering::Relaxed);
            self.seen.calls.fetch_add(calls.len(), Ordering::Relaxed);
            callees.extend(called);
            let out = work.join(it.name());
            tasks.push((
                it,
                Task {
                    tools: &self.tools,
                    calls,
                    out,
                    tamper: self.tamper,
                },
            ));
        }
        // It has nothing that this language takes, as a small one may.
        if callees.is_empty() {
            return Vec::new();
        }
        let exports: Vec<String> = callees.iter().map(|it| it.path()).collect();
        let Some(caller) = first.caller() else {
            let task = &tasks[0].1;
            let both = std::thread::scope(|scope| {
                let ran = scope.spawn(|| task.web(own, &exports));
                let known = if validates {
                    self.validated(bind::validate_web(own, &exports))
                } else {
                    Ok(())
                };
                [
                    ran.join()
                        .unwrap_or_else(|_| Err("a thread failed").at(Stage::Bind)),
                    known,
                ]
            });
            return both.into_iter().map(|it| (first, it)).collect();
        };
        let folder = work.join("own").join(first.group());
        let bound = move || -> Result<Bound, Error> {
            for (path, text) in case.files() {
                let is_manifest = path == "snek.toml";
                write(
                    &folder.join(NAME).join(path),
                    if is_manifest {
                        case.manifest(&callees)
                    } else {
                        text
                    }
                    .as_str(),
                )?;
            }
            Bound::new(
                &self.rattle,
                crates.copied(NAME, folder)?,
                own,
                caller,
                &exports,
                self.tamper,
            )
        };
        let bound = match bound().at(Stage::Bind) {
            Ok(it) => it,
            Err(it) => return vec![(first, Err(it))],
        };
        std::thread::scope(|scope| {
            let bound = &bound;
            // Swift's crate of glue has nothing that the one of C lacks.
            let is_validated = validates && caller == Caller::C && first != Language::Swift;
            let known = scope.spawn(move || match is_validated {
                true => self.validated(bound.validate()),
                false => Ok(()),
            });
            let mut all: Vec<(Language, Done<()>)> = match first {
                Language::Python => vec![(first, tasks[0].1.python(bound))],
                Language::Node => vec![(first, tasks[0].1.node(bound))],
                _ => {
                    // The JVM has its own handlers, so nothing there runs with AddressSanitizer.
                    let folder = work.join("library").join(first.group());
                    match bound
                        .build(&folder, Extra::None, caller == Caller::C)
                        .at(Stage::Bind)
                    {
                        Err(it) => vec![(first, Err(it))],
                        Ok(library) => {
                            let running: Vec<_> = (tasks.iter())
                                .map(|(it, task)| {
                                    let library = library.clone();
                                    (*it, scope.spawn(move || task.native(*it, bound, &library)))
                                })
                                .collect();
                            let ended = running.into_iter().map(|(language, it)| {
                                (
                                    language,
                                    it.join()
                                        .unwrap_or_else(|_| Err("a thread failed").at(Stage::Bind)),
                                )
                            });
                            ended.collect()
                        }
                    }
                }
            };
            all.push((
                first,
                known
                    .join()
                    .unwrap_or_else(|_| Err("a thread failed").at(Stage::Validate)),
            ));
            all
        })
    }

    fn validated(&self, done: Result<Validated, Error>) -> Done<()> {
        let it = done.at(Stage::Validate)?;
        self.seen
            .validated
            .fetch_add(it.functions, Ordering::Relaxed);
        self.seen.open.fetch_add(it.open, Ordering::Relaxed);
        Ok(())
    }
}

/// How many calls of a line have to be refused.
fn refusals(line: &Json) -> usize {
    usize::from(line.get("misuse").is_some()) + line["then"].as_array().map_or(0, Vec::len)
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let of = self.kind.language.map_or("no language", |it| it.name());
        write!(f, "{of}, {:?}: {}", self.kind.stage, self.why)
    }
}
