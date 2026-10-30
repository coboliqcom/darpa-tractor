//! Synthesized by DecodeIQ CodeTruth Engine Ă˘â‚¬â€ť DARPA TRACTOR Target: `decode_base64_lib` (Battery 02)
//! Eliminates raw `calloc`/`malloc`/`free` and pointer stepping `*p++` via safe iterator chunking.

pub mod safe_core {
    #![forbid(unsafe_code)]

    #[must_use]
    pub const fn decode_char(c: u8) -> u8 {
        if c.is_ascii_uppercase() {
            c - b'A'
        } else if c.is_ascii_lowercase() {
            c - b'a' + 26
        } else if c.is_ascii_digit() {
            c - b'0' + 52
        } else if c == b'+' {
            62
        } else {
            63
        }
    }

    #[must_use]
    pub const fn is_base64(c: u8) -> bool {
        c.is_ascii_uppercase()
            || c.is_ascii_lowercase()
            || c.is_ascii_digit()
            || c == b'+'
            || c == b'/'
            || c == b'='
    }

    #[must_use]
    pub fn decode_base64_safe(src_bytes: &[u8]) -> Option<Vec<u8>> {
        // Take bytes up to first NUL byte
        let nul_pos = src_bytes.iter().position(|&b| b == 0).unwrap_or(src_bytes.len());
        let active = &src_bytes[..nul_pos];
        if active.is_empty() {
            return None;
        }

        let filtered: Vec<u8> = active.iter().copied().filter(|&b| is_base64(b)).collect();
        if filtered.is_empty() {
            return None;
        }
        let mut out = Vec::with_capacity((filtered.len() / 4 + 1) * 3 + 1);

        for chunk in filtered.chunks(4) {
            let c1 = chunk[0];
            let c2 = chunk.get(1).copied().unwrap_or(b'A');
            let c3 = chunk.get(2).copied().unwrap_or(b'A');
            let c4 = chunk.get(3).copied().unwrap_or(b'A');

            let b1 = decode_char(c1);
            let b2 = decode_char(c2);
            let b3 = decode_char(c3);
            let b4 = decode_char(c4);

            out.push((b1 << 2) | (b2 >> 4));
            if c3 != b'=' {
                out.push(((b2 & 0x0F) << 4) | (b3 >> 2));
            }
            if c4 != b'=' {
                out.push(((b3 & 0x03) << 6) | b4);
            }
        }

        // Truncate at first NUL byte to match C string semantics (`CString::from_raw`) and append trailing NUL
        let out_nul = out.iter().position(|&b| b == 0).unwrap_or(out.len());
        out.truncate(out_nul);
        out.push(0);
        Some(out)
    }
}

/// # Safety
/// If non-null, `src` must point to a valid NUL-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn decode_base64(src: *const core::ffi::c_char) -> *mut core::ffi::c_char {
    if src.is_null() {
        return core::ptr::null_mut();
    }
    let c_str = unsafe { core::ffi::CStr::from_ptr(src) };
    let bytes = c_str.to_bytes_with_nul();
    match safe_core::decode_base64_safe(bytes) {
        Some(mut decoded) => {
            decoded.pop(); // remove trailing 0 before CString::new
            std::ffi::CString::new(decoded)
                .map_or(core::ptr::null_mut(), std::ffi::CString::into_raw)
        }
        None => core::ptr::null_mut(),
    }
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        src: Option<Vec<i8>>,
        returns: Option<Vec<i8>>,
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
                let actual: Option<Vec<i8>> = match &v.lib_state_in.src {
                    None => None,
                    Some(src_i8) => {
                        let src_u8: Vec<u8> = src_i8.iter().map(|&b| b as u8).collect();
                        safe_core::decode_base64_safe(&src_u8)
                            .map(|out_u8| out_u8.into_iter().map(|b| b as i8).collect())
                    }
                };
                assert_eq!(actual, v.lib_state_out.returns, "Mismatch in {:?}", path);
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
