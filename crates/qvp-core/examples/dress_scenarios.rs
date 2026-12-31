//! Write the cross-wrapper dress scenarios: page 042 dressed in the ornament set of plain
//! shapes, in cases that reach every field a wrapper marshals.
//!
//! A case names a layout, a dress and an ink for the page's text. It records what the page then
//! is: its size and its fit, the height it takes at the printed pitch, what the dress reports of
//! itself, every label with its place, and everything there is to paint. A draw is a row of
//! numbers: placement, colour, flags, stroke width, part, the six numbers of its matrix, the box
//! of its outline's points in the outline's own units, then the offset and the colour of each
//! stop of its gradient.
//!
//! The passages are ayahs of the page in its medallion: on one row, on wrapped rows, cut to one
//! row with the medallion kept, with no medallions, and a medallion alone. Their draws are the
//! same rows. Every wrapper's test suite replays all of it and compares.
//!
//! The set is written next to the scenarios as hex, so a wrapper loads the same bytes. It is
//! [`testing::ornament_set`]: plain shapes, no licensed artwork.
//!
//! Run: cargo run -p qvp-core --release --example dress_scenarios -- dist/pages/042.qvp \
//!      conformance/scenarios/dress.json conformance/qvo2-dress.hex
use qvp_core::qvp_format::testing::{
    self, AYAH_MARK, LETTERING, MARGIN_FRAME, PAGE_FRAME, PLAQUED_FRAME, SURAH_HEADER,
};
use qvp_core::*;
use std::sync::Arc;

/// One page case: a name, a layout, a dress, and an ink for the text, 0 for the page's own.
struct Case {
    name: &'static str,
    spec: LayoutSpec,
    dress: DressSpec,
    ink: Rgba,
}

fn cases(page: &Page) -> Vec<Case> {
    // the printed margins a reader that crops to the ink cuts: the words' box, one unit out
    let ink = page.crop_bounds(&Target::Page, 1.0, true).expect("page 042 has words");
    let crop = LayoutSpec { crop_left: ink.x0, crop_right: page.width() - ink.x1, ..LayoutSpec::default() };
    let screen = |viewport_w: f32, viewport_h: f32| LayoutSpec {
        viewport_w,
        viewport_h,
        pad_top: 24.0,
        pad_bottom: 20.0,
        pad_left: 16.0,
        pad_right: 12.0,
        ..LayoutSpec::default()
    };
    let bare = |viewport_w: f32, viewport_h: f32| LayoutSpec { viewport_w, viewport_h, fill_height: true, ..crop };
    let whole = DressSpec {
        ayah_mark: AYAH_MARK,
        surah_header: SURAH_HEADER,
        page_frame: PAGE_FRAME,
        margin_frame: MARGIN_FRAME,
        labels: LABELS_ALL,
        ..DressSpec::default()
    };
    let case = |name, spec, dress| Case { name, spec, dress, ink: 0 };
    vec![
        case("a phone, every ornament and every label", screen(390.0, 844.0), whole.clone()),
        case(
            "a phone filled to its height, the labels in plaques",
            LayoutSpec { fill_height: true, ..screen(390.0, 844.0) },
            DressSpec {
                page_frame: PLAQUED_FRAME,
                lettering: LETTERING,
                labels: LABELS_SURAH_NAME | LABELS_JUZ | LABELS_PAGE_NUMBER,
                ..whole.clone()
            },
        ),
        case(
            "a wide screen, its content bounded, the margin mark in its plain medallion",
            LayoutSpec { fill_height: true, max_aspect_slack: 1.15, ..screen(1440.0, 900.0) },
            DressSpec {
                margin_frame: NONE,
                labels: LABELS_SURAH_NAME | LABELS_SURAH_NUMBER | LABELS_MARGIN_MARK,
                colors: vec![(LETTERING, 1, 0x80808040)],
                ..whole.clone()
            },
        ),
        case(
            "zoomed, the rows inside a longer border",
            LayoutSpec {
                reflow: Some(ReflowSpec { zoom: 2.0, ..ReflowSpec::default() }),
                keep_surround: true,
                ..screen(390.0, 844.0)
            },
            whole.clone(),
        ),
        case(
            "zoomed, the surround left out",
            LayoutSpec { reflow: Some(ReflowSpec { zoom: 2.0, ..ReflowSpec::default() }), ..screen(390.0, 844.0) },
            whole.clone(),
        ),
        Case {
            name: "every size and colour of the host, on a dark page",
            spec: screen(600.0, 900.0),
            dress: DressSpec {
                gap: 20.0,
                band_gap: 6.0,
                ayah_mark_scale: 1.2,
                page_frame_scale: 0.8,
                label_scale: 0.9,
                line_art: LINE_ART_AYAH_MARK,
                dark: true,
                colors: vec![
                    (PAGE_FRAME, 1, 0x336699ff),
                    (PAGE_FRAME, 3, 0xff000080),
                    (MARGIN_FRAME, 1, 0x996633ff),
                    (LETTERING, 0, 0xc0b090ff),
                ],
                ..whole.clone()
            },
            ink: 0xe8e4dcff,
        },
        Case {
            name: "line art in the ink of the text",
            spec: screen(390.0, 844.0),
            dress: DressSpec {
                line_art: LINE_ART_ALL,
                labels: LABELS_PAGE_NUMBER | LABELS_MARGIN_MARK,
                ..whole.clone()
            },
            ink: 0x3b2a14ff,
        },
        case(
            "labels alone, around a page cropped to its words",
            bare(390.0, 700.0),
            DressSpec { labels: LABELS_JUZ | LABELS_PAGE_NUMBER, ..DressSpec::default() },
        ),
        case(
            "medallions alone, on a page cropped to its words",
            bare(390.0, 700.0),
            DressSpec { ayah_mark: AYAH_MARK, ..DressSpec::default() },
        ),
        case(
            "at the binding of an open mushaf, the room for the margin mark all on the outer side",
            LayoutSpec { fill_height: true, ..screen(800.0, 700.0) },
            DressSpec { labels: LABELS_MARGIN_MARK, at_binding: true, ..whole },
        ),
    ]
}

