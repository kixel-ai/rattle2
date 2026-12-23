// ---- `fetch.sh` appends this to kuic's transport_parameters.rs, which only makes a random one.
impl ReservedTransportParameter {
    pub(crate) fn chosen(
        random: u64,
        payload_len: usize,
        payload: [u8; Self::MAX_PAYLOAD_LEN],
    ) -> Self {
        let id = 31 * (random % ((1 << 62) - 27) / 31) + 27;
        Self {
            id: VarInt::from_u64(id).unwrap(),
            payload,
            payload_len,
        }
    }
}
