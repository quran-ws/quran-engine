//! Tajweed colours on the letter fixture: `بَل` and `لـهۖ` (1:1, words 1 and 2), and `و` (1:2).
use super::*;
use qvp_format::letters::encode_letters;
use qvp_format::tajweed::{encode_tajweed, TajweedDraw};

const GREEN: Rgba = 0x00aa00ff;
const BLUE: Rgba = 0x0000ccff;

fn draw(word: u8, first: u8, last: u8, class: u8, marks_only: bool) -> TajweedDraw {
    TajweedDraw { word, first, last, class, marks_only }
}

/// Class 0 green: the ba of word 1 and the tatweel of the lam of word 2. Class 1 blue: the
/// fathah of the ba alone, and the waw of 1:2.
fn scheme() -> Tajweed {
    let ayahs = vec![
        vec![draw(1, 0, 0, 0, false), draw(1, 1, 1, 1, true), draw(2, 1, 1, 0, false)],
        vec![draw(1, 0, 0, 1, false)],
    ];
    Tajweed::decode(&encode_tajweed("{\"scheme\":\"test\"}", &[GREEN, BLUE], &[2], &ayahs)).unwrap()
}

fn colours(p: &mut Page) -> Vec<(u32, Rgba)> {
    p.colors().iter().enumerate().filter(|(_, &c)| c != DEFAULT_INK).map(|(i, &c)| (i as u32, c)).collect()
}

fn marks(sel: Selector) -> Vec<u32> {
    let mut p = letters_page();
    p.style(sel, Paint::new(GREEN));
    colours(&mut p).into_iter().map(|(i, _)| i).collect()
}

#[test]
fn word_char_marks_takes_a_mark_and_leaves_its_letter() {
    assert_eq!(marks(Selector::WordCharMarks(0, 1, 1)), vec![2], "the fathah, not the ba or its dot");
    assert_eq!(marks(Selector::WordCharMarks(0, 0, 2)), vec![1, 2], "the dot and the fathah; no cut path, no piece");
    assert_eq!(marks(Selector::WordCharMarks(1, 1, 1)), Vec::<u32>::new(), "the tatweel a body draws is no mark");
    assert_eq!(marks(Selector::WordCharMarks(1, 3, 3)), vec![5], "a word mark");
    assert_eq!(
        marks(Selector::WordCharMarks(2, 0, 5)),
        vec![6],
        "a body at its own offset, as a small yaa the layer keeps as a letter; never a mark with no offset"
    );
}

#[test]
fn word_char_marks_needs_a_layer() {
    let mut p = Page::from_data(letters_page_data()).unwrap();
    p.style(Selector::WordCharMarks(0, 1, 1), Paint::new(GREEN));
    assert!(colours(&mut p).is_empty());
}

#[test]
fn the_scheme_reads_back() {
    let t = scheme();
    assert_eq!(t.header(), "{\"scheme\":\"test\"}");
    assert_eq!(t.class_count(), 2);
    assert_eq!(t.class_color(1), Some(BLUE));
    assert_eq!(t.class_color(2), None);
    assert_eq!(t.draws(1, 2), &[draw(1, 0, 0, 1, false)]);
    assert!(t.draws(2, 1).is_empty());
}

#[test]
fn every_class_in_its_colour() {
    let mut p = letters_page();
    let h = p.style_tajweed(LAYER_THEME, &scheme(), None, None, 0);
    assert_ne!(h, 0);
    // the ba's dot and piece (1, 8), the fathah alone (2), the lam with its tatweel (3), the waw (6)
    assert_eq!(colours(&mut p), vec![(1, GREEN), (2, BLUE), (3, GREEN), (6, BLUE), (8, GREEN)]);
    assert!(p.remove_style(h) > 0);
    assert!(colours(&mut p).is_empty(), "one handle takes it all back");
}

#[test]
fn one_class_and_another_colour() {
    let mut p = letters_page();
    let h = p.style_tajweed(LAYER_THEME, &scheme(), Some(1), Some(GREEN), 0);
    assert_ne!(h, 0);
    assert_eq!(colours(&mut p), vec![(2, GREEN), (6, GREEN)]);
    p.recolor_style(h, Paint::new(BLUE));
    assert_eq!(colours(&mut p), vec![(2, BLUE), (6, BLUE)]);
}

#[test]
fn a_class_the_scheme_lacks_adds_nothing() {
    let mut p = letters_page();
    assert_eq!(p.style_tajweed(LAYER_THEME, &scheme(), Some(2), None, 0), 0);
    assert!(colours(&mut p).is_empty());
}

#[test]
fn the_rules_wait_for_a_layer() {
    let mut p = Page::from_data(letters_page_data()).unwrap();
    let t = scheme();
    p.style_tajweed(LAYER_THEME, &t, None, None, 0);
    assert!(colours(&mut p).is_empty());
    p.attach_letters(&encode_letters(&letters_layer(), &letters_page_data()).unwrap()).unwrap();
    assert_eq!(colours(&mut p).len(), 5);
}

#[test]
fn the_class_at_a_character() {
    let p = letters_page();
    let t = scheme();
    assert_eq!(p.tajweed_class_at(&t, 0, 0), Some(0));
    assert_eq!(p.tajweed_class_at(&t, 0, 1), Some(1));
    assert_eq!(p.tajweed_class_at(&t, 0, 2), None);
    assert_eq!(p.tajweed_class_at(&t, 2, 0), Some(1));
    assert_eq!(p.tajweed_class_at(&t, 9, 0), None);
}
