//! The labels a printed mushaf sets around its text: the surah and the juz of a running head,
//! the page number, and the marks in the margin beside a division, a sajdah or a silence.
//!
//! Each kind is on or off by itself ([`crate::DressSpec::labels`]), and no kind needs another
//! or needs a border. A border with plaques holds the running head and the page number inside
//! itself. Around every other page they stand outside, and the layout makes room for them. The
//! two opening pages of a mushaf carry no label in print, and none here.
//!
//! A mark in the margin is words in an ornament. The ornament is a design of its own
//! ([`crate::DressSpec::margin_frame`]), or the plain medallion of the lettering without one.
//!
//! The drawings come from a lettering of the ornament set. Where a set has none, or none for a
//! number, the place is still reported, so a host can write the label in a font of its own. The
//! marks in the margin are those the lettering's mushaf prints, or all of them without one.
use crate::border::Fit;
use crate::dress::{Builder, Palette, Tf};
use crate::margin_frame::{self, Asked, MARK_SIZE};
use crate::surround::{Surround, PRINTED};
use crate::{Layout, Page, NONE};
use qvp_format::ornaments::*;
use qvp_format::Mark;

/// Which labels a dressed page shows, as bits of [`crate::DressSpec::labels`].
pub const LABELS_SURAH_NAME: u32 = 1;
/// The surah's number, after its name, or alone when the name is off.
pub const LABELS_SURAH_NUMBER: u32 = 2;
/// The juz, or the hizb in a mushaf that names hizbs.
pub const LABELS_JUZ: u32 = 4;
pub const LABELS_PAGE_NUMBER: u32 = 8;
/// The marks in the outer margin. They take room beside the text, so they are for wide screens.
pub const LABELS_MARGIN_MARK: u32 = 16;
pub const LABELS_ALL: u32 = 31;

/// What a label on a page says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PageLabelKind {
    SurahName = 0,
    SurahNumber = 1,
    Juz = 2,
    Hizb = 3,
    PageNumber = 4,
    /// The number is a [`MarkKind`].
    MarginMark = 5,
}

/// Which way a label is set in its place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum LabelSide {
    Left = 0,
    #[default]
    Center = 1,
    Right = 2,
}

/// One label of a dressed page. Boxes are `x0, y0, x1, y1`, in page units in the space of the
/// layout; [`Page::dress_labels`] answers them in viewport px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageLabel {
    pub kind: PageLabelKind,
    /// The surah, the juz, the hizb or the page.
    pub number: u32,
    /// The free space the label stands in, and the side of it the label is set at. The labels
    /// on one side of a running head share it. For a mark in the margin it is the space inside
    /// its frame, or its whole medallion.
    pub place: [f32; 4],
    pub side: LabelSide,
    /// The label's own ink: the words, without the ornament around them. Empty when the set has
    /// no drawing for it.
    pub ink: [f32; 4],
    pub baseline: f32,
    /// False when the set has no drawing for this label: the host may write it in the place.
    pub is_drawn: bool,
}

/// What the running head of a page names.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunningHead {
    /// In reading order. More than one where two or more surahs begin on the page.
    pub surahs: Vec<u16>,
    pub juz: u16,
    pub hizb: u16,
}

/// The ayah each hizb of the Quran begins at, as (surah, ayah). A juz begins with every odd
/// hizb. A page stores only the divisions that begin on it, so a page inside a hizb is placed
/// by this table.
const HIZB_STARTS: [(u16, u16); 60] = [
    (1, 1),
    (2, 75),
    (2, 142),
    (2, 203),
    (2, 253),
    (3, 15),
    (3, 93),
    (3, 171),
    (4, 24),
    (4, 88),
    (4, 148),
    (5, 27),
    (5, 82),
    (6, 36),
    (6, 111),
    (7, 1),
    (7, 88),
    (7, 171),
    (8, 41),
    (9, 34),
    (9, 93),
    (10, 26),
    (11, 6),
    (11, 84),
    (12, 53),
    (13, 19),
    (15, 1),
    (16, 51),
    (17, 1),
    (17, 99),
    (18, 75),
    (20, 1),
    (21, 1),
    (22, 1),
    (23, 1),
    (24, 21),
    (25, 21),
    (26, 111),
    (27, 56),
    (28, 51),
    (29, 46),
    (31, 22),
    (33, 31),
    (34, 24),
    (36, 28),
    (37, 145),
    (39, 32),
    (40, 41),
    (41, 47),
    (43, 24),
    (46, 1),
    (48, 18),
    (51, 31),
    (55, 1),
    (58, 1),
    (62, 1),
    (67, 1),
    (72, 1),
    (78, 1),
    (87, 1),
];

/// The hizb an ayah is in, 1 to 60.
pub(crate) fn hizb_of(surah: u16, ayah: u16) -> u16 {
    HIZB_STARTS.partition_point(|&start| start <= (surah, ayah)).max(1) as u16
}

/// The value most of the lines name, and the first of them where two are named as often.
fn most<T: Copy + PartialEq>(of: impl Iterator<Item = T>) -> Option<T> {
    let mut seen: Vec<(T, u32)> = Vec::new();
    for v in of {
        match seen.iter_mut().find(|s| s.0 == v) {
            Some(s) => s.1 += 1,
            None => seen.push((v, 1)),
        }
    }
    seen.into_iter().reduce(|a, b| if b.1 > a.1 { b } else { a }).map(|s| s.0)
}

impl Page {
    /// What the running head of this page names, as the King Fahd Complex prints it.
    ///
    /// A page on which two or more surahs begin names each of them. Every other page names the
    /// surah most of its lines belong to. The juz and the hizb are those of most of its lines.
    pub fn running_head(&self) -> RunningHead {
        let d = self.data();
        let words = |line: &qvp_format::LineRec| {
            let first = line.first_word as usize;
            d.words.get(first..first + line.n_words as usize).unwrap_or(&[])
        };
        let text = || d.lines.iter().map(words).filter(|w| !w.is_empty());
        let mut surahs: Vec<u16> = d.ayahs.iter().filter(|a| a.ayah == 1 && a.fragment <= 1).map(|a| a.surah).collect();
        surahs.dedup();
        if surahs.len() < 2 {
            surahs = most(text().filter_map(|w| most(w.iter().map(|w| w.surah)))).into_iter().collect();
        }
        let hizb = |line: &[qvp_format::WordRec]| most(line.iter().map(|w| hizb_of(w.surah, w.ayah)));
        RunningHead {
            surahs,
            juz: most(text().filter_map(|w| most(w.iter().map(|w| hizb_of(w.surah, w.ayah).div_ceil(2))))).unwrap_or(0),
            hizb: most(text().filter_map(hizb)).unwrap_or(0),
        }
    }

    /// The marks this page has in its margin, as (kind, juz, hizb, with a sajdah, the ayah of a
    /// silence, the word whose line it stands beside).
    fn margin_marks(&self) -> Vec<Noted> {
        let d = self.data();
        let line_of = |word: u32| d.words.get(word as usize).map_or(NONE, |w| w.line_index as u32);
        let mut out: Vec<Noted> = Vec::new();
        // in the order of their words
        let add = |out: &mut Vec<Noted>, n: Noted| out.insert(out.partition_point(|o| o.word <= n.word), n);
        for a in d.ayahs.iter().filter(|a| a.fragment <= 1 && a.rubu_al_hizb > 0 && a.flags != 0) {
            let quarter = a.rubu_al_hizb - 1;
            let hizb = quarter / 4 + 1;
            let kind = match quarter % 4 {
                0 if hizb % 2 == 1 => MarkKind::Juz,
                0 => MarkKind::Hizb,
                1 => MarkKind::RubuAlHizb,
                2 => MarkKind::NisfAlHizb,
                _ => MarkKind::ThalathatArbaAlHizb,
            };
            // The first page of the mushaf begins the first juz, and no mark says so.
            if quarter > 0 {
                add(&mut out, Noted { kind, hizb, word: a.first_word as u32, ..Noted::default() });
            }
        }
        for (decoration, surah, ayah, _) in self.sajdahs() {
            let of_ayah = |w: &qvp_format::WordRec| (w.surah, w.ayah) == (surah, ayah);
            let last = d.words.iter().rposition(of_ayah).map_or(NONE, |i| i as u32);
            let line = match d.decorations[decoration as usize].line {
                qvp_format::NONE_U16 => line_of(last),
                line => line as u32,
            };
            match out.iter_mut().find(|n| line_of(n.word) == line) {
                Some(n) => n.with_sajdah = true,
                None if last != NONE => add(&mut out, Noted { kind: MarkKind::Sajdah, word: last, ..Noted::default() }),
                None => {}
            }
        }
        for (i, w) in d.words.iter().enumerate() {
            let paths = w.first_path as usize..w.first_path as usize + w.n_paths as usize;
            if d.paths[paths].iter().any(|p| p.mark == Mark::Saktah) {
                let ayah = (w.surah, w.ayah);
                if !out.iter().any(|n| n.kind == MarkKind::Saktah && n.ayah == ayah) {
                    add(&mut out, Noted { kind: MarkKind::Saktah, ayah, word: i as u32, ..Noted::default() });
                }
            }
        }
        // Only the texts the print of this riwayah has: one it lacks is left out, and a sajdah
        // that stood with it is said alone.
        out.retain_mut(|n| match printed_as(&d.riwayah, n.kind, n.ayah) {
            Some(kind) => {
                n.kind = kind;
                true
            }
            None if n.with_sajdah => {
                *n = Noted { word: n.word, ..Noted::default() };
                true
            }
            None => false,
        });
        // A page whose record counts one mark more for each sajdah that shares a line with a
        // division is of a print that sets the sajdah in a box of its own below.
        let ornamented = out.iter().filter(|n| n.kind != MarkKind::Saktah).count();
        let sharing = out.iter().filter(|n| n.kind != MarkKind::Saktah && n.with_sajdah).count();
        if sharing > 0 && d.mark_hands.marks.len() == ornamented + sharing {
            out = out.into_iter().flat_map(|n| in_two(n, n.with_sajdah && n.kind != MarkKind::Saktah)).collect();
        }
        for (n, &hand) in out.iter_mut().filter(|n| n.kind != MarkKind::Saktah).zip(&d.mark_hands.marks) {
            n.hand = Some(hand);
        }
        out
    }

    /// How many sajdahs of the page share their line with another side mark. A print that sets
    /// such a sajdah in a box of its own has one mark more for each.
    pub fn n_shared_sajdahs(&self) -> usize {
        self.margin_marks().iter().filter(|n| n.kind != MarkKind::Saktah && n.with_sajdah).count()
    }

    /// How many side marks of the page have an ornament, the ones [`qvp_format::MarkHands`] counts.
    pub fn n_ornamented_marks(&self) -> usize {
        self.margin_marks().iter().filter(|n| n.kind != MarkKind::Saktah).count()
    }

