//! The air inside a border on enlarged text: the same above and below the ink as beside it, on
//! every page and at every zoom step. Needs dist/pages from scripts/sync-test-data.sh. Skipped
//! when the data is missing unless QVP_REQUIRE_DATA is set.
use crate::{DressSpec, LayoutSpec, Ornaments, Page, Placement, ReflowSpec, LABELS_ALL};
use qvp_format::ornaments::OrnamentKind;
use std::sync::Arc;

fn data(name: &str) -> Option<Vec<u8>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../dist/pages").join(name);
    let found = std::fs::read(&path).ok();
    assert!(found.is_some() || std::env::var("QVP_REQUIRE_DATA").is_err(), "{} is missing", path.display());
    found
}

fn screen((w, h): (f32, f32), zoom: f32) -> LayoutSpec {
    let reflow = Some(ReflowSpec { zoom, ..ReflowSpec::default() });
    LayoutSpec { viewport_w: w, viewport_h: h, reflow, ..LayoutSpec::default() }
}

const PHONE: (f32, f32) = (393.0, 852.0);
const WIDE: (f32, f32) = (1280.0, 800.0);

fn phone(zoom: f32) -> LayoutSpec {
    screen(PHONE, zoom)
}

/// The air between the ink and the inner edge of the border: left, top, right, bottom, in px.
fn air(page: &mut Page, set: &Ornaments, frame: u32, spec: &LayoutSpec) -> [f32; 4] {
    let l = page.layout(spec).clone();
    let border = set.set().ornaments[frame as usize].border().unwrap();
    let inset = border.inset * l.around.border.as_ref().unwrap().unit;
    let (gx, gy) = (l.around.line.0 - inset, l.around.line.1 - inset);
    let q = page.quant();
    let places = l.placements();
    let mut ink = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    let mut add = |x0: f32, y0: f32, x1: f32, y1: f32| {
        ink = [ink[0].min(x0), ink[1].min(y0), ink[2].max(x1), ink[3].max(y1)];
    };
    for d in page.layout_draw_list() {
        let (p, b): (Placement, _) = (places[d.placement as usize], page.data().paths[d.path as usize].bbox);
        add(
            p.kx * b.x0 as f32 / q + p.dx,
            p.ky * b.y0 as f32 / q + p.dy,
            p.kx * b.x1 as f32 / q + p.dx,
            p.ky * b.y1 as f32 / q + p.dy,
        );
    }
    if let Some([left, right, above, below]) = page.reflow_band(l.column) {
        for h in page.surah_headers() {
            let p = places[page.placement_of_path(page.data().decorations[h.decoration as usize].first_path) as usize];
            let centre = p.apply(0.0, (h.title_y0 + h.title_y1) / 2.0).1;
            add(left, centre - above, right, centre + below);
        }
    }
    // the ink is in the space the placements lead to; the text box of the layout is in it too
    [
        (ink[0] - (l.laid_left - gx)) * l.scale,
        (ink[1] - (l.laid_top - gy)) * l.scale,
        (l.laid_left + l.laid_width + gx - ink[2]) * l.scale,
        (l.laid_top + l.laid_height + gy - ink[3]) * l.scale,
    ]
}

