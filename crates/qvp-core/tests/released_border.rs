//! A border on a page released before 1.0, which states no blank of its mushaf: the engine puts
//! it exactly where the release of 0.15.0 put it. An app keeps its page packs and may update the
//! engine alone.
//!
//! `released_border.txt` holds what 0.15.0 answered for these pages, borders and screens: it was
//! written by this file, built against that release, with `QVP_WRITE_GOLDEN` set to a path.
//! Needs dist/pages of that release, ornaments.qvo included. Skipped on converted pages that
//! state their blank.
//!
//! One thing changed on purpose in 1.0: page 1 in a border is no longer set by its own short
//! rows with its plaques left out, but has the border of the other pages (tests/opening.rs). So
//! the rows of page 1 that changed with it hold what 1.0 answers; all the others are 0.15.0's.
mod common;

use common::{of_kind, plain_ornaments, released_ornaments};
use qvp_core::qvp_format::ornaments::OrnamentKind;
use qvp_core::*;

const GOLDEN: &str = include_str!("released_border.txt");

/// The text box, the content size, the number of draws and the matrix of the border's first
/// flat layer.
fn row(p: &mut Page, spec: &LayoutSpec, name: String) -> String {
    let l = p.layout(spec).clone();
    let d = p.dress_of().unwrap();
    let border = d.draws.iter().filter(|t| t.flags & 0xff == OrnamentKind::PageFrame as u32);
    let (n, m) = (border.clone().count(), border.clone().find(|t| t.n_stops == 0).unwrap().transform);
    let numbers = [l.laid_left, l.laid_top, l.laid_width, l.laid_height, l.content_w, l.content_h];
    let numbers: Vec<String> = numbers.iter().chain(&m).map(|v| format!("{v:.3}")).collect();
    format!("{name} {n} {}", numbers.join(" "))
}

#[test]
fn a_released_page_keeps_the_border_of_its_release() {
    let Some(set) = released_ornaments() else { return };
    // the set of plain shapes of the conformance scenarios: its margin mark is wider than any of
    // the real sets, so it widens the air beside the text
    let sets = [set, plain_ornaments()];
    let mut rows = Vec::new();
    for number in [1, 3, 42, 262] {
        let Some(bytes) = common::data(&format!("pages/{number:03}.qvp")) else { return };
        if bytes[10..12] != [0, 0] {
            eprintln!("skip: the pages of dist/ state their blank, so they are not of a release before 1.0");
            return;
        }
        let mut p = Page::load(&bytes).unwrap();
        for (k, set) in sets.iter().enumerate() {
            for &frame in &of_kind(set, OrnamentKind::PageFrame) {
                let style = set.set().ornaments[frame as usize].style.clone();
                // without and with the margin frame, which shares the room beside the border
                let margin = of_kind(set, OrnamentKind::MarginFrame)[0];
                for (labels, margin_frame) in [(0, None), (LABELS_ALL, None), (LABELS_ALL, Some(margin))] {
                    // the whole set also draws its medallions, which reach into the air beside the text
                    let medallion = margin_frame.map_or(NONE, |_| of_kind(set, OrnamentKind::AyahMark)[0]);
                    let spec = DressSpec {
                        ayah_mark: medallion,
                        page_frame: frame,
                        margin_frame: margin_frame.unwrap_or(NONE),
                        labels,
                        ..DressSpec::default()
                    };
                    p.dress(set, &spec).unwrap();
                    for (w, h) in [(390.0, 844.0), (844.0, 390.0), (768.0, 1024.0), (1440.0, 900.0)] {
                        let spec = LayoutSpec { viewport_w: w, viewport_h: h, ..LayoutSpec::default() };
                        let name = format!(
                            "{number} {k} {style} {labels}{} {w}x{h}",
                            if margin_frame.is_some() { "m" } else { "" }
                        );
                        rows.push(row(&mut p, &spec, name.clone()));
                        let padded =
                            LayoutSpec { pad_top: 24.0, pad_bottom: 20.0, pad_left: 16.0, pad_right: 12.0, ..spec };
                        rows.push(row(&mut p, &padded, format!("{name} padded")));
                        let filled = LayoutSpec { fill_height: true, max_aspect_slack: 1.15, ..spec };
                        rows.push(row(&mut p, &filled, format!("{name} filled")));
                    }
                    let reflow = Some(ReflowSpec { zoom: 2.2, ..ReflowSpec::default() });
                    let spec = LayoutSpec { viewport_w: 390.0, viewport_h: 844.0, reflow, ..LayoutSpec::default() };
                    rows.push(row(
                        &mut p,
                        &spec,
                        format!(
                            "{number} {k} {style} {labels}{} reflow",
                            if margin_frame.is_some() { "m" } else { "" }
                        ),
                    ));
                }
            }
        }
    }
    if let Ok(path) = std::env::var("QVP_WRITE_GOLDEN") {
        std::fs::write(path, rows.join("\n") + "\n").unwrap();
        return;
    }
    let want: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(rows.len(), want.len(), "the number of cases");
    let off: Vec<_> = rows.iter().zip(&want).filter(|(got, want)| !same(got, want)).collect();
    assert!(off.is_empty(), "{} of {} cases differ; the first (got, release): {:?}", off.len(), rows.len(), off[0]);
}

/// The same words, and numbers within 0.005.
fn same(a: &str, b: &str) -> bool {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.split(' ').collect(), b.split(' ').collect());
    a.len() == b.len()
        && a.iter().zip(&b).all(|(x, y)| match (x.parse::<f32>(), y.parse::<f32>()) {
            (Ok(x), Ok(y)) => (x - y).abs() <= 0.005,
            _ => x == y,
        })
}
