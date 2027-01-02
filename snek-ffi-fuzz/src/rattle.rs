//! What Rattle's own tools make of a crate: its MIR, the package that every binding is made of, and what the interpreter answers.
//! No prover runs, so a package of these is an [`UnverifiedPackage`], which nothing that `snek` ships takes.

use crate::Error;
use rattle_ir::pkg::{Package, UnverifiedPackage};
use rattle_ir::stdlib;
use snek_manifest::Entry;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// Far more than any of these tools takes on one crate.
const LIMIT: Duration = Duration::from_secs(300);
/// The function of a generated crate that makes every call and prints it.
pub const RECORDED: &str = "recorded";

type Built = Arc<OnceLock<std::result::Result<Vec<String>, String>>>;

pub struct Rattle {
    /// The pinned compiler and the library that it made.
    library: PathBuf,
    /// The tools of this repository that `rattle/corpus/stage.sh fuzz` puts there.
    tools: PathBuf,
    /// Where the repository's own crates are, such as those that glue uses.
    crates: PathBuf,
    /// What came of those, which is the same for every seed.
    made: PathBuf,
    done: Mutex<BTreeMap<String, Built>>,
}

/// A crate that is compiled as a program, with the packages of all below it.
pub struct Compiled {
    pub package: Package,
    pub entry: Entry,
}

/// What a tool prints. Its own words say what is wrong, and not the many paths that it gets.
pub fn run(command: &mut Command) -> Result<String, Error> {
    let done = mir2llvm::tools::run_within(command, LIMIT);
    Ok(done.map_err(|it| {
        it.replacen(
            &format!("{command:?}"),
            &command.get_program().to_string_lossy(),
            1,
        )
    })?)
}

/// The `snek.toml` of a crate.
fn entry(folder: &Path) -> Result<Entry, Error> {
    let path = folder.join("snek.toml");
    let text = std::fs::read_to_string(&path).map_err(|it| format!("{}: {it}", path.display()))?;
    let entry = toml::from_str(&text).map_err(|it| format!("{}: {it}", path.display()));
    Ok(entry?)
}

impl Rattle {
    /// `root` is the repository, and `made` a folder for what is the same for each seed.
    pub fn find(root: &Path, made: PathBuf) -> Result<Rattle, Error> {
        let library = std::env::var_os("STDLIB")
            .ok_or("STDLIB isn't set. `just fuzz-ffi` takes it from `rattle/snek.sh pins`")?;
        std::fs::create_dir_all(&made)?;
        let it = Rattle {
            library: library.into(),
            tools: root.join(".tmp/proofs"),
            crates: root.join("rattle"),
            made,
            done: Mutex::default(),
        };
        let mut all = vec![it.library.join("rattle")];
        all.extend(["join", "mirtext", "interpret"].map(|name| it.tools.join(name)));
        match all.iter().find(|it| !it.is_file()) {
            Some(it) => {
                Err(format!("{} is missing. `just fuzz-ffi` makes it", it.display()).into())
            }
            None => Ok(it),
        }
    }

    fn standard(&self, name: &str) -> PathBuf {
        self.library.join("crates").join(name)
    }

    /// The compiler, with the interfaces of the standard library and of these crates.
    fn compiler(&self, task: &str, name: &str, output: &Path, below: &[PathBuf]) -> Command {
        let mut rattle = Command::new(self.library.join("rattle"));
        rattle.arg(task).args(["--crate-name", name]);
        rattle.arg("--output").arg(output);
        let standard = stdlib::IMPLICIT.map(|it| self.standard(it));
        for it in standard.iter().chain(below) {
            rattle.arg("--interface").arg(it.with_extension("rti"));
            rattle
                .arg("--codegen-interface")
                .arg(it.with_extension("rtc"));
        }
        rattle
    }

    fn metadata(
        &self,
        name: &str,
        stem: &Path,
        below: &[PathBuf],
        root: &Path,
    ) -> Result<(), Error> {
        let mut command = self.compiler("interface", name, &stem.with_extension("rti"), below);
        run(command
            .arg("--codegen-output")
            .arg(stem.with_extension("rtc"))
            .arg(root))?;
        let expansion = stem.with_extension("expansion");
        run(self.compiler("expand", name, &expansion, below).arg(root))?;
        Ok(())
    }

    /// Compiles a crate that others use, and gives the crates below it, each after those that it uses.
    fn dependency(&self, name: &str) -> Result<Vec<String>, Error> {
        let built = {
            let mut done = self.done.lock().map_err(|_| "a thread failed")?;
            done.entry(name.to_owned()).or_default().clone()
        };
        let made = built.get_or_init(|| {
            let folder = self.crates.join(name);
            self.compile_library(name, &folder, &self.made, &|_| None)
                .map_err(|it| it.to_string())
        });
        Ok(made.clone()?)
    }

    /// All below a crate with these dependencies. `own` gives those that aren't of the repository.
    fn below(
        &self,
        deps: &[String],
        own: &dyn Fn(&str) -> Option<Vec<String>>,
    ) -> Result<Vec<String>, Error> {
        let mut all: Vec<String> = Vec::new();
        for it in deps {
            let below = match own(it) {
                Some(it) => it,
                None => self.dependency(it)?,
            };
            for it in below.into_iter().chain([it.clone()]) {
                if !all.contains(&it) {
                    all.push(it);
                }
            }
        }
        Ok(all)
    }

