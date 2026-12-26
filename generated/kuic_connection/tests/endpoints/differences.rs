//! What ours does where `kuic` does something else, or did before `parity/kuic_connection/patch.sh` changed its copy: one test for each entry
//! of the lists in rattle/kuic_connection/README.md.

use kuic_connection::{Congestion, Lost, Mark, VarInt, Wake};

use crate::net::{
    CLIENT, CLIENT_AT, Datagram, End, FIRST, LATENCY, MILLI, Pair, SERVER, SERVER_AT, START, Setup,
    forged, place, reset_token,
};
use crate::toy::{self, DATA, HANDSHAKE, INITIAL, Packet, varint};

const PING: u64 = 0x01;
const CRYPTO: u64 = 0x06;
const PATH_CHALLENGE: u64 = 0x1a;
const PATH_RESPONSE: u64 = 0x1b;
const CLOSE: u64 = 0x1c;

/// More than any number that a test's connections use by themselves.
const LATER: u64 = 200;

fn connected() -> Pair {
    Pair::connected(&Setup::new(), &Setup::new())
}

fn with(change: impl FnOnce(&mut Setup)) -> Setup {
    let mut setup = Setup::new();
    change(&mut setup);
    setup
}

fn challenge(byte: u8) -> Vec<u8> {
    [&[PATH_CHALLENGE as u8][..], &[byte; 8]].concat()
}

/// A STREAM frame of a client's first one-way stream.
fn stream(len: usize) -> Vec<u8> {
    [&[0x0a, 2][..], &varint(len as u64), &vec![1; len]].concat()
}

fn is_stream(kind: u64) -> bool {
    (0x08..=0x0f).contains(&kind)
}

fn code(it: VarInt) -> u64 {
    it.get()
}

/// The code of the fault that ended it, and the frame's type.
fn fault(end: &mut End) -> (u64, Option<u64>) {
    match end.lost() {
        Some(Lost::Fault(it, frame, _)) => (code(it), frame.map(code)),
        Some(_) => panic!("lost for another reason"),
        None => panic!("not lost"),
    }
}

fn read(all: &[Datagram], from_client: bool) -> Vec<Vec<Packet>> {
    all.iter()
        .map(|it| toy::open(&it.bytes, from_client, &FIRST))
        .collect()
}

fn size(all: &[Datagram]) -> usize {
    all.iter().map(|it| it.bytes.len()).sum()
}

// ---- Sending

#[test]
fn an_answer_to_another_address_goes_alone() {
    let mut pair = connected();
    pair.server.say(vec![4; 3000]);
    let elsewhere = place(9);
    let probe = [challenge(5), vec![0; 100]].concat();
    let probe = forged(true, DATA, LATER, &probe).seal(&FIRST);
    pair.give_from(true, elsewhere, probe.clone());
    let all = pair.send(false);
    // It's first, and all else goes to the path.
    assert!(all[0].to == elsewhere && all[1..].iter().all(|it| it.to == CLIENT_AT));
    assert!(all[0].bytes.len() <= 3 * probe.len());
    let packets = read(&all, false);
    assert_eq!(packets[0].len(), 1);
    assert_eq!(packets[0][0].frames(), [(PATH_RESPONSE, vec![5; 8])]);
    let later = packets[1..].iter().flatten();
    assert!(later.flat_map(Packet::frames).any(|it| is_stream(it.0)));
}

#[test]
fn an_answer_that_has_no_room_is_dropped() {
    let mut pair = connected();
    let elsewhere = place(9);
    let probe = forged(true, DATA, LATER, &challenge(5)).seal(&FIRST);
    pair.give_from(true, elsewhere, probe);
    let mut all = pair.send(false);
    // More comes from there, but the answer wasn't kept.
    let other = forged(true, DATA, LATER + 1, &[0; 1000]).seal(&FIRST);
    pair.give_from(true, elsewhere, other);
    all.extend(pair.server.alone(&mut pair.now, START + 5000 * MILLI));
    assert!(all.iter().all(|it| it.to != elsewhere));
    assert!(
        !read(&all, false)
            .concat()
            .iter()
            .any(|it| it.has(PATH_RESPONSE))
    );
}

