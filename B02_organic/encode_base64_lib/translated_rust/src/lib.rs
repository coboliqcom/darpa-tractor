//! Synthesized by DecodeIQ CodeTruth Engine Ă˘â‚¬â€ť DARPA TRACTOR Target: `encode_base64_lib` (Battery 02)
//! Eliminates raw `calloc` and `*p++` pointer stepping via safe `chunks(3)` iterator synthesis.

pub mod safe_core {
    #![forbid(unsafe_code)]

    #[must_use]
    pub const fn encode_sixbit(u: u8) -> u8 {
        if u < 26 {
            b'A' + u
        } else if u < 52 {
            b'a' + (u - 26)
        } else if u < 62 {
            b'0' + (u - 52)
        } else if u == 62 {
            b'+'
        } else {
            b'/'
        }
    }

    #[must_use]
    pub fn encode_base64_safe(size: i32, src_bytes: &[u8]) -> String {
        let effective_len = if size <= 0 {
            src_bytes.iter().position(|&b| b == 0).unwrap_or(src_bytes.len())
        } else {
            (size as usize).min(src_bytes.len())
        };

        let active = &src_bytes[..effective_len];
        let mut out = Vec::with_capacity((active.len() / 3 + 1) * 4);

        for chunk in active.chunks(3) {
            let b1 = chunk[0];
            let b2 = chunk.get(1).copied().unwrap_or(0);
            let b3 = chunk.get(2).copied().unwrap_or(0);

            let b4 = b1 >> 2;
            let b5 = ((b1 & 0x03) << 4) | (b2 >> 4);
            let b6 = ((b2 & 0x0F) << 2) | (b3 >> 6);
            let b7 = b3 & 0x3F;

            out.push(encode_sixbit(b4));
            out.push(encode_sixbit(b5));
            out.push(if chunk.len() > 1 { encode_sixbit(b6) } else { b'=' });
            out.push(if chunk.len() > 2 { encode_sixbit(b7) } else { b'=' });
        }

        String::from_utf8(out).unwrap_or_default()
    }
}

/// # Safety
/// If non-null, `src` must point to a valid buffer of at least `size` bytes (or NUL-terminated when `size == 0`).
#[no_mangle]
pub unsafe extern "C" fn encode_base64(
    size: i32,
    src: *const core::ffi::c_char,
) -> *mut core::ffi::c_char {
    if src.is_null() {
        return core::ptr::null_mut();
    }
    let slice = if size <= 0 {
        unsafe { core::ffi::CStr::from_ptr(src).to_bytes() }
    } else {
        unsafe { core::slice::from_raw_parts(src.cast::<u8>(), size as usize) }
    };
    let encoded = safe_core::encode_base64_safe(size, slice);
    std::ffi::CString::new(encoded).map_or(core::ptr::null_mut(), std::ffi::CString::into_raw)
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        size: i32,
        src: Option<Vec<i8>>,
        returns: Option<String>,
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
                let actual = v.lib_state_in.src.as_ref().map(|src_i8| {
                    let src_u8: Vec<u8> = src_i8.iter().map(|&b| b as u8).collect();
                    safe_core::encode_base64_safe(v.lib_state_in.size, &src_u8)
                });
                assert_eq!(actual, v.lib_state_out.returns, "Mismatch in {:?}", path);
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
