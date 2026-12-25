//! What a node pays for a peer that asks for many prefixes below the same claims, beside moq's own, for
//! `just rs-bench moq_route`. The cases are those of moq-net's `benches/routes.rs`.

use moq_net::fuzz::RouteAsker;
use moq_route::{
    Attr, Broadcast, Change, Changed, Claim, Edit, Filing, Hop, Msg, Node, NodeName, Offer, Own,
    Port, Role,
};
use std::fmt;
use swole::bench;

#[derive(Clone, Copy)]
struct Shape {
    prefixes: usize,
    claims: usize,
    is_port: bool,
}

impl fmt::Display for Shape {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let by = if self.is_port { "port" } else { "moq" };
        write!(f, "{}p_{}c/{by}", self.prefixes, self.claims)
    }
}

fn shapes() -> Vec<Shape> {
    let all = [(16, 1), (1024, 1), (16, 64), (1024, 64)];
    all.into_iter()
        .flat_map(|(prefixes, claims)| {
            [true, false].map(|is_port| Shape {
                prefixes,
                claims,
                is_port,
            })
        })
        .collect()
}

/// As moq's `RouteAsker`, over the port.
struct Asker {
    node: Node,
    /// The peer that asks.
    peer: u64,
    /// Another relay, which claims what the node's own first claim does, dearer.
    far: u64,
    rev: u64,
}

const FAR: NodeName = NodeName {
    relay: 9,
    marked: false,
};

fn port(role: Role) -> Port {
    Port {
        cost: 1,
        priority: 0,
        upstream: false,
        local: false,
        view_local: false,
        role,
    }
}

fn changed(claim: usize, epoch: u64, cost: u64) -> Changed {
    let broadcast = Broadcast {
        path: "room/live".to_owned(),
        identity: format!("{claim:032}"),
        minted: false,
    };
    let change = Change::Live(Claim {
        item: Attr { epoch, above: 0 },
        cost,
        priority: i8::MAX,
        draining: false,
        unavailable: false,
        chain: Vec::new(),
        marked: false,
    });
    Changed { broadcast, change }
}

impl Asker {
    fn new(claims: usize) -> Asker {
        let me = NodeName {
            relay: 1,
            marked: false,
        };
        let mut node = Node::new(me, true, 0).unwrap();
        let far = node.connect(1, port(Role::Routing(FAR))).unwrap();
        node.recv(far, Msg::Edited).unwrap();
        let offer = Offer {
            path: vec![Hop {
                node: FAR,
                session: 0,
            }],
            draining: false,
            priority: i8::MAX,
            cost: 0,
            marked: false,
        };
        let route = Msg::Route {
            origin: FAR,
            offer: Some(offer),
        };
        node.recv(far, route).unwrap();
        let peer = node.connect(2, port(Role::Scoped(Vec::new()))).unwrap();
        let mut asker = Asker {
            node,
            peer,
            far,
            rev: 0,
        };
        for claim in 0..claims {
            asker.own(claim);
        }
        asker.outbid();
        asker
    }

    fn own(&mut self, claim: usize) {
        self.rev += 1;
        let filing = Filing {
            marked: false,
            remote: false,
        };
        let changed = changed(claim, 0, self.rev);
        self.node.own(vec![Own { filing, changed }]).unwrap();
    }

    /// Takes all that a session is told and serves, and gives how much that was.
    fn drain(&mut self, key: u64) -> usize {
        let mut count = 0;
        while self.node.wire(key).is_some() {
            count += 1;
        }
        while self.node.serve(key).is_some() {
            count += 1;
        }
        count
    }

    fn ask(&mut self, prefixes: usize) -> usize {
        let edit = Edit {
            remove: Vec::new(),
            add: (0..prefixes).map(|it| format!("room/live/{it}")).collect(),
        };
        self.node.recv(self.peer, Msg::Ask(edit)).unwrap();
        self.node.flush();
        self.drain(self.peer)
    }

    fn reclaim(&mut self) -> usize {
        self.own(0);
        self.drain(self.far);
        self.drain(self.peer)
    }

    fn outbid(&mut self) -> usize {
        self.rev += 1;
        let claims = Msg::Claims {
            origin: FAR,
            changes: vec![changed(0, 0, (1 << 32) + self.rev)],
            floor: self.rev,
        };
        self.node.recv(self.far, claims).unwrap();
        self.node.flush();
        self.drain(self.far);
        self.drain(self.peer)
    }
}

enum Either {
    Port(Asker),
    Moq(RouteAsker),
}

impl Either {
    fn new(shape: Shape) -> Either {
        if shape.is_port {
            Either::Port(Asker::new(shape.claims))
        } else {
            Either::Moq(RouteAsker::new(shape.claims))
        }
    }

    fn ask(&mut self, prefixes: usize) -> usize {
        match self {
            Either::Port(it) => it.ask(prefixes),
            Either::Moq(it) => it.ask(prefixes),
        }
    }
}

fn asking(shape: Shape) -> (Either, Shape) {
    (Either::new(shape), shape)
}

fn asked(shape: Shape) -> (Either, Shape) {
    let (mut it, shape) = asking(shape);
    let told = it.ask(shape.prefixes);
    assert_eq!(told, 1 + shape.prefixes * (shape.claims + 1), "{shape}");
    (it, shape)
}

/// The peer asks for all the prefixes, and reads what answers that. It gives the node back, so that its end doesn't count.
#[bench(args = shapes(), setup = asking)]
fn ask((mut it, shape): (Either, Shape)) -> (Either, usize) {
    let told = it.ask(shape.prefixes);
    (it, told)
}

/// One of the node's claims changes, which the peer is told at each prefix.
#[bench(args = shapes(), setup = asked)]
fn reclaim((it, shape): &mut (Either, Shape)) {
    let told = match it {
        Either::Port(it) => it.reclaim(),
        Either::Moq(it) => it.reclaim(),
    };
    assert_eq!(told, shape.prefixes);
}

/// A dearer claim of the same broadcast changes, which the peer is told nothing of.
#[bench(args = shapes(), setup = asked)]
fn outbid((it, _): &mut (Either, Shape)) {
    let told = match it {
        Either::Port(it) => it.outbid(),
        Either::Moq(it) => it.outbid(),
    };
    assert_eq!(told, 0);
}

/// The peer's session closes, and then all of the node goes.
#[bench(args = shapes(), setup = asked)]
fn leave((it, _): (Either, Shape)) {
    match it {
        Either::Port(mut it) => it.node.disconnect(it.peer),
        Either::Moq(it) => it.leave(),
    }
}

fn main() {
    swole::main();
}
