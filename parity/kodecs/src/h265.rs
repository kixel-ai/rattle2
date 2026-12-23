//! `rattle/kodecs_h265/src/cases.rt` again, over the real `kodecs-h265`.
//!
//! Every struct is taken apart without `..`, so that a new field doesn't go unnoticed.

use std::cell::RefCell;
use std::io::Cursor;
use std::path::Path;

use kodecs_h265::{
    CpbSpec, Error, Hrd, Nalu, NaluType, Parser, Point, Pps, PpsRangeExtension, PpsSccExtension,
    PredWeightTable, ProfileInfo, ProfileTierLevel, Rect, RefPicListModification, ScalingLists,
    ShortTermRefPicSet, SliceHeader, Sps, SpsRangeExtension, SpsSccExtension, SubLayerHrd, Vps,
    Vui,
};
use rand::rngs::StdRng;
use rand::{Rng, RngExt};

use crate::Target;

const MAX_BYTES: usize = 1 << 24;

pub const TARGETS: &[Target] = &[
    Target {
        name: "mutated",
        real: |bytes| Some(stream(bytes)),
        ours: |bytes| Some(kodecs_h265_wire::stream(bytes).bytes().to_vec()),
        input: mutated,
        label: |_| LAST.take(),
        recorded: 0,
    },
    Target {
        name: "stream",
        real: |bytes| Some(stream(bytes)),
        ours: |bytes| Some(kodecs_h265_wire::stream(bytes).bytes().to_vec()),
        input: generated,
        label: |_| LAST.take(),
        recorded: 1,
    },
];

thread_local! {
    /// What the last unit was, for `label`.
    static LAST: RefCell<String> = const { RefCell::new(String::new()) };
}

fn fixtures(root: &Path) -> Vec<Vec<u8>> {
    let folder = root.join("kodecs-h265/tests/data");
    let mut paths: Vec<_> = std::fs::read_dir(folder)
        .expect("`fetch.sh` downloads them")
        .map(|it| it.expect("an entry").path())
        .collect();
    paths.sort();
    assert_eq!(paths.len(), 7);
    paths
        .iter()
        .map(|it| std::fs::read(it).expect("a stream"))
        .collect()
}

/// The streams of kodecs' tests, which x265 and others encoded.
pub fn captures(root: &Path) -> Vec<(&'static str, Vec<u8>)> {
    let all = fixtures(root).into_iter().chain(edges());
    all.map(|it| ("stream", it)).collect()
}

// ---- What kodecs says

trait Put {
    fn put(&self, out: &mut Vec<u8>);
}

macro_rules! numbers {
    ($($from:ty as $to:ty),*) => {$(
        impl Put for $from {
            fn put(&self, out: &mut Vec<u8>) {
                out.extend(<$to>::from(*self).to_le_bytes());
            }
        }
    )*};
}
numbers!(
    bool as u8, u8 as u8, u16 as u32, u32 as u32, i8 as i64, i16 as i64, i32 as i64, i64 as i64
);

impl<T: Put> Put for [T] {
    fn put(&self, out: &mut Vec<u8>) {
        for it in self {
            it.put(out);
        }
    }
}

impl<T: Put, const N: usize> Put for [T; N] {
    fn put(&self, out: &mut Vec<u8>) {
        self[..].put(out);
    }
}

impl<T: Put> Put for Vec<T> {
    fn put(&self, out: &mut Vec<u8>) {
        self[..].put(out);
    }
}

macro_rules! put {
    ($out:expr, $($it:expr),* $(,)?) => {{ $( $it.put($out); )* }};
}

impl Put for Error {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Error::Eof => out.push(200),
            Error::Golomb => out.push(201),
            Error::Range { value, min, max } => put!(out, 202u8, value, min, max),
            Error::Fit(value) => put!(out, 203u8, value),
            Error::Invalid(name) => put!(out, 204u8, name.as_bytes()),
            Error::Unsupported(name) => put!(out, 205u8, name.as_bytes()),
            Error::NalType(kind) => put!(out, 206u8, kind.value()),
            Error::MissingSps(id) => put!(out, 207u8, id),
            Error::MissingPps(id) => put!(out, 208u8, id),
            Error::Budget => out.push(209),
            Error::Level => out.push(210),
            _ => panic!("{self:?} isn't known"),
        }
    }
}

impl<T: Put> Put for &T {
    fn put(&self, out: &mut Vec<u8>) {
        (**self).put(out);
    }
}

impl Put for ProfileInfo {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            profile_space,
            tier_flag,
            profile_idc,
            profile_compatibility_flag: _,
            constraint_indicator_flags,
            progressive_source_flag,
            interlaced_source_flag,
            non_packed_constraint_flag,
            frame_only_constraint_flag,
            max_12bit_constraint_flag,
            max_10bit_constraint_flag,
            max_8bit_constraint_flag,
            max_422chroma_constraint_flag,
            max_420chroma_constraint_flag,
            max_monochrome_constraint_flag,
            intra_constraint_flag,
            one_picture_only_constraint_flag,
            lower_bit_rate_constraint_flag,
            max_14bit_constraint_flag,
            inbld_flag,
        } = self;
        let bits = |them: &[&bool]| {
            them.iter()
                .fold(0, |bits: u8, it| bits << 1 | u8::from(**it))
        };
        put!(
            out,
            profile_space,
            tier_flag,
            profile_idc,
            self.profile_compatibility_flags(),
            constraint_indicator_flags,
            bits(&[
                progressive_source_flag,
                interlaced_source_flag,
                non_packed_constraint_flag,
                frame_only_constraint_flag
            ]),
            bits(&[
                max_12bit_constraint_flag,
                max_10bit_constraint_flag,
                max_8bit_constraint_flag,
                max_422chroma_constraint_flag
            ]),
        );
        let second = bits(&[
            max_420chroma_constraint_flag,
            max_monochrome_constraint_flag,
            intra_constraint_flag,
            one_picture_only_constraint_flag,
            lower_bit_rate_constraint_flag,
        ]);
        // Without the extended profiles, only one flag is left, which we keep in its place in the byte.
        let compatible = |idc: usize| {
            usize::from(self.profile_idc) == idc || self.profile_compatibility_flag[idc]
        };
        let second = if (4..=11).any(compatible) {
            second
        } else {
            second * 8
        };
        put!(out, second, max_14bit_constraint_flag, inbld_flag);
    }
}

impl Put for ProfileTierLevel {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            general,
            general_level_idc,
            sub_layer_profile_present_flag,
            sub_layer_level_present_flag,
            sub_layer,
            sub_layer_level_idc,
        } = self;
        put!(
            out,
            general,
            general_level_idc,
            sub_layer_profile_present_flag,
            sub_layer_level_present_flag,
            sub_layer,
            sub_layer_level_idc
        );
    }
}

