//! Dressed pages in a reader, on the real page data: a border and the labels are part of the
//! page, inside its padding, on every page and every screen. The medallions stay inside a page
//! cropped to its words, and a band inside its column.
//!
//! Needs dist/pages from scripts/sync-test-data.sh, ornaments.qvo included. Skipped when the
//! data is missing unless QVP_REQUIRE_DATA is set. The sweep over the whole mushaf uses the
//! set of plain shapes, so it asks for the pages only.
mod common;

use common::{ink_box, of_kind, placement_of, plain_ornaments, released_ornaments};
use qvp_core::qvp_format::ornaments::*;
use qvp_core::qvp_format::testing::{MARGIN_FRAME, PAGE_FRAME, PLAQUED_FRAME, SURAH_HEADER};
use qvp_core::*;

/// Pages with medallions near both edges, the opening pages and pages with a surah name.
const PAGES: [u32; 5] = [1, 2, 50, 187, 604];

fn screen(w: f32, h: f32) -> LayoutSpec {
    LayoutSpec { viewport_w: w, viewport_h: h, ..LayoutSpec::default() }
}

/// The box a phone reader lays a page out in, its printed margins cut to the ink as the reader
/// crops them: the words' box, one unit out.
fn reader_spec(p: &Page) -> LayoutSpec {
    let ink = p.crop_bounds(&Target::Page, 1.0, true).expect("the page has words");
    LayoutSpec { fill_height: true, crop_left: ink.x0, crop_right: p.width() - ink.x1, ..screen(393.0, 700.0) }
}

/// The text box of a layout: left, top, right, bottom, in the space of the layout.
fn text_box(l: &Layout) -> [f32; 4] {
    [l.laid_left, l.laid_top, l.laid_left + l.laid_width, l.laid_top + l.laid_height]
}

/// The box of a page's own ink as laid out.
fn page_ink(p: &Page) -> [f32; 4] {
    let (l, q) = (p.current_layout().unwrap(), p.quant());
    let mut out = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    for w in &p.data().words {
        let g = l.groups[if l.path_group.is_empty() {
            w.line_index as usize
        } else {
            l.path_group[w.first_path as usize] as usize
        }];
        let b = w.bbox;
        let at = |x: i32, y: i32| (g.kx * x as f32 / q + g.dx, g.ky * y as f32 / q + g.dy);
        let ((x0, y0), (x1, y1)) = (at(b.x0, b.y0), at(b.x1, b.y1));
        out = [out[0].min(x0), out[1].min(y0), out[2].max(x1), out[3].max(y1)];
    }
    out
}

#[test]
fn every_medallion_stays_inside_the_cropped_page() {
    let Some(set) = released_ornaments() else { return };
    let marks = of_kind(&set, OrnamentKind::AyahMark);
    assert!(!marks.is_empty());
    for n in PAGES {
        let Some(mut p) = common::page(n) else { return };
        let spec = reader_spec(&p);
        let asked = p.width() - spec.crop_left - spec.crop_right;
        for &m in &marks {
            let style = &set.set().ornaments[m as usize].style;
            p.dress(&set, &DressSpec { ayah_mark: m, ..DressSpec::default() }).unwrap();
            let l = p.layout(&spec).clone();
            let [left, _, right, _] = text_box(&l);
            for t in &p.dress_of().unwrap().draws {
                let [x0, _, x1, _] = ink_box(p.dress_outline(t.outline).unwrap(), t, placement_of(&p, t));
                assert!(x0 >= left - 0.02 && x1 <= right + 0.02, "page {n} {style}: ink {x0}..{x1} in {left}..{right}");
            }
            // the crop gives way by the medallion's overhang, never more than a few units
            assert!(l.laid_width >= asked - 1e-3 && l.laid_width <= asked + 4.0, "page {n} {style}: {}", l.laid_width);
            // nothing grows the canvas or shrinks the ink
            assert!((l.content_w - 393.0).abs() < 1e-2 && l.fit_scale <= 1.0, "page {n} {style}");
        }
    }
}

