//! Data gate: every element moves with its line under layout.
//!
//! A path is shifted by the `line_dy` of the line index it is laid out with. So an ayah
//! mark must carry the line it is drawn on, a sajdah line the line of the word it is drawn
//! over, and a line's reference centre must come from its body ink alone.
//!
//! An ayah mark is drawn on the line of the last word of its ayah, or at the start of the
//! next line, as the print of 1405 AH does where a line is full. Such a mark used to move
//! with the line above the one it is drawn on. A sajdah sign is taller than the text and used
//! to pull the centre, which snapped the ayah mark to the neighbouring line on five pages. The
//! sajdah line used to move with the sign's line and dropped into the diacritics of the sajdah
//! word.
//!
//! Needs dist/pages from scripts/sync-test-data.sh. Skipped when the data is missing
//! unless QVP_REQUIRE_DATA is set. QVP_FRAME_PAGES names another mushaf's pages, to run the same
//! test over them.
mod common;

use qvp_core::Page;
use qvp_format::{IBox, Mark, PathKind};
use std::path::PathBuf;

#[test]
fn ayah_marks_and_line_centres_follow_the_text() {
    let named = std::env::var_os("QVP_FRAME_PAGES").map(PathBuf::from);
    let Some(dir) = named.or_else(common::pages_dir) else { return };
    let mut failures = Vec::new();
    let mut marks = 0;
    let mut on_next_line = 0;
    let mut sajdah_lines = 0;
    for n in 1..=604u32 {
        let Ok(bytes) = std::fs::read(dir.join(format!("{n:03}.qvp"))) else { continue };
        let p = Page::load(&bytes).expect("decode page");
        let d = p.data();
        let q = p.quant();
        let g = p.geometry();
        for a in d.ayahs.iter().filter(|a| a.fragment == a.fragments && a.n_words > 0) {
            let Some(deco) = d.decorations.get(a.ayah_mark_decoration as usize) else { continue };
            let last = &d.words[(a.first_word + a.n_words - 1) as usize];
            marks += 1;
            // the line whose centre is nearest to the mark: its own, or the one below it
            let y = (deco.bbox.y0 + deco.bbox.y1) as f32 / 2.0 / q;
            let off = |li: &usize| (p.line_center(*li) - y).abs();
            let drawn = (0..d.lines.len()).min_by(|a, b| off(a).total_cmp(&off(b))).unwrap();
            let home = last.line_index as usize;
            on_next_line += usize::from(drawn == home + 1);
            if drawn != home && drawn != home + 1 {
                failures.push(format!(
                    "page {n:03} {}:{} mark drawn on line {drawn}, its last word on line {home}",
                    a.surah, a.ayah
                ));
            }
            for pi in deco.first_path..deco.first_path + deco.n_paths as u32 {
                let line = g.table[pi as usize].line;
                if line != drawn as u32 {
                    failures.push(format!(
                        "page {n:03} {}:{} mark moves with line {line}, it is drawn on line {drawn}",
                        a.surah, a.ayah
                    ));
                    break;
                }
            }
        }
        for (pi, pr) in d.paths.iter().enumerate().filter(|(_, pr)| pr.mark == Mark::SajdahLine) {
            sajdah_lines += 1;
            let line = g.table[pi].line;
            // the word under the sajdah line: same columns, top edge at or below the line
            let under = d
                .words
                .iter()
                .filter(|w| w.bbox.x0 < pr.bbox.x1 && w.bbox.x1 > pr.bbox.x0 && w.bbox.y0 >= pr.bbox.y0 - 2 * q as i32)
                .min_by_key(|w| w.bbox.y0 - pr.bbox.y1);
            match under {
                Some(w) if w.line_index as u32 == line => {}
                Some(w) => failures.push(format!(
                    "page {n:03} sajdah line on line {line}, the word under it on line {}",
                    w.line_index
                )),
                None => failures.push(format!("page {n:03} sajdah line on line {line} with no word under it")),
            }
        }
        for (li, l) in d.lines.iter().enumerate() {
            let mut ink = IBox::EMPTY;
            for wi in l.first_word..l.first_word + l.n_words {
                let w = &d.words[wi as usize];
                for pi in w.first_path..w.first_path + w.n_paths as u32 {
                    let pr = &d.paths[pi as usize];
                    if pr.kind == PathKind::Body {
                        ink.union(&pr.bbox);
                    }
                }
            }
            if ink.is_empty() {
                continue;
            }
            let want = (ink.y0 + ink.y1) as f32 / 2.0 / q;
            let got = p.line_center(li);
            if (got - want).abs() > 0.01 {
                failures.push(format!("page {n:03} line {li} centre {got:.2}, body ink centre {want:.2}"));
            }
        }
    }
    assert!(marks > 6000, "only {marks} ayah marks seen; is dist/pages complete?");
    println!("{marks} ayah marks, {on_next_line} drawn at the start of the next line");
    assert_eq!(sajdah_lines, 15, "the mushaf has 15 sajdah lines");
    assert!(
        failures.is_empty(),
        "{} elements would not move with their line:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
