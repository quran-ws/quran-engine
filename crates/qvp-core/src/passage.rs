//! Passages: a contiguous range of complete ayahs, laid out on rows of a given width from the
//! outlines of their pages.
//!
//! A passage shows ayahs away from their page: a card, a tooltip, a list row. The words keep
//! their original outlines, dots and reading signs; the layout only moves them onto rows. Each
//! word carries the signs that go with it: an ayah medallion and a sajdah sign go with the word
//! that closes their ayah, and a division mark goes with the word that it opens. A sajdah line
//! goes with the words under it, and it is stretched over each row that holds them. Pages 1 and 2
//! print their words smaller than the other pages; a passage draws every word at the size of its
//! first word.
//!
//! A passage can wear the ayah medallion of another mushaf, as a page does ([`Passage::dress`]).
//! Each design goes on its printed ring by the page's own rule, and the layout makes room for
//! it.
//!
//! This is the reference for `web/lite-passage.mjs`. The two measure ink the same way: in bands
//! of one fixed height, so that one row can hold words from two pages, and in `f64`, so that the
//! two agree to the last digit on the same page data.

use crate::dress::{self, Builder, DressSpec, OrnamentDraw, Palette};
use crate::ornaments::{Ornaments, Outline};
use crate::reflow::Placement;
use crate::reflow::ROW_AIR;
use crate::{defaults, Geometry, Page, NONE};
use qvp_format::ornaments::{GradientStop, Ornament, OrnamentKind};
use qvp_format::{DecoKind, DecoRec, IBox, Mark, PathKind, NONE_U16, OP_CLOSE, OP_CUBIC, OP_LINE, OP_MOVE, OP_QUAD};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

// ───────────────────────────── constants ─────────────────────────────

/// The height of a measuring band, in page units. Every page uses the same height, so the bands
/// of words from two pages line up on one row.
const BAND: f64 = 0.375;
/// The most straight pieces one segment of an outline is walked as.
const SEGMENT_STEPS: f64 = 512.0;
/// The measuring budget of one page: sample points, and bands over all of its traces. The
/// largest page of the mushaf needs under 447,000 points and 13,000 bands. The budget keeps a
/// malformed page from turning bounded input into unbounded work.
const MAX_POINTS: i64 = 2_000_000;
const MAX_BANDS: i64 = 32_768;
/// The most words a passage holds.
const MAX_WORDS: usize = 4096;
/// The highest surah number, and the most ayahs a surah has.
const MAX_SURAH: u16 = 114;
const MAX_AYAH: u16 = 286;
/// How far above a sajdah line, in page units, the top of a word it marks may reach.
const SAJDAH_LINE_REACH: f64 = 2.0;
/// How far a row may overrun its width before it counts as too wide, in page units.
const OVERRUN: f64 = 0.001;
/// How many times a cut row too narrow for its word and the reserve may shrink the passage.
const MAX_CUT_PASSES: usize = 8;
/// How far apart, as a ratio, the printed line spacings of two pages may be when the pages print
/// their words at one size. The spacing measured on the pages of one size differs by up to 8%,
/// and pages 1 and 2 print their words about 20% smaller than the other pages.
const SAME_PRINT_SIZE: f64 = 1.15;
/// The widest layout, the largest scale and the largest line spacing a passage accepts.
const MAX_WIDTH: f32 = 32_768.0;
const MAX_SCALE: f32 = 32.0;
const MAX_LINE_SPACING: f32 = 4.0;

// ───────────────────────────── types ─────────────────────────────

/// One band of a silhouette: its index from the baseline, and the leftmost and rightmost ink.
type Band = (i32, f64, f64);
/// A rectangle as `[x0, y0, x1, y1]`.
type Rect = [f64; 4];

/// Why a passage cannot be loaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassageError {
    /// The surah is not 1–114, or the ayahs are not a range within 1–286.
    Range,
    /// Two of the pages have the same page number.
    RepeatedPage,
    /// An ayah of the range is not on the pages, or not all of it is.
    IncompleteAyah {
        /// The surah of the ayah.
        surah: u16,
        /// The ayah.
        ayah: u16,
    },
    /// The range has more than 4,096 words.
    TooManyWords,
    /// A page needs more measuring than its budget allows.
    MeasureLimit,
    /// A page has a sign or a sajdah line that no word goes with.
    UnattachedSign,
    /// The surah has no basmalah of its own (1, whose basmalah is its first ayah, and 9), or
    /// none of the pages prints it.
    NoBasmalah {
        /// The surah asked for.
        surah: u16,
    },
    /// None of the pages prints the medallion of the ayah, or no word of the ayah is on its
    /// page.
    NoAyahMark {
        /// The surah asked for.
        surah: u16,
        /// The ayah asked for.
        ayah: u16,
    },
}

impl std::fmt::Display for PassageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Range => write!(f, "invalid passage ayah range"),
            Self::RepeatedPage => write!(f, "repeated QVP page"),
            Self::IncompleteAyah { surah, ayah } => write!(f, "incomplete passage ayah {surah}:{ayah}"),
            Self::TooManyWords => write!(f, "a passage may contain at most {MAX_WORDS} words"),
            Self::MeasureLimit => write!(f, "QVP passage measurement limit exceeded"),
            Self::UnattachedSign => write!(f, "a passage sign has no word"),
            Self::NoBasmalah { surah } => write!(f, "no basmalah of surah {surah} on the pages"),
            Self::NoAyahMark { surah, ayah } => write!(f, "no medallion of ayah {surah}:{ayah} on the pages"),
        }
    }
}

impl std::error::Error for PassageError {}

/// Where the rows of a passage start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Align {
    /// At the right edge, as Arabic text starts.
    #[default]
    Right = 0,
    /// In the middle of the width.
    Center = 1,
    /// Across the width: every row but the last opens its word gaps, in equal shares, until it
    /// reaches both edges, never past [`PassageSpec::max_stretch`]. What is still left over is
    /// split between the two sides, so the last row, a one-word row and a capped row are
    /// centred.
    Justified = 2,
}

/// What a layout of a passage asks for. Lengths are layout pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassageSpec {
    /// The width of the rows. Zero or less puts the whole passage on one row, as wide as it is.
    pub width: f32,
    /// Layout pixels per page unit. It shrinks only when one word and its signs are wider than
    /// the rows.
    pub scale: f32,
    /// The distance between the baselines of two rows, as a multiple of the printed one. At
    /// least 1: a row moves further down when its ink needs the room.
    pub line_spacing: f32,
    /// The empty margin on every side.
    pub padding: f32,
    /// Where each row starts.
    pub align: Align,
    /// The most rows to show. Zero shows every row.
    pub max_rows: u32,
    /// After a cut, place the medallion of the passage's last ayah after the ellipsis, so that
    /// the reader still sees which ayah it is.
    pub keep_ayah_mark: bool,
    /// Lay the words out with no ayah medallions: a word that closes an ayah takes no room
    /// for its medallion, and no medallion is drawn. A division mark and a sajdah sign stay
    /// with their words. [`Passage::load_ayah_mark`] gives the medallion of an ayah alone, for
    /// a host that shows it apart from the words. With this set, `keep_ayah_mark` has no
    /// medallion to keep.
    pub omit_ayah_marks: bool,
    /// The width that the host needs for its ellipsis after a cut.
    pub ellipsis_width: f32,
    /// How far a justified row's gaps may open, as a multiple of the passage's usual air
    /// between two words. Zero or less lifts the cap.
    pub max_stretch: f32,
}

impl Default for PassageSpec {
    fn default() -> Self {
        Self {
            width: 0.0,
            scale: 1.0,
            line_spacing: 1.0,
            padding: 2.0,
            align: Align::Right,
            max_rows: 0,
            keep_ayah_mark: false,
            omit_ayah_marks: false,
            ellipsis_width: 0.0,
            max_stretch: defaults::REFLOW_MAX_STRETCH,
        }
    }
}

/// One row of a laid-out passage, in layout pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassageRow {
    /// The box of the row's ink.
    pub x0: f32,
    /// The top of the row's ink.
    pub y0: f32,
    /// The right edge of the row's ink.
    pub x1: f32,
    /// The bottom of the row's ink.
    pub y1: f32,
    /// The height the row's words sit on.
    pub baseline: f32,
}

/// One word of a laid-out passage, with the signs that go with it, in layout pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassageWord {
    /// The surah of the word.
    pub surah: u16,
    /// The ayah of the word.
    pub ayah: u16,
    /// The word's number in its ayah, from 1.
    pub word: u16,
    /// The page the word is printed on.
    pub page: u16,
    /// The row the word is on, from 0.
    pub row: u32,
    /// The left edge of the word and its signs.
    pub x0: f32,
    /// The top of the word and its signs.
    pub y0: f32,
    /// The right edge of the word and its signs.
    pub x1: f32,
    /// The bottom of the word and its signs.
    pub y1: f32,
    /// The left edge of the word alone, without its signs. An underline under the word that
    /// closes an ayah reads this box, which does not hold the ayah medallion.
    pub word_x0: f32,
    /// The top of the word alone.
    pub word_y0: f32,
    /// The right edge of the word alone.
    pub word_x1: f32,
    /// The bottom of the word alone.
    pub word_y1: f32,
}

/// The bounds of one ayah that a layout shows, in layout pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassageAyah {
    /// The surah of the ayah.
    pub surah: u16,
    /// The ayah.
    pub ayah: u16,
    /// The left edge of the ayah's shown words.
    pub x0: f32,
    /// The top of the ayah's shown words.
    pub y0: f32,
    /// The right edge of the ayah's shown words.
    pub x1: f32,
    /// The bottom of the ayah's shown words.
    pub y1: f32,
}

/// One path that a layout draws: its page, its index on that page, and its placement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassageDraw {
    /// The page number. Draw the path with that page's geometry.
    pub page: u16,
    /// The path's index on its page.
    pub path: u32,
    /// The index of the path's placement in [`PassageLayout::placements`].
    pub placement: u32,
}

/// A laid-out passage. Lengths are layout pixels; a placement maps page units to layout pixels
/// together with `scale`: a point `(x, y)` of a path draws at
/// `scale · (kx · x + dx), scale · (ky · y + dy)`.
#[derive(Clone, Debug, PartialEq)]
pub struct PassageLayout {
    /// The width of the layout: the asked width, or the width of the one row.
    pub width: f32,
    /// The height of the layout, padding included.
    pub height: f32,
    /// Layout pixels per page unit: the asked scale, or less when a word did not fit.
    pub scale: f32,
    /// The distance between the baselines of two rows, in page units, before any row moves
    /// down for its ink.
    pub line_spacing: f32,
    /// The rows, top to bottom.
    pub rows: Vec<PassageRow>,
    /// The words shown, in reading order.
    pub words: Vec<PassageWord>,
    /// The ayahs with at least one word shown, in reading order.
    pub ayahs: Vec<PassageAyah>,
    /// Every path to draw, in drawing order.
    pub draws: Vec<PassageDraw>,
    /// What [`PassageDraw::placement`] indexes.
    pub placements: Vec<Placement>,
    /// The layout shows fewer words than the passage has.
    pub is_truncated: bool,
    /// Where the host draws its ellipsis after a cut, as `[x0, y0, x1, y1]`: from the top of
    /// the last row's ink down to its baseline.
    pub ellipsis: Option<[f32; 4]>,
}

/// The medallions a dressed passage's last layout draws ([`Passage::dress`]), as a page's own
/// display list is ([`crate::Dress`]), in the page units of each medallion's page. Paint them
/// behind the ink. Only the printed ring gives way to a design; the numeral is the print's own ink
/// and stays in the draw list, on top.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PassageDress {
    /// Everything to paint, in drawing order. Each one's `placement` indexes
    /// [`PassageLayout::placements`]: draw it as a path of the layout is drawn.
    /// [`Passage::dress_outline`] answers the path it names.
    pub draws: Vec<OrnamentDraw>,
    /// The colours of the gradients that `draws` name.
    pub stops: Vec<GradientStop>,
    /// The ornament the medallions are drawn in: an index into the set's ornaments.
    pub ayah_mark: u32,
    /// How many medallions the layout draws.
    pub n_ayah_marks: u32,
}

impl PassageDress {
    /// Add one medallion's draws under a placement.
    fn put(&mut self, design: &[OrnamentDraw], placement: u32) {
        self.draws.extend(design.iter().map(|d| OrnamentDraw { placement, ..*d }));
        self.n_ayah_marks += 1;
    }
}

