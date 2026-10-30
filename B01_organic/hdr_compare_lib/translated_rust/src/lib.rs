//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) â€” Target: `hdr_compare_lib`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn hdr_valid(h: &[u8]) -> i32 {
        return i32::from(((((((h[(0) as usize]) as i32 == 0xff) && ((((((h[(1) as usize]) as i32 & 0xF0)) == 0xf0) || ((((h[(1) as usize]) as i32 & 0xFE)) == 0xe2)))) && ((((((((h[(1) as usize]) >> (1)))) as i32 & 3)) != 0))) && ((((((h[(2) as usize]) >> (4)))) as i32 != 15))) && ((((((((h[(2) as usize]) >> (2)))) as i32 & 3)) != 3))));
    }

    pub fn hdr_compare_safe(h1: &[u8], h2: &[u8]) -> i32 {
        return i32::from(((((hdr_valid(h2)) != 0 && ((((((h1[(1) as usize] ^ h2[(1) as usize]))) as i32 & 0xFE)) == 0)) && ((((((h1[(2) as usize] ^ h2[(2) as usize]))) as i32 & 0x0C)) == 0)) && !(((((((((h1[(2) as usize])) as i32 & 0xF0)) == 0)) != ((((((h2[(2) as usize])) as i32 & 0xF0)) == 0)))))));
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn hdr_compare(h1: *const u8, h2: *const u8) -> i32 {
    let h1_slice = unsafe { core::slice::from_raw_parts(h1, 3usize) };
    let h2_slice = unsafe { core::slice::from_raw_parts(h2, 3usize) };
    safe_core::hdr_compare_safe(h1_slice, h2_slice)
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        #[serde(alias = "H1")]
        h1: Vec<u8>,
        #[serde(alias = "H2")]
        h2: Vec<u8>,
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
                let actual = safe_core::hdr_compare_safe(&v.lib_state_in.h1, &v.lib_state_in.h2);
                assert_eq!(actual, v.lib_state_out.returns, "Return mismatch in {:?}", path);
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
