//! The running head and the margin marks of every page, against the divisions the page data
//! itself marks.
//!
//! A page stores only the divisions that begin on it, so the engine places every other page
//! with a table of its own. Here the divisions are carried from page to page instead, and the
//! two have to agree on all 604 pages.
//!
//! Needs dist/pages from scripts/sync-test-data.sh. Skipped when the data is missing unless
//! QVP_REQUIRE_DATA is set.
mod common;

use qvp_core::qvp_format::ornaments::MarkKind;
use qvp_core::qvp_format::testing::ornament_set;
use qvp_core::*;
use std::collections::HashMap;
use std::sync::Arc;

/// The value named most often, and the first of two named as often.
fn most(of: &[u16]) -> u16 {
    let mut seen: Vec<(u16, usize)> = vec![];
    for &v in of {
        match seen.iter_mut().find(|s| s.0 == v) {
            Some(s) => s.1 += 1,
            None => seen.push((v, 1)),
        }
    }
    seen.iter().fold((0, 0), |best, &s| if s.1 > best.1 { s } else { best }).0
}

#[test]
fn every_running_head_names_the_divisions_of_the_page_data() {
    if common::pages_dir().is_none() {
        return;
    }
    let mut quarter = 0u16;
    let mut two_or_more = 0;
    for n in 1..=604 {
        let p = common::page(n).unwrap();
        let d = p.data();
        // the quarter each ayah of the page is in, carried over from the page before
        let mut of_ayah = HashMap::new();
        for a in &d.ayahs {
            if a.fragment <= 1 && a.flags != 0 && a.rubu_al_hizb != 0 {
                assert_eq!(a.rubu_al_hizb, quarter + 1, "page {n}: the quarters follow each other");
                quarter = a.rubu_al_hizb;
            }
            of_ayah.insert((a.surah, a.ayah), quarter);
        }
        let mut lines: Vec<(u16, u16, u16)> = vec![];
        for l in d.lines.iter().filter(|l| l.n_words > 0) {
            let words = &d.words[l.first_word as usize..(l.first_word + l.n_words) as usize];
            let named = |f: &dyn Fn(u16) -> u16| {
                most(&words.iter().map(|w| f(of_ayah[&(w.surah, w.ayah)])).collect::<Vec<_>>())
            };
            let surah = most(&words.iter().map(|w| w.surah).collect::<Vec<_>>());
            lines.push((surah, named(&|q| (q - 1) / 8 + 1), named(&|q| (q - 1) / 4 + 1)));
        }
        let of = |f: fn(&(u16, u16, u16)) -> u16| most(&lines.iter().map(f).collect::<Vec<_>>());
        let head = p.running_head();
        assert_eq!((head.juz, head.hizb), (of(|l| l.1), of(|l| l.2)), "page {n}");
        let begins: Vec<u16> = d.ayahs.iter().filter(|a| a.ayah == 1 && a.fragment <= 1).map(|a| a.surah).collect();
        if begins.len() > 1 {
            two_or_more += 1;
            assert_eq!(head.surahs, begins, "page {n}");
        } else {
            assert_eq!(head.surahs, [of(|l| l.0)], "page {n}");
        }
    }
    assert_eq!(quarter, 240, "the mushaf has 240 quarters");
    assert!(two_or_more > 10, "{two_or_more}");
}

#[test]
fn every_division_sajdah_and_silence_has_its_mark() {
    if common::pages_dir().is_none() {
        return;
    }
    // the plain set, with a mark for each silence of the mushaf
    let mut raw = ornament_set();
    let lettering = raw.ornaments.last_mut().unwrap();
    if let qvp_core::qvp_format::ornaments::Extra::Lettering(l) = &mut lettering.extra {
        let silence = l.marks.iter().find(|m| m.kind == MarkKind::Saktah).unwrap().clone();
        l.marks.extend(
            [(18, 1), (69, 28), (75, 27), (83, 14)].map(|(surah, ayah)| qvp_core::qvp_format::ornaments::MarginMark {
                surah,
                ayah,
                ..silence.clone()
            }),
        );
    }
    let set = Arc::new(Ornaments::new(raw));
    let mut seen: HashMap<u32, u32> = HashMap::new();
    let mut quarters = 0;
    for n in 1..=604 {
        let mut p = common::page(n).unwrap();
        p.dress(&set, &DressSpec { labels: LABELS_MARGIN_MARK, ..DressSpec::default() }).unwrap();
        let marks = p.dress_labels();
        marks.iter().for_each(|m| *seen.entry(m.number).or_default() += 1);
        if n > 2 {
            quarters += p.data().ayahs.iter().filter(|a| a.fragment <= 1 && a.flags != 0 && a.rubu_al_hizb > 1).count();
        }
        // from the top of the page down, and no two over each other
        assert!(marks.windows(2).all(|m| m[0].ink[3] <= m[1].ink[1] + 0.02), "page {n}: {marks:?}");
    }
    let of = |kind: MarkKind| seen.get(&(kind as u32)).copied().unwrap_or(0);
    let divisions =
        [MarkKind::RubuAlHizb, MarkKind::NisfAlHizb, MarkKind::ThalathatArbaAlHizb, MarkKind::Hizb, MarkKind::Juz];
    assert_eq!(divisions.map(of).iter().sum::<u32>() as usize, quarters);
    assert_eq!((of(MarkKind::Juz), of(MarkKind::Hizb)), (29, 30));
    assert_eq!((of(MarkKind::RubuAlHizb), of(MarkKind::NisfAlHizb), of(MarkKind::ThalathatArbaAlHizb)), (60, 60, 60));
    assert!(of(MarkKind::Saktah) >= 4, "{seen:?}");
    // 15 ayahs of sajdah: some share the mark of a division, the rest have their own
    assert!((8..=15).contains(&of(MarkKind::Sajdah)), "{seen:?}");
}
