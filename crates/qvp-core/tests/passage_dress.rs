//! Passages in another mushaf's ayah medallion, on the real page data.
//!
//! A dressed passage draws the outlines a dressed page draws for the same medallions, each
//! under the placement of the word it goes with. Every design stays inside its layout, the
//! printed ring leaves the draw list and the numeral stays. Line art keeps the row breaks of the
//! colour drawing, undressing gives the printed passage back, and a medallion after a cut or
//! standing alone is dressed too.
//!
//! Every medallion of the released set is tested, scanned and font. The set of plain shapes
//! adds one with a pen line and a shade, and a band, which is not a medallion.
//!
//! Needs dist/pages from scripts/sync-test-data.sh, ornaments.qvo included. Skipped when the
//! data is missing unless QVP_REQUIRE_DATA is set.
mod common;

use common::{ink_box, of_kind, plain_ornaments, released_ornaments};
use qvp_core::qvp_format::ornaments::*;
use qvp_core::qvp_format::testing::SURAH_HEADER;
use qvp_core::qvp_format::{DecoKind, PathKind};
use qvp_core::*;
use std::sync::Arc;

/// The released set and the index of its first medallion.
fn released() -> Option<(Arc<Ornaments>, u32)> {
    let set = released_ornaments()?;
    let first = *of_kind(&set, OrnamentKind::AyahMark).first()?;
    Some((set, first))
}

/// Every medallion of a set, the scanned ones first.
fn medallions(set: &Ornaments) -> Vec<u32> {
    let mut all = of_kind(set, OrnamentKind::AyahMark);
    all.sort_by_key(|&i| set.set().ornaments[i as usize].lineage != Lineage::Scan);
    all
}

/// The paths of a page's printed rings.
fn rings(p: &Page) -> Vec<u32> {
    let d = p.data();
    (0..d.paths.len() as u32).filter(|&i| d.paths[i as usize].kind == PathKind::AyahMarkOrnament).collect()
}

/// The paths of a page's ayah numerals.
fn numerals(p: &Page) -> Vec<u32> {
    let d = p.data();
    (0..d.paths.len() as u32).filter(|&i| d.paths[i as usize].kind == PathKind::AyahNumber).collect()
}

/// One draw without its place in the layout: its outline, its matrix' bits, its colour, flags,
/// stroke width and part, and the colours of its gradient.
type Drawn = (u32, [u32; 6], u32, u32, u32, u32, Vec<(u32, u32)>);

/// Every draw of a list, sorted: two lists of the same draws in any order compare equal.
fn drawn(draws: &[OrnamentDraw], stops: &[GradientStop]) -> Vec<Drawn> {
    let of = |t: &OrnamentDraw| {
        let shade = &stops[t.first_stop as usize..(t.first_stop + t.n_stops) as usize];
        let shade = shade.iter().map(|s| (s.offset.to_bits(), s.color)).collect();
        (t.outline, t.transform.map(f32::to_bits), t.color, t.flags, t.stroke_width.to_bits(), t.part, shade)
    };
    let mut out: Vec<Drawn> = draws.iter().map(of).collect();
    out.sort();
    out
}

/// The medallions of a page dressed in `spec`.
fn page_draws(p: &mut Page, set: &Arc<Ornaments>, spec: &DressSpec) -> Vec<Drawn> {
    let d = p.dress(set, spec).expect("the page takes the medallion").clone();
    p.undress();
    let marks: Vec<OrnamentDraw> =
        d.draws.iter().copied().filter(|t| t.flags & 0xff == OrnamentKind::AyahMark as u32).collect();
    drawn(&marks, &d.stops)
}

/// The box of what a draw of a dressed passage puts down, in layout px.
fn dress_box(passage: &Passage, l: &PassageLayout, t: &OrnamentDraw) -> [f32; 4] {
    let outline = passage.dress_outline(t.outline).expect("a draw names an outline");
    ink_box(outline, t, l.placements[t.placement as usize]).map(|v| v * l.scale)
}

