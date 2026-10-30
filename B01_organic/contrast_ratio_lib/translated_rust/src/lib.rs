//! Synthesized by DecodeIQ CodeTruth Engine Ă˘â‚¬â€ť DARPA TRACTOR Target: `contrast_ratio_lib`
//! Pure mathematical WCAG luminance & contrast ratio in 100% Safe Rust (`#![forbid(unsafe_code)]`).

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct cb_rgb_255 {
    #[serde(alias = "r", alias = "R")]
    pub r: u8,
    #[serde(alias = "g", alias = "G")]
    pub g: u8,
    #[serde(alias = "b", alias = "B")]
    pub b: u8,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::cb_rgb_255;

    #[must_use]
    fn channel_linear(val: f32) -> f32 {
        let v = f64::from(val);
        if v > 0.04045 {
            ((v + 0.055) / 1.055).powf(2.4) as f32
        } else {
            (v / 12.92) as f32
        }
    }

    #[must_use]
    pub fn luminance(r: f32, g: f32, b: f32) -> f32 {
        let rl = channel_linear(r);
        let gl = channel_linear(g);
        let bl = channel_linear(b);
        0.2126_f32 * rl + 0.7152_f32 * gl + 0.0722_f32 * bl
    }

    #[must_use]
    pub fn contrast_ratio_safe(a: cb_rgb_255, b: cb_rgb_255) -> f32 {
        let lum_a = luminance(
            f32::from(a.r) / 255.0,
            f32::from(a.g) / 255.0,
            f32::from(a.b) / 255.0,
        );
        let lum_b = luminance(
            f32::from(b.r) / 255.0,
            f32::from(b.g) / 255.0,
            f32::from(b.b) / 255.0,
        );
        let (high, low) = if lum_a < lum_b {
            (lum_b, lum_a)
        } else {
            (lum_a, lum_b)
        };
        high / low
    }
}

#[no_mangle]
pub extern "C" fn contrast_ratio(a: cb_rgb_255, b: cb_rgb_255) -> f32 {
    safe_core::contrast_ratio_safe(a, b)
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        a: cb_rgb_255,
        b: cb_rgb_255,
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
                let v: Vector = serde_json::from_str(&raw).expect("parse json");
                let actual = contrast_ratio(v.lib_state_in.a, v.lib_state_in.b);
                assert!(
                    (actual - v.lib_state_out.returns).abs() <= 1e-5,
                    "Mismatch in {:?}: actual={} expected={}",
                    path,
                    actual,
                    v.lib_state_out.returns
                );
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
