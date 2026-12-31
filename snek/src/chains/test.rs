use super::*;
use crate::store::Store;
use snek::Digest;
use snek::ledger::{Standing, settle as settle_result};
use snek::plan::{Aim, From, Kind, Logic, Mode, Plan, Tools};
use snek::session::{Ended, Order, Outputs, Policy, Session, Toolchain};
use std::time::SystemTime;
use tempfile::TempDir;

const ROOT: &str = r#"
targets = ["host"]
repository = "o/r"
upstream = {}
[rattle]
commit = "3237c1496bb7566637d2bacf51c67d8c984d4e56"
[rattle.hosts.x86_64-linux]
compiler = "f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0"
stdlib = "ed0eff63bc4401008137d0b09a4d79fef21ee8188d606429ac89f46112bdb6aa"
"#;

fn settle(session: &Session<'_>, aim: &Aim) -> Standing {
    settle_result(session, aim).expect("valid simulated ledger")
}

struct Checkout {
    _folder: TempDir,
    repo: Repo,
    manifest: Manifest,
    externals: Externals,
    store: Store,
}

/// `base` is below `left` and `right`, both are below `top`, and `alone` is by itself. `plain` has no snek.toml.
fn checkout() -> Checkout {
    let folder = TempDir::new().unwrap();
    let root = fs::canonicalize(folder.path()).unwrap();
    let write = |path: &str, text: &str| {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write("snek.toml", ROOT);
    for (name, deps) in [
        ("base", Some("")),
        ("left", Some("\"base\"")),
        ("right", Some("\"base\"")),
        ("top", Some("\"left\", \"right\"")),
        ("alone", Some("")),
        ("plain", None),
    ] {
        write(&format!("rattle/{name}/src/lib.rt"), &format!("// {name}"));
        if let Some(deps) = deps {
            let text = format!("deps = [{deps}]");
            write(&format!("rattle/{name}/snek.toml"), &text);
        }
    }
    let repo = Repo::at(root).unwrap();
    let manifest = repo.manifest().unwrap();
    let store = Store::open(&repo.root.join("cache"), SystemTime::now()).unwrap();
    Checkout {
        _folder: folder,
        repo,
        manifest,
        externals: Externals::default(),
        store,
    }
}

impl Checkout {
    fn crates(&self) -> Crates<'_> {
        Crates {
            repo: &self.repo,
            manifest: &self.manifest,
            externals: &self.externals,
        }
    }

    /// The chains that these folders of rattle/ give.
    fn chains(&self, names: &[&str], folders: Folders) -> Vec<Chain> {
        let words = names.iter().map(|it| {
            let path = self.repo.root.join("rattle").join(it);
            path.to_str().unwrap().to_owned()
        });
        let words: Vec<_> = words.collect();
        self.crates().chains(&words, folders).unwrap()
    }

    fn plan(&self, chains: &[Chain], mode: &Mode) -> Plan {
        let (mut plan, mut known) = (Plan::new(), BTreeMap::new());
        for chain in chains {
            let reader = Reader::Run(&self.store);
            let crates = self.crates().read(chain, &mut known, reader).unwrap();
            let (logic, tools) = (Logic::default(), Tools::default());
            plan.add(&crates, mode, &logic, &tools, None).unwrap();
        }
        plan
    }
}

fn names(chains: &[Chain]) -> Vec<Vec<&str>> {
    let chains = chains.iter().map(|chain| {
        let folders = chain.folders.iter();
        folders.map(|it| it.file_name().unwrap().to_str().unwrap())
    });
    chains.map(Iterator::collect).collect()
}

/// All of a plan's steps, each with what it reads instead of who made that.
fn steps(plan: &Plan) -> BTreeSet<String> {
    let of = |(_, step): (_, &snek::plan::Step)| {
        let inputs = step.inputs.iter().map(|(path, from)| match from {
            From::Step(id) => format!("{path} of {}", plan.step(*id).unwrap().name()),
            _ => format!("{path} {from:?}"),
        });
        let inputs: Vec<_> = inputs.collect();
        format!("{} {:?} {inputs:?}", step.name(), step.command)
    };
    plan.steps().map(of).collect()
}