const LABELS: [(u32, &str); 5] = [
    (LABELS_SURAH_NAME, "surah_name"),
    (LABELS_SURAH_NUMBER, "surah_number"),
    (LABELS_JUZ, "juz"),
    (LABELS_PAGE_NUMBER, "page_number"),
    (LABELS_MARGIN_MARK, "margin_mark"),
];
const LINE_ART: [(u32, &str); 4] = [
    (LINE_ART_AYAH_MARK, "ayah_mark"),
    (LINE_ART_SURAH_HEADER, "surah_header"),
    (LINE_ART_PAGE_FRAME, "page_frame"),
    (LINE_ART_MARGIN_FRAME, "margin_frame"),
];

/// The names of the bits that are set, as a JSON list.
fn names(bits: u32, of: &[(u32, &str)]) -> String {
    let set: Vec<String> =
        of.iter().filter(|(bit, _)| bits & bit != 0).map(|(_, name)| format!("\"{name}\"")).collect();
    format!("[{}]", set.join(", "))
}

fn numbers(v: &[f32]) -> String {
    format!("[{}]", v.iter().map(f32::to_string).collect::<Vec<_>>().join(", "))
}

/// A dress as a wrapper takes it: every field, and an ornament that is not worn left out.
fn dress_json(d: &DressSpec) -> String {
    let mut out = vec![];
    for (name, i) in [
        ("ayahMark", d.ayah_mark),
        ("surahHeader", d.surah_header),
        ("pageFrame", d.page_frame),
        ("marginFrame", d.margin_frame),
        ("lettering", d.lettering),
    ] {
        if i != NONE {
            out.push(format!("\"{name}\": {i}"));
        }
    }
    out.push(format!("\"labels\": {}", names(d.labels, &LABELS)));
    for (name, v) in [
        ("gap", d.gap),
        ("bandGap", d.band_gap),
        ("ayahMarkScale", d.ayah_mark_scale),
        ("pageFrameScale", d.page_frame_scale),
        ("labelScale", d.label_scale),
    ] {
        out.push(format!("\"{name}\": {v}"));
    }
    out.push(format!("\"atBinding\": {}", d.at_binding));
    out.push(format!("\"lineArt\": {}", names(d.line_art, &LINE_ART)));
    out.push(format!("\"dark\": {}", d.dark));
    let colors: Vec<String> = d.colors.iter().map(|(o, p, c)| format!("[{o}, {p}, {c}]")).collect();
    out.push(format!("\"colors\": [{}]", colors.join(", ")));
    format!("{{{}}}", out.join(", "))
}

/// One draw as a row of numbers.
fn draw_json(t: &OrnamentDraw, outline: &Outline, stops: &[qvp_core::GradientStop]) -> String {
    let [mut x0, mut y0, mut x1, mut y1] = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    for &[x, y] in outline.pts.as_chunks::<2>().0 {
        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
    }
    let mut row = format!("[{}, {}, {}, {}, {}", t.placement, t.color, t.flags, t.stroke_width, t.part);
    for v in t.transform.iter().chain(&[x0, y0, x1, y1]) {
        row += &format!(", {v}");
    }
    for s in &stops[t.first_stop as usize..(t.first_stop + t.n_stops) as usize] {
        row += &format!(", {}, {}", s.offset, s.color);
    }
    row + "]"
}