/// The handshake ended, but no 1-RTT packet arrived yet. The server had this to say before.
fn just_confirmed(server: &Setup, says: usize) -> Pair {
    let mut pair = Pair::new(&Setup::new(), server);
    for it in pair.flight(true) {
        pair.server.receive(pair.now, &it);
    }
    pair.server.say(vec![4; says]);
    for to_server in [false, true] {
        for it in read(&pair.flight(to_server), to_server).concat() {
            if it.level != DATA {
                pair.give(to_server, it.seal(&FIRST));
            }
        }
    }
    assert!(pair.server.conn.is_confirmed());
    pair
}

/// Its server has to use the first key, which seals 40, as the client didn't acknowledge any packet yet.
fn runs_out() -> Pair {
    just_confirmed(&with(|it| it.seals = 40), 0)
}

#[test]
fn a_fault_keeps_the_datagrams_that_are_ready() {
    let mut pair = runs_out();
    pair.forge(true, DATA, LATER, &[PING as u8]);
    pair.server.say(vec![4; 100_000]);
    let packets = pair.packets(false).concat();
    assert_eq!(fault(&mut pair.server), (0x0f, None));
    // Each number went out, but for one that is skipped on purpose, and the last seal is the close's.
    let gaps = packets.windows(2).map(|it| it[1].number - it[0].number - 1);
    assert!(gaps.sum::<u64>() <= 1);
    let (last, before) = packets.split_last().expect("packets");
    assert!(before.iter().all(|it| !it.has(CLOSE)) && last.has(CLOSE));
}

#[test]
fn a_close_needs_a_seal_too() {
    let mut pair = runs_out();
    pair.server.say(vec![4; 100_000]);
    let mut closes = 0;
    let mut last = 0;
    for number in 0..64 {
        for it in pair.packets(false).concat() {
            closes += u32::from(it.has(CLOSE));
            last = it.number;
        }
        pair.forge(true, DATA, LATER + number, &[PING as u8]);
    }
    // It would answer six times, as `kuic` does with the same key. One of the numbers was skipped.
    assert!((1..6).contains(&closes) && last <= 40, "{closes} {last}");
}

#[test]
fn what_went_to_the_address_before_counts() {
    let mut pair = Pair::connected(&Setup::new(), &Setup::new());
    pair.server.say(vec![4; 50_000]);
    // The client moves, with little to show for it, and on.
    let (first, second) = (place(3), place(4));
    let move_there = |number| forged(true, DATA, number, &[PING as u8]).seal(&FIRST);
    pair.give_from(true, first, move_there(LATER));
    let to_first = pair.send(false);
    assert!(to_first.iter().any(|it| it.to == first));
    pair.give_from(true, second, move_there(LATER + 1));
    let mut all = to_first;
    all.extend(pair.server.alone(&mut pair.now, START + 20_000 * MILLI));
    for at in [first, second] {
        let there: Vec<_> = all.iter().filter(|it| it.to == at).cloned().collect();
        assert!(size(&there) <= 3 * move_there(LATER).len());
    }
}

#[test]
fn a_probe_of_the_handshake_asks_for_an_ack() {
    let mut pair = Pair::new(&Setup::new(), &Setup::new());
    for it in pair.flight(true) {
        pair.server.receive(pair.now, &it);
    }
    // Of the server's answer only its Initial arrives.
    let answer = read(&pair.flight(false), false).concat();
    let hello = answer.iter().find(|it| it.level == INITIAL).expect("one");
    pair.give(false, hello.seal(&FIRST));
    let mut now = pair.now;
    let probes = pair.client.alone(&mut now, START + 3000 * MILLI);
    let packets = read(&probes, true).concat();
    let later: Vec<_> = packets.iter().filter(|it| it.level == HANDSHAKE).collect();
    assert!(later.len() > 1 && later.iter().all(|it| it.has(PING)));
}

// ---- Receiving

