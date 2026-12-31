//! One way to ask for the defaults of an option struct: the caller sets `struct_size`, calls
//! the struct's `_default` function, and changes what it wants.
//!
//! A zeroed struct is not the same thing: in several fields zero is a value of its own, such as
//! ragged rows for `reflow_fill`.

use crate::abi::{guard_or, Spec};
use crate::dress::QvpDressSpec;
use crate::passage::QvpPassageSpec;
use crate::types::*;
use qvp_core::*;

/// Write `value` into the struct at `out`, as far as the caller's `struct_size` goes, and keep
/// that size. 0, with nothing written, for a null pointer or a size below the struct at 1.0.
///
/// # Safety
/// `out` is null or points to `struct_size` writable bytes, aligned for `T`.
unsafe fn write_spec<T: Spec>(out: *mut T, value: &T) -> i32 {
    if out.is_null() {
        return 0;
    }
    let size = out.cast::<u32>().read() as usize;
    if size < T::MIN {
        return 0;
    }
    let known = size.min(std::mem::size_of::<T>());
    let from = (value as *const T).cast::<u8>();
    // everything after `struct_size`, which stays the caller's
    std::ptr::copy_nonoverlapping(from.add(4), out.cast::<u8>().add(4), known - 4);
    1
}

/// A struct with every byte zero, the padding included, for a `_default` to fill.
///
/// # Safety
/// `T` is valid as all-zero bytes, as every [`Spec`] is.
unsafe fn zeroed<T: Spec>() -> T {
    std::mem::MaybeUninit::<T>::zeroed().assume_init()
}

/// The defaults of a hit test. 0 for a null pointer or a `struct_size` too small.
#[no_mangle]
pub unsafe extern "C" fn qvp_hit_options_default(out: *mut QvpHitOptions) -> i32 {
    guard_or(0, || {
        let d = HitOptions::default();
        let mut s: QvpHitOptions = zeroed();
        s.max_distance = if d.max_distance.is_finite() { d.max_distance } else { 0.0 };
        s.gap_bias = d.gap_bias;
        s.prefer_exact = d.prefer_exact as u8;
        write_spec(out, &s)
    })
}

/// The defaults of a layout: the page as printed, to be given the caller's viewport.
#[no_mangle]
pub unsafe extern "C" fn qvp_layout_spec_default(out: *mut QvpLayoutSpec) -> i32 {
    guard_or(0, || {
        let d = LayoutSpec::default();
        let r = ReflowSpec::default();
        let mut s: QvpLayoutSpec = zeroed();
        s.viewport_w = d.viewport_w;
        s.viewport_h = d.viewport_h;
        s.line_spacing = d.line_spacing;
        s.fill_height = d.fill_height as u8;
        s.grid_lines = d.grid_lines;
        s.max_aspect_slack = d.max_aspect_slack;
        s.banner_zoom = d.banner_zoom;
        s.surah_header_frames = d.surah_header_frames as u8;
        s.keep_surround = d.keep_surround as u8;
        // the reflow knobs ask for the engine's own answers
        s.reflow_fill = 255;
        s.reflow_breaks = 255;
        s.reflow_gaps = (r.gaps != GapMode::Printed) as u8;
        s.reflow_word_gap = r.word_gap;
        s.reflow_max_stretch = 0.0;
        s.reflow_relax = -1.0;
        write_spec(out, &s)
    })
}

/// The defaults of a highlight: the band `qvp_highlight_add` draws with no style.
#[no_mangle]
pub unsafe extern "C" fn qvp_highlight_style_default(out: *mut QvpHighlightStyle) -> i32 {
    guard_or(0, || {
        let d = HighlightStyle::default();
        let mut s: QvpHighlightStyle = zeroed();
        s.mode = match d.mode {
            HighlightMode::Ink => 0,
            HighlightMode::Band => 1,
            HighlightMode::Both => 2,
        };
        s.height = (d.height == BandHeight::Ink) as u8;
        s.ink = d.ink;
        s.band = d.band;
        s.pad_x = d.pad_x;
        s.pad_y = d.pad_y;
        s.radius = d.radius;
        s.seam = d.seam;
        s.transition_ms = d.transition_ms;
        s.layer = d.layer;
        write_spec(out, &s)
    })
}