/// Every dressed outline lies inside its layout, and inside the box of the row it is on.
fn inside(passage: &Passage, l: &PassageLayout, d: &PassageDress, at: &str) {
    let slack = 0.05;
    for t in &d.draws {
        let [x0, y0, x1, y1] = dress_box(passage, l, t);
        assert!(
            x0 >= -slack && y0 >= -slack && x1 <= l.width + slack && y1 <= l.height + slack,
            "{at}: a design at {x0},{y0}..{x1},{y1} outside {}×{}",
            l.width,
            l.height
        );
        assert!(
            l.rows.iter().any(|r| x0 >= r.x0 - slack && x1 <= r.x1 + slack && y0 >= r.y0 - slack && y1 <= r.y1 + slack),
            "{at}: a design at {x0},{y0}..{x1},{y1} outside every row"
        );
    }
}

/// The ring and the numeral of every drawn medallion: no ring path is drawn, every numeral is.
fn rings_out_numerals_in(l: &PassageLayout, pages: &[&Page], at: &str) {
    for p in pages {
        let n = p.page_number();
        let drawn: Vec<u32> = l.draws.iter().filter(|d| d.page == n).map(|d| d.path).collect();
        for r in rings(p) {
            assert!(!drawn.contains(&r), "{at}: page {n} draws ring path {r}");
        }
        for num in numerals(p) {
            let shown = l.words.iter().any(|w| w.page == n);
            if shown && p.data().paths[num as usize].kind == PathKind::AyahNumber {
                // a numeral of an ayah the layout shows is drawn
                let deco = p
                    .data()
                    .decorations
                    .iter()
                    .find(|d| (d.first_path..d.first_path + d.n_paths as u32).contains(&num));
                if let Some(deco) = deco {
                    if l.words.iter().any(|w| w.page == n && w.surah == deco.surah && w.ayah == deco.ayah) {
                        assert!(drawn.contains(&num), "{at}: page {n} leaves out numeral {num}");
                    }
                }
            }
        }
    }
}

/// The medallions of the ayahs a page's words fill completely.
fn medallions_on(p: &Page, surah: u16) -> usize {
    p.data().decorations.iter().filter(|d| d.kind == DecoKind::AyahMark && d.surah == surah && d.ayah != 0).count()
}

/// A spec that names a medallion and nothing else.
fn in_medallion(ayah_mark: u32) -> DressSpec {
    DressSpec { ayah_mark, ..DressSpec::default() }
}

#[test]
fn a_dressed_passage_draws_the_outlines_a_dressed_page_draws() {
    let Some((set, m)) = released() else { return };
    let (Some(mut p2), Some(mut p3)) = (common::page(2), common::page(3)) else { return };
    let plain = plain_ornaments();
    // Line art is drawn in the ink of its page. A passage has no ink of its own and keeps the
    // pen's colour, so these name one.
    let pen = |set: &Ornaments, i: u32| {
        let parts = &set.set().ornaments[i as usize].parts;
        let line = parts.iter().position(|p| p.name == "line").or(parts.iter().rposition(|p| p.color & 0xff != 0));
        vec![(i, line.unwrap() as u16, 0x203040ff)]
    };
    let small = DressSpec { ayah_mark_scale: 0.8, line_art: LINE_ART_ALL, colors: pen(&plain, 0), ..in_medallion(0) };
    let mut specs = vec![
        (set.clone(), DressSpec { colors: vec![(m, 0, 0x336699ff)], ..in_medallion(m) }),
        (plain.clone(), in_medallion(0)),
        (plain.clone(), DressSpec { dark: true, ..in_medallion(0) }),
        (plain.clone(), small),
    ];
    // every medallion the release holds, in colour and as line art
    for i in medallions(&set) {
        specs.push((set.clone(), in_medallion(i)));
        specs.push((set.clone(), DressSpec { line_art: LINE_ART_AYAH_MARK, colors: pen(&set, i), ..in_medallion(i) }));
    }
    for (set, spec) in &specs {
        let mut want = page_draws(&mut p2, set, spec);
        want.extend(page_draws(&mut p3, set, spec));
        want.sort();
        // 2:1-16 runs from page 2, which prints smaller, onto page 3: the words of page 3 are
        // resized, and their designs stay in page 3's units under their placement
        let mut passage = Passage::load(&[&p2, &p3], 2, 1, 16).unwrap();
        assert!(passage.dress(set, spec));
        for width in [0.0, 300.0] {
            let l = passage.layout(&PassageSpec { width, scale: 0.9, ..Default::default() }).unwrap().clone();
            let d = passage.dress_of().unwrap().clone();
            assert_eq!(d.ayah_mark, spec.ayah_mark);
            assert_eq!(d.n_ayah_marks, 16);
            assert_eq!(drawn(&d.draws, &d.stops), want, "width {width}, {spec:?}");
            inside(&passage, &l, &d, &format!("2:1-16 at {width}"));
            rings_out_numerals_in(&l, &[&p2, &p3], &format!("2:1-16 at {width}"));
            // each design goes under the placement of the word that closes its ayah
            for t in &d.draws {
                assert!(l.draws.iter().any(|dr| dr.placement == t.placement), "a design under a placement no word has");
            }
        }
    }
}

