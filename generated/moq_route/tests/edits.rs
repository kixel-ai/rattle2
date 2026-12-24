//! What one edit of a peer's costs at once, however many claims lie above the prefixes that it asks for.

use moq_route::{
    Attr, Broadcast, Change, Changed, Claim, Edit, Filing, Msg, Node, NodeName, Own, Port, Role,
};

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;

thread_local! {
    /// How often this thread took memory.
    static TAKEN: Cell<usize> = const { Cell::new(0) };
}

// SAFETY: `System` does it all.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        TAKEN.set(TAKEN.get().wrapping_add(1));
        // SAFETY: As the caller promises.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        // SAFETY: As the caller promises.
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// How often it took memory.
fn count<T>(act: impl FnOnce() -> T) -> (T, usize) {
    let before = TAKEN.get();
    let result = act();
    (result, TAKEN.get().wrapping_sub(before))
}

fn live(epoch: u64) -> Change {
    Change::Live(Claim {
        item: Attr { epoch, above: 0 },
        cost: 0,
        priority: 0,
        draining: false,
        unavailable: false,
        chain: Vec::new(),
        marked: false,
    })
}

/// A node with so many claims at "room", and a peer that has asked for nothing yet.
fn node(claims: usize) -> (Node, u64) {
    let me = NodeName {
        relay: 1,
        marked: false,
    };
    let mut node = Node::new(me, true, 0).unwrap();
    let own = |claim| Own {
        filing: Filing {
            marked: false,
            remote: false,
        },
        changed: Changed {
            broadcast: Broadcast {
                path: "room".to_owned(),
                identity: format!("{claim}"),
                minted: false,
            },
            change: live(1),
        },
    };
    node.own((0..claims).map(own).collect()).unwrap();
    let port = Port {
        cost: 1,
        priority: 0,
        upstream: false,
        local: false,
        view_local: false,
        role: Role::Scoped(Vec::new()),
    };
    let key = node.connect(1, port).unwrap();
    node.flush();
    (node, key)
}

/// How often a peer's edit for so many prefixes takes memory, and at most one read of what it is told.
fn costs(prefixes: usize, claims: usize) -> (usize, usize) {
    let (mut node, key) = node(claims);
    let edit = Edit {
        remove: Vec::new(),
        add: (0..prefixes).map(|it| format!("room/{it:04}")).collect(),
    };
    let ((), edited) = count(|| {
        node.recv(key, Msg::Ask(edit)).unwrap();
        node.flush();
    });
    let mut told = 0;
    let mut read = 0;
    loop {
        let (msg, cost) = count(|| node.wire(key));
        read = read.max(cost);
        match msg {
            Some(Msg::Announce { changes }) => told += changes.len(),
            Some(_) => {}
            None => break,
        }
    }
    assert_eq!(
        (told, node.presented(key)),
        (prefixes * claims, prefixes * claims)
    );
    (edited, read)
}

/// The peer pays for its prefixes as it asks, and for the claims above them only as it reads, a part at a time.
#[test]
fn an_edit_costs_the_same_below_any_number_of_claims() {
    // Miri is slow, and these still fill a part of 64.
    let (few, many, claims) = if cfg!(miri) {
        (4, 8, 16)
    } else {
        (16, 1024, 64)
    };
    let [(edited, _), (same, part)] = [1, claims].map(|it| costs(few, it));
    assert_eq!(edited, same);
    let [(edited, _), (same, read)] = [1, claims].map(|it| costs(many, it));
    assert_eq!((edited, part), (same, read));
}