/// A contiguous range of complete ayahs, ready to lay out at any width, or a surah's basmalah. It
/// copies what it needs from its pages, so the pages can be freed after it is loaded.
pub struct Passage {
    /// The words with every sign that goes with them.
    shapes: Shapes,
    /// The words with no ayah medallions, made at the first layout that asks for them.
    unmarked: Option<Shapes>,
    /// The sajdah lines of every page given, with the page number.
    strokes: Vec<(u16, Stroke)>,
    ayahs: Vec<(u16, u16, String)>,
    line_spacing: f64,
    layout: Option<PassageLayout>,
    /// The words in the medallion design that [`Passage::dress`] took.
    dressing: Option<Dressing>,
    /// The medallions of the last layout, when the passage is dressed.
    dress: Option<PassageDress>,
}

/// A dressed passage's words: each printed ring has given way to the design.
struct Dressing {
    /// The set the design comes from: its outlines are drawn from it.
    ornaments: Arc<Ornaments>,
    /// The ornament the medallions are drawn in.
    ayah_mark: u32,
    /// The colours of the design's gradients, the same for every medallion.
    stops: Vec<GradientStop>,
    shapes: Shapes,
    /// The same words with no ayah medallions. A medallion standing alone stays dressed.
    unmarked: Shapes,
}

/// A printed medallion's ring, which a dress replaces with a design.
#[derive(Clone, Debug)]
struct Ring {
    /// The ring's centre and radius in the page units of its page, never resized: the design is
    /// drawn in the page's units, under the placement of its word.
    cx: f32,
    cy: f32,
    r: f32,
    /// Where the design's slot goes: [`Page::numeral_centre`].
    at: (f32, f32),
    /// The ring's paths: the paths a dress hides.
    paths: Vec<u32>,
    /// The box and bands of the medallion's other paths, the numeral, in the units of its atom.
    /// `None` when the medallion is only its ring.
    rest: Option<(Rect, Vec<Band>)>,
}

/// A design placed on one ring: what it draws, in the page units of the ring's page, and the box
/// and bands of what it can draw in the units of its atom. Each draw's placement is [`NONE`] until
/// a layout puts it under one.
struct Design {
    draws: Arc<[OrnamentDraw]>,
    rect: Rect,
    bands: Vec<Band>,
}

/// The words of a passage as a layout measures them.
struct Shapes {
    atoms: Vec<PassageAtom>,
    /// The gap before each word, page units. The first is zero.
    gaps: Vec<f64>,
    /// Whether the gap before each word may open when a row is justified. Two words the print
    /// draws as one piece of calligraphy keep their printed distance, and the first word has no
    /// gap.
    open: Vec<bool>,
}

impl Shapes {
    fn new(atoms: Vec<PassageAtom>) -> Shapes {
        let (gaps, open) = spacing(&atoms);
        Shapes { atoms, gaps, open }
    }

    /// The same words with no ayah medallions. A word with no medallion keeps its shape, and
    /// the gaps are measured again on the new shapes.
    fn without_ayah_marks(&self) -> Shapes {
        Shapes::new(
            self.atoms
                .iter()
                .map(|a| PassageAtom {
                    page: a.page,
                    size: a.size,
                    atom: a.atom.without_ayah_marks().unwrap_or_else(|| a.atom.clone()),
                })
                .collect(),
        )
    }
}

/// The word an atom names when it is a decoration standing alone, such as a basmalah.
const NO_WORD: u32 = u32::MAX;

/// A word of one page, measured for passages, with the signs that go with it; or a decoration
/// that stands alone, which is no word at all ([`NO_WORD`]).
#[derive(Clone, Debug)]
struct Atom {
    word: u32,
    line: u16,
    surah: u16,
    ayah: u16,
    number: u16,
    /// The word's own paths, then the paths of its signs.
    paths: Vec<u32>,
    signs: Vec<Sign>,
    /// The word with its signs.
    rect: Rect,
    /// The word alone.
    word_rect: Rect,
    /// The word with its signs, band by band.
    bands: Vec<Band>,
    /// The word alone, band by band.
    word_bands: Vec<Band>,
    baseline: f64,
    /// The page's printed line spacing and its usual gap between words.
    pitch: f64,
    gap: f64,
    /// The printed ring of an atom that is a medallion standing alone ([`Passage::load_ayah_mark`]).
    ring: Option<Ring>,
    /// The design on that ring, in a dressed passage.
    design: Option<Arc<[OrnamentDraw]>>,
}

/// A sign that goes with a word: an ayah medallion, a division mark or a sajdah sign.
#[derive(Clone, Debug)]
struct Sign {
    kind: DecoKind,
    paths: Vec<u32>,
    rect: Rect,
    /// The move from where the sign is printed to where `rect` and `bands` have it: none, but
    /// for a sign printed on the line after its word.
    shift: (f64, f64),
    bands: Vec<Band>,
    /// The printed ring of an ayah medallion that a dress can replace.
    ring: Option<Ring>,
    /// The design on that ring, in a dressed passage.
    design: Option<Arc<[OrnamentDraw]>>,
}

/// A sajdah line, and the words it is over.
#[derive(Clone, Debug)]
struct Stroke {
    path: u32,
    words: Vec<u32>,
    rect: Rect,
    /// The word at the left end and at the right end that has ink standing in the stroke's
    /// way, with where the print ends the stroke, measured from that word's box. That end
    /// keeps its printed place; the other covers its word.
    ends: [Option<(u32, f64)>; 2],
}

/// A word of a passage: the page it is from, its measurements, and how much they are resized
/// from the page's units, so that the word has the size of the passage's first word.
#[derive(Clone, Debug)]
struct PassageAtom {
    page: u16,
    atom: Atom,
    size: f64,
}

/// What a page knows about passages, measured once.
pub(crate) struct Prepared {
    atoms: Vec<Atom>,
    strokes: Vec<Stroke>,
}

/// The measuring budget left on one page.
struct Budget {
    points: i64,
    bands: i64,
}

// ───────────────────────────── passage ─────────────────────────────

impl Passage {
    /// Load the ayahs `from` to `to` of `surah` from the pages that print them, in any order.
    ///
    /// A page that holds none of the range is allowed: its sajdah lines are ignored. Missing or
    /// incomplete ayahs fail, rather than show part of an ayah.
    pub fn load(pages: &[&Page], surah: u16, from: u16, to: u16) -> Result<Passage, PassageError> {
        if !(1..=MAX_SURAH).contains(&surah) || from < 1 || to < from || to > MAX_AYAH {
            return Err(PassageError::Range);
        }
        distinct_pages(pages)?;
        let prepared: Vec<&Prepared> = pages.iter().map(|p| p.passage_prepared()).collect::<Result<_, _>>()?;

        let mut atoms: Vec<PassageAtom> = Vec::new();
        let mut ayahs = Vec::new();
        for ayah in from..=to {
            let incomplete = PassageError::IncompleteAyah { surah, ayah };
            let mut words: Vec<(usize, u32)> = Vec::new();
            let mut fragments = Vec::new();
            for (pi, page) in pages.iter().enumerate() {
                let data = page.data();
                for (wi, w) in data.words.iter().enumerate() {
                    if w.surah == surah && w.ayah == ayah {
                        words.push((pi, wi as u32));
                    }
                }
                fragments.extend(data.ayahs.iter().filter(|a| a.surah == surah && a.ayah == ayah).copied());
            }
            words.sort_by_key(|&(pi, wi)| pages[pi].data().words[wi as usize].word);
            fragments.sort_by_key(|a| a.fragment);
            let complete = !words.is_empty()
                && !fragments.is_empty()
                && fragments.len() == fragments[0].fragments as usize
                && fragments
                    .iter()
                    .enumerate()
                    .all(|(i, a)| a.fragment as usize == i + 1 && a.fragments as usize == fragments.len())
                && words.len() == fragments.iter().map(|a| a.n_words as usize).sum::<usize>()
                && words
                    .iter()
                    .enumerate()
                    .all(|(i, &(pi, wi))| pages[pi].data().words[wi as usize].word as usize == i + 1);
            if !complete {
                return Err(incomplete);
            }
            if atoms.len() + words.len() > MAX_WORDS {
                return Err(PassageError::TooManyWords);
            }
            let mut text = Vec::with_capacity(words.len());
            for &(pi, wi) in &words {
                atoms.push(PassageAtom {
                    page: pages[pi].page_number(),
                    atom: prepared[pi].atoms[wi as usize].clone(),
                    size: 1.0,
                });
                text.push(pages[pi].word_text_standard(wi));
            }
            ayahs.push((surah, ayah, text.join(" ")));
        }

        // Pages 1 and 2 print their words smaller than the other pages. A word of a page that
        // prints at another size than the passage's first word is resized to that word's size,
        // so that every word of the passage is drawn at one size, and the passage's line spacing
        // is the line spacing of that size.
        let line_spacing = print_sizes(&mut atoms);
        let strokes = pages
            .iter()
            .zip(&prepared)
            .flat_map(|(p, prep)| prep.strokes.iter().map(|s| (p.page_number(), s.clone())))
            .collect();
        Ok(Passage {
            shapes: Shapes::new(atoms),
            unmarked: None,
            strokes,
            ayahs,
            line_spacing,
            layout: None,
            dressing: None,
            dress: None,
        })
    }

    /// Load the basmalah printed above `surah`, from whichever of the pages prints it.
    ///
    /// It lays out like any passage, as one piece on one row, and has no ayahs and no words. Its
    /// line spacing is its page's, so a host sizes it by the printed line as it does an ayah.
    /// Surah 1 has no basmalah of its own, since its basmalah is its first ayah, and surah 9 has
    /// none.
    pub fn load_basmalah(pages: &[&Page], surah: u16) -> Result<Passage, PassageError> {
        if !(1..=MAX_SURAH).contains(&surah) {
            return Err(PassageError::Range);
        }
        distinct_pages(pages)?;
        let missing = PassageError::NoBasmalah { surah };
        if surah == 1 || surah == 9 {
            return Err(missing);
        }
        let (page, deco) = pages
            .iter()
            .find_map(|p| {
                p.data().decorations.iter().find(|d| d.kind == DecoKind::Basmalah && d.surah == surah).map(|d| (*p, *d))
            })
            .ok_or(missing)?;
        let data = page.data();
        let q = page.quant();
        let paths: Vec<u32> = (deco.first_path..deco.first_path + deco.n_paths as u32).collect();
        let rect = bounds(paths.iter().map(|&pi| {
            let b = &data.paths[pi as usize].bbox;
            [b.x0 as f32 / q, b.y0 as f32 / q, b.x1 as f32 / q, b.y1 as f32 / q].map(f64::from)
        }))
        .ok_or(missing)?;
        // A basmalah line holds no words, so it sits where the page's text lines put theirs:
        // the same distance below the line's centre.
        let lines = data.lines.len();
        let drop = median(
            (0..lines)
                .filter(|&li| data.lines[li].n_words > 0)
                .map(|li| (page.line_baseline(li) - page.line_center(li)) as f64)
                .collect(),
            0.0,
        );
        let centre = if (deco.line as usize) < lines {
            page.line_center(deco.line as usize) as f64
        } else {
            (rect[1] + rect[3]) / 2.0
        };
        let baseline = centre + drop;
        let mut budget = Budget { points: MAX_POINTS, bands: MAX_BANDS };
        let bands = trace(page.geometry(), paths.iter().copied(), baseline, &mut budget)?;
        let pitch = page.line_spacing() as f64;
        let atom = Atom {
            word: NO_WORD,
            line: deco.line,
            surah,
            ayah: 0,
            number: 0,
            paths,
            signs: Vec::new(),
            rect,
            word_rect: rect,
            bands: bands.clone(),
            word_bands: bands,
            baseline,
            pitch,
            // It stands alone, so no gap is ever measured against it.
            gap: pitch / 4.0,
            ring: None,
            design: None,
        };
        Ok(Passage::alone(page, atom))
    }

