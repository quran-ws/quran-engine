//! Every entry of the C ABI, called with a panic forced in it, answers what the table in
//! `docs/reference/c-abi.md` says a failed call answers, and leaves the reason in
//! `qvp_last_error`. An entry with no row in the table, or no call here, fails the test.

use crate::abi::qvp_last_error;
use crate::abi::{forced, forced::At, QvpStr};
use crate::atlas::*;
use crate::crop::*;
use crate::defaults::*;
use crate::dress::*;
use crate::dress::{QvpDressInfo, QvpDressSpec};
use crate::highlight::*;
use crate::hit::*;
use crate::layout::*;
use crate::letters::*;
use crate::memory::*;
use crate::names::*;
use crate::page::*;
use crate::passage::*;
use crate::style::*;
use crate::tajweed::*;
use crate::text::*;
use crate::types::{QvpLayout, QvpLayoutSpec};
use crate::view::*;

/// What the table says each function answers when it fails.
fn documented() -> std::collections::BTreeMap<&'static str, &'static str> {
    const DOC: &str = include_str!("../../../docs/reference/c-abi.md");
    let table = DOC.split("<!-- failure-values -->").nth(1).expect("the table of failure values");
    let mut out = std::collections::BTreeMap::new();
    for row in table.lines().filter(|l| l.starts_with("| `")) {
        let mut cells = row.split('|').skip(1);
        let value = cells.next().unwrap().trim().trim_matches('`');
        for name in cells.next().unwrap().split('`').filter(|n| n.starts_with("qvp_")) {
            assert!(out.insert(name, value).is_none(), "{name} is in two rows");
        }
    }
    out
}

/// Whether the reason of the last failure is the forced panic.
fn told() -> bool {
    let mut s = QvpStr { ptr: std::ptr::null(), len: 0 };
    unsafe {
        qvp_last_error(&mut s);
        std::slice::from_raw_parts(s.ptr, s.len as usize) == b"the engine panicked: forced by a test"
    }
}

trait Answer {
    fn text(&self) -> String;
}
macro_rules! numbers {
    ($($t:ty),*) => { $(impl Answer for $t {
        fn text(&self) -> String {
            if *self as f64 == u32::MAX as f64 { "QVP_NONE".into() } else { self.to_string() }
        }
    })* };
}
numbers!(u8, u32, i32, i64, f32);
impl<T> Answer for *mut T {
    fn text(&self) -> String {
        if self.is_null() {
            "NULL".into()
        } else {
            "a pointer".into()
        }
    }
}
impl<T> Answer for *const T {
    fn text(&self) -> String {
        if self.is_null() {
            "NULL".into()
        } else {
            "a pointer".into()
        }
    }
}
impl Answer for () {
    fn text(&self) -> String {
        "nothing".into()
    }
}

/// Call an entry with every argument zero, which its body never sees: the panic comes first.
macro_rules! check {
    ($table:ident, $seen:ident, $f:ident $(, $z:tt)*) => {{
        let name = stringify!($f);
        let want = *$table.get(name).unwrap_or_else(|| panic!("{name} has no row in the table"));
        forced::panic_at(At::Start);
        // SAFETY: zero is a value of every argument type of the C ABI
        #[allow(unused_unsafe)]
        let got = unsafe { $f($(check!(@zero $z)),*) }.text();
        let want = if want == "zeros" { "nothing" } else { want };
        assert_eq!(got, want, "{name}");
        assert!(name == "qvp_last_error" || told(), "{name} left no reason");
        $seen.insert(name);
    }};
    (@zero $z:tt) => {
        std::mem::zeroed()
    };
}

