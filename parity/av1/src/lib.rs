//! Compares `rattle/av1_sequence` with moq-mux: each field of a sequence header, or which kind of failure there is.

mod inputs;
#[path = "../../words.rs"]
mod words;

use std::collections::BTreeMap;

use moq_mux::sequence::{Unread, parse, size_bits};
use port::{
    Color, DecoderModel, Error, Extension, FrameIds, Inter, ObuHeader, OperatingParameters,
    OperatingPoint, SequenceHeader, Timing,
};
use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;
use scuffle_av1::ObuHeader as RealHeader;
use scuffle_av1::seq::{self, SequenceHeaderObu};
use words::Work;

#[path = "../../../generated/av1_sequence/tests/said/mod.rs"]
mod said;

fn small(it: u64) -> u32 {
    it.try_into().expect("32 bits")
}

/// Our names for all of its fields. A new one of theirs doesn't compile.
fn ours(real: SequenceHeaderObu, (width_bits, height_bits): (u32, u32)) -> SequenceHeader {
    let SequenceHeaderObu {
        header:
            RealHeader {
                obu_type,
                size,
                extension_header,
            },
        seq_profile,
        still_picture,
        reduced_still_picture_header,
        timing_info,
        decoder_model_info,
        operating_points,
        max_frame_width,
        max_frame_height,
        frame_ids,
        use_128x128_superblock,
        enable_filter_intra,
        enable_intra_edge_filter,
        enable_interintra_compound,
        enable_masked_compound,
        enable_warped_motion,
        enable_dual_filter,
        enable_order_hint,
        enable_jnt_comp,
        enable_ref_frame_mvs,
        seq_force_screen_content_tools,
        seq_force_integer_mv,
        order_hint_bits,
        enable_superres,
        enable_cdef,
        enable_restoration,
        color_config:
            seq::ColorConfig {
                bit_depth,
                mono_chrome,
                num_planes,
                color_primaries,
                transfer_characteristics,
                matrix_coefficients,
                full_color_range,
                subsampling_x,
                subsampling_y,
                chroma_sample_position,
                separate_uv_delta_q,
            },
        film_grain_params_present,
    } = real;
    assert_eq!(num_planes, if mono_chrome { 1 } else { 3 });
    assert_eq!(enable_order_hint, order_hint_bits > 0);
    let point = |it: seq::OperatingPoint| OperatingPoint {
        idc: it.idc,
        level: it.seq_level_idx,
        is_high_tier: it.seq_tier,
        parameters: it.operating_parameters_info.map(|it| OperatingParameters {
            decoder_buffer_delay: small(it.decoder_buffer_delay),
            encoder_buffer_delay: small(it.encoder_buffer_delay),
            low_delay_mode: it.low_delay_mode_flag,
        }),
        initial_display_delay: it.initial_display_delay,
    };
    SequenceHeader {
        obu: ObuHeader {
            kind: obu_type.into(),
            extension: extension_header.map(|it| Extension {
                temporal_id: it.temporal_id,
                spatial_id: it.spatial_id,
            }),
            size,
        },
        profile: seq_profile,
        still_picture,
        reduced_still_picture_header,
        timing: timing_info.map(|it| Timing {
            num_units_in_display_tick: it.num_units_in_display_tick,
            time_scale: it.time_scale,
            num_ticks_per_picture: it.num_ticks_per_picture.map(small),
        }),
        decoder_model: decoder_model_info.map(|it| DecoderModel {
            buffer_delay_length: it.buffer_delay_length,
            num_units_in_decoding_tick: it.num_units_in_decoding_tick,
            buffer_removal_time_length: it.buffer_removal_time_length,
            frame_presentation_time_length: it.frame_presentation_time_length,
        }),
        operating_points: operating_points.into_iter().map(point).collect(),
        frame_width_bits: width_bits as u8,
        frame_height_bits: height_bits as u8,
        max_frame_width: small(max_frame_width),
        max_frame_height: small(max_frame_height),
        frame_ids: frame_ids.map(|it| FrameIds {
            delta_length: it.delta_frame_id_length,
            additional_length: it.additional_frame_id_length,
        }),
        use_128x128_superblock,
        filter_intra: enable_filter_intra,
        intra_edge_filter: enable_intra_edge_filter,
        inter: Inter {
            interintra_compound: enable_interintra_compound,
            masked_compound: enable_masked_compound,
            warped_motion: enable_warped_motion,
            dual_filter: enable_dual_filter,
            jnt_comp: enable_jnt_comp,
            ref_frame_mvs: enable_ref_frame_mvs,
            force_screen_content_tools: seq_force_screen_content_tools,
            force_integer_mv: seq_force_integer_mv,
            order_hint_bits,
        },
        superres: enable_superres,
        cdef: enable_cdef,
        restoration: enable_restoration,
        color: Color {
            bit_depth: bit_depth.try_into().expect("a depth"),
            mono_chrome,
            primaries: color_primaries,
            transfer: transfer_characteristics,
            matrix: matrix_coefficients,
            full_range: full_color_range,
            subsampling_x,
            subsampling_y,
            chroma_sample_position,
            separate_uv_delta_q,
        },
        film_grain_params_present,
    }
}