impl Put for CpbSpec {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            bit_rate_value_minus1,
            cpb_size_value_minus1,
            cpb_size_du_value_minus1,
            bit_rate_du_value_minus1,
            cbr_flag,
        } = self;
        put!(
            out,
            bit_rate_value_minus1,
            cpb_size_value_minus1,
            cpb_size_du_value_minus1,
            bit_rate_du_value_minus1,
            cbr_flag
        );
    }
}

impl Put for SubLayerHrd {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            fixed_pic_rate_general_flag,
            fixed_pic_rate_within_cvs_flag,
            elemental_duration_in_tc_minus1,
            low_delay_hrd_flag,
            cpb_cnt_minus1,
            nal,
            vcl,
        } = self;
        put!(
            out,
            fixed_pic_rate_general_flag,
            fixed_pic_rate_within_cvs_flag,
            elemental_duration_in_tc_minus1,
            low_delay_hrd_flag,
            cpb_cnt_minus1,
            nal.len() as u8,
            nal,
            vcl.len() as u8,
            vcl
        );
    }
}

impl Put for Hrd {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            nal_hrd_parameters_present_flag,
            vcl_hrd_parameters_present_flag,
            sub_pic_hrd_params_present_flag,
            tick_divisor_minus2,
            du_cpb_removal_delay_increment_length_minus1,
            sub_pic_cpb_params_in_pic_timing_sei_flag,
            dpb_output_delay_du_length_minus1,
            bit_rate_scale,
            cpb_size_scale,
            cpb_size_du_scale,
            initial_cpb_removal_delay_length_minus1,
            au_cpb_removal_delay_length_minus1,
            dpb_output_delay_length_minus1,
            sub_layers,
        } = self;
        put!(
            out,
            nal_hrd_parameters_present_flag,
            vcl_hrd_parameters_present_flag,
            sub_pic_hrd_params_present_flag,
            tick_divisor_minus2,
            du_cpb_removal_delay_increment_length_minus1,
            sub_pic_cpb_params_in_pic_timing_sei_flag,
            dpb_output_delay_du_length_minus1,
            bit_rate_scale,
            cpb_size_scale,
            cpb_size_du_scale,
            initial_cpb_removal_delay_length_minus1,
            au_cpb_removal_delay_length_minus1,
            dpb_output_delay_length_minus1,
            sub_layers.len() as u8,
            sub_layers
        );
    }
}

impl Put for ScalingLists {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            scaling_list_dc_coef_minus8_16x16,
            scaling_list_dc_coef_minus8_32x32,
            scaling_list_4x4,
            scaling_list_8x8,
            scaling_list_16x16,
            scaling_list_32x32,
        } = self;
        put!(
            out,
            scaling_list_4x4,
            scaling_list_8x8,
            scaling_list_16x16,
            scaling_list_32x32,
            scaling_list_dc_coef_minus8_16x16,
            scaling_list_dc_coef_minus8_32x32
        );
    }
}

impl Put for ShortTermRefPicSet {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            inter_ref_pic_set_prediction_flag,
            delta_idx_minus1,
            delta_rps_sign,
            abs_delta_rps_minus1,
            num_negative_pics,
            num_positive_pics,
            used_by_curr_pic_s0,
            used_by_curr_pic_s1,
            delta_poc_s0,
            delta_poc_s1,
            num_delta_pocs,
        } = self;
        put!(
            out,
            inter_ref_pic_set_prediction_flag,
            delta_idx_minus1,
            delta_rps_sign,
            abs_delta_rps_minus1,
            num_negative_pics,
            delta_poc_s0,
            used_by_curr_pic_s0,
            num_positive_pics,
            delta_poc_s1,
            used_by_curr_pic_s1,
            *num_delta_pocs as u8
        );
    }
}

impl Put for Vps {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            video_parameter_set_id,
            base_layer_internal_flag,
            base_layer_available_flag,
            max_layers_minus1,
            max_sub_layers_minus1,
            temporal_id_nesting_flag,
            profile_tier_level,
            sub_layer_ordering_info_present_flag,
            max_dec_pic_buffering_minus1,
            max_num_reorder_pics,
            max_latency_increase_plus1,
            max_layer_id,
            num_layer_sets_minus1,
            timing_info_present_flag,
            num_units_in_tick,
            time_scale,
            poc_proportional_to_timing_flag,
            num_ticks_poc_diff_one_minus1,
            hrd_layer_set_idx,
            cprms_present_flag,
            hrd_parameters,
            extension_flag,
        } = self;
        put!(
            out,
            video_parameter_set_id,
            base_layer_internal_flag,
            base_layer_available_flag,
            max_layers_minus1,
            max_sub_layers_minus1,
            temporal_id_nesting_flag,
            profile_tier_level,
            sub_layer_ordering_info_present_flag,
            max_dec_pic_buffering_minus1,
            max_num_reorder_pics,
            max_latency_increase_plus1,
            max_layer_id,
            num_layer_sets_minus1,
            timing_info_present_flag
        );
        if *timing_info_present_flag {
            put!(
                out,
                num_units_in_tick,
                time_scale,
                poc_proportional_to_timing_flag,
                num_ticks_poc_diff_one_minus1
            );
        }
        assert_eq!(hrd_layer_set_idx.len(), hrd_parameters.len());
        assert_eq!(cprms_present_flag.len(), hrd_parameters.len());
        for i in 0..hrd_parameters.len() {
            put!(
                out,
                true,
                hrd_layer_set_idx[i],
                cprms_present_flag[i],
                hrd_parameters[i]
            );
        }
        put!(out, false, extension_flag);
    }
}