#[test]
fn every_entry_answers_its_documented_failure_after_a_panic() {
    let table = documented();
    let mut seen = std::collections::BTreeSet::new();
    check!(table, seen, qvp_last_error, z);
    check!(table, seen, qvp_atlas_load, z, z);
    check!(table, seen, qvp_atlas_free, z);
    check!(table, seen, qvp_atlas_page_of, z, z, z);
    check!(table, seen, qvp_atlas_page_range, z, z, z);
    check!(table, seen, qvp_atlas_page_count, z);
    check!(table, seen, qvp_atlas_surah_count, z);
    check!(table, seen, qvp_atlas_surah, z, z, z);
    check!(table, seen, qvp_atlas_surah_at, z, z, z);
    check!(table, seen, qvp_atlas_division, z, z, z, z);
    check!(table, seen, qvp_atlas_division_of, z, z, z, z);
    check!(table, seen, qvp_atlas_pages_of_juz, z, z, z);
    check!(table, seen, qvp_atlas_search_surahs, z, z, z, z, z);
    check!(table, seen, qvp_atlas_json, z, z);
    check!(table, seen, qvp_crop_bounds, z, z, z, z, z);
    check!(table, seen, qvp_crop_svg, z, z, z, z, z, z);
    check!(table, seen, qvp_hit_options_default, z);
    check!(table, seen, qvp_layout_spec_default, z);
    check!(table, seen, qvp_highlight_style_default, z);
    check!(table, seen, qvp_passage_spec_default, z);
    check!(table, seen, qvp_dress_spec_default, z);
    check!(table, seen, qvp_ornaments_load, z, z);
    check!(table, seen, qvp_ornaments_add, z, z, z);
    check!(table, seen, qvp_ornaments_free, z);
    check!(table, seen, qvp_ornament_count, z);
    check!(table, seen, qvp_ornament_find, z, z, z, z);
    check!(table, seen, qvp_ornament_info, z, z, z);
    check!(table, seen, qvp_ornament_part, z, z, z, z);
    check!(table, seen, qvp_dress, z, z, z);
    check!(table, seen, qvp_undress, z);
    check!(table, seen, qvp_dress_info, z, z);
    check!(table, seen, qvp_dress_draw_list, z, z);
    check!(table, seen, qvp_dress_outline, z, z, z);
    check!(table, seen, qvp_dress_labels, z, z, z);
    check!(table, seen, qvp_dress_spec_style, z, z, z, z);
    check!(table, seen, qvp_ornament_style_count, z);
    check!(table, seen, qvp_ornament_style, z, z, z);
    check!(table, seen, qvp_highlight_add, z, z, z);
    check!(table, seen, qvp_highlight_move, z, z, z);
    check!(table, seen, qvp_highlight_restyle, z, z, z);
    check!(table, seen, qvp_highlight_remove, z, z);
    check!(table, seen, qvp_highlight_clear, z);
    check!(table, seen, qvp_highlight_handles, z, z, z);
    check!(table, seen, qvp_highlight_words, z, z, z, z);
    check!(table, seen, qvp_highlight_boxes_view, z, z, z);
    check!(table, seen, qvp_word_bands, z, z, z, z, z, z, z, z);
    check!(table, seen, qvp_word_bands_view, z, z, z, z, z, z, z, z);
    check!(table, seen, qvp_select, z, z, z);
    check!(table, seen, qvp_selection_band, z, z);
    check!(table, seen, qvp_selection, z, z, z);
    check!(table, seen, qvp_selection_text, z, z, z, z, z);
    check!(table, seen, qvp_mask, z, z, z);
    check!(table, seen, qvp_mask_from, z, z, z);
    check!(table, seen, qvp_mask_options, z, z, z, z, z, z);
    check!(table, seen, qvp_mask_transition, z, z);
    check!(table, seen, qvp_unmask_next, z, z);
    check!(table, seen, qvp_mask_back, z, z);
    check!(table, seen, qvp_unmask_word, z, z);
    check!(table, seen, qvp_mask_word, z, z);
    check!(table, seen, qvp_unmask_all, z);
    check!(table, seen, qvp_mask_all, z);
    check!(table, seen, qvp_mask_remove, z);
    check!(table, seen, qvp_mask_hidden, z, z, z);
    check!(table, seen, qvp_mask_words, z, z, z);
    check!(table, seen, qvp_mask_boxes_view, z, z, z);
    check!(table, seen, qvp_reveal_start, z, z, z, z, z, z, z);
    check!(table, seen, qvp_reveal_goto, z, z);
    check!(table, seen, qvp_reveal_position, z);
    check!(table, seen, qvp_reveal_step_count, z);
    check!(table, seen, qvp_reveal_step_of, z, z);
    check!(table, seen, qvp_reveal_stop, z);
    check!(table, seen, qvp_hit_test_exact, z, z, z, z);
    check!(table, seen, qvp_hit_test_exact_view, z, z, z, z);
    check!(table, seen, qvp_hit_test, z, z, z, z, z);
    check!(table, seen, qvp_hit_test_view, z, z, z, z, z);
    check!(table, seen, qvp_hit_test_letter, z, z, z, z, z);
    check!(table, seen, qvp_hit_test_letter_view, z, z, z, z, z);
    check!(table, seen, qvp_line_bands, z, z, z);
    check!(table, seen, qvp_hit_areas, z, z, z, z);
    check!(table, seen, qvp_hit_areas_view, z, z, z, z);
    check!(table, seen, qvp_layout, z, z, z);
    check!(table, seen, qvp_layout_current, z, z);
    check!(table, seen, qvp_layout_groups, z, z, z);
    check!(table, seen, qvp_layout_repeats, z, z, z);
    check!(table, seen, qvp_layout_path_groups, z, z, z);
    check!(table, seen, qvp_layout_omitted_paths, z, z, z);
    check!(table, seen, qvp_layout_draw_list, z, z, z, z, z);
    check!(table, seen, qvp_layout_draw_revision, z);
    check!(table, seen, qvp_layout_ink_band, z, z, z, z, z, z, z);
    check!(table, seen, qvp_layout_placements, z, z, z);
    check!(table, seen, qvp_layout_row_words, z, z, z, z);
    check!(table, seen, qvp_layout_word_row, z, z);
    check!(table, seen, qvp_reflow_max_zoom, z, z);
    check!(table, seen, qvp_zoom_levels, z, z, z, z, z, z, z);
    check!(table, seen, qvp_zoom_steps, z, z, z, z);
    check!(table, seen, qvp_zoom_level_candidates, z, z, z, z, z, z, z, z);
    check!(table, seen, qvp_layout_line_spacing_to_fill, z, z, z);
    check!(table, seen, qvp_layout_wasted_fraction, z, z);
    check!(table, seen, qvp_layout_printed_height, z, z);
    check!(table, seen, qvp_word_bounds_view, z, z, z);
    check!(table, seen, qvp_decoration_placement, z, z, z);
    check!(table, seen, qvp_attach_letters, z, z, z);
    check!(table, seen, qvp_has_letters, z);
    check!(table, seen, qvp_letter_count, z, z);
    check!(table, seen, qvp_letter_info, z, z, z, z);
    check!(table, seen, qvp_letter_members, z, z, z, z, z);
    check!(table, seen, qvp_path_letter, z, z, z, z, z);
    check!(table, seen, qvp_letter_at_offset, z, z, z, z);
    check!(table, seen, qvp_find_letters, z, z, z, z);
    check!(table, seen, qvp_alloc, z);
    check!(table, seen, qvp_dealloc, z, z);
    check!(table, seen, qvp_color_parse, z, z, z);
    check!(table, seen, qvp_target_parse, z, z, z);
    check!(table, seen, qvp_mark_name, z, z);
    check!(table, seen, qvp_family_name, z, z);
    check!(table, seen, qvp_kind_name, z, z);
    check!(table, seen, qvp_category_name, z, z);
    check!(table, seen, qvp_mark_from_name, z, z);
    check!(table, seen, qvp_name_count, z);
    check!(table, seen, qvp_name, z, z, z);
    check!(table, seen, qvp_name_id, z, z, z);
    check!(table, seen, qvp_mark_category, z);
    check!(table, seen, qvp_version, z);
    check!(table, seen, qvp_format_version);
    check!(table, seen, qvp_engine_name);
    check!(table, seen, qvp_page_load, z, z);
    check!(table, seen, qvp_page_free, z);
    check!(table, seen, qvp_page_info, z, z);
    check!(table, seen, qvp_geometry, z, z);
    check!(table, seen, qvp_word_info, z, z, z);
    check!(table, seen, qvp_word_text_standard, z, z, z);
    check!(table, seen, qvp_word_signs, z, z, z, z);
    check!(table, seen, qvp_path_sign, z, z, z, z);
    check!(table, seen, qvp_ayah_info, z, z, z);
    check!(table, seen, qvp_line_info, z, z, z);
    check!(table, seen, qvp_decoration_info, z, z, z);
    check!(table, seen, qvp_find_word, z, z, z, z);
    check!(table, seen, qvp_target_words, z, z, z, z);
    check!(table, seen, qvp_page_line_spacing, z);
    check!(table, seen, qvp_page_grid, z, z);
    check!(table, seen, qvp_surah_count, z);
    check!(table, seen, qvp_surah_at, z, z, z);
    check!(table, seen, qvp_divisions, z, z, z);
    check!(table, seen, qvp_surah_headers, z, z, z);
    check!(table, seen, qvp_surah_headers_view, z, z, z);
    check!(table, seen, qvp_ayah_marks, z, z, z);
    check!(table, seen, qvp_ayah_marks_view, z, z, z);
    check!(table, seen, qvp_rosettes, z, z, z);
    check!(table, seen, qvp_sajdahs, z, z, z);
    check!(table, seen, qvp_ayah_keys, z, z, z);
    check!(table, seen, qvp_ayah_word_count, z, z, z, z);
    check!(table, seen, qvp_recite_map, z, z, z, z, z, z);
    check!(table, seen, qvp_word_label, z, z, z);
    check!(table, seen, qvp_ayah_label, z, z, z);
    check!(table, seen, qvp_page_label, z, z, z);
    check!(table, seen, qvp_page_label_with_atlas, z, z, z, z);
    check!(table, seen, qvp_passage_load, z, z, z, z, z);
    check!(table, seen, qvp_passage_load_basmalah, z, z, z);
    check!(table, seen, qvp_passage_load_ayah_mark, z, z, z, z);
    check!(table, seen, qvp_passage_free, z);
    check!(table, seen, qvp_passage_ayah_count, z);
    check!(table, seen, qvp_passage_ayah_text, z, z, z);
    check!(table, seen, qvp_passage_line_spacing, z);
    check!(table, seen, qvp_passage_layout, z, z, z);
    check!(table, seen, qvp_passage_rows, z, z, z);
    check!(table, seen, qvp_passage_words, z, z, z);
    check!(table, seen, qvp_passage_ayahs, z, z, z);
    check!(table, seen, qvp_passage_draw_list, z, z, z);
    check!(table, seen, qvp_passage_styled_draw_list, z, z, z, z, z);
    check!(table, seen, qvp_passage_placements, z, z, z);
    check!(table, seen, qvp_passage_dress, z, z, z);
    check!(table, seen, qvp_passage_undress, z);
    check!(table, seen, qvp_passage_dress_draw_list, z, z);
    check!(table, seen, qvp_passage_dress_outline, z, z, z);
    check!(table, seen, qvp_style_add, z, z, z, z, z);
    check!(table, seen, qvp_style_add_target, z, z, z, z, z);
    check!(table, seen, qvp_style_add_letters, z, z, z, z, z);
    check!(table, seen, qvp_style_remove, z, z);
    check!(table, seen, qvp_style_recolor, z, z, z, z);
    check!(table, seen, qvp_style_clear, z);
    check!(table, seen, qvp_style_clear_layer, z, z);
    check!(table, seen, qvp_style_default_color, z, z);
    check!(table, seen, qvp_style_hide, z, z);
    check!(table, seen, qvp_theme, z, z);
    check!(table, seen, qvp_style_handles, z, z, z);
    check!(table, seen, qvp_tick, z, z);
    check!(table, seen, qvp_colors, z);
    check!(table, seen, qvp_styled_paths, z, z, z);
    check!(table, seen, qvp_color_of, z, z);
    check!(table, seen, qvp_tajweed_load, z, z);
    check!(table, seen, qvp_tajweed_free, z);
    check!(table, seen, qvp_tajweed_header, z, z);
    check!(table, seen, qvp_tajweed_class_count, z);
    check!(table, seen, qvp_tajweed_class_color, z, z);
    check!(table, seen, qvp_tajweed_class_at, z, z, z, z);
    check!(table, seen, qvp_style_add_tajweed, z, z, z, z, z, z);
    check!(table, seen, qvp_tajweed_info, z, z);
    check!(table, seen, qvp_tajweed_class, z, z, z);
    check!(table, seen, qvp_tajweed_legend, z, z, z);
    check!(table, seen, qvp_tajweed_legend_classes, z, z, z, z);
    check!(table, seen, qvp_tajweed_text, z, z, z, z, z, z);
    check!(table, seen, qvp_text, z, z, z, z, z, z, z, z, z);
    check!(table, seen, qvp_search, z, z, z, z, z, z, z, z, z);
    check!(table, seen, qvp_arabic, z, z, z, z);
    check!(table, seen, qvp_citation, z, z, z, z);
    check!(table, seen, qvp_view_zoom_about, z, z, z, z, z, z, z);
    check!(table, seen, qvp_view_pan, z, z, z, z);
    check!(table, seen, qvp_view_clamp, z, z, z, z, z, z);
    check!(table, seen, qvp_view_anchor, z, z, z, z, z, z, z, z, z, z);
    check!(table, seen, qvp_view_to_layout, z, z, z, z, z);
    check!(table, seen, qvp_view_swipe, z, z, z, z);
    check!(table, seen, qvp_swipe_pages, z, z, z, z);
    check!(table, seen, qvp_zoom_mode, z, z, z, z, z);
    check!(table, seen, qvp_zoom_pinch, z, z, z, z, z, z, z, z);
    check!(table, seen, qvp_zoom_to_step, z, z, z, z, z, z);
    check!(table, seen, qvp_zoom_carried, z, z, z, z);
    check!(table, seen, qvp_zoom_at_step, z, z, z);
    check!(table, seen, qvp_zoom_is_zoomed, z, z, z);
    check!(table, seen, qvp_sideways_drag, z, z, z, z);
    check!(table, seen, qvp_zoom_spec, z, z, z, z);
    let listed: std::collections::BTreeSet<_> = table.keys().copied().collect();
    assert_eq!(listed, seen, "the table and the calls name other functions");
    // and the header has no function the calls leave out
    const HEADER: &str = include_str!("../include/qvp.h");
    for line in HEADER.lines().filter(|l| l.starts_with(|c: char| c.is_ascii_alphabetic())) {
        if let Some(name) = line.split('(').next().and_then(|d| d.split_whitespace().last()) {
            let name = name.trim_start_matches('*');
            assert!(!name.starts_with("qvp_") || seen.contains(name), "{name} is not called");
        }
    }
}