    /// Load the medallion that closes ayah `ayah` of `surah`, from whichever of the pages prints
    /// it.
    ///
    /// It lays out like any passage, as one piece on one row, and has no ayahs and no words. It
    /// sits on the baseline of the line that its ayah ends on, as it does after the words, and
    /// its line spacing is its page's. So at the scale of the ayah's own layout it has the size
    /// it has after the ayah's last word. A host that lays the ayah out with
    /// [`PassageSpec::omit_ayah_marks`] shows the medallion apart with this. It is the
    /// medallion the page prints, or the design of another mushaf when the passage is dressed
    /// ([`Passage::dress`]).
    pub fn load_ayah_mark(pages: &[&Page], surah: u16, ayah: u16) -> Result<Passage, PassageError> {
        if !(1..=MAX_SURAH).contains(&surah) || !(1..=MAX_AYAH).contains(&ayah) {
            return Err(PassageError::Range);
        }
        distinct_pages(pages)?;
        let missing = PassageError::NoAyahMark { surah, ayah };
        let (page, index, deco) = pages
            .iter()
            .find_map(|p| {
                let found =
                    |d: &&qvp_format::DecoRec| d.kind == DecoKind::AyahMark && d.surah == surah && d.ayah == ayah;
                p.data().decorations.iter().enumerate().find(|(_, d)| found(d)).map(|(i, d)| (*p, i as u32, *d))
            })
            .ok_or(missing)?;
        let data = page.data();
        let q = page.quant();
        // The paths a passage draws for the medallion after the words: a sajdah line in the
        // decoration goes with the words under it, not with the medallion.
        let paths: Vec<u32> = (deco.first_path..deco.first_path + deco.n_paths as u32)
            .filter(|&pi| data.paths[pi as usize].mark != Mark::SajdahLine)
            .collect();
        let rect = bounds(paths.iter().map(|&pi| {
            let b = &data.paths[pi as usize].bbox;
            [b.x0 as f32 / q, b.y0 as f32 / q, b.x1 as f32 / q, b.y1 as f32 / q].map(f64::from)
        }))
        .ok_or(missing)?;
        // The baseline that the passage measures the medallion against: the line of the last
        // word of its ayah, the word it goes with.
        let owner = data.words.iter().rposition(|w| w.surah == surah && w.ayah == ayah).ok_or(missing)?;
        let line = data.words[owner].line_index;
        // A medallion printed at the start of the next line is measured against that line.
        let wrapped = page.wrapped_marks(owner as u32, &[index], 0.0);
        let baseline = page.line_baseline(line as usize) as f64 - wrapped.map_or(0.0, |w| f64::from(w.dy));
        let mut budget = Budget { points: MAX_POINTS, bands: MAX_BANDS };
        let bands = trace(page.geometry(), paths.iter().copied(), baseline, &mut budget)?;
        let ring = ring(page, &deco, &paths, baseline, &mut budget)?;
        let pitch = page.line_spacing() as f64;
        let atom = Atom {
            word: NO_WORD,
            line,
            surah,
            ayah,
            number: 0,
            paths,
            signs: Vec::new(),
            rect,
            word_rect: rect,
            bands: bands.clone(),
            word_bands: bands,
            baseline,
            pitch,
            // It stands alone, so no gap is ever measured against it.
            gap: pitch / 4.0,
            ring,
            design: None,
        };
        Ok(Passage::alone(page, atom))
    }

    /// A passage of one decoration standing alone on `page`.
    fn alone(page: &Page, atom: Atom) -> Passage {
        let line_spacing = atom.pitch;
        Passage {
            shapes: Shapes::new(vec![PassageAtom { page: page.page_number(), atom, size: 1.0 }]),
            unmarked: None,
            strokes: Vec::new(),
            ayahs: Vec::new(),
            line_spacing,
            layout: None,
            dressing: None,
            dress: None,
        }
    }

    /// Get the ayahs of the passage in reading order, with the page's own word texts.
    pub fn ayahs(&self) -> impl Iterator<Item = (u16, u16, &str)> {
        self.ayahs.iter().map(|(s, a, t)| (*s, *a, t.as_str()))
    }

    /// Get how many words the passage has. A basmalah has none.
    pub fn word_count(&self) -> usize {
        self.shapes.atoms.iter().filter(|a| a.atom.word != NO_WORD).count()
    }

    /// Get the printed line spacing of the passage, in page units: the median over the words
    /// printed at the size of its first word. The passage draws all its words at that size. A
    /// host that sizes a passage by its printed line divides by it to get a scale.
    pub fn line_spacing(&self) -> f32 {
        self.line_spacing as f32
    }

    /// Get the last layout, if there is one.
    pub fn current_layout(&self) -> Option<&PassageLayout> {
        self.layout.as_ref()
    }

    /// Lay the passage out and keep the layout. `None` when the spec is out of range.
    pub fn layout(&mut self, spec: &PassageSpec) -> Option<&PassageLayout> {
        if spec.omit_ayah_marks && self.dressing.is_none() && self.unmarked.is_none() {
            self.unmarked = Some(self.shapes.without_ayah_marks());
        }
        let shapes = match (&self.dressing, &self.unmarked) {
            (Some(d), _) if spec.omit_ayah_marks => &d.unmarked,
            (Some(d), _) => &d.shapes,
            (None, Some(unmarked)) if spec.omit_ayah_marks => unmarked,
            (None, _) => &self.shapes,
        };
        let (layout, mut dress) = self.compute(spec, shapes)?;
        self.dress = self.dressing.as_ref().map(|d| {
            dress.ayah_mark = d.ayah_mark;
            dress.stops.clone_from(&d.stops);
            dress
        });
        self.layout = Some(layout);
        self.layout.as_ref()
    }

    /// Put the ayah medallion of another mushaf on the passage, as [`Page::dress`] puts it on a
    /// page. Only the medallion of `spec` is used: its `ayah_mark`, its `ayah_mark_scale`, the
    /// [`dress::LINE_ART_AYAH_MARK`] bit of its `line_art`, its `dark` and its `colors`. The rest
    /// is ignored, so the spec a page takes works here. A passage has no ink of its own, so its
    /// line art keeps the pen colour of the design, where a page's takes the ink of its text.
    ///
    /// Each design goes on its printed ring as on the page: as tall as the ring times the size,
    /// with its slot centre on the ring's centre. The printed ring leaves the draw list and the
    /// numeral stays. The layout measures the room every outline of the design can take, in
    /// colour or as line art, so a row breaks in the same place either way. The medallion after a
    /// cut and a medallion standing alone ([`Passage::load_ayah_mark`]) are dressed too.
    ///
    /// Returns false, and leaves the passage undressed, when `ayah_mark` is [`NONE`], out of
    /// range or of another kind, or a design needs more measuring than the budget allows. The
    /// last layout is dropped when the dress changes: lay the passage out again.
    pub fn dress(&mut self, ornaments: &Arc<Ornaments>, spec: &DressSpec) -> bool {
        let was_dressed = self.dressing.take().is_some();
        self.dressing = self.dressing_for(ornaments, spec);
        if self.dressing.is_some() || was_dressed {
            self.layout = None;
            self.dress = None;
        }
        self.dressing.is_some()
    }

    /// Take the dress off: the printed medallions come back. The last layout is dropped when
    /// the passage was dressed: lay it out again.
    pub fn undress(&mut self) {
        if self.dressing.take().is_some() {
            self.layout = None;
            self.dress = None;
        }
    }

    /// Get the medallions the last layout draws, when the passage is dressed. `None` when it is
    /// not dressed or has no layout.
    pub fn dress_of(&self) -> Option<&PassageDress> {
        self.dress.as_ref()
    }

    /// Get the path of an outline that a draw of the passage's dress names. `None` for any other
    /// number. One set never gives a number to another outline, on a page or in a passage.
    pub fn dress_outline(&self, outline: u32) -> Option<&Outline> {
        self.dressing.as_ref()?.ornaments.outline(&[], outline)
    }

    /// The words of the passage in the design `spec` names. `None` when the spec names no
    /// medallion, or a design needs more measuring than the budget allows.
    fn dressing_for(&self, ornaments: &Arc<Ornaments>, spec: &DressSpec) -> Option<Dressing> {
        let index = spec.ayah_mark;
        let o = ornaments.set().ornaments.get(index as usize).filter(|o| o.kind == OrnamentKind::AyahMark)?;
        let pal = dress::palette(o, index, spec, None);
        let mut atoms = Vec::with_capacity(self.shapes.atoms.len());
        for a in &self.shapes.atoms {
            let mut place = |ring: &Ring, baseline: f64| design(ornaments, o, &pal, spec, ring, a.size, baseline);
            let atom = a.atom.dressed(&mut place).ok()?.unwrap_or_else(|| a.atom.clone());
            atoms.push(PassageAtom { page: a.page, atom, size: a.size });
        }
        let shapes = Shapes::new(atoms);
        let unmarked = shapes.without_ayah_marks();
        let mut b = Builder::new(ornaments, spec.line_art);
        b.place(o, &pal, &dress::Tf::IDENTITY, NONE);
        Some(Dressing { ornaments: ornaments.clone(), ayah_mark: index, stops: b.stops, shapes, unmarked })
    }

    /// The draw list of the last layout as its pages style it now. A path that its page draws
    /// as its pieces, a cut path whose pieces differ in colour ([`Page::attach_letters`]), is
    /// listed as those pieces, in its place and under its placement, as the page's own draw
    /// list lists them. Every other draw is listed as the layout has it, and so is every draw
    /// whose page is not in `pages`. Empty with no layout.
    ///
    /// Draw each path in its page's colour ([`Page::colors`]) to show the passage as its pages
    /// show it, a letter coloured on its own included. Pass the pages the passage was loaded
    /// from: a draw names a path by its index on its page. The list holds each page's rules as
    /// of its last refresh ([`Page::refresh_display`]), and changes when a page's
    /// [`Page::draw_revision`] does.
    pub fn styled_draw_list(&self, pages: &[&Page]) -> Vec<PassageDraw> {
        let Some(layout) = &self.layout else { return Vec::new() };
        let mut out = Vec::with_capacity(layout.draws.len());
        for d in &layout.draws {
            let pieces = pages.iter().find(|p| p.page_number() == d.page).and_then(|p| p.drawn_pieces(d.path));
            match pieces {
                Some(pieces) => {
                    out.extend(pieces.map(|path| PassageDraw { page: d.page, path, placement: d.placement }))
                }
                None => out.push(*d),
            }
        }
        out
    }