const TRIAL: Mode = Mode::Trial { only: Vec::new() };
const PROVE: Mode = Mode::Prove { executable: None };

/// https://github.com/kixel-ai/rattle2/issues/273: a crate was planned without its own `deps` if a program on it was given too.
#[test]
fn crates_asked_about_together_are_planned_as_each_alone() {
    let it = checkout();
    for asked in [
        &["left", "top"][..],
        &["top", "left"],
        &["left", "right"],
        &["base", "alone"],
        &["top", "alone", "base", "right"],
        &["left", "left"],
    ] {
        for mode in [TRIAL, PROVE] {
            let together = it.plan(&it.chains(asked, Folders::Each), &mode);
            let (mut expected, mut count) = (BTreeSet::new(), 0);
            for one in asked {
                let alone = it.plan(&it.chains(&[one], Folders::Each), &mode);
                count += alone.steps().count();
                expected.extend(steps(&alone));
                let folder = format!("rattle/{one}");
                let is_asked = |plan: &Plan| plan.aims().iter().any(|it| it.folder == folder);
                assert!(is_asked(&alone) && is_asked(&together), "{asked:?}");
            }
            assert_eq!(steps(&together), expected, "{asked:?}");
            // What both need is there once.
            assert_eq!(together.steps().count(), expected.len(), "{asked:?}");
            assert!(count >= expected.len());
        }
    }
}

#[test]
fn a_crate_brings_what_is_below_it_whatever_comes_with_it() {
    let it = checkout();
    assert_eq!(
        names(&it.chains(&["left", "top"], Folders::Each)),
        [&["base", "left"][..], &["base", "left", "right", "top"]]
    );
    assert_eq!(
        names(&it.chains(&["top"], Folders::Chain)),
        [["base", "left", "right", "top"]]
    );
}

/// What `rattle/fanout.sh`, `rattle/wait.sh`, `rattle/lockdown/test.sh` and `rattle/test.sh` ask for: the last
/// crate, which all before it are for. And `rattle/stand_ins.sh`, whose last crate has no snek.toml.
#[test]
fn a_command_about_the_last_crate_keeps_its_list() {
    let it = checkout();
    let asked = ["base", "left", "right", "top"];
    let chain = it.chains(&asked, Folders::Chain);
    assert_eq!(names(&chain), [asked]);
    let plan = it.plan(&chain, &Mode::Tests);
    let tested = plan.steps().filter(|it| it.1.kind == Kind::Test);
    assert_eq!(
        tested.map(|it| it.1.name()).collect::<Vec<_>>(),
        ["top.test"]
    );
    for folders in [Folders::Each, Folders::Chain] {
        let asked = ["base", "alone", "plain"];
        assert_eq!(names(&it.chains(&asked, folders)), [asked]);
        let bodies = it.plan(&it.chains(&asked, folders), &PROVE);
        let last = bodies.steps().find(|it| it.1.name() == "plain.bodies");
        let last = last.unwrap().1;
        // It can use all before it, as nothing says less.
        for below in ["base", "alone"] {
            let has = |it: &String| it.contains(&format!("/{below}."));
            assert!(last.inputs.keys().any(has), "{below}");
        }
    }
}

#[test]
fn a_dependency_that_is_not_there_is_refused() {
    let it = checkout();
    let toml = it.repo.root.join("rattle/left/snek.toml");
    fs::write(toml, "deps = [\"base\", \"nowhere\"]").unwrap();
    let error = format!("{:#}", it.repo.manifest().err().unwrap());
    assert!(error.contains("nowhere"), "{error}");
}

