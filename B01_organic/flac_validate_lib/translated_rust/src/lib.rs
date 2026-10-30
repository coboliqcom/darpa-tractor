//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) â€” Target: `flac_validate_lib`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons)]

pub type tflac_u32 = u32;
pub type tflac_u8 = u8;

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct tflac {
    #[serde(alias = "BLOCKSIZE")]
    pub blocksize: u32,
    #[serde(alias = "SAMPLERATE")]
    pub samplerate: u32,
    #[serde(alias = "CHANNELS")]
    pub channels: u32,
    #[serde(alias = "BITDEPTH")]
    pub bitdepth: u32,
    #[serde(alias = "CHANNEL_MODE")]
    pub channel_mode: u8,
    #[serde(alias = "MAX_RICE_VALUE")]
    pub max_rice_value: u8,
    #[serde(alias = "MIN_PARTITION_ORDER")]
    pub min_partition_order: u8,
    #[serde(alias = "MAX_PARTITION_ORDER")]
    pub max_partition_order: u8,
    #[serde(alias = "PARTITION_ORDER")]
    pub partition_order: u8,
    #[serde(alias = "CUR_BLOCKSIZE")]
    pub cur_blocksize: u32,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const TFLAC_CHANNEL_INDEPENDENT: u8 = 0;
    pub const TFLAC_CHANNEL_LEFT_SIDE: u8 = 1;
    pub const TFLAC_CHANNEL_SIDE_RIGHT: u8 = 2;
    pub const TFLAC_CHANNEL_MID_SIDE: u8 = 3;
    pub const TFLAC_CHANNEL_MODE_COUNT: u8 = 4;

    pub fn tflac_size_memory_safe(blocksize: u32) -> u32 {
        return (15u32).wrapping_add(((5u32).wrapping_mul(((((15u32).wrapping_add(((blocksize).wrapping_mul(4u32)))) & 0xFFFFFFF0u32)))));
    }

    pub fn flac_validate_safe(t: &mut tflac) -> i32 {
        if (t.blocksize < (16) as u32) {
            return -1;
        }
        if (t.blocksize > (65535) as u32) {
            return -1;
        }
        if (t.samplerate == (0) as u32) {
            return -1;
        }
        if (t.samplerate > (655350) as u32) {
            return -1;
        }
        if (t.channels == (0) as u32) {
            return -1;
        }
        if (t.channels > (8) as u32) {
            return -1;
        }
        if (t.bitdepth == (0) as u32) {
            return -1;
        }
        if (t.bitdepth > (32) as u32) {
            return -1;
        }
        if (t.channel_mode != TFLAC_CHANNEL_INDEPENDENT) {
            if ((t.channels != (2) as u32) || (t.bitdepth == (32) as u32)) {
                t.channel_mode = TFLAC_CHANNEL_INDEPENDENT;
            }
        }
        if ((t.max_rice_value) as i32 == 0) {
            if (t.bitdepth <= (16) as u32) {
                t.max_rice_value = (14) as u8;
            } else {
                t.max_rice_value = (30) as u8;
            }
        } else if ((t.max_rice_value) as i32 > 30) {
            return -1;
        }
        if ((t.max_partition_order) as i32 > 15) {
            return -1;
        }
        if (t.min_partition_order > t.max_partition_order) {
            return -1;
        }
        t.partition_order = t.min_partition_order;
        while ((((t.blocksize % (((1 << ((((t.partition_order) as i32 + 1)))))) as u32) == (0) as u32)) && (t.partition_order < t.max_partition_order)) {
            t.partition_order += 1;
        }
        t.cur_blocksize = t.blocksize;
        return 0;
    }

}

#[no_mangle]
pub extern "C" fn tflac_size_memory(blocksize: u32) -> u32 {
    safe_core::tflac_size_memory_safe(blocksize)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn flac_validate(t: *mut tflac) -> i32 {
    let t_ref = unsafe { &mut *t };
    safe_core::flac_validate_safe(t_ref)
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        #[serde(alias = "T")]
        t: tflac,
        returns: i32,
    }

    #[derive(Deserialize)]
    struct Vector {
        lib_state_in: State,
        lib_state_out: State,
    }

    #[test]
    fn verify_all_mit_ll_vectors() {
        let vec_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../test_vectors");
        let mut count = 0;
        for entry in fs::read_dir(vec_dir).expect("read test_vectors") {
            let path = entry.expect("entry").path();
            if path.extension().and_then(|e| e.to_str()) == Some("json") {
                let raw = fs::read_to_string(&path).expect("read json");
                if raw.contains("\"has_ub\"") {
                    continue;
                }
                let mut v: Vector = serde_json::from_str(&raw).expect("parse json");
                let actual = safe_core::flac_validate_safe(&mut v.lib_state_in.t);
                assert_eq!(actual, v.lib_state_out.returns, "Return mismatch in {:?}", path);
                assert_eq!(v.lib_state_in.t, v.lib_state_out.t, "Struct mismatch in {:?}", path);
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