impl Put for Vui {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            aspect_ratio_info_present_flag,
            aspect_ratio_idc,
            sar_width,
            sar_height,
            overscan_info_present_flag,
            overscan_appropriate_flag,
            video_signal_type_present_flag,
            video_format,
            video_full_range_flag,
            colour_description_present_flag,
            colour_primaries,
            transfer_characteristics,
            matrix_coeffs,
            chroma_loc_info_present_flag,
            chroma_sample_loc_type_top_field,
            chroma_sample_loc_type_bottom_field,
            neutral_chroma_indication_flag,
            field_seq_flag,
            frame_field_info_present_flag,
            default_display_window_flag,
            def_disp_win_left_offset,
            def_disp_win_right_offset,
            def_disp_win_top_offset,
            def_disp_win_bottom_offset,
            timing_info_present_flag,
            num_units_in_tick,
            time_scale,
            poc_proportional_to_timing_flag,
            num_ticks_poc_diff_one_minus1,
            hrd_parameters_present_flag,
            hrd,
            bitstream_restriction_flag,
            tiles_fixed_structure_flag,
            motion_vectors_over_pic_boundaries_flag,
            restricted_ref_pic_lists_flag,
            min_spatial_segmentation_idc,
            max_bytes_per_pic_denom,
            max_bits_per_min_cu_denom,
            log2_max_mv_length_horizontal,
            log2_max_mv_length_vertical,
        } = self;
        put!(
            out,
            aspect_ratio_info_present_flag,
            aspect_ratio_idc,
            sar_width,
            sar_height,
            overscan_info_present_flag,
            overscan_appropriate_flag,
            video_signal_type_present_flag,
            video_format,
            video_full_range_flag,
            colour_description_present_flag,
            colour_primaries,
            transfer_characteristics,
            matrix_coeffs,
            chroma_loc_info_present_flag,
            chroma_sample_loc_type_top_field,
            chroma_sample_loc_type_bottom_field,
            neutral_chroma_indication_flag,
            field_seq_flag,
            frame_field_info_present_flag,
            default_display_window_flag,
            def_disp_win_left_offset,
            def_disp_win_right_offset,
            def_disp_win_top_offset,
            def_disp_win_bottom_offset,
            timing_info_present_flag,
            num_units_in_tick,
            time_scale,
            poc_proportional_to_timing_flag,
            num_ticks_poc_diff_one_minus1,
            hrd_parameters_present_flag,
            hrd,
            bitstream_restriction_flag,
            tiles_fixed_structure_flag,
            motion_vectors_over_pic_boundaries_flag,
            restricted_ref_pic_lists_flag,
            min_spatial_segmentation_idc,
            max_bytes_per_pic_denom,
            max_bits_per_min_cu_denom,
            log2_max_mv_length_horizontal,
            log2_max_mv_length_vertical
        );
    }
}

impl Put for SpsRangeExtension {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            transform_skip_rotation_enabled_flag,
            transform_skip_context_enabled_flag,
            implicit_rdpcm_enabled_flag,
            explicit_rdpcm_enabled_flag,
            extended_precision_processing_flag,
            intra_smoothing_disabled_flag,
            high_precision_offsets_enabled_flag,
            persistent_rice_adaptation_enabled_flag,
            cabac_bypass_alignment_enabled_flag,
        } = self;
        put!(
            out,
            transform_skip_rotation_enabled_flag,
            transform_skip_context_enabled_flag,
            implicit_rdpcm_enabled_flag,
            explicit_rdpcm_enabled_flag,
            extended_precision_processing_flag,
            intra_smoothing_disabled_flag,
            high_precision_offsets_enabled_flag,
            persistent_rice_adaptation_enabled_flag,
            cabac_bypass_alignment_enabled_flag
        );
    }
}

impl Put for SpsSccExtension {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            curr_pic_ref_enabled_flag,
            palette_mode_enabled_flag,
            palette_max_size,
            delta_palette_max_predictor_size,
            palette_predictor_initializers_present_flag,
            num_palette_predictor_initializers_minus1,
            palette_predictor_initializer,
            motion_vector_resolution_control_idc,
            intra_boundary_filtering_disabled_flag,
        } = self;
        put!(
            out,
            curr_pic_ref_enabled_flag,
            palette_mode_enabled_flag,
            palette_max_size,
            delta_palette_max_predictor_size,
            palette_predictor_initializers_present_flag,
            num_palette_predictor_initializers_minus1,
            palette_predictor_initializer,
            motion_vector_resolution_control_idc,
            intra_boundary_filtering_disabled_flag
        );
    }
}

impl Put for Sps {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            video_parameter_set_id,
            max_sub_layers_minus1,
            temporal_id_nesting_flag,
            profile_tier_level,
            seq_parameter_set_id,
            chroma_format_idc,
            separate_colour_plane_flag,
            pic_width_in_luma_samples,
            pic_height_in_luma_samples,
            conformance_window_flag,
            conf_win_left_offset,
            conf_win_right_offset,
            conf_win_top_offset,
            conf_win_bottom_offset,
            bit_depth_luma_minus8,
            bit_depth_chroma_minus8,
            log2_max_pic_order_cnt_lsb_minus4,
            sub_layer_ordering_info_present_flag,
            max_dec_pic_buffering_minus1,
            max_num_reorder_pics,
            max_latency_increase_plus1,
            log2_min_luma_coding_block_size_minus3,
            log2_diff_max_min_luma_coding_block_size,
            log2_min_luma_transform_block_size_minus2,
            log2_diff_max_min_luma_transform_block_size,
            max_transform_hierarchy_depth_inter,
            max_transform_hierarchy_depth_intra,
            scaling_list_enabled_flag,
            scaling_list_data_present_flag,
            scaling_list,
            amp_enabled_flag,
            sample_adaptive_offset_enabled_flag,
            pcm_enabled_flag,
            pcm_sample_bit_depth_luma_minus1,
            pcm_sample_bit_depth_chroma_minus1,
            log2_min_pcm_luma_coding_block_size_minus3,
            log2_diff_max_min_pcm_luma_coding_block_size,
            pcm_loop_filter_disabled_flag,
            num_short_term_ref_pic_sets,
            short_term_ref_pic_set,
            long_term_ref_pics_present_flag,
            num_long_term_ref_pics_sps,
            lt_ref_pic_poc_lsb_sps,
            used_by_curr_pic_lt_sps_flag,
            temporal_mvp_enabled_flag,
            strong_intra_smoothing_enabled_flag,
            vui_parameters_present_flag,
            vui_parameters,
            extension_present_flag,
            range_extension_flag,
            range_extension,
            multilayer_extension_flag,
            inter_view_mv_vert_constraint_flag,
            three_d_extension_flag,
            scc_extension_flag,
            scc_extension,
            extension_4bits,
            min_cb_log2_size_y,
            ctb_log2_size_y,
            ctb_size_y,
            pic_height_in_ctbs_y,
            pic_width_in_ctbs_y,
            pic_size_in_ctbs_y,
            chroma_array_type,
            wp_offset_half_range_y,
            wp_offset_half_range_c,
            max_tb_log2_size_y,
            pic_size_in_samples_y,
        } = self;
        assert_eq!(
            *min_cb_log2_size_y,
            u32::from(*log2_min_luma_coding_block_size_minus3) + 3
        );
        assert_eq!(*ctb_size_y, 1 << ctb_log2_size_y);
        assert_eq!(
            usize::from(*num_short_term_ref_pic_sets),
            short_term_ref_pic_set.len()
        );
        let Rect {
            min: Point { x: left, y: top },
            max: Point {
                x: right,
                y: bottom,
            },
        } = self.visible_rectangle();
        put!(
            out,
            video_parameter_set_id,
            max_sub_layers_minus1,
            temporal_id_nesting_flag,
            profile_tier_level,
            seq_parameter_set_id,
            chroma_format_idc,
            separate_colour_plane_flag,
            chroma_array_type,
            pic_width_in_luma_samples,
            pic_height_in_luma_samples,
            conformance_window_flag,
            conf_win_left_offset,
            conf_win_right_offset,
            conf_win_top_offset,
            conf_win_bottom_offset,
            left,
            top,
            right,
            bottom,
            pic_size_in_samples_y,
            bit_depth_luma_minus8,
            bit_depth_chroma_minus8,
            log2_max_pic_order_cnt_lsb_minus4,
            sub_layer_ordering_info_present_flag,
            max_dec_pic_buffering_minus1,
            max_num_reorder_pics,
            max_latency_increase_plus1,
            log2_min_luma_coding_block_size_minus3,
            log2_diff_max_min_luma_coding_block_size,
            log2_min_luma_transform_block_size_minus2,
            log2_diff_max_min_luma_transform_block_size,
            max_transform_hierarchy_depth_inter,
            max_transform_hierarchy_depth_intra,
            pic_width_in_ctbs_y,
            pic_height_in_ctbs_y,
            pic_size_in_ctbs_y,
            *ctb_log2_size_y as u8,
            *max_tb_log2_size_y as u8,
        );
        put!(
            out,
            scaling_list_enabled_flag,
            scaling_list_data_present_flag,
            scaling_list,
            amp_enabled_flag,
            sample_adaptive_offset_enabled_flag,
            pcm_enabled_flag,
            pcm_sample_bit_depth_luma_minus1,
            pcm_sample_bit_depth_chroma_minus1,
            log2_min_pcm_luma_coding_block_size_minus3,
            log2_diff_max_min_pcm_luma_coding_block_size,
            pcm_loop_filter_disabled_flag,
            num_short_term_ref_pic_sets,
            short_term_ref_pic_set,
            long_term_ref_pics_present_flag,
            num_long_term_ref_pics_sps,
            lt_ref_pic_poc_lsb_sps,
            used_by_curr_pic_lt_sps_flag,
            temporal_mvp_enabled_flag,
            strong_intra_smoothing_enabled_flag,
            vui_parameters_present_flag,
            vui_parameters,
            extension_present_flag,
            range_extension_flag,
            multilayer_extension_flag,
            three_d_extension_flag,
            scc_extension_flag,
            extension_4bits,
            range_extension,
            inter_view_mv_vert_constraint_flag,
            scc_extension,
            i64::from(*wp_offset_half_range_y),
            i64::from(*wp_offset_half_range_c),
            self.max_dpb_size() as u32,
        );
    }
}

