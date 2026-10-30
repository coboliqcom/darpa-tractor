//! Synthesized by DecodeIQ CodeTruth Engine Ă˘â‚¬â€ť DARPA TRACTOR Target: `basename_lib` (Battery 02)
//! Replaces dual `strrchr` pointer comparisons (`s1 > s2 ? s1 + 1 : s2 + 1`) with safe slice offset calculation.

pub mod safe_core {
    #![forbid(unsafe_code)]

    #[must_use]
    pub fn basename_offset(bytes: &[u8]) -> usize {
        let last_sep = bytes.iter().rposition(|&b| b == b'/' || b == b'\\');
        match last_sep {
            Some(idx) => idx + 1,
            None => 0,
        }
    }

    #[must_use]
    pub fn tool_basename_safe(path: &str) -> &str {
        let off = basename_offset(path.as_bytes());
        &path[off..]
    }
}

/// # Safety
/// `path` must be a valid NUL-terminated C string pointer.
#[no_mangle]
pub unsafe extern "C" fn tool_basename(path: *mut core::ffi::c_char) -> *mut core::ffi::c_char {
    if path.is_null() {
        return core::ptr::null_mut();
    }
    let bytes = unsafe { core::ffi::CStr::from_ptr(path).to_bytes() };
    let off = safe_core::basename_offset(bytes);
    unsafe { path.add(off) }
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        path: String,
        returns: String,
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
                let actual = safe_core::tool_basename_safe(&v.lib_state_in.path);
                assert_eq!(actual, v.lib_state_out.returns, "Mismatch in {:?}", path);
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
