use super::*;
use crate::plan::{Mode, Plan};
use crate::session::{Found, Order, Policy};
use crate::simulate::{Random, World, file, library, plan, toolchain};

const PROVE: Mode = Mode::Prove { executable: None };

fn whys(world: &mut World, plan: &Plan, last: Option<&Record>, policy: Policy) -> Record {
    let session = world.run(plan, policy, 2, &mut Random(1));
    record(
        &session,
        &plan.aims()[0],
        Was::Proven,
        Vec::new(),
        last,
        policy == Policy::Afresh,
    )
}

fn why<'a>(record: &'a Record, step: &str) -> &'a Why {
    &record.steps.iter().find(|it| it.name == step).unwrap().why
}

#[test]
fn each_step_says_why_it_ran() {
    let mut world = World::default();
    let first = plan(&[library("a")], &PROVE);
    let before = whys(&mut world, &first, None, Policy::Reuse);
    assert!(before.steps.iter().all(|it| it.why == Why::New));
    let again = whys(&mut world, &first, Some(&before), Policy::Reuse);
    assert!(again.steps.iter().all(|it| it.why == Why::Reused));
    let asked = whys(&mut world, &first, Some(&before), Policy::Afresh);
    assert!(asked.steps.iter().all(|it| it.why == Why::Asked));

    let mut edited = library("a");
    edited
        .files
        .insert("proofs/lib/f.antt".to_owned(), file("another"));
    let edited = whys(
        &mut world,
        &plan(&[edited], &PROVE),
        Some(&before),
        Policy::Reuse,
    );
    let inputs = ["crates/a/proofs/lib/f.antt".to_owned()].into();
    assert_eq!(why(&edited, "a.theorem"), &Why::Changed { inputs });
    assert_eq!(why(&edited, "a.contracts"), &Why::Reused);
    let inputs = ["proofs/a.theorem".to_owned()].into();
    assert_eq!(why(&edited, "a.typing"), &Why::Changed { inputs });

    let mut fewer = library("a");
    fewer.files.remove("proofs/lib/f.antt");
    let fewer = whys(
        &mut world,
        &plan(&[fewer], &PROVE),
        Some(&before),
        Policy::Reuse,
    );
    let inputs = [
        "the command".to_owned(),
        "crates/a/proofs/lib/f.antt".to_owned(),
    ]
    .into();
    assert_eq!(why(&fewer, "a.theorem"), &Why::Changed { inputs });

    world.cache.clear();
    let lost = whys(&mut world, &first, Some(&before), Policy::Reuse);
    assert!(lost.steps.iter().all(|it| it.why == Why::Absent));
}

#[test]
fn a_damaged_entry_is_named() {
    let plan = plan(&[library("a")], &PROVE);
    let mut session = Session::new(&plan, toolchain(), Policy::Reuse, 1);
    let Some(Order::Look(id, _)) = session.next() else {
        panic!()
    };
    session.found(id, Found::Damaged("cut off".to_owned()));
    let record = record(
        &session,
        &plan.aims()[0],
        Was::Failed,
        Vec::new(),
        None,
        false,
    );
    let reason = "cut off".to_owned();
    assert_eq!(record.steps[0].why, Why::Damaged { reason });
}

#[test]
fn a_forced_step_is_explained_as_asked() {
    let plan = plan(&[library("a")], &PROVE);
    let mut session = Session::new(&plan, toolchain(), Policy::Reuse, 1);
    let id = plan.steps().next().unwrap().0;
    session.rerun(id);
    let record = record(
        &session,
        &plan.aims()[0],
        Was::Proven,
        Vec::new(),
        None,
        false,
    );
    assert_eq!(why(&record, "a.interface"), &Why::Asked);
}

#[test]
fn a_record_is_read_as_it_was_written_or_not_at_all() {
    let mut world = World::default();
    let record = whys(
        &mut world,
        &plan(&[library("a")], &PROVE),
        None,
        Policy::Reuse,
    );
    let text = serde_json::to_string(&record).unwrap();
    assert_eq!(serde_json::from_str::<Record>(&text).unwrap(), record);
    for (from, to) in [
        ("{\"was\"", "{\"is\":\"proven\",\"was\""),
        ("\"proven\"", "\"verified\""),
        ("\"has_failed\"", "\"failed\""),
        ("\"why\":\"new\"", "\"why\":\"old\""),
    ] {
        let other = text.replacen(from, to, 1);
        assert_ne!(other, text);
        assert!(serde_json::from_str::<Record>(&other).is_err(), "{to}");
    }
}