/// The dependency of one that is asked for beside a program on it decides that one's trial too.
#[test]
fn a_failure_below_reaches_each_that_was_asked_for() {
    let it = checkout();
    let plan = it.plan(&it.chains(&["left", "top"], Folders::Each), &TRIAL);
    let toolchain = Toolchain {
        compiler: Digest::of(b"rattle"),
        stdlib: String::new(),
        checkout: String::new(),
        worker: Digest::of(b"worker"),
        image_tools: Digest::of(b"image tools"),
        sandbox: Digest::of(b"sandbox"),
    };
    for failing in [None, Some("base.interface")] {
        let mut session = Session::new(&plan, toolchain.clone(), Policy::Afresh, 1);
        while let Some(order) = session.next() {
            let Order::Run(id, _) = order else { panic!() };
            let step = plan.step(id).unwrap();
            let outputs = step.outputs.iter();
            let outputs: Outputs = outputs
                .map(|it| (it.clone(), Digest::of(it.as_bytes())))
                .collect();
            let ended = match failing {
                Some(it) if it == step.name() => Ended::Refused,
                _ => Ended::Passed(outputs),
            };
            session.ended(id, ended);
        }
        for aim in plan.aims() {
            let standing = settle(&session, aim);
            let is_trial = matches!(standing, Standing::Trial(_));
            assert_eq!(is_trial, failing.is_none(), "{}: {standing:?}", aim.folder);
        }
    }
}

#[test]
fn many_crates_are_read_as_each_is() {
    let it = checkout();
    let chains = it.chains(&["top", "alone"], Folders::Each);
    let all = it
        .crates()
        .read_all(&chains, Reader::Run(&it.store))
        .unwrap();
    assert_eq!(all.len(), 5);
    for (folder, read) in &all {
        assert_eq!(*read, it.repo.read(folder, Reader::Run(&it.store)).unwrap());
    }
    fs::remove_dir_all(it.repo.root.join("rattle/alone")).unwrap();
    let error = it.crates().read_all(&chains, Reader::Run(&it.store));
    assert!(format!("{:#}", error.unwrap_err()).contains("rattle/alone is no folder"));
}

#[test]
fn crates_in_another_folder_bring_what_they_use_too() {
    let mut it = checkout();
    let root = &it.repo.root;
    fs::write(
        root.join("snek.toml"),
        format!("crates = [\"proofs/rt/*\"]\n{ROOT}"),
    )
    .unwrap();
    fs::create_dir(root.join("proofs")).unwrap();
    fs::rename(root.join("rattle"), root.join("proofs/rt")).unwrap();
    // Only `snek` has this one.
    fs::write(
        root.join("proofs/rt/alone/snek.toml"),
        "deps = [\"record\"]",
    )
    .unwrap();
    it.repo = Repo::at(root.clone()).unwrap();
    it.manifest = it.repo.manifest().unwrap();
    let folders = ["left", "alone"].map(|name| {
        let path = it.repo.folder(name);
        path.to_str().unwrap().to_owned()
    });
    let chains = it.crates().chains(&folders, Folders::Each).unwrap();
    assert_eq!(names(&chains), [["base", "left"], ["record", "alone"]]);
    let seen = it.repo.seen();
    let looked = it.crates().read_all(&chains, Reader::Look(&seen)).unwrap();
    let run = it.crates().read_all(&chains, Reader::Run(&it.store));
    assert_eq!(looked, run.unwrap());
    let record = &looked[&it.repo.folder("rattle/record")];
    assert_eq!(record.folder, "rattle/record");
    assert!(record.files.contains_key("src/lib.rt"));
    let error = it.crates().chain("plain").unwrap_err().to_string();
    assert_eq!(error, "proofs/rt/plain has no snek.toml");
}

#[test]
fn tests_use_only_the_library_chain_by_name_or_path() {
    let mut it = checkout();
    fs::write(it.repo.folder("left").join("src/main.rt"), "").unwrap();
    fs::write(
        it.repo.folder("left").join("snek.toml"),
        "deps = ['base']\nprogram-deps = ['alone']",
    )
    .unwrap();
    it.manifest = it.repo.manifest().unwrap();
    let tests = it.chains(&["left"], Folders::Tests);
    assert_eq!(
        tests,
        it.crates()
            .chains(&["left".into()], Folders::Tests)
            .unwrap()
    );
    assert_eq!(names(&tests), [["base", "left"]]);
    assert_eq!(
        names(&it.chains(&["left"], Folders::Each)),
        [["base", "alone", "left"]]
    );
    assert_eq!(
        names(&it.chains(&["top"], Folders::Each)),
        [["base", "left", "right", "top"]]
    );
    let plan = it.plan(&tests, &Mode::Tests);
    assert!(plan.steps().all(|(_, step)| step.crate_name != "alone"));
    assert!(plan.steps().any(|(_, step)| step.kind == Kind::Test));
}