impl Put for PpsRangeExtension {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            log2_max_transform_skip_block_size_minus2,
            cross_component_prediction_enabled_flag,
            chroma_qp_offset_list_enabled_flag,
            diff_cu_chroma_qp_offset_depth,
            chroma_qp_offset_list_len_minus1,
            cb_qp_offset_list,
            cr_qp_offset_list,
            log2_sao_offset_scale_luma,
            log2_sao_offset_scale_chroma,
        } = self;
        put!(
            out,
            log2_max_transform_skip_block_size_minus2,
            cross_component_prediction_enabled_flag,
            chroma_qp_offset_list_enabled_flag,
            diff_cu_chroma_qp_offset_depth,
            chroma_qp_offset_list_len_minus1
        );
        for (cb, cr) in cb_qp_offset_list.iter().zip(cr_qp_offset_list) {
            put!(out, cb, cr);
        }
        put!(
            out,
            log2_sao_offset_scale_luma,
            log2_sao_offset_scale_chroma
        );
    }
}

impl Put for PpsSccExtension {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            curr_pic_ref_enabled_flag,
            residual_adaptive_colour_transform_enabled_flag,
            slice_act_qp_offsets_present_flag,
            act_y_qp_offset_plus5,
            act_cb_qp_offset_plus5,
            act_cr_qp_offset_plus3,
            palette_predictor_initializers_present_flag,
            num_palette_predictor_initializers,
            monochrome_palette_flag,
            luma_bit_depth_entry_minus8,
            chroma_bit_depth_entry_minus8,
            palette_predictor_initializer,
        } = self;
        put!(
            out,
            curr_pic_ref_enabled_flag,
            residual_adaptive_colour_transform_enabled_flag,
            slice_act_qp_offsets_present_flag,
            act_y_qp_offset_plus5,
            act_cb_qp_offset_plus5,
            act_cr_qp_offset_plus3,
            palette_predictor_initializers_present_flag,
            num_palette_predictor_initializers,
            monochrome_palette_flag,
            luma_bit_depth_entry_minus8,
            chroma_bit_depth_entry_minus8,
            palette_predictor_initializer
        );
    }
}

impl Put for Pps {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            pic_parameter_set_id,
            seq_parameter_set_id,
            dependent_slice_segments_enabled_flag,
            output_flag_present_flag,
            num_extra_slice_header_bits,
            sign_data_hiding_enabled_flag,
            cabac_init_present_flag,
            num_ref_idx_l0_default_active_minus1,
            num_ref_idx_l1_default_active_minus1,
            init_qp_minus26,
            constrained_intra_pred_flag,
            transform_skip_enabled_flag,
            cu_qp_delta_enabled_flag,
            diff_cu_qp_delta_depth,
            cb_qp_offset,
            cr_qp_offset,
            slice_chroma_qp_offsets_present_flag,
            weighted_pred_flag,
            weighted_bipred_flag,
            transquant_bypass_enabled_flag,
            tiles_enabled_flag,
            entropy_coding_sync_enabled_flag,
            num_tile_columns_minus1,
            num_tile_rows_minus1,
            uniform_spacing_flag,
            column_width_minus1,
            row_height_minus1,
            loop_filter_across_tiles_enabled_flag,
            loop_filter_across_slices_enabled_flag,
            deblocking_filter_control_present_flag,
            deblocking_filter_override_enabled_flag,
            deblocking_filter_disabled_flag,
            beta_offset_div2,
            tc_offset_div2,
            scaling_list_data_present_flag,
            scaling_list,
            lists_modification_present_flag,
            log2_parallel_merge_level_minus2,
            slice_segment_header_extension_present_flag,
            extension_present_flag,
            range_extension_flag,
            range_extension,
            scc_extension_flag,
            scc_extension,
            extension_4bits,
            qp_bd_offset_y,
            sps: _,
        } = self;
        put!(
            out,
            pic_parameter_set_id,
            seq_parameter_set_id,
            dependent_slice_segments_enabled_flag,
            output_flag_present_flag,
            num_extra_slice_header_bits,
            sign_data_hiding_enabled_flag,
            cabac_init_present_flag,
            num_ref_idx_l0_default_active_minus1,
            num_ref_idx_l1_default_active_minus1,
            init_qp_minus26,
            constrained_intra_pred_flag,
            transform_skip_enabled_flag,
            cu_qp_delta_enabled_flag,
            diff_cu_qp_delta_depth,
            cb_qp_offset,
            cr_qp_offset,
            i64::from(*qp_bd_offset_y),
            slice_chroma_qp_offsets_present_flag,
            weighted_pred_flag,
            weighted_bipred_flag,
            transquant_bypass_enabled_flag,
            entropy_coding_sync_enabled_flag,
            tiles_enabled_flag,
            num_tile_columns_minus1,
            num_tile_rows_minus1,
            uniform_spacing_flag,
            column_width_minus1,
            row_height_minus1,
            loop_filter_across_tiles_enabled_flag,
            loop_filter_across_slices_enabled_flag,
            deblocking_filter_control_present_flag,
            deblocking_filter_override_enabled_flag,
            deblocking_filter_disabled_flag,
            beta_offset_div2,
            tc_offset_div2,
            scaling_list_data_present_flag,
            scaling_list,
            lists_modification_present_flag,
            log2_parallel_merge_level_minus2,
            slice_segment_header_extension_present_flag,
            extension_present_flag,
            range_extension_flag,
            range_extension,
            scc_extension_flag,
            scc_extension,
            extension_4bits
        );
    }
}