    fn compute(&self, spec: &PassageSpec, shapes: &Shapes) -> Option<(PassageLayout, PassageDress)> {
        let valid = spec.width.is_finite()
            && spec.width <= MAX_WIDTH
            && spec.scale.is_finite()
            && spec.scale > 0.0
            && spec.scale <= MAX_SCALE
            && spec.padding.is_finite()
            && spec.padding >= 0.0
            && (spec.width <= 0.0 || 2.0 * spec.padding < spec.width)
            && spec.line_spacing.is_finite()
            && (1.0..=MAX_LINE_SPACING).contains(&spec.line_spacing)
            && spec.ellipsis_width.is_finite()
            && spec.ellipsis_width >= 0.0
            && (spec.width <= 0.0 || spec.max_rows == 0 || spec.ellipsis_width < spec.width - 2.0 * spec.padding)
            && spec.max_stretch.is_finite();
        if !valid || shapes.atoms.is_empty() {
            return None;
        }
        let atoms: Vec<&Atom> = shapes.atoms.iter().map(|a| &a.atom).collect();
        let width_of = |i: usize| atoms[i].rect[2] - atoms[i].rect[0];
        let used = |row: &[usize]| -> f64 {
            row.iter().enumerate().map(|(k, &i)| width_of(i) + if k > 0 { shapes.gaps[i] } else { 0.0 }).sum()
        };
        let padding = spec.padding as f64;
        let one_row = spec.width <= 0.0;
        let max_rows = spec.max_rows as usize;
        let mut scale = spec.scale as f64;
        let all: Vec<usize> = (0..atoms.len()).collect();
        if !one_row {
            // A word and its signs cannot be divided: at an unusually narrow width, everything
            // shrinks so that the widest one fits.
            let widest = (0..atoms.len()).map(width_of).fold(0.0, f64::max);
            if widest > 0.0 {
                scale = scale.min((spec.width as f64 - 2.0 * padding) / widest);
            }
        }
        // The medallion of the last ayah, when a cut keeps it.
        let tail_sign = if spec.keep_ayah_mark {
            let last = atoms.len() - 1;
            atoms[last].signs.iter().find(|s| s.kind == DecoKind::AyahMark).map(|s| (last, s))
        } else {
            None
        };
        // What a cut needs after a row's last word, in page units: a gap and the ellipsis, and
        // when the medallion is kept, another gap and the medallion.
        let reserve_after = |i: usize, ellipsis_width: f64| -> f64 {
            let gap = atoms[i].gap;
            gap + ellipsis_width + tail_sign.map_or(0.0, |(_, s)| gap + s.rect[2] - s.rect[0])
        };

        // Past the row limit the rows are filled in turn, as text is: balanced rows can need one
        // more row than full ones. When even full rows do not fit, the last one is cut early
        // enough for the ellipsis and, when asked, the medallion of the last ayah. A row too
        // narrow for its one word and what follows the cut shrinks everything so that the word
        // has room for its reserve, and the rows are broken again; the next cut can end on a
        // wider word, so this goes round until the cut row fits.
        let mut passes = 0;
        let (row_width, rows, is_truncated, ellipsis_width) = loop {
            let row_width = if one_row { used(&all) } else { (spec.width as f64 - 2.0 * padding) / scale };
            let mut rows = if one_row { vec![all.clone()] } else { break_rows(&atoms, &shapes.gaps, row_width) };
            if max_rows > 0 && rows.len() > max_rows {
                rows = fill_rows(&atoms, &shapes.gaps, row_width);
            }
            let is_truncated = max_rows > 0 && rows.len() > max_rows;
            let ellipsis_width = spec.ellipsis_width as f64 / scale;
            if is_truncated {
                rows.truncate(max_rows);
                let last = rows.last_mut().expect("a cut keeps at least one row");
                let overflows = |row: &[usize]| {
                    let reserve = row.last().map_or(0.0, |&i| reserve_after(i, ellipsis_width));
                    used(row) + reserve > row_width + OVERRUN
                };
                while last.len() > 1 && overflows(last) {
                    last.pop();
                }
                passes += 1;
                if overflows(last) && passes <= MAX_CUT_PASSES {
                    let word = last[0];
                    let need = width_of(word) + reserve_after(word, 0.0);
                    let room = spec.width as f64 - 2.0 * padding - spec.ellipsis_width as f64;
                    scale = scale.min(room / need);
                    continue;
                }
            }
            break (row_width, rows, is_truncated, ellipsis_width);
        };
        let tail = if is_truncated { tail_sign } else { None };
        let reserve = |row: &[usize]| -> f64 { row.last().map_or(0.0, |&i| reserve_after(i, ellipsis_width)) };

        let pitch = self.line_spacing * spec.line_spacing as f64;
        // What a justified gap may open by is measured on the air between words, as the page
        // reader's justified rows are, and never on the distance between their boxes.
        let air = median(atoms.iter().map(|a| a.gap).collect(), 0.0);
        let mut out_rows: Vec<(Rect, f64)> = Vec::with_capacity(rows.len());
        let mut words: Vec<(usize, u32, Rect, Rect)> = Vec::new();
        let mut draws: Vec<(u16, u32, u32)> = Vec::new();
        // Each placement: dx, dy, kx, ky, and its row.
        let mut placements: Vec<(f64, f64, f64, f64, u32)> = Vec::new();
        let mut placed: HashMap<(u16, u32), (u32, f64, f64, Rect)> = HashMap::new();
        // The designs of a dressed passage's medallions, each under its word's placement.
        let mut ornaments = PassageDress::default();
        let mut ellipsis: Option<Rect> = None;
        let (mut last_baseline, mut last_bottom) = (0.0, 0.0);
        for (r, row) in rows.iter().enumerate() {
            let is_last_cut = is_truncated && r == rows.len() - 1;
            let mut row_used = used(row);
            let mut ascent = row.iter().map(|&i| atoms[i].baseline - atoms[i].rect[1]).fold(f64::MIN, f64::max);
            let mut descent = row.iter().map(|&i| atoms[i].rect[3] - atoms[i].baseline).fold(f64::MIN, f64::max);
            if is_last_cut {
                row_used += reserve(row);
                if let Some((owner, sign)) = tail {
                    ascent = ascent.max(atoms[owner].baseline - sign.rect[1]);
                    descent = descent.max(sign.rect[3] - atoms[owner].baseline);
                }
            }
            // Signs and tall marks have the same right to vertical space as the letters.
            let baseline =
                if r == 0 { ascent } else { f64::max(last_baseline + pitch, last_bottom + ascent + ROW_AIR) };
            // A justified row opens its gaps in equal shares until it reaches the width, never
            // past the cap, so a row of a few long words stays short rather than gapped out. The
            // last row is short because the text ran out, or holds the cut, and keeps its gaps.
            let mut share = 0.0;
            if spec.align == Align::Justified && r + 1 < rows.len() {
                let opening = row.iter().skip(1).filter(|&&i| shapes.open[i]).count();
                let slack = row_width - row_used;
                if opening > 0 && slack > 0.0 {
                    let cap = if spec.max_stretch > 0.0 {
                        opening as f64 * air * (spec.max_stretch as f64 - 1.0)
                    } else {
                        f64::INFINITY
                    };
                    let widen = slack.min(cap.max(0.0));
                    share = widen / opening as f64;
                    row_used += widen;
                }
            }
            // What a centred or justified row has left over is split between its two sides.
            let mut cursor = match spec.align {
                Align::Right => row_width,
                Align::Center | Align::Justified => (row_width + row_used) / 2.0,
            };
            let mut boxes = Vec::with_capacity(row.len() + 1);
            for (k, &i) in row.iter().enumerate() {
                let atom = atoms[i];
                if k > 0 {
                    cursor -= shapes.gaps[i] + if shapes.open[i] { share } else { 0.0 };
                }
                let (dx, dy) = (cursor - atom.rect[2], baseline - atom.baseline);
                let placement = placements.len() as u32;
                let size = shapes.atoms[i].size;
                placements.push((dx, dy, size, size, r as u32));
                let page = shapes.atoms[i].page;
                let moved_signs = || atom.signs.iter().filter(|s| s.shift != (0.0, 0.0));
                let own = |p: &&u32| !moved_signs().any(|s| s.paths.contains(p));
                draws.extend(atom.paths.iter().filter(own).map(|&p| (page, p, placement)));
                let in_place = atom.signs.iter().filter(|s| s.shift == (0.0, 0.0));
                for design in atom.design.iter().chain(in_place.filter_map(|s| s.design.as_ref())) {
                    ornaments.put(design, placement);
                }
                for sign in moved_signs() {
                    let placement = placements.len() as u32;
                    placements.push((dx + sign.shift.0, dy + sign.shift.1, size, size, r as u32));
                    draws.extend(sign.paths.iter().map(|&p| (page, p, placement)));
                    if let Some(design) = &sign.design {
                        ornaments.put(design, placement);
                    }
                }
                let rect = moved(atom.rect, dx, dy);
                boxes.push(rect);
                // A decoration standing alone, such as a basmalah, is drawn but is no word.
                if atom.word != NO_WORD {
                    placed.insert((page, atom.word), (r as u32, dx, dy, atom.word_rect));
                    words.push((i, r as u32, rect, moved(atom.word_rect, dx, dy)));
                }
                cursor -= width_of(i);
            }
            if is_last_cut {
                cursor -= row.last().map_or(0.0, |&i| atoms[i].gap);
                let x1 = cursor;
                cursor -= ellipsis_width;
                ellipsis = Some([cursor, 0.0, x1, baseline]);
                if let Some((owner, sign)) = tail {
                    cursor -= atoms[owner].gap;
                    let (dx, dy) = (cursor - sign.rect[2], baseline - atoms[owner].baseline);
                    let placement = placements.len() as u32;
                    let size = shapes.atoms[owner].size;
                    placements.push((dx + sign.shift.0, dy + sign.shift.1, size, size, r as u32));
                    let page = shapes.atoms[owner].page;
                    draws.extend(sign.paths.iter().map(|&p| (page, p, placement)));
                    if let Some(design) = &sign.design {
                        ornaments.put(design, placement);
                    }
                    boxes.push(moved(sign.rect, dx, dy));
                }
            }
            out_rows.push((bounds(boxes.iter().copied()).expect("a row holds at least one word"), baseline));
            last_baseline = baseline;
            last_bottom = baseline + descent;
        }

        // A sajdah line belongs to the words under it, which can be in an earlier ayah than the
        // sign. When those words wrap, the stroke is drawn on each row that holds them, and only
        // the stroke is stretched. It has the size of its words.
        for (page, stroke) in &self.strokes {
            let Some(size) = shapes.atoms.iter().find(|a| a.page == *page).map(|a| a.size) else { continue };
            let mut spans: Vec<(u32, Rect, f64)> = Vec::new();
            for &w in &stroke.words {
                let Some(&(row, dx, dy, word_rect)) = placed.get(&(*page, w)) else { continue };
                let mut rect = moved(word_rect, dx, dy);
                for (end, side) in stroke.ends.iter().enumerate() {
                    if let Some((_, past)) = side.filter(|s| s.0 == w) {
                        rect[2 * end] += size * past;
                    }
                }
                match spans.iter_mut().find(|s| s.0 == row) {
                    Some(span) => {
                        span.1 = union(span.1, rect);
                        span.2 = dy;
                    }
                    None => spans.push((row, rect, dy)),
                }
            }
            for (row, rect, dy) in spans {
                let kx = (rect[2] - rect[0]) / (stroke.rect[2] - stroke.rect[0]);
                let dx = rect[0] - kx * stroke.rect[0];
                let placement = placements.len() as u32;
                placements.push((dx, dy, kx, size, row));
                draws.push((*page, stroke.path, placement));
                let r = &mut out_rows[row as usize].0;
                *r = union(*r, [rect[0], size * stroke.rect[1] + dy, rect[2], size * stroke.rect[3] + dy]);
            }
        }

        // The strokes take room too. A row that now touches the one above moves down, with every
        // row after it: moving whole rows never reshapes ink.
        for r in 1..out_rows.len() {
            let needed = out_rows[r - 1].0[3] + ROW_AIR - out_rows[r].0[1];
            if needed <= 0.0 {
                continue;
            }
            for row in &mut out_rows[r..] {
                row.0[1] += needed;
                row.0[3] += needed;
                row.1 += needed;
            }
            for word in words.iter_mut().filter(|w| w.1 as usize >= r) {
                word.2[1] += needed;
                word.2[3] += needed;
                word.3[1] += needed;
                word.3[3] += needed;
            }
            for placement in placements.iter_mut().filter(|p| p.4 as usize >= r) {
                placement.1 += needed;
            }
        }
        if let Some(e) = ellipsis.as_mut() {
            let (rect, baseline) = out_rows[out_rows.len() - 1];
            e[1] = rect[1];
            e[3] = baseline;
        }

        let ink = bounds(out_rows.iter().map(|r| r.0)).expect("a layout holds at least one row");
        let offset = padding / scale - ink[1];
        let pixels = |r: Rect| -> [f32; 4] {
            [
                (r[0] * scale + padding) as f32,
                ((r[1] + offset) * scale) as f32,
                (r[2] * scale + padding) as f32,
                ((r[3] + offset) * scale) as f32,
            ]
        };
        let words: Vec<PassageWord> = words
            .into_iter()
            .map(|(i, row, rect, word_rect)| {
                let (a, [x0, y0, x1, y1]) = (&shapes.atoms[i], pixels(rect));
                let [word_x0, word_y0, word_x1, word_y1] = pixels(word_rect);
                PassageWord {
                    surah: a.atom.surah,
                    ayah: a.atom.ayah,
                    word: a.atom.number,
                    page: a.page,
                    row,
                    x0,
                    y0,
                    x1,
                    y1,
                    word_x0,
                    word_y0,
                    word_x1,
                    word_y1,
                }
            })
            .collect();
        let mut ayahs: Vec<PassageAyah> = Vec::new();
        for w in &words {
            match ayahs.last_mut() {
                Some(a) if a.surah == w.surah && a.ayah == w.ayah => {
                    a.x0 = a.x0.min(w.x0);
                    a.y0 = a.y0.min(w.y0);
                    a.x1 = a.x1.max(w.x1);
                    a.y1 = a.y1.max(w.y1);
                }
                _ => ayahs.push(PassageAyah { surah: w.surah, ayah: w.ayah, x0: w.x0, y0: w.y0, x1: w.x1, y1: w.y1 }),
            }
        }
        let width = if one_row { row_width * scale + 2.0 * padding } else { spec.width as f64 };
        let layout = PassageLayout {
            width: width as f32,
            height: ((ink[3] - ink[1]) * scale + 2.0 * padding) as f32,
            scale: scale as f32,
            line_spacing: pitch as f32,
            rows: out_rows
                .iter()
                .map(|&(rect, baseline)| {
                    let [x0, y0, x1, y1] = pixels(rect);
                    PassageRow { x0, y0, x1, y1, baseline: ((baseline + offset) * scale) as f32 }
                })
                .collect(),
            words,
            ayahs,
            draws: draws.into_iter().map(|(page, path, placement)| PassageDraw { page, path, placement }).collect(),
            placements: placements
                .into_iter()
                .map(|(dx, dy, kx, ky, _)| Placement {
                    dx: (dx + padding / scale) as f32,
                    dy: (dy + offset) as f32,
                    kx: kx as f32,
                    ky: ky as f32,
                })
                .collect(),
            is_truncated,
            ellipsis: ellipsis.map(pixels),
        };
        Some((layout, ornaments))
    }
}

// ───────────────────────────── preparation ─────────────────────────────

