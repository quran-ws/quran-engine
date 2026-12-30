//! The two opening pages in a page frame: in the decorated frame of the print when the set
//! holds its file, and otherwise as one block in the middle of the ordinary frame.
//!
//! Needs dist/pages with ornaments.qvo. The decorated frames are read from `QVP_OPENING_DIR`,
//! which holds `ornaments.qvo` and the `opening-<style>.qvo` files built beside it from
//! quran-assets (`qvp-convert ornaments <assets> <out> --opening --style <style>`).
mod common;

use common::{ink_box, is_1405, of_kind, page, released_ornaments};
use qvp_core::qvp_format::ornaments::{Extra, OrnamentKind};
use qvp_core::*;
use std::sync::Arc;

/// Phone, tablet, wide, and a short screen.
const SCREENS: [(f32, f32); 4] = [(390.0, 844.0), (834.0, 1194.0), (1440.0, 900.0), (390.0, 600.0)];

fn spec(set: &Ornaments, style: &str) -> DressSpec {
    let st = set.styles().into_iter().find(|s| s.style == style).expect("the style");
    DressSpec {
        ayah_mark: st.ayah_mark.unwrap_or(NONE),
        surah_header: st.surah_header.unwrap_or(NONE),
        page_frame: st.page_frame.unwrap_or(NONE),
        margin_frame: st.margin_frame.unwrap_or(NONE),
        labels: LABELS_ALL,
        ..DressSpec::default()
    }
}

fn union(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}
const EMPTY: [f32; 4] = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];

/// The box in the view of the draws of one kind.
fn drawn(p: &Page, kind: OrnamentKind) -> [f32; 4] {
    let l = p.current_layout().unwrap();
    let places = l.placements();
    let dress = p.dress_of().unwrap();
    let boxes = dress.draws.iter().filter(|t| t.flags & 0xff == kind as u32).map(|t| {
        let under = places.get(t.placement as usize).copied().unwrap_or(Placement::IDENTITY);
        ink_box(p.dress_outline(t.outline).unwrap(), t, under)
    });
    let b = boxes.fold(EMPTY, union);
    [l.offset_x + b[0] * l.scale, l.offset_y + b[1] * l.scale, l.offset_x + b[2] * l.scale, l.offset_y + b[3] * l.scale]
}

/// The box in the view of the words of the page.
fn words_box(p: &Page) -> [f32; 4] {
    (0..p.data().words.len() as u32)
        .map(|w| {
            let (x0, y0, x1, y1) = p.word_bounds_view(w);
            [x0, y0, x1, y1]
        })
        .fold(EMPTY, union)
}

/// The box in the view of the paths the layout draws on printed line `line`, or on the others.
fn line_box(p: &Page, line: usize, on_it: bool) -> [f32; 4] {
    let l = p.current_layout().unwrap();
    let places = l.placements();
    let q = p.quant();
    let geom = p.geometry();
    p.layout_draw_list()
        .into_iter()
        .filter(|d| (geom.table[d.path as usize].line as usize == line) == on_it)
        .map(|d| {
            let b = p.data().paths[d.path as usize].bbox;
            let at = places[d.placement as usize];
            let (x0, y0) = at.apply(b.x0 as f32 / q, b.y0 as f32 / q);
            let (x1, y1) = at.apply(b.x1 as f32 / q, b.y1 as f32 / q);
            [l.offset_x + x0 * l.scale, l.offset_y + y0 * l.scale, l.offset_x + x1 * l.scale, l.offset_y + y1 * l.scale]
        })
        .fold(EMPTY, union)
}

/// The scale the words of the page are drawn at, against the printed page's.
fn text_scale(p: &Page) -> f32 {
    let l = p.current_layout().unwrap();
    l.word_placement(0, p.data().words[0].line_index as usize).ky
}

