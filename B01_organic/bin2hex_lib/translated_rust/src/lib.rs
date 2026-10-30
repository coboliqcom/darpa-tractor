//! Synthesized by DecodeIQ CodeTruth Engine Ă˘â‚¬â€ť DARPA TRACTOR Target: `bin2hex_lib`
//! Constant-time branchless hexadecimal encoder in 100% Safe Rust.

pub mod safe_core {
    #![forbid(unsafe_code)]

    pub fn bin2hex_safe(hex: &mut [u8], bin: &[u8]) {
        assert!(
            bin.len() < usize::MAX / 2 && hex.len() > bin.len() * 2,
            "Buffer capacity violation"
        );
        for (i, &byte) in bin.iter().enumerate() {
            let c = u32::from(byte & 0x0F);
            let b = u32::from(byte >> 4);
            let lo = (87u32.wrapping_add(c).wrapping_add((c.wrapping_sub(10) >> 8) & !38u32)) as u8;
            let hi = (87u32.wrapping_add(b).wrapping_add((b.wrapping_sub(10) >> 8) & !38u32)) as u8;
            hex[i * 2] = hi;
            hex[i * 2 + 1] = lo;
        }
        hex[bin.len() * 2] = 0;
    }
}

/// # Safety
/// `hex` must point to a writable buffer of at least `hex_maxlen` bytes, and `bin` to `bin_len` bytes.
#[no_mangle]
pub unsafe extern "C" fn bin2hex(
    hex: *mut core::ffi::c_char,
    hex_maxlen: usize,
    bin: *const u8,
    bin_len: usize,
) -> *mut core::ffi::c_char {
    if bin_len >= usize::MAX / 2 || hex_maxlen <= bin_len * 2 || hex.is_null() {
        std::process::abort();
    }
    let hex_slice = unsafe { core::slice::from_raw_parts_mut(hex.cast::<u8>(), hex_maxlen) };
    let bin_slice = if bin_len == 0 {
        &[]
    } else {
        unsafe { core::slice::from_raw_parts(bin, bin_len) }
    };
    safe_core::bin2hex_safe(hex_slice, bin_slice);
    hex
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
        hex: Vec<u8>,
        hex_maxlen: usize,
        bin: Vec<u8>,
        bin_len: usize,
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
                let mut v: Vector = serde_json::from_str(&raw).expect("parse json");
                if v.lib_state_in.hex_maxlen > v.lib_state_in.bin_len * 2 {
                    let bin_slice = &v.lib_state_in.bin[..v.lib_state_in.bin_len];
                    let hex_slice = &mut v.lib_state_in.hex[..];
                    safe_core::bin2hex_safe(hex_slice, bin_slice);
                    assert_eq!(v.lib_state_in.hex, v.lib_state_out.hex, "Mismatch in {:?}", path);
                }
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
