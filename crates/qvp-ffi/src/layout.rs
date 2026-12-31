//! Layout: lay the page out for a viewport and read what the layout draws, and where.

use crate::abi::{caught, fill, fill_with, guard, guard_or, read_spec, LAYOUT_BUF};
use crate::convert::placement;
use crate::types::*;
use crate::view::QvpView;
use qvp_core::*;

/// The engine's spec from the C one. `None` for a null pointer or a `struct_size` too small.
pub(crate) unsafe fn layout_spec(spec: *const QvpLayoutSpec) -> Option<LayoutSpec> {
    let s = read_spec(spec)?;
    Some(LayoutSpec {
        viewport_w: s.viewport_w,
        viewport_h: s.viewport_h,
        pad_top: s.pad_top,
        pad_bottom: s.pad_bottom,
        pad_left: s.pad_left,
        pad_right: s.pad_right,
        line_spacing: s.line_spacing,
        fill_height: s.fill_height != 0,
        grid_lines: s.grid_lines,
        crop_left: s.crop_left,
        crop_right: s.crop_right,
        max_aspect_slack: s.max_aspect_slack,
        banner_zoom: s.banner_zoom,
        surah_header_frames: s.surah_header_frames != 0,
        keep_surround: s.keep_surround != 0,
        // The reflow knobs reach the core on a printed page too. A zoom of 1 or less lays the page
        // out as printed, and the knobs are what the zoom control reflows it with when a pinch
        // leaves the print, so a host's fill holds from the first step.
        reflow: Some(qvp_core::ReflowSpec {
            zoom: s.reflow_zoom.max(0.0),
            fill: match s.reflow_fill {
                0 => qvp_core::Fill::Ragged,
                1 => qvp_core::Fill::Justified,
                2 => qvp_core::Fill::Centered,
                _ => qvp_core::ReflowSpec::default().fill,
            },
            breaks: match s.reflow_breaks {
                0 => qvp_core::Breaks::Greedy,
                1 => qvp_core::Breaks::Even,
                2 => qvp_core::Breaks::Fitted,
                3 => qvp_core::Breaks::Printed,
                _ => qvp_core::ReflowSpec::default().breaks,
            },
            gaps: if s.reflow_gaps == 0 { qvp_core::GapMode::Printed } else { qvp_core::GapMode::Uniform },
            relax: if s.reflow_relax < 0.0 { qvp_core::defaults::REFLOW_RELAX } else { s.reflow_relax.min(1.0) },
            word_gap: if s.reflow_word_gap > 0.0 { s.reflow_word_gap } else { 1.0 },
            // 0 is the default; a negative value reaches the core as it is, which reads any
            // value at or below 0 as no cap.
            max_stretch: if s.reflow_max_stretch == 0.0 {
                qvp_core::defaults::REFLOW_MAX_STRETCH
            } else {
                s.reflow_max_stretch
            },
        }),
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_layout(page: *mut Page, spec: *const QvpLayoutSpec, out: *mut QvpLayout) {
    let done = caught(|| {
        let Some(s) = layout_spec(spec) else {
            // refused: a layout of zeros, with no lines, and the page keeps the one it has
            std::ptr::write_bytes(out, 0, 1);
            return;
        };
        let l = (*page).layout(&s);
        *out = read_layout(l);
    });
    // a panic answers as a refusal does
    if done.is_none() && !out.is_null() {
        std::ptr::write_bytes(out, 0, 1);
    }
}

/// The layout the page already has, without computing one: what a host reads after a call that
/// laid the page out itself, such as the zoom control. Zero when the page has no layout yet.
#[no_mangle]
pub unsafe extern "C" fn qvp_layout_current(page: *const Page, out: *mut QvpLayout) -> u32 {
    guard(|| match (*page).current_layout() {
        Some(l) => {
            *out = read_layout(l);
            1
        }
        None => 0,
    })
}

unsafe fn read_layout(l: &qvp_core::Layout) -> QvpLayout {
    {
        // reflowed: the slots are the rows, and a printed line has no shift of its own
        let n = if l.is_reflowed() { l.line_slots.len() } else { l.line_dy.len() };
        let mut buf = Vec::with_capacity(n * 3);
        for i in 0..n {
            buf.push(l.line_dy.get(i).copied().unwrap_or(0.0));
            buf.push(l.line_slots[i].0);
            buf.push(l.line_slots[i].1);
        }
        let lines = buf.as_ptr();
        let n_lines = n as u32;
        let res = QvpLayout {
            scale: l.scale,
            offset_x: l.offset_x,
            offset_y: l.offset_y,
            content_w: l.content_w,
            content_h: l.content_h,
            line_spacing: l.line_spacing,
            n_lines,
            lines,
            fit_scale: l.fit_scale,
            fit_x: l.fit_x,
            fit_y: l.fit_y,
            reflowed: l.is_reflowed() as u32,
            n_rows: l.reflow.as_ref().map(|r| r.row_band.len() as u32).unwrap_or(0),
        };
        LAYOUT_BUF.with(|b| *b.borrow_mut() = buf);
        res
    }
}
/// Where each group of paths is placed: `n × {dx, dy, kx, ky}`, a point `p` of the group
/// being drawn at `(kx·p.x + dx, ky·p.y + dy)` in page units, before the layout's scale and
/// offset. Without reflow there is one group per printed line; with it, one per word then one
/// per decoration. Returns the number of groups, or the count needed when `cap` is too small.
#[no_mangle]
pub unsafe extern "C" fn qvp_layout_groups(page: *const Page, out: *mut f32, cap: u32) -> u32 {
    guard(|| {
        let Some(l) = (*page).current_layout() else { return 0 };
        fill_with(out.cast(), cap, l.groups.iter().map(placement))
    })
}
/// Paths to draw a second time, at another placement: `n × {first_path, n_paths, dx, dy, kx,
/// ky}` as floats, the first two whole numbers. A sajdah line whose words ended up on two rows
/// is drawn over each of them. Returns the number of repeats, or the count needed.
#[no_mangle]
pub unsafe extern "C" fn qvp_layout_repeats(page: *const Page, out: *mut f32, cap: u32) -> u32 {
    guard(|| {
        let Some(flow) = (*page).current_layout().and_then(|l| l.reflow.as_ref()) else { return 0 };
        fill_with(
            out.cast(),
            cap,
            flow.repeats.iter().map(|r| {
                let p = &r.placement;
                [r.first_path as f32, r.n_paths as f32, p.dx, p.dy, p.kx, p.ky]
            }),
        )
    })
}
/// The group of every path, for [`qvp_layout_groups`]. Empty without reflow, where a path's
/// group is its line (`qvp_path_line`). Returns the number of paths, or the count needed.
#[no_mangle]
pub unsafe extern "C" fn qvp_layout_path_groups(page: *const Page, out: *mut u32, cap: u32) -> u32 {
    guard(|| {
        let Some(l) = (*page).current_layout() else { return 0 };
        fill(out, cap, &l.path_group)
    })
}
/// Paths the current layout does not draw: sheet furniture, and a native surah frame once
/// the page has reflowed. Returns how many, or the count needed.
#[no_mangle]
pub unsafe extern "C" fn qvp_layout_omitted_paths(page: *const Page, out: *mut u32, cap: u32) -> u32 {
    guard(|| {
        let Some(l) = (*page).current_layout() else { return 0 };
        fill(out, cap, &l.omitted_paths)
    })
}
/// Everything the current layout draws, in drawing order: `{path, placement}` pairs indexing
/// `qvp_layout_placements`. Omitted paths never appear and a repeated one appears twice, so one
/// loop draws any page. Returns the number of pairs, or the count needed.
///
/// `band_top`/`band_bottom` hold it to a band of the laid-out page, in viewport px: what keeps
/// a reflowed page smooth, since it is taller than the screen on purpose. `band_bottom` at or
/// below `band_top` means the whole page.
#[no_mangle]
pub unsafe extern "C" fn qvp_layout_draw_list(
    page: *const Page,
    band_top: f32,
    band_bottom: f32,
    out: *mut u32,
    cap: u32,
) -> u32 {
    guard(|| {
        if page.is_null() {
            return 0;
        }
        let band = (band_bottom > band_top).then_some((band_top, band_bottom));
        let page = refreshed(page);
        // The list a count call built is the one this fill copies.
        page.with_layout_draw_list(band, |list| fill_with(out.cast(), cap, list.iter().map(|d| [d.path, d.placement])))
    })
}

/// Counts up when the draw list can change while the layout and the band stay the same: a
/// cut path starts or stops drawing its pieces, or a letter layer is attached. A host keys a
/// cached draw list on it. 0 for a NULL page.
#[no_mangle]
pub unsafe extern "C" fn qvp_layout_draw_revision(page: *const Page) -> u32 {
    guard(|| if page.is_null() { 0 } else { refreshed(page).draw_revision() })
}

/// The page with every pending rule change applied when it has a letter layer, so the swap
/// state and the draw revision answer for every change made so far, as `qvp_colors` does.
///
/// A page with no layer is not touched: its draw list does not depend on the rules, and a
/// refresh would start a pending transition at the last tick's time, so a fade added before
/// the next `qvp_tick` would end before it is seen. Such a page behaves exactly as before the
/// letter layer existed.
///
/// The header keeps these calls' `const QvpPage*`: the page is the one `qvp_page_load` made
/// mutable, and the header's thread rule (one thread at a time per page) means no other call
/// holds it. The refresh does nothing when no rule or state changed since the last one.
pub(crate) unsafe fn refreshed<'a>(page: *const Page) -> &'a Page {
    if !(*page).has_letters() {
        return &*page;
    }
    let page = &mut *page.cast_mut();
    page.refresh_display();
    page
}

/// The band of the current layout a host keeps drawn, in layout px: the space of
/// `qvp_layout_draw_list`'s band. `top` and `height` sit on the screen at
/// `view.offset_y + view.scale·y`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QvpInkBand {
    pub top: f32,
    pub height: f32,
}

/// Which band of the current layout to draw for a view and a viewport: the whole page when it
/// fits, otherwise two screens around the reader, with a top that moves in steps so a pan
/// inside one step redraws nothing. `max_height` and `max_pixels` are in viewport px: the
/// tallest band the host can draw (0 or less: `QVP_DEFAULT_MAX_INK_HEIGHT`), and how many
/// pixels, width × height, it keeps for one (0 or less: no limit), which never takes the band
/// below one screen. No screen, or a non-finite scale, height or offset, gives the whole page.
#[no_mangle]
pub unsafe extern "C" fn qvp_layout_ink_band(
    page: *const Page,
    view: *const QvpView,
    viewport_w: f32,
    viewport_h: f32,
    max_height: f32,
    max_pixels: f32,
    out: *mut QvpInkBand,
) {
    guard(|| {
        let b = (*page).layout_ink_band((*view).into(), viewport_w, viewport_h, max_height, max_pixels);
        *out = QvpInkBand { top: b.top, height: b.height };
    })
}

/// Every placement the current layout draws under: one per group, then one for each repeat.
/// Returns the number of placements, or the count needed.
#[no_mangle]
pub unsafe extern "C" fn qvp_layout_placements(page: *const Page, out: *mut f32, cap: u32) -> u32 {
    guard(|| {
        let Some(l) = (*page).current_layout() else { return 0 };
        fill_with(out.cast(), cap, l.placements_iter().map(|p| placement(&p)))
    })
}
/// The words of a reflowed row, in reading order. Returns the number of words on the row,
/// or the count needed when `cap` is too small; 0 when the page is not reflowed.
#[no_mangle]
pub unsafe extern "C" fn qvp_layout_row_words(page: *const Page, row: u32, out: *mut u32, cap: u32) -> u32 {
    guard(|| {
        let Some(flow) = (*page).current_layout().and_then(|l| l.reflow.as_ref()) else { return 0 };
        let Some(words) = flow.row_words.get(row as usize) else { return 0 };
        fill(out, cap, words)
    })
}
/// The row a word landed on in a reflowed layout, or `QVP_NONE`.
#[no_mangle]
pub unsafe extern "C" fn qvp_layout_word_row(page: *const Page, word: u32) -> u32 {
    guard_or(u32::MAX, || {
        (*page)
            .current_layout()
            .and_then(|l| l.reflow.as_ref())
            .and_then(|f| f.word_row.get(word as usize).copied())
            .unwrap_or(u32::MAX)
    })
}
/// The largest reflow `zoom` at which every word of the page still fits a row. A host clamps
/// its pinch to this; the sajdah line is not counted, it is drawn over a span of words.
#[no_mangle]
pub unsafe extern "C" fn qvp_reflow_max_zoom(page: *const Page, spec: *const QvpLayoutSpec) -> f32 {
    guard(|| {
        let Some(s) = layout_spec(spec) else { return 0.0 };
        (*page).reflow_max_zoom(&s.reflow.unwrap_or_default())
    })
}
/// The zoom each step of a reader's zoom control lands on for this page: the engine searches a
/// band around each nominal zoom for the one whose rows come out best. Writes up to `n_out`
/// zooms to `out`, rising, and returns how many it wrote. `nominals` null takes the engine's
/// own, `band` of 0 its own band. The printed page, zoom 1, is not among them.
#[no_mangle]
pub unsafe extern "C" fn qvp_zoom_levels(
    page: *mut Page,
    spec: *const QvpLayoutSpec,
    nominals: *const f32,
    n_nominals: u32,
    band: f32,
    out: *mut f32,
    n_out: u32,
) -> u32 {
    guard(|| {
        if page.is_null() || out.is_null() {
            return 0;
        }
        let Some(s) = layout_spec(spec) else { return 0 };
        let noms: &[f32] = if nominals.is_null() || n_nominals == 0 {
            &[]
        } else {
            std::slice::from_raw_parts(nominals, n_nominals as usize)
        };
        let levels = (*page).zoom_levels(&s, noms, band);
        let n = levels.len().min(n_out as usize);
        std::ptr::copy_nonoverlapping(levels.as_ptr(), out, n);
        n as u32
    })
}
/// The zoom each step of this page's zoom control lands on, lowest first, read from the table
/// the engine carries. Writes up to `n_out` and returns how many it wrote. Zoom 1, the printed
/// page, is the step every control starts from and is not among them.
#[no_mangle]
pub unsafe extern "C" fn qvp_zoom_steps(page: *mut Page, spec: *const QvpLayoutSpec, out: *mut f32, n_out: u32) -> u32 {
    guard(|| {
        if page.is_null() || out.is_null() {
            return 0;
        }
        let Some(s) = layout_spec(spec) else { return 0 };
        let steps = (*page).zoom_steps(&s);
        let n = steps.len().min(n_out as usize);
        std::ptr::copy_nonoverlapping(steps.as_ptr(), out, n);
        n as u32
    })
}
/// Every zoom the search considers for one step of a zoom control, with what its rows cost:
/// what `qvp_zoom_levels` picks the least of. Writes up to `n_out` pairs to `out_zoom` and
/// `out_cost` and returns how many it wrote. `floor` bounds the search from below, so a
/// generator can keep the steps apart; 0 takes the engine's own floor.
#[no_mangle]
pub unsafe extern "C" fn qvp_zoom_level_candidates(
    page: *mut Page,
    spec: *const QvpLayoutSpec,
    nominal: f32,
    band: f32,
    floor: f32,
    out_zoom: *mut f32,
    out_cost: *mut f32,
    n_out: u32,
) -> u32 {
    guard(|| {
        if page.is_null() || out_zoom.is_null() || out_cost.is_null() {
            return 0;
        }
        let Some(s) = layout_spec(spec) else { return 0 };
        let cand = (*page).zoom_level_candidates(&s, nominal, band, floor);
        let n = cand.len().min(n_out as usize);
        for (i, &(z, c)) in cand.iter().take(n).enumerate() {
            *out_zoom.add(i) = z;
            *out_cost.add(i) = c;
        }
        n as u32
    })
}
/// The `line_spacing` multiplier that makes the page fill the padded viewport of `spec` when
/// fitted to width; max <= 0 means unlimited. The padding is subtracted here, not by the host.
#[no_mangle]
pub unsafe extern "C" fn qvp_layout_line_spacing_to_fill(
    page: *const Page,
    spec: *const QvpLayoutSpec,
    max: f32,
) -> f32 {
    guard(|| {
        layout_spec(spec)
            .map_or(0.0, |s| (*page).line_spacing_to_fill(&s, if max <= 0.0 { f32::INFINITY } else { max }))
    })
}
/// The share of the padded viewport of `spec` left empty when the page is fitted to width.
#[no_mangle]
pub unsafe extern "C" fn qvp_layout_wasted_fraction(page: *const Page, spec: *const QvpLayoutSpec) -> f32 {
    guard(|| layout_spec(spec).map_or(0.0, |s| (*page).wasted_fraction(&s)))
}
/// The page's height laid out for `spec` at the printed pitch, in viewport px: `content_h` before
/// fill-height adds any leading, padding included. What a host asks before it sizes the canvas.
/// A border and labels are part of the page, so their height is in it.
#[no_mangle]
pub unsafe extern "C" fn qvp_layout_printed_height(page: *const Page, spec: *const QvpLayoutSpec) -> f32 {
    guard(|| layout_spec(spec).map_or(0.0, |s| (*page).printed_height(&s)))
}
/// out: x0,y0,x1,y1 in viewport px through the current layout
#[no_mangle]
pub unsafe extern "C" fn qvp_word_bounds_view(page: *const Page, word_index: u32, out: *mut f32) -> i32 {
    guard_or(0, || {
        if word_index as usize >= (*page).data().words.len() {
            return 0;
        }
        let (a, b, c, d) = (*page).word_bounds_view(word_index);
        *out = a;
        *out.add(1) = b;
        *out.add(2) = c;
        *out.add(3) = d;
        1
    })
}

/// Where the current layout put a decoration, as `dx, dy, kx, ky` like one entry of
/// `qvp_layout_placements`: on a printed page its line's shift, on a reflowed one the place its
/// own group landed. 0, and `out4` is left, with no layout, no such decoration, or one a reflow
/// leaves out.
#[no_mangle]
pub unsafe extern "C" fn qvp_decoration_placement(page: *const Page, decoration: u32, out4: *mut f32) -> u8 {
    guard(|| {
        if page.is_null() || out4.is_null() {
            return 0;
        }
        let Some(p) = (*page).decoration_placement(decoration) else { return 0 };
        out4.cast::<[f32; 4]>().write_unaligned([p.dx, p.dy, p.kx, p.ky]);
        1
    })
}
