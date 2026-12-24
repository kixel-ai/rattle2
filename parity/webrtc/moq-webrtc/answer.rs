//! What `cases.rt` calls to read an answer without XOR-MAPPED-ADDRESS.

use super::*;

#[derive(Debug)]
struct Fake;

impl Sha1HmacProvider for Fake {
    fn sha1_hmac(&self, key: &[u8], payloads: &[&[u8]]) -> [u8; 20] {
        crate::open::mac(key, &payloads.concat())
    }
}

pub(crate) fn unmapped(data: &[u8], password: &[u8]) -> Option<(Vec<u8>, bool)> {
    let answer = Unmapped::parse(data)?;
    let password = std::str::from_utf8(password).expect("a password");
    let mut buf = [0; 128];
    StunMessage::binding_role_conflict_reply(answer.trans_id())
        .to_bytes(None, &mut buf, |_, _| [0; 20])
        .expect("a reply fits");
    Some((buf[8..20].to_vec(), answer.verify(password, &Fake)))
}