#[test]
fn a_server_looks_at_the_token_first() {
    let token = vec![6; 20];
    let server = with(|it| it.retried = Some(([9; 8], token.clone())));
    let mut pair = Pair::new(&Setup::new(), &server);
    let hello = pair.packets(true).concat().remove(0);
    let with_token = |token: Vec<u8>| Packet {
        token,
        to: vec![9; 8],
        ..hello.clone()
    };
    pair.give(true, with_token(vec![7; 20]).seal(&[9; 8]));
    let count = |pair: &Pair| {
        pair.server
            .conn
            .stats()
            .expect("open")
            .frames_received
            .crypto
    };
    assert_eq!(count(&pair), 0);
    // Its number wasn't taken either.
    pair.give(true, with_token(token).seal(&[9; 8]));
    assert_eq!(count(&pair), 1);
}

#[test]
fn a_datagram_counts_where_it_moved_the_path() {
    let mut pair = Pair::connected(&Setup::new(), &Setup::new());
    pair.server.say(vec![4; 50_000]);
    let elsewhere = place(3);
    let moves = forged(true, DATA, LATER, &stream(1000)).seal(&FIRST);
    pair.give_from(true, elsewhere, moves.clone());
    let all = pair.send(false);
    let there: Vec<_> = all
        .iter()
        .filter(|it| it.to == elsewhere)
        .cloned()
        .collect();
    assert!((1200..=3 * moves.len()).contains(&size(&there)));
}

#[test]
fn a_packet_of_another_peer_is_not_acknowledged() {
    let mut pair = Pair::new(&Setup::new(), &Setup::new());
    for it in pair.flight(true) {
        pair.server.receive(pair.now, &it);
    }
    for it in pair.flight(false) {
        pair.client.receive(pair.now, &it);
    }
    let other = Packet {
        // It isn't from the ID that the server took.
        from: vec![3; 8],
        ..forged(false, HANDSHAKE, LATER, &[PING as u8])
    };
    pair.give(false, other.seal(&FIRST));
    pair.forge(false, HANDSHAKE, LATER + 1, &[PING as u8]);
    let said = read(&pair.flight(true), true).concat();
    let acked: Vec<_> = said
        .iter()
        .filter(|it| it.level == HANDSHAKE)
        .flat_map(Packet::acked)
        .collect();
    assert!(!acked.contains(&LATER) && acked.contains(&(LATER + 1)));
}

#[test]
fn a_frame_that_is_not_allowed_is_named_by_its_type() {
    let mut pair = Pair::new(&Setup::new(), &Setup::new());
    for it in pair.flight(true) {
        pair.server.receive(pair.now, &it);
    }
    // A close by the application, before the handshake ended.
    pair.forge(true, HANDSHAKE, LATER, &[0x1d, 1, 0]);
    assert_eq!(fault(&mut pair.server), (0x0a, Some(0x1d)));
}

// ---- The connection

#[test]
fn a_closed_connection_answers_fewer_and_fewer() {
    let mut pair = connected();
    pair.server
        .conn
        .close(pair.now, VarInt::from_u32(1), Vec::new());
    assert_eq!(pair.send(false).len(), 1);
    let mut answered = Vec::new();
    for count in 1..=20 {
        // What no key opens doesn't count.
        pair.give(true, [&[0x41][..], &SERVER, &[0; 40]].concat());
        assert!(pair.send(false).is_empty());
        pair.forge(true, DATA, LATER + count, &[PING as u8]);
        if !pair.send(false).is_empty() {
            answered.push(count);
        }
    }
    assert_eq!(answered, [1, 2, 4, 8, 16]);
}

#[test]
fn a_close_lasts_three_probe_timeouts() {
    // The peer would go after 100 ms without a word.
    let client = with(|it| it.config.idle_timeout = Some(100 * MILLI));
    let mut pair = Pair::new(&client, &Setup::new());
    pair.settle(START + 60 * MILLI);
    pair.server
        .conn
        .close(pair.now, VarInt::from_u32(1), Vec::new());
    pair.send(false);
    let end = pair.server.conn.next_timeout().expect("a time");
    assert!((100 * MILLI..3000 * MILLI).contains(&(end - pair.now)));
    // Nothing that comes puts that off.
    for count in 0..5 {
        pair.now += MILLI;
        pair.forge(true, DATA, LATER + count, &[PING as u8]);
        pair.send(false);
        assert_eq!(pair.server.conn.next_timeout(), Some(end));
    }
    assert!(!pair.server.is_drained);
    pair.server.handle_timeout(end);
    assert!(pair.server.is_drained);
}