/// Measure a page for passages: each word with the signs that go with it, and its sajdah lines.
pub(crate) fn prepare(page: &Page) -> Result<Prepared, PassageError> {
    let data = page.data();
    let geometry = page.geometry();
    let q = page.quant();
    let rect =
        |b: &IBox| -> Rect { [b.x0 as f32 / q, b.y0 as f32 / q, b.x1 as f32 / q, b.y1 as f32 / q].map(f64::from) };
    let mut budget = Budget { points: MAX_POINTS, bands: MAX_BANDS };
    let pitch = page.line_spacing() as f64;
    let baselines: Vec<f64> = (0..data.lines.len()).map(|li| page.line_baseline(li) as f64).collect();
    let line_words = |li: usize| -> std::ops::Range<u32> {
        let l = &data.lines[li];
        l.first_word as u32..(l.first_word + l.n_words) as u32
    };
    let word_paths = |wi: u32| -> std::ops::Range<u32> {
        let w = &data.words[wi as usize];
        w.first_path..w.first_path + w.n_paths as u32
    };
    let word_bands: Vec<Vec<Band>> = (0..data.words.len() as u32)
        .map(|wi| trace(geometry, word_paths(wi), baselines[data.words[wi as usize].line_index as usize], &mut budget))
        .collect::<Result<_, _>>()?;

    // The page's usual gap: the median air between two words of one ayah on one printed line.
    let mut airs = Vec::new();
    for li in 0..data.lines.len() {
        for wi in line_words(li).skip(1) {
            let (a, b) = (&data.words[wi as usize - 1], &data.words[wi as usize]);
            if a.surah != b.surah || a.ayah != b.ayah {
                continue;
            }
            if let Some(air) = clearance(&word_bands[wi as usize - 1], &word_bands[wi as usize]) {
                if air > 0.0 {
                    airs.push(air);
                }
            }
        }
    }
    let gap = median(airs, pitch / 4.0);

    let mut signs: Vec<Vec<Sign>> = vec![Vec::new(); data.words.len()];
    let mut strokes = Vec::new();
    for (di, deco) in data.decorations.iter().enumerate() {
        if !matches!(deco.kind, DecoKind::AyahMark | DecoKind::DivisionMark | DecoKind::SajdahMark) {
            continue;
        }
        let all = deco.first_path..deco.first_path + deco.n_paths as u32;
        for pi in all.clone().filter(|&pi| data.paths[pi as usize].mark == Mark::SajdahLine) {
            let line = rect(&data.paths[pi as usize].bbox);
            let mut under: Option<(u32, f64)> = None;
            for (wi, w) in data.words.iter().enumerate() {
                let r = rect(&w.bbox);
                if r[0] < line[2]
                    && r[2] > line[0]
                    && r[1] >= line[1] - SAJDAH_LINE_REACH
                    && under.is_none_or(|u| r[1] < u.1)
                {
                    under = Some((wi as u32, r[1]));
                }
            }
            let (under, _) = under.ok_or(PassageError::UnattachedSign)?;
            let words = line_words(data.words[under as usize].line_index as usize)
                .filter(|&wi| {
                    let r = rect(&data.words[wi as usize].bbox);
                    r[0] < line[2] && r[2] > line[0]
                })
                .collect::<Vec<_>>();
            let printed: Vec<Rect> = words.iter().map(|&wi| rect(&data.words[wi as usize].bbox)).collect();
            let mut ends = [None; 2];
            for (end, side) in ends.iter_mut().enumerate() {
                let at = (0..words.len()).min_by(|&a, &b| {
                    if end == 0 {
                        printed[a][0].total_cmp(&printed[b][0])
                    } else {
                        printed[b][2].total_cmp(&printed[a][2])
                    }
                });
                let Some(at) = at else { continue };
                let wi = words[at];
                let baseline = baselines[data.words[wi as usize].line_index as usize];
                let stroke = trace(geometry, std::iter::once(pi), baseline, &mut budget)?;
                let (Some(top), Some(bottom)) = (stroke.first(), stroke.last()) else { continue };
                let air = f64::from(defaults::WORD_AIR);
                let blocked = word_bands[wi as usize].iter().any(|&(r, x0, x1)| {
                    r >= top.0 - 1
                        && r <= bottom.0 + 1
                        && if end == 0 { x0 < line[0] + air } else { x1 > line[2] - air }
                });
                *side = blocked.then(|| (wi, line[2 * end] - printed[at][2 * end]));
            }
            strokes.push(Stroke { path: pi, words, rect: line, ends });
        }
        let paths: Vec<u32> = all.filter(|&pi| data.paths[pi as usize].mark != Mark::SajdahLine).collect();
        let Some(sign_rect) = bounds(paths.iter().map(|&pi| rect(&data.paths[pi as usize].bbox))) else { continue };
        let owner = if deco.kind == DecoKind::DivisionMark {
            let middle = (sign_rect[1] + sign_rect[3]) / 2.0;
            let li = if deco.line != NONE_U16 && (deco.line as usize) < data.lines.len() {
                deco.line as usize
            } else {
                let mut best = 0;
                for li in 1..data.lines.len() {
                    if (page.line_center(li) as f64 - middle).abs() < (page.line_center(best) as f64 - middle).abs() {
                        best = li;
                    }
                }
                best
            };
            // The word it opens: the nearest word that ends before it, else the nearest edge.
            let mut owner: Option<(u32, f64)> = None;
            for wi in line_words(li) {
                let r = rect(&data.words[wi as usize].bbox);
                if r[2] <= sign_rect[0] + gap && owner.is_none_or(|o| r[2] > o.1) {
                    owner = Some((wi, r[2]));
                }
            }
            owner.map(|o| o.0).or_else(|| {
                let distance = |wi: u32| {
                    let r = rect(&data.words[wi as usize].bbox);
                    f64::min((r[0] - sign_rect[0]).abs(), (r[2] - sign_rect[2]).abs())
                };
                let mut best: Option<(u32, f64)> = None;
                for wi in line_words(li) {
                    let d = distance(wi);
                    if best.is_none_or(|b| d < b.1) {
                        best = Some((wi, d));
                    }
                }
                best.map(|b| b.0)
            })
        } else {
            // A medallion or a sajdah sign: the last word of its ayah.
            data.words.iter().rposition(|w| w.surah == deco.surah && w.ayah == deco.ayah).map(|wi| wi as u32)
        };
        let owner = owner.ok_or(PassageError::UnattachedSign)?;
        let baseline = baselines[data.words[owner as usize].line_index as usize];
        // A sign the print draws on the next line goes after its word again. The medallion and
        // the sajdah sign of an ayah move as one group, so the two keep their distance.
        let group: Vec<u32> = data
            .decorations
            .iter()
            .enumerate()
            .filter(|(i, d)| {
                *i == di
                    || matches!(d.kind, DecoKind::AyahMark | DecoKind::SajdahMark)
                        && (d.surah, d.ayah) == (deco.surah, deco.ayah)
            })
            .map(|(i, _)| i as u32)
            .collect();
        let shift = page
            .wrapped_marks(owner, &group, gap as f32)
            .filter(|w| w.decos.contains(&(di as u32)))
            .map_or((0.0, 0.0), |w| (f64::from(w.dx), f64::from(w.dy)));
        let at = baseline - shift.1;
        let mut bands = trace(geometry, paths.iter().copied(), at, &mut budget)?;
        shift_bands(&mut bands, shift.0);
        let mut ring = if deco.kind == DecoKind::AyahMark && deco.ayah != 0 {
            ring(page, deco, &paths, at, &mut budget)?
        } else {
            None
        };
        if let Some((rect, bands)) = ring.as_mut().and_then(|r| r.rest.as_mut()) {
            *rect = moved(*rect, shift.0, shift.1);
            shift_bands(bands, shift.0);
        }
        let rect = moved(sign_rect, shift.0, shift.1);
        signs[owner as usize].push(Sign { kind: deco.kind, paths, rect, shift, bands, ring, design: None });
    }

    let atoms = data
        .words
        .iter()
        .enumerate()
        .map(|(wi, w)| {
            let own = &signs[wi];
            let word_rect = rect(&w.bbox);
            let mut paths: Vec<u32> = word_paths(wi as u32).collect();
            for sign in own {
                paths.extend(&sign.paths);
            }
            let mut bands = word_bands[wi].clone();
            for sign in own {
                merge(&mut bands, &sign.bands);
            }
            Atom {
                word: wi as u32,
                line: w.line_index,
                surah: w.surah,
                ayah: w.ayah,
                number: w.word,
                paths,
                signs: own.clone(),
                rect: own.iter().fold(word_rect, |r, s| union(r, s.rect)),
                word_rect,
                bands,
                word_bands: word_bands[wi].clone(),
                baseline: baselines[w.line_index as usize],
                pitch,
                gap,
                ring: None,
                design: None,
            }
        })
        .collect();
    Ok(Prepared { atoms, strokes })
}

fn shift_bands(bands: &mut [Band], dx: f64) {
    for b in bands {
        b.1 += dx;
        b.2 += dx;
    }
}

/// Trace paths into bands of the shared height: where the ink starts and ends at each height.
/// It walks the outline, not its points: a curve's control points are far apart, so a band
/// between two of them would read as empty.
fn trace(
    geometry: &Geometry,
    paths: impl Iterator<Item = u32>,
    baseline: f64,
    budget: &mut Budget,
) -> Result<Vec<Band>, PassageError> {
    let mut bands = Silhouette::new(baseline, budget);
    let (ops, pts) = (&geometry.ops, &geometry.pts);
    for pi in paths {
        let g = &geometry.table[pi as usize];
        let ops = &ops[g.op_start as usize..(g.op_start + g.op_count) as usize];
        walk(ops, &pts[g.pt_start as usize..], 1.0, &mut bands)?;
    }
    Ok(bands.rows.into_iter().map(|(band, (x0, x1))| (band, x0, x1)).collect())
}

/// Walk one outline into a silhouette, its points times `k`: `ops` are its ops and `pts` start
/// at its first point.
fn walk(ops: &[u8], pts: &[f32], k: f64, bands: &mut Silhouette) -> Result<(), PassageError> {
    let steps = defaults::CURVE_STEPS;
    let at = |i: usize| (pts[i] as f64 * k, pts[i + 1] as f64 * k);
    let (mut i, mut here, mut start) = (0usize, (0.0, 0.0), (0.0, 0.0));
    for &op in ops {
        match op {
            OP_MOVE => {
                here = at(i);
                start = here;
                i += 2;
                bands.mark(here.0, here.1)?;
            }
            OP_LINE => {
                let to = at(i);
                i += 2;
                bands.segment(here, to)?;
                here = to;
            }
            OP_CLOSE => {
                bands.segment(here, start)?;
                here = start;
            }
            op @ (OP_QUAD | OP_CUBIC) => {
                let (c1, c2) = (at(i), at(i + 2));
                let to = if op == OP_QUAD { c2 } else { at(i + 4) };
                i += if op == OP_QUAD { 4 } else { 6 };
                // A curve is walked as a run of short straight pieces: close enough to its
                // outline for a band to know where the ink is.
                let mut previous = here;
                for s in 1..=steps {
                    let t = s as f64 / steps as f64;
                    let u = 1.0 - t;
                    let next = if op == OP_QUAD {
                        (
                            u * u * here.0 + 2.0 * u * t * c1.0 + t * t * to.0,
                            u * u * here.1 + 2.0 * u * t * c1.1 + t * t * to.1,
                        )
                    } else {
                        (
                            u.powi(3) * here.0 + 3.0 * u * u * t * c1.0 + 3.0 * u * t * t * c2.0 + t.powi(3) * to.0,
                            u.powi(3) * here.1 + 3.0 * u * u * t * c1.1 + 3.0 * u * t * t * c2.1 + t.powi(3) * to.1,
                        )
                    };
                    bands.segment(previous, next)?;
                    previous = next;
                }
                here = to;
            }
            _ => {}
        }
    }
    Ok(())
}

/// The printed ring of the medallion `deco` on `page`, for a dress to replace: the page's own
/// measure of it, as [`Page::ayah_marks`] gives it, its paths among `paths`, and the box and bands of the
/// other paths, measured against `baseline`. `None` when the ring has no size: a page's dress
/// leaves such a medallion as it is printed.
fn ring(
    page: &Page,
    deco: &DecoRec,
    paths: &[u32],
    baseline: f64,
    budget: &mut Budget,
) -> Result<Option<Ring>, PassageError> {
    let (cx, cy, r, _, _) = page.ring_of(deco);
    if r.is_nan() || r <= 0.0 {
        return Ok(None);
    }
    let data = page.data();
    let q = page.quant();
    let (ring, rest): (Vec<u32>, Vec<u32>) =
        paths.iter().partition(|&&pi| data.paths[pi as usize].kind == PathKind::AyahMarkOrnament);
    let rest = match bounds(rest.iter().map(|&pi| {
        let b = &data.paths[pi as usize].bbox;
        [b.x0 as f32 / q, b.y0 as f32 / q, b.x1 as f32 / q, b.y1 as f32 / q].map(f64::from)
    })) {
        Some(rect) => Some((rect, trace(page.geometry(), rest.iter().copied(), baseline, budget)?)),
        None => None,
    };
    let at = page.numeral_centre(deco, (cx, cy));
    Ok(Some(Ring { cx, cy, r, at, paths: ring, rest }))
}

