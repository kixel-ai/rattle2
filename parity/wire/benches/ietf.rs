//! What a group costs from one session to another in moq-transport, with the translated sessions and with moq-net's own, for `just rs-bench moq_ietf_session`.

#[path = "../src/driver.rs"]
mod driver;

mod port {
    pub use moq_ietf_session::{Endpoint, Event, Reader, Start, Step, Stream, Track};
    pub const VERSION: &str = "moq-transport-23";

    pub fn endpoint(is_client: bool) -> Endpoint {
        Endpoint::new(4 << 20, 4096, 2048, is_client)
    }

    /// Offers the track that is timed.
    pub fn publish(endpoint: &mut Endpoint, track: Track) -> bool {
        endpoint.publish("a/b", "video", track)
    }

    /// Asks for it.
    pub fn subscribe(endpoint: &mut Endpoint, track: Track) -> bool {
        endpoint
            .subscribe("a/b", "video", Start::Oldest, None, 0, track)
            .is_some()
    }

    /// It asks nothing of who moves the bytes.
    pub fn says_nothing(_event: &Event) -> bool {
        false
    }
}

impl driver::Feeds for port::Endpoint {}

include!("../src/delivery.rs");
