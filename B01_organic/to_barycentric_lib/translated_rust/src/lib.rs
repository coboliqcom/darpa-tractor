//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) â€” Target: `to_barycentric_lib`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons)]


#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct lm_vec2 {
    #[serde(alias = "X")]
    pub x: f32,
    #[serde(alias = "Y")]
    pub y: f32,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn lm_v2(x: f32, y: f32) -> lm_vec2 {
        let mut v: lm_vec2 = lm_vec2 { x: x, y: y };
        return v;
    }

    pub fn lm_sub2(a: lm_vec2, b: lm_vec2) -> lm_vec2 {
        return lm_v2((a.x - b.x), (a.y - b.y));
    }

    pub fn lm_dot2(a: lm_vec2, b: lm_vec2) -> f32 {
        return ((a.x * b.x) + (a.y * b.y));
    }

    pub fn to_barycentric_safe(p1: lm_vec2, p2: lm_vec2, p3: lm_vec2, p: lm_vec2) -> lm_vec2 {
        let mut v0: lm_vec2 = lm_sub2(p3, p1);
        let mut v1: lm_vec2 = lm_sub2(p2, p1);
        let mut v2: lm_vec2 = lm_sub2(p, p1);
        let mut dot00: f32 = lm_dot2(v0, v0);
        let mut dot01: f32 = lm_dot2(v0, v1);
        let mut dot02: f32 = lm_dot2(v0, v2);
        let mut dot11: f32 = lm_dot2(v1, v1);
        let mut dot12: f32 = lm_dot2(v1, v2);
        let mut invDenom: f32 = (1.0_f32 / (((dot00 * dot11) - (dot01 * dot01))));
        let mut u: f32 = ((((dot11 * dot02) - (dot01 * dot12))) * invDenom);
        let mut v: f32 = ((((dot00 * dot12) - (dot01 * dot02))) * invDenom);
        return lm_v2(u, v);
    }

}

#[no_mangle]
pub extern "C" fn to_barycentric(p1: lm_vec2, p2: lm_vec2, p3: lm_vec2, p: lm_vec2) -> lm_vec2 {
    safe_core::to_barycentric_safe(p1, p2, p3, p)
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        #[serde(alias = "P1")]
        p1: lm_vec2,
        #[serde(alias = "P2")]
        p2: lm_vec2,
        #[serde(alias = "P3")]
        p3: lm_vec2,
        #[serde(alias = "P")]
        p: lm_vec2,
        returns: lm_vec2,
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
                let actual = safe_core::to_barycentric_safe(v.lib_state_in.p1, v.lib_state_in.p2, v.lib_state_in.p3, v.lib_state_in.p);
                assert!((actual.x - v.lib_state_out.returns.x).abs() <= 1e-4, "Field x mismatch in {:?}: actual={} expected={}", path, actual.x, v.lib_state_out.returns.x);
                assert!((actual.y - v.lib_state_out.returns.y).abs() <= 1e-4, "Field y mismatch in {:?}: actual={} expected={}", path, actual.y, v.lib_state_out.returns.y);
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