#[test]
fn an_unreachable_peer_ends_only_a_handshake() {
    let mut pair = Pair::new(&Setup::new(), &Setup::new());
    pair.send(true);
    pair.client.conn.handle_unreachable(pair.now);
    assert!(matches!(pair.client.lost(), Some(Lost::Unreachable)));
    assert!(pair.send(true).is_empty());

    let mut pair = connected();
    pair.client.conn.handle_unreachable(pair.now);
    assert!(pair.client.lost().is_none());
}

#[test]
fn a_packet_to_another_id_than_the_first_is_dropped() {
    let mut pair = Pair::new(&Setup::new(), &Setup::new());
    for it in pair.flight(true) {
        pair.server.receive(pair.now, &it);
    }
    let first = forged(true, INITIAL, LATER, &[PING as u8]);
    let mut second = forged(true, HANDSHAKE, LATER, &[0x1c, 0, 0, 0]);
    second.to = FIRST.to_vec();
    let other = forged(true, HANDSHAKE, LATER, &[0x1c, 0, 0, 0]);
    pair.give(true, [first.seal(&FIRST), other.seal(&FIRST)].concat());
    assert!(pair.server.lost().is_none());
    let first = forged(true, INITIAL, LATER + 1, &[PING as u8]);
    pair.give(true, [first.seal(&FIRST), second.seal(&FIRST)].concat());
    assert!(matches!(pair.server.lost(), Some(Lost::PeerFault(..))));
}

/// A Retry of a server that chose this ID, with a token.
fn retry(chosen: &[u8; 8]) -> Vec<u8> {
    let mut out = vec![0xf0, 0, 0, 0, 1, 8];
    out.extend(CLIENT);
    out.push(8);
    out.extend(chosen);
    out.extend([6; 20]);
    let tag = kuic_connection::retry_tag(&FIRST, &out);
    out.extend(tag);
    out
}

#[test]
fn a_retry_acknowledges_nothing() {
    let mut pair = Pair::new(&Setup::new(), &Setup::new());
    let numbers: Vec<_> = pair
        .packets(true)
        .concat()
        .iter()
        .map(|it| it.number)
        .collect();
    let rtt = pair.client.conn.stats().expect("open").path.rtt;
    pair.now += 70 * MILLI;
    pair.give(false, retry(&[9; 8]));
    // Not even as a measure of how long a packet takes.
    let path = pair.client.conn.stats().expect("open").path;
    assert_eq!((path.rtt, path.lost_packets), (rtt, 0));
    // It says the same again, with new numbers and the token.
    let again = pair.send(true);
    let again: Vec<_> = again
        .iter()
        .flat_map(|it| toy::open(&it.bytes, true, &[9; 8]))
        .collect();
    assert!(
        again
            .iter()
            .all(|it| it.token == [6; 20] && it.to == [9; 8])
    );
    assert!(again[0].has(CRYPTO) && again[0].number > *numbers.last().expect("one"));
}

#[test]
fn a_server_ignores_a_retry() {
    let mut pair = Pair::new(&Setup::new(), &Setup::new());
    for it in pair.flight(true) {
        pair.server.receive(pair.now, &it);
    }
    pair.send(false);
    pair.give(true, retry(&[9; 8]));
    assert!(pair.server.lost().is_none() && pair.send(false).is_empty());
}

#[test]
fn a_retry_that_is_dropped_puts_off_nothing() {
    let setup = with(|it| it.config.handshake_timeout = 100 * MILLI);
    let mut pair = Pair::new(&setup, &Setup::new());
    pair.send(true);
    pair.now += 60 * MILLI;
    let mut bad = retry(&[9; 8]);
    *bad.last_mut().expect("bytes") ^= 1;
    pair.give(false, bad);
    pair.now += 50 * MILLI;
    pair.client.handle_timeout(pair.now);
    assert!(matches!(pair.client.lost(), Some(Lost::HandshakeTimeout)));
}