impl Put for PredWeightTable {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            luma_log2_weight_denom,
            delta_chroma_log2_weight_denom,
            chroma_log2_weight_denom,
            luma_weight_l0_flag,
            chroma_weight_l0_flag,
            delta_luma_weight_l0,
            luma_offset_l0,
            delta_chroma_weight_l0,
            delta_chroma_offset_l0,
            luma_weight_l1_flag,
            chroma_weight_l1_flag,
            delta_luma_weight_l1,
            luma_offset_l1,
            delta_chroma_weight_l1,
            delta_chroma_offset_l1,
        } = self;
        fn pairs<A: Put, B: Put>(a: &[A], b: &[B], out: &mut Vec<u8>) {
            for (a, b) in a.iter().zip(b) {
                put!(out, a, b);
            }
        }
        put!(
            out,
            luma_log2_weight_denom,
            delta_chroma_log2_weight_denom,
            chroma_log2_weight_denom,
            luma_weight_l0_flag,
            chroma_weight_l0_flag
        );
        pairs(delta_luma_weight_l0, luma_offset_l0, out);
        pairs(
            delta_chroma_weight_l0.as_flattened(),
            delta_chroma_offset_l0.as_flattened(),
            out,
        );
        put!(out, luma_weight_l1_flag, chroma_weight_l1_flag);
        pairs(delta_luma_weight_l1, luma_offset_l1, out);
        pairs(
            delta_chroma_weight_l1.as_flattened(),
            delta_chroma_offset_l1.as_flattened(),
            out,
        );
    }
}

impl Put for SliceHeader {
    fn put(&self, out: &mut Vec<u8>) {
        let Self {
            first_slice_segment_in_pic_flag,
            no_output_of_prior_pics_flag,
            pic_parameter_set_id,
            dependent_slice_segment_flag,
            segment_address,
            type_,
            pic_output_flag,
            colour_plane_id,
            pic_order_cnt_lsb,
            short_term_ref_pic_set_sps_flag,
            short_term_ref_pic_set,
            short_term_ref_pic_set_idx,
            num_long_term_sps,
            num_long_term_pics,
            lt_idx_sps,
            poc_lsb_lt,
            used_by_curr_pic_lt,
            delta_poc_msb_present_flag,
            delta_poc_msb_cycle_lt,
            temporal_mvp_enabled_flag,
            sao_luma_flag,
            sao_chroma_flag,
            num_ref_idx_active_override_flag,
            num_ref_idx_l0_active_minus1,
            num_ref_idx_l1_active_minus1,
            ref_pic_list_modification:
                RefPicListModification {
                    ref_pic_list_modification_flag_l0,
                    list_entry_l0,
                    ref_pic_list_modification_flag_l1,
                    list_entry_l1,
                },
            mvd_l1_zero_flag,
            cabac_init_flag,
            collocated_from_l0_flag,
            collocated_ref_idx,
            pred_weight_table,
            five_minus_max_num_merge_cand,
            use_integer_mv_flag,
            qp_delta,
            cb_qp_offset,
            cr_qp_offset,
            slice_act_y_qp_offset,
            slice_act_cb_qp_offset,
            slice_act_cr_qp_offset,
            cu_chroma_qp_offset_enabled_flag,
            deblocking_filter_override_flag,
            deblocking_filter_disabled_flag,
            beta_offset_div2,
            tc_offset_div2,
            loop_filter_across_slices_enabled_flag,
            num_entry_point_offsets,
            offset_len_minus1,
            entry_point_offset_minus1,
            num_pic_total_curr,
            header_bit_size,
            n_emulation_prevention_bytes,
            curr_rps_idx,
            st_rps_bits,
        } = self;
        assert_eq!(
            *num_entry_point_offsets as usize,
            entry_point_offset_minus1.len()
        );
        put!(
            out,
            first_slice_segment_in_pic_flag,
            no_output_of_prior_pics_flag,
            pic_parameter_set_id,
            dependent_slice_segment_flag,
            segment_address,
            *type_ as u8,
            pic_output_flag,
            colour_plane_id,
            pic_order_cnt_lsb,
            short_term_ref_pic_set_sps_flag,
            short_term_ref_pic_set_idx,
            short_term_ref_pic_set,
            st_rps_bits,
            curr_rps_idx,
            num_long_term_sps,
            num_long_term_pics,
            lt_idx_sps,
            poc_lsb_lt,
            used_by_curr_pic_lt,
            delta_poc_msb_present_flag,
            delta_poc_msb_cycle_lt,
            temporal_mvp_enabled_flag,
            sao_luma_flag,
            sao_chroma_flag,
            num_ref_idx_active_override_flag,
            num_ref_idx_l0_active_minus1,
            num_ref_idx_l1_active_minus1,
            num_pic_total_curr,
            ref_pic_list_modification_flag_l0,
            list_entry_l0.len() as u8,
            list_entry_l0,
            ref_pic_list_modification_flag_l1,
            list_entry_l1.len() as u8,
            list_entry_l1,
            mvd_l1_zero_flag,
            cabac_init_flag,
            collocated_from_l0_flag,
            collocated_ref_idx,
            pred_weight_table,
            five_minus_max_num_merge_cand,
            use_integer_mv_flag,
            qp_delta,
            cb_qp_offset,
            cr_qp_offset,
            slice_act_y_qp_offset,
            slice_act_cb_qp_offset,
            slice_act_cr_qp_offset,
            cu_chroma_qp_offset_enabled_flag,
            deblocking_filter_override_flag,
            deblocking_filter_disabled_flag,
            beta_offset_div2,
            tc_offset_div2,
            loop_filter_across_slices_enabled_flag,
            offset_len_minus1,
            entry_point_offset_minus1,
            header_bit_size,
            n_emulation_prevention_bytes
        );
    }
}

