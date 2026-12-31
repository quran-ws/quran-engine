//! Text, search, selection and citation.
use super::*;
use qvp_format::{SignKind, SignRec};

#[test]
fn text_search_selection_citation() {
    let p = page();
    assert_eq!(p.text_of(&[0, 1, 2], true, true, " ", "\n"), "ذَٰلِكَ ٱلْكِتَٰبُ\nلَا");
    let m = p.search("الكتاب", &SearchOptions::default());
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].word, 1);
    assert!(p.search("كتاب", &SearchOptions { mode: SearchMode::Exact, ..Default::default() }).is_empty());
    assert_eq!(
        p.search("الكتب", &SearchOptions { loose: false, ..Default::default() }).len(),
        0,
        "strict pass: different letters"
    );
    assert_eq!(p.search("الكتب", &SearchOptions::default()).len(), 1, "loose pass drops bare alef");
    assert_eq!(p.search("ذَلِكَ", &SearchOptions::default())[0].word, 0, "query is normalised");
    let s = Selection { anchor: Some(2), focus: Some(0) };
    assert_eq!(s.words(), vec![0, 1, 2]);
    assert_eq!(p.citation(&s.words()), "1:1-2");
    assert_eq!(p.citation(&[1]), "1:1");
    assert_eq!(p.divisions().iter().map(|d| (d.kind, d.n)).collect::<Vec<_>>(), vec![(0, 1), (1, 1), (3, 1)]);
    assert_eq!(p.ayah_keys(), vec![(1, 1), (1, 2)]);
    assert_eq!(p.recite_map(1, 1, 2), Some(vec![0, 1]));
    assert_eq!(p.recite_map(1, 1, 3), None, "count mismatch → follow whole");
}

/// The first word of the fixture with a sign of each kind: the division sign before it, and a
/// waqf sign, the sajdah line and the sajdah sign after it.
fn signed() -> Page {
    let mut data = page().data().clone();
    let sign = |kind, before, sign, first_path, n_paths| SignRec { kind, before, sign, first_path, n_paths };
    data.signs = vec![
        sign(SignKind::Division, true, 0x06de, 1, 1),
        sign(SignKind::Waqf, false, 0x06d6, 2, 1),
        sign(SignKind::SajdahLine, false, 0x06e4, 3, 1),
        sign(SignKind::Sajdah, false, 0x06e9, 0, 0),
    ];
    data.words[0].n_signs = 4;
    data.words[0].text = u16::try_from(data.strings.len()).unwrap();
    data.strings.push("ذَٰلِكَ۟".to_owned());
    Page::from_data(data).unwrap()
}

#[test]
fn text_joins_the_signs_each_form_takes() {
    let p = signed();
    // standard: the waqf and sajdah signs follow the word; U+06DE and the sajdah line do not
    assert_eq!(p.text_of(&[0], true, true, " ", "\n"), "ذَٰلِكَ\u{6d6}\u{6e9}");
    assert_eq!(p.text_of(&[0], true, false, " ", "\n"), "ذَٰلِكَ");
    // the KFGQPC text takes every sign in printed order, with a space after U+06DE
    assert_eq!(p.text_of(&[0], false, true, " ", "\n"), "\u{6de} ذَٰلِكَ۟\u{6d6}\u{6e4}\u{6e9}");
    assert_eq!(p.text_of(&[0], false, false, " ", "\n"), "ذَٰلِكَ۟");
    assert_eq!(p.word_label(0), "ذَٰلِكَ (1:1:1)");
}

#[test]
fn a_sign_is_addressed_by_word_and_index() {
    let mut p = signed();
    assert_eq!(p.path_sign(2), Some((0, 1)));
    assert_eq!(p.path_sign(4), None);
    assert_eq!(p.word_signs(0).len(), 4);
    let red = 0xff0000ff;
    let sel = p.word_sign(0, 2);
    p.style(sel, Paint::new(red));
    let taken: Vec<usize> = p.colors().iter().enumerate().filter(|(_, &c)| c == red).map(|(i, _)| i).collect();
    assert_eq!(taken, vec![3]);
    // no such sign, no such word, and a sign the page does not draw take nothing
    for sel in [p.word_sign(0, 3), p.word_sign(0, 9), p.word_sign(99, 0)] {
        assert_eq!(sel, Selector::PathRun(0, 0));
    }
}