#[test]
fn the_first_packet_of_a_client_is_read_once() {
    let mut pair = Pair::new(&Setup::new(), &Setup::new());
    let all = pair.send(true);
    pair.server.receive(pair.now, &all[0]);
    let count = |pair: &Pair| {
        pair.server
            .conn
            .stats()
            .expect("open")
            .frames_received
            .crypto
    };
    let once = count(&pair);
    pair.server.receive(pair.now, &all[0]);
    assert!(once > 0 && count(&pair) == once);
}

#[test]
fn a_mark_alone_asks_for_no_ack() {
    let mut pair = connected();
    // The client owes nothing. An ACK that met congestion has no answer, or both would go on for good.
    let mut give = |payload: &[u8], number| {
        let datagram = Datagram {
            from: SERVER_AT,
            to: CLIENT_AT,
            mark: Some(Mark::Ce),
            bytes: forged(false, DATA, number, payload).seal(&FIRST),
        };
        pair.client.receive(pair.now, &datagram);
        pair.client.send(pair.now).len()
    };
    let ack = [0x02, 0, 0, 0, 0];
    assert_eq!(give(&ack, LATER), 0);
    assert_eq!(give(&[PING as u8], LATER + 1), 1);
}

#[test]
fn a_server_times_what_it_sent_before_the_handshake_ended() {
    let mut pair = just_confirmed(&Setup::new(), 100);
    // Nothing else came or went since, and that is sent again.
    let due = pair.server.conn.next_timeout().expect("a time");
    pair.server.handle_timeout(due.max(pair.now));
    let again = pair.packets(false).concat();
    assert!(
        again
            .iter()
            .flat_map(Packet::frames)
            .any(|it| is_stream(it.0))
    );
}

#[test]
fn keys_change_once_the_peer_acknowledged_one() {
    let mut pair = Pair::new(&Setup::new(), &Setup::new());
    assert!(!pair.client.conn.update_keys());
    pair.settle(START + 1000 * MILLI);
    assert!(pair.client.conn.update_keys());
    // None of this phase is acknowledged yet.
    assert!(!pair.client.conn.update_keys());
}

#[test]
fn a_stranger_changes_no_timer() {
    let mut pair = Pair::new(&Setup::new(), &Setup::new());
    let first = pair.send(true).remove(0);
    pair.server.receive(pair.now, &first);
    // As much as it may, so that it's at its limit.
    pair.send(false);
    let before = pair.server.conn.next_timeout();
    pair.now += MILLI;
    pair.give_from(true, place(9), vec![0x41; 1200]);
    assert_eq!(pair.server.conn.next_timeout(), before);
}

#[test]
fn a_client_keeps_no_packet_of_a_stranger() {
    for (from, is_kept) in [(place(9), false), (SERVER_AT, true)] {
        let mut pair = Pair::new(&Setup::new(), &Setup::new());
        for it in pair.flight(true) {
            pair.server.receive(pair.now, &it);
        }
        let answer = read(&pair.flight(false), false).concat();
        let of = |level| answer.iter().filter(move |it| it.level == level);
        // A packet of the handshake comes before the keys that open it.
        let early = forged(false, HANDSHAKE, LATER, &[PING as u8]);
        pair.give_from(false, from, early.seal(&FIRST));
        pair.send(true);
        for it in of(INITIAL) {
            pair.give(false, it.seal(&FIRST));
        }
        let said = read(&pair.flight(true), true).concat();
        assert_eq!(
            said.iter()
                .any(|it| it.level == HANDSHAKE && it.acked().contains(&LATER)),
            is_kept
        );
    }
}

#[test]
fn handshake_data_needs_no_ping() {
    let mut pair = Pair::new(&Setup::new(), &Setup::new());
    pair.send(true);
    let now = &mut pair.now;
    let probes = pair.client.alone(now, START + 3000 * MILLI);
    let packets = read(&probes, true).concat();
    assert!(packets.len() > 2 && packets.iter().all(|it| it.has(CRYPTO) && !it.has(PING)));
}