/// What both say of a unit, which is the same.
fn compare(unit: &[u8]) -> Result<SequenceHeader, Error> {
    let port = SequenceHeader::parse(unit);
    // moq-mux reads how long the sizes are apart from the rest.
    let real = parse(unit).map(|it| ours(it, size_bits(unit).expect("a header has both")));
    let agree = match (real, &port) {
        (Ok(real), Ok(port)) => real == *port,
        (Err(Unread::Unit), Err(error)) => ObuHeader::parse(unit) == Err(*error),
        (Err(Unread::Fields), Err(_)) => ObuHeader::parse(unit).is_ok(),
        _ => false,
    };
    assert!(
        agree,
        "{unit:02x?}\nmoq-mux {:?}\nport    {port:?}",
        parse(unit)
    );
    port
}

/// To see that the inputs reach each.
fn kind(it: &Result<SequenceHeader, Error>) -> String {
    match it {
        Err(error) => format!("{error:?}"),
        Ok(it) => format!(
            "profile {}{}{}{}",
            it.profile.min(3),
            if it.reduced_still_picture_header {
                " reduced"
            } else {
                ""
            },
            if it.timing.is_some() { " timing" } else { "" },
            if it.decoder_model.is_some() {
                " model"
            } else {
                ""
            },
        ),
    }
}

fn fuzz(count: u64) {
    let threads = std::thread::available_parallelism().map_or(1, |it| it.get() as u64);
    let part = |seed| {
        let mut random = Pcg64Mcg::seed_from_u64(seed);
        let mut kinds = BTreeMap::<String, u64>::new();
        for _ in 0..count.div_ceil(threads) {
            *kinds
                .entry(kind(&compare(&inputs::any(&mut random))))
                .or_default() += 1;
        }
        kinds
    };
    let mut kinds = BTreeMap::<String, u64>::new();
    std::thread::scope(|scope| {
        let parts: Vec<_> = (0..threads)
            .map(|it| scope.spawn(move || part(it)))
            .collect();
        for it in parts {
            for (kind, count) in it.join().expect("the two agree") {
                *kinds.entry(kind).or_default() += count;
            }
        }
    });
    println!("{kinds:#?}");
}

/// Of each kind a few, after all that real encoders wrote.
fn record() {
    let print = |unit: &[u8], keep: &str| {
        let hex: String = unit.iter().map(|it| format!("{it:02x}")).collect();
        println!("header {hex} {}{keep}", said::hash(&compare(unit)));
    };
    for it in inputs::REAL {
        print(&inputs::bytes(it), " keep");
    }
    let mut random = Pcg64Mcg::seed_from_u64(9);
    let mut kinds = BTreeMap::<_, usize>::new();
    for _ in 0..20_000 {
        let unit = inputs::any(&mut random);
        let count = kinds.entry(kind(&compare(&unit))).or_default();
        if *count < 40 && !unit.is_empty() {
            *count += 1;
            print(&unit, "");
        }
    }
}

/// Compares that many random units, after those of real encoders. Or prints units and a hash of what moq-mux says, for the tests
/// that can't download it.
pub fn run() {
    let (name, work) = words::asked();
    assert_eq!(name, "av1_sequence");
    match work {
        Work::Compare(count) => {
            for it in inputs::REAL {
                compare(&inputs::bytes(it)).expect("a real header");
            }
            fuzz(count);
        }
        Work::Record => record(),
    }
}
