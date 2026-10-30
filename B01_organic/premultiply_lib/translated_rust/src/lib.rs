//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) â€” Target: `premultiply_lib`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons)]


#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct cp_pixel_t {
    #[serde(alias = "R")]
    pub r: u8,
    #[serde(alias = "G")]
    pub g: u8,
    #[serde(alias = "B")]
    pub b: u8,
    #[serde(alias = "A")]
    pub a: u8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct cp_image_t {
    pub w: i32,
    pub h: i32,
    pub pix: *mut cp_pixel_t,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn premultiply_safe(w: i32, h: i32, pix: &mut [cp_pixel_t]) {
        let total = (w.max(0) as usize) * (h.max(0) as usize);
        for p in pix.iter_mut().take(total) {
            let a = (p.a as f32) / 255.0_f32;
            let r = ((p.r as f32) / 255.0_f32) * a;
            let g = ((p.g as f32) / 255.0_f32) * a;
            let b = ((p.b as f32) / 255.0_f32) * a;
            p.r = (r * 255.0_f32) as u8;
            p.g = (g * 255.0_f32) as u8;
            p.b = (b * 255.0_f32) as u8;
        }
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn premultiply(img: *mut cp_image_t) {
    let img_ref = unsafe { &mut *img };
    let total = (img_ref.w.max(0) as usize) * (img_ref.h.max(0) as usize);
    let pix_slice = unsafe {{ core::slice::from_raw_parts_mut(img_ref.pix, total) }};
    safe_core::premultiply_safe(img_ref.w, img_ref.h, pix_slice)
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        #[serde(alias = "IMG")]
        w: i32,
        h: i32,
        pix: Vec<cp_pixel_t>,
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
                safe_core::premultiply_safe(v.lib_state_in.w, v.lib_state_in.h, &mut v.lib_state_in.pix);
                assert_eq!(v.lib_state_in.pix, v.lib_state_out.pix, "Pixel mismatch in {:?}", path);
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