#[test]
fn a_band_stays_inside_the_cropped_column() {
    let set = plain_ornaments();
    for n in PAGES {
        let Some(mut p) = common::page(n) else { return };
        if p.surah_headers().is_empty() {
            continue;
        }
        let spec = reader_spec(&p);
        for band_gap in [0.0, 5.0] {
            p.dress(&set, &DressSpec { surah_header: SURAH_HEADER, band_gap, ..DressSpec::default() }).unwrap();
            let l = p.layout(&spec).clone();
            let d = p.dress_of().unwrap();
            assert!(d.n_surah_headers > 0);
            let [left, _, right, _] = text_box(&l);
            for t in &d.draws {
                let [x0, _, x1, _] = ink_box(p.dress_outline(t.outline).unwrap(), t, placement_of(&p, t));
                let inside = x0 >= left + band_gap - 0.02 && x1 <= right - band_gap + 0.02;
                assert!(inside, "page {n} gap {band_gap}: {x0}..{x1} in {left}..{right}");
            }
        }
    }
}

/// Every page of the mushaf, with and without plaques and labels, on a phone, a tablet and a
/// wide screen, and zoomed: the text is inside its box, every label in its place and all of it on
/// the page. The text has one size and one height on every page, and it stands in the middle.
/// A mark in the margin moves it aside where the screen has no width to spare. The marks beside
/// one border are in a frame, and beside the other in their plain medallions.
#[test]
fn every_page_of_the_mushaf_stands_in_its_border() {
    if common::pages_dir().is_none() {
        return;
    }
    let screens = [
        LayoutSpec { fill_height: true, pad_top: 12.0, pad_left: 8.0, pad_right: 8.0, ..screen(390.0, 844.0) },
        LayoutSpec { fill_height: true, ..screen(820.0, 1180.0) },
        LayoutSpec { fill_height: true, max_aspect_slack: 1.15, ..screen(1920.0, 1080.0) },
        LayoutSpec {
            reflow: Some(ReflowSpec { zoom: 1.8, ..ReflowSpec::default() }),
            keep_surround: true,
            ..screen(390.0, 844.0)
        },
    ];
    let sweep = |from: u32| {
        let set = plain_ornaments();
        // the first page of this share: the top of its text, its scale and its height
        let mut seen: Vec<(u32, usize, [f32; 3])> = vec![];
        for n in (from..=604).step_by(8) {
            let mut p = common::page(n).unwrap();
            for (frame, margin_frame) in [(PAGE_FRAME, MARGIN_FRAME), (PLAQUED_FRAME, NONE)] {
                let spec = DressSpec {
                    page_frame: frame,
                    margin_frame,
                    surah_header: SURAH_HEADER,
                    labels: LABELS_ALL,
                    ..DressSpec::default()
                };
                p.dress(&set, &spec).unwrap();
                for (i, s) in screens.iter().enumerate() {
                    let l = p.layout(s).clone();
                    let name = format!("page {n}, frame {frame}, screen {i}");
                    let (text, ink) = (text_box(&l), page_ink(&p));
                    // a long line of the print may stand a little over the column
                    assert!(ink[0] >= text[0] - 5.0 && ink[2] <= text[2] + 5.0, "{name}: {ink:?} in {text:?}");
                    assert!(ink[1] >= text[1] - 6.0 && ink[3] <= text[3] + 6.0, "{name}: {ink:?} in {text:?}");
                    let d = p.dress_of().unwrap();
                    let [x, y, w, h] = d.view_box;
                    for t in d.draws.iter().filter(|t| t.n_stops == 0) {
                        let b = ink_box(p.dress_outline(t.outline).unwrap(), t, placement_of(&p, t));
                        let inside = b[0] >= x - 0.5 && b[1] >= y - 0.5 && b[2] <= x + w + 0.5 && b[3] <= y + h + 0.5;
                        assert!(inside, "{name}: {b:?} in {:?}", d.view_box);
                    }
                    let (right, bottom) = (l.offset_x + (x + w) * l.scale, l.offset_y + (y + h) * l.scale);
                    assert!(
                        l.offset_x + x * l.scale >= s.pad_left - 0.02 && l.offset_y + y * l.scale >= s.pad_top - 0.02
                    );
                    assert!(right <= l.content_w - s.pad_right + 0.02 && bottom <= l.content_h - s.pad_bottom + 0.02);
                    let labels = p.dress_labels();
                    assert_eq!(labels.is_empty(), n <= 2, "{name}");
                    for label in labels.iter().filter(|l| l.is_drawn) {
                        let (ink, place) = (label.ink, label.place);
                        assert!(ink[0] >= place[0] - 0.05 && ink[2] <= place[2] + 0.05, "{name}: {label:?}");
                        assert!(ink[1] >= place[1] - 0.05 && ink[3] <= place[3] + 0.05, "{name}: {label:?}");
                    }
                    if l.reflow.is_some() || n <= 2 {
                        continue;
                    }
                    let at = [l.offset_y + text[1] * l.scale, l.scale, l.content_h];
                    match seen.iter().find(|s| (s.0, s.1) == (frame, i)) {
                        Some(first) => {
                            let same = first.2.iter().zip(at).all(|(a, b)| (a - b).abs() < 1.0);
                            assert!(same, "{name}: the text stands at {at:?}, not at {:?}", first.2);
                        }
                        None => seen.push((frame, i, at)),
                    }
                    let off = l.offset_x + (text[0] + text[2]) / 2.0 * l.scale - l.content_w / 2.0;
                    let mark = labels.iter().find(|l| l.kind == PageLabelKind::MarginMark);
                    // away from the mark, and at most half of what the mark takes
                    let away = if n % 2 == 1 { -off } else { off };
                    // the free place of a mark is its whole medallion, or what a frame leaves of it
                    let share = if margin_frame == NONE { 0.7 } else { 0.9 };
                    let most = mark.map_or(0.0, |m| (m.place[2] - m.place[0]) * share);
                    let most = if i == 2 { 0.0 } else { most };
                    assert!(away > -0.1 && away < most + 0.1, "{name}: the text is {off} px off the middle");
                }
            }
        }
    };
    std::thread::scope(|s| (1..=8).for_each(|from| drop(s.spawn(move || sweep(from)))));
}

