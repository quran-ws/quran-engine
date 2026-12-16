//! Tajweed: a printed mushaf's colour scheme on the letters of a page.

use crate::abi::{guard, out_str, QvpStr};
use qvp_core::*;

/// Decode a scheme's QTD1 file (`draws/<scheme>.qtd` of `@quran.ws/tajweed-schemes`).
/// NULL on error; the bytes are copied.
#[no_mangle]
pub unsafe extern "C" fn qvp_tajweed_load(bytes: *const u8, len: usize) -> *mut Tajweed {
    guard(|| {
        if bytes.is_null() {
            return std::ptr::null_mut();
        }
        match Tajweed::decode(std::slice::from_raw_parts(bytes, len)) {
            Ok(t) => Box::into_raw(Box::new(t)),
            Err(_) => std::ptr::null_mut(),
        }
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_tajweed_free(t: *mut Tajweed) {
    guard(|| {
        if !t.is_null() {
            drop(Box::from_raw(t));
        }
    })
}
/// The header JSON: the scheme, the text its offsets count in, and the classes with
/// their labels and colours.
#[no_mangle]
pub unsafe extern "C" fn qvp_tajweed_header(t: *const Tajweed, out: *mut QvpStr) {
    guard(|| {
        if out.is_null() {
            return;
        }
        out_str(out, if t.is_null() { "" } else { (*t).header() });
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_tajweed_class_count(t: *const Tajweed) -> u32 {
    guard(|| if t.is_null() { 0 } else { (*t).class_count() })
}
/// The colour of a class, 0xRRGGBBAA; 0 for a class the scheme does not have.
#[no_mangle]
pub unsafe extern "C" fn qvp_tajweed_class_color(t: *const Tajweed, class_index: u32) -> u32 {
    guard(|| if t.is_null() { 0 } else { (*t).class_color(class_index).unwrap_or(0) })
}
/// The class that colours character `at` of a page's word, or QVP_NONE.
#[no_mangle]
pub unsafe extern "C" fn qvp_tajweed_class_at(page: *const Page, t: *const Tajweed, word: u32, at: u32) -> u32 {
    guard(|| {
        if page.is_null() || t.is_null() {
            return NONE;
        }
        (*page).tajweed_class_at(&*t, word, at).unwrap_or(NONE)
    })
}
/// Colour the page as the scheme does, under one handle. `class_index` QVP_NONE takes
/// every class; `rgba` 0 keeps each class's colour. 0 for a class the scheme lacks.
#[no_mangle]
pub unsafe extern "C" fn qvp_style_add_tajweed(
    page: *mut Page,
    layer: i32,
    t: *const Tajweed,
    class_index: u32,
    rgba: u32,
    transition_ms: u32,
) -> u32 {
    guard(|| {
        if page.is_null() || t.is_null() {
            return 0;
        }
        let class = (class_index != NONE).then_some(class_index);
        let color = (rgba != 0).then_some(rgba);
        (*page).style_tajweed(layer, &*t, class, color, transition_ms)
    })
}
