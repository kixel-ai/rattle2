//! Reading parameters, writing them in another order, and reading them again.

use super::{note_bytes, note_error, note_some};
use crate::transport_parameters::{
    PreferredAddress, ReservedTransportParameter, TransportParameters,
};
use crate::{ConnectionId, Side};

fn note_address(log: &mut Vec<u64>, it: &PreferredAddress) {
    match it.address_v4 {
        Some(it) => {
            note_bytes(log, &it.ip().octets());
            log.push(it.port().into());
        }
        None => log.push(0),
    }
    match it.address_v6 {
        Some(it) => {
            note_bytes(log, &it.ip().octets());
            log.push(it.port().into());
        }
        None => log.push(0),
    }
    note_bytes(log, &it.connection_id);
    note_bytes(log, &it.stateless_reset_token);
}

fn note_cid(log: &mut Vec<u64>, cid: Option<ConnectionId>) {
    log.push(cid.is_some().into());
    if let Some(cid) = cid {
        note_bytes(log, &cid);
    }
}

fn note_flag(log: &mut Vec<u64>, flag: bool) {
    note_some(log, flag.then_some(1));
}

/// Notes them in the order that the port has for its slots.
fn note_all(log: &mut Vec<u64>, it: &TransportParameters) {
    let numbers = [
        it.max_idle_timeout,
        it.max_udp_payload_size,
        it.initial_max_data,
        it.initial_max_stream_data_bidi_local,
        it.initial_max_stream_data_bidi_remote,
        it.initial_max_stream_data_uni,
        it.initial_max_streams_bidi,
        it.initial_max_streams_uni,
        it.ack_delay_exponent,
        it.max_ack_delay,
        it.active_connection_id_limit,
    ];
    log.extend(numbers.map(|it| it.into_inner()));
    // Where a reserved one would be.
    log.push(0);
    log.push(it.stateless_reset_token.is_some().into());
    if let Some(token) = it.stateless_reset_token {
        note_bytes(log, &token);
    }
    note_flag(log, it.disable_active_migration);
    note_some(log, it.max_datagram_frame_size.map(|it| it.into_inner()));
    log.push(it.preferred_address.is_some().into());
    if let Some(it) = &it.preferred_address {
        note_address(log, it);
    }
    note_cid(log, it.original_dst_cid);
    note_cid(log, it.initial_src_cid);
    note_cid(log, it.retry_src_cid);
    note_flag(log, it.grease_quic_bit);
    note_some(log, it.min_ack_delay.map(|it| it.into_inner()));
    note_flag(log, it.reset_stream_at);
    log.extend(
        [
            it.max_receive_timestamps_per_ack,
            it.receive_timestamps_exponent,
        ]
        .map(|it| it.into_inner()),
    );
    note_some(log, it.initial_max_path_id.map(|it| it.0.into()));
    note_some(log, it.address_discovery.map(|it| it as u64));
    note_some(log, it.initial_max_path_id.map(|it| it.0.into()));
}

pub(crate) fn parameters(
    bytes: &[u8],
    client: bool,
    order: [u8; 26],
    mark: u64,
    log: &mut Vec<u64>,
) {
    let side = if client { Side::Client } else { Side::Server };
    let mut params = match TransportParameters::read(side, &mut &bytes[..]) {
        Ok(params) => params,
        Err(error) => return note_error(log, &error.into()),
    };
    note_all(log, &params);
    params.write_order = Some(order);
    if !mark.is_multiple_of(3) {
        params.grease_transport_parameter = Some(ReservedTransportParameter::chosen(
            mark,
            (mark % 16) as usize,
            [mark as u8; 16],
        ));
    }
    let mut out = Vec::new();
    params.write(&mut out);
    note_bytes(log, &out);
    match TransportParameters::read(side, &mut &out[..]) {
        Ok(params) => note_all(log, &params),
        Err(error) => note_error(log, &error.into()),
    }
}
