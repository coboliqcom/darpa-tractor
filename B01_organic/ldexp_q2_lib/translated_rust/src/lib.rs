//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) â€” Target: `ldexp_q2_lib`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const g_expfrac: [f32; 4] = [9.31322575e-10, 7.83145814e-10,
                                       6.58544508e-10, 5.53767716e-10];

    pub fn ldexp_q2_safe(mut y: f32, mut exp_q2: i32) -> f32 {
        let mut e: i32 = 0;
        loop {
            e = (if (((30 * 4)) > (exp_q2)) { (exp_q2) } else { ((30 * 4)) });
            y *= (g_expfrac[((e & 3)) as usize] * ((((1 << (30)) >> (((e >> (2))))))) as f32);
            exp_q2 -= e;
            if !(exp_q2 > 0) {
                break;
            }
        }
        return y;
    }

}

#[no_mangle]
pub extern "C" fn ldexp_q2(y: f32, exp_q2: i32) -> f32 {
    safe_core::ldexp_q2_safe(y, exp_q2)
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        #[serde(alias = "Y")]
        y: f32,
        #[serde(alias = "EXP_Q2")]
        exp_q2: i32,
        returns: f32,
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
                let actual = safe_core::ldexp_q2_safe(v.lib_state_in.y, v.lib_state_in.exp_q2);
                if v.lib_state_out.returns.is_nan() {
                    assert!(actual.is_nan(), "Expected NaN in {:?}", path);
                } else {
                    assert!((actual - v.lib_state_out.returns).abs() <= 1e-4, "Return mismatch in {:?}: actual={} expected={}", path, actual, v.lib_state_out.returns);
                }
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
