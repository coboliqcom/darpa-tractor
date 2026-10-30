//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) â€” Target: `tritanopia_lib`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons)]


#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct cb_rgb_255 {
    #[serde(alias = "r")]
    pub R: u8,
    #[serde(alias = "g")]
    pub G: u8,
    #[serde(alias = "b")]
    pub B: u8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct cb_rgb {
    #[serde(alias = "r")]
    pub R: f32,
    #[serde(alias = "g")]
    pub G: f32,
    #[serde(alias = "b")]
    pub B: f32,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn cbRemoveGammaRGB(RGB: cb_rgb) -> cb_rgb {
        let mut Result: cb_rgb = cb_rgb { R: (((if ((RGB.R) as f64 > 0.04045) { (((((RGB.R) as f64 + 0.055)) / 1.055)).powf(2.4) } else { ((RGB.R) as f64 / 12.92) })) as f32), G: (((if ((RGB.G) as f64 > 0.04045) { (((((RGB.G) as f64 + 0.055)) / 1.055)).powf(2.4) } else { ((RGB.G) as f64 / 12.92) })) as f32), B: (((if ((RGB.B) as f64 > 0.04045) { (((((RGB.B) as f64 + 0.055)) / 1.055)).powf(2.4) } else { ((RGB.B) as f64 / 12.92) })) as f32) };
        return Result;
    }

    pub fn cbNorm(RGB: cb_rgb_255) -> cb_rgb {
        let mut Result: cb_rgb = cb_rgb { R: ((((RGB.R)) as f32 / 255.0_f32)), G: ((((RGB.G)) as f32 / 255.0_f32)), B: ((((RGB.B)) as f32 / 255.0_f32)) };
        return Result;
    }

    pub fn cbDenorm(RGB: cb_rgb) -> cb_rgb_255 {
        let mut Result: cb_rgb_255 = cb_rgb_255 { R: ((((((RGB.R) * 255.0_f32) + 0.5_f32))) as u8), G: ((((((RGB.G) * 255.0_f32) + 0.5_f32))) as u8), B: ((((((RGB.B) * 255.0_f32) + 0.5_f32))) as u8) };
        return Result;
    }

    pub fn cbApplyGammaRGB(RGB: cb_rgb) -> cb_rgb {
        let mut Result: cb_rgb = cb_rgb { R: (((if ((RGB.R) as f64 > 0.00313080495356037151702786377709) { ((1.055 * (((RGB.R)) as f64).powf(0.4166666666)) - 0.055) } else { ((RGB.R) as f64 * 12.92) })) as f32), G: (((if ((RGB.G) as f64 > 0.00313080495356037151702786377709) { ((1.055 * (((RGB.G)) as f64).powf(0.4166666666)) - 0.055) } else { ((RGB.G) as f64 * 12.92) })) as f32), B: (((if ((RGB.B) as f64 > 0.00313080495356037151702786377709) { ((1.055 * (((RGB.B)) as f64).powf(0.4166666666)) - 0.055) } else { ((RGB.B) as f64 * 12.92) })) as f32) };
        return Result;
    }

    pub fn Tritanopia(Red: &mut f32, Green: &mut f32, Blue: &mut f32) {
        let mut R: f32 = *Red;
        let mut G: f32 = *Green;
        let mut B: f32 = *Blue;
        *Red = ((R + (0.12739886310880_f32 * G)) - (0.12739886341072_f32 * B));
        *Green = (((-4.486E-11_f32 * R) + (0.87390929928361_f32 * G)) + (0.12609070101523_f32 * B));
        *Blue = (((3.1113E-10_f32 * R) + (0.87390929725848_f32 * G)) + (0.12609070067115_f32 * B));
    }

    pub fn tritanopia_safe(RGB: cb_rgb_255) -> cb_rgb_255 {
        let mut RGBNorm: cb_rgb = cbRemoveGammaRGB(cbNorm(RGB));
        Tritanopia(&mut RGBNorm.R, &mut RGBNorm.G, &mut RGBNorm.B);
        let mut Result: cb_rgb_255 = cbDenorm(cbApplyGammaRGB(RGBNorm));
        return Result;
    }

}

#[no_mangle]
pub extern "C" fn tritanopia(RGB: cb_rgb_255) -> cb_rgb_255 {
    safe_core::tritanopia_safe(RGB)
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        #[serde(alias = "rgb")]
        RGB: cb_rgb_255,
        returns: cb_rgb_255,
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
                let actual = safe_core::tritanopia_safe(v.lib_state_in.RGB);
                assert_eq!(actual, v.lib_state_out.returns, "Return mismatch in {:?}", path);
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
