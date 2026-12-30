//! conformance/parsing.tsv: the strings every wrapper reads alike, against the core that reads them.
use qvp_core::color::parse_color;
use qvp_core::target::{parse_target, Target, TargetKey};

#[test]
fn the_shared_cases() {
    let cases = include_str!("../../../conformance/parsing.tsv");
    for line in cases.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] == "color" {
            let want = (f[2] != "-").then(|| (u32::from_str_radix(f[2], 16).unwrap(), f[3] == "1"));
            assert_eq!(parse_color(f[1]), want, "{line}");
            continue;
        }
        let got = parse_target(f[1]).map(|k| match k {
            TargetKey::Word(s, a, w) => format!("word {s} {a} {w}"),
            TargetKey::Target(t) => match t {
                Target::Page => "0 0 0 0".into(),
                Target::Ayah(s, a) => format!("3 {s} {a} 0"),
                Target::AyahRange(s, a, b) => format!("4 {s} {a} {b}"),
                Target::Line(l) => format!("5 {l} 0 0"),
                Target::Surah(s) => format!("6 {s} 0 0"),
                other => format!("{other:?}"),
            },
        });
        assert_eq!(got.as_deref().unwrap_or("-"), f[2], "{line}");
    }
}