/// The design `o` placed on a printed ring, for an atom resized by `k` from its page whose
/// baseline is `baseline`. It is drawn in `pal`, in the page units of the ring's page. Its box and
/// bands, in the atom's units, hold every outline the design can draw and the widest half stroke.
fn design(
    ornaments: &Ornaments,
    o: &Ornament,
    pal: &Palette,
    spec: &DressSpec,
    ring: &Ring,
    k: f64,
    baseline: f64,
) -> Result<Design, PassageError> {
    let tf = dress::ayah_mark_tf(o, spec, ring.at.0, ring.at.1, ring.r);
    let mut b = Builder::new(ornaments, spec.line_art);
    b.place(o, pal, &tf, NONE);
    let (reach, half) = dress::ayah_mark_reach(ornaments, o);
    let mut budget = Budget { points: MAX_POINTS, bands: MAX_BANDS };
    let mut ink = Silhouette::new(baseline, &mut budget);
    for (outline, at) in &reach {
        let tf = tf.then(at);
        let pts: Vec<f32> = outline
            .pts
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|&[x, y]| {
                let (x, y) = tf.apply(x, y);
                [x, y]
            })
            .collect();
        walk(&outline.ops, &pts, k, &mut ink)?;
    }
    let half = half * tf.stroke_scale();
    let pad = half as f64 * k;
    let e = ink.extent;
    let rect = if e[0] <= e[2] {
        [e[0] - pad, e[1] - pad, e[2] + pad, e[3] + pad]
    } else {
        // a design with no outline takes no room: it is the ring's centre
        let (x, y) = (ring.cx as f64 * k, ring.cy as f64 * k);
        [x, y, x, y]
    };
    let bands = widened(ink.rows.into_iter().map(|(band, (x0, x1))| (band, x0, x1)).collect(), pad);
    Ok(Design { draws: b.draws.into(), rect, bands })
}

/// Bands grown by `pad` on every side: the room a stroke of half width `pad` takes around them.
fn widened(bands: Vec<Band>, pad: f64) -> Vec<Band> {
    if pad.is_nan() || pad <= 0.0 {
        return bands;
    }
    let reach = (pad / BAND).ceil() as i32;
    let mut out: Vec<Band> = Vec::new();
    for &(band, x0, x1) in &bands {
        let spans: Vec<Band> = (band - reach..=band + reach).map(|b| (b, x0 - pad, x1 + pad)).collect();
        merge(&mut out, &spans);
    }
    out
}

/// A silhouette being traced, and the page budget it spends.
struct Silhouette<'a> {
    rows: BTreeMap<i32, (f64, f64)>,
    baseline: f64,
    budget: &'a mut Budget,
    /// The box of every point marked, or an empty box with none.
    extent: Rect,
}

impl<'a> Silhouette<'a> {
    fn new(baseline: f64, budget: &'a mut Budget) -> Self {
        let inf = f64::INFINITY;
        Silhouette { rows: BTreeMap::new(), baseline, budget, extent: [inf, inf, -inf, -inf] }
    }

    /// Mark one point of ink into its band.
    fn mark(&mut self, x: f64, y: f64) -> Result<(), PassageError> {
        self.point(x, y)?;
        self.put(((y - self.baseline) / BAND).floor().clamp(i32::MIN as f64, i32::MAX as f64) as i32, x)
    }

    /// Count one point against the budget and take it into the box.
    fn point(&mut self, x: f64, y: f64) -> Result<(), PassageError> {
        self.budget.points -= 1;
        if self.budget.points < 0 {
            return Err(PassageError::MeasureLimit);
        }
        self.extent = [self.extent[0].min(x), self.extent[1].min(y), self.extent[2].max(x), self.extent[3].max(y)];
        Ok(())
    }

    fn put(&mut self, band: i32, x: f64) -> Result<(), PassageError> {
        match self.rows.get_mut(&band) {
            Some(span) => {
                span.0 = span.0.min(x);
                span.1 = span.1.max(x);
            }
            None => {
                self.budget.bands -= 1;
                if self.budget.bands < 0 {
                    return Err(PassageError::MeasureLimit);
                }
                self.rows.insert(band, (x, x));
            }
        }
        Ok(())
    }

    /// Mark a straight run of the outline: its ends, and where it crosses each band boundary,
    /// into the bands on both sides, so a band reaches as far as the run does inside it.
    fn segment(&mut self, a: (f64, f64), b: (f64, f64)) -> Result<(), PassageError> {
        self.mark(a.0, a.1)?;
        self.mark(b.0, b.1)?;
        let (low, high) = (a.1.min(b.1), a.1.max(b.1));
        let first = ((low - self.baseline) / BAND).floor() as i32 + 1;
        let last = (((high - self.baseline) / BAND).floor() as i32).min(first.saturating_add(SEGMENT_STEPS as i32));
        for edge in first..=last {
            let y = self.baseline + edge as f64 * BAND;
            let x = a.0 + (b.0 - a.0) * ((y - a.1) / (b.1 - a.1)).clamp(0.0, 1.0);
            self.point(x, y)?;
            self.put(edge - 1, x)?;
            self.put(edge, x)?;
        }
        Ok(())
    }
}

// ───────────────────────────── helpers ─────────────────────────────

/// Fail when a page is given twice.
fn distinct_pages(pages: &[&Page]) -> Result<(), PassageError> {
    let mut numbers: Vec<u16> = pages.iter().map(|p| p.page_number()).collect();
    numbers.sort_unstable();
    if numbers.windows(2).any(|w| w[0] == w[1]) {
        return Err(PassageError::RepeatedPage);
    }
    Ok(())
}

/// Resize every word that is printed at another size than the passage's first word to that
/// word's size, and get the passage's line spacing: the median over the words printed at the
/// first word's size. Two pages print at one size when their line spacings are less than
/// [`SAME_PRINT_SIZE`] apart. The first page that prints at a size stands for that size.
fn print_sizes(atoms: &mut [PassageAtom]) -> f64 {
    // Each size: the line spacing of the first page that prints at it, and of each of its words.
    let mut sizes: Vec<(f64, Vec<f64>)> = Vec::new();
    let mut size_of = Vec::with_capacity(atoms.len());
    for a in atoms.iter() {
        let pitch = a.atom.pitch;
        let i = match sizes.iter().position(|s| same_print_size(s.0, pitch)) {
            Some(i) => i,
            None => {
                sizes.push((pitch, Vec::new()));
                sizes.len() - 1
            }
        };
        sizes[i].1.push(pitch);
        size_of.push(i);
    }
    let spacings: Vec<f64> = sizes.into_iter().map(|(_, pitches)| median(pitches, 0.0)).collect();
    let Some(&line_spacing) = spacings.first() else { return 0.0 };
    for (a, i) in atoms.iter_mut().zip(size_of) {
        if i > 0 {
            a.size = line_spacing / spacings[i];
            a.atom = a.atom.resized(a.size);
        }
    }
    line_spacing
}

/// Whether two pages with these line spacings print their words at one size.
fn same_print_size(a: f64, b: f64) -> bool {
    a.max(b) < SAME_PRINT_SIZE * a.min(b)
}

/// The gap before each word, and whether a justified row may open it. Two words the print
/// draws as one piece of calligraphy keep their printed distance, and a justified row never
/// opens it; any other two are set the usual gap apart, measured on their ink. The first word
/// has no gap.
fn spacing(atoms: &[PassageAtom]) -> (Vec<f64>, Vec<bool>) {
    (0..atoms.len())
        .map(|i| {
            if i == 0 {
                return (0.0, false);
            }
            let (previous, atom) = (&atoms[i - 1], &atoms[i]);
            let (a, b) = (&previous.atom, &atom.atom);
            let natural = a.rect[0] - b.rect[2];
            let joined = previous.page == atom.page
                && a.line == b.line
                && a.word + 1 == b.word
                && clearance(&a.word_bands, &b.word_bands)
                    .is_some_and(|air| -air >= b.pitch * defaults::INTERLOCK_DEPTH as f64);
            if joined {
                return (natural, false);
            }
            let wanted = (a.gap + b.gap) / 2.0;
            // never so near that the ink of one stands on the other's, from any side; a
            // contact the print itself has on one line stays as printed
            let same_line = previous.page == atom.page && a.line == b.line;
            let floor = near(&a.bands, &b.bands)
                .filter(|&near| !(same_line && near <= 0.0))
                .map_or(f64::NEG_INFINITY, |near| natural + f64::from(defaults::WORD_AIR) - near);
            let gap = clearance(&a.bands, &b.bands).map_or(wanted, |air| natural + wanted - air);
            (gap.max(floor), true)
        })
        .unzip()
}

impl Atom {
    /// The atom with no ayah medallion: its paths, its box and its bands are the word's and
    /// its other signs'. `None` when it has no medallion.
    fn without_ayah_marks(&self) -> Option<Atom> {
        if !self.signs.iter().any(|s| s.kind == DecoKind::AyahMark) {
            return None;
        }
        let (dropped, signs): (Vec<Sign>, Vec<Sign>) =
            self.signs.iter().cloned().partition(|s| s.kind == DecoKind::AyahMark);
        let mut bands = self.word_bands.clone();
        for sign in &signs {
            merge(&mut bands, &sign.bands);
        }
        Some(Atom {
            paths: self.paths.iter().copied().filter(|p| !dropped.iter().any(|s| s.paths.contains(p))).collect(),
            rect: signs.iter().fold(self.word_rect, |r, s| union(r, s.rect)),
            bands,
            signs,
            ..self.clone()
        })
    }

    /// The atom in a dressed passage: each printed ring it carries gives way to the design that
    /// `design` places on it, given the ring and the atom's baseline. The ring's paths leave the
    /// atom, and its box and bands take the design's room in place of the ring's. `None` when the
    /// atom carries no ring.
    fn dressed(
        &self,
        design: &mut dyn FnMut(&Ring, f64) -> Result<Design, PassageError>,
    ) -> Result<Option<Atom>, PassageError> {
        if self.ring.is_none() && self.signs.iter().all(|s| s.ring.is_none()) {
            return Ok(None);
        }
        // a ring's box and bands become the design's, with the medallion's other paths
        let with_rest = |ring: &Ring, d: &Design| -> (Rect, Vec<Band>) {
            match &ring.rest {
                Some((rect, bands)) => {
                    let mut all = bands.clone();
                    merge(&mut all, &d.bands);
                    (union(*rect, d.rect), all)
                }
                None => (d.rect, d.bands.clone()),
            }
        };
        let mut hidden: Vec<u32> = Vec::new();
        let mut signs = Vec::with_capacity(self.signs.len());
        for s in &self.signs {
            let Some(ring) = &s.ring else {
                signs.push(s.clone());
                continue;
            };
            let mut d = design(ring, self.baseline - s.shift.1)?;
            d.rect = moved(d.rect, s.shift.0, s.shift.1);
            shift_bands(&mut d.bands, s.shift.0);
            let (rect, bands) = with_rest(ring, &d);
            hidden.extend(&ring.paths);
            signs.push(Sign {
                kind: s.kind,
                shift: s.shift,
                paths: s.paths.iter().copied().filter(|p| !ring.paths.contains(p)).collect(),
                rect,
                bands,
                ring: Some(ring.clone()),
                design: Some(d.draws),
            });
        }
        let mut atom = Atom { signs, ..self.clone() };
        if let Some(ring) = &self.ring {
            // a medallion standing alone: the atom is the medallion
            let d = design(ring, self.baseline)?;
            let (rect, bands) = with_rest(ring, &d);
            hidden.extend(&ring.paths);
            atom.rect = rect;
            atom.word_rect = rect;
            atom.bands = bands.clone();
            atom.word_bands = bands;
            atom.design = Some(d.draws);
        } else {
            atom.rect = atom.signs.iter().fold(self.word_rect, |r, s| union(r, s.rect));
            let mut bands = self.word_bands.clone();
            for sign in &atom.signs {
                merge(&mut bands, &sign.bands);
            }
            atom.bands = bands;
        }
        atom.paths.retain(|p| !hidden.contains(p));
        Ok(Some(atom))
    }

