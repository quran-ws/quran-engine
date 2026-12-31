//! Tajweed: a printed mushaf's colour scheme on the letters of a page.

use crate::abi::{failed, fill, guard, guard_or, loaded, loading, out_str, QvpStr};
use qvp_core::*;

/// Decode a scheme's QTD1 file (`draws/<scheme>.qtd` of `@quran.ws/tajweed-schemes`).
/// NULL on error; the bytes are copied.
#[no_mangle]
pub unsafe extern "C" fn qvp_tajweed_load(bytes: *const u8, len: usize) -> *mut Tajweed {
    loading();
    guard(|| {
        if bytes.is_null() {
            failed("no bytes");
            return std::ptr::null_mut();
        }
        loaded(Tajweed::decode(std::slice::from_raw_parts(bytes, len)))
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
    guard_or(u32::MAX, || {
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

/// What a scheme says of itself. The strings live as long as the scheme.
#[repr(C)]
pub struct QvpTajweedInfo {
    pub scheme: QvpStr,
    pub riwayah: QvpStr,
    pub n_classes: u32,
    pub n_legend: u32,
}
/// One class of a scheme.
#[repr(C)]
pub struct QvpTajweedClass {
    pub id: QvpStr,
    pub color: u32,
    pub priority: i32,
}
/// One entry of a scheme's legend.
#[repr(C)]
pub struct QvpTajweedLegend {
    pub color: u32,
    pub n_classes: u32,
}

fn q(t: &str) -> QvpStr {
    QvpStr { ptr: t.as_ptr(), len: t.len() as u32 }
}

#[no_mangle]
pub unsafe extern "C" fn qvp_tajweed_info(t: *const Tajweed, out: *mut QvpTajweedInfo) -> u8 {
    guard(|| {
        if t.is_null() || out.is_null() {
            return 0;
        }
        let info = (*t).info();
        out.write(QvpTajweedInfo {
            scheme: q(&info.scheme),
            riwayah: q(&info.riwayah),
            n_classes: (*t).class_count(),
            n_legend: info.legend.len() as u32,
        });
        1
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_tajweed_class(t: *const Tajweed, class_index: u32, out: *mut QvpTajweedClass) -> u8 {
    guard(|| {
        if t.is_null() || out.is_null() {
            return 0;
        }
        let Some(color) = (*t).class_color(class_index) else { return 0 };
        let class = (*t).info().classes.get(class_index as usize);
        out.write(QvpTajweedClass {
            id: q(class.map_or("", |c| &c.id)),
            color,
            priority: class.map_or(0, |c| c.priority),
        });
        1
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_tajweed_legend(t: *const Tajweed, entry: u32, out: *mut QvpTajweedLegend) -> u8 {
    guard(|| {
        if t.is_null() || out.is_null() {
            return 0;
        }
        let Some(e) = (*t).info().legend.get(entry as usize) else { return 0 };
        out.write(QvpTajweedLegend { color: e.color, n_classes: e.classes.len() as u32 });
        1
    })
}
/// The classes a legend entry covers. Returns how many there are.
#[no_mangle]
pub unsafe extern "C" fn qvp_tajweed_legend_classes(t: *const Tajweed, entry: u32, out: *mut u32, cap: u32) -> u32 {
    guard(|| {
        if t.is_null() {
            return 0;
        }
        (*t).info().legend.get(entry as usize).map_or(0, |e| fill(out, cap, &e.classes))
    })
}
/// The texts of a scheme by language. `of` is `QVP_TAJWEED_*`: the mushaf's name, its short
/// name, the label of class `index` or of legend entry `index`. Returns how many languages the
/// text has, and writes language `k` and its text when `k` is below that. The strings live as
/// long as the scheme.
#[no_mangle]
pub unsafe extern "C" fn qvp_tajweed_text(
    t: *const Tajweed,
    of: u8,
    index: u32,
    k: u32,
    out_language: *mut QvpStr,
    out_text: *mut QvpStr,
) -> u32 {
    guard(|| {
        if t.is_null() {
            return 0;
        }
        let info = (*t).info();
        let texts = match of {
            0 => Some(&info.name),
            1 => Some(&info.short_name),
            2 => info.classes.get(index as usize).map(|c| &c.label),
            3 => info.legend.get(index as usize).map(|e| &e.label),
            _ => None,
        };
        let Some(texts) = texts else { return 0 };
        if let Some((language, text)) = texts.get(k as usize) {
            if !out_language.is_null() {
                out_language.write(q(language));
            }
            if !out_text.is_null() {
                out_text.write(q(text));
            }
        }
        texts.len() as u32
    })
}