    fn stem(&self, name: &str, made: &Path) -> PathBuf {
        let own = made.join(name);
        // One of this seed is there already, as it comes after what it uses.
        match own.with_extension("rti").exists() {
            true => own,
            false => self.made.join(name),
        }
    }

    fn compile_library(
        &self,
        name: &str,
        folder: &Path,
        made: &Path,
        own: &dyn Fn(&str) -> Option<Vec<String>>,
    ) -> Result<Vec<String>, Error> {
        let below = self.below(&entry(folder)?.deps, own)?;
        let stems: Vec<PathBuf> = below.iter().map(|it| self.stem(it, made)).collect();
        let (root, stem) = (folder.join("src/lib.rt"), made.join(name));
        let mut bodies = self.compiler("bodies", name, &stem.with_extension("rtb"), &stems);
        run(bodies
            .arg("--export-output")
            .arg(stem.with_extension("rtg"))
            .arg(&root))?;
        self.metadata(name, &stem, &stems, &root)?;
        Ok(below)
    }

    /// Compiles a crate of this seed that another of it uses.
    pub fn library(&self, name: &str, crates: &Crates) -> Result<Vec<String>, Error> {
        let own = |it: &str| crates.libraries.get(it).cloned();
        self.compile_library(name, &crates.folder.join(name), &crates.made, &own)
    }

    /// Compiles a crate with a `main.rt` as a program, and packs these functions of it. `calls` is what it uses beside its `deps`, as
    /// only the recorded calls do.
    pub fn program(
        &self,
        name: &str,
        crates: &Crates,
        calls: &[&str],
        exports: impl Fn(&Entry) -> Vec<String>,
    ) -> Result<Compiled, Error> {
        let folder = crates.folder.join(name);
        let entry = entry(&folder)?;
        let own = |it: &str| crates.libraries.get(it).cloned();
        let deps: Vec<String> = entry
            .deps
            .iter()
            .cloned()
            .chain(calls.iter().map(|it| it.to_string()))
            .collect();
        let below = self.below(&deps, &own)?;
        let stems: Vec<PathBuf> = below.iter().map(|it| self.stem(it, &crates.made)).collect();
        // A program has the name of its library, so its files need another.
        let (root, stem) = (
            folder.join("src/main.rt"),
            crates.made.join(format!("{name}-main")),
        );
        let (mir, whole) = (stem.with_extension("mir"), stem.with_extension("whole"));
        run(self
            .compiler("mir", name, &mir, &stems)
            .arg("--unproved")
            .arg(&root))?;
        self.metadata(name, &stem, &stems, &root)?;
        let mut join = Command::new(self.tools.join("join"));
        join.arg(&whole).arg(name);
        join.args(stdlib::names().map(|it| self.standard(it).with_extension("rtb")));
        join.args(stems.iter().map(|it| it.with_extension("rtb")));
        run(join.arg(&mir))?;
        let mut pack = Command::new(self.tools.join("mirtext"));
        pack.arg("package").arg(&whole).arg(name).arg(&root);
        pack.arg(stem.with_extension("expansion"))
            .arg(stem.with_extension("rti"));
        for (it, stem) in below.iter().zip(&stems) {
            let own = crates.folder.join(it);
            let folder = if own.exists() {
                own
            } else {
                self.crates.join(it)
            };
            pack.arg(it)
                .arg(folder.join("src/lib.rt"))
                .arg(stem.with_extension("expansion"))
                .arg(stem.with_extension("rti"));
        }
        let json = run(pack.arg("--").args(exports(&entry)))?;
        let package = rattle_ir::pkg::Package::read_unproved(json.as_bytes())
            .map_err(|it| format!("{name}: {it}"))?;
        Ok(Compiled { package, entry })
    }

    /// What the interpreter prints of a program's recorded calls.
    pub fn answers(&self, name: &str, crates: &Crates) -> Result<String, Error> {
        let (whole, slice) = (
            crates.made.join(format!("{name}-main.whole")),
            crates.made.join(format!("{name}-main.slice")),
        );
        let function = format!("{name}::{RECORDED}");
        let mirtext = &mut Command::new(self.tools.join("mirtext"));
        run(mirtext.arg("slice").arg(whole).arg(&function).arg(&slice))?;
        run(Command::new(self.tools.join("interpret"))
            .arg(slice)
            .arg(function))
    }
}

/// The crates of one seed.
pub struct Crates {
    /// Has a folder for each.
    pub folder: PathBuf,
    /// What the compiler makes of them.
    pub made: PathBuf,
    /// Those that others of it use, each with all below it.
    pub libraries: BTreeMap<String, Vec<String>>,
}

impl Crates {
    /// The same, with its own of what the compiler made of `name`, for a thread that adds others. `folder` has the sources.
    pub fn copied(&self, name: &str, folder: PathBuf) -> Result<Crates, Error> {
        let made = folder.join("made");
        std::fs::create_dir_all(&made)?;
        for it in ["rti", "rtc", "rtb", "rtg", "expansion"] {
            let it = format!("{name}.{it}");
            std::fs::copy(self.made.join(&it), made.join(&it))?;
        }
        Ok(Crates {
            folder,
            made,
            libraries: self.libraries.clone(),
        })
    }
}

impl Compiled {
    pub fn unverified(&self) -> UnverifiedPackage {
        UnverifiedPackage::for_testing(self.package.clone())
    }
}