    /// The marks this page has in its margin, each with its drawing in `lettering`. Every
    /// mushaf prints its own marks, so one that its lettering does not have is left out.
    /// Without a lettering a mark has no drawing, and the host writes it.
    fn marks_in<'l>(&self, lettering: Option<&'l Lettering>) -> Vec<(Noted, Option<&'l MarginMark>)> {
        let drawing = |l: &'l Lettering, note: &Noted| {
            let same = |m: &&MarginMark| m.kind == note.kind && (m.surah, m.ayah) == note.ayah;
            let both = |m: &&MarginMark| same(m) && m.with_sajdah == note.with_sajdah;
            l.marks.iter().find(both).or_else(|| l.marks.iter().find(|m| same(m) && !m.with_sajdah))
        };
        let of = |note: Noted| match lettering {
            Some(l) => drawing(l, &note).map(|m| (note, Some(m))),
            None => Some((note, None)),
        };
        let has =
            |l: &Lettering, kind, with_sajdah| l.marks.iter().any(|m| m.kind == kind && m.with_sajdah == with_sajdah);
        // A print with no one drawing for a division and a sajdah sets the sajdah in a box of
        // its own below, as the Madinah mushaf of 1405 AH does at three quarters. The page's
        // mark hand stays with the division.
        let apart = |note: Noted| {
            let two = note.with_sajdah
                && lettering.is_some_and(|l| !has(l, note.kind, true) && has(l, MarkKind::Sajdah, false));
            in_two(note, two)
        };
        self.margin_marks().into_iter().flat_map(apart).filter_map(of).collect()
    }

    /// True when this page has a mark in its margin that is in `lettering`.
    pub(crate) fn has_margin_mark(&self, lettering: Option<&Lettering>) -> bool {
        !self.marks_in(lettering).is_empty()
    }
}

/// What the prints of a riwayah write in the margin where the page has a mark of `kind`, or
/// nothing where they have no such text. Read from every side mark of the printed pages; a page
/// that states no riwayah is a Hafs one. Duri and Susi mark the eighths of a hizb, not its
/// quarters.
fn printed_as(riwayah: &str, kind: MarkKind, ayah: (u16, u16)) -> Option<MarkKind> {
    use MarkKind::*;
    match (riwayah, kind) {
        ("" | "hafs", Saktah) => Some(kind),
        ("shubah", Saktah) => (ayah == (69, 28)).then_some(kind),
        (_, Saktah) => None,
        ("duri" | "susi", RubuAlHizb | NisfAlHizb | ThalathatArbaAlHizb) => None,
        // one text for the first and the third quarter
        ("warsh" | "qalun", ThalathatArbaAlHizb) => Some(RubuAlHizb),
        // no word for a juz: the hizb that begins with it is named
        ("qalun", Juz) => Some(Hizb),
        _ => Some(kind),
    }
}

/// A mark and, where `two`, the sajdah it shared its line with, as a mark of its own.
fn in_two(note: Noted, two: bool) -> impl Iterator<Item = Noted> {
    let sajdah = two.then(|| Noted { word: note.word, lone: true, ..Noted::default() });
    [Some(Noted { with_sajdah: note.with_sajdah && !two, ..note }), sajdah].into_iter().flatten()
}

/// A margin mark a page asks for.
#[derive(Clone, Copy, Debug)]
struct Noted {
    kind: MarkKind,
    hizb: u16,
    with_sajdah: bool,
    ayah: (u16, u16),
    word: u32,
    /// The mark's byte of the page's [`qvp_format::MarkHands`], where the page states them.
    hand: Option<u8>,
    /// A sajdah set apart below the division it shared a line with.
    lone: bool,
}

impl Default for Noted {
    fn default() -> Noted {
        Noted { kind: MarkKind::Sajdah, hizb: 0, with_sajdah: false, ayah: (0, 0), word: NONE, hand: None, lone: false }
    }
}

/// The parts a lettering is drawn in.
const INK: u16 = 0;
const MEDALLION: u16 = 1;

/// The height of a plaque's text against a unit of the lettering drawn in it.
const PLAQUE_LINES: f32 = 18.0;
/// The most of a plaque's text box a label may fill from side to side.
const PLAQUE_FILL: f32 = 0.96;
/// The least size of a name in a plaque against a name of ordinary length in the same one.
const PLAQUE_LEAST: f32 = 0.75;
/// Between a name and the number after it, and the least between the two sides of a running
/// head, in units of the lettering.
const NUMBER_GAP: f32 = 4.0;
const SIDES_GAP: f32 = 12.0;
/// The room a page number has on each side of the page's middle, in units of the lettering.
const NUMBER_ROOM: f32 = 40.0;
/// The middle of a name and of a digit over their baseline, in units of the lettering.
const NAME_MIDDLE: f32 = 3.4;
const DIGIT_MIDDLE: f32 = 3.85;

/// One label set in a line, before the line has a place.
struct Set {
    kind: PageLabelKind,
    number: u32,
    /// Units of the lettering, from the left end of the line.
    x: f32,
    width: f32,
    ink: [f32; 2],
    up: f32,
    down: f32,
    /// Each glyph: its outlines, its place from the left, its scale, and how far its own
    /// baseline is under the top of its box.
    glyphs: Vec<(Outlines, f32, f32, f32)>,
}

/// Labels set in a line, from right to left as they are read.
#[derive(Default)]
struct Line {
    width: f32,
    sets: Vec<Set>,
}

impl Line {
    /// Add a label at the left end, `gap` after the one before it.
    fn push(&mut self, gap: f32, mut set: Set) {
        let shift = set.width + if self.sets.is_empty() { 0.0 } else { gap };
        for s in &mut self.sets {
            s.x += shift;
        }
        set.x = 0.0;
        self.width += shift;
        self.sets.push(set);
    }
}

/// Where a line of labels goes.
#[derive(Clone, Copy)]
struct Spot {
    place: [f32; 4],
    side: LabelSide,
    /// The end the line is set from: its left edge, its middle or its right edge.
    x: f32,
    baseline: f32,
    /// Page units for a unit of the lettering.
    unit: f32,
}

/// The design that stands around the marks in the margin.
pub(crate) struct Framed<'a> {
    /// Its number in the set.
    pub index: u32,
    pub ornament: &'a Ornament,
    pub palette: Palette,
}

/// A margin mark before it has a place on the page. Lengths are in units of the lettering, from
/// the mark's top left corner.
struct MarkBox {
    size: [f32; 2],
    /// Down to the middle of the line the mark is for.
    drop: f32,
    /// The free space the words stand in, and where they go.
    place: [f32; 4],
    words_at: [f32; 2],
    fit: Option<margin_frame::Fit>,
}

/// The head of a page whose border has places for it: the border with those places as the two
/// names need them, the names from left to right, and the labels that have no room.
pub(crate) struct PlaqueHead {
    pub fit: Fit,
    names: [Line; 2],
    left_out: Vec<(PageLabelKind, u16)>,
}

/// The names of a head, left one first, each with its place among `places`. Of two places
/// each name has its own, also when the other name is not there; one place takes the one
/// there is.
fn in_places<'a>(names: &'a [Line; 2], places: &[[f32; 4]]) -> Vec<(&'a Line, [f32; 4])> {
    let is_there = |l: &&Line| !l.sets.is_empty();
    match places {
        [_] => names.iter().filter(is_there).zip(places.iter().copied()).collect(),
        _ => names.iter().zip(places.iter().copied()).filter(|(l, _)| is_there(l)).collect(),
    }
}

/// Everything the labels of one page are placed by.
pub(crate) struct Labelled<'a> {
    pub page: &'a Page,
    /// The bits asked for.
    pub labels: u32,
    pub lettering: Option<&'a Lettering>,
    pub quant: f32,
    pub border: Option<&'a Border>,
    pub margin_frame: Option<Framed<'a>>,
    pub around: &'a Surround,
    /// The text box: left, top, width, height.
    pub text: [f32; 4],
}