#[test]
fn enlarged_text_stands_as_far_from_the_border_above_and_below_as_beside() {
    let plain: Arc<Ornaments> = Arc::new(qvp_format::testing::ornament_set().into());
    let mut sets = vec![(plain, (1..=604u32).collect::<Vec<_>>())];
    if let Some(bytes) = data("ornaments.qvo") {
        sets.push((Arc::new(Ornaments::load(&bytes).unwrap()), vec![1, 2, 3, 42, 50, 77, 187, 300, 604]));
    }
    // the most the air above may be over the air beside, where whole repeats leave a rest
    let (mut most, mut layouts) = ((0.0f32, 0, 0.0), 0);
    let mut ran_out = 0;
    let (mut short, mut askew) = (Vec::new(), (0.0f32, 0, 0.0));
    for (set, pages) in &sets {
        let frames: Vec<u32> = (0..set.set().ornaments.len() as u32)
            .filter(|&i| set.set().ornaments[i as usize].kind == OrnamentKind::PageFrame)
            .collect();
        let header = set.set().ornaments.iter().position(|o| o.kind == OrnamentKind::SurahHeader).unwrap() as u32;
        for &n in pages {
            let Some(bytes) = data(&format!("{n:03}.qvp")) else { return };
            let mut page = Page::load(&bytes).unwrap();
            for &frame in &frames {
                for labels in [0, LABELS_ALL] {
                    let dress = DressSpec { page_frame: frame, surah_header: header, labels, ..DressSpec::default() };
                    page.dress(set, &dress).unwrap();
                    // the real sets on a wide screen too
                    let screens: &[(f32, f32)] = if pages.len() < 100 { &[PHONE, WIDE] } else { &[PHONE] };
                    for &view in screens {
                        for zoom in page.zoom_steps(&screen(view, 1.0)) {
                            let [l, t, r, b] = air(&mut page, set, frame, &screen(view, zoom));
                            let beside = l.min(r);
                            if (l - r).abs() > askew.0 {
                                askew = ((l - r).abs(), n, zoom);
                            }
                            layouts += 1;
                            // A border that lists its sides has a longest one: text taller than it runs
                            // on below, and only the air above can be measured.
                            let around = page.current_layout().unwrap().around.clone();
                            let border = set.set().ornaments[frame as usize].border().unwrap();
                            let longest = crate::border::uprights(border, f32::INFINITY).last().map(|r| r.length);
                            let outgrown = border.listed().is_some()
                                && b < 0.0
                                && longest.is_some_and(|x| around.border.unwrap().height >= x - 1e-3);
                            if outgrown {
                                ran_out += 1;
                            } else {
                                assert!(
                                    (t - b).abs() < 0.3,
                                    "page {n} frame {frame} zoom {zoom}: above {t}, below {b}"
                                );
                            }
                            if t < beside - 0.3 {
                                short.push((n, frame, zoom, beside, t));
                            }
                            if t - beside > most.0 {
                                most = (t - beside, n, zoom);
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!(
        "{layouts} layouts; above and below over beside by at most {:.1} px (page {}, zoom {})",
        most.0, most.1, most.2
    );
    eprintln!("left and right differ by at most {:.1} px (page {}, zoom {})", askew.0, askew.1, askew.2);
    eprintln!("{ran_out} layouts are taller than the longest side their border lists");
    assert!(
        short.is_empty(),
        "{} of {layouts} have less air above than beside: {:?}",
        short.len(),
        &short[..short.len().min(5)]
    );
}

#[test]
fn the_air_grows_from_the_printed_pages_and_a_named_gap_is_kept() {
    let set: Arc<Ornaments> = Arc::new(qvp_format::testing::ornament_set().into());
    let Some(bytes) = data("042.qvp") else { return };
    let mut page = Page::load(&bytes).unwrap();
    let frame = qvp_format::testing::PAGE_FRAME;
    for gap_y in [None, Some(3.0)] {
        page.dress(&set, &DressSpec { page_frame: frame, gap_y, ..DressSpec::default() }).unwrap();
        let mut above = |zoom: f32| {
            let l = page.layout(&phone(zoom)).clone();
            let border = set.set().ornaments[frame as usize].border().unwrap();
            (l.around.line.1 - border.inset * l.around.border.as_ref().unwrap().unit) * l.scale
        };
        let steps: Vec<f32> = [1.001, 1.05, 1.1, 1.15, 1.2, 1.25, 1.3, 1.5].map(&mut above).into();
        let printed = above(1.0);
        match gap_y {
            None => {
                assert!((steps[0] - printed).abs() < 0.5, "{printed} then {steps:?}");
                assert!(steps[..7].windows(2).all(|w| w[1] >= w[0] - 0.05), "{steps:?}");
            }
            Some(_) => assert!(steps.iter().all(|&a| (a - printed).abs() < 0.1), "{printed} then {steps:?}"),
        }
    }
}
