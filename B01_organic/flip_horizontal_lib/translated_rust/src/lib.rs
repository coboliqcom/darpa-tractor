//! Synthesized by DecodeIQ CodeTruth Engine Ă˘â‚¬â€ť DARPA TRACTOR Target: `flip_horizontal_lib`
//! Eliminates dual mutable pointer aliasing (`*a` and `*b`) via safe 2D row splitting (`split_at_mut` / `chunks_exact_mut`).

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct cp_pixel_t {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

#[repr(C)]
pub struct cp_image_t {
    pub w: i32,
    pub h: i32,
    pub pix: *mut cp_pixel_t,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::cp_pixel_t;

    pub fn flip_horizontal_safe(w: usize, h: usize, pixels: &mut [cp_pixel_t]) {
        if w == 0 || h <= 1 {
            return;
        }
        let mut rows: Vec<&mut [cp_pixel_t]> = pixels.chunks_exact_mut(w).take(h).collect();
        let flips = rows.len() / 2;
        for i in 0..flips {
            let bottom_idx = h - i - 1;
            let (upper, lower) = rows.split_at_mut(bottom_idx);
            upper[i].swap_with_slice(lower[0]);
        }
    }
}

/// # Safety
/// `img` must point to a valid `cp_image_t` whose `pix` buffer contains at least `w * h` pixels.
#[no_mangle]
pub unsafe extern "C" fn flip_horizontal(img: *mut cp_image_t) {
    if img.is_null() {
        return;
    }
    let img_ref = unsafe { &mut *img };
    if img_ref.w <= 0 || img_ref.h <= 1 || img_ref.pix.is_null() {
        return;
    }
    let w = img_ref.w as usize;
    let h = img_ref.h as usize;
    let total = w.saturating_mul(h);
    let slice = unsafe { core::slice::from_raw_parts_mut(img_ref.pix, total) };
    safe_core::flip_horizontal_safe(w, h, slice);
}

#[cfg(test)]
mod tractor_vector_tests {
    use super::*;
    use serde::Deserialize;
    use std::fs;
    use std::path::Path;

    #[derive(Deserialize)]
    struct State {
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
                let mut v: Vector = serde_json::from_str(&raw).expect("parse json");
                if v.lib_state_in.w > 0 && v.lib_state_in.h > 0 {
                    safe_core::flip_horizontal_safe(
                        v.lib_state_in.w as usize,
                        v.lib_state_in.h as usize,
                        &mut v.lib_state_in.pix,
                    );
                }
                assert_eq!(v.lib_state_in.pix, v.lib_state_out.pix, "Mismatch in {:?}", path);
                count += 1;
            }
        }
        assert!(count > 0, "Should execute at least 1 MIT LL vector");
    }
}