/// Every border of the release on the screens people read on: whole repeats at one scale, the
/// air around the text close to the air asked for, and a drawing small enough to paint.
#[test]
fn every_released_border_suits_every_screen() {
    let Some(set) = released_ornaments() else { return };
    let Some(bytes) = common::data("pages/003.qvp") else { return };
    // bytes 10 and 11 are `blank_top`, 0 on a page released before 1.0
    let states_blank = bytes[10..12] != [0, 0];
    let mut p = Page::load(&bytes).unwrap();
    let borders = of_kind(&set, OrnamentKind::PageFrame);
    assert!(borders.len() >= 8, "{} borders", borders.len());
    let screens = [
        (320.0, 568.0),
        (360.0, 800.0),
        (390.0, 844.0),
        (430.0, 932.0),
        (844.0, 390.0),
        (768.0, 1024.0),
        (1024.0, 1366.0),
        (1440.0, 900.0),
        (1920.0, 1080.0),
        (3440.0, 1440.0),
        (5120.0, 2880.0),
    ];
    for &i in &borders {
        let style = set.set().ornaments[i as usize].style.clone();
        for labels in [0, LABELS_ALL] {
            p.dress(&set, &DressSpec { page_frame: i, labels, ..DressSpec::default() }).unwrap();
            for (w, h) in screens {
                let name = format!("{style}, labels {labels}, {w}x{h}");
                let l = p.layout(&LayoutSpec { fill_height: true, max_aspect_slack: 1.15, ..screen(w, h) }).clone();
                let d = p.dress_of().unwrap();
                let border: Vec<_> =
                    d.draws.iter().filter(|t| t.flags & 0xff == OrnamentKind::PageFrame as u32).collect();
                // the flat layers share one matrix, the same in both directions but for the
                // height the print's own frame has against its pieces
                let m = border.iter().find(|t| t.n_stops == 0).unwrap().transform;
                let b = set.set().ornaments[i as usize].border().unwrap();
                let tall = m[3] / m[0];
                assert!((tall - b.height_scale()).abs() < 1e-5 && m[1] == 0.0 && m[2] == 0.0, "{name}: {m:?}");
                let (inner_x, inner_y) = (m[4] + b.inset * m[0], m[5] + b.inset * m[3]);
                let (beside, above) = (l.laid_left - inner_x, l.laid_top - inner_y);
                // On a page that states its blank, the border stands close above the writing, as
                // in print; on one released before 1.0 the air above is the air beside, as it was.
                let stated = states_blank;
                let close_above = if stated { 0.4..8.0 } else { 4.0..18.0 };
                assert!(
                    (4.0..18.0).contains(&beside) && close_above.contains(&above),
                    "{name}: air {beside} and {above}"
                );
                assert!(stated || (beside - above).abs() < 8.0, "{name}: air {beside} and {above}");
                assert!(border.len() < 1200, "{name}: {} draws", border.len());
                // the whole page is on the screen
                assert!(l.fit_scale * l.content_w <= w + 0.1 && l.fit_scale * l.content_h <= h + 0.1, "{name}");
                // and it uses it: one of the two directions is full
                let used = (l.fit_scale * l.content_w / w).max(l.fit_scale * l.content_h / h);
                assert!(used > 0.96, "{name}: {used}");
            }
            // the safe area beside a phone on its side takes nothing from the page
            let side = LayoutSpec { fill_height: true, max_aspect_slack: 1.15, pad_top: 12.0, ..screen(852.0, 393.0) };
            let size = |l: &Layout| l.scale * l.fit_scale;
            let free = size(p.layout(&side));
            let held = size(p.layout(&LayoutSpec { pad_left: 62.0, pad_right: 62.0, ..side }));
            assert!((held / free - 1.0).abs() < 1e-3, "{style}, labels {labels}: {held} for {free}");
        }
    }
}

