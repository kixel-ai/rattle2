//! A child of moq-hls's `export/renditions.rs`, whose set takes only what a catalog gives.

use super::{Arc, Producer, Rendition};

/// The least `EXT-X-TARGETDURATION`, which is that of the first catalog.
pub(crate) fn set_baseline(producer: &Producer, least: u64) {
    let mut feed = producer.fanout.feed.write().ok().expect("it is open");
    feed.baseline = Some(least);
}

/// Adds one as `sync` does it.
pub(crate) fn register(producer: &Producer, rendition: Rendition) -> Arc<Rendition> {
    let mut added = producer.register(vec![rendition]);
    added.pop().expect("the one we gave")
}

/// Fails every rendition, as a catalog that fails does.
pub(crate) fn fail(producer: &Producer) {
    producer.fanout.fail(crate::Error::NoVariants);
}