#[test]
fn bytes_that_say_nothing_count_too() {
    let server = with(|it| it.config.handshake_timeout = u64::MAX);
    let mut pair = Pair::new(&Setup::new(), &server);
    let mut came = 0;
    for it in pair.flight(true) {
        came += it.bytes.len();
        pair.server.receive(pair.now, &it);
    }
    // It says the same again until it may not.
    let mut sent = size(&pair.server.alone(&mut pair.now, START + 60_000 * MILLI));
    assert!((3 * came - 1200..=3 * came).contains(&sent));
    // 0-RTT, which nobody reads.
    let mut early = forged(true, HANDSHAKE, LATER, &[0; 1000]).seal(&FIRST);
    early[0] = 0xd1;
    pair.give(true, early);
    sent += size(&pair.server.alone(&mut pair.now, START + 120_000 * MILLI));
    assert!(sent > 3 * came);
}

#[test]
fn a_close_in_the_handshake_is_answered() {
    let mut pair = Pair::new(&Setup::new(), &Setup::new());
    for it in pair.flight(true) {
        pair.server.receive(pair.now, &it);
    }
    for it in pair.flight(false) {
        pair.client.receive(pair.now, &it);
    }
    pair.flight(true);
    // The client is done, but doesn't know yet that the server is.
    assert!(!pair.client.conn.is_confirmed());
    pair.forge(false, HANDSHAKE, LATER, &[0x1c, 1, 0, 0]);
    assert!(matches!(pair.client.lost(), Some(Lost::PeerFault(..))));
    assert!(pair.packets(true).concat().iter().any(|it| it.has(CLOSE)));
    assert!(pair.client.is_draining);
}

#[test]
fn a_reset_connection_drains() {
    let mut pair = connected();
    // The server forgot the ID that the client sends to.
    pair.client.conn.ping();
    let to = pair.packets(true).concat().remove(0).to;
    let reset = [&[0x40][..], &[0; 30], &reset_token(&to)].concat();
    pair.give(false, reset);
    assert!(matches!(pair.client.lost(), Some(Lost::Reset)));
    assert!(pair.client.is_draining && !pair.client.is_drained && pair.send(true).is_empty());
    let end = pair.client.conn.next_timeout().expect("a time");
    assert!(end > pair.now + 2 * LATENCY);
    pair.client.handle_timeout(end);
    assert!(pair.client.is_drained);
}

#[test]
fn an_answer_to_a_challenge_lets_it_go_on() {
    let mut pair = connected();
    pair.server.say(vec![4; 50_000]);
    pair.client_at = place(3);
    pair.client.conn.ping();
    let mut came = 0;
    for it in pair.flight(true) {
        came += it.bytes.len();
        pair.server.receive(pair.now, &it);
    }
    // The address before gets a challenge too.
    let is_there = |it: &Datagram| it.to == place(3);
    let until = pair.now + 3000 * MILLI;
    let all: Vec<_> = pair
        .server
        .alone(&mut pair.now, until)
        .into_iter()
        .filter(is_there)
        .collect();
    assert!(size(&all) <= 3 * came);
    let packets = read(&all, false).concat();
    let mut challenges = packets
        .iter()
        .flat_map(Packet::frames)
        .filter(|it| it.0 == PATH_CHALLENGE);
    let token = challenges.next_back().expect("one").1;
    pair.forge(
        true,
        DATA,
        LATER,
        &[vec![PATH_RESPONSE as u8], token].concat(),
    );
    let until = pair.now + 3000 * MILLI;
    let all: Vec<_> = pair
        .server
        .alone(&mut pair.now, until)
        .into_iter()
        .filter(is_there)
        .collect();
    assert!(size(&all) > 50_000);
}

// ---- Several paths

/// Two that take two paths, and have opened both.
fn on_two_paths(setup: &Setup) -> Pair {
    let mut pair = Pair::connected(setup, setup);
    assert_eq!(pair.open_path(1), 1);
    pair
}