/// Every margin frame of the release around every mark the mushafs print, in each lettering: the
/// words are inside the free place, the whole frame is on the page and clear of the border, and
/// the text has the size it has beside the plain medallions of that lettering.
#[test]
fn every_released_margin_frame_holds_every_mark() {
    let Some(set) = released_ornaments() else { return };
    let frames = of_kind(&set, OrnamentKind::MarginFrame);
    let borders = of_kind(&set, OrnamentKind::PageFrame);
    let letterings = of_kind(&set, OrnamentKind::Lettering);
    assert!(frames.len() >= 8, "{} margin frames", frames.len());
    if letterings.is_empty() {
        eprintln!("skip: ornaments.qvo has no lettering");
        return;
    }
    let sweep = |share: usize| {
        // what was seen of the marks: which, and in which lettering
        let mut seen = std::collections::BTreeSet::new();
        let phone = LayoutSpec { fill_height: true, ..screen(390.0, 844.0) };
        // pages 3 to 604 have labels, and a mark stands on about every second one
        for n in (3 + share as u32..=604).step_by(8) {
            let mut p = common::page(n).unwrap();
            for &lettering in &letterings {
                let spec = DressSpec { page_frame: borders[0], lettering, labels: LABELS_ALL, ..DressSpec::default() };
                p.dress(&set, &spec).unwrap();
                p.layout(&phone);
                let Some(plain) = p.dress_labels().into_iter().find(|l| l.kind == PageLabelKind::MarginMark) else {
                    continue;
                };
                if !seen.insert((plain.number, lettering)) {
                    continue;
                }
                let scale = p.current_layout().unwrap().scale;
                for &margin_frame in &frames {
                    let style = &set.set().ornaments[margin_frame as usize].style;
                    let name = format!("page {n}, mark {}, lettering {lettering}, {style}", plain.number);
                    p.dress(&set, &DressSpec { margin_frame, ..spec.clone() }).unwrap();
                    let l = p.layout(&phone).clone();
                    assert_eq!(l.scale, scale, "{name}: the text is as large as beside a plain medallion");
                    let mark = p.dress_labels().into_iter().find(|l| l.kind == PageLabelKind::MarginMark).unwrap();
                    let (ink, place) = (mark.ink, mark.place);
                    // the frame grows until the words just fit, so their box may be the place itself
                    let holds = ink[0] >= place[0] - 0.01 && ink[1] >= place[1] - 0.01;
                    let holds = holds && ink[2] <= place[2] + 0.01 && ink[3] <= place[3] + 0.01;
                    assert!(mark.is_drawn && holds, "{name}: {mark:?}");
                    let size = |b: [f32; 4]| [b[2] - b[0], b[3] - b[1]];
                    let same = size(ink).iter().zip(size(plain.ink)).all(|(a, b)| (a - b).abs() < 1e-2);
                    assert!(same, "{name}: the words are {:?}, not {:?}", size(ink), size(plain.ink));

                    let d = p.dress_of().unwrap();
                    let [x, y, w, h] = d.view_box;
                    let mut frame = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
                    let mut border = [f32::INFINITY, f32::NEG_INFINITY];
                    for t in d.draws.iter().filter(|t| t.n_stops == 0) {
                        let b = ink_box(p.dress_outline(t.outline).unwrap(), t, placement_of(&p, t));
                        if t.flags & 0xff == OrnamentKind::MarginFrame as u32 {
                            frame = [frame[0].min(b[0]), frame[1].min(b[1]), frame[2].max(b[2]), frame[3].max(b[3])];
                        } else if t.flags & 0xff == OrnamentKind::PageFrame as u32 {
                            border = [border[0].min(b[0]), border[1].max(b[2])];
                        }
                    }
                    let inside = frame[0] >= x - 0.5 && frame[1] >= y - 0.5;
                    let inside = inside && frame[2] <= x + w + 0.5 && frame[3] <= y + h + 0.5;
                    assert!(inside, "{name}: the frame {frame:?} in {:?}", d.view_box);
                    assert!(frame[0] > border[1] || frame[2] < border[0], "{name}: {frame:?} beside {border:?}");
                }
            }
        }
        seen
    };
    let seen: std::collections::BTreeSet<_> = std::thread::scope(|s| {
        let shares: Vec<_> = (0..8).map(|share| s.spawn(move || sweep(share))).collect();
        shares.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    // the quarters, a hizb, a juz and a sajdah at the least
    let marks: std::collections::BTreeSet<_> = seen.iter().map(|s| s.0).collect();
    assert!(marks.len() >= 6, "{marks:?}");
}

/// A border takes room from the text, and on no screen more than a third of its size: phones,
/// tablets and windows of every shape, a wide one and a tall one.
#[test]
fn every_released_border_leaves_the_text_its_size() {
    let Some(set) = released_ornaments() else { return };
    let Some(mut p) = common::page(3) else { return };
    for i in of_kind(&set, OrnamentKind::PageFrame) {
        let style = set.set().ornaments[i as usize].style.clone();
        for labels in [0, LABELS_ALL] {
            for w in [320.0, 430.0, 565.0, 700.0, 834.0, 1440.0] {
                for shape in 0..40 {
                    let h = w * (0.55 + 0.045 * shape as f32);
                    let spec = LayoutSpec { fill_height: true, max_aspect_slack: 1.15, ..screen(w, h) };
                    let mut size = |page_frame: u32| {
                        // a page with neither a border nor labels is a bare one
                        let worn = p.dress(&set, &DressSpec { page_frame, labels, ..DressSpec::default() }).is_some();
                        assert!(worn || (page_frame, labels) == (NONE, 0));
                        let l = p.layout(&spec);
                        l.scale * l.fit_scale
                    };
                    let share = size(i) / size(NONE);
                    assert!(share > 0.66, "{style}, labels {labels}, {w}x{h}: the text has {share} of its size");
                }
            }
        }
    }
}

/// A page dressed in a medallion and no border is placed as the undressed page, printed or
/// reflowed: the same fit and the same resting place at every zoom step. Page 264 in a phone
/// reader, the case where a reflowed page was once pushed hundreds of px to the left.
#[test]
fn a_page_dressed_without_a_border_is_placed_as_the_undressed_page() {
    let Some(set) = released_ornaments() else { return };
    let Some(mark) = set.set().find(OrnamentKind::AyahMark, "font-003-regular") else { return };
    let Some(mut p) = common::page(264) else { return };
    let base = LayoutSpec {
        // the reader's fill knobs; zoom 0 is the printed page
        reflow: Some(ReflowSpec { zoom: 0.0, fill: Fill::Justified, ..ReflowSpec::default() }),
        viewport_w: 370.0,
        ..reader_spec(&p)
    };
    assert!(p.zoom_steps(&base).len() >= 3);
    for step in 0..=3 {
        let spec = p.zoom_spec(&base, Zoom { mode: ZoomMode::Stepped, step, zoom: 1.0 });
        let placed = |p: &mut Page| p.layout(&spec).clone();
        p.undress();
        let bare = placed(&mut p);
        p.dress(&set, &DressSpec { ayah_mark: mark as u32, ..DressSpec::default() }).unwrap();
        let dressed = placed(&mut p);
        let near = |a: f32, b: f32| (a - b).abs() < 1e-3 * a.abs().max(1.0);
        assert!(near(bare.fit_scale, dressed.fit_scale), "step {step}");
        assert!(near(bare.fit_x, dressed.fit_x) && near(bare.fit_y, dressed.fit_y), "step {step}");
        assert!(near(bare.content_w, dressed.content_w), "step {step}");
        if step == 0 {
            // printed: the crop gives way to a medallion that reaches past it, by a hair at most
            assert!(dressed.scale <= bare.scale && dressed.scale > 0.99 * bare.scale, "{}", dressed.scale);
        } else {
            // reflowed: the rows are broken exactly as undressed
            assert_eq!((bare.scale, bare.content_h), (dressed.scale, dressed.content_h), "step {step}");
        }
    }
}

/// A pinch or a step on a bordered page lands on the new layout's own rest, as on a bare page.
/// Page 584 in a phone reader that scrolls the page itself, where a pinch once carried one
/// layout's scale into the other.
#[test]
fn a_pinch_on_a_bordered_page_lands_on_the_new_layout_s_rest() {
    let set = plain_ornaments();
    let Some(mut p) = common::page(584) else { return };
    let spec = LayoutSpec {
        viewport_w: 370.0,
        reflow: Some(ReflowSpec { zoom: 0.0, fill: Fill::Justified, ..ReflowSpec::default() }),
        ..reader_spec(&p)
    };
    let rest = |p: &Page| {
        let l = p.current_layout().unwrap();
        View { scale: l.fit_scale, offset_x: l.fit_x, offset_y: l.fit_y }
    };
    let printed = Zoom { mode: ZoomMode::Stepped, step: 0, zoom: 1.0 };
    let focal = (185.0, 350.0);
    for frame in [NONE, PAGE_FRAME, PLAQUED_FRAME] {
        p.undress();
        if frame != NONE {
            p.dress(&set, &DressSpec { page_frame: frame, labels: LABELS_ALL, ..DressSpec::default() }).unwrap();
        }
        let at = p.zoom_spec(&spec, printed);
        p.layout(&at);
        let at_print = rest(&p);
        // pinch in from the printed page's rest
        let c = p.zoom_pinch(&spec, printed, at_print, 1.6, focal);
        assert!(c.relaid && c.zoom.step >= 1, "frame {frame}: {:?}", c.zoom);
        let at_zoom = rest(&p);
        assert!((c.view.scale - at_zoom.scale).abs() < 1e-4, "frame {frame}: {}", c.view.scale);
        // and back out from the reflowed page's rest
        let back = p.zoom_pinch(&spec, c.zoom, at_zoom, 0.4, focal);
        assert!(back.relaid && back.zoom.step == 0, "frame {frame}: {:?}", back.zoom);
        assert!((back.view.scale - at_print.scale).abs() < 1e-4, "frame {frame}: {}", back.view.scale);
        // the step button lands on the same scale
        let step = p.zoom_to_step(&spec, back.zoom, 2, back.view);
        assert!((step.view.scale - rest(&p).scale).abs() < 1e-4, "frame {frame}: {}", step.view.scale);
    }
}
