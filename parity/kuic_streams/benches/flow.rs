//! One endpoint that sends to another, over a network that loses some packets. `streams.rs` has this twice, for `kuic`'s own
//! endpoints and for the port's.

use std::collections::VecDeque;

use super::edge::{Config, Endpoint, VarInt, Wake};
use crate::{Flow, Work};

/// What fills a packet, but for its frame.
const BYTES: [u8; 1150] = [7; 1150];
const PACKET: usize = 1200;

fn varint(number: u64) -> VarInt {
    VarInt::new(number).expect("it is below 2^62")
}

fn config(is_server: bool) -> Config {
    Config {
        is_server,
        max_bi: varint(0),
        max_uni: varint(2000),
        receive_window: varint(16 << 20),
        stream_receive_window: varint(8 << 20),
        first_bi_window: varint(0),
        send_window: 16 << 20,
        receive_rate: None,
        send_fairness: true,
        resets_at: true,
        datagram_receive_buffer: Some(1 << 20),
        datagram_send_buffer: 1 << 20,
        packet_size: PACKET,
    }
}

fn open(client: &mut Endpoint) -> VarInt {
    let id = client.open(true, None, 0);
    id.ok().flatten().expect("the server lets it open more")
}

/// Reads what is there, and returns how much that was.
fn read(server: &mut Endpoint, id: VarInt) -> u64 {
    let mut sum = 0;
    while let Ok(Some(lease)) = server.lease(id, 1) {
        let bytes = server.leased(id);
        assert_eq!(bytes.len(), lease.len);
        sum += bytes.len() as u64;
        server.give_back(id, lease.len, None);
        if lease.fin {
            break;
        }
    }
    sum
}

/// Does what each that is to be called again would do.
fn wake(server: &mut Endpoint) -> u64 {
    let mut sum = 0;
    while let Some(wake) = server.next_wake() {
        match wake {
            Wake::Read(id) => sum += read(server, varint(id)),
            Wake::Accept(true) => sum += accept(server),
            Wake::Datagram => sum += datagrams(server),
            _ => {}
        }
    }
    sum
}

fn accept(server: &mut Endpoint) -> u64 {
    let mut sum = 0;
    while let Ok(Some(id)) = server.accept(true) {
        sum += read(server, id);
    }
    sum
}

fn datagrams(server: &mut Endpoint) -> u64 {
    let mut sum = 0;
    while let Ok(Some(bytes)) = server.receive_datagram() {
        sum += bytes.len() as u64;
    }
    sum
}

/// How many bytes arrived and how many packets it took, both of which `kuic` and the port have to agree on.
pub(crate) fn run(it: Flow) -> (u64, u64) {
    let mut client = Endpoint::new(config(false)).expect("the limits are fine");
    let mut server = Endpoint::new(config(true)).expect("the limits are fine");
    client.start(config(true));
    server.start(config(false));
    let ids: Vec<VarInt> = match it.work {
        Work::Long(streams) => (0..streams).map(|_| open(&mut client)).collect(),
        Work::Short | Work::Datagrams => vec![],
    };
    // Each packet that the client didn't hear of yet, and whether it is lost.
    let mut flight = VecDeque::new();
    let mut sum = accept(&mut server) + datagrams(&mut server);
    let mut sent = 0;
    for step in 0..it.packets {
        match it.work {
            Work::Long(streams) => {
                let id = ids[(step % streams) as usize];
                assert!(matches!(client.write(id, &BYTES), Ok(Some(1150))));
            }
            Work::Short => {
                let id = open(&mut client);
                assert!(matches!(client.write(id, &BYTES), Ok(Some(1150))));
                assert!(client.finish(id).is_ok());
                client.release(id);
            }
            Work::Datagrams => assert!(client.send_datagram(&BYTES, None, 0).is_ok()),
        }
        while client.can_send(PACKET)
            && let Some(packet) = client.transmit(PACKET, step)
        {
            sent += 1;
            let is_lost = it.lost != 0 && sent % it.lost == 0;
            if !is_lost {
                assert!(server.receive(&packet.bytes, step).is_ok());
                sum += wake(&mut server);
            }
            flight.push_back((packet.number, is_lost));
        }
        while server.can_send(PACKET)
            && let Some(packet) = server.transmit(PACKET, step)
        {
            assert!(client.receive(&packet.bytes, step).is_ok());
            server.acked(packet.number);
            server.end_acks();
        }
        // One ACK for every two packets.
        if step % 2 == 0 {
            while flight.len() > it.in_flight {
                match flight.pop_front() {
                    Some((number, true)) => client.lost(number),
                    Some((number, false)) => client.acked(number),
                    None => {}
                }
            }
            client.end_acks();
        }
        while client.next_wake().is_some() {}
    }
    (sum, sent)
}