/// A tap on the middle of every word's ink answers as it does on the printed page, the word's
/// hit area holds it, and a highlight of the word lies over it.
fn words_are_reached(p: &mut Page, tag: &str) {
    let printed = page(p.page_number().into()).unwrap();
    let q = p.quant();
    let mut own = 0;
    for w in 0..p.data().words.len() as u32 {
        let (x0, y0, x1, y1) = p.word_bounds_view(w);
        let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let b = p.data().words[w as usize].bbox;
        let middle = ((b.x0 + b.x1) as f32 / 2.0 / q, (b.y0 + b.y1) as f32 / 2.0 / q);
        let as_printed = printed.hit_test(middle.0, middle.1, &HitOptions::default()).map(|h| h.word);
        let hit = p.hit_test_view(cx, cy, &HitOptions::default()).map(|h| h.word);
        assert_eq!(hit, as_printed, "{tag}: word {w}");
        own += usize::from(hit == Some(w));
        let areas = p.hit_areas_view(0.6);
        let a = areas.iter().find(|a| a.word == w).expect("an area");
        assert!(a.ink_x0 >= x0 - 0.5 && a.ink_x1 <= x1 + 0.5 && a.x0 <= cx && cx <= a.x1, "{tag}: area of {w}");
        let handle = p.highlight(&Target::Word(w), HighlightStyle { transition_ms: 0, ..HighlightStyle::default() });
        let boxes = p.highlight_boxes_view();
        let over = boxes.iter().any(|b| b.x0 <= cx && cx <= b.x1 && b.y0 <= cy && cy <= b.y1);
        assert!(over, "{tag}: highlight of word {w} is not on it: {boxes:?}");
        p.remove_highlight(handle);
    }
    // a few short words lie under a neighbour's mark
    assert!(own * 10 >= p.data().words.len() * 9, "{tag}: {own}");
}

#[test]
fn an_opening_page_is_one_block_in_the_middle_of_the_ordinary_frame() {
    let Some(set) = released_ornaments() else { return };
    let (Some(mut one), Some(mut two), Some(mut three)) = (page(1), page(2), page(3)) else { return };
    let frames = set.styles().into_iter().filter(|s| s.page_frame.is_some()).map(|s| s.style.to_owned());
    for style in frames.collect::<Vec<_>>() {
        for ((w, h), fill_height) in SCREENS.into_iter().flat_map(|s| [(s, false), (s, true)]) {
            let layout = LayoutSpec { viewport_w: w, viewport_h: h, fill_height, ..LayoutSpec::default() };
            three.dress(&set, &spec(&set, &style)).unwrap();
            three.layout(&layout);
            let (frame3, size3) = (drawn(&three, OrnamentKind::PageFrame), three.current_layout().unwrap().content_h);
            let mut scales = Vec::new();
            for p in [&mut one, &mut two] {
                let tag = format!("{style} page {} {w}x{h} fill {fill_height}", p.page_number());
                p.dress(&set, &spec(&set, &style)).unwrap();
                p.layout(&layout);
                let frame = drawn(p, OrnamentKind::PageFrame);
                let l = p.current_layout().unwrap();
                // the frame of page 3, in its place
                assert!(frame.iter().zip(frame3).all(|(a, b)| (a - b).abs() < 0.6), "{tag}: {frame:?} {frame3:?}");
                assert!((l.content_h - size3).abs() < 0.5, "{tag}");
                let opening = [
                    l.offset_x + l.laid_left * l.scale,
                    l.laid_top * l.scale + l.offset_y,
                    l.offset_x + (l.laid_left + l.laid_width) * l.scale,
                    l.offset_y + (l.laid_top + l.laid_height) * l.scale,
                ];
                // the band and everything on the page, as one block
                let title = p.surah_headers()[0].line as usize;
                let band = drawn(p, OrnamentKind::SurahHeader);
                let text = union(line_box(p, title, false), drawn(p, OrnamentKind::AyahMark));
                let block = union(band, text);
                assert!(block[1] >= opening[1] && block[3] <= opening[3], "{tag}: {block:?} in {opening:?}");
                assert!(block[0] >= frame[0] && block[2] <= frame[2], "{tag}: {block:?} in {frame:?}");
                let off = (block[1] + block[3]) / 2.0 - (frame[1] + frame[3]) / 2.0;
                assert!(off.abs() <= 0.01 * (frame[3] - frame[1]), "{tag}: {off} px off the middle of the frame");
                // a row's air between the band and the first line, not the printed hole
                let air = text[1] - band[3];
                assert!(air > 0.0 && air < 0.8 * l.line_spacing * l.scale, "{tag}: {air} px under the band");
                assert!(text_scale(p) > 1.25, "{tag}: {}", text_scale(p));
                scales.push(text_scale(p));
                words_are_reached(p, &tag);
            }
            assert!((scales[0] - scales[1]).abs() < 1e-3, "{style} {w}x{h}: {scales:?}");
        }
    }
}

