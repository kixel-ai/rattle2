// ---- `fetch.sh` appends this to kuic's connection/spaces.rs, which keeps it to itself.
impl Dedup {
    pub(super) fn missing(&self, low: u64, high: u64) -> Option<u64> {
        self.smallest_missing_in_interval(low, high)
    }
}

impl PendingAcks {
    pub(super) fn asked(&self) -> (u64, u64) {
        (self.ack_eliciting_threshold, self.reordering_threshold)
    }
}