#[test]
fn every_dressed_medallion_stays_inside_its_layout() {
    let Some((set, m)) = released() else { return };
    // a font marker as line art, the plain medallion, and every scanned medallion of the release,
    // each drawn half as big again as its ring
    let mut dresses = vec![
        (set.clone(), DressSpec { line_art: LINE_ART_AYAH_MARK, ..in_medallion(m) }),
        (plain_ornaments(), in_medallion(0)),
    ];
    let scanned = |i: &u32| set.set().ornaments[*i as usize].lineage == Lineage::Scan;
    dresses.extend(medallions(&set).into_iter().filter(scanned).map(|i| (set.clone(), in_medallion(i))));
    // the pages are shared out: each is a test of its own
    let dresses = &dresses;
    std::thread::scope(|s| (1..=8).for_each(|from| drop(s.spawn(move || sweep(from, dresses)))));
}

/// Every eighth page from `from` on, its ayahs laid out in every one of `dresses`.
fn sweep(from: u32, dresses: &[(Arc<Ornaments>, DressSpec)]) {
    for n in (from..=604).step_by(8) {
        let page = common::page(n).unwrap();
        let data = page.data();
        let mut surahs: Vec<u16> = data.words.iter().map(|w| w.surah).collect();
        surahs.dedup();
        for surah in surahs {
            let ayahs: Vec<u16> = data.ayahs.iter().filter(|a| a.surah == surah).map(|a| a.ayah).collect();
            let (from, to) = (ayahs[0], ayahs[ayahs.len() - 1]);
            let mut passage = Passage::load(&[&page], surah, from, to).unwrap();
            for (set, spec) in dresses {
                assert!(passage.dress(set, spec), "page {n} {surah}: refused");
                for (width, align) in [(0.0, Align::Right), (320.0, Align::Justified)] {
                    let at = format!("page {n}, {surah}:{from}-{to} at {width}");
                    let l = passage
                        .layout(&PassageSpec { width, scale: 0.9, align, ..Default::default() })
                        .unwrap()
                        .clone();
                    let d = passage.dress_of().unwrap().clone();
                    assert_eq!(d.n_ayah_marks as usize, medallions_on(&page, surah), "{at}");
                    inside(&passage, &l, &d, &at);
                    rings_out_numerals_in(&l, &[&page], &at);
                }
                // cut to one row, the last medallion still closes it, after the ellipsis
                let cut = PassageSpec {
                    width: 200.0,
                    scale: 0.9,
                    max_rows: 1,
                    keep_ayah_mark: true,
                    ellipsis_width: 9.0,
                    ..Default::default()
                };
                let at = format!("page {n}, {surah}:{from}-{to} cut");
                let l = passage.layout(&cut).unwrap().clone();
                let d = passage.dress_of().unwrap().clone();
                inside(&passage, &l, &d, &at);
                if l.is_truncated {
                    let e = l.ellipsis.unwrap();
                    let tail = l.placements.len() as u32 - 1;
                    let tail = (0..l.placements.len() as u32)
                        .rev()
                        .find(|&i| d.draws.iter().any(|t| t.placement == i))
                        .unwrap_or(tail);
                    for t in d.draws.iter().filter(|t| t.placement == tail) {
                        let b = dress_box(&passage, &l, t);
                        assert!(
                            b[2] <= e[0] + 0.05,
                            "{at}: the kept medallion at {b:?} is not after the ellipsis {e:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn line_art_keeps_the_row_breaks_and_a_bigger_design_takes_more_room() {
    let Some((set, _)) = released() else { return };
    let Some(page) = common::page(50) else { return };
    let mut passage = Passage::load(&[&page], 3, 1, 9).unwrap_or_else(|_| {
        let surah = page.data().words[0].surah;
        let ayah = page.data().words.last().unwrap().ayah;
        Passage::load(&[&page], surah, ayah, ayah).unwrap()
    });
    let spec = PassageSpec { width: 260.0, scale: 0.9, align: Align::Justified, ..Default::default() };
    let undressed = passage.layout(&spec).unwrap().clone();
    for i in medallions(&set) {
        let style = &set.set().ornaments[i as usize].style;
        let colour = in_medallion(i);
        let lines = DressSpec { line_art: LINE_ART_AYAH_MARK, ..in_medallion(i) };
        assert!(passage.dress(&set, &colour));
        let a = passage.layout(&spec).unwrap().clone();
        let da = passage.dress_of().unwrap().clone();
        assert!(passage.dress(&set, &lines));
        let b = passage.layout(&spec).unwrap().clone();
        let db = passage.dress_of().unwrap().clone();
        // the same rows, words and draws: dark mode moves no break
        assert_eq!(a, b, "{style}");
        assert_eq!(da.n_ayah_marks, db.n_ayah_marks, "{style}");
        // pen lines, and the outlines a design has drawn as filled shapes of the line class: all
        // in one ink, no coloured field and no shade
        let ink = db.draws.first().map(|t| t.color);
        for t in &db.draws {
            let part = &set.set().ornaments[i as usize].parts[t.part as usize].name;
            let lines = t.flags & ODF_STROKE != 0 || part == "line";
            assert!(lines && t.n_stops == 0 && Some(t.color) == ink, "{style}: line art draws {part}");
        }
        // a design drawn in pen lines alone is line art already, and changes nothing
        let parts = &set.set().ornaments[i as usize].parts;
        if parts.iter().any(|p| p.name != "line" && p.name != "slot") {
            assert_ne!(drawn(&da.draws, &da.stops), drawn(&db.draws, &db.stops), "{style}");
        }
    }
    // a design half as big again as its ring makes its word's box wider than the printed one
    assert!(passage.dress(&plain_ornaments(), &in_medallion(0)));
    let c = passage.layout(&spec).unwrap().clone();
    let closing = |l: &PassageLayout| {
        let w = l.words.iter().find(|w| w.x1 - w.x0 > w.word_x1 - w.word_x0 + 1.0).unwrap();
        (w.x1 - w.x0) - (w.word_x1 - w.word_x0)
    };
    assert!(closing(&c) > closing(&undressed) * 1.2, "{} vs {}", closing(&c), closing(&undressed));
}

#[test]
fn undressing_gives_the_printed_passage_back() {
    let Some((set, m)) = released() else { return };
    let Some(page) = common::page(3) else { return };
    let spec = PassageSpec { width: 300.0, scale: 0.9, ..Default::default() };
    let mut never = Passage::load(&[&page], 2, 6, 16).unwrap();
    let want = never.layout(&spec).unwrap().clone();
    let want_styled = never.styled_draw_list(&[&page]);
    let mut passage = Passage::load(&[&page], 2, 6, 16).unwrap();
    passage.layout(&spec).unwrap();
    assert!(passage.dress(&set, &in_medallion(m)));
    // the dress drops the layout: the host lays the passage out again
    assert!(passage.current_layout().is_none());
    assert!(passage.dress_of().is_none());
    assert!(passage.styled_draw_list(&[&page]).is_empty());
    let dressed = passage.layout(&spec).unwrap().clone();
    assert_ne!(dressed, want);
    // the styled list is the draw list when no page colours a letter on its own
    let styled = passage.styled_draw_list(&[&page]);
    assert_eq!(styled, dressed.draws);
    passage.undress();
    assert!(passage.current_layout().is_none());
    assert_eq!(passage.layout(&spec).unwrap(), &want);
    assert!(passage.dress_of().is_none());
    assert_eq!(passage.styled_draw_list(&[&page]), want_styled);
    // undressing an undressed passage keeps its layout
    passage.undress();
    assert!(passage.current_layout().is_some());
}

#[test]
fn a_spec_with_no_medallion_is_refused_and_undresses() {
    let Some((set, m)) = released() else { return };
    let Some(page) = common::page(3) else { return };
    let spec = PassageSpec { width: 300.0, scale: 0.9, ..Default::default() };
    let mut passage = Passage::load(&[&page], 2, 6, 16).unwrap();
    let printed = passage.layout(&spec).unwrap().clone();
    assert!(!passage.dress(&set, &DressSpec::default()));
    // a refusal on an undressed passage keeps its layout
    assert_eq!(passage.current_layout(), Some(&printed));
    assert!(passage.dress(&set, &in_medallion(m)));
    passage.layout(&spec).unwrap();
    for refused in [DressSpec::default(), in_medallion(set.set().ornaments.len() as u32), in_medallion(SURAH_HEADER)] {
        let s = if refused.ayah_mark == SURAH_HEADER { plain_ornaments() } else { set.clone() };
        assert!(passage.dress(&set, &in_medallion(m)));
        passage.layout(&spec).unwrap();
        assert!(!passage.dress(&s, &refused), "{refused:?}");
        // refused, the passage is undressed and its layout dropped
        assert!(passage.current_layout().is_none());
        assert_eq!(passage.layout(&spec).unwrap(), &printed);
        assert!(passage.dress_of().is_none());
    }
    // a page's whole spec works: the band, the border and the labels are ignored
    let whole = DressSpec { surah_header: 7, page_frame: 9, gap: 3.0, labels: LABELS_ALL, ..in_medallion(m) };
    assert!(passage.dress(&set, &whole));
}

#[test]
fn a_medallion_alone_and_a_passage_without_medallions() {
    let Some((set, m)) = released() else { return };
    let Some(page) = common::page(3) else { return };
    let dress = in_medallion(m);
    // with no medallions, there is nothing to dress
    let omit = PassageSpec { width: 300.0, scale: 0.9, omit_ayah_marks: true, ..Default::default() };
    let mut plain = Passage::load(&[&page], 2, 6, 16).unwrap();
    let want = plain.layout(&omit).unwrap().clone();
    let mut passage = Passage::load(&[&page], 2, 6, 16).unwrap();
    assert!(passage.dress(&set, &dress));
    assert_eq!(passage.layout(&omit).unwrap(), &want);
    assert_eq!(passage.dress_of().unwrap().n_ayah_marks, 0);
    // the medallion alone wears the design, sized for the ayah's own layout
    let words = passage.layout(&omit).unwrap().clone();
    let mut alone = Passage::load_ayah_mark(&[&page], 2, 7).unwrap();
    let printed = alone.layout(&PassageSpec { scale: words.scale, ..Default::default() }).unwrap().clone();
    assert!(alone.dress(&set, &dress));
    for spec in [
        PassageSpec { scale: words.scale, ..Default::default() },
        PassageSpec { scale: words.scale, omit_ayah_marks: true, ..Default::default() },
    ] {
        let l = alone.layout(&spec).unwrap().clone();
        let d = alone.dress_of().unwrap().clone();
        assert_eq!(d.n_ayah_marks, 1);
        assert!(!d.draws.is_empty());
        inside(&alone, &l, &d, "2:7 alone");
        rings_out_numerals_in(&l, &[&page], "2:7 alone");
        assert!(l.draws.len() < printed.draws.len(), "the ring leaves the draw list");
        assert!(!l.draws.is_empty(), "the numeral stays");
    }
    // the page's own outline for that medallion
    let mut p = common::page(3).unwrap();
    let all = page_draws(&mut p, &set, &dress);
    let d = alone.dress_of().unwrap();
    for o in drawn(&d.draws, &d.stops) {
        assert!(all.contains(&o), "the alone medallion is not one the page draws");
    }
}