#[test]
fn without_a_frame_pages_1_and_2_are_as_printed() {
    let Some(set) = released_ornaments() else { return };
    let Some(mut p) = page(1) else { return };
    let mark = of_kind(&set, OrnamentKind::AyahMark)[0];
    let layout = LayoutSpec { viewport_w: 390.0, viewport_h: 844.0, ..LayoutSpec::default() };
    let bare = p.layout(&layout).clone();
    p.dress(&set, &DressSpec { ayah_mark: mark, labels: LABELS_ALL, ..DressSpec::default() }).unwrap();
    let l = p.layout(&layout);
    let shifts = |dy: &[f32]| dy.iter().map(|v| v - dy[0]).collect::<Vec<_>>();
    assert_eq!(shifts(&l.line_dy), shifts(&bare.line_dy));
    assert!(l.groups.iter().all(|g| g.kx == 1.0 && g.ky == 1.0 && g.dx == 0.0));
}

/// The set with the decorated frame of `style`, from `QVP_OPENING_DIR`.
fn with_opening(style: &str) -> Option<Arc<Ornaments>> {
    let dir = std::env::var("QVP_OPENING_DIR").ok()?;
    let mut set = Ornaments::load(&std::fs::read(format!("{dir}/ornaments.qvo")).unwrap()).unwrap();
    set.add(&std::fs::read(format!("{dir}/opening-{style}.qvo")).ok()?).unwrap();
    Some(Arc::new(set))
}

