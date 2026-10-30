//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) â€” Target: `next_double_lib`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons)]


#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct cn_rnd_t {
    #[serde(alias = "STATE")]
    pub state: [u64; 2],
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn cn_rnd_next(rnd: &mut cn_rnd_t) -> u64 {
        let mut x: u64 = rnd.state[(0) as usize];
        let mut y: u64 = rnd.state[(1) as usize];
        rnd.state[(0) as usize] = y;
        x ^= (x << (23));
        x ^= (x >> (17));
        x ^= (y ^ ((y >> (26))));
        rnd.state[(1) as usize] = x;
        return (x).wrapping_add(y);
    }

    pub fn next_double_safe(rnd: &mut cn_rnd_t) -> f64 {
        let mut value: u64 = cn_rnd_next(rnd);
        let mut exponent: u64 = (1023) as u64;
        let mut mantissa: u64 = (value >> (12));
        let mut result: u64 = (((exponent << (52))) | mantissa);
        return (f64::from_bits(result) - 1.0);
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn next_double(rnd: *mut cn_rnd_t) -> f64 {
    let rnd_ref = unsafe { &mut *rnd };
    safe_core::next_double_safe(rnd_ref)
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        #[serde(alias = "RND")]
        rnd: cn_rnd_t,
        returns: f64,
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
                let actual = safe_core::next_double_safe(&mut v.lib_state_in.rnd);
                if v.lib_state_out.returns.is_nan() {
                    assert!(actual.is_nan(), "Expected NaN in {:?}", path);
                } else {
                    assert!((actual - v.lib_state_out.returns).abs() <= 1e-4, "Return mismatch in {:?}: actual={} expected={}", path, actual, v.lib_state_out.returns);
                }
                assert_eq!(v.lib_state_in.rnd, v.lib_state_out.rnd, "Struct mismatch in {:?}", path);
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