impl Labelled<'_> {
    fn has(&self, bit: u32) -> bool {
        self.labels & bit != 0
    }

    /// A number in the digits of the lettering. The digits run from left to right.
    fn number(&self, kind: PageLabelKind, number: u32) -> Set {
        let mut set = Set { kind, number, x: 0.0, width: 0.0, ink: [0.0; 2], up: 0.0, down: 0.0, glyphs: vec![] };
        let Some(l) = self.lettering else { return set };
        let text = number.to_string();
        for (i, digit) in text.bytes().enumerate() {
            let Some(d) = l.label(LabelKind::Digit, (digit - b'0') as u16) else {
                return Set { glyphs: vec![], width: 0.0, ..set };
            };
            if i == 0 {
                set.ink[0] = d.ink[0] * l.digit_scale;
            }
            set.ink[1] = set.width + d.ink[1] * l.digit_scale;
            set.glyphs.push((d.outlines, set.width, l.digit_scale, d.baseline * l.digit_scale));
            set.width += d.width * l.digit_scale;
            set.up = set.up.max(d.baseline * l.digit_scale);
            set.down = set.down.max((d.height - d.baseline) * l.digit_scale);
        }
        set
    }

    /// A name; `in_head` asks for the running head's drawing of a surah's.
    fn name(&self, kind: PageLabelKind, of: LabelKind, number: u16, in_head: bool) -> Set {
        let base =
            Set { kind, number: number as u32, x: 0.0, width: 0.0, ink: [0.0; 2], up: 0.0, down: 0.0, glyphs: vec![] };
        let page = self.page.data().header.page;
        // the writing follows the text of the page, not the frame the lettering came with
        let riwayah = &self.page.data().riwayah;
        let drawing = self.lettering.and_then(|l| {
            if let Some(own) = l.riwayah_name(riwayah, of, number, page) {
                return Some(own);
            }
            let head = (in_head && of == LabelKind::Surah).then(|| l.head_surahs.iter().find(|h| h.number == number));
            head.flatten().or_else(|| l.variant(of, number, page)).or_else(|| l.label(of, number))
        });
        match drawing {
            Some(l) => Set {
                width: l.width,
                ink: l.ink,
                up: l.baseline,
                down: l.height - l.baseline,
                glyphs: vec![(l.outlines, 0.0, 1.0, l.baseline)],
                ..base
            },
            None => base,
        }
    }

    /// The surahs the running head names: those the lettering's print names on this page, else
    /// those of [`Page::running_head`]. A surah the page does not have is never named, so a
    /// lettering worn on the pages of another mushaf says nothing wrong.
    fn head_surahs(&self) -> Vec<u16> {
        let d = self.page.data();
        let here = d.header.page;
        let on_page = |n: u16| d.ayahs.iter().any(|a| a.surah == n);
        let mut named: Vec<u16> = self
            .lettering
            .map_or(&[][..], |l| &l.head_pages)
            .iter()
            .filter(|h| (h.first..=h.last).contains(&here) && on_page(h.surah))
            .map(|h| h.surah)
            .collect();
        named.sort_unstable();
        named.dedup();
        if named.is_empty() {
            self.page.running_head().surahs
        } else {
            named
        }
    }

    /// The surahs of the running head, and its juz or hizb.
    fn head(&self, surahs: &[u16], has_numbers: bool, in_head: bool) -> (Line, Line) {
        let head = self.page.running_head();
        let (mut surah, mut division) = (Line::default(), Line::default());
        for &n in surahs {
            let gap = self.lettering.map_or(0.0, |l| l.surah.gap);
            if self.has(LABELS_SURAH_NAME) {
                surah.push(gap, self.name(PageLabelKind::SurahName, LabelKind::Surah, n, in_head));
            }
            if has_numbers {
                let gap = if self.has(LABELS_SURAH_NAME) { NUMBER_GAP } else { gap };
                surah.push(gap, self.number(PageLabelKind::SurahNumber, n as u32));
            }
        }
        if self.has(LABELS_JUZ) {
            let by_hizb = self
                .lettering
                .is_some_and(|l| l.label(LabelKind::Juz, 1).is_none() && l.label(LabelKind::Hizb, 1).is_some());
            division.push(
                0.0,
                match by_hizb {
                    true => self.name(PageLabelKind::Hizb, LabelKind::Hizb, head.hizb, in_head),
                    false => self.name(PageLabelKind::Juz, LabelKind::Juz, head.juz, in_head),
                },
            );
        }
        (surah, division)
    }

    /// True when the surahs stand on the right side of the head and the juz on the left.
    fn surah_on_right(&self) -> bool {
        self.lettering.is_some_and(|l| l.surah.on_right)
    }

    /// The two names of the head, the left one first.
    fn sides(&self, surahs: &[u16], has_numbers: bool, in_head: bool) -> [Line; 2] {
        let (surah, division) = self.head(surahs, has_numbers, in_head);
        if self.surah_on_right() {
            [division, surah]
        } else {
            [surah, division]
        }
    }

    /// The names of a head that stands in the plaques of a border, and the border that holds
    /// them; `None` around any other page. The two names have one size, and it is never under
    /// [`PLAQUE_LEAST`] of the size a name of ordinary length has in the same border. To hold
    /// that, the plaque of the longer name is widened; then a page where three surahs or more
    /// begin names the first and the last; then the first alone. As in print, a name in a
    /// plaque has no number after it.
    pub fn plaque_head(&self) -> Option<PlaqueHead> {
        let (fit, border) = (self.around.border.as_ref()?, self.border.filter(|b| b.has_label_places())?);
        let surahs = self.head_surahs();
        let has_names = self.has(LABELS_SURAH_NAME);
        let has_numbers = self.has(LABELS_SURAH_NUMBER) && !has_names;
        let size = |line: &Line, place: [f32; 4]| {
            let (w, h) = (place[2] - place[0], place[3] - place[1]);
            (h / PLAQUE_LINES).min(PLAQUE_FILL * w / line.width.max(f32::EPSILON))
        };
        let smallest = |names: &[Line; 2], fit: &Fit| {
            let lines = in_places(names, &fit.plaques(border).0);
            lines.into_iter().map(|(l, p)| size(l, p)).fold(f32::INFINITY, f32::min)
        };
        // the place the surah's name has, and what a name of ordinary length gets in it
        let both = fit.plaques(border).0;
        let surah_place = both.get(usize::from(self.surah_on_right() && self.has(LABELS_JUZ))).or(both.first());
        let ordinary = surah_place.zip(self.lettering).map_or(0.0, |(p, l)| {
            let mut widths: Vec<f32> =
                (1..=114).filter_map(|n| l.label(LabelKind::Surah, n)).map(|d| d.width).collect();
            widths.sort_by(f32::total_cmp);
            let middle = widths.get(widths.len() / 2).copied().unwrap_or(0.0);
            ((p[3] - p[1]) / PLAQUE_LINES).min(PLAQUE_FILL * (p[2] - p[0]) / middle.max(f32::EPSILON))
        });
        let division = usize::from(!self.surah_on_right());
        let fitted = |shown: &[u16], has_juz: bool| {
            let mut names = self.sides(shown, has_numbers, false);
            if !has_juz {
                names[division] = Line::default();
            }
            let mut best = (smallest(&names, fit), fit.clone());
            if best.0 < ordinary {
                let mut want = [0.0; 2];
                for (want, (line, _)) in want.iter_mut().zip(in_places(&names, &fit.plaques(border).0)) {
                    *want = ordinary * line.width / PLAQUE_FILL;
                }
                for top in fit.name_rows(border, want) {
                    let mut wider = fit.clone();
                    wider.sides.top = top;
                    let s = smallest(&names, &wider);
                    if s > best.0 {
                        best = (s, wider);
                        if s >= ordinary {
                            break;
                        }
                    }
                }
            }
            (names, best)
        };
        let too_small = |size: f32| size < PLAQUE_LEAST * ordinary;
        // a juz whose name is too long for its place by itself is left out, so it does not
        // take the surahs' names down with it
        let has_juz = !(self.has(LABELS_JUZ) && too_small(fitted(&[], true).1 .0));
        let mut shown = surahs.clone();
        let (mut names, mut best) = fitted(&shown, has_juz);
        while has_names && too_small(best.0) && shown.len() > 1 {
            match shown.len() {
                2 => shown.truncate(1),
                n => shown = vec![shown[0], shown[n - 1]],
            }
            (names, best) = fitted(&shown, has_juz);
        }
        let mut left_out: Vec<(PageLabelKind, u16)> =
            surahs.iter().filter(|n| has_names && !shown.contains(n)).map(|&n| (PageLabelKind::SurahName, n)).collect();
        if !has_juz {
            let line = &self.sides(&[], false, false)[division];
            left_out.extend(line.sets.iter().map(|set| (set.kind, set.number as u16)));
        }
        Some(PlaqueHead { fit: best.1, names, left_out })
    }

    /// The labels and their drawings, from the top of the page down. `head` is what
    /// [`Labelled::plaque_head`] answered.
    pub fn place(&self, b: &mut Builder, head: Option<PlaqueHead>) -> Vec<PageLabel> {
        let mut out = Vec::new();
        let number = self.has(LABELS_PAGE_NUMBER).then(|| {
            let mut line = Line::default();
            line.push(0.0, self.number(PageLabelKind::PageNumber, self.page.page_number() as u32));
            line
        });
        match (head, self.border) {
            (Some(head), Some(border)) => {
                self.in_plaques(b, &head.fit, border, head.names, number, &mut out);
                // listed, so a host has all the surahs of the page, with no place to write in
                out.extend(head.left_out.into_iter().map(|(kind, n)| PageLabel {
                    kind,
                    number: n as u32,
                    place: [0.0; 4],
                    side: LabelSide::Center,
                    ink: [0.0; 4],
                    baseline: 0.0,
                    is_drawn: false,
                }));
            }
            _ => {
                // No print writes a number beside the name in its running head, so inside a
                // print's frame none is drawn. On a page with no frame the host may ask for it.
                let has_numbers = self.has(LABELS_SURAH_NUMBER) && self.around.border.is_none();
                let surahs = self.head_surahs();
                let [mut left, mut right] = self.sides(&surahs, has_numbers, true);
                let placed = self.placed_names(&surahs, has_numbers);
                if !placed.is_empty() {
                    *(if self.surah_on_right() { &mut right } else { &mut left }) = Line::default();
                }
                self.outside(b, left, right, placed, number, &mut out);
            }
        }
        if self.has(LABELS_MARGIN_MARK) {
            self.margin(b, &mut out);
        }
        out
    }

    /// Inside the plaques of the border.
    fn in_plaques(
        &self,
        b: &mut Builder,
        fit: &Fit,
        border: &Border,
        names: [Line; 2],
        number: Option<Line>,
        out: &mut Vec<PageLabel>,
    ) {
        let (top, bottom) = fit.plaques(border);
        let (x, y) = (self.text[0] - self.around.line.0, self.text[1] - self.around.line.1);
        let (unit, down) = (fit.unit, fit.unit * fit.tall);
        let at = |p: [f32; 4]| [x + p[0] * unit, y + p[1] * down, x + p[2] * unit, y + p[3] * down];
        let fits = |line: &Line, place: [f32; 4]| {
            let (w, h) = (place[2] - place[0], place[3] - place[1]);
            (h / PLAQUE_LINES).min(PLAQUE_FILL * w / line.width.max(f32::EPSILON))
        };
        let names: Vec<_> = in_places(&names, &top).into_iter().map(|(l, p)| (l, at(p))).collect();
        // the two names of a page have one size: the one the longer of them leaves them
        let shared = names.iter().map(|(l, p)| fits(l, *p)).fold(f32::INFINITY, f32::min);
        let numbers = number.iter().zip(bottom).map(|(l, p)| {
            let p = at(p);
            (l, p, fits(l, p), DIGIT_MIDDLE)
        });
        for (line, place, unit, middle) in names.into_iter().map(|(l, p)| (l, p, shared, NAME_MIDDLE)).chain(numbers) {
            // a line of digits has no letters under its baseline
            let middle =
                if line.sets.iter().all(|s| s.kind == PageLabelKind::SurahNumber) { DIGIT_MIDDLE } else { middle };
            let baseline = (place[1] + place[3]) / 2.0 + middle * unit;
            let spot = Spot { place, side: LabelSide::Center, x: (place[0] + place[2]) / 2.0, baseline, unit };
            self.draw(b, line, spot, out);
        }
    }

    /// The surah names of a head, each with the place its print gives it on this page; none
    /// unless the border is worn, the names are alone and the print has a place for each.
    fn placed_names(&self, surahs: &[u16], has_numbers: bool) -> Vec<(Line, f32)> {
        let page = self.page.data().header.page;
        let places = |l: &Lettering| {
            let one = |&n: &u16| {
                let mut line = Line::default();
                line.push(0.0, self.name(PageLabelKind::SurahName, LabelKind::Surah, n, true));
                Some((line, l.name_place(n, page)? / l.border_width))
            };
            surahs.iter().map(one).collect::<Option<Vec<_>>>()
        };
        let wanted = self.around.border.is_some() && self.has(LABELS_SURAH_NAME) && !has_numbers;
        self.lettering.filter(|_| wanted).and_then(places).unwrap_or_default()
    }

    /// Above and below the border, or the text of a page with none.
    fn outside(
        &self,
        b: &mut Builder,
        left: Line,
        right: Line,
        placed: Vec<(Line, f32)>,
        number: Option<Line>,
        out: &mut Vec<PageLabel>,
    ) {
        let [x, y, w, h] = self.text;
        let (art, room, unit) = (self.around.art, self.around.room, self.around.label_unit);
        let (top, bottom) = (y - art[1], y + h + art[3]);
        // A name is set flush with the outer line of the border, or with the text.
        let edge = |on_right: bool| {
            let of = |l: &Lettering| {
                if l.surah.on_right == on_right {
                    l.surah.inset
                } else {
                    l.division.inset
                }
            };
            let beyond = art[0] - self.around.line.0;
            let inset = match self.around.border {
                // a negative inset is a print's name that reaches out past the border
                Some(_) => match self.lettering.map_or(0.0, of) {
                    i if i < 0.0 => i * unit,
                    i => (i * unit - beyond).max(0.0),
                },
                None => 0.0,
            };
            let reach = self.around.line.0 - inset;
            if on_right {
                x + w + reach
            } else {
                x - reach
            }
        };
        let (x0, x1) = (edge(false), edge(true));
        // two long names on a narrow page are both drawn smaller
        let wide = left.width + right.width + SIDES_GAP;
        let unit_across = unit.min((x1 - x0) / wide.max(f32::EPSILON));
        let baseline =
            top - self.lettering.map_or(PRINTED.baseline, |l| l.surah.baseline.max(l.division.baseline)) * unit;
        let rows = [top - room[1], top];
        let middle = match (left.sets.is_empty(), right.sets.is_empty()) {
            (false, true) => x1,
            (true, false) => x0,
            // the middle of the head, or as far from it as the wider side needs
            _ => {
                let ends = |of: &Line| (of.width + SIDES_GAP / 2.0) * unit_across;
                ((x0 + x1) / 2.0).max(x0 + ends(&left)).min(x1 - ends(&right))
            }
        };
        for (line, side) in [(left, LabelSide::Left), (right, LabelSide::Right)] {
            if line.sets.is_empty() {
                continue;
            }
            let (place, x) = match side {
                LabelSide::Left => ([x0, rows[0], middle, rows[1]], x0),
                _ => ([middle, rows[0], x1, rows[1]], x1),
            };
            self.draw(b, &line, Spot { place, side, x, baseline, unit: unit_across }, out);
        }
        // the print's places are shares of the frame's width, from its right edge
        let (edge, across) = (x + w + art[2], w + art[0] + art[2]);
        for (line, share) in placed {
            let (middle, half) = (edge - share * across, line.width * unit / 2.0);
            let place = [middle - half, rows[0], middle + half, rows[1]];
            self.draw(b, &line, Spot { place, side: LabelSide::Center, x: middle, baseline, unit }, out);
        }
        if let Some(line) = number {
            let middle = x + w / 2.0;
            let place = [middle - NUMBER_ROOM * unit, bottom, middle + NUMBER_ROOM * unit, bottom + room[3]];
            let baseline = bottom + self.lettering.map_or(PRINTED.number, |l| l.page_number) * unit;
            self.draw(b, &line, Spot { place, side: LabelSide::Center, x: middle, baseline, unit }, out);
        }
    }

    /// Draw a line of labels at its spot, and note each of them.
    fn draw(&self, b: &mut Builder, line: &Line, at: Spot, out: &mut Vec<PageLabel>) {
        let by_ink = self.lettering.is_some_and(|l| l.center_by_ink);
        let left = match at.side {
            LabelSide::Left => at.x,
            LabelSide::Right => at.x - line.width * at.unit,
            LabelSide::Center => match line.sets.as_slice() {
                [one] if by_ink => at.x - (one.ink[0] + one.ink[1]) / 2.0 * at.unit,
                _ => at.x - line.width * at.unit / 2.0,
            },
        };
        for set in &line.sets {
            let x = left + set.x * at.unit;
            for &(outlines, dx, scale, up) in &set.glyphs {
                // every glyph stands on the one baseline, whatever the height of its box
                let k = at.unit * scale;
                let tf = Tf { a: k, b: 0.0, c: 0.0, d: k, e: x + dx * at.unit, f: at.baseline - up * at.unit };
                b.label(outlines, INK, self.quant, &tf);
            }
            let ink = [
                x + set.ink[0] * at.unit,
                at.baseline - set.up * at.unit,
                x + set.ink[1] * at.unit,
                at.baseline + set.down * at.unit,
            ];
            let is_drawn = !set.glyphs.is_empty();
            out.push(PageLabel {
                kind: set.kind,
                number: set.number,
                place: at.place,
                side: at.side,
                ink: if is_drawn { ink } else { [0.0; 4] },
                baseline: at.baseline,
                is_drawn,
            });
        }
    }

    /// The size of a mark, and where its words stand in it. The words are level with the line
    /// the mark is for.
    fn mark_box(&self, kind: MarkKind, drawing: Option<&MarginMark>, lone: bool) -> MarkBox {
        let frame = self.margin_frame.as_ref().and_then(|m| m.ornament.margin_frame());
        // a saktah stands in its print's plate, where the print has one
        let plate = frame.filter(|_| kind == MarkKind::Saktah).and_then(MarginFrame::plate_frame);
        // a print that boxes a sign alone boxes a sajdah set apart below its division too
        let set_apart = lone && frame.is_some_and(|f| f.boxed != 0);
        let fit = plate.as_ref().or(frame).and_then(|f| {
            let around = if set_apart { margin_frame::boxed } else { margin_frame::around };
            let mut fit = around(f, &Asked::of(kind, drawing))?;
            fit.is_plate = plate.is_some();
            Some((f, fit))
        });
        if let Some((f, fit)) = fit {
            let place = fit.place(f);
            return MarkBox {
                size: fit.size(f),
                drop: (place[1] + place[3]) / 2.0,
                place,
                words_at: drawing.map_or([0.0; 2], |m| fit.words_at(f, m)),
                fit: Some(fit),
            };
        }
        let size = drawing.map_or(MARK_SIZE, |m| [m.width, m.height]);
        MarkBox {
            size,
            drop: drawing.map_or(size[1] / 2.0, |m| m.drop),
            place: [0.0, 0.0, size[0], size[1]],
            words_at: drawing.map_or([0.0; 2], |m| m.words_at),
            fit: None,
        }
    }

    /// The marks in the outer margin, each level with its line.
    fn margin(&self, b: &mut Builder, out: &mut Vec<PageLabel>) {
        let unit = self.around.label_unit;
        let gap = self.lettering.map_or(PRINTED.mark_gap, |l| l.mark_gap) * unit;
        let [x, y, w, h] = self.text;
        let (art, room) = (self.around.art, self.around.room);
        let on_right = self.page.is_right_page();
        let (head, foot) = (y - art[1] - room[1], y + h + art[3] + room[3]);
        let mut bottom = head - unit;
        let down = self.lettering.map_or(0.0, |l| l.mark_down);
        for (note, drawing) in self.page.marks_in(self.lettering) {
            let Some(centre) = self.page.laid_line_centre(note.word) else {
                continue;
            };
            let mut mark = self.mark_box(note.kind, drawing, note.lone);
            // A print's hands are a fact of its printed page and of its own side
            // mark: rows of our own, and another print's ornament, are drawn as they are.
            let own = self.margin_frame.as_ref().is_some_and(|f| f.ornament.style == self.page.data().mark_hands.print);
            if let Some(fit) =
                mark.fit.as_mut().filter(|_| own && !self.page.layout.as_ref().is_some_and(Layout::is_reflowed))
            {
                fit.hand = note.hand;
            }
            let [width, height] = mark.size;
            // A mark keeps off the one above it, and inside the page.
            let top = (centre - (mark.drop - down) * unit).max(bottom + unit).min(foot - height * unit);
            let left = if on_right { x + w + art[2] + gap } else { x - art[0] - gap - width * unit };
            bottom = top + height * unit;
            let at =
                |dx: f32, dy: f32, k: f32| Tf { a: k, b: 0.0, c: 0.0, d: k, e: left + dx * unit, f: top + dy * unit };
            let within =
                |[x0, y0, x1, y1]: [f32; 4]| [left + x0 * unit, top + y0 * unit, left + x1 * unit, top + y1 * unit];
            if let (Some(frame), Some(fit)) = (&self.margin_frame, &mark.fit) {
                if let Some(joined) = b.ornaments.margin_frame(frame.index, fit) {
                    // a design is drawn from its axis, the middle of the mark
                    b.joined(joined, frame.ornament, &frame.palette, &at(width / 2.0, 0.0, fit.unit * unit));
                }
            }
            let mut ink = [0.0; 4];
            if let Some(m) = drawing {
                let [dx, dy] = mark.words_at;
                if mark.fit.is_none() {
                    b.label(m.medallion, MEDALLION, self.quant, &at(0.0, 0.0, unit));
                }
                b.label(m.words, INK, self.quant, &at(dx, dy, unit));
                // a number is placed in the medallion, and moves with the words around it
                let beside = |x: f32, y: f32, k: f32| at(x + dx - m.words_at[0], y + dy - m.words_at[1], k);
                for place in &m.numbers {
                    let number = match place.of {
                        MarkNumber::Juz => note.hizb.div_ceil(2),
                        MarkNumber::Hizb => note.hizb,
                    };
                    self.mark_number(b, place, number, &beside);
                }
                ink = within([dx, dy, dx + m.words_size[0], dy + m.words_size[1]]);
            }
            out.push(PageLabel {
                kind: PageLabelKind::MarginMark,
                number: note.kind as u32,
                place: within(mark.place),
                side: LabelSide::Center,
                ink,
                baseline: centre,
                is_drawn: drawing.is_some(),
            });
        }
    }

    /// A number inside a margin mark, centred where the mark leaves room for it.
    fn mark_number(&self, b: &mut Builder, place: &NumberPlace, number: u16, at: &dyn Fn(f32, f32, f32) -> Tf) {
        let Some(l) = self.lettering else { return };
        let digit = |n: u16| l.mark_digits.iter().find(|d| d.number == n).or_else(|| l.label(LabelKind::Digit, n));
        let digits: Vec<&Label> = number.to_string().bytes().filter_map(|d| digit((d - b'0') as u16)).collect();
        let width: f32 = digits.iter().map(|d| d.width * place.scale).sum::<f32>()
            + place.spacing * digits.len().saturating_sub(1) as f32;
        let mut x = place.center_x - width / 2.0;
        for d in digits {
            let tf = at(x, place.baseline - d.baseline * place.scale, self.around.label_unit * place.scale);
            b.label(d.outlines, INK, self.quant, &tf);
            x += d.width * place.scale + place.spacing;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{mushaf, mushaf_page, ornaments};
    use crate::{DressSpec, LayoutSpec, Ornaments, ReflowSpec, NONE};
    use qvp_format::ornaments::{LabelVariant, NamePlace, RiwayahName};
    use qvp_format::testing::{ornament_set, LETTERING, MARGIN_FRAME, PAGE_FRAME, PLAQUED_FRAME};
    use qvp_format::{HAND_LOWER, HAND_UPPER};
    use std::sync::Arc;

    fn labelled(page_frame: u32, labels: u32) -> DressSpec {
        DressSpec { page_frame, labels, ..DressSpec::default() }
    }
    fn screen(w: f32, h: f32) -> LayoutSpec {
        LayoutSpec { viewport_w: w, viewport_h: h, ..LayoutSpec::default() }
    }
    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 2e-2
    }
    /// How many outlines a page draws of a kind.
    fn drawn(p: &Page, kind: OrnamentKind) -> usize {
        p.dress_of().unwrap().draws.iter().filter(|t| t.flags & 0xff == kind as u32).count()
    }
    /// What a page says, as (kind, number).
    fn said(p: &Page) -> Vec<(PageLabelKind, u32)> {
        p.dress_labels().iter().map(|l| (l.kind, l.number)).collect()
    }
    fn found(p: &Page, kind: PageLabelKind) -> PageLabel {
        *p.dress_labels().iter().find(|l| l.kind == kind).unwrap_or_else(|| panic!("no {kind:?}"))
    }

    #[test]
    fn each_label_is_on_or_off_by_itself_with_any_border_or_none() {
        use PageLabelKind::*;
        let set = ornaments();
        // the first quarter of the second hizb ends on it, so it has a mark in its margin
        let mut p = Page::from_data(mushaf_page(23, 6)).unwrap();
        let bits = [
            (LABELS_SURAH_NAME, SurahName),
            (LABELS_SURAH_NUMBER, SurahNumber),
            (LABELS_JUZ, Juz),
            (LABELS_PAGE_NUMBER, PageNumber),
            (LABELS_MARGIN_MARK, MarginMark),
        ];
        for page_frame in [NONE, PAGE_FRAME, PLAQUED_FRAME] {
            for labels in 1..=LABELS_ALL {
                p.dress(&set, &labelled(page_frame, labels)).unwrap();
                p.layout(&screen(390.0, 844.0));
                let kinds: Vec<PageLabelKind> = said(&p).iter().map(|l| l.0).collect();
                // as in print, a name has no number after it, beside a print's frame or in a plaque
                let unnumbered =
                    page_frame == PAGE_FRAME || (page_frame == PLAQUED_FRAME && labels & LABELS_SURAH_NAME != 0);
                let mut want: Vec<PageLabelKind> = bits
                    .iter()
                    .filter(|b| labels & b.0 != 0 && !(unnumbered && b.1 == SurahNumber))
                    .map(|b| b.1)
                    .collect();
                assert_eq!(kinds, want, "frame {page_frame}, labels {labels:05b}");
                want.clear();
                // each drawn label is inside the place it was given, and inside the page
                let l = p.current_layout().unwrap();
                let (w, h) = (l.content_w, l.content_h);
                for label in p.dress_labels() {
                    assert!(label.is_drawn, "{label:?}");
                    let (ink, place) = (label.ink, label.place);
                    assert!(ink[0] < ink[2] && ink[1] < ink[3], "{label:?}");
                    assert!(ink[0] >= place[0] - 0.02 && ink[2] <= place[2] + 0.02, "{label:?}");
                    assert!(ink[1] >= place[1] - 0.02 && ink[3] <= place[3] + 0.02, "{label:?}");
                    assert!(place[0] >= -0.02 && place[1] >= -0.02 && place[2] <= w + 0.02 && place[3] <= h + 0.02);
                }
            }
        }
    }

    #[test]
    fn labels_stand_outside_a_border_and_inside_its_plaques() {
        use PageLabelKind::*;
        let set = ornaments();
        let mut p = mushaf(5);
        p.dress(&set, &labelled(PAGE_FRAME, LABELS_ALL)).unwrap();
        let l = p.layout(&screen(390.0, 844.0)).clone();
        let text = (l.offset_x + l.laid_left * l.scale, l.offset_x + (l.laid_left + l.laid_width) * l.scale);
        let (top, bottom) = (l.offset_y + l.laid_top * l.scale, l.offset_y + (l.laid_top + l.laid_height) * l.scale);
        let art = l.around.art.map(|v| v * l.scale);
        // this lettering has the surah on the left and the juz on the right, on one baseline
        let (surah, juz, number) = (found(&p, SurahName), found(&p, Juz), found(&p, PageNumber));
        assert_eq!((surah.side, juz.side, number.side), (LabelSide::Left, LabelSide::Right, LabelSide::Center));
        assert_eq!(surah.baseline, juz.baseline);
        assert!(surah.ink[3] <= top - art[1] + 0.02 && number.ink[1] >= bottom + art[3] - 0.02);
        assert!(near((number.ink[0] + number.ink[2]) / 2.0, (text.0 + text.1) / 2.0));
        // the mark in the margin is on the outer side, right of an odd page
        let mut with_mark = Page::from_data(mushaf_page(5, 6)).unwrap();
        with_mark.dress(&set, &labelled(PAGE_FRAME, LABELS_ALL)).unwrap();
        assert!(found(&with_mark, MarginMark).ink[0] > with_mark.width() * 0.9);
        let mut even = Page::from_data(mushaf_page(6, 6)).unwrap();
        even.dress(&set, &labelled(PAGE_FRAME, LABELS_ALL)).unwrap();
        assert!(found(&even, MarginMark).ink[2] < even.width() * 0.1);

        // plaques hold the names on the two sides of the top and the number below
        p.dress(&set, &labelled(PLAQUED_FRAME, LABELS_ALL)).unwrap();
        let (surah, juz, number) = (found(&p, SurahName), found(&p, Juz), found(&p, PageNumber));
        assert!([surah, juz, number].iter().all(|l| l.side == LabelSide::Center));
        assert_eq!(surah.baseline, juz.baseline, "the two names of a page have one size");
        assert!(surah.place[2] < juz.place[0]);
        // each is centred in its plaque, and the name has no number after it
        assert!(!said(&p).iter().any(|l| l.0 == SurahNumber));
        for (first, last) in [(surah, surah), (juz, juz), (number, number)] {
            let middle = (first.place[0] + first.place[2]) / 2.0;
            assert!((first.ink[2] + last.ink[0] - 2.0 * middle).abs() < 2.0, "{first:?} {last:?}");
        }
        let border = p.dress_of().unwrap().view_box;
        let page = p.current_layout().unwrap();
        assert!(surah.place[1] >= page.offset_y + border[1] * page.scale - 0.02, "inside the border's own box");
        // with one name on, one plaque stands in the middle of the top
        p.dress(&set, &labelled(PLAQUED_FRAME, LABELS_JUZ)).unwrap();
        let juz = found(&p, Juz);
        let page = p.current_layout().unwrap();
        assert!(near(
            (juz.place[0] + juz.place[2]) / 2.0,
            page.offset_x + (page.laid_left + page.laid_width / 2.0) * page.scale
        ));
    }

    #[test]
    fn pages_1_and_2_keep_the_border_in_place_and_carry_no_label() {
        let set = ornaments();
        // A border with plaques has none on the opening pages. Its rows are whole repeats there,
        // so it cannot stand in quite the same place.
        for (page_frame, off) in [(PAGE_FRAME, 0.1), (PLAQUED_FRAME, 5.0)] {
            let mut boxes = vec![];
            for number in 1..=4u16 {
                let mut p = mushaf(number);
                p.dress(&set, &labelled(page_frame, LABELS_ALL)).unwrap();
                let l = p.layout(&LayoutSpec { fill_height: true, ..screen(390.0, 844.0) }).clone();
                assert_eq!(p.dress_labels().is_empty(), number <= 2);
                let text = [l.offset_x + l.laid_left * l.scale, l.offset_y + l.laid_top * l.scale];
                boxes.push([text[0], text[1], l.scale, l.content_h]);
            }
            for b in &boxes[1..] {
                assert!(b.iter().zip(&boxes[0]).all(|(a, b)| (a - b).abs() < off), "{boxes:?}");
            }
        }
    }

    #[test]
    fn the_running_head_names_the_surah_of_most_lines_and_every_surah_that_begins() {
        // the fixture has six lines of one surah, the next one's title, and eight lines of it
        let head = mushaf(5).running_head();
        assert_eq!((head.surahs, head.juz, head.hizb), (vec![3], 3, 5));
        // a page on which two surahs begin names both
        let mut data = mushaf_page(5, 0);
        let moved = |surah: u16, ayah: u16| {
            if surah == 2 {
                (113, ayah - 284)
            } else {
                (114, ayah)
            }
        };
        data.words.iter_mut().for_each(|w| (w.surah, w.ayah) = moved(w.surah, w.ayah));
        data.ayahs.iter_mut().for_each(|a| (a.surah, a.ayah) = moved(a.surah, a.ayah));
        let mut p = Page::from_data(data).unwrap();
        assert_eq!((p.running_head().surahs, p.running_head().juz), (vec![113, 114], 30));
        // they are read from right to left, each with its number after it
        p.dress(&ornaments(), &labelled(NONE, LABELS_SURAH_NAME | LABELS_SURAH_NUMBER)).unwrap();
        use PageLabelKind::*;
        assert_eq!(said(&p), [(SurahName, 113), (SurahNumber, 113), (SurahName, 114), (SurahNumber, 114)]);
        let x: Vec<f32> = p.dress_labels().iter().map(|l| l.ink[0]).collect();
        assert!(x.windows(2).all(|x| x[0] > x[1]), "{x:?}");
    }

    #[test]
    fn a_head_names_what_its_print_names() {
        // page 5 with two surahs beginning on it, which the rule names both
        let mut data = mushaf_page(5, 0);
        let moved = |surah: u16, ayah: u16| match (surah, ayah) {
            (2, ayah) if ayah > 284 => (113, ayah - 284),
            (2, ayah) => (112, ayah),
            (_, ayah) => (114, ayah),
        };
        data.words.iter_mut().for_each(|w| (w.surah, w.ayah) = moved(w.surah, w.ayah));
        data.ayahs.iter_mut().for_each(|a| (a.surah, a.ayah) = moved(a.surah, a.ayah));
        let page = data.header.page;
        let named = |head_pages: Vec<HeadPages>| {
            let mut set = ornament_set();
            let Extra::Lettering(l) = &mut set.ornaments[LETTERING as usize].extra else { panic!() };
            l.head_pages = head_pages;
            let mut p = Page::from_data(data.clone()).unwrap();
            p.dress(&Arc::new(Ornaments::new(set)), &labelled(NONE, LABELS_SURAH_NAME)).unwrap();
            said(&p).into_iter().map(|(_, n)| n).collect::<Vec<_>>()
        };
        let rule = named(vec![]);
        let one = rule[0];
        assert!(rule.len() > 1, "{rule:?}");
        assert_eq!(named(vec![HeadPages { surah: one as u16, first: page, last: page }]), [one]);
        // pages of another mushaf, or a surah this page does not have, leave the rule
        assert_eq!(named(vec![HeadPages { surah: one as u16, first: page + 1, last: page + 2 }]), rule);
        assert_eq!(named(vec![HeadPages { surah: 50, first: page, last: page }]), rule);
    }

    #[test]
    fn a_page_takes_the_drawing_and_the_places_its_print_has_for_it() {
        let page = mushaf(5).page_number();
        let laid = |variant_page: u16, places: &[(u16, f32)]| {
            let mut set = ornament_set();
            let Extra::Lettering(l) = &mut set.ornaments[LETTERING as usize].extra else { panic!() };
            let mut label = *l.label(LabelKind::Surah, 3).unwrap();
            label.width *= 2.0;
            label.ink[1] *= 2.0;
            l.variants = vec![LabelVariant { label, pages: vec![(variant_page, variant_page)] }];
            let of = |&(surah, center): &(u16, f32)| NamePlace { surah, page, center };
            l.name_places = places.iter().map(of).collect();
            let width = l.border_width;
            let mut p = mushaf(5);
            p.dress(&Arc::new(Ornaments::new(set)), &labelled(PAGE_FRAME, LABELS_SURAH_NAME)).unwrap();
            let l = p.layout(&screen(390.0, 844.0)).clone();
            let name = found(&p, PageLabelKind::SurahName);
            let frame = l.around.line.0 * 2.0 + mushaf(5).width();
            (name.ink[2] - name.ink[0], (name.ink[0] + name.ink[2]) / 2.0, frame, width)
        };
        let (plain, other_page, here) = (laid(page + 1, &[]), laid(page + 1, &[]), laid(page, &[]));
        assert!(near(plain.0, other_page.0) && here.0 > 1.5 * plain.0, "{plain:?} {here:?}");
        // a fifth and two fifths of the lettering's border from the right
        let (near_right, further) =
            (laid(page + 1, &[(3, plain.3 / 5.0)]), laid(page + 1, &[(3, 2.0 * plain.3 / 5.0)]));
        let moved = near_right.1 - further.1;
        assert!(moved > 0.18 * near_right.2 && moved < 0.25 * near_right.2, "{moved} of {}", near_right.2);
    }

    /// The names of the head follow the riwayah the page states, whatever lettering is worn.
    #[test]
    fn a_page_takes_the_names_as_its_own_riwayah_writes_them() {
        let widths = |riwayah: &str| {
            let mut set = ornament_set();
            let Extra::Lettering(l) = &mut set.ornaments[LETTERING as usize].extra else { panic!() };
            let mut label = *l.label(LabelKind::Surah, 3).unwrap();
            label.width *= 2.0;
            label.ink[1] *= 2.0;
            l.riwayah_names = vec![RiwayahName { riwayah: "duri".into(), label, pages: vec![] }];
            let mut data = mushaf_page(428, 0);
            data.riwayah = riwayah.into();
            let mut p = Page::from_data(data).unwrap();
            p.dress(&Arc::new(Ornaments::new(set)), &labelled(PAGE_FRAME, LABELS_SURAH_NAME)).unwrap();
            p.layout(&screen(390.0, 844.0));
            let name = found(&p, PageLabelKind::SurahName);
            name.ink[2] - name.ink[0]
        };
        let hafs = widths("hafs");
        assert!(widths("duri") > 1.5 * hafs, "a Duri page takes the Duri writing");
        // no riwayah stated, and one the lettering has no writing of, take the labels
        assert!(near(widths(""), hafs) && near(widths("warsh"), hafs));
    }

    #[test]
    fn two_long_names_on_a_narrow_page_do_not_meet() {
        let set = ornaments();
        let mut p = mushaf(5);
        // the names grow to three times their size, and the page does not
        let spec = DressSpec { label_scale: 3.0, ..labelled(NONE, LABELS_ALL) };
        p.dress(&set, &spec).unwrap();
        p.layout(&screen(320.0, 568.0));
        let (surah, juz) = (found(&p, PageLabelKind::SurahName), found(&p, PageLabelKind::Juz));
        assert!(surah.ink[2] < juz.ink[0], "{surah:?} {juz:?}");
        assert!(surah.ink[0] >= -0.02 && juz.ink[2] <= p.current_layout().unwrap().content_w + 0.02);
    }

    #[test]
    fn a_page_named_with_an_atlas_says_its_surahs_and_its_juz() {
        use crate::meta::Language;
        use qvp_format::atlas::{Atlas, AtlasSurah};
        let p = Page::from_data(mushaf_page(23, 6)).unwrap();
        let head = p.running_head();
        let surahs = head.surahs.iter().map(|&n| AtlasSurah {
            n,
            first_page: 1,
            ayah_count: 1,
            place: 255,
            arabic: format!("ا{n}"),
            latin: format!("S{n}"),
            english: String::new(),
        });
        let atlas = Atlas { surahs: surahs.collect(), ..Atlas::default() };
        let names: String = head.surahs.iter().map(|n| format!(", Surah S{n}")).collect();
        let juz = head.juz;
        assert_eq!(p.page_label_with(Language::English, Some(&atlas)), format!("Mushaf page 23{names}, Juz {juz}"));
        let names: String = head.surahs.iter().map(|n| format!("، سورة ا{n}")).collect();
        assert_eq!(p.page_label_with(Language::Arabic, Some(&atlas)), format!("صفحة المصحف 23{names}، الجزء {juz}"));
        // with no atlas, or one that names no surah of the page, the label of the page alone
        for atlas in [None, Some(&Atlas::default())] {
            assert_eq!(p.page_label_with(Language::English, atlas), p.page_label(Language::English));
        }
    }

    #[test]
    fn the_wider_side_of_a_running_head_has_more_of_it() {
        // three short surahs on one page: their names take most of the head
        let mut data = mushaf_page(5, 0);
        let moved = |surah: u16, ayah: u16| match (surah, ayah) {
            (2, ayah) => (112, ayah - 284),
            (_, 1) => (113, 1),
            (_, ayah) => (114, ayah - 1),
        };
        data.words.iter_mut().for_each(|w| (w.surah, w.ayah) = moved(w.surah, w.ayah));
        data.ayahs.iter_mut().for_each(|a| (a.surah, a.ayah) = moved(a.surah, a.ayah));
        let mut p = Page::from_data(data).unwrap();
        p.dress(&ornaments(), &labelled(PAGE_FRAME, LABELS_ALL)).unwrap();
        p.layout(&screen(390.0, 844.0));
        assert_eq!(p.running_head().surahs, [112, 113, 114]);
        let labels = p.dress_labels();
        for l in labels.iter().filter(|l| l.kind != PageLabelKind::MarginMark) {
            assert!(l.ink[0] >= l.place[0] - 0.02 && l.ink[2] <= l.place[2] + 0.02, "{l:?}");
        }
        let (surah, juz) = (found(&p, PageLabelKind::SurahName).place, found(&p, PageLabelKind::Juz).place);
        assert_eq!(surah[2], juz[0], "the two sides meet");
        assert!(surah[2] - surah[0] > juz[2] - juz[0], "{surah:?} {juz:?}");
    }

    /// A print mirrors the ornament of some side marks: each end of a mark on its own, on its
    /// printed page and with its own side mark alone.
    #[test]
    fn a_side_mark_is_mirrored_where_its_print_mirrors_it_and_nowhere_else() {
        let set = ornaments();
        let own = set.set().ornaments[MARGIN_FRAME as usize].style.clone();
        let spec = DressSpec { margin_frame: MARGIN_FRAME, ..labelled(NONE, LABELS_MARGIN_MARK) };
        // the frame's outlines, the place of each label, and where its words are
        let worn = |quarter: u16, print: &str, hand: u8, layout: LayoutSpec| {
            let mut data = mushaf_page(23, quarter);
            data.mark_hands = qvp_format::MarkHands { print: print.into(), marks: vec![hand] };
            let mut p = Page::from_data(data).unwrap();
            p.dress(&set, &spec).unwrap();
            p.layout(&layout);
            let d = p.dress_of().unwrap().clone();
            let frame: Vec<_> = d
                .draws
                .iter()
                .filter(|t| t.flags & 0xff == OrnamentKind::MarginFrame as u32)
                .map(|t| (p.dress_outline(t.outline).unwrap().clone(), t.transform))
                .collect();
            let writing: Vec<_> = d
                .draws
                .iter()
                .filter(|t| t.flags & 0xff != OrnamentKind::MarginFrame as u32)
                .map(|t| (t.outline, t.transform))
                .collect();
            (frame, writing)
        };
        let printed = || screen(390.0, 844.0);
        let rows = || LayoutSpec {
            reflow: Some(ReflowSpec { zoom: 2.0, ..ReflowSpec::default() }),
            keep_surround: true,
            ..screen(390.0, 844.0)
        };
        // a juz has an ornament at each end
        let plain = worn(9, &own, 0, printed());
        assert!(!plain.0.is_empty());
        let hands = [HAND_UPPER, HAND_LOWER, HAND_UPPER | HAND_LOWER].map(|h| worn(9, &own, h, printed()));
        for (i, mirrored) in hands.iter().enumerate() {
            assert_ne!(mirrored.0, plain.0, "hand {}", i + 1);
            assert_eq!(mirrored.1, plain.1, "no writing moves");
        }
        assert_ne!(hands[0].0, hands[1].0, "each end has its own");
        assert_eq!(worn(9, "another-print", HAND_UPPER | HAND_LOWER, printed()).0, plain.0);
        assert_eq!(worn(9, &own, HAND_UPPER, rows()).0, worn(9, &own, 0, rows()).0);
        // as many draws, so a stated "not mirrored" is a hand too, and differs from no statement
        // only where the design mirrors a pair of ends
        assert_eq!(worn(9, &own, 0, printed()).1, plain.1);
        // a quarter has no ornament below its words
        assert_eq!(worn(6, &own, HAND_LOWER, printed()).0, worn(6, &own, 0, printed()).0);
        assert_ne!(worn(6, &own, HAND_UPPER, printed()).0, worn(6, &own, 0, printed()).0);
    }

    #[test]
    fn a_marks_hand_is_counted_from_the_drawing_not_from_the_side_of_the_page() {
        let set = ornaments();
        let own = set.set().ornaments[MARGIN_FRAME as usize].style.clone();
        let spec = DressSpec { margin_frame: MARGIN_FRAME, ..labelled(NONE, LABELS_MARGIN_MARK) };
        // how each piece of the frame is turned on a juz's page: true where it is mirrored
        let turned = |page: u16, hand: u8| {
            let mut data = mushaf_page(page, 9);
            data.mark_hands = qvp_format::MarkHands { print: own.clone(), marks: vec![hand] };
            let mut p = Page::from_data(data).unwrap();
            p.dress(&set, &spec).unwrap();
            p.layout(&screen(390.0, 844.0));
            let d = p.dress_of().unwrap();
            let frame = d.draws.iter().filter(|t| t.flags & 0xff == OrnamentKind::MarginFrame as u32);
            frame.map(|t| t.transform[0] < 0.0).collect::<Vec<_>>()
        };
        for page in [23, 24] {
            assert!(turned(page, 0).iter().all(|m| !m), "clear bits: as drawn, page {page}");
        }
        let both = HAND_UPPER | HAND_LOWER;
        assert!(turned(23, both).contains(&true), "set bits: the drawing mirrored");
        assert_eq!(turned(23, both), turned(24, both));
    }

    /// Each print has its own margin texts, whatever lettering is worn.
    #[test]
    fn a_page_has_the_margin_texts_of_its_own_riwayah_alone() {
        use MarkKind::*;
        let of = |riwayah: &str, quarter: u16, ayah: Option<(u16, u16)>| {
            let mut data = mushaf_page(23, quarter);
            data.riwayah = riwayah.into();
            if let Some(ayah) = ayah {
                let w = data.words.iter_mut().find(|w| w.n_paths > 0).unwrap();
                (w.surah, w.ayah) = ayah;
                data.paths[w.first_path as usize].mark = Mark::Saktah;
            }
            let p = Page::from_data(data).unwrap();
            p.margin_marks().iter().map(|n| n.kind).collect::<Vec<_>>()
        };
        for ayah in [(18, 1), (36, 52), (69, 28), (75, 27), (83, 14)] {
            assert_eq!(of("hafs", 0, Some(ayah)), [Saktah]);
            assert_eq!(of("", 0, Some(ayah)), [Saktah]);
            assert_eq!(of("shubah", 0, Some(ayah)) == [Saktah], ayah == (69, 28), "{ayah:?}");
            for riwayah in ["warsh", "qalun", "duri", "susi"] {
                assert_eq!(of(riwayah, 0, Some(ayah)), [], "{riwayah} {ayah:?}");
            }
        }
        // (quarter, Hafs and Shubah, Warsh, Qalun, Duri and Susi)
        for (quarter, hafs, warsh, qalun, duri) in [
            (6, Some(RubuAlHizb), Some(RubuAlHizb), Some(RubuAlHizb), None),
            (7, Some(NisfAlHizb), Some(NisfAlHizb), Some(NisfAlHizb), None),
            (8, Some(ThalathatArbaAlHizb), Some(RubuAlHizb), Some(RubuAlHizb), None),
            (5, Some(Hizb), Some(Hizb), Some(Hizb), Some(Hizb)),
            (9, Some(Juz), Some(Juz), Some(Hizb), Some(Juz)),
        ] {
            for (riwayah, want) in
                [("hafs", hafs), ("shubah", hafs), ("warsh", warsh), ("qalun", qalun), ("duri", duri), ("susi", duri)]
            {
                let want: Vec<MarkKind> = want.into_iter().collect();
                assert_eq!(of(riwayah, quarter, None), want, "{riwayah} quarter {quarter}");
            }
        }
    }

    /// The fixture's lettering has one drawing for a quarter with a sajdah, and none for three
    /// quarters with one.
    #[test]
    fn a_sajdah_its_print_draws_in_no_one_box_with_the_division_has_its_own() {
        let set = ornaments();
        let said_of = |quarter: u16| {
            let mut data = mushaf_page(23, quarter);
            let word = data.ayahs.iter().find(|a| a.rubu_al_hizb == quarter).unwrap().first_word;
            let line = data.words[word as usize].line_index;
            let d = data.decorations.iter_mut().find(|d| d.kind == qvp_format::DecoKind::AyahMark).unwrap();
            d.line = line;
            data.paths[d.first_path as usize].mark = Mark::SajdahMark;
            let mut p = Page::from_data(data).unwrap();
            assert_eq!(p.n_ornamented_marks(), 1, "the page's record counts the mark once");
            p.dress(&set, &labelled(PAGE_FRAME, LABELS_MARGIN_MARK)).unwrap();
            p.layout(&screen(390.0, 844.0));
            p.dress_labels().iter().map(|l| (l.number, l.place)).collect::<Vec<_>>()
        };
        let one = said_of(6);
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].0, MarkKind::RubuAlHizb as u32);
        let two = said_of(8);
        assert_eq!(two.len(), 2, "{two:?}");
        assert_eq!(two[0].0, MarkKind::ThalathatArbaAlHizb as u32);
        assert_eq!(two[1].0, MarkKind::Sajdah as u32);
        assert!(two[1].1[1] > two[0].1[3], "the sajdah stands below the division: {two:?}");
    }

    /// The page's record of a print with a separate sajdah box counts two marks.
    #[test]
    fn a_record_with_a_mark_for_the_sajdah_has_two_marks_on_the_page() {
        let mut data = mushaf_page(23, 8);
        let word = data.ayahs.iter().find(|a| a.rubu_al_hizb == 8).unwrap().first_word;
        let line = data.words[word as usize].line_index;
        let d = data.decorations.iter_mut().find(|d| d.kind == qvp_format::DecoKind::AyahMark).unwrap();
        d.line = line;
        data.paths[d.first_path as usize].mark = Mark::SajdahMark;
        let one = Page::from_data(data.clone()).unwrap();
        assert_eq!((one.n_ornamented_marks(), one.n_shared_sajdahs()), (1, 1));
        data.mark_hands = qvp_format::MarkHands { print: "m-1".into(), marks: vec![0, 0] };
        let two = Page::from_data(data).unwrap();
        assert_eq!((two.n_ornamented_marks(), two.n_shared_sajdahs()), (2, 0));
        let kinds: Vec<_> = two.marks_in(None).iter().map(|(n, _)| n.kind).collect();
        assert_eq!(kinds, [MarkKind::ThalathatArbaAlHizb, MarkKind::Sajdah]);
    }

    #[test]
    fn a_margin_mark_stands_level_with_the_line_its_division_begins_on() {
        let set = ornaments();
        use MarkKind::*;
        // (quarter, what the mark says, how many digits are written in it)
        for (quarter, kind, digits) in [
            (6, RubuAlHizb, 0),
            (7, NisfAlHizb, 0),
            (8, ThalathatArbaAlHizb, 0),
            (5, Hizb, 1),
            (9, Juz, 2),
            (81, Juz, 4),
        ] {
            let mut p = Page::from_data(mushaf_page(23, quarter)).unwrap();
            p.dress(&set, &labelled(PAGE_FRAME, LABELS_MARGIN_MARK)).unwrap();
            for spec in [
                screen(390.0, 844.0),
                LayoutSpec {
                    reflow: Some(ReflowSpec { zoom: 2.0, ..ReflowSpec::default() }),
                    keep_surround: true,
                    ..screen(390.0, 844.0)
                },
            ] {
                let l = p.layout(&spec).clone();
                let [mark] = p.dress_labels()[..] else { panic!("{:?}", said(&p)) };
                assert_eq!((mark.kind, mark.number), (PageLabelKind::MarginMark, kind as u32), "quarter {quarter}");
                // the ayah begins on the fourth line, and its first word's line is the mark's
                let first = p.data().ayahs.iter().find(|a| a.rubu_al_hizb == quarter).unwrap().first_word;
                let w = p.data().words[first as usize];
                let y = (w.bbox.y0 + w.bbox.y1) as f32 / 2.0 / p.quant();
                let (_, line) = crate::fixtures::placed_point(&p, &l, w.first_path, 0.0, y);
                assert!((mark.baseline - line).abs() < 1.0, "{} beside {line}", mark.baseline);
                assert!(mark.ink[1] < line && line < mark.ink[3]);
                // the medallion, the words, then the digits
                assert_eq!(drawn(&p, OrnamentKind::Lettering), 2 + digits);
            }
        }
        // the first quarter of the mushaf has no mark, and a page with no division none
        for quarter in [0, 1] {
            let mut p = Page::from_data(mushaf_page(23, quarter)).unwrap();
            p.dress(&set, &labelled(PAGE_FRAME, LABELS_MARGIN_MARK)).unwrap();
            assert!(p.dress_labels().is_empty());
        }
    }

    #[test]
    fn a_margin_frame_takes_the_place_of_the_medallion() {
        let set = ornaments();
        let phone = screen(390.0, 844.0);
        let with = |margin_frame: u32| DressSpec { margin_frame, ..labelled(PAGE_FRAME, LABELS_MARGIN_MARK) };
        // a quarter has a cap and a foot, and a hizb a second cap
        for (number, quarter, digits) in [(23, 6, 0), (24, 6, 0), (23, 5, 1)] {
            let mut p = Page::from_data(mushaf_page(number, quarter)).unwrap();
            p.dress(&set, &with(NONE)).unwrap();
            let bare = p.layout(&phone).clone();
            let medallion = found(&p, PageLabelKind::MarginMark);
            assert_eq!((drawn(&p, OrnamentKind::MarginFrame), drawn(&p, OrnamentKind::Lettering)), (0, 2 + digits));

            p.dress(&set, &with(MARGIN_FRAME)).unwrap();
            let l = p.current_layout().unwrap().clone();
            assert_eq!((l.scale, l.laid_left), (bare.scale, bare.laid_left), "the page stays where it was");
            // the solid shape, the ground, a shade under each cap and the pen lines, and the words
            // with no medallion behind them
            let caps = 1 + digits;
            assert_eq!(drawn(&p, OrnamentKind::MarginFrame), 3 + caps);
            assert_eq!(drawn(&p, OrnamentKind::Lettering), 1 + digits);

            // the frame is as wide as the medallion, 34 units, and stands where it stood
            let mark = found(&p, PageLabelKind::MarginMark);
            let unit = l.around.label_unit * l.scale;
            let center = |b: [f32; 4]| [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0];
            assert!(near(mark.place[2] - mark.place[0], 26.0 * unit), "{mark:?}");
            assert!(near(center(mark.place)[0], center(medallion.place)[0]));
            let ends = if digits > 0 { 32.0 + 32.0 } else { 32.0 + 6.0 };
            assert!(near(mark.place[3] - mark.place[1], (100.0 - ends) * unit), "{mark:?}");
            // the words are in the middle of it, level with the line
            for (a, b) in center(mark.ink).into_iter().zip(center(mark.place)) {
                assert!(near(a, b), "{mark:?}");
            }
            assert!(near(center(mark.ink)[1], mark.baseline) && near(mark.baseline, medallion.baseline));
            assert!(near(mark.ink[2] - mark.ink[0], 20.0 * unit) && near(mark.ink[3] - mark.ink[1], 16.0 * unit));
            assert_eq!(mark.ink, medallion.ink, "the words do not move");
        }
    }

    #[test]
    fn words_that_need_a_wider_frame_get_the_room_on_every_page() {
        // the words of a juz, alone in this lettering, are wider than the frame's place
        let mut raw = ornament_set();
        if let Extra::Lettering(l) = &mut raw.ornaments[LETTERING as usize].extra {
            l.marks.iter_mut().filter(|m| m.kind == MarkKind::Juz).for_each(|m| m.words_size[0] = 39.0);
        }
        let set = Arc::new(Ornaments::new(raw));
        let room = |quarter: u16, margin_frame: u32| {
            let mut p = Page::from_data(mushaf_page(24, quarter)).unwrap();
            p.dress(&set, &DressSpec { margin_frame, ..labelled(PAGE_FRAME, LABELS_ALL) }).unwrap();
            let a = p.layout(&screen(390.0, 844.0)).around.clone();
            let mark = p.dress_labels().iter().find(|l| l.kind == PageLabelKind::MarginMark).copied();
            (a.room[0] + a.room[2], a.label_unit, mark, p.current_layout().unwrap().clone())
        };
        // half as wide again as the medallion: 39 of the 26 units
        let (juz, unit, mark, l) = room(9, MARGIN_FRAME);
        assert!(near(juz, (8.0 + 51.0 + 1.0) * unit), "{juz}");
        let place = mark.unwrap().place;
        assert!(near(place[2] - place[0], 39.0 * unit * l.scale), "{place:?}");
        assert!(place[0] > 0.0 && place[2] < l.offset_x + l.laid_left * l.scale);
        for quarter in [0, 6] {
            assert!(near(room(quarter, MARGIN_FRAME).0, juz), "the text has one size on every page");
        }
        assert!(near(room(9, NONE).0, (8.0 + 34.4 + 1.0) * unit));
    }

    /// The round window of a juz is no wider than the straight one, so a set that has it gives
    /// the text of a dressed page the size that a set without it gives.
    #[test]
    fn a_print_places_its_marks_lower_and_its_names_past_the_border() {
        let drawn = |down: f32, inset: f32| {
            let mut raw = ornament_set();
            if let Extra::Lettering(l) = &mut raw.ornaments[LETTERING as usize].extra {
                (l.mark_down, l.surah.inset, l.division.inset) = (down, inset, inset);
            }
            let set = Arc::new(Ornaments::new(raw));
            let mut p = Page::from_data(mushaf_page(23, 9)).unwrap();
            p.dress(&set, &labelled(PAGE_FRAME, LABELS_ALL)).unwrap();
            let l = p.layout(&screen(390.0, 844.0)).clone();
            let unit = l.around.label_unit * l.scale;
            (found(&p, PageLabelKind::MarginMark), found(&p, PageLabelKind::SurahName), unit, p.view_box())
        };
        let (mark, name, unit, view) = drawn(0.0, 0.0);
        let (lower, ..) = drawn(6.0, 0.0);
        assert!(near(lower.place[1] - mark.place[1], 6.0 * unit), "{lower:?} under {mark:?}");
        assert!(near(lower.baseline, mark.baseline), "its line has not moved");
        // past the border on either side, and the page is wide enough to hold it
        let (_, out, out_unit, out_view) = drawn(0.0, -20.0);
        let reach = |l: &PageLabel, unit: f32| match l.side {
            LabelSide::Left => -l.place[0] / unit,
            _ => l.place[2] / unit,
        };
        assert!(reach(&out, out_unit) > reach(&name, unit), "{out:?} past {name:?}");
        assert!(out_view[2] >= view[2], "{out_view:?} holds no less than {view:?}");
    }

    #[test]
    fn the_running_head_takes_its_own_name_of_a_surah_and_a_plaque_the_label() {
        let drawn = |own: bool| {
            let mut raw = ornament_set();
            if let Extra::Lettering(l) = &mut raw.ornaments[LETTERING as usize].extra {
                if own {
                    let names = l.labels.iter().filter(|n| n.kind == LabelKind::Surah).cloned();
                    l.head_surahs = names
                        .map(|mut n| {
                            n.width *= 2.0;
                            n.ink = n.ink.map(|v| v * 2.0);
                            n
                        })
                        .collect();
                }
            }
            let set = Arc::new(Ornaments::new(raw));
            [PAGE_FRAME, PLAQUED_FRAME].map(|frame| {
                let mut p = Page::from_data(mushaf_page(23, 9)).unwrap();
                p.dress(&set, &labelled(frame, LABELS_SURAH_NAME)).unwrap();
                p.layout(&screen(390.0, 844.0));
                let name = found(&p, PageLabelKind::SurahName);
                (name.ink[2] - name.ink[0]) / (name.ink[3] - name.ink[1])
            })
        };
        let ([head, plaque], [own_head, own_plaque]) = (drawn(false), drawn(true));
        assert!(own_head > head * 1.8, "{own_head} beside {head}");
        assert!(near(plaque, own_plaque), "a plaque keeps the label");
    }

    #[test]
    fn a_frame_with_a_round_window_leaves_the_text_of_a_dressed_page_its_size() {
        // words that fit the circle of the window, and words that do not
        for height in [16.0, 40.0] {
            let set = |windowed: bool| {
                let mut raw = ornament_set();
                if let Extra::Lettering(l) = &mut raw.ornaments[LETTERING as usize].extra {
                    l.marks.iter_mut().filter(|m| m.kind == MarkKind::Juz).for_each(|m| m.words_size[1] = height);
                }
                if let Extra::MarginFrame(f) = &mut raw.ornaments[MARGIN_FRAME as usize].extra {
                    f.window = windowed.then(|| {
                        Box::new(MarginWindow {
                            join: 32.0,
                            end: 32.0,
                            ring_place: [13.0, 20.0],
                            ring_length: 100.0,
                            is_paired: false,
                            cap2: f.cap,
                            ring: f.cap,
                        })
                    });
                }
                Arc::new(Ornaments::new(raw))
            };
            let (plain, windowed) = (set(false), set(true));
            // a quarter, a hizb and a juz
            for quarter in [6, 5, 9] {
                let text = |set: &Arc<Ornaments>| {
                    let mut p = Page::from_data(mushaf_page(24, quarter)).unwrap();
                    let spec = DressSpec { margin_frame: MARGIN_FRAME, ..labelled(PAGE_FRAME, LABELS_ALL) };
                    p.dress(set, &spec).unwrap();
                    let l = p.layout(&screen(390.0, 844.0)).clone();
                    (l.scale, l.fit_scale, l.around.room)
                };
                assert_eq!(text(&windowed), text(&plain), "words {height} high, quarter {quarter}");
            }
        }
    }

    #[test]
    fn a_label_the_set_does_not_draw_still_has_its_place() {
        use PageLabelKind::*;
        // a set with no lettering at all
        let mut raw = ornament_set();
        raw.ornaments.truncate(LETTERING as usize);
        let bare = Arc::new(Ornaments::new(raw));
        // a lettering without surah 3
        let mut raw = ornament_set();
        if let Extra::Lettering(l) = &mut raw.ornaments[LETTERING as usize].extra {
            l.labels.retain(|l| (l.kind, l.number) != (LabelKind::Surah, 3));
        }
        let gap = Arc::new(Ornaments::new(raw));
        for page_frame in [NONE, PAGE_FRAME, PLAQUED_FRAME] {
            let mut p = Page::from_data(mushaf_page(5, 6)).unwrap();
            p.dress(&bare, &labelled(page_frame, LABELS_ALL)).unwrap();
            assert_eq!(p.dress_of().unwrap().lettering(), NONE);
            assert!(p.dress_of().unwrap().draws.iter().all(|t| t.flags & 0xff == OrnamentKind::PageFrame as u32));
            let mark = (MarginMark, MarkKind::RubuAlHizb as u32);
            let mut want = vec![(SurahName, 3), (SurahNumber, 3), (Juz, 3), (PageNumber, 5), mark];
            if page_frame != NONE {
                want.retain(|l| l.0 != SurahNumber);
            }
            assert_eq!(said(&p), want);
            for screen in [screen(390.0, 844.0), screen(1024.0, 768.0)] {
                let w = p.layout(&screen).content_w;
                for l in p.dress_labels() {
                    assert!(!l.is_drawn && l.ink == [0.0; 4], "{l:?}");
                    assert!(l.place[0] < l.place[2] && l.place[1] < l.place[3], "{l:?}");
                    assert!(l.place[1] < l.baseline && l.baseline < l.place[3], "{l:?}");
                    assert!(l.place[0] >= -0.02 && l.place[2] <= w + 0.02, "{l:?}");
                }
            }
            p.dress(&gap, &labelled(page_frame, LABELS_ALL)).unwrap();
            assert!(!found(&p, SurahName).is_drawn && found(&p, Juz).is_drawn);
            if page_frame == NONE {
                assert!(found(&p, SurahNumber).is_drawn);
            }
        }
        // the frame of a mark is drawn around the place of words the host writes
        let mut raw = ornament_set();
        raw.ornaments.remove(LETTERING as usize);
        let margin_frame = MARGIN_FRAME - 1;
        let mut p = Page::from_data(mushaf_page(5, 6)).unwrap();
        let spec = DressSpec { margin_frame, ..labelled(PAGE_FRAME, LABELS_MARGIN_MARK) };
        p.dress(&Arc::new(Ornaments::new(raw)), &spec).unwrap();
        let mark = found(&p, MarginMark);
        assert!(!mark.is_drawn && drawn(&p, OrnamentKind::MarginFrame) == 4, "{mark:?}");
        // 34.4 units wide for a design of 34, whose place is 26
        let unit = p.unlaid().around.label_unit;
        assert!(near(mark.place[2] - mark.place[0], 26.0 / 34.0 * 34.4 * unit), "{mark:?}");
        // a lettering says which marks its mushaf prints, and the page asks for no other
        let mut raw = ornament_set();
        if let Extra::Lettering(l) = &mut raw.ornaments[LETTERING as usize].extra {
            l.marks.clear();
        }
        let mut p = Page::from_data(mushaf_page(5, 6)).unwrap();
        p.dress(&Arc::new(Ornaments::new(raw)), &labelled(PAGE_FRAME, LABELS_MARGIN_MARK)).unwrap();
        assert!(p.dress_labels().is_empty());
    }

    #[test]
    fn a_mushaf_that_names_hizbs_shows_the_hizb() {
        let mut raw = ornament_set();
        if let Extra::Lettering(l) = &mut raw.ornaments[LETTERING as usize].extra {
            l.labels.iter_mut().filter(|l| l.kind == LabelKind::Juz).for_each(|l| l.kind = LabelKind::Hizb);
            (l.surah.on_right, l.division.on_right) = (true, false);
        }
        let mut p = mushaf(5);
        p.dress(&Arc::new(Ornaments::new(raw)), &labelled(PAGE_FRAME, LABELS_ALL)).unwrap();
        let hizb = found(&p, PageLabelKind::Hizb);
        assert_eq!((hizb.number, hizb.side), (5, LabelSide::Left));
        assert_eq!(found(&p, PageLabelKind::SurahName).side, LabelSide::Right);
    }

    #[test]
    fn every_ayah_is_in_the_hizb_that_began_last() {
        assert_eq!(hizb_of(1, 1), 1);
        assert_eq!(hizb_of(2, 74), 1);
        assert_eq!(hizb_of(2, 75), 2);
        assert_eq!(hizb_of(2, 142), 3);
        assert_eq!(hizb_of(86, 17), 59);
        assert_eq!(hizb_of(87, 1), 60);
        assert_eq!(hizb_of(114, 6), 60);
        assert!(HIZB_STARTS.windows(2).all(|p| p[0] < p[1]), "the table is in reading order");
    }

    #[test]
    fn the_first_of_two_equals_is_named() {
        assert_eq!(most([3, 5, 5, 3].into_iter()), Some(3));
        assert_eq!(most([3, 5, 5].into_iter()), Some(5));
        assert_eq!(most(std::iter::empty::<u8>()), None);
    }

    #[test]
    fn the_digits_of_a_number_stand_on_one_baseline_whatever_their_boxes() {
        // where the glyphs of page number 10 land, top of each box down the page
        let tops = |zero: f32| {
            let mut set = ornament_set();
            let lettering = &mut set.ornaments[LETTERING as usize].extra;
            let qvp_format::ornaments::Extra::Lettering(l) = lettering else { panic!() };
            for d in l.labels.iter_mut().filter(|d| d.kind == LabelKind::Digit && d.number == 0) {
                d.baseline = zero;
            }
            let mut p = Page::from_data(mushaf_page(10, 0)).unwrap();
            p.dress(&Arc::new(set.into()), &labelled(NONE, LABELS_PAGE_NUMBER)).unwrap();
            p.layout(&screen(390.0, 844.0));
            let unit = p.dress_of().unwrap().draws.iter().map(|d| d.transform[3]).fold(0.0f32, f32::max);
            (p.dress_of().unwrap().draws.iter().map(|d| d.transform[5]).collect::<Vec<_>>(), unit)
        };
        let ((level, unit), (raised, _)) = (tops(8.0), tops(4.0));
        let moved: Vec<f32> = level.iter().zip(&raised).map(|(a, b)| b - a).filter(|d| d.abs() > 1e-3).collect();
        // the zero's baseline is 4 units higher in its box, so its box stands 4 units lower
        assert!(!moved.is_empty() && moved.iter().all(|&d| d > 0.0 && unit > 0.0), "{moved:?}");
    }

    #[test]
    fn labels_in_a_line_are_read_from_right_to_left() {
        let set = |number: u32, width: f32| Set {
            kind: PageLabelKind::SurahName,
            number,
            x: 9.0,
            width,
            ink: [0.0, width],
            up: 1.0,
            down: 1.0,
            glyphs: vec![],
        };
        let mut line = Line::default();
        line.push(5.0, set(112, 30.0));
        line.push(5.0, set(113, 20.0));
        line.push(5.0, set(114, 10.0));
        assert_eq!(line.width, 70.0);
        assert_eq!(
            line.sets.iter().map(|s| (s.number, s.x)).collect::<Vec<_>>(),
            [(112, 40.0), (113, 15.0), (114, 0.0)]
        );
    }
}