#[test]
fn an_opening_page_wears_the_frame_of_the_print() {
    if std::env::var("QVP_OPENING_DIR").is_err() {
        eprintln!("skip: set QVP_OPENING_DIR to test the decorated frames");
        return;
    }
    let (Some(mut one), Some(mut two), Some(mut three)) = (page(1), page(2), page(3)) else { return };
    let styles = [
        "mushaf-douri",
        "mushaf-hafs-adi",
        "mushaf-hafs-madinah-1405",
        "mushaf-hafs-madinah-1405-coloured",
        "mushaf-hafs-madinah-kabir",
        "mushaf-hafs-madinah-mumtaza",
        "mushaf-hafs-madinah-mumtaza-1414",
        "mushaf-qalon",
        "mushaf-shubah",
        "mushaf-sousi",
        "mushaf-warsh",
    ];
    for style in styles {
        let set = with_opening(style).expect("the opening file of every style");
        // a style with no page frame of its own is worn by naming a frame of the style
        if !set.styles().iter().any(|s| s.style == style && s.page_frame.is_some()) {
            continue;
        }
        let index = of_kind(&set, OrnamentKind::OpeningFrame)[0];
        let Extra::Opening(frame) = &set.set().ornaments[index as usize].extra else { panic!("a frame") };
        // the places of the print hold for the page they were measured on
        let by_print = |number: u8| {
            let print = frame.prints.iter().find(|p| p.page == number);
            print.is_some_and(|p| (p.source[0] < 62.0 || p.source[1] < 190.0) == is_1405())
        };
        for (w, h) in SCREENS {
            let layout = LayoutSpec { viewport_w: w, viewport_h: h, ..LayoutSpec::default() };
            three.dress(&set, &spec(&set, style)).unwrap();
            three.layout(&layout);
            let box3 = drawn(&three, OrnamentKind::PageFrame);
            let mut scales = Vec::new();
            for p in [&mut one, &mut two] {
                let number = p.page_number() as usize;
                let tag = format!("{style} page {number} {w}x{h}");
                p.dress(&set, &spec(&set, style)).unwrap();
                p.layout(&layout);
                let d = p.dress_of().unwrap();
                let of = |k: OrnamentKind| d.draws.iter().filter(|t| t.flags & 0xff == k as u32).count();
                assert!(of(OrnamentKind::OpeningFrame) > 0, "{tag}");
                assert_eq!(of(OrnamentKind::PageFrame) + of(OrnamentKind::SurahHeader), 0, "{tag}");
                // the drawing is no wider than the frame of page 3 and no taller than the page,
                // and as large as that allows: it reaches that frame's outer line at the sides,
                // or the top and bottom of the page with its labels
                let art = drawn(p, OrnamentKind::OpeningFrame);
                let slack = 0.01 * (box3[3] - box3[1]);
                let (top, bottom) = (0.0, p.current_layout().unwrap().content_h);
                assert!(art[0] >= box3[0] - slack && art[2] <= box3[2] + slack, "{tag}: {art:?} {box3:?}");
                assert!(art[1] >= top - slack && art[3] <= bottom + slack, "{tag}: {art:?} {bottom}");
                let sides = (art[0] - box3[0]).abs() < slack && (art[2] - box3[2]).abs() < slack;
                let ends = art[3] - art[1] >= box3[3] - box3[1] - slack;
                assert!(sides || ends, "{tag}: {art:?} is smaller than its box {box3:?} on {bottom}");
                // the windows of the drawing, in the view
                let l = p.current_layout().unwrap();
                let first = d.draws.iter().find(|t| t.flags & 0xff == OrnamentKind::OpeningFrame as u32).unwrap();
                assert_eq!(first.n_stops, 0, "{tag}: the first draw is a flat one");
                let [s, _, _, _, x, y] = first.transform;
                let window = |[wx, wy, ww, wh]: [f32; 4]| {
                    let at = |v: f32, o: f32, off: f32| off + (s * v + o) * l.scale;
                    [
                        at(wx, x, l.offset_x),
                        at(wy, y, l.offset_y),
                        at(wx + ww, x, l.offset_x),
                        at(wy + wh, y, l.offset_y),
                    ]
                };
                let title = p.surah_headers()[0].line as usize;
                // The windows as traced are rectangles inside round openings, and the print's
                // own lines reach past them: what the print places is held to the print, not
                // to the window.
                let past = 0.001 * (art[3] - art[1]);
                let inside = |ink: [f32; 4], slot: [f32; 4], what: &str| {
                    let w = window(slot);
                    assert!(
                        ink[0] >= w[0] - past
                            && ink[1] >= w[1] - past
                            && ink[2] <= w[2] + past
                            && ink[3] <= w[3] + past,
                        "{tag}: the {what} {ink:?} out of its window {w:?}"
                    );
                };
                if !by_print(number as u8) {
                    inside(line_box(p, title, false), frame.text[number - 1], "text");
                    inside(line_box(p, title, true), frame.name[number - 1], "name");
                }
                let words = words_box(p);
                assert!(
                    words[2] - words[0] > 0.6 * (window(frame.text[number - 1])[2] - window(frame.text[number - 1])[0])
                );
                scales.push(text_scale(p));
                words_are_reached(p, &tag);
            }
            assert!((scales[0] / scales[1] - 1.0).abs() < 0.06, "{style}: {scales:?}");
            // once the text is reflowed it leaves the drawing for the ordinary frame
            let zoomed = LayoutSpec { reflow: Some(ReflowSpec { zoom: 1.5, ..ReflowSpec::default() }), ..layout };
            one.layout(&zoomed);
            let d = one.dress_of().unwrap();
            assert!(d.draws.iter().any(|t| t.flags & 0xff == OrnamentKind::PageFrame as u32), "{style}");
            assert!(!d.draws.iter().any(|t| t.flags & 0xff == OrnamentKind::OpeningFrame as u32), "{style}");
        }
    }
}

