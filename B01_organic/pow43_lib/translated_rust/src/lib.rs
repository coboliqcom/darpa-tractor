//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) â€” Target: `pow43_lib`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const g_pow43: [f32; 145] = [
    0.0,           -1.0,          -2.519842,  -4.326749,  -6.349604,
    -8.549880,  -10.902724, -13.390518, -16.000000, -18.720754,
    -21.544347, -24.463781, -27.473142, -30.567351, -33.741992,
    -36.993181, 0.0,           1.0,           2.519842,   4.326749,
    6.349604,   8.549880,   10.902724,  13.390518,  16.000000,
    18.720754,  21.544347,  24.463781,  27.473142,  30.567351,
    33.741992,  36.993181,  40.317474,  43.711787,  47.173345,
    50.699631,  54.288352,  57.937408,  61.644865,  65.408941,
    69.227979,  73.100443,  77.024898,  81.000000,  85.024491,
    89.097188,  93.216975,  97.382800,  101.593667, 105.848633,
    110.146801, 114.487321, 118.869381, 123.292209, 127.755065,
    132.257246, 136.798076, 141.376907, 145.993119, 150.646117,
    155.335327, 160.060199, 164.820202, 169.614826, 174.443577,
    179.305980, 184.201575, 189.129918, 194.090580, 199.083145,
    204.107210, 209.162385, 214.248292, 219.364564, 224.510845,
    229.686789, 234.892058, 240.126328, 245.389280, 250.680604,
    256.000000, 261.347174, 266.721841, 272.123723, 277.552547,
    283.008049, 288.489971, 293.998060, 299.532071, 305.091761,
    310.676898, 316.287249, 321.922592, 327.582707, 333.267377,
    338.976394, 344.709550, 350.466646, 356.247482, 362.051866,
    367.879608, 373.730522, 379.604427, 385.501143, 391.420496,
    397.362314, 403.326427, 409.312672, 415.320884, 421.350905,
    427.402579, 433.475750, 439.570269, 445.685987, 451.822757,
    457.980436, 464.158883, 470.357960, 476.577530, 482.817459,
    489.077615, 495.357868, 501.658090, 507.978156, 514.317941,
    520.677324, 527.056184, 533.454404, 539.871867, 546.308458,
    552.764065, 559.238575, 565.731879, 572.243870, 578.774440,
    585.323483, 591.890898, 598.476581, 605.080431, 611.702349,
    618.342238, 625.000000, 631.675540, 638.368763, 645.079578];

    pub fn pow43_safe(mut x: i32) -> f32 {
        let mut frac: f32 = 0.0_f32;
        let mut sign: i32 = 0;
        let mut mult: i32 = 256;
        if (x < 129) {
            return g_pow43[((16 + x)) as usize];
        }
        if (x < 1024) {
            mult = 16;
            x <<= 3;
        }
        sign = ((2 * x) & 64);
        frac = ((((((x & 63)) - sign))) as f32 / (((((x & !63)) + sign))) as f32);
        return ((g_pow43[((16 + ((((x + sign)) >> (6))))) as usize] * ((1.0_f32 + (frac * ((((4.0_f32 / (3) as f32)) + (frac * ((2.0_f32 / (9) as f32))))))))) * (mult) as f32);
    }

}

#[no_mangle]
pub extern "C" fn pow43(x: i32) -> f32 {
    safe_core::pow43_safe(x)
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        #[serde(alias = "X")]
        x: i32,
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
                let actual = safe_core::pow43_safe(v.lib_state_in.x);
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