/// As `stream` in `cases.rt`.
fn stream(bytes: &[u8]) -> Vec<u8> {
    fn put<T: Put>(result: Result<T, Error>, unit: &str, out: &mut Vec<u8>) -> Option<T> {
        let name = match &result {
            Ok(it) => {
                it.put(out);
                "fine".into()
            }
            Err(error) => {
                error.put(out);
                match error {
                    Error::Range { .. } => "outside its range".into(),
                    Error::Fit(_) => "too large for its field".into(),
                    error => error.to_string(),
                }
            }
        };
        LAST.set(format!("{unit}: {name}"));
        result.ok()
    }
    let mut out = Vec::new();
    let mut parser = Parser::new(MAX_BYTES);
    let mut cursor = Cursor::new(bytes);
    let mut independent: Option<SliceHeader> = None;
    LAST.set("no unit".into());
    loop {
        let nalu = match Nalu::next(&mut cursor, MAX_BYTES) {
            Ok(it) => it,
            Err(Error::NoStartCode) => break,
            Err(error) => {
                error.put(&mut out);
                break;
            }
        };
        let kind = nalu.header.type_;
        let data = nalu.as_ref();
        put!(
            &mut out,
            kind.value(),
            nalu.header.nuh_layer_id,
            nalu.header.nuh_temporal_id(),
            data.len() as u32
        );
        match kind {
            NaluType::Vps => {
                put(Vps::parse(data, MAX_BYTES), "VPS", &mut out);
                match parser.parse_vps(&nalu) {
                    Ok(it) => out.push(it.video_parameter_set_id),
                    Err(error) => error.put(&mut out),
                }
                out.push(parser.get_vps(0).is_some().into());
            }
            NaluType::Sps => {
                put(Sps::parse_without_vui(data, MAX_BYTES), "", &mut out);
                put(parser.parse_sps(&nalu).cloned(), "SPS", &mut out);
                out.push(parser.get_sps(0).is_some().into());
            }
            NaluType::Pps => {
                put(parser.parse_pps(&nalu).cloned(), "PPS", &mut out);
                out.push(parser.get_pps(0).is_some().into());
            }
            kind if kind.is_slice() => {
                let slice = parser.parse_slice_header(nalu);
                let header = slice
                    .as_ref()
                    .map(|it| it.header.clone())
                    .map_err(Clone::clone);
                let Some(header) = put(header, "slice", &mut out) else {
                    continue;
                };
                LAST.set(describe(&header));
                if !header.dependent_slice_segment_flag {
                    independent = Some(header);
                } else if let Some(from) = &independent {
                    let mut slice = slice.expect("it has a header");
                    slice
                        .replace_header(from.clone())
                        .expect("a dependent segment");
                    slice.header.put(&mut out);
                }
            }
            _ => LAST.set("another unit".into()),
        }
    }
    out
}

impl<T: Put> Put for std::sync::Arc<T> {
    fn put(&self, out: &mut Vec<u8>) {
        (**self).put(out);
    }
}

/// What a slice uses, so that each combination counts as a kind of answer.
fn describe(header: &SliceHeader) -> String {
    let mut all = format!("slice: {:?}", header.type_);
    let weights = &header.pred_weight_table;
    let modified = &header.ref_pic_list_modification;
    for (name, used) in [
        ("dependent", header.dependent_slice_segment_flag),
        (
            "long-term",
            header.num_long_term_sps + header.num_long_term_pics > 0,
        ),
        (
            "predicted set",
            header
                .short_term_ref_pic_set
                .inter_ref_pic_set_prediction_flag,
        ),
        (
            "weights",
            (weights.luma_weight_l0_flag.contains(&true))
                || weights.chroma_weight_l0_flag.contains(&true),
        ),
        (
            "ordered",
            !modified.list_entry_l0.is_empty() || !modified.list_entry_l1.is_empty(),
        ),
        ("entry points", header.num_entry_point_offsets > 0),
    ] {
        if used {
            all += ", ";
            all += name;
        }
    }
    all
}

// ---- Inputs

fn mutated(rng: &mut StdRng) -> Vec<u8> {
    thread_local! {
        static FIXTURES: Vec<Vec<u8>> = fixtures(Path::new(".tmp/kodecs"));
    }
    let mut bytes = FIXTURES.with(|all| all[rng.random_range(0..all.len())].clone());
    // Most of what we read is at the start of a stream, and of a unit.
    let mut starts: Vec<_> = (0..bytes.len() - 3)
        .filter(|at| bytes[*at..].starts_with(&[0, 0, 1]))
        .collect();
    starts.truncate(8);
    for _ in 0..rng.random_range(0..4) {
        let start = starts[rng.random_range(0..starts.len())] + 3;
        let at = (start + rng.random_range(0..60)).min(bytes.len() - 1);
        match rng.random_range(0..4) {
            0 => bytes[at] = rng.random(),
            1 => bytes[at] ^= 1 << rng.random_range(0..8),
            2 => bytes.insert(at, rng.random()),
            _ => {
                bytes.remove(at);
            }
        }
    }
    let end = rng.random_range(0..4 * bytes.len());
    bytes.truncate(end);
    bytes
}

#[derive(Default)]
struct Bits {
    bytes: Vec<u8>,
    count: usize,
}

impl Bits {
    fn bits(&mut self, count: u32, value: u32) {
        for i in (0..count).rev() {
            if self.count % 8 == 0 {
                self.bytes.push(0);
            }
            *self.bytes.last_mut().expect("a byte") |=
                ((value >> i & 1) as u8) << (7 - self.count % 8);
            self.count += 1;
        }
    }

    fn code(&mut self, value: u32) {
        let length = (value + 1).ilog2();
        self.bits(length, 0);
        self.bits(length + 1, value + 1);
    }

    /// Bits that are more often 1, so that they have more flags and shorter codes.
    fn random(&mut self, rng: &mut StdRng, count: usize) {
        let ones = [0.5, 0.65, 0.8, 0.9][rng.random_range(0..4)];
        for _ in 0..count {
            self.bits(1, rng.random_bool(ones).into());
        }
    }