/// The middle of every line of text on the two pages as the print has it, as a share of the
/// height of the drawing from its top: measured on scans of the printed mushafs, each laid over
/// the drawing traced from it.
#[test]
fn the_lines_stand_where_the_print_has_them() {
    if std::env::var("QVP_OPENING_DIR").is_err() {
        eprintln!("skip: set QVP_OPENING_DIR to test the decorated frames");
        return;
    }
    #[rustfmt::skip]
    let print: [(&str, [&[f32]; 2]); 6] = [
        ("mushaf-hafs-adi", [&[0.3879, 0.4297, 0.4672, 0.5064, 0.543, 0.5858, 0.6221], &[0.4251, 0.4659, 0.5056, 0.5444, 0.5817, 0.6222]]),
        ("mushaf-hafs-madinah-1405", [&[0.3724, 0.417, 0.4568, 0.5003, 0.5465, 0.5892, 0.6308], &[0.4081, 0.4523, 0.4961, 0.5372, 0.5815, 0.6276]]),
        ("mushaf-hafs-madinah-mumtaza", [&[0.376, 0.4202, 0.4599, 0.5014, 0.54, 0.5854, 0.6238], &[0.4157, 0.4591, 0.5011, 0.5423, 0.5818, 0.6247]]),
        ("mushaf-hafs-madinah-1405-coloured", [&[0.3859, 0.4266, 0.4636, 0.501, 0.5421, 0.58, 0.6182], &[0.4197, 0.4572, 0.4952, 0.5296, 0.5662, 0.6064]]),
        ("mushaf-hafs-madinah-mumtaza-1414", [&[0.3725, 0.4166, 0.4562, 0.4993, 0.5441, 0.5865, 0.6278], &[0.4122, 0.456, 0.4986, 0.5388, 0.5811, 0.6257]]),
        ("mushaf-hafs-madinah-kabir", [&[0.386, 0.4272, 0.464, 0.5026, 0.5386, 0.5807, 0.6164], &[0.4224, 0.4626, 0.5017, 0.5398, 0.5765, 0.6163]]),
    ];
    for (style, pages) in print {
        // the prints of 1405 and 1414 hold the pages of 1405, the others the pages of 1441
        if (style.contains("-1405") || style.ends_with("-1414")) != is_1405() {
            continue;
        }
        let set = with_opening(style).expect("the opening file of every style");
        // the coloured drawing is worn as the 1405 style
        let style = style.trim_end_matches("-coloured");
        for (number, want) in (1..).zip(pages) {
            let Some(mut p) = page(number) else { return };
            p.dress(&set, &spec(&set, style)).unwrap();
            p.layout(&LayoutSpec { viewport_w: 780.0, viewport_h: 1300.0, ..LayoutSpec::default() });
            let art = drawn(&p, OrnamentKind::OpeningFrame);
            let mut lines = std::collections::BTreeMap::new();
            for w in 0..p.data().words.len() as u32 {
                let (_, y0, _, y1) = p.word_bounds_view(w);
                let e = lines.entry(p.data().words[w as usize].line_index).or_insert([y0, y1]);
                *e = [e[0].min(y0), e[1].max(y1)];
            }
            assert_eq!(lines.len(), want.len(), "{style} page {number}");
            for (line, (b, want)) in lines.values().zip(want).enumerate() {
                let at = ((b[0] + b[1]) / 2.0 - art[1]) / (art[3] - art[1]);
                assert!((at - want).abs() <= 0.01, "{style} page {number} line {line}: {at} against {want}");
            }
        }
    }
}