/// A panic in a call that lays a page out leaves it undressed, in the layout its spec gives, and
/// not with no layout, drawing nothing.
#[test]
fn a_page_keeps_a_layout_after_a_panic() {
    let Ok(bytes) = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../dist/pages/042.qvp")) else {
        assert!(std::env::var_os("QVP_REQUIRE_DATA").is_none(), "dist/pages/042.qvp is missing");
        return;
    };
    let set = qvp_core::qvp_format::testing::ornament_set().encode();
    // SAFETY: the handles are those the loads answer, the structs are zeroed or filled by the engine
    unsafe {
        let page = qvp_page_load(bytes.as_ptr(), bytes.len());
        let set = qvp_ornaments_load(set.as_ptr(), set.len());
        assert!(!page.is_null() && !set.is_null());
        let mut spec: QvpLayoutSpec = std::mem::zeroed();
        spec.struct_size = std::mem::size_of::<QvpLayoutSpec>() as u32;
        assert_eq!(qvp_layout_spec_default(&mut spec), 1);
        (spec.viewport_w, spec.viewport_h) = (390.0, 844.0);
        let mut dress: QvpDressSpec = std::mem::zeroed();
        dress.struct_size = std::mem::size_of::<QvpDressSpec>() as u32;
        assert_eq!(qvp_dress_spec_default(&mut dress), 1);
        dress.page_frame = qvp_core::qvp_format::testing::PAGE_FRAME;
        let mut plain: QvpLayout = std::mem::zeroed();
        qvp_layout(page, &spec, &mut plain);
        let size = |page| {
            let mut l: QvpLayout = std::mem::zeroed();
            assert_eq!(qvp_layout_current(page, &mut l), 1, "the page has a layout");
            (l.scale, l.content_h)
        };
        let printed = size(page);
        let mut info: QvpDressInfo = std::mem::zeroed();
        for at in [At::Start, At::End] {
            forced::panic_at(at);
            assert_eq!(qvp_dress(page, set, &dress), 0);
            assert!(told());
            assert_eq!(qvp_dress_info(page, &mut info), 0, "the page is not dressed");
            assert_eq!(size(page), printed);
            assert!(qvp_layout_draw_list(page, 0.0, 0.0, std::ptr::null_mut(), 0) > 0);
        }
        assert_eq!(qvp_dress(page, set, &dress), 1);
        forced::panic_at(At::End);
        qvp_undress(page);
        assert!(told());
        assert_eq!((qvp_dress_info(page, &mut info), size(page)), (0, printed));
        // a layout that panics answers zeros, as a refused one does, and the page keeps one
        let mut out: QvpLayout = std::mem::zeroed();
        forced::panic_at(At::Start);
        qvp_layout(page, &spec, &mut out);
        assert_eq!((out.scale, out.content_h, size(page)), (0.0, 0.0, printed));
        qvp_ornaments_free(set);
        qvp_page_free(page);
    }
}
