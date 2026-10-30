//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) â€” Target: `hsl_to_rgb_lib`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn hsl_to_rgb_safe(dest: &mut [f32], src: &[f32]) {
        let mut h: f32 = src[(0) as usize];
        let mut s: f32 = src[(1) as usize];
        let mut l: f32 = src[(2) as usize];
        let mut c: f32 = 0.0_f32;
        let mut m: f32 = 0.0_f32;
        let mut x: f32 = 0.0_f32;
        if (s == (0) as f32) {
            dest[(0) as usize] = l;
            dest[(1) as usize] = l;
            dest[(2) as usize] = l;
            return;
        }
        c = (((1.0_f32 - (((2.0_f32 * l) - 1.0_f32)).abs())) * s);
        m = (1.0_f32 * ((l - (0.5_f32 * c))));
        x = (c * ((1.0_f32 - (((((h / 60.0_f32)) % ((2) as f32)) - 1.0_f32)).abs())));
        if ((h >= 0.0_f32) && (h < 60.0_f32)) {
            dest[(0) as usize] = (c + m);
            dest[(1) as usize] = (x + m);
            dest[(2) as usize] = m;
        } else if ((h >= 60.0_f32) && (h < 120.0_f32)) {
            dest[(0) as usize] = (x + m);
            dest[(1) as usize] = (c + m);
            dest[(2) as usize] = m;
        } else if ((h < 120.0_f32) && (h < 180.0_f32)) {
            dest[(0) as usize] = m;
            dest[(1) as usize] = (c + m);
            dest[(2) as usize] = (x + m);
        } else if ((h >= 180.0_f32) && (h < 240.0_f32)) {
            dest[(0) as usize] = m;
            dest[(1) as usize] = (x + m);
            dest[(2) as usize] = (c + m);
        } else if ((h >= 240.0_f32) && (h < 300.0_f32)) {
            dest[(0) as usize] = (x + m);
            dest[(1) as usize] = m;
            dest[(2) as usize] = (c + m);
        } else if ((h >= 300.0_f32) && (h < 360.0_f32)) {
            dest[(0) as usize] = (c + m);
            dest[(1) as usize] = m;
            dest[(2) as usize] = (x + m);
        } else {
            dest[(0) as usize] = m;
            dest[(1) as usize] = m;
            dest[(2) as usize] = m;
        }
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn hsl_to_rgb(dest: *mut f32, src: *const f32) {
    let dest_slice = unsafe { core::slice::from_raw_parts_mut(dest, 3usize) };
    let src_slice = unsafe { core::slice::from_raw_parts(src, 3usize) };
    safe_core::hsl_to_rgb_safe(dest_slice, src_slice)
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        #[serde(alias = "DEST")]
        dest: Vec<f32>,
        #[serde(alias = "SRC")]
        src: Vec<f32>,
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
                if v.lib_state_in.dest.len() < v.lib_state_out.dest.len() {
                    v.lib_state_in.dest.resize(v.lib_state_out.dest.len(), Default::default());
                }
                safe_core::hsl_to_rgb_safe(&mut v.lib_state_in.dest, &v.lib_state_in.src);
                for (a, e) in v.lib_state_in.dest.iter().zip(v.lib_state_out.dest.iter()) {
                    assert!((*a - *e).abs() <= 1e-4, "Slice mismatch in {:?}: actual={} expected={}", path, a, e);
                }
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