/// Two fingers on a word of an opening page: magnifying keeps the drawing and the word, and the
/// step that lays the page out again leaves the drawing for the ordinary frame with the word
/// still in sight under the fingers, bigger by that step and no more. Closing them brings the
/// drawing back.
#[test]
fn a_pinch_on_an_opening_page_holds_the_word() {
    if std::env::var("QVP_OPENING_DIR").is_err() {
        eprintln!("skip: set QVP_OPENING_DIR to test the decorated frames");
        return;
    }
    let styles = ["mushaf-hafs-adi", "mushaf-hafs-madinah-mumtaza", "mushaf-hafs-madinah-1405"];
    for (style, (w, h), number) in styles.into_iter().flat_map(|s| {
        [(390.0, 844.0), (834.0, 1194.0), (1440.0, 900.0)].into_iter().flat_map(move |v| [(s, v, 1), (s, v, 2)])
    }) {
        let set = with_opening(style).expect("the opening file of every style");
        let Some(mut p) = page(number) else { return };
        p.dress(&set, &spec(&set, style)).unwrap();
        let layout = LayoutSpec { viewport_w: w, viewport_h: h, ..LayoutSpec::default() };
        let framed =
            |p: &Page| p.dress_of().unwrap().draws.iter().any(|t| t.flags & 0xff == OrnamentKind::OpeningFrame as u32);
        let tall = |p: &Page, word: u32| {
            let (_, y0, _, y1) = p.word_bounds_view(word);
            y1 - y0
        };
        p.layout(&layout);
        let first = p.zoom_steps(&layout)[0];
        for word in 0..p.data().words.len() as u32 {
            let tag = format!("{style} page {number} {w}x{h} word {word}");
            p.layout(&layout);
            let (x0, y0, x1, y1) = p.word_bounds_view(word);
            // the reader has scrolled the word to the middle of the screen, as far as the page goes
            let (middle, before) = (((x0 + x1) / 2.0, (y0 + y1) / 2.0), y1 - y0);
            let start = p.view_anchor(View::default(), word, (0.5, 0.5), (middle.0, h / 2.0), (w, h));
            let focal = (middle.0 + start.offset_x, middle.1 + start.offset_y);
            // a few short words lie under a neighbour's mark, and there the neighbour is held
            let lx = p.view_to_layout(start, focal.0, focal.1);
            let held_word = p.hit_test_view(lx.0, lx.1, &HitOptions::default()).expect("a word").word;
            if held_word != word {
                continue;
            }

            let magnify = Zoom { mode: ZoomMode::Magnify, ..Zoom::default() };
            let c = p.zoom_pinch(&layout, magnify, start, 1.8, focal);
            assert!(!c.relaid && framed(&p), "{tag}");
            let at = p.view_to_layout(c.view, focal.0, focal.1);
            let fit = p.current_layout().unwrap().fit_scale.max(1e-4);
            assert!(c.view.scale > 1.7 * fit, "{tag}: {}", c.view.scale);
            assert!(at.0 >= x0 - 1.0 && at.0 <= x1 + 1.0 && at.1 >= y0 - 1.0 && at.1 <= y1 + 1.0, "{tag}: {at:?}");

            let c = p.zoom_pinch(&layout, Zoom::default(), start, first * 1.05, focal);
            assert!(c.relaid && c.zoom.step == 1 && !framed(&p), "{tag}");
            let grew = tall(&p, word) * c.view.scale / before;
            // In the frame of another mushaf the words can stand smaller than a page at zoom 1,
            // which is the smallest a page is laid out at again, so the step grows them more.
            let own = style.ends_with("-1405") == is_1405();
            let most = if own { first * 1.2 } else { 1.8 };
            assert!((1.15..=most).contains(&grew), "{tag}: {grew}");
            let (nx0, ny0, nx1, ny1) = p.word_bounds_view(word);
            let l = p.current_layout().unwrap();
            let (top, bottom) = (ny0 * c.view.scale + c.view.offset_y, ny1 * c.view.scale + c.view.offset_y);
            let (left, right) = (nx0 * c.view.scale + c.view.offset_x, nx1 * c.view.scale + c.view.offset_x);
            assert!(
                top >= -1.0 && bottom <= h + 1.0 && left >= -1.0 && right <= w + 1.0,
                "{tag}: {left} {top} {right} {bottom}"
            );
            // the word is under the fingers, unless the page is at its end and can go no further
            let ends = [0.0, (h - l.content_h * c.view.scale).min(0.0)];
            let held = top - 1.0 <= focal.1 && focal.1 <= bottom + 1.0;
            assert!(
                held || ends.iter().any(|e| (c.view.offset_y - e).abs() < 1.0) || l.content_h * c.view.scale <= h,
                "{tag}: {top}..{bottom} for {focal:?}"
            );

            let back = p.zoom_pinch(&layout, c.zoom, c.view, 1.0 / (first * 1.1), focal);
            assert!(back.relaid && back.zoom.step == 0 && framed(&p), "{tag}");
        }
    }
}
