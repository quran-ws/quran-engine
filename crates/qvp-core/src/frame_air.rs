//! The air inside a border on enlarged text: the same above and below the ink as beside it, on
//! every page and at every zoom step. Needs dist/pages from scripts/sync-test-data.sh. Skipped
//! when the data is missing unless QVP_REQUIRE_DATA is set. QVP_FRAME_PAGES names the pages of
//! another mushaf.
use crate::{DressSpec, LayoutSpec, Ornaments, Page, Placement, ReflowSpec, LABELS_ALL};
use qvp_format::ornaments::OrnamentKind;
use std::sync::Arc;

fn data(name: &str) -> Option<Vec<u8>> {
    // QVP_FRAME_PAGES names another mushaf's pages, to run the same test over them
    let dir = std::env::var("QVP_FRAME_PAGES").map(std::path::PathBuf::from);
    let dir = dir.unwrap_or_else(|_| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../dist/pages"));
    let path = dir.join(name);
    let found = std::fs::read(&path).ok();
    assert!(found.is_some() || std::env::var("QVP_REQUIRE_DATA").is_err(), "{} is missing", path.display());
    found
}

fn screen((w, h): (f32, f32), zoom: f32) -> LayoutSpec {
    let reflow = Some(ReflowSpec { zoom, ..ReflowSpec::default() });
    // the surround stays as the reader enlarges: these tests measure the air inside it
    LayoutSpec { viewport_w: w, viewport_h: h, reflow, keep_surround: true, ..LayoutSpec::default() }
}

const PHONE: (f32, f32) = (393.0, 852.0);
const NARROW: (f32, f32) = (320.0, 640.0);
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

/// On enlarged text the four airs are one: within a px on a phone, within a twentieth on a wider
/// screen.
///
/// A border is never shorter than on the printed page, so where the text does not fill that
/// (`grown` false, the opening pages) only the two sides are held to each other.
fn uneven(air: [f32; 4], spec: &LayoutSpec, grown: bool) -> Option<String> {
    let air = if grown { air } else { [air[0], air[0], air[2], air[2]] };
    let most = air.into_iter().fold(f32::NEG_INFINITY, f32::max);
    let least = air.into_iter().fold(f32::INFINITY, f32::min);
    let allowed = if spec.viewport_w < 600.0 { 1.0 } else { (0.05 * most).max(1.0) };
    let enlarged = spec.reflow.is_some_and(|r| r.zoom >= crate::defaults::BORDER_AIR_ZOOM);
    let [l, t, r, b] = air;
    (enlarged && most - least > allowed)
        .then(|| format!("uneven air: left {l:.1}, above {t:.1}, right {r:.1}, below {b:.1}"))
}

/// What is wrong with the border of the page as `spec` lays it out, if anything. `over` is set
/// to how much more air there is above the text than beside it, and `askew` to how far the two
/// sides differ.
fn fault(
    page: &mut Page,
    set: &Ornaments,
    frame: u32,
    spec: &LayoutSpec,
    over: &mut f32,
    askew: &mut f32,
) -> Option<String> {
    let height = |page: &mut Page, spec: &LayoutSpec| page.layout(spec).around.border.as_ref().unwrap().height;
    let printed = height(page, &LayoutSpec { reflow: None, ..*spec });
    let [l, t, r, b] = air(page, set, frame, spec);
    let grown = height(page, spec) > printed + 0.5;
    let beside = l.min(r);
    (*over, *askew) = (t - beside, (l - r).abs());
    let border = set.set().ornaments[frame as usize].border().unwrap();
    let fit = page.current_layout().unwrap().around.border.as_ref().unwrap();
    // whole pieces from corner to corner: nothing is cut and nothing stretched
    let pieces = crate::border::side_length(border, &fit.sides.upright, true);
    if (t - b).abs() >= 0.3 {
        Some(format!("{t:.1} px above the text, {b:.1} below"))
    } else if t < beside - 0.3 {
        Some(format!("{t:.1} px above the text, {beside:.1} beside"))
    } else if let Some(uneven) = uneven([l, t, r, b], spec, grown) {
        Some(uneven)
    } else if (pieces - fit.height).abs() * fit.unit * page.current_layout().unwrap().scale > 0.5 {
        Some(format!("a side of {pieces} in a border of {}", fit.height))
    } else {
        None
    }
}

/// Every page border of the set, with every margin frame of it, at the zoom steps and at the
/// free zooms past them, on narrow and wide screens. The lists are read from the set.
#[test]
fn every_border_reaches_as_far_as_the_text_with_the_same_air() {
    let plain: Arc<Ornaments> = Arc::new(qvp_format::testing::ornament_set().into());
    let mut sets = vec![(plain, (1..=604u32).collect::<Vec<_>>())];
    if let Some(bytes) = data("ornaments.qvo") {
        sets.push((Arc::new(Ornaments::load(&bytes).unwrap()), vec![1, 2, 3, 42, 50, 77, 187, 300, 440, 604]));
    }
    // by border: layouts tried, faults, and the first of them
    let mut table = std::collections::BTreeMap::<(usize, u32, String), (u32, u32, String)>::new();
    let (mut over, mut askew) = (0.0f32, 0.0f32);
    for (k, (set, pages)) in sets.iter().enumerate() {
        let of = |kind: OrnamentKind| -> Vec<u32> {
            (0..set.set().ornaments.len() as u32).filter(|&i| set.set().ornaments[i as usize].kind == kind).collect()
        };
        let header = of(OrnamentKind::SurahHeader)[0];
        let margins = of(OrnamentKind::MarginFrame);
        let real = pages.len() < 100;
        for &n in pages {
            let Some(bytes) = data(&format!("{n:03}.qvp")) else { return };
            let mut page = Page::load(&bytes).unwrap();
            for (at, frame) in of(OrnamentKind::PageFrame).into_iter().enumerate() {
                // each margin frame takes its turn beside the borders
                let margin = margins[(at + n as usize) % margins.len()];
                for labels in [0, LABELS_ALL] {
                    let dress = DressSpec {
                        page_frame: frame,
                        surah_header: header,
                        margin_frame: margin,
                        labels,
                        ..DressSpec::default()
                    };
                    page.dress(set, &dress).unwrap();
                    let screens: &[(f32, f32)] = if real { &[NARROW, PHONE, WIDE] } else { &[PHONE] };
                    for &view in screens {
                        let mut zooms = page.zoom_steps(&screen(view, 1.0));
                        if real {
                            // and as large as the widest word still fits a row
                            let most = page.reflow_max_zoom(&ReflowSpec::default());
                            zooms.extend([(zooms.last().unwrap() + most) / 2.0, most]);
                        }
                        for zoom in zooms {
                            let style = set.set().ornaments[frame as usize].style.clone();
                            let row = table.entry((k, frame, style)).or_default();
                            row.0 += 1;
                            let (mut o, mut a) = (0.0, 0.0);
                            if let Some(what) = fault(&mut page, set, frame, &screen(view, zoom), &mut o, &mut a) {
                                if row.1 == 0 {
                                    row.2 = format!("page {n} zoom {zoom} {view:?}: {what}");
                                }
                                row.1 += 1;
                            }
                            (over, askew) = (over.max(o), askew.max(a));
                        }
                    }
                }
            }
        }
    }
    for ((set, frame, style), (tried, faults, first)) in &table {
        eprintln!("set {set} border {frame} {style}: {tried} layouts, {faults} faults {first}");
    }
    eprintln!("above and below over beside by at most {over:.1} px, left and right differ by at most {askew:.1} px");
    let faults: u32 = table.values().map(|r| r.1).sum();
    assert_eq!(faults, 0, "faults");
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
                // up to the zoom where it is the air beside the text, which the line breaks then set
                assert!(steps[..3].windows(2).all(|w| w[1] >= w[0] - 0.05), "{steps:?}");
            }
            Some(_) => assert!(steps.iter().all(|&a| (a - printed).abs() < 0.1), "{printed} then {steps:?}"),
        }
    }
}
