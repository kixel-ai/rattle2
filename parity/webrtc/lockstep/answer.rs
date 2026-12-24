//! The port on each answer that moq-webrtc's own tests read.

use moq_webrtc_port as port;

use super::*;

pub(in crate::ice) fn same(
    data: &[u8],
    real: Option<&Unmapped<'_>>,
    password: &str,
    hmac: &dyn Sha1HmacProvider,
) {
    let twin = port::Unmapped::parse(data);
    assert_eq!(twin.is_some(), real.is_some());
    if let (Some(twin), Some(real)) = (twin, real) {
        let mac = hmac.sha1_hmac(password.as_bytes(), &[&twin.message()]);
        assert_eq!(twin.has_mac(mac), real.verify(password, hmac));
        assert_eq!(twin.id(), &data[8..20]);
    }
}
