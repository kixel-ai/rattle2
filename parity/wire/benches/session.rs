//! What a group costs from one session to another, with the translated sessions and with moq-net's own, for `just rs-bench moq_session`.

#[path = "../src/driver.rs"]
mod driver;

mod port {
    pub use moq_session::{Endpoint, Event, Identity, Info, Reader, Start, Step, Stream, Track};
    pub const VERSION: &str = "moq-lite-07";

    pub fn endpoint(_is_client: bool) -> Endpoint {
        Endpoint::new(4 << 20, 4096, 2048)
    }

    /// Offers the track that is timed.
    pub fn publish(endpoint: &mut Endpoint, track: Track) -> bool {
        let identity = Identity::named("i").unwrap();
        endpoint.publish("a/b", &identity, "video", Info::new(), track)
    }

    /// Asks for it.
    pub fn subscribe(endpoint: &mut Endpoint, track: Track) -> bool {
        endpoint
            .subscribe("a/b", None, "video", Start::Oldest, None, 0, track)
            .is_some()
    }

    /// It asks nothing of who moves the bytes.
    pub fn says_nothing(event: &Event) -> bool {
        matches!(event, Event::Setup(_))
    }
}

impl driver::Feeds for port::Endpoint {}

include!("../src/delivery.rs");