/// Rows of a JSON list, each on a line of its own.
fn list(rows: &[String]) -> String {
    if rows.is_empty() {
        "[]".into()
    } else {
        format!("[\n       {}\n     ]", rows.join(",\n       "))
    }
}

fn page_case(page: &mut Page, set: &Arc<Ornaments>, case: &Case) -> String {
    let Case { name, spec, dress, ink } = case;
    page.undress();
    page.set_default_ink(if *ink == 0 { DEFAULT_INK } else { *ink });
    page.layout(spec);
    page.dress(set, dress).expect("the plain set dresses page 042");
    let printed_height = page.printed_height(spec);
    let l = page.current_layout().unwrap();
    let d = page.dress_of().unwrap();
    let mut laid = format!(
        "\"viewportW\": {}, \"viewportH\": {}, \"padTop\": {}, \"padBottom\": {}, \"padLeft\": {}, \"padRight\": {}",
        spec.viewport_w, spec.viewport_h, spec.pad_top, spec.pad_bottom, spec.pad_left, spec.pad_right
    );
    if spec.fill_height {
        laid += ", \"fillHeight\": true";
    }
    if spec.keep_surround {
        laid += ", \"keepSurround\": true";
    }
    for (key, v) in
        [("cropLeft", spec.crop_left), ("cropRight", spec.crop_right), ("maxAspectSlack", spec.max_aspect_slack)]
    {
        if v != 0.0 {
            laid += &format!(", \"{key}\": {v}");
        }
    }
    if let Some(r) = spec.reflow {
        laid += &format!(", \"reflow\": {{\"zoom\": {}}}", r.zoom);
    }
    let labels: Vec<String> = page
        .dress_labels()
        .iter()
        .map(|l| {
            format!(
                "{{\"label\": \"{}\", \"number\": {}, \"side\": \"{}\", \"isDrawn\": {}, \"place\": {}, \"ink\": {}, \"baseline\": {}}}",
                match l.kind {
                    PageLabelKind::SurahName => "surah_name",
                    PageLabelKind::SurahNumber => "surah_number",
                    PageLabelKind::Juz => "juz",
                    PageLabelKind::Hizb => "hizb",
                    PageLabelKind::PageNumber => "page_number",
                    PageLabelKind::MarginMark => "margin_mark",
                },
                l.number,
                match l.side {
                    LabelSide::Left => "left",
                    LabelSide::Center => "center",
                    LabelSide::Right => "right",
                },
                l.is_drawn,
                numbers(&l.place),
                numbers(&l.ink),
                l.baseline
            )
        })
        .collect();
    let draws: Vec<String> =
        d.draws.iter().map(|t| draw_json(t, page.dress_outline(t.outline).unwrap(), &d.stops)).collect();
    let or_null = |i: u32| if i == NONE { "null".to_string() } else { i.to_string() };
    format!(
        concat!(
            "    {{\"name\": \"{}\",\n",
            "     \"spec\": {{{}}},\n",
            "     \"dress\": {},\n",
            "     \"ink\": {},\n",
            "     \"layout\": {{\"scale\": {}, \"offsetX\": {}, \"offsetY\": {}, \"contentW\": {}, \"contentH\": {}, \"fitScale\": {}, \"fitX\": {}, \"fitY\": {}}},\n",
            "     \"printedHeight\": {},\n",
            "     \"info\": {{\"ayahMark\": {}, \"surahHeader\": {}, \"pageFrame\": {}, \"marginFrame\": {}, \"lettering\": {}, \"ayahMarks\": {}, \"surahHeaders\": {}, \"frameRepeats\": {}, \"labels\": {}, \"draws\": {}, \"viewBox\": {}}},\n",
            "     \"labels\": {},\n",
            "     \"draws\": {}}}"
        ),
        name,
        laid,
        dress_json(dress),
        ink,
        l.scale,
        l.offset_x,
        l.offset_y,
        l.content_w,
        l.content_h,
        l.fit_scale,
        l.fit_x,
        l.fit_y,
        printed_height,
        or_null(d.spec().ayah_mark),
        or_null(d.spec().surah_header),
        or_null(d.spec().page_frame),
        or_null(d.spec().margin_frame),
        or_null(d.lettering()),
        d.n_ayah_marks,
        d.n_surah_headers,
        d.n_frame_repeats,
        d.labels.len(),
        d.draws.len(),
        numbers(&d.view_box),
        list(&labels),
        list(&draws)
    )
}