/// Whether what the client says goes on the first path.
fn is_on_first(pair: &mut Pair) -> bool {
    pair.client.say(vec![4; 100]);
    let all = pair.send(true);
    let on_first = all.iter().any(|it| it.from == CLIENT_AT);
    pair.settle(pair.now + 1000 * MILLI);
    on_first
}

#[test]
fn several_paths_wake_nobody_who_waits_for_the_end() {
    let mut pair = Pair::new(&Setup::several(2), &Setup::several(2));
    assert!(pair.client.lost().is_none());
    pair.settle(START + 1000 * MILLI);
    assert_eq!(pair.open_path(1), 1);
    assert!(!pair.client.wakes.contains(&Wake::Closed));
    pair.client
        .conn
        .close(pair.now, VarInt::from_u32(1), Vec::new());
    pair.send(true);
    assert!(pair.client.wakes.contains(&Wake::Closed));
}

#[test]
fn a_repeated_handshake_done_wakes_nobody() {
    let mut pair = on_two_paths(&Setup::several(2));
    // It has nothing to send, and waits for that.
    assert!(pair.send(true).is_empty());
    pair.client.wakes.clear();
    pair.forge(false, DATA, LATER, &[0x1e]);
    assert!(!pair.client.wakes.contains(&Wake::Transmit));
}

#[test]
fn an_ack_of_any_path_lets_the_keys_change() {
    let mut pair = on_two_paths(&Setup::several(2));
    assert!(pair.client.conn.update_keys());
    assert!(!pair.client.conn.update_keys());
    // The client hears nothing on the first path, so the other has the first packet of this phase that is acknowledged.
    pair.deaf = Some(CLIENT_AT);
    pair.client.conn.ping();
    pair.settle(pair.now + 3000 * MILLI);
    assert!(pair.client.conn.update_keys());
}

#[test]
fn marks_count_before_a_path_takes_the_data_back() {
    let asked = |pair: &Pair| {
        let stats = pair.client.conn.stats().expect("open");
        stats.frames_sent.ack_frequency
    };
    let window = |pair: &Pair, path| {
        let it = pair.client.conn.path_stats(path).expect("a path");
        it.window / u64::from(it.mtu)
    };
    // How often the client asks for other ACKs as the first path takes the data back.
    let asks = |is_marked: bool| {
        let mut setup = Setup::several(2);
        setup.config.congestion = Congestion::Cubic;
        let mut pair = on_two_paths(&setup);
        for _ in 0..20 {
            if window(&pair, 0) < 24 {
                pair.client.say(vec![4; 30_000]);
                pair.settle(pair.now + 1000 * MILLI);
            }
        }
        // It asks for none before its first path leaves slow start.
        pair.marked = Some(CLIENT_AT);
        pair.client.say(vec![4; 3000]);
        pair.settle(pair.now + 1000 * MILLI);
        pair.marked = None;
        // An ACK for a quarter of the window is 4 packets here, and at least 2 less on the other path, or after another mark.
        let windows = [0, 1].map(|path| window(&pair, path));
        assert!(
            (16..22).contains(&windows[0]) && windows[1] < 12,
            "{windows:?}"
        );
        let first = asked(&pair);
        // Its packets arrive, but it hears nothing of that, and moves the data.
        pair.deaf = Some(CLIENT_AT);
        pair.client.conn.ping();
        pair.settle(pair.now + 1000 * MILLI);
        assert!(!is_on_first(&mut pair));
        // It takes the data back only from a path that is worse.
        assert!(pair.client.conn.set_backup(pair.now, 1, true).is_ok());
        pair.settle(pair.now + 100 * MILLI);
        let moved = asked(&pair);
        assert_eq!(moved, first + 1);
        pair.deaf = None;
        pair.marked = is_marked.then_some(CLIENT_AT);
        pair.settle(pair.now + 10_000 * MILLI);
        assert!(is_on_first(&mut pair));
        asked(&pair) - moved
    };
    assert!(asks(false) > 0);
    assert_eq!(asks(true), 0);
}
