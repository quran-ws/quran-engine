//! The names at the head of a page framed by a border with places for them, over every page of
//! the mushaf and every such frame: each name is large enough to read, stands inside its
//! place, and no surah of the page goes unreported.
//!
//! Needs dist/pages from scripts/sync-test-data.sh, ornaments.qvo included. Skipped when the
//! data is missing unless QVP_REQUIRE_DATA is set. The rule is run on the 1441 and on the 1405
//! mushaf by running the suite on each.
mod common;

use common::released_ornaments;
use qvp_core::qvp_format::ornaments::*;
use qvp_core::*;
use std::sync::Arc;

/// The least size of a name against the size a single name of ordinary length gets in the
/// same frame, as the engine states it.
const LEAST: f32 = 0.75;

/// The names of one dressed page: the size of each, in px for a unit of the lettering.
struct Head {
    page: u32,
    surahs: usize,
    sizes: Vec<f32>,
}

/// Every name at the head of every page in frame `frame`, and what is wrong with any of them.
fn check(set: &Arc<Ornaments>, frame: u32, pages: &mut [Page]) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut heads = Vec::new();
    for p in pages {
        let n = p.page_number() as u32;
        let labels = LABELS_SURAH_NAME | LABELS_SURAH_NUMBER | LABELS_JUZ | LABELS_PAGE_NUMBER;
        p.dress(set, &DressSpec { page_frame: frame, labels, ..DressSpec::default() }).unwrap();
        p.layout(&LayoutSpec { viewport_w: 390.0, viewport_h: 844.0, ..LayoutSpec::default() });
        let at = p.dress_of().unwrap().lettering() as usize;
        let lettering = set.set().ornaments[at].lettering().unwrap();
        let all = p.dress_labels();
        if all.is_empty() {
            continue; // an opening page
        }
        // the surahs the print names at this head, from the pages its label set lists for each
        // name; on a page it lists none for, those of the page
        let on_page = |s: u16| p.data().ayahs.iter().any(|a| a.surah == s);
        let listed = lettering.head_pages.iter().filter(|h| (h.first as u32..=h.last as u32).contains(&n));
        let mut surahs: Vec<u16> = listed.map(|h| h.surah).filter(|&s| on_page(s)).collect();
        surahs.sort_unstable();
        surahs.dedup();
        if surahs.is_empty() {
            surahs = p.running_head().surahs;
        }
        let said = all.iter().filter(|l| l.kind == PageLabelKind::SurahName);
        let mut said: Vec<u16> = said.map(|l| l.number as u16).collect();
        said.sort_unstable();
        if said != surahs {
            wrong.push(format!("page {n}: the head names {said:?}, the print {surahs:?}"));
        }
        let mut head = Head { page: n, surahs: surahs.len(), sizes: vec![] };
        for l in all.iter().filter(|l| l.is_drawn) {
            let kind = match l.kind {
                PageLabelKind::SurahName => LabelKind::Surah,
                PageLabelKind::Juz => LabelKind::Juz,
                PageLabelKind::Hizb => LabelKind::Hizb,
                _ => continue,
            };
            let drawing = lettering.label(kind, l.number as u16).unwrap();
            head.sizes.push((l.ink[2] - l.ink[0]) / (drawing.ink[1] - drawing.ink[0]));
            // the place is the text's room inside the plaque: a tall letter may rise a little
            // over it, by less than the plaque has around it
            let over = 0.1 * (l.place[3] - l.place[1]);
            let across = l.ink[0] >= l.place[0] - 0.05 && l.ink[2] <= l.place[2] + 0.05;
            if !across || l.ink[1] < l.place[1] - over || l.ink[3] > l.place[3] + over {
                wrong.push(format!("page {n}: {:?} {} is outside its place", l.kind, l.number));
            }
        }
        if !surahs.is_empty() && !all.iter().any(|l| l.is_drawn && l.kind == PageLabelKind::SurahName) {
            wrong.push(format!("page {n}: no surah is named"));
        }
        heads.push(head);
    }
    let mut single: Vec<f32> =
        heads.iter().filter(|h| h.surahs == 1).filter_map(|h| h.sizes.first().copied()).collect();
    single.sort_by(f32::total_cmp);
    // the upper quarter: a name that neither it nor the juz beside it holds down
    let ordinary = single[single.len() * 3 / 4];
    for h in &heads {
        let (low, high) = h.sizes.iter().fold((f32::INFINITY, 0.0f32), |a, &s| (a.0.min(s), a.1.max(s)));
        if low < 0.999 * LEAST * ordinary {
            wrong.push(format!("page {}: a name at {:.2} of the ordinary size", h.page, low / ordinary));
        }
        if high > 1.001 * low {
            wrong.push(format!("page {}: two sizes", h.page));
        }
    }
    wrong
}

fn mushaf() -> Option<Vec<Page>> {
    (1..=604).map(common::page).collect()
}

fn plaqued(set: &Ornaments) -> impl Iterator<Item = (u32, &Ornament)> {
    let all = set.set().ornaments.iter().enumerate();
    all.filter(|(_, o)| o.border().is_some_and(Border::has_label_places)).map(|(i, o)| (i as u32, o))
}

#[test]
fn every_name_at_the_head_can_be_read() {
    let (Some(set), Some(mut pages)) = (released_ornaments(), mushaf()) else {
        return;
    };
    let mut wrong = Vec::new();
    let mut frames = 0;
    for (frame, o) in plaqued(&set) {
        frames += 1;
        let found = check(&set, frame, &mut pages);
        if !found.is_empty() {
            wrong.push(format!("{}: {} faults, {:?}", o.style, found.len(), &found[..found.len().min(6)]));
        }
    }
    assert!(frames > 0, "no frame with places for names");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The check above sees a name that no widening can make readable: a lettering with a surah
/// name many times as long as any.
#[test]
fn a_name_too_long_for_its_place_is_seen() {
    let (Some(set), Some(mut pages)) = (released_ornaments(), mushaf()) else {
        return;
    };
    let (frame, _) = plaqued(&set).next().expect("no frame with places for names");
    let mut raw = set.set().clone();
    for o in &mut raw.ornaments {
        if let Extra::Lettering(l) = &mut o.extra {
            for label in l.labels.iter_mut().filter(|l| (l.kind, l.number) == (LabelKind::Surah, 2)) {
                label.width *= 8.0;
                label.ink[1] *= 8.0;
            }
        }
    }
    let found = check(&Arc::new(Ornaments::new(raw)), frame, &mut pages);
    assert!(found.iter().any(|f| f.contains("of the ordinary size")), "{found:?}");
}