/// The dressed passages of 2:253-256 and the medallion of 2:255, each as a JSON case.
fn passage_cases(page: &Page, set: &Arc<Ornaments>) -> Vec<String> {
    let (surah, from, to) = (2, 253, 256);
    let own = DressSpec { ayah_mark: AYAH_MARK, ..DressSpec::default() };
    // a page's whole spec works on a passage, which wears the medallion alone
    let whole = DressSpec {
        surah_header: SURAH_HEADER,
        page_frame: PAGE_FRAME,
        margin_frame: MARGIN_FRAME,
        labels: LABELS_ALL,
        ayah_mark_scale: 1.0,
        dark: true,
        ..own.clone()
    };
    let lines = DressSpec {
        ayah_mark_scale: 1.2,
        line_art: LINE_ART_AYAH_MARK,
        colors: vec![(AYAH_MARK, 4, 0xff0000ff)],
        ..own.clone()
    };
    let row = PassageSpec { scale: 0.9, ..PassageSpec::default() };
    let wrapped = PassageSpec { width: 300.0, align: Align::Justified, ..row };
    let cut = PassageSpec { width: 300.0, max_rows: 1, keep_ayah_mark: true, ellipsis_width: 9.0, ..row };
    let omit = PassageSpec { width: 300.0, omit_ayah_marks: true, ..row };
    let runs =
        [(false, &whole, row), (false, &lines, wrapped), (false, &own, cut), (false, &own, omit), (true, &lines, row)];
    let mut out = Vec::new();
    for (alone, dress, spec) in runs {
        let mut passage = if alone {
            Passage::load_ayah_mark(&[page], surah, 255).expect("the medallion of 2:255 is on page 042")
        } else {
            Passage::load(&[page], surah, from, to).expect("2:253-256 is on page 042")
        };
        assert!(passage.dress(set, dress), "the plain set dresses the passage");
        let l = passage.layout(&spec).expect("the spec is in range").clone();
        let d = passage.dress_of().expect("a dressed layout");
        let ornaments: Vec<String> =
            d.draws.iter().map(|t| draw_json(t, passage.dress_outline(t.outline).unwrap(), &d.stops)).collect();
        let (first, last) = if alone { (255, 255) } else { (from, to) };
        out.push(format!(
            concat!(
                "    {{\"surah\": {}, \"from\": {}, \"to\": {}, \"ayahMark\": {},\n",
                "     \"dress\": {},\n",
                "     \"spec\": {{\"width\": {}, \"scale\": {}, \"align\": \"{}\", \"maxRows\": {}, \"keepAyahMark\": {}, \"omitAyahMarks\": {}, \"ellipsisWidth\": {}}},\n",
                "     \"layout\": {{\"width\": {}, \"height\": {}, \"scale\": {}, \"draws\": {}, \"words\": {}, \"placements\": {}}},\n",
                "     \"ornaments\": {}}}"
            ),
            surah,
            first,
            last,
            alone,
            dress_json(dress),
            spec.width,
            spec.scale,
            match spec.align {
                Align::Right => "right",
                Align::Center => "center",
                Align::Justified => "justified",
            },
            spec.max_rows,
            spec.keep_ayah_mark,
            spec.omit_ayah_marks,
            spec.ellipsis_width,
            l.width,
            l.height,
            l.scale,
            l.draws.len(),
            l.words.len(),
            l.placements.len(),
            list(&ornaments)
        ));
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let page_path = args.get(1).map(String::as_str).unwrap_or("dist/pages/042.qvp");
    let out_path = args.get(2).map(String::as_str).unwrap_or("conformance/scenarios/dress.json");
    let hex_path = args.get(3).map(String::as_str).unwrap_or("conformance/qvo2-dress.hex");
    let bytes = std::fs::read(page_path).expect("read page");
    let mut page = Page::load(&bytes).expect("load page");
    let qvo = testing::ornament_set().encode();
    let set = Arc::new(Ornaments::load(&qvo).expect("load the set it just wrote"));
    let hex: String = qvo.iter().map(|b| format!("{b:02x}")).collect();
    let hex = hex.as_bytes().chunks(64).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join("\n");

    let cases: Vec<String> = cases(&page).iter().map(|c| page_case(&mut page, &set, c)).collect();
    page.undress();
    let passages = passage_cases(&page, &set);
    let json = format!(
        concat!(
            "{{\n  \"page\": \"042.qvp\",\n  \"ornaments\": \"qvo2-dress.hex\",\n  \"tolerance\": 0.001,\n",
            "  \"cases\": [\n{}\n  ],\n",
            "  \"passages\": [\n{}\n  ]\n}}\n"
        ),
        cases.join(",\n"),
        passages.join(",\n")
    );
    std::fs::create_dir_all(std::path::Path::new(out_path).parent().unwrap()).expect("mkdir");
    std::fs::write(out_path, json).expect("write scenarios");
    std::fs::write(hex_path, hex + "\n").expect("write the set");
    println!("{out_path}: {} cases, {} passages; {hex_path}: {} bytes", cases.len(), passages.len(), qvo.len());
}