    /// The first `count` bits.
    fn first(&self, count: usize) -> Bits {
        let mut it = Bits {
            bytes: self.bytes[..count.div_ceil(8)].to_vec(),
            count,
        };
        if count % 8 != 0 {
            *it.bytes.last_mut().expect("a byte") &= 0xff << (8 - count % 8);
        }
        it
    }

    /// As a unit with a start code. With `damage`, a few have no escape where one belongs, or another layer.
    fn unit(&self, kind: u8, damage: Option<&mut StdRng>) -> Vec<u8> {
        let mut bits = self.first(self.count);
        bits.bits(1, 1);
        let mut out = vec![0, 0, 1, kind << 1, 1];
        let mut unescaped = usize::MAX;
        if let Some(rng) = damage
            && rng.random_ratio(1, 100)
        {
            if rng.random() {
                out[4] = rng.random();
            } else {
                unescaped = rng.random_range(0..3);
            }
        }
        let mut zeros = 0;
        for byte in bits.bytes {
            if zeros == 2 && byte <= 3 {
                if unescaped != 0 {
                    out.push(3);
                }
                unescaped = unescaped.wrapping_sub(1);
                zeros = 0;
            }
            out.push(byte);
            zeros = if byte == 0 { zeros + 1 } else { 0 };
        }
        out
    }
}

/// A stream, and what the real parser knows after it.
struct Stream {
    out: Vec<u8>,
    parser: Parser,
}

impl Stream {
    fn read(parser: &mut Parser, unit: &[u8]) -> Result<(), Error> {
        let nalu = Nalu::new(&unit[3..], MAX_BYTES)?;
        match nalu.header.type_ {
            NaluType::Vps => parser.parse_vps(&nalu).map(drop),
            NaluType::Sps => parser.parse_sps(&nalu).map(drop),
            NaluType::Pps => parser.parse_pps(&nalu).map(drop),
            _ => parser.parse_slice_header(nalu).map(drop),
        }
    }

    /// Adds a unit that is mostly one that the real parser takes.
    fn add(&mut self, rng: &mut StdRng, kind: u8, make: fn(&mut StdRng, u8) -> Bits) {
        let mut bits = make(rng, kind);
        for _ in 0..rng.random_range(0..40) {
            let fits = |count: usize| {
                Self::read(
                    &mut self.parser.clone(),
                    &bits.first(count).unit(kind, None),
                )
            };
            // Bits are left after a set. The more we keep, the later it fails.
            let is_long = |error: &Error| {
                matches!(
                    error,
                    Error::Invalid("rbsp_stop_one_bit" | "data after rbsp_trailing_bits")
                )
            };
            let found = match fits(bits.count) {
                Ok(()) => Some(bits.count),
                Err(error) if is_long(&error) => {
                    let (mut short, mut long) = (0, bits.count);
                    while long - short > 1 {
                        let middle = (short + long) / 2;
                        match fits(middle) {
                            Err(error) if !is_long(&error) => short = middle,
                            _ => long = middle,
                        }
                    }
                    fits(long).is_ok().then_some(long)
                }
                Err(_) => None,
            };
            if let Some(count) = found {
                bits = bits.first(count);
                break;
            }
            bits = make(rng, kind);
        }
        let unit = bits.unit(kind, Some(rng));
        let _ = Self::read(&mut self.parser, &unit);
        self.out.extend(unit);
    }
}

/// Streams right at a limit and just past it, which random ones hardly meet.
fn edges() -> Vec<Vec<u8>> {
    // Of 512 by 512 samples in 32 by 32 blocks, with 3 long-term pictures.
    let mut sps = Bits::default();
    sps.bits(8, 1);
    for _ in 0..11 {
        sps.bits(8, 0);
    }
    sps.bits(8, 186);
    for code in [0, 0, 512, 512] {
        sps.code(code);
    }
    sps.bits(1, 0);
    for code in [0, 0, 0] {
        sps.code(code);
    }
    sps.bits(1, 0);
    for code in [5, 0, 0, 0, 1, 0, 0, 0, 0] {
        sps.code(code);
    }
    sps.bits(4, 0);
    sps.code(0);
    sps.bits(1, 1);
    sps.code(3);
    sps.bits(3 * 5, 0b00011_00100_00111);
    sps.bits(4, 0);
    let sps = sps.unit(33, None);

    let pps = |tiles: Option<(&[u32], bool, &[u32])>| {
        let mut bits = Bits::default();
        bits.code(0);
        bits.code(0);
        bits.bits(7, 0);
        for _ in 0..3 {
            bits.code(0);
        }
        bits.bits(3, 0);
        bits.code(0);
        bits.code(0);
        bits.bits(4, 0);
        bits.bits(1, tiles.is_some().into());
        bits.bits(1, 0);
        if let Some((counts, uniform, sizes)) = tiles {
            counts.iter().for_each(|it| bits.code(*it));
            bits.bits(1, uniform.into());
            sizes.iter().for_each(|it| bits.code(*it));
            bits.bits(1, 0);
        }
        bits.bits(4, 0);
        bits.code(0);
        bits.bits(2, 0);
        bits.unit(34, None)
    };
    let tiles: [(&[u32], bool, &[u32]); 10] = [
        (&[0, 21], true, &[]),
        (&[0, 22], true, &[]),
        (&[19, 0], true, &[]),
        (&[20, 0], true, &[]),
        (&[1, 0], false, &[30]),
        (&[1, 0], false, &[31]),
        (&[0, 2], false, &[0, 29]),
        (&[0, 2], false, &[0, 30]),
        (&[0, 2], false, &[29, 0]),
        (&[0, 21], false, &[0; 21]),
    ];
    let mut all: Vec<_> = tiles
        .into_iter()
        .map(|it| [&sps[..], &pps(Some(it))].concat())
        .collect();
    // The number of a long-term picture, of which there are 3.
    for index in 0..4 {
        let mut slice = Bits::default();
        slice.bits(1, 1);
        slice.code(0);
        slice.code(1);
        slice.bits(4, 5);
        slice.bits(1, 0);
        for code in [0, 0, 1, 0] {
            slice.code(code);
        }
        slice.bits(2, index);
        slice.bits(1, 0);
        // No other count, no fewer candidates for a merge, and the same quality.
        slice.bits(1, 0);
        slice.code(0);
        slice.code(0);
        slice.bits(8, 0x80);
        slice.bits(32, 0x1234_5678);
        all.push([&sps[..], &pps(None), &slice.unit(1, None)].concat());
    }
    // The longest codes, and one that is longer.
    for zeros in [30, 31, 32, 33] {
        let mut bits = Bits::default();
        bits.bits(zeros.min(32), 0);
        bits.bits(zeros - zeros.min(32), 0);
        bits.bits(32, u32::MAX);
        bits.bits(32, u32::MAX);
        all.push(bits.unit(34, None));
    }
    // An escape that ends a unit, with and without another after it.
    all.push(vec![0, 0, 1, 34 << 1, 1, 0xff, 0, 0, 3]);
    all.push(vec![
        0,
        0,
        1,
        34 << 1,
        1,
        0xff,
        0,
        0,
        3,
        0,
        0,
        1,
        34 << 1,
        1,
        0xff,
    ]);
    all
}