/// The defaults of a passage layout: one row, as wide as the passage.
#[no_mangle]
pub unsafe extern "C" fn qvp_passage_spec_default(out: *mut QvpPassageSpec) -> i32 {
    guard_or(0, || {
        let d = PassageSpec::default();
        let mut s: QvpPassageSpec = zeroed();
        s.width = d.width;
        s.scale = d.scale;
        s.line_spacing = d.line_spacing;
        s.padding = d.padding;
        s.align = match d.align {
            Align::Right => 0,
            Align::Center => 1,
            Align::Justified => 2,
        };
        s.keep_ayah_mark = d.keep_ayah_mark as u8;
        s.omit_ayah_marks = d.omit_ayah_marks as u8;
        s.max_rows = d.max_rows;
        s.ellipsis_width = d.ellipsis_width;
        s.max_stretch = d.max_stretch;
        write_spec(out, &s)
    })
}

/// The defaults of a dress: nothing worn, to be given the ornaments.
#[no_mangle]
pub unsafe extern "C" fn qvp_dress_spec_default(out: *mut QvpDressSpec) -> i32 {
    guard_or(0, || {
        let d = DressSpec::default();
        let mut s: QvpDressSpec = zeroed();
        s.ayah_mark = d.ayah_mark;
        s.surah_header = d.surah_header;
        s.page_frame = d.page_frame;
        s.margin_frame = d.margin_frame;
        s.lettering = d.lettering;
        s.labels = d.labels;
        s.gap = d.gap;
        s.gap_y = d.gap_y.unwrap_or(0.0);
        s.band_gap = d.band_gap;
        s.ayah_mark_scale = d.ayah_mark_scale;
        s.page_frame_scale = d.page_frame_scale;
        s.label_scale = d.label_scale;
        s.at_binding = d.at_binding as u8;
        s.line_art = d.line_art;
        s.dark = d.dark as u8;
        write_spec(out, &s)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the engine reads from a struct its `_default` filled is the core's own default.
    #[test]
    fn a_default_struct_reads_as_the_core_default() {
        unsafe {
            let mut hit: QvpHitOptions = zeroed();
            hit.struct_size = std::mem::size_of::<QvpHitOptions>() as u32;
            assert_eq!(qvp_hit_options_default(&mut hit), 1);
            assert_eq!(crate::hit::hopt(&hit), Some(HitOptions::default()));

            let mut style: QvpHighlightStyle = zeroed();
            style.struct_size = std::mem::size_of::<QvpHighlightStyle>() as u32;
            assert_eq!(qvp_highlight_style_default(&mut style), 1);
            assert_eq!(crate::convert::hstyle(&style), Some(HighlightStyle::default()));

            let mut layout: QvpLayoutSpec = zeroed();
            layout.struct_size = std::mem::size_of::<QvpLayoutSpec>() as u32;
            assert_eq!(qvp_layout_spec_default(&mut layout), 1);
            let read = crate::layout::layout_spec(&layout).unwrap();
            let want =
                LayoutSpec { reflow: Some(ReflowSpec { zoom: 0.0, ..Default::default() }), ..Default::default() };
            assert_eq!(read, want);

            let mut passage: QvpPassageSpec = zeroed();
            passage.struct_size = std::mem::size_of::<QvpPassageSpec>() as u32;
            assert_eq!(qvp_passage_spec_default(&mut passage), 1);
            assert_eq!(crate::passage::passage_spec(&passage), Some(PassageSpec::default()));

            let mut dress: QvpDressSpec = zeroed();
            dress.struct_size = std::mem::size_of::<QvpDressSpec>() as u32;
            assert_eq!(qvp_dress_spec_default(&mut dress), 1);
            assert_eq!(crate::dress::dress_spec(&dress), Some(DressSpec::default()));
        }
    }

    #[test]
    fn a_struct_too_small_or_missing_is_left_alone() {
        unsafe {
            let mut hit: QvpHitOptions = zeroed();
            hit.struct_size = 8;
            assert_eq!(qvp_hit_options_default(&mut hit), 0);
            assert_eq!(hit.gap_bias, 0.0);
            assert_eq!(qvp_hit_options_default(std::ptr::null_mut()), 0);
        }
    }
}