    /// The atom resized by `k` from the page's origin: its boxes, its bands, its baseline, its
    /// page's line spacing and its gap. Its paths stay as printed; their placement resizes them,
    /// and a ring keeps its page units.
    fn resized(&self, k: f64) -> Atom {
        let rect = |r: Rect| r.map(|v| v * k);
        let ring = |r: &Option<Ring>| {
            r.as_ref().map(|r| Ring {
                rest: r.rest.as_ref().map(|(rr, bands)| (rect(*rr), resized_bands(bands, k))),
                ..r.clone()
            })
        };
        Atom {
            word: self.word,
            line: self.line,
            surah: self.surah,
            ayah: self.ayah,
            number: self.number,
            paths: self.paths.clone(),
            signs: self
                .signs
                .iter()
                .map(|s| Sign {
                    kind: s.kind,
                    shift: (s.shift.0 * k, s.shift.1 * k),
                    paths: s.paths.clone(),
                    rect: rect(s.rect),
                    bands: resized_bands(&s.bands, k),
                    ring: ring(&s.ring),
                    design: s.design.clone(),
                })
                .collect(),
            rect: rect(self.rect),
            word_rect: rect(self.word_rect),
            bands: resized_bands(&self.bands, k),
            word_bands: resized_bands(&self.word_bands, k),
            baseline: self.baseline * k,
            pitch: self.pitch * k,
            gap: self.gap * k,
            ring: ring(&self.ring),
            design: self.design.clone(),
        }
    }
}

/// Resize bands by `k` from the baseline and the page's left edge. A resized band goes into every
/// band of the shared height that it reaches, so ink is never measured narrower than it is.
fn resized_bands(bands: &[Band], k: f64) -> Vec<Band> {
    let mut resized: Vec<Band> = Vec::new();
    for &(band, x0, x1) in bands {
        let first = (band as f64 * k).floor() as i32;
        let last = (((band as f64 + 1.0) * k).ceil() as i32 - 1).max(first);
        let spans: Vec<Band> = (first..=last).map(|b| (b, x0 * k, x1 * k)).collect();
        merge(&mut resized, &spans);
    }
    resized
}

/// Break a passage into rows of `width` without stretching its gaps: each row costs the square
/// of its slack, plus one, and the last row's slack is free, so the rows come out balanced.
fn break_rows(atoms: &[&Atom], gaps: &[f64], width: f64) -> Vec<Vec<usize>> {
    let n = atoms.len();
    let mut best = vec![f64::INFINITY; n + 1];
    let mut previous = vec![0usize; n + 1];
    best[0] = 0.0;
    for end in 1..=n {
        let mut used = 0.0;
        for start in (0..end).rev() {
            used += atoms[start].rect[2] - atoms[start].rect[0] + if start < end - 1 { gaps[start + 1] } else { 0.0 };
            if used > width + OVERRUN {
                break;
            }
            let slack = width - used;
            let cost = best[start] + if end == n { 0.0 } else { slack * slack } + 1.0;
            if cost < best[end] {
                best[end] = cost;
                previous[end] = start;
            }
        }
    }
    let mut rows = Vec::new();
    let mut end = n;
    while end > 0 {
        let start = previous[end];
        rows.push((start..end).collect());
        end = start;
    }
    rows.reverse();
    rows
}

/// Fill rows of `width` in turn, each with as many words as it holds.
fn fill_rows(atoms: &[&Atom], gaps: &[f64], width: f64) -> Vec<Vec<usize>> {
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut row: Vec<usize> = Vec::new();
    let mut used = 0.0;
    for (i, atom) in atoms.iter().enumerate() {
        let w = atom.rect[2] - atom.rect[0];
        let with = used + w + if row.is_empty() { 0.0 } else { gaps[i] };
        if row.is_empty() || with <= width + OVERRUN {
            row.push(i);
            used = with;
        } else {
            rows.push(std::mem::take(&mut row));
            row.push(i);
            used = w;
        }
    }
    if !row.is_empty() {
        rows.push(row);
    }
    rows
}

/// The air between two silhouettes side by side: the narrowest distance from `a`'s leftmost ink
/// to `b`'s rightmost over the bands they share. `a` is the right-hand, earlier word. `None`
/// when they share no band.
fn clearance(a: &[Band], b: &[Band]) -> Option<f64> {
    let mut air = f64::INFINITY;
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        match a[i].0.cmp(&b[j].0) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                air = air.min(a[i].1 - b[j].2);
                i += 1;
                j += 1;
            }
        }
    }
    air.is_finite().then_some(air)
}

/// [`clearance`] with each band also measured against the ones just above and below it.
fn near(a: &[Band], b: &[Band]) -> Option<f64> {
    let mut air = f64::INFINITY;
    for &(band, x0, _) in a {
        let from = b.partition_point(|e| e.0 < band - 1);
        for e in b[from..].iter().take_while(|e| e.0 <= band + 1) {
            air = air.min(x0 - e.2);
        }
    }
    air.is_finite().then_some(air)
}

/// Widen the bands of `into` by those of `other`.
fn merge(into: &mut Vec<Band>, other: &[Band]) {
    for &(band, x0, x1) in other {
        match into.binary_search_by_key(&band, |b| b.0) {
            Ok(i) => {
                into[i].1 = into[i].1.min(x0);
                into[i].2 = into[i].2.max(x1);
            }
            Err(i) => into.insert(i, (band, x0, x1)),
        }
    }
}