/// Mostly 0, as other sets then find it.
fn id(rng: &mut StdRng) -> u32 {
    if rng.random_ratio(1, 12) {
        rng.random_range(0..3)
    } else {
        0
    }
}

fn profile(rng: &mut StdRng, bits: &mut Bits, sub_layers: u32) {
    bits.bits(8, rng.random());
    bits.random(rng, 32);
    for _ in 0..6 {
        bits.bits(8, rng.random());
    }
    let level = [30, 93, 120, 186, 186, 186, 255, 7][rng.random_range(0..8)];
    bits.bits(8, level);
    if sub_layers > 0 {
        bits.bits(16, 0);
    }
}

/// `sub_layer_ordering_info`, with room for many pictures.
fn ordering(rng: &mut StdRng, bits: &mut Bits, sub_layers: u32) {
    let present = rng.random_bool(0.5);
    bits.bits(1, present.into());
    let pictures = rng.random_range(3..16);
    for _ in 0..if present { sub_layers + 1 } else { 1 } {
        bits.code(pictures);
        bits.code(2);
        bits.code(rng.random_range(0..5));
    }
}

fn vps(rng: &mut StdRng, _: u8) -> Bits {
    let mut bits = Bits::default();
    let sub_layers = rng.random_range(0..3);
    bits.bits(4, id(rng));
    bits.bits(2, 3);
    bits.bits(6, 0);
    bits.bits(3, sub_layers);
    bits.bits(1, 1);
    bits.bits(16, 0xffff);
    profile(rng, &mut bits, sub_layers);
    ordering(rng, &mut bits, sub_layers);
    bits.bits(6, rng.random_range(0..4));
    let count = rng.random_range(0..500);
    bits.random(rng, count);
    bits
}

fn sps(rng: &mut StdRng, _: u8) -> Bits {
    let mut bits = Bits::default();
    let sub_layers = rng.random_range(0..3);
    bits.bits(4, 0);
    bits.bits(3, sub_layers);
    bits.bits(1, 1);
    profile(rng, &mut bits, sub_layers);
    bits.code(id(rng));
    let chroma = rng.random_range(0..4);
    bits.code(chroma);
    if chroma == 3 {
        bits.bits(1, rng.random_ratio(1, 4).into());
    }
    for _ in 0..2 {
        let most = [4, 30, 263][rng.random_range(0..3)];
        bits.code(
            64 * rng.random_range(1..=most)
                + 8 * rng.random_range(0..8) * u32::from(rng.random_ratio(1, 4)),
        );
    }
    let window = rng.random_bool(0.5);
    bits.bits(1, window.into());
    if window {
        for _ in 0..4 {
            bits.code(rng.random_range(0..20));
        }
    }
    bits.code(rng.random_range(0..9));
    bits.code(rng.random_range(0..9));
    bits.code(rng.random_range(0..13));
    ordering(rng, &mut bits, sub_layers);
    let min_coding = rng.random_range(0..4);
    bits.code(min_coding);
    bits.code(rng.random_range(0..=3 - min_coding));
    if rng.random_bool(0.5) {
        // No scaling lists and no PCM, which often fail.
        bits.code(0);
        bits.code(0);
        bits.code(0);
        bits.code(0);
        bits.bits(1, 0);
        bits.bits(2, 3);
        bits.bits(1, 0);
        bits.code(rng.random_range(0..5));
    }
    let count = if rng.random_bool(0.1) {
        9000
    } else {
        rng.random_range(200..1500)
    };
    bits.random(rng, count);
    bits
}

fn pps(rng: &mut StdRng, _: u8) -> Bits {
    let mut bits = Bits::default();
    bits.code(id(rng));
    bits.code(id(rng));
    bits.random(rng, 7);
    bits.code(rng.random_range(0..15));
    bits.code(rng.random_range(0..15));
    // The offsets of the quantisation parameters.
    bits.code(rng.random_range(0..20));
    bits.bits(2, rng.random_range(0..4));
    let delta = rng.random_bool(0.5);
    bits.bits(1, delta.into());
    if delta {
        bits.code(0);
    }
    bits.code(rng.random_range(0..25));
    bits.code(rng.random_range(0..25));
    bits.bits(4, rng.random_range(0..16));
    let tiles = rng.random_bool(0.4);
    bits.bits(1, tiles.into());
    bits.bits(1, rng.random_range(0..2));
    if tiles {
        for _ in 0..2 {
            let most = [4, 23, 400][rng.random_range(0..20_usize).saturating_sub(17)];
            bits.code(rng.random_range(0..most));
        }
    }
    let count = if rng.random_bool(0.1) {
        9000
    } else {
        rng.random_range(50..800)
    };
    bits.random(rng, count);
    bits
}

fn slice(rng: &mut StdRng, kind: u8) -> Bits {
    let mut bits = Bits::default();
    bits.bits(1, rng.random_bool(0.6).into());
    if kind >= 16 {
        bits.bits(1, rng.random_range(0..2));
    }
    bits.code(id(rng));
    let count = rng.random_range(100..2000);
    bits.random(rng, count);
    bits
}

fn generated(rng: &mut StdRng) -> Vec<u8> {
    let mut stream = Stream {
        out: Vec::new(),
        parser: Parser::new(MAX_BYTES),
    };
    let last = rng.random_range(0..12);
    if last == 0 {
        stream.add(rng, 32, vps);
        return stream.out;
    }
    stream.add(rng, 33, sps);
    if last == 1 {
        return stream.out;
    }
    stream.add(rng, 34, pps);
    if last == 2 {
        return stream.out;
    }
    for _ in 0..rng.random_range(1..4) {
        match rng.random_range(0..12) {
            0 => stream.add(rng, 33, sps),
            1 => stream.add(rng, 34, pps),
            _ => {}
        }
        let kind = [0, 1, 1, 1, 1, 19, 20, 21][rng.random_range(0..8)];
        stream.add(rng, kind, slice);
    }
    stream.out
}
