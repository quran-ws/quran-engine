//! The small ornament files of a data release draw what the whole set draws, for every style and
//! every kind, loaded one by one in any order.
//!
//! `QVP_ORNAMENT_FILES` names a directory scripts/package-ornaments.sh wrote (`dist/ornaments`).
//! Needs dist/pages too, ornaments.qvo of the same build included. A check of a release before
//! it is published (docs/standards/RELEASING.md): skipped when `QVP_ORNAMENT_FILES` is unset.
mod common;

use qvp_core::qvp_format::ornaments::*;
use qvp_core::*;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const PAGES: [u32; 4] = [2, 42, 187, 604];
const KINDS: [&str; 6] = ["surah-headers", "page-frames", "margin-frames", "ayah-markers", "labels", "opening-frames"];

/// What a dressed page paints, by shape and not by the numbers a set gives its outlines.
fn painted(page: &mut Page, set: &Arc<Ornaments>, spec: &DressSpec, what: &str) -> Vec<String> {
    let dress = page.dress(set, spec).unwrap_or_else(|| panic!("{what}: {spec:?} is refused")).clone();
    let mut out = vec![format!("{:?} {:?}", dress.view_box, dress.labels)];
    out.extend(dress.draws.iter().map(|d| {
        let stops = &dress.stops[d.first_stop as usize..][..d.n_stops as usize];
        let flat = OrnamentDraw { outline: 0, first_stop: 0, ..*d };
        format!("{flat:?} {stops:?} {:?}", page.dress_outline(d.outline).expect("an outline"))
    }));
    out
}

/// The ornaments of `style` that `set` has, of the kinds asked for.
fn wear(set: &Ornaments, style: &str, frame_of: &str, kinds: &[&str]) -> DressSpec {
    let pick = |kind, style: &str| set.set().find(kind, style).map_or(NONE, |i| i as u32);
    let has = |k| kinds.contains(&k);
    let mut spec = DressSpec::default();
    if has("ayah-markers") {
        spec.ayah_mark = pick(OrnamentKind::AyahMark, style);
    }
    if has("surah-headers") {
        spec.surah_header = pick(OrnamentKind::SurahHeader, style);
    }
    if has("page-frames") {
        spec.page_frame = pick(OrnamentKind::PageFrame, frame_of);
    }
    if has("margin-frames") {
        spec.margin_frame = pick(OrnamentKind::MarginFrame, style);
    }
    if has("labels") {
        spec.labels = LABELS_ALL;
    }
    spec
}

fn load(files: &[PathBuf]) -> Arc<Ornaments> {
    let mut set = Ornaments::load(&std::fs::read(&files[0]).unwrap()).unwrap();
    for f in &files[1..] {
        set.add(&std::fs::read(f).unwrap()).unwrap();
    }
    Arc::new(set)
}

