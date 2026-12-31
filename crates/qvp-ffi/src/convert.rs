//! Converters from the header's structs and codes to the core's types, and back.

use crate::abi::read_spec;
use crate::types::*;
use qvp_core::qvp_format::{Category, DecoKind, Family, Mark, PathKind};
use qvp_core::*;

/// The header's target as the core's. A number its field cannot hold names no word: the
/// target is empty, never another one.
pub(crate) unsafe fn target(t: *const QvpTarget) -> Target {
    let t = &*t;
    let small = |v: u32| u16::try_from(v).ok();
    let found = match t.target {
        1 => Some(Target::Word(t.a)),
        2 => Some(Target::Words(if t.words.is_null() {
            vec![]
        } else {
            std::slice::from_raw_parts(t.words, t.n_words as usize).to_vec()
        })),
        3 => small(t.a).zip(small(t.b)).map(|(s, a)| Target::Ayah(s, a)),
        4 => small(t.a).zip(small(t.b)).zip(small(t.c)).map(|((s, a), b)| Target::AyahRange(s, a, b)),
        5 => u8::try_from(t.a).ok().map(Target::Line),
        6 => small(t.a).map(Target::Surah),
        7 => Some(Target::Range(t.a, t.b)),
        _ => Some(Target::Page),
    };
    found.unwrap_or(Target::Words(vec![]))
}

pub(crate) unsafe fn selector(page: &Page, s: *const QvpSelector) -> Option<Selector> {
    let s = &*s;
    Some(match s.selector {
        0 => Selector::Page,
        1 => Selector::Path(s.a),
        2 => Selector::WordPath(s.a, u16::try_from(s.b).ok()?),
        3 => Selector::WordMark(s.a, u16::try_from(s.b).ok()?),
        4 => Selector::WordMarkNamed(s.a, Mark::from_u8(u8::try_from(s.b).ok()?), u16::try_from(s.c).ok()?),
        5 => Selector::WordBody(s.a),
        6 => Selector::WordMarks(s.a),
        7 => Selector::Word(s.a),
        8 => Selector::Ayah(u16::try_from(s.a).ok()?, u16::try_from(s.b).ok()?),
        9 => Selector::Line(u8::try_from(s.a).ok()?),
        10 => Selector::Mark(Mark::from_u8(u8::try_from(s.a).ok()?)),
        11 => Selector::Category(Category::from_u8(u8::try_from(s.a).ok()?)),
        12 => Selector::Family(Family::from_u8(u8::try_from(s.a).ok()?)),
        13 => Selector::Kind(PathKind::from_u8(u8::try_from(s.a).ok()?)),
        14 => Selector::Deco(DecoKind::from_u8(u8::try_from(s.a).ok()?)),
        15 => Selector::DecoIdx(s.a),
        // A letter index or an nth mark past u16 clamps to u16::MAX, which no letter has.
        16 => Selector::Letter(s.a, clamp16(s.b), LetterPart::from_u8(u8::try_from(s.c).ok()?)?),
        17 => Selector::LetterMark(s.a, clamp16(s.b), clamp16(s.c)),
        // A mark id past u8 is no mark: Mark::None selects nothing.
        18 => Selector::LetterMarkNamed(s.a, clamp16(s.b), u8::try_from(s.c).map_or(Mark::None, Mark::from_u8)),
        // Both ends are in. An offset past 0xFFFE clamps to it, since 0xFFFF is "no offset".
        19 if s.b > s.c => return None,
        19 => Selector::WordChars(s.a, s.b.min(0xFFFE) as u16, s.c.min(0xFFFE) as u16),
        // a sign of a word: (word, index among its signs)
        20 => page.word_sign(s.a, u8::try_from(s.b).ok()?),
        _ => return None,
    })
}

fn clamp16(v: u32) -> u16 {
    v.min(u16::MAX as u32) as u16
}

