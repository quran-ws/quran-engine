//! Every page with every border, at sizes from the printed one up, with and without its letter
//! layer, in every order a host makes the calls: no call fails, and the order changes nothing.
//! The two opening pages wear their decorated frames.
//!
//! Needs dist/pages from scripts/sync-test-data.sh, ornaments.qvo included. The letter layers and
//! the opening frames take part when they are there. `QVP_FRAME_PAGES` names another mushaf's
//! pages, with its letter layers in the directory `letters` beside them.
mod common;

use qvp_core::*;
use std::path::PathBuf;
use std::sync::Arc;

/// Pages 1 and 2 wear the opening frames, 42 and 440 have long rows and a surah name, 187 has
/// none before its text, 604 has three surah names.
const FULL: [u32; 6] = [1, 2, 42, 187, 440, 604];
const ZOOMS: [f32; 6] = [1.0, 1.3, 1.6, 2.0, 2.6, 4.0];

#[derive(Clone, Copy, Debug)]
enum Order {
    /// The letters, the layout, the dress.
    LayoutThenDress,
    /// The letters, the dress, the layout.
    DressThenLayout,
    /// The layout, the letters, the dress.
    LettersAfterLayout,
    /// The layout, the dress, the letters, and the layout again.
    LettersAfterDress,
}
const ORDERS: [Order; 4] =
    [Order::LayoutThenDress, Order::DressThenLayout, Order::LettersAfterLayout, Order::LettersAfterDress];

fn spec(screen: (f32, f32, f32), zoom: f32) -> LayoutSpec {
    let (viewport_w, viewport_h, pad) = screen;
    LayoutSpec {
        viewport_w,
        viewport_h,
        pad_top: pad,
        pad_bottom: pad,
        pad_left: pad,
        pad_right: pad,
        reflow: (zoom > 1.0).then(|| ReflowSpec { zoom, ..ReflowSpec::default() }),
        ..LayoutSpec::default()
    }
}
const SCREENS: [(f32, f32, f32); 2] = [(293.0, 416.0, 6.0), (1180.0, 820.0, 0.0)];

/// Everything a view reads of a page before it draws a frame.
fn read(p: &mut Page) -> (f32, f32, usize, usize) {
    let l = p.current_layout().expect("laid out");
    let (w, h, rows) = (l.content_w, l.content_h, l.line_slots.len());
    let ink = p.layout_draw_list().len();
    p.styled_paths();
    p.layout_ink_band(View { scale: 1.0, offset_x: 0.0, offset_y: -h / 2.0 }, w, 600.0, 4096.0, 4.0e6);
    p.hit_test_view(w / 2.0, h / 2.0, &HitOptions::default());
    let ornaments = p.dress_of().map_or(0, |d| d.draws.len());
    (w, h, rows, ink + ornaments)
}

struct Data {
    pages: PathBuf,
    letters: Option<PathBuf>,
    set: Arc<Ornaments>,
    frames: Vec<(String, u32)>,
}

impl Data {
    fn load() -> Option<Data> {
        let released = common::data("pages/ornaments.qvo")?;
        let mut set = Ornaments::load(&released).unwrap();
        if let Ok(dir) = std::fs::read_dir(common::dist_path("pages/opening")) {
            let mut files: Vec<PathBuf> = dir.map(|f| f.unwrap().path()).collect();
            files.sort();
            for f in files {
                set.add(&std::fs::read(f).unwrap()).unwrap();
            }
        }
        let frames: Vec<(String, u32)> =
            set.styles().iter().filter_map(|s| Some((s.style.to_owned(), s.page_frame?))).collect();
        let pages = std::env::var_os("QVP_FRAME_PAGES").map_or_else(|| common::pages_dir().unwrap(), PathBuf::from);
        let beside = pages.parent().unwrap().join("letters");
        let letters = [pages.clone(), beside].into_iter().find(|d| d.join("042.qvl").exists());
        Some(Data { pages, letters, set: Arc::new(set), frames })
    }

    fn page(&self, n: u32) -> Page {
        Page::load(&std::fs::read(self.pages.join(format!("{n:03}.qvp"))).unwrap()).unwrap()
    }

    fn layer(&self, n: u32) -> Option<Vec<u8>> {
        std::fs::read(self.letters.as_ref()?.join(format!("{n:03}.qvl"))).ok()
    }

    fn run(&self, n: u32, frame: u32, spec: &LayoutSpec, letters: bool, order: Order) -> (f32, f32, usize, usize) {
        let mut p = self.page(n);
        let layer = letters.then(|| self.layer(n)).flatten();
        let attach = |p: &mut Page| {
            if let Some(bytes) = &layer {
                p.attach_letters(bytes).unwrap();
            }
        };
        let dress =
            DressSpec { page_frame: frame, labels: LABELS_PAGE_NUMBER | LABELS_MARGIN_MARK, ..DressSpec::default() };
        match order {
            Order::LayoutThenDress => {
                attach(&mut p);
                p.layout(spec);
                p.dress(&self.set, &dress).unwrap();
            }
            Order::DressThenLayout => {
                attach(&mut p);
                p.dress(&self.set, &dress).unwrap();
                p.layout(spec);
            }
            Order::LettersAfterLayout => {
                p.layout(spec);
                attach(&mut p);
                p.dress(&self.set, &dress).unwrap();
            }
            Order::LettersAfterDress => {
                p.layout(spec);
                p.dress(&self.set, &dress).unwrap();
                attach(&mut p);
                // a view can draw before it lays the page out again
                read(&mut p);
                p.layout(spec);
            }
        }
        read(&mut p)
    }
}

#[test]
fn borders_zooms_letters_and_orders_on_chosen_pages() {
    let Some(data) = Data::load() else { return };
    assert!(data.frames.len() > 1);
    let mut runs = 0;
    for n in FULL {
        for (style, frame) in &data.frames {
            for screen in SCREENS {
                for zoom in ZOOMS {
                    let spec = spec(screen, zoom);
                    for letters in [false, true] {
                        let first = data.run(n, *frame, &spec, letters, ORDERS[0]);
                        for order in &ORDERS[1..] {
                            let again = data.run(n, *frame, &spec, letters, *order);
                            let at = format!("page {n} {style} {screen:?} x{zoom} letters {letters} {order:?}");
                            assert_eq!((again.0, again.1, again.2), (first.0, first.1, first.2), "{at}");
                            runs += 1;
                        }
                    }
                }
            }
        }
    }
    println!("{runs} runs, letter layers: {}", data.letters.is_some());
}

/// Every page of the mushaf, each with the next border, size and order in turn.
#[test]
fn every_page_takes_a_border_with_its_letters() {
    let Some(data) = Data::load() else { return };
    for n in 1..=604u32 {
        for k in 0..3 {
            let i = n as usize + k;
            let (_, frame) = &data.frames[i % data.frames.len()];
            let spec = spec(SCREENS[i % 2], ZOOMS[1 + i % (ZOOMS.len() - 1)]);
            data.run(n, *frame, &spec, true, ORDERS[i % ORDERS.len()]);
        }
    }
}
