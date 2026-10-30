//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) â€” Target: `max_size_frame_lib`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons)]

pub type tflac_u32 = u32;

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn max_size_frame_safe(blocksize: u32, mut channels: u32, bitdepth: u32) -> u32 {
        return ((18u32).wrapping_add(channels)).wrapping_add((((((((((blocksize).wrapping_mul(bitdepth)).wrapping_mul(((channels).wrapping_mul(u32::from(((channels != (2) as u32)))))))).wrapping_add((((blocksize).wrapping_mul(bitdepth)).wrapping_mul(u32::from(((channels == (2) as u32))))))).wrapping_add((((blocksize).wrapping_mul(((bitdepth).wrapping_add(u32::from(((bitdepth != (32) as u32))))))).wrapping_mul(u32::from(((channels == (2) as u32))))))).wrapping_add((7) as u32)) / (8) as u32)));
    }

}

#[no_mangle]
pub extern "C" fn max_size_frame(blocksize: u32, channels: u32, bitdepth: u32) -> u32 {
    safe_core::max_size_frame_safe(blocksize, channels, bitdepth)
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        #[serde(alias = "BLOCKSIZE")]
        blocksize: u32,
        #[serde(alias = "CHANNELS")]
        channels: u32,
        #[serde(alias = "BITDEPTH")]
        bitdepth: u32,
        returns: u32,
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
                let actual = safe_core::max_size_frame_safe(v.lib_state_in.blocksize, v.lib_state_in.channels, v.lib_state_in.bitdepth);
                assert_eq!(actual, v.lib_state_out.returns, "Return mismatch in {:?}", path);
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