#[test]
fn small_files_draw_what_the_whole_set_draws() {
    let Some(dir) = std::env::var_os("QVP_ORNAMENT_FILES") else {
        eprintln!("skip: QVP_ORNAMENT_FILES names no ornament files");
        return;
    };
    let dir = Path::new(&dir);
    let Some(whole) = common::released_ornaments() else { return };
    let mut folders: Vec<PathBuf> =
        std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_dir()).collect();
    folders.sort();
    assert!(folders.len() > 1);
    let mut pages: Vec<Page> = PAGES.iter().map(|&n| common::page(n).unwrap()).collect();
    let spec = LayoutSpec { viewport_w: 393.0, viewport_h: 700.0, ..LayoutSpec::default() };
    pages.iter_mut().for_each(|p| {
        p.layout(&spec);
    });
    let mut compared = 0;
    for folder in folders {
        let style = folder.file_name().unwrap().to_str().unwrap().to_owned();
        let files: Vec<PathBuf> =
            KINDS.iter().map(|k| folder.join(format!("{k}.qvo"))).filter(|f| f.exists()).collect();
        let kinds: Vec<&str> = files.iter().map(|f| f.file_stem().unwrap().to_str().unwrap()).collect();
        // a colouring of the opening frames is worn with the page frame of the style it colours,
        // which has no file in this folder
        let frame_of = style.strip_suffix("-coloured").unwrap_or(&style);
        let coloured = frame_of != style && folder.join("opening-frames.qvo").exists();
        let borrowed_frame = coloured.then(|| dir.join(frame_of).join("page-frames.qvo"));
        let frame_of = if coloured { frame_of } else { style.as_str() };
        // margin words are lettered for the mushaf of the margin frame: its own labels, or those of
        // the mushafs that have pages when it has none
        let own = dir.join(&style).join("labels.qvo");
        let own = if own.exists() { own } else { dir.join(PAGE_LETTERING).join("labels.qvo") };
        let lettering = kinds.contains(&"margin-frames").then_some(own);
        // the whole set holds no decorated frame: an app of today adds the mushaf's opening file
        let opening = folder.join("opening-frames.qvo");
        let opening = opening.exists().then_some(opening);
        let want_set = match &opening {
            Some(_) => {
                let file = common::data(&format!("pages/opening/opening-{style}.qvo")).expect("the opening file");
                Arc::new(whole.with(&file).unwrap().expect("the frames are new to the whole set"))
            }
            None => whole.clone(),
        };
        let all = folder.join("all.qvo");
        let mut sets = vec![(
            "all",
            load(
                &[all]
                    .into_iter()
                    .chain(opening.clone())
                    .chain(borrowed_frame.clone())
                    .chain(lettering.clone())
                    .collect::<Vec<_>>(),
            ),
        )];
        let mut order: Vec<PathBuf> =
            files.iter().cloned().chain(borrowed_frame.clone()).chain(lettering.clone()).collect();
        sets.push(("one by one", load(&order)));
        order.reverse();
        sets.push(("reversed", load(&order)));
        // each kind alone, and all of them
        // a margin frame shows only with the margin words, so it is asked for with the labels
        let mut asked: Vec<Vec<&str>> = kinds
            .iter()
            .filter(|k| **k != "labels")
            // a decorated frame is taken with a page frame: a style without one, and no colouring
            // of another, has no way to wear it
            .filter(|k| **k != "opening-frames" || kinds.contains(&"page-frames") || coloured)
            .map(|&k| match k {
                "margin-frames" => vec![k, "labels"],
                "opening-frames" => vec!["page-frames", k],
                _ => vec![k],
            })
            .collect();
        let mut every = kinds.clone();
        if coloured {
            every.push("page-frames");
        }
        if lettering.is_some() && !every.contains(&"labels") {
            every.push("labels");
        }
        if every.contains(&"labels") {
            asked.push(vec!["page-frames", "labels"]);
        }
        asked.push(every);
        for kinds in &asked {
            for (page, number) in pages.iter_mut().zip(PAGES) {
                let want = painted(page, &want_set, &wear(&want_set, &style, frame_of, kinds), &style);
                if number == 2 && kinds.contains(&"opening-frames") && kinds.contains(&"page-frames") {
                    let plain = painted(page, &whole, &wear(&whole, &style, frame_of, kinds), &style);
                    assert!(plain != want, "{style}: page 2 took no decorated frame");
                }
                for (how, small) in &sets {
                    let got = painted(page, small, &wear(small, &style, frame_of, kinds), &style);
                    assert!(got == want, "{style} {kinds:?} {how}: {:?}", got.iter().zip(&want).find(|(a, b)| a != b));
                    compared += 1;
                }
                // and each kind from its own file alone
                if let [kind] = kinds[..] {
                    let file = folder.join(format!("{kind}.qvo"));
                    let small = load(&[file]);
                    let want = painted(page, &whole, &wear(&whole, &style, &style, kinds), &style);
                    assert!(
                        painted(page, &small, &wear(&small, &style, &style, kinds), &style) == want,
                        "{style} {kind} alone"
                    );
                    compared += 1;
                }
                page.undress();
            }
        }
    }
    println!("{compared} dressed pages compared");
}
