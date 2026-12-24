//! What safe Rust can do wrong with a machine: answer with an old number, or call it after its end.

use moq_reconnect::{
    Address, Backoff, Config, End, Fate, Goaway, Machine, Named, Order, Place, Redirect, Restart,
    Tier, Verdict, Why,
};

const SECOND: u64 = 1_000_000_000;

fn address(id: u64) -> Address {
    let place = Place {
        endpoint: id,
        host: 0,
        tier: Tier::Encrypted,
        is_local: false,
    };
    Address {
        id,
        place,
        is_fixed: false,
    }
}

fn config() -> Config {
    Config {
        backoff: Backoff {
            initial: SECOND,
            multiplier: 2,
            max: Some(8 * SECOND),
            healthy: SECOND,
            window: None,
        },
        redirect: Redirect::SameHost,
        handover: 10 * SECOND,
        restart: Restart::Redial,
        connect: Some(30 * SECOND),
        is_once: false,
        is_pinned: false,
        is_patient: true,
        is_direct: false,
        is_signed: false,
    }
}

fn machine(config: Config) -> Machine {
    let addresses = vec![address(7), address(8)];
    Machine::new(config, addresses.into(), 0).unwrap_or_else(|why| panic!("{why:?}"))
}

/// A machine with a session, and the number of that.
fn serving() -> (Machine, u64) {
    let mut machine = machine(config());
    let Some(Order::Dial { id, address: 7 }) = machine.next(0, 0) else {
        panic!("no dial");
    };
    assert!(machine.connected(0, id, false));
    machine.accepted(id);
    assert_eq!(machine.next(0, 0), Some(Order::Established(id)));
    (machine, id)
}

#[test]
fn an_answer_to_an_old_dial_changes_nothing() {
    let mut machine = machine(config());
    assert_eq!(
        machine.next(0, 0),
        Some(Order::Dial { id: 0, address: 7 })
    );
    let late = 5 * SECOND;
    assert_eq!(machine.next(late, 0), Some(Order::Abandon(0)));
    assert_eq!(
        machine.next(late, 0),
        Some(Order::Dial { id: 1, address: 8 })
    );
    let before = machine.state();
    assert!(!machine.connected(late, 0, false), "so Rust closes it");
    machine.failed(late, 0, 9, Verdict::Settled, 0);
    assert!(!machine.probed(late, 0, true, 0));
    assert!(!machine.signed(0) && !machine.unsigned(0, 9));
    assert_eq!(machine.state(), before);
    assert!(machine.connected(late, 1, false));
    assert!(!machine.connected(late, 1, false), "it was answered");
}

/// Found by moq's policy beside this one: it had the number of the next dial.
#[test]
fn a_question_that_came_too_late_has_its_own_number() {
    let mut machine = machine(Config {
        is_signed: true,
        ..config()
    });
    let Some(Order::Sign { id: 0, .. }) = machine.next(0, 0) else {
        panic!("no question");
    };
    assert!(machine.signed(0));
    let Some(Order::Sign { id: 1, why, .. }) = machine.next(5 * SECOND, 0) else {
        panic!("no question for the other address");
    };
    assert_eq!(why, Some(Why::Slow(0)));
}

#[test]
fn an_end_gives_back_each_session_once() {
    let (mut machine, first) = serving();
    // The first session is healthy, and its peer sends us elsewhere.
    let goaway = Goaway {
        to: Named::There(address(9)),
        deadline: None,
    };
    machine.goaway(first, goaway);
    let now = 2 * SECOND;
    assert_eq!(machine.next(now, 0), Some(Order::Migrating));
    let Some(Order::Dial { id, address: 9 }) = machine.next(now, 0) else {
        panic!("no dial");
    };
    assert!(machine.connected(now, id, false));
    // It would tell next that the first one is over its time.
    let later = 20 * SECOND;
    assert_eq!(
        machine.next(later, 0),
        Some(Order::Release {
            id: first,
            fate: Fate::Overdue
        })
    );
    assert_eq!(machine.end()[..], [id]);
    over(&mut machine, id);

    let (mut machine, first) = serving();
    machine.goaway(first, goaway);
    assert_eq!(machine.next(now, 0), Some(Order::Migrating));
    machine.closed(first, 3);
    assert_eq!(machine.end()[..], [first]);
    over(&mut machine, first);
}

#[test]
fn nothing_comes_after_done() {
    let mut machine = machine(Config {
        is_once: true,
        ..config()
    });
    let Some(Order::Dial { id, .. }) = machine.next(0, 0) else {
        panic!("no dial");
    };
    machine.failed(0, id, 4, Verdict::Settled, 0);
    assert_eq!(
        machine.next(0, 0),
        Some(Order::Done(End::Failed(Why::Said(4))))
    );
    over(&mut machine, id);
}

/// Every call of a machine that is over does nothing.
fn over(machine: &mut Machine, id: u64) {
    assert!(!machine.connected(0, id, false));
    assert!(!machine.probed(0, id, true, 0));
    assert!(!machine.signed(id) && !machine.unsigned(id, 0));
    machine.failed(0, id, 0, Verdict::Retry, 0);
    machine.fallback(0, id, 0);
    machine.closed(id, 0);
    machine.handover();
    machine.revoked(0);
    assert_eq!(machine.next(100 * SECOND, 0), None);
    assert!(machine.end().is_empty() && machine.addresses().is_empty());
    assert_eq!((machine.live(), machine.old()), (None, None));
}
