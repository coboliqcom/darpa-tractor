//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) â€” Target: `hdr_bitrate_lib`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const halfrate: [[[u8; 15]; 3]; 2] = [
        [[0, 4, 8, 12, 16, 20, 24, 28, 32, 40, 48, 56, 64, 72, 80],
         [0, 4, 8, 12, 16, 20, 24, 28, 32, 40, 48, 56, 64, 72, 80],
         [0, 16, 24, 28, 32, 40, 48, 56, 64, 72, 80, 88, 96, 112, 128]],
        [[0, 16, 20, 24, 28, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160],
         [0, 16, 24, 28, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192],
         [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224]],
    ];

    pub fn hdr_bitrate_safe(h: &[u8]) -> u32 {
        return ((2 * (halfrate[usize::from(((((((h[(1) as usize])) as i32 & 0x8))) != 0))][((((((((h[(1) as usize]) >> (1)))) as i32 & 3)) - 1)) as usize][((((h[(2) as usize]) >> (4)))) as usize]) as i32)) as u32;
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn hdr_bitrate(h: *const u8) -> u32 {
    let h_slice = unsafe { core::slice::from_raw_parts(h, 3usize) };
    safe_core::hdr_bitrate_safe(h_slice)
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        #[serde(alias = "H")]
        h: Vec<u8>,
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
                let actual = safe_core::hdr_bitrate_safe(&v.lib_state_in.h);
                assert_eq!(actual, v.lib_state_out.returns, "Return mismatch in {:?}", path);
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
