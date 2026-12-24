//! The event of `qlog` that a path of `kuic` makes. Nothing here writes one.

pub mod events {
    #[derive(Default)]
    pub struct ExData;

    pub mod quic {
        pub struct RecoveryMetricsUpdated {
            pub ex_data: super::ExData,
            pub min_rtt: Option<f32>,
            pub smoothed_rtt: Option<f32>,
            pub latest_rtt: Option<f32>,
            pub rtt_variance: Option<f32>,
            pub pto_count: Option<u16>,
            pub congestion_window: Option<u64>,
            pub bytes_in_flight: Option<u64>,
            pub ssthresh: Option<u64>,
            pub packets_in_flight: Option<u64>,
            pub pacing_rate: Option<u64>,
        }
    }
}
