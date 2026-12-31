//! conformance/core.tsv: what the engine answers for the things 1.0 moved into the core.
use qvp_core::meta::Language;
use qvp_core::{Atlas, HighlightStyle, Lineage, Ornaments, Tajweed};
use qvp_core::{LayoutSpec, Page, ReflowSpec};
mod common;

fn hex(text: &str) -> Vec<u8> {
    let digits: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    digits.chunks(2).map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap()).collect()
}

fn rows(kind: &str) -> Vec<Vec<&'static str>> {
    include_str!("../../../conformance/core.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|f| f[0] == kind)
        .map(|f| f[1..].to_vec())
        .collect()
}

fn page() -> Page {
    Page::load(&hex(include_str!("../../../conformance/qvp1-letters.hex"))).unwrap()
}

#[test]
fn page_labels() {
    for f in rows("label") {
        let language = if f[0] == "ar" { Language::Arabic } else { Language::English };
        assert_eq!(page().page_label(language), f[1]);
    }
}

#[test]
fn the_band_follows_the_selection() {
    let mut p = page();
    p.set_selection_band(Some(HighlightStyle::default()));
    let mut now = 0.0;
    for f in rows("select") {
        p.select(f[0].parse().ok(), f[1].parse().ok());
        now += 10_000.0;
        p.tick(now);
        let under: Vec<String> =
            p.highlight_handles().into_iter().flat_map(|h| p.highlight_words(h)).map(|w| w.to_string()).collect();
        let under = if under.is_empty() { "-".into() } else { under.join(",") };
        assert_eq!(under, f[2], "{f:?}");
    }
    p.select(Some(0), Some(1));
    p.set_selection_band(None);
    p.tick(now + 10_000.0);
    assert!(p.highlight_handles().is_empty(), "no band once it is off");
}

#[test]
fn a_decoration_is_placed_with_its_line() {
    let mut p = page();
    assert_eq!(p.decoration_placement(0), None, "no layout yet");
    p.layout(&Default::default());
    assert_eq!(p.decoration_placement(u32::MAX), None, "no such decoration");
}

#[test]
fn a_decoration_is_placed_with_its_group_on_a_reflowed_page() {
    let Some(mut p) = common::page(42) else { return };
    let spec = LayoutSpec { viewport_w: 390.0, viewport_h: 844.0, ..Default::default() };
    let n = p.data().decorations.len() as u32;
    let line_dy = p.layout(&spec).line_dy.clone();
    for i in 0..n {
        let line = p.data().decorations[i as usize].line as usize;
        let got = p.decoration_placement(i).unwrap();
        let dy = line_dy.get(line).copied().unwrap_or(0.0);
        assert_eq!((got.dx, got.dy, got.kx, got.ky), (0.0, dy, 1.0, 1.0), "decoration {i}");
    }
    let reflowed = LayoutSpec { reflow: Some(ReflowSpec { zoom: 2.0, ..Default::default() }), ..spec };
    let l = p.layout(&reflowed).clone();
    for i in 0..n {
        let first = p.data().decorations[i as usize].first_path as usize;
        // none for a decoration the reflow leaves out, such as the page number
        assert_eq!(p.decoration_placement(i), l.groups.get(l.path_group[first] as usize).copied(), "decoration {i}");
    }
}

#[test]
fn ornament_styles() {
    let set = Ornaments::load(&hex(include_str!("../../../conformance/qvo2-dress.hex"))).unwrap();
    let at = |i: Option<u32>| i.map_or("-".to_string(), |i| i.to_string());
    let got: Vec<Vec<String>> = set
        .styles()
        .into_iter()
        .map(|s| {
            let lineage = match s.lineage {
                Lineage::Scan => "scan",
                Lineage::Font => "font",
                Lineage::Vector => "vector",
            };
            vec![
                s.style.into(),
                s.riwayah.into(),
                lineage.into(),
                at(s.ayah_mark),
                at(s.surah_header),
                at(s.page_frame),
                at(s.margin_frame),
            ]
        })
        .collect();
    assert_eq!(got, rows("style"));
}

#[test]
fn a_tajweed_scheme() {
    let t = Tajweed::decode(&hex(include_str!("../../../conformance/qtd1.hex"))).unwrap();
    let info = t.info();
    let text =
        |of: &[(String, String)], l: &str| of.iter().find(|(k, _)| k == l).map_or("-".to_string(), |(_, v)| v.clone());
    assert_eq!(
        rows("scheme")[0],
        [
            info.scheme.clone(),
            info.riwayah.clone(),
            text(&info.name, "ar"),
            text(&info.name, "en"),
            text(&info.short_name, "en")
        ]
    );
    let classes: Vec<Vec<String>> = info
        .classes
        .iter()
        .enumerate()
        .map(|(i, c)| {
            vec![
                i.to_string(),
                c.id.clone(),
                format!("{:08x}", t.class_color(i as u32).unwrap()),
                c.priority.to_string(),
                text(&c.label, "ar"),
                text(&c.label, "en"),
            ]
        })
        .collect();
    assert_eq!(classes, rows("class"));
    let legend: Vec<Vec<String>> = info
        .legend
        .iter()
        .map(|e| {
            let members: Vec<String> = e.classes.iter().map(u32::to_string).collect();
            vec![format!("{:08x}", e.color), members.join(","), text(&e.label, "ar"), text(&e.label, "en")]
        })
        .collect();
    assert_eq!(legend, rows("legend"));
}

#[test]
fn a_load_that_fails_says_why() {
    for f in rows("error") {
        let bytes = hex(f[1]);
        let why = match f[0] {
            "page" => Page::load(&bytes).err().map(|e| e.to_string()),
            "atlas" => Atlas::decode(&bytes).err().map(|e| e.to_string()),
            "ornaments" => Ornaments::load(&bytes).err().map(|e| e.to_string()),
            _ => Tajweed::decode(&bytes).err().map(|e| e.to_string()),
        };
        assert_eq!(why.as_deref(), Some(f[2]), "{f:?}");
    }
}
