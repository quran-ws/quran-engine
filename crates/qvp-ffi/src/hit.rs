//! Hit testing: the word under a point, line bands and hit areas.

use crate::abi::{fill_with, guard, guard_or, read_spec};
use crate::convert::hit_area;
use crate::types::*;
use qvp_core::*;

/// The exact hit tests fill the one hit struct through the core's conversion, as the
/// gap-aware ones do when they find an outline.
#[no_mangle]
pub unsafe extern "C" fn qvp_hit_test_exact(page: *const Page, x: f32, y: f32, out: *mut QvpHit) -> i32 {
    guard_or(0, || match (*page).hit_test_exact(x, y) {
        Some(h) => {
            *out = hx((*page).exact_to_hit(h));
            1
        }
        None => 0,
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_hit_test_exact_view(page: *const Page, view_x: f32, view_y: f32, out: *mut QvpHit) -> i32 {
    guard_or(0, || match (*page).hit_test_exact_view(view_x, view_y) {
        Some(h) => {
            *out = hx((*page).exact_to_hit(h));
            1
        }
        None => 0,
    })
}
/// A negative bias is the engine's default, so a wrapper never has to carry the number. The
/// hit tests and the hit areas read it the same way, so a tap and an overlay agree.
fn gap_bias_or_default(bias: f32) -> f32 {
    if bias < 0.0 {
        HitOptions::default().gap_bias
    } else {
        bias
    }
}
/// A null pointer is the defaults; a `struct_size` too small is `None`, and the hit test misses.
pub(crate) unsafe fn hopt(o: *const QvpHitOptions) -> Option<HitOptions> {
    if o.is_null() {
        return Some(HitOptions::default());
    }
    let o = read_spec(o)?;
    Some(HitOptions {
        max_distance: if o.max_distance <= 0.0 { f32::INFINITY } else { o.max_distance },
        gap_bias: gap_bias_or_default(o.gap_bias),
        prefer_exact: o.prefer_exact != 0,
    })
}
fn hx(h: Hit) -> QvpHit {
    QvpHit {
        word: h.word,
        path: h.path,
        decoration: h.decoration,
        line: h.line,
        sign: h.sign,
        distance: h.distance,
        is_exact: h.is_exact as u8,
    }
}
/// Gap-aware: every point on a printed line resolves to a word. `opt` may be NULL.
#[no_mangle]
pub unsafe extern "C" fn qvp_hit_test(
    page: *const Page,
    x: f32,
    y: f32,
    opt: *const QvpHitOptions,
    out: *mut QvpHit,
) -> i32 {
    guard_or(0, || match hopt(opt).and_then(|o| (*page).hit_test(x, y, &o)) {
        Some(h) => {
            *out = hx(h);
            1
        }
        None => 0,
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_hit_test_view(
    page: *const Page,
    view_x: f32,
    view_y: f32,
    opt: *const QvpHitOptions,
    out: *mut QvpHit,
) -> i32 {
    guard_or(0, || match hopt(opt).and_then(|o| (*page).hit_test_view(view_x, view_y, &o)) {
        Some(h) => {
            *out = hx(h);
            1
        }
        None => 0,
    })
}
fn letter_hit(h: LetterHit) -> QvpLetterHit {
    QvpLetterHit {
        word: h.word,
        letter: h.letter,
        path: h.path,
        at: h.at,
        line: h.line,
        sign: h.sign,
        distance: h.distance,
        mark: h.mark as u8,
        is_exact: h.is_exact as u8,
        is_body: h.is_body as u8,
        _pad: 0,
    }
}
/// The letter, or the mark, under a point in page units. On ink, the word of that ink. Off
/// ink, the word `qvp_hit_test` finds with the same options. 0 with no layer, no word, or a
/// decoration: `out` is then left as it was, and it may be NULL.
#[no_mangle]
pub unsafe extern "C" fn qvp_hit_test_letter(
    page: *const Page,
    x: f32,
    y: f32,
    opt: *const QvpHitOptions,
    out: *mut QvpLetterHit,
) -> i32 {
    guard_or(0, || {
        if page.is_null() {
            return 0;
        }
        let Some(h) = hopt(opt).and_then(|o| (*page).hit_test_letter(x, y, &o)) else { return 0 };
        if !out.is_null() {
            *out = letter_hit(h);
        }
        1
    })
}
/// The same for a point in layout px, as `qvp_hit_test_view` takes it.
#[no_mangle]
pub unsafe extern "C" fn qvp_hit_test_letter_view(
    page: *const Page,
    view_x: f32,
    view_y: f32,
    opt: *const QvpHitOptions,
    out: *mut QvpLetterHit,
) -> i32 {
    guard_or(0, || {
        if page.is_null() {
            return 0;
        }
        let Some(h) = hopt(opt).and_then(|o| (*page).hit_test_letter_view(view_x, view_y, &o)) else { return 0 };
        if !out.is_null() {
            *out = letter_hit(h);
        }
        1
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_line_bands(page: *const Page, out: *mut QvpLineBand, cap: u32) -> u32 {
    guard(|| {
        fill_with(
            out,
            cap,
            (*page).line_bands().iter().map(|b| QvpLineBand {
                line: b.line,
                line_number: b.line_number as u32,
                y0: b.y0,
                y1: b.y1,
                mid: b.mid,
                ink_y0: b.ink_y0,
                ink_y1: b.ink_y1,
            }),
        )
    })
}
/// The hit boxes in page units: the partition a tap is resolved with.
#[no_mangle]
pub unsafe extern "C" fn qvp_hit_areas(page: *const Page, gap_bias: f32, out: *mut QvpHitArea, cap: u32) -> u32 {
    guard(|| fill_with(out, cap, (*page).hit_areas(gap_bias_or_default(gap_bias)).iter().map(hit_area)))
}
/// The hit boxes in viewport px through the current layout: the partition a tap is resolved
/// with, so an overlay and a tap agree. On a reflowed page these are the rows' own boxes.
#[no_mangle]
pub unsafe extern "C" fn qvp_hit_areas_view(page: *const Page, gap_bias: f32, out: *mut QvpHitArea, cap: u32) -> u32 {
    guard(|| fill_with(out, cap, (*page).hit_areas_view(gap_bias_or_default(gap_bias)).iter().map(hit_area)))
}