/// The upper middle value, or `fallback` for none: the lite module's median.
fn median(mut values: Vec<f64>, fallback: f64) -> f64 {
    if values.is_empty() {
        return fallback;
    }
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

fn bounds(rects: impl Iterator<Item = Rect>) -> Option<Rect> {
    rects.reduce(union)
}

fn union(a: Rect, b: Rect) -> Rect {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

fn moved(r: Rect, dx: f64, dy: f64) -> Rect {
    [r[0] + dx, r[1] + dy, r[2] + dx, r[3] + dy]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{push_path, square};
    use qvp_format::*;

    /// Three words of one ayah on one line, its medallion and a sajdah line over the middle
    /// word: the lite module's synthetic page, in hundredths of a page unit.
    fn synthetic_data(number: u16, ayah: u16) -> PageData {
        let mut ops = Vec::new();
        let mut paths = Vec::new();
        let boxes = [
            ([8000, 500, 10000, 2000], PathKind::Body, Mark::None),
            ([4000, 500, 6500, 2000], PathKind::Body, Mark::None),
            ([1000, 600, 3000, 2000], PathKind::Body, Mark::None),
            ([0, 600, 800, 2000], PathKind::AyahMarkOrnament, Mark::None),
            ([4200, 200, 6300, 300], PathKind::Mark, Mark::SajdahLine),
        ];
        for (b, kind, mark) in boxes {
            push_path(&mut ops, &mut paths, &square(b[0], b[1], b[2], b[3]), kind, mark, Family::None, 0);
        }
        let bbox = |i: usize| paths[i].bbox;
        let word = |i: usize| WordRec {
            surah: 1,
            ayah,
            word: i as u16 + 1,
            line_index: 0,
            ayah_index: 0,
            text: i as u16,
            text_standard: i as u16,
            search: i as u16,
            first_sign: 0,
            n_signs: 0,
            first_path: i as u32,
            n_paths: 1,
            bbox: bbox(i),
        };
        let mut line = bbox(0);
        line.union(&bbox(2));
        PageData {
            header: Header {
                version: VERSION,
                quant: 100,
                page: number,
                blank_top: 0,
                blank_bottom: 0,
                width: 110.0,
                height: 40.0,
            },
            lines: vec![LineRec { line_number: 1, first_word: 0, n_words: 3, bbox: line }],
            ayahs: vec![AyahRec {
                surah: 1,
                ayah,
                fragment: 1,
                fragments: 1,
                flags: 0,
                first_word: 0,
                n_words: 3,
                ayah_mark_decoration: 0,
                rubu_al_hizb: 0,
                bbox: line,
            }],
            signs: vec![],
            words: (0..3).map(word).collect(),
            decorations: vec![
                DecoRec {
                    kind: DecoKind::AyahMark,
                    surah: 1,
                    ayah,
                    text: NONE_U16,
                    first_path: 3,
                    n_paths: 1,
                    line: NONE_U16,
                    bbox: bbox(3),
                },
                DecoRec {
                    kind: DecoKind::SajdahMark,
                    surah: 1,
                    ayah,
                    text: NONE_U16,
                    first_path: 4,
                    n_paths: 1,
                    line: 0,
                    bbox: bbox(4),
                },
            ],
            paths,
            glyphs: vec![],
            insts: vec![],
            ops,
            strings: vec!["1".into(), "2".into(), "3".into()],
            riwayah: String::new(),
            mark_hands: Default::default(),
        }
    }

    fn synthetic(number: u16, ayah: u16) -> Page {
        Page::load(&encode(&synthetic_data(number, ayah))).unwrap()
    }

    /// Every box of a layout lies inside it.
    fn bounded(l: &PassageLayout) {
        let inside = |[x0, y0, x1, y1]: [f32; 4]| {
            [x0, y0, x1, y1].iter().all(|v| v.is_finite())
                && x0 >= -0.001
                && y0 >= -0.001
                && x1 <= l.width + 0.001
                && y1 <= l.height + 0.001
        };
        for w in &l.words {
            assert!(inside([w.x0, w.y0, w.x1, w.y1]), "word outside {}×{}", l.width, l.height);
        }
        for r in &l.rows {
            assert!(inside([r.x0, r.y0, r.x1, r.y1]), "row outside {}×{}", l.width, l.height);
        }
        for a in &l.ayahs {
            assert!(inside([a.x0, a.y0, a.x1, a.y1]), "ayah outside {}×{}", l.width, l.height);
        }
        if let Some(e) = l.ellipsis {
            assert!(inside(e), "ellipsis outside {}×{}", l.width, l.height);
        }
    }

    fn spec(width: f32) -> PassageSpec {
        PassageSpec { width, ..Default::default() }
    }

    #[test]
    fn a_range_across_pages_wraps_in_reading_order() {
        let pages = [synthetic(1, 1), synthetic(2, 2)];
        let mut passage = Passage::load(&[&pages[0], &pages[1]], 1, 1, 2).unwrap();
        assert_eq!(passage.ayahs().map(|(_, _, t)| t.to_owned()).collect::<Vec<_>>(), ["1 2 3", "1 2 3"]);
        let wide = passage.layout(&spec(240.0)).unwrap().clone();
        let narrow = passage.layout(&spec(70.0)).unwrap().clone();
        let tiny = passage.layout(&PassageSpec { width: 15.0, scale: 2.0, ..Default::default() }).unwrap().clone();
        assert_eq!(wide.words.len(), 6);
        assert_eq!(wide.ayahs.len(), 2);
        assert!(narrow.rows.len() > wide.rows.len());
        assert!(tiny.scale < 2.0);
        let order: Vec<(u16, u16)> = narrow.words.iter().map(|w| (w.ayah, w.word)).collect();
        assert_eq!(order, [(1, 1), (1, 2), (1, 3), (2, 1), (2, 2), (2, 3)]);
        let centred = passage.layout(&PassageSpec { align: Align::Center, ..spec(70.0) }).unwrap().clone();
        for l in [&wide, &narrow, &tiny, &centred] {
            bounded(l);
            assert!(!l.is_truncated);
            assert!(l.ellipsis.is_none());
        }
        assert_eq!(passage.layout(&spec(70.0)).unwrap(), &narrow);
    }

    #[test]
    fn with_no_medallions_a_word_keeps_no_room_for_one() {
        let pages = [synthetic(1, 1), synthetic(2, 2)];
        let mut passage = Passage::load(&[&pages[0], &pages[1]], 1, 1, 2).unwrap();
        let full = passage.layout(&spec(0.0)).unwrap().clone();
        let bare = passage.layout(&PassageSpec { omit_ayah_marks: true, ..spec(0.0) }).unwrap().clone();
        bounded(&bare);
        // Every path but the two medallions (path 3 of each page) is still drawn, once.
        assert_eq!(bare.draws.len(), full.draws.len() - 2);
        assert!(bare.draws.iter().all(|d| d.path != 3));
        // Each closing word's box is the word alone, and the row is shorter by both medallions
        // and their air.
        for w in bare.words.iter().filter(|w| w.word == 3) {
            assert!((w.x0 - w.word_x0).abs() < 0.001, "{} {}", w.x0, w.word_x0);
        }
        assert!(bare.width < full.width - 2.0 * 8.0, "{} {}", bare.width, full.width);
        // The sajdah line still goes over its word.
        assert_eq!(bare.draws.iter().filter(|d| d.path == 4).count(), 2);
        // The layout that keeps them is the one it was.
        assert_eq!(passage.layout(&spec(0.0)).unwrap(), &full);
    }

    #[test]
    fn with_no_medallions_a_cut_keeps_none() {
        let page = synthetic(1, 1);
        let mut passage = Passage::load(&[&page], 1, 1, 1).unwrap();
        let cut = PassageSpec { max_rows: 1, keep_ayah_mark: true, ellipsis_width: 5.0, ..spec(40.0) };
        let kept = passage.layout(&cut).unwrap().clone();
        assert!(kept.is_truncated && kept.draws.iter().any(|d| d.path == 3));
        let bare = passage.layout(&PassageSpec { omit_ayah_marks: true, ..cut }).unwrap().clone();
        assert!(bare.is_truncated && bare.draws.iter().all(|d| d.path != 3));
        bounded(&bare);
    }

    #[test]
    fn an_ayah_mark_lays_out_alone() {
        let page = synthetic(1, 1);
        let mut mark = Passage::load_ayah_mark(&[&page], 1, 1).unwrap();
        assert_eq!((mark.word_count(), mark.ayahs().count()), (0, 0));
        assert_eq!(mark.line_spacing(), page.line_spacing());
        let l = mark.layout(&PassageSpec { padding: 0.0, ..spec(0.0) }).unwrap().clone();
        assert_eq!(l.draws, vec![PassageDraw { page: 1, path: 3, placement: 0 }]);
        assert!(l.words.is_empty() && l.ayahs.is_empty() && l.rows.len() == 1);
        // The medallion's box is 8 by 14 page units.
        assert!((l.width - 8.0).abs() < 0.001 && (l.height - 14.0).abs() < 0.001, "{} {}", l.width, l.height);
        // It sits on the row's baseline as it does after the words: the same distance above it.
        let mut passage = Passage::load(&[&page], 1, 1, 1).unwrap();
        let full = passage.layout(&PassageSpec { padding: 0.0, ..spec(0.0) }).unwrap().clone();
        let p = full.placements[full.draws.iter().find(|d| d.path == 3).unwrap().placement as usize];
        let q = l.placements[0];
        let above = |p: Placement, baseline: f32| baseline - (p.ky * 6.0 + p.dy) * full.scale;
        assert!((above(p, full.rows[0].baseline) - above(q, l.rows[0].baseline)).abs() < 0.001);
        // An ayah with no medallion on the pages, and one out of range, load nothing.
        assert_eq!(Passage::load_ayah_mark(&[&page], 1, 2).err(), Some(PassageError::NoAyahMark { surah: 1, ayah: 2 }));
        assert_eq!(Passage::load_ayah_mark(&[&page], 1, 0).err(), Some(PassageError::Range));
        assert_eq!(Passage::load_ayah_mark(&[&page, &page], 1, 1).err(), Some(PassageError::RepeatedPage));
        // With no medallions asked for, a lone medallion is still drawn: it is no sign of a word.
        assert_eq!(mark.layout(&PassageSpec { omit_ayah_marks: true, ..spec(0.0) }).unwrap().draws.len(), 1);
    }

    #[test]
    fn a_passage_draws_the_pieces_its_page_draws() {
        use crate::fixtures::letters_page;
        use crate::{LetterPart, Paint, Selector};
        let mut page = letters_page();
        let mut passage = Passage::load(&[&page], 1, 1, 2).unwrap();
        let draws = passage.layout(&spec(0.0)).unwrap().draws.clone();
        assert!(draws.iter().any(|d| d.path == 0), "the cut path is drawn whole");
        // No rule: the page draws path 0 whole, and so does the passage.
        assert_eq!(passage.styled_draw_list(&[&page]), draws);
        // A colour on the lam alone: the page draws path 0 as its pieces 8 and 9, and the passage
        // lists them in its place, under its placement.
        let lam = page.style(Selector::Letter(0, 1, LetterPart::All), Paint::new(0xff0000ff));
        page.refresh_display();
        let swapped: Vec<PassageDraw> = draws
            .iter()
            .flat_map(|d| match d.path {
                0 => vec![PassageDraw { path: 8, ..*d }, PassageDraw { path: 9, ..*d }],
                _ => vec![*d],
            })
            .collect();
        assert_eq!(passage.styled_draw_list(&[&page]), swapped);
        assert_eq!(page.colors()[9], 0xff0000ff);
        // A page that is not given draws as the layout has it.
        assert_eq!(passage.styled_draw_list(&[]), draws);
        // A word colour draws the path whole again.
        page.remove_style(lam);
        page.style(Selector::Word(0), Paint::new(0xff0000ff));
        page.refresh_display();
        assert_eq!(passage.styled_draw_list(&[&page]), draws);
    }

    #[test]
    fn every_path_is_drawn_once_and_the_sajdah_line_over_its_words() {
        let pages = [synthetic(1, 1), synthetic(2, 2)];
        let mut passage = Passage::load(&[&pages[0], &pages[1]], 1, 1, 2).unwrap();
        let l = passage.layout(&spec(70.0)).unwrap().clone();
        // Three words, a medallion and a sajdah line on each page.
        assert_eq!(l.draws.len(), 10);
        for page in [1u16, 2] {
            for path in 0..5u32 {
                assert_eq!(l.draws.iter().filter(|d| d.page == page && d.path == path).count(), 1, "{page}/{path}");
            }
        }
        // The medallion moves with the word that closes its ayah.
        for page in [1u16, 2] {
            let at = |path: u32| l.draws.iter().find(|d| d.page == page && d.path == path).unwrap().placement;
            assert_eq!(at(3), at(2));
        }
        // The sajdah line spans the middle word wherever it lands, and only along x.
        for page in [1u16, 2] {
            let stroke = l.draws.iter().find(|d| d.page == page && d.path == 4).unwrap();
            let p = l.placements[stroke.placement as usize];
            let word = l.words.iter().find(|w| w.page == page && w.word == 2).unwrap();
            let (x0, x1) = ((p.kx * 42.0 + p.dx) * l.scale, (p.kx * 63.0 + p.dx) * l.scale);
            assert!(
                (x0 - word.x0).abs() < 0.01 && (x1 - word.x1).abs() < 0.01,
                "{x0}..{x1} vs {}..{}",
                word.x0,
                word.x1
            );
            assert_eq!(p.ky, 1.0);
        }
    }

    #[test]
    fn an_incomplete_or_repeated_range_fails() {
        let one = synthetic(1, 1);
        assert_eq!(Passage::load(&[&one], 1, 1, 2).err(), Some(PassageError::IncompleteAyah { surah: 1, ayah: 2 }));
        assert_eq!(Passage::load(&[&one, &one], 1, 1, 1).err(), Some(PassageError::RepeatedPage));
        // A word count that disagrees with the words is a broken page, which the codec refuses.
        for change in [|a: &mut AyahRec| a.fragment = 2, |a: &mut AyahRec| a.fragments = 2] {
            let mut d = synthetic_data(1, 1);
            change(&mut d.ayahs[0]);
            let p = Page::from_data(d).unwrap();
            assert_eq!(Passage::load(&[&p], 1, 1, 1).err(), Some(PassageError::IncompleteAyah { surah: 1, ayah: 1 }));
        }
        for (surah, from, to) in [(0, 1, 1), (115, 1, 1), (1, 0, 1), (1, 2, 1), (1, 1, 287)] {
            assert_eq!(Passage::load(&[&one], surah, from, to).err(), Some(PassageError::Range));
        }
    }

    #[test]
    fn a_spec_out_of_range_lays_nothing_out() {
        let p = synthetic(1, 1);
        let mut passage = Passage::load(&[&p], 1, 1, 1).unwrap();
        for bad in [
            spec(f32::NAN),
            PassageSpec { padding: 10.0, ..spec(20.0) },
            PassageSpec { scale: -1.0, ..spec(70.0) },
            PassageSpec { line_spacing: 0.5, ..spec(70.0) },
            PassageSpec { ellipsis_width: -1.0, ..spec(70.0) },
            spec(40_000.0),
        ] {
            assert!(passage.layout(&bad).is_none(), "{bad:?}");
        }
        assert!(passage.current_layout().is_none());
    }

    #[test]
    fn no_width_is_one_row_as_wide_as_the_passage() {
        let pages = [synthetic(1, 1), synthetic(2, 2)];
        let mut passage = Passage::load(&[&pages[0], &pages[1]], 1, 1, 2).unwrap();
        let l = passage.layout(&spec(0.0)).unwrap().clone();
        assert_eq!(l.rows.len(), 1);
        assert_eq!(l.words.len(), 6);
        assert_eq!(l.scale, 1.0);
        let row = l.rows[0];
        assert!((row.x0 - 2.0).abs() < 0.01 && (row.x1 - (l.width - 2.0)).abs() < 0.01);
        bounded(&l);
    }

    #[test]
    fn a_row_limit_cuts_after_a_whole_word_and_keeps_the_last_medallion() {
        let pages = [synthetic(1, 1), synthetic(2, 2)];
        let mut passage = Passage::load(&[&pages[0], &pages[1]], 1, 1, 2).unwrap();
        let full = passage.layout(&spec(70.0)).unwrap().clone();
        assert!(full.rows.len() > 1);
        let cut = PassageSpec { max_rows: 1, ellipsis_width: 6.0, ..spec(70.0) };
        let l = passage.layout(&cut).unwrap().clone();
        assert!(l.is_truncated);
        assert_eq!(l.rows.len(), 1);
        assert!(!l.words.is_empty() && l.words.len() < 6);
        let ellipsis = l.ellipsis.unwrap();
        assert!((ellipsis[2] - ellipsis[0] - 6.0).abs() < 0.01);
        let last = l.words.last().unwrap();
        assert!(ellipsis[2] <= last.x0, "the ellipsis follows the last word");
        assert_eq!(ellipsis[3], l.rows[0].baseline);
        bounded(&l);
        // The passage's last medallion is not drawn without asking for it.
        assert!(!l.draws.iter().any(|d| d.page == 2 && d.path == 3));

        let kept = passage.layout(&PassageSpec { keep_ayah_mark: true, ..cut }).unwrap().clone();
        assert!(kept.is_truncated);
        let medallion = kept.draws.iter().find(|d| d.page == 2 && d.path == 3).expect("the medallion is kept");
        let p = kept.placements[medallion.placement as usize];
        let (x0, x1) = ((p.dx) * kept.scale, (8.0 + p.dx) * kept.scale);
        let ellipsis = kept.ellipsis.unwrap();
        assert!(x1 <= ellipsis[0] + 0.001 && x0 >= -0.001, "the medallion follows the ellipsis");
        bounded(&kept);

        // A limit the passage fits in cuts nothing.
        let fits = passage.layout(&PassageSpec { max_rows: full.rows.len() as u32, ..cut }).unwrap().clone();
        assert!(!fits.is_truncated && fits.ellipsis.is_none());
        assert_eq!(fits.words.len(), 6);
    }

    #[test]
    fn outlines_that_would_amplify_hit_the_measuring_budget() {
        for unbounded in [true, false] {
            let mut d = synthetic_data(1, 1);
            // Inside the page's box: ink outside it has no outline to measure.
            let mut cmds = vec![Cmd::MoveTo(500, 0)];
            for i in 1..=4000 {
                cmds.push(Cmd::LineTo(500, if unbounded { i * 6300 } else { (i % 2) * 20000 }));
            }
            let bb = cmds_bbox(&cmds);
            let off = d.ops.len() as u32;
            encode_cmds(&cmds, bb.x0, bb.y0, &mut d.ops);
            d.paths[0] =
                PathRec { ox: bb.x0, oy: bb.y0, op_off: off, op_len: d.ops.len() as u32 - off, bbox: bb, ..d.paths[0] };
            let p = Page::from_data(d).unwrap();
            assert_eq!(Passage::load(&[&p], 1, 1, 1).err(), Some(PassageError::MeasureLimit));
        }
    }

    /// A band reaches as far as a nearly level run does inside it, so the air between two words
    /// is never measured wider than the ink stands.
    #[test]
    fn a_level_run_fills_every_band_it_crosses() {
        let mut budget = Budget { points: MAX_POINTS, bands: MAX_BANDS };
        let mut ink = Silhouette::new(0.0, &mut budget);
        ink.segment((0.0, 0.1 * BAND), (100.0, 1.1 * BAND)).unwrap();
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        let (low, high) = (ink.rows[&0], ink.rows[&1]);
        assert!(near(low.0, 0.0) && near(low.1, 90.0), "{low:?}");
        assert!(near(high.0, 90.0) && near(high.1, 100.0), "{high:?}");
    }
}
