//! Synthesized by DecodeIQ CodeTruth Engine Ă˘â‚¬â€ť DARPA TRACTOR Target: `div_euclid_lib`
//! Core algorithmic module enforces `#![forbid(unsafe_code)]`.

pub mod safe_core {
    #![forbid(unsafe_code)]

    #[must_use]
    pub const fn div_euclid_safe(v1: i32, v2: i32) -> i32 {
        if v2 == 0 {
            return 0;
        }
        v1.wrapping_div_euclid(v2)
    }
}

#[no_mangle]
pub extern "C" fn div_euclid(v1: i32, v2: i32) -> i32 {
    safe_core::div_euclid_safe(v1, v2)
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        v1: i32,
        v2: i32,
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
                let v: Vector = serde_json::from_str(&raw).expect("parse json");
                let actual = div_euclid(v.lib_state_in.v1, v.lib_state_in.v2);
                assert_eq!(actual, v.lib_state_out.returns, "Mismatch in {:?}", path);
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