/// The header's letter query as the core's. `None` for a NULL query, a part past
/// `QVP_LETTER_PART_MARKS`, or a `text` that is not a Unicode scalar value. A `text` of 0 is any
/// letter, and a `mark` of 0 is any mark.
pub(crate) unsafe fn letter_query(q: *const QvpLetterQuery) -> Option<LetterQuery> {
    if q.is_null() {
        return None;
    }
    let q = &*q;
    Some(LetterQuery {
        scope: target(&q.scope),
        text: match q.text {
            0 => None,
            t => Some(char::from_u32(t)?),
        },
        mark: Mark::from_u8(q.mark),
        part: LetterPart::from_u8(q.part)?,
    })
}

/// `None` for a null pointer or a `struct_size` too small.
pub(crate) unsafe fn hstyle(s: *const QvpHighlightStyle) -> Option<HighlightStyle> {
    let s = read_spec(s)?;
    Some(HighlightStyle {
        mode: match s.mode {
            0 => HighlightMode::Ink,
            2 => HighlightMode::Both,
            _ => HighlightMode::Band,
        },
        height: band_height(s.height),
        ink: s.ink,
        band: s.band,
        pad_x: s.pad_x,
        pad_y: s.pad_y,
        radius: s.radius,
        seam: s.seam,
        transition_ms: s.transition_ms,
        layer: s.layer,
    })
}

/// The header's band height code: 1 the ink, anything else the line spacing.
pub(crate) fn band_height(height: u8) -> BandHeight {
    if height == 1 {
        BandHeight::Ink
    } else {
        BandHeight::LineSpacing
    }
}

/// One box of a highlight or a mask in viewport px, with its handle and animated colour.
pub(crate) fn vb(b: &ViewBox) -> QvpBox {
    QvpBox { id: b.highlight, line: b.line, x0: b.x0, y0: b.y0, x1: b.x1, y1: b.y1, color: b.color, radius: b.radius }
}

/// A raw band box: no highlight id, no colour, no radius. Page units or viewport px
/// depending on the call.
pub(crate) fn raw_band(line: u32, x0: f32, y0: f32, x1: f32, y1: f32) -> QvpBox {
    QvpBox { id: 0, line, x0, y0, x1, y1, color: 0, radius: 0.0 }
}

/// One surah heading, page units or viewport px depending on the call.
pub(crate) fn header(h: &SurahHeader) -> QvpSurahHeader {
    QvpSurahHeader {
        decoration: h.decoration,
        surah: h.surah,
        _pad: 0,
        line: h.line,
        x0: h.x0,
        y0: h.y0,
        x1: h.x1,
        y1: h.y1,
        title_x0: h.title_x0,
        title_y0: h.title_y0,
        title_x1: h.title_x1,
        title_y1: h.title_y1,
    }
}

/// One ayah medallion, page units or viewport px depending on the call.
pub(crate) fn ayah_mark(m: &MarkerInfo) -> QvpAyahMark {
    QvpAyahMark {
        decoration: m.decoration,
        surah: m.surah,
        ayah: m.ayah,
        line: m.line,
        cx: m.cx,
        cy: m.cy,
        r: m.r,
        ornament_path: m.ornament_path,
        ayah_number_path: m.ayah_number_path,
    }
}

/// One hit box, page units or viewport px depending on the call.
pub(crate) fn hit_area(h: &HitArea) -> QvpHitArea {
    QvpHitArea {
        word: h.word,
        line: h.line,
        x0: h.x0,
        y0: h.y0,
        x1: h.x1,
        y1: h.y1,
        ink_x0: h.ink_x0,
        ink_y0: h.ink_y0,
        ink_x1: h.ink_x1,
        ink_y1: h.ink_y1,
    }
}

/// One placement as the `{dx, dy, kx, ky}` record the header describes.
pub(crate) fn placement(p: &Placement) -> [f32; 4] {
    [p.dx, p.dy, p.kx, p.ky]
}
