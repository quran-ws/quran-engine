//! QVP (Quran Vector Page) binary format, version 1.
//!
//! One file = one mushaf page. Coordinates are in *page units* (the SVG
//! viewBox space, origin top-left, y down), quantised by `Header::quant`
//! (default 100 → 0.01 unit). The records in this module are the decoded,
//! in-memory form; the bytes on disk are a 64-byte header and six sections
//! (delta-coded tables, packed opcodes, close indices, x deltas, y deltas,
//! strings). `codec.rs` implements it and `docs/FORMAT.md` specifies it.
#![forbid(unsafe_code)]

pub mod atlas;
pub mod codec;
pub mod letters;
pub mod ornaments;
pub mod tajweed;
mod validate;

use std::fmt;

pub const MAGIC: &[u8; 4] = b"QVP1";
pub const VERSION: u16 = 2;
pub const DEFAULT_QUANT: u16 = 100;
pub const NONE_U16: u16 = 0xFFFF;
/// The envelope of a quantised coordinate: every point and every stored box corner has
/// an absolute value below this, so the difference of any two fits an `i32` when a run
/// is re-encoded against its group origin. The decoder rejects a page outside it.
pub const COORD_LIMIT: u32 = 1 << 30;

// ───────────────────────────── enums ─────────────────────────────

/// What a path is (drives default styling and hit-test precedence).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PathKind {
    Body = 0,
    Mark = 1,
    AyahNumber = 2,
    AyahMarkOrnament = 3,
    HeaderInk = 4,
    Ornament = 5,
    PageNumber = 6,
    RunningHead = 7,
    Other = 255,
}

impl PathKind {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Body,
            1 => Self::Mark,
            2 => Self::AyahNumber,
            3 => Self::AyahMarkOrnament,
            4 => Self::HeaderInk,
            5 => Self::Ornament,
            6 => Self::PageNumber,
            7 => Self::RunningHead,
            _ => Self::Other,
        }
    }
    pub fn from_svg(v: &str) -> Self {
        match v {
            "body" => Self::Body,
            "mark" => Self::Mark,
            "ayah_number" => Self::AyahNumber,
            "ayah_mark_ornament" => Self::AyahMarkOrnament,
            "header_ink" => Self::HeaderInk,
            "ornament" => Self::Ornament,
            "page_number" => Self::PageNumber,
            "running_head" => Self::RunningHead,
            _ => Self::Other,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Body => "body",
            Self::Mark => "mark",
            Self::AyahNumber => "ayah_number",
            Self::AyahMarkOrnament => "ayah_mark_ornament",
            Self::HeaderInk => "header_ink",
            Self::Ornament => "ornament",
            Self::PageNumber => "page_number",
            Self::RunningHead => "running_head",
            Self::Other => "other",
        }
    }
}

/// Mark family (coarse grouping, useful for "colour all diacritics").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Family {
    None = 0,
    Diacritic = 1,
    Tanwin = 2, // "diacritic tanwin"
    Dots = 3,
    Waqf = 4,
    Sifr = 5,
    Sajdah = 6,
    ReadingSign = 7,
    Other = 255,
}

impl Family {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::None,
            1 => Self::Diacritic,
            2 => Self::Tanwin,
            3 => Self::Dots,
            4 => Self::Waqf,
            5 => Self::Sifr,
            6 => Self::Sajdah,
            7 => Self::ReadingSign,
            _ => Self::Other,
        }
    }
    pub fn from_svg(v: &str) -> Self {
        match v {
            "" => Self::None,
            "diacritic" => Self::Diacritic,
            "diacritic tanwin" => Self::Tanwin,
            "dots" => Self::Dots,
            "waqf" => Self::Waqf,
            "sifr" => Self::Sifr,
            "sajdah" => Self::Sajdah,
            "reading_sign" => Self::ReadingSign,
            _ => Self::Other,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Diacritic => "diacritic",
            Self::Tanwin => "diacritic tanwin",
            Self::Dots => "dots",
            Self::Waqf => "waqf",
            Self::Sifr => "sifr",
            Self::Sajdah => "sajdah",
            Self::ReadingSign => "reading_sign",
            Self::Other => "other",
        }
    }
}

macro_rules! marks {
    ($( $name:ident = $val:expr => $svg:literal ),* $(,)?) => {
        /// Individual mark type (`data-mark` in the source SVG).
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum Mark { $( $name = $val, )* }
        impl Mark {
            pub fn from_u8(v: u8) -> Self {
                match v { $( $val => Self::$name, )* _ => Self::Unknown }
            }
            pub fn from_svg(v: &str) -> Self {
                match v { $( $svg => Self::$name, )* _ => Self::Unknown }
            }
            pub fn as_str(self) -> &'static str {
                match self { $( Self::$name => $svg, )* }
            }
            pub const ALL: &'static [Mark] = &[ $( Self::$name, )* ];
        }
    };
}

marks! {
    None = 0 => "",
    Fathah = 1 => "fathah",
    Kasrah = 2 => "kasrah",
    Dammah = 3 => "dammah",
    TanwinAlFath = 4 => "tanwin_al_fath",
    TanwinAlKasr = 5 => "tanwin_al_kasr",
    TanwinAlDamm = 6 => "tanwin_al_damm",
    Shaddah = 7 => "shaddah",
    Sukun = 8 => "sukun",
    Maddah = 9 => "maddah",
    Hamzah = 10 => "hamzah",
    HamzatAlWasl = 11 => "hamzat_al_wasl",
    OmittedAlif = 12 => "omitted_alif",
    SmallWaw = 13 => "small_waw",
    SmallYaa = 14 => "small_yaa",
    SmallNoon = 15 => "small_noon",
    Dot = 16 => "dot",
    TwoDots = 17 => "two_dots",
    ThreeDots = 18 => "three_dots",
    RoundedZero = 19 => "rounded_zero",
    RectangularZero = 20 => "rectangular_zero",
    WaqfJaizMustawiAlTarafayn = 21 => "waqf_jaiz_mustawi_al_tarafayn",
    WaqfJaizWaqfAwla = 22 => "waqf_jaiz_waqf_awla",
    WaqfJaizWaslAwla = 23 => "waqf_jaiz_wasl_awla",
    WaqfLazim = 24 => "waqf_lazim",
    WaqfAlMuanaqah = 25 => "waqf_al_muanaqah",
    Saktah = 26 => "saktah",
    SmallMeem = 27 => "small_meem",
    Hizb = 28 => "hizb",
    Sajdah = 29 => "sajdah",
    SajdahMark = 30 => "sajdah_mark",
    SajdahLine = 31 => "sajdah_line",
    SeenAlQiraah = 32 => "seen_al_qiraah",
    Tashil = 33 => "tashil",
    Ishmam = 34 => "ishmam",
    Imalah = 35 => "imalah",
    WaqfMamnu = 36 => "waqf_mamnu",
    Unknown = 255 => "unknown",
}

/// Non-word groups on a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
#[derive(Default)]
pub enum DecoKind {
    AyahMark = 0,
    SurahName = 1,
    Basmalah = 2,
    DivisionMark = 3,
    SajdahMark = 4,
    PageNumber = 5,
    RunningHead = 6,
    #[default]
    Other = 255,
}

impl DecoKind {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::AyahMark,
            1 => Self::SurahName,
            2 => Self::Basmalah,
            3 => Self::DivisionMark,
            4 => Self::SajdahMark,
            5 => Self::PageNumber,
            6 => Self::RunningHead,
            _ => Self::Other,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AyahMark => "ayah-mark",
            Self::SurahName => "surah-name",
            Self::Basmalah => "basmalah",
            Self::DivisionMark => "division-mark",
            Self::SajdahMark => "sajdah-mark",
            Self::PageNumber => "page-number",
            Self::RunningHead => "running-head",
            Self::Other => "other",
        }
    }
}

/// Path flag bits.
pub const PF_EVENODD: u8 = 1;
/// Path form (`data-form`): bit1 stacked, bit2 staggered.
pub const PF_STACKED: u8 = 2;
pub const PF_STAGGERED: u8 = 4;
/// Standalone mark (hizb / sajdah sign not attached to a word).
pub const PF_STANDALONE: u8 = 8;
/// Path is a glyph instance: `op_off` is an index into `insts`, `op_len` = 0.
pub const PF_GLYPH: u8 = 16;
/// `data-duplicate`: the artwork draws this ornament twice, in place (pages 1-2).
pub const PF_DUPLICATE: u8 = 32;

/// Ayah flag bits.
pub const AF_JUZ_START: u8 = 1;
pub const AF_HIZB_START: u8 = 2;
pub const AF_RUBU_AL_HIZB_START: u8 = 4;
pub const AF_NISF_START: u8 = 8;

// ───────────────────────────── records ─────────────────────────────

/// Integer bbox in quantised page units, inclusive min / exclusive max not
/// enforced. Treat it as the rectangle `[x0, x1] × [y0, y1]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct IBox {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl IBox {
    pub const EMPTY: IBox = IBox { x0: i32::MAX, y0: i32::MAX, x1: i32::MIN, y1: i32::MIN };
    pub fn is_empty(&self) -> bool {
        self.x0 > self.x1 || self.y0 > self.y1
    }
    pub fn add_point(&mut self, x: i32, y: i32) {
        self.x0 = self.x0.min(x);
        self.y0 = self.y0.min(y);
        self.x1 = self.x1.max(x);
        self.y1 = self.y1.max(y);
    }
    pub fn union(&mut self, o: &IBox) {
        if o.is_empty() {
            return;
        }
        self.add_point(o.x0, o.y0);
        self.add_point(o.x1, o.y1);
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Header {
    pub version: u16,
    pub quant: u16,
    pub page: u16,
    /// The blank of the page box above the first printed row of this mushaf, in quant units:
    /// no page of the mushaf draws there (pages 1 and 2 apart). 0 when the file does not say.
    pub blank_top: u16,
    /// The same below the last row.
    pub blank_bottom: u16,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct LineRec {
    pub line_number: u8,
    pub first_word: u16,
    pub n_words: u16,
    pub bbox: IBox,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct AyahRec {
    pub surah: u16,
    pub ayah: u16,
    pub fragment: u8,
    pub fragments: u8,
    pub flags: u8,
    pub first_word: u16,
    pub n_words: u16,
    /// Index into decorations, or NONE_U16.
    pub ayah_mark_decoration: u16,
    /// `rubu_al_hizb` number (1..240) that starts at this ayah when any AF_*_START flag is
    /// set, else 0. juz = (rubu_al_hizb-1)/8+1, hizb = (rubu_al_hizb-1)/4+1, nisf = (rubu_al_hizb-1)/2+1.
    pub rubu_al_hizb: u16,
    pub bbox: IBox,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct WordRec {
    pub surah: u16,
    pub ayah: u16,
    pub word: u16,
    pub line_index: u16,
    pub ayah_index: u16,
    /// Index into strings, or NONE_U16: the word alone as quran-text writes it, in the encoding
    /// of the KFGQPC font. Offsets of letters and tajweed count in it.
    pub text: u16,
    /// The same word in standard Unicode, without signs.
    pub text_standard: u16,
    /// The key that search matches.
    pub search: u16,
    /// The word's signs: `signs[first_sign..first_sign + n_signs]`, in printed order.
    pub first_sign: u16,
    pub n_signs: u8,
    pub first_path: u32,
    pub n_paths: u16,
    pub bbox: IBox,
}

/// What a sign beside a word says. The numbers are those of the C ABI (`QVP_SIGN_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum SignKind {
    Division = 0,
    #[default]
    Waqf = 1,
    Sajdah = 2,
    SajdahLine = 3,
}

impl SignKind {
    pub fn from_u8(v: u8) -> Option<SignKind> {
        [Self::Division, Self::Waqf, Self::Sajdah, Self::SajdahLine].get(v as usize).copied()
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Division => "division",
            Self::Waqf => "waqf",
            Self::Sajdah => "sajdah",
            Self::SajdahLine => "sajdah_line",
        }
    }
}

/// A sign of a word: the character quran-text writes before or after the word, and the paths
/// of the page that draw it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SignRec {
    pub kind: SignKind,
    /// True when the sign is written before the word.
    pub before: bool,
    /// The sign's code point.
    pub sign: u16,
    /// The paths that draw it, `n_paths` of them from `first_path`; none when the page does
    /// not draw it. One drawn sajdah line can serve the entries of several words.
    pub first_path: u32,
    pub n_paths: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathRec {
    pub kind: PathKind,
    pub mark: Mark,
    pub family: Family,
    pub flags: u8,
    /// Origin the opcode stream's first MoveTo is relative to.
    pub ox: i32,
    pub oy: i32,
    pub op_off: u32,
    pub op_len: u32,
    pub bbox: IBox,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct DecoRec {
    pub kind: DecoKind,
    pub surah: u16,
    pub ayah: u16,
    /// Index into strings (e.g. surah Arabic name / hizb info), or NONE_U16.
    pub text: u16,
    pub first_path: u32,
    pub n_paths: u16,
    /// Line the decoration sits in (surah header, basmalah, hizb mark), or NONE_U16.
    pub line: u16,
    pub bbox: IBox,
}

/// Shared outline, stored once per page in glyph space (origin 0,0, same
/// quantisation as the page). Placed by `InstRec`s.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct GlyphRec {
    pub op_off: u32,
    pub op_len: u32,
    pub bbox: IBox,
}

/// Affine placement of a glyph: page = M · glyph (glyph coords in *units*,
/// i.e. already divided by quant).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InstRec {
    pub glyph: u16,
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub e: f32,
    pub f: f32,
}

/// Fully decoded page (owned). `ops` is the raw opcode stream.
#[derive(Clone, Debug, PartialEq)]
pub struct PageData {
    pub header: Header,
    pub lines: Vec<LineRec>,
    pub ayahs: Vec<AyahRec>,
    pub words: Vec<WordRec>,
    pub signs: Vec<SignRec>,
    pub paths: Vec<PathRec>,
    pub decorations: Vec<DecoRec>,
    pub glyphs: Vec<GlyphRec>,
    pub insts: Vec<InstRec>,
    pub ops: Vec<u8>,
    pub strings: Vec<String>,
    /// The riwayah of the text, as the first part of its mushaf's id says it (`hafs`, `duri`),
    /// or empty when the file does not say. New in 1.1: it travels after the last section,
    /// where 1.0 reads nothing.
    pub riwayah: String,
    /// The side marks the page's print mirrors.
    pub mark_hands: MarkHands,
}

/// A record after the last section of a page: a kind, its length as a varint, and its bytes.
/// A reader skips a kind it does not know.
pub const PAGE_RECORD_RIWAYAH: u8 = 1;
/// [`PageData::mark_hands`]: the length of the print's id, the id, and a byte for each mark.
pub const PAGE_RECORD_MARK_HANDS: u8 = 2;

/// In a mark's byte of [`MarkHands`]: the print mirrors the ornament above the box, left to right.
/// The bit is counted from the margin-frame drawing, not from the side of the page: set means the
/// drawing's mirror image and clear means the drawing, on odd and even pages alike.
pub const HAND_UPPER: u8 = 1;
/// The same of the ornament below the box, on a mark that has two.
pub const HAND_LOWER: u8 = 2;

/// Which side marks of a page its print draws with a mirrored ornament. It says something of that
/// print's own side mark alone, and nothing of the writing or the numbers in it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarkHands {
    /// The id of the mushaf, the style its side mark has in an ornament set.
    pub print: String,
    /// One byte for each side mark of the page from the top, a saktah's box left out:
    /// [`HAND_UPPER`] and [`HAND_LOWER`] for the ornaments mirrored from the design's drawing,
    /// none of them for those drawn as it. Empty where the page states nothing.
    pub marks: Vec<u8>,
}

// ───────────────────────────── path opcodes ─────────────────────────────

pub const OP_MOVE: u8 = 0;
pub const OP_LINE: u8 = 1;
pub const OP_QUAD: u8 = 2;
pub const OP_CUBIC: u8 = 3;
pub const OP_CLOSE: u8 = 4;

/// Absolute, quantised path command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmd {
    MoveTo(i32, i32),
    LineTo(i32, i32),
    QuadTo(i32, i32, i32, i32),
    CubicTo(i32, i32, i32, i32, i32, i32),
    Close,
}

pub fn zigzag(v: i32) -> u32 {
    ((v << 1) ^ (v >> 31)) as u32
}
pub fn unzigzag(v: u32) -> i32 {
    ((v >> 1) as i32) ^ -((v & 1) as i32)
}
pub fn write_varint(out: &mut Vec<u8>, mut v: u32) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}
pub fn read_varint(buf: &[u8], pos: &mut usize) -> Result<u32, Error> {
    let mut shift = 0;
    let mut v: u32 = 0;
    loop {
        let b = *buf.get(*pos).ok_or(Error::Truncated("varint"))?;
        *pos += 1;
        v |= ((b & 0x7f) as u32) << shift;
        if b & 0x80 == 0 {
            return Ok(v);
        }
        shift += 7;
        if shift > 28 {
            return Err(Error::Corrupt("varint too long"));
        }
    }
}

/// Encode absolute commands into a delta opcode stream relative to `(ox, oy)`.
/// Returns the bbox of all points (control points included).
pub fn encode_cmds(cmds: &[Cmd], ox: i32, oy: i32, out: &mut Vec<u8>) -> IBox {
    let (mut cx, mut cy) = (ox, oy);
    let mut bb = IBox::EMPTY;
    let mut put = |out: &mut Vec<u8>, x: i32, y: i32, cx: &mut i32, cy: &mut i32| {
        write_varint(out, zigzag(x - *cx));
        write_varint(out, zigzag(y - *cy));
        *cx = x;
        *cy = y;
        bb.add_point(x, y);
    };
    for c in cmds {
        match *c {
            Cmd::MoveTo(x, y) => {
                out.push(OP_MOVE);
                put(out, x, y, &mut cx, &mut cy);
            }
            Cmd::LineTo(x, y) => {
                out.push(OP_LINE);
                put(out, x, y, &mut cx, &mut cy);
            }
            Cmd::QuadTo(x1, y1, x, y) => {
                out.push(OP_QUAD);
                put(out, x1, y1, &mut cx, &mut cy);
                put(out, x, y, &mut cx, &mut cy);
            }
            Cmd::CubicTo(x1, y1, x2, y2, x, y) => {
                out.push(OP_CUBIC);
                put(out, x1, y1, &mut cx, &mut cy);
                put(out, x2, y2, &mut cx, &mut cy);
                put(out, x, y, &mut cx, &mut cy);
            }
            Cmd::Close => out.push(OP_CLOSE),
        }
    }
    bb
}

/// Decode an opcode stream back to absolute commands.
pub fn decode_cmds(ops: &[u8], ox: i32, oy: i32) -> Result<Vec<Cmd>, Error> {
    let mut out = Vec::with_capacity(ops.len() / 3);
    let (mut cx, mut cy) = (ox, oy);
    let mut pos = 0;
    let pt = |pos: &mut usize, cx: &mut i32, cy: &mut i32| -> Result<(i32, i32), Error> {
        let dx = unzigzag(read_varint(ops, pos)?);
        let dy = unzigzag(read_varint(ops, pos)?);
        *cx = cx.checked_add(dx).ok_or(Error::Corrupt("coordinate overflow"))?;
        *cy = cy.checked_add(dy).ok_or(Error::Corrupt("coordinate overflow"))?;
        Ok((*cx, *cy))
    };
    while pos < ops.len() {
        let op = ops[pos];
        pos += 1;
        match op {
            OP_MOVE => {
                let (x, y) = pt(&mut pos, &mut cx, &mut cy)?;
                out.push(Cmd::MoveTo(x, y));
            }
            OP_LINE => {
                let (x, y) = pt(&mut pos, &mut cx, &mut cy)?;
                out.push(Cmd::LineTo(x, y));
            }
            OP_QUAD => {
                let (x1, y1) = pt(&mut pos, &mut cx, &mut cy)?;
                let (x, y) = pt(&mut pos, &mut cx, &mut cy)?;
                out.push(Cmd::QuadTo(x1, y1, x, y));
            }
            OP_CUBIC => {
                let (x1, y1) = pt(&mut pos, &mut cx, &mut cy)?;
                let (x2, y2) = pt(&mut pos, &mut cx, &mut cy)?;
                let (x, y) = pt(&mut pos, &mut cx, &mut cy)?;
                out.push(Cmd::CubicTo(x1, y1, x2, y2, x, y));
            }
            OP_CLOSE => out.push(Cmd::Close),
            _ => return Err(Error::Corrupt("bad opcode")),
        }
    }
    Ok(out)
}

// ───────────────────────────── test support ─────────────────────────────

#[doc(hidden)]
pub mod testing;

// ───────────────────────────── errors ─────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    BadMagic,
    Bounds(&'static str),
    BadVersion(u16),
    Truncated(&'static str),
    Corrupt(&'static str),
    /// Not a letter layer: the file does not start with `QVL1`.
    NotLetterLayer,
    /// A letter layer of a version this reader does not know.
    LetterLayerVersion(u16),
    /// A letter layer built for another page: its page number, `quant`, a count or its page
    /// digest differs from the page's.
    OtherPage(&'static str),
    /// A letter layer whose bytes are damaged: its body digest differs, it is too short, or
    /// its structure breaks a rule of the format.
    Damaged(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::BadMagic => write!(f, "not this kind of file"),
            Error::Bounds(w) => write!(f, "index out of range at {w}"),
            Error::BadVersion(1) => write!(
                f,
                "page format 1 is the data of an engine before 1.0; this engine reads format {VERSION}: fetch or rebuild the page data of 1.0"
            ),
            Error::BadVersion(v) => write!(f, "unsupported QVP version {v}"),
            Error::Truncated(w) => write!(f, "truncated at {w}"),
            Error::Corrupt(w) => write!(f, "corrupt: {w}"),
            Error::NotLetterLayer => write!(f, "not a QVL letter layer"),
            Error::LetterLayerVersion(v) => write!(f, "unsupported QVL version {v}"),
            Error::OtherPage(w) => write!(f, "a letter layer for another page: {w}"),
            Error::Damaged(w) => write!(f, "damaged letter layer: {w}"),
        }
    }
}
impl std::error::Error for Error {}

// ───────────────────────────── encode ─────────────────────────────

pub fn encode(p: &PageData) -> Vec<u8> {
    codec::encode(p)
}

// ───────────────────────────── decode ─────────────────────────────

/// Decode a page. The codec checks the magic, the version, every count against its
/// section and every cross reference, so a malformed file is an error, never a panic.
pub fn decode(bytes: &[u8]) -> Result<PageData, Error> {
    codec::decode(bytes)
}

impl PageData {
    /// True when path `i` is a glyph instance. False for an index past the table.
    pub fn is_instance(&self, i: usize) -> bool {
        self.paths.get(i).is_some_and(|p| p.flags & PF_GLYPH != 0)
    }
    /// Instance record of a glyph-instance path.
    pub fn path_inst(&self, i: usize) -> Option<&InstRec> {
        let p = self.paths.get(i)?;
        if p.flags & PF_GLYPH != 0 {
            self.insts.get(p.op_off as usize)
        } else {
            None
        }
    }
    /// The bytes of one opcode run, or `Bounds` when the run leaves the stream.
    fn ops_run(&self, off: u32, len: u32, what: &'static str) -> Result<&[u8], Error> {
        let end = off.checked_add(len).ok_or(Error::Bounds(what))?;
        self.ops.get(off as usize..end as usize).ok_or(Error::Bounds(what))
    }
    /// Glyph outline commands in glyph space (quantised units).
    pub fn glyph_cmds(&self, g: usize) -> Result<Vec<Cmd>, Error> {
        let g = self.glyphs.get(g).ok_or(Error::Bounds("glyph"))?;
        decode_cmds(self.ops_run(g.op_off, g.op_len, "glyph ops")?, 0, 0)
    }
    /// Absolute page-space commands for one path. Glyph instances are
    /// transformed and re-quantised; for exact GPU rendering prefer
    /// `path_inst` + `glyph_cmds` with a canvas transform.
    pub fn path_cmds(&self, i: usize) -> Result<Vec<Cmd>, Error> {
        let p = self.paths.get(i).ok_or(Error::Bounds("path"))?;
        if let Some(inst) = self.path_inst(i) {
            let q = self.header.quant as f64;
            let m = |x: i32, y: i32| -> (i32, i32) {
                let (gx, gy) = (x as f64 / q, y as f64 / q);
                let px = inst.a as f64 * gx + inst.c as f64 * gy + inst.e as f64;
                let py = inst.b as f64 * gx + inst.d as f64 * gy + inst.f as f64;
                ((px * q).round() as i32, (py * q).round() as i32)
            };
            let cmds = self.glyph_cmds(inst.glyph as usize)?;
            return Ok(cmds
                .into_iter()
                .map(|c| match c {
                    Cmd::MoveTo(x, y) => {
                        let (x, y) = m(x, y);
                        Cmd::MoveTo(x, y)
                    }
                    Cmd::LineTo(x, y) => {
                        let (x, y) = m(x, y);
                        Cmd::LineTo(x, y)
                    }
                    Cmd::QuadTo(x1, y1, x, y) => {
                        let (x1, y1) = m(x1, y1);
                        let (x, y) = m(x, y);
                        Cmd::QuadTo(x1, y1, x, y)
                    }
                    Cmd::CubicTo(x1, y1, x2, y2, x, y) => {
                        let (x1, y1) = m(x1, y1);
                        let (x2, y2) = m(x2, y2);
                        let (x, y) = m(x, y);
                        Cmd::CubicTo(x1, y1, x2, y2, x, y)
                    }
                    Cmd::Close => Cmd::Close,
                })
                .collect());
        }
        decode_cmds(self.ops_run(p.op_off, p.op_len, "path ops")?, p.ox, p.oy)
    }
}

impl PageData {
    /// Put the opcode stream in the order the codec writes it: every inline path's run
    /// in path order, then every glyph outline in glyph order. The converter appends a
    /// glyph outline the moment it first sees one, so a freshly built page interleaves
    /// them; the codec reconstructs the canonical order, and `decode(encode(p)) == p`
    /// only holds for a page already in it.
    pub fn canonicalize_ops(&mut self) {
        let mut ops = Vec::with_capacity(self.ops.len());
        for p in self.paths.iter_mut() {
            if p.flags & PF_GLYPH != 0 {
                continue;
            }
            let run = &self.ops[p.op_off as usize..(p.op_off + p.op_len) as usize];
            let off = ops.len() as u32;
            ops.extend_from_slice(run);
            p.op_off = off;
        }
        for g in self.glyphs.iter_mut() {
            let run = &self.ops[g.op_off as usize..(g.op_off + g.op_len) as usize];
            let off = ops.len() as u32;
            ops.extend_from_slice(run);
            g.op_off = off;
        }
        self.ops = ops;
    }
}

/// Format quantised commands as an SVG `d` string (exact decimals, trimmed).
pub fn svg_path_d(cmds: &[Cmd], quant: u16) -> String {
    use std::fmt::Write;
    fn num(v: i32, quant: u16, out: &mut String) {
        // A quant of 0 is rejected at decode; a page built in memory still must not divide by it.
        let q = (quant as u32).max(1);
        let a = v.unsigned_abs();
        if v < 0 {
            out.push('-');
        }
        write!(out, "{}", a / q).unwrap();
        let fp = a % q;
        if fp != 0 {
            let digits = (quant as f64).log10().ceil() as usize;
            let s = format!("{fp:0digits$}");
            out.push('.');
            out.push_str(s.trim_end_matches('0'));
        }
    }
    let mut d = String::new();
    let pt = |d: &mut String, x: i32, y: i32| {
        num(x, quant, d);
        d.push(' ');
        num(y, quant, d);
    };
    for c in cmds {
        match *c {
            Cmd::MoveTo(x, y) => {
                d.push('M');
                pt(&mut d, x, y);
            }
            Cmd::LineTo(x, y) => {
                d.push('L');
                pt(&mut d, x, y);
            }
            Cmd::QuadTo(x1, y1, x, y) => {
                d.push('Q');
                pt(&mut d, x1, y1);
                d.push(' ');
                pt(&mut d, x, y);
            }
            Cmd::CubicTo(x1, y1, x2, y2, x, y) => {
                d.push('C');
                pt(&mut d, x1, y1);
                d.push(' ');
                pt(&mut d, x2, y2);
                d.push(' ');
                pt(&mut d, x, y);
            }
            Cmd::Close => d.push('Z'),
        }
    }
    d
}

/// Mark taxonomy category (`mark-taxonomy` v2 of the quran-svg pipeline).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Category {
    None = 0,
    Harakah = 1,
    Tanwin = 2,
    LetterDot = 3,
    Orthographic = 4,
    Dabt = 5,
    Waqf = 6,
    ReadingSign = 7,
    Standalone = 8,
}

impl Category {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Harakah,
            2 => Self::Tanwin,
            3 => Self::LetterDot,
            4 => Self::Orthographic,
            5 => Self::Dabt,
            6 => Self::Waqf,
            7 => Self::ReadingSign,
            8 => Self::Standalone,
            _ => Self::None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Harakah => "harakah",
            Self::Tanwin => "tanwin",
            Self::LetterDot => "letter_dot",
            Self::Orthographic => "orthographic",
            Self::Dabt => "dabt",
            Self::Waqf => "waqf",
            Self::ReadingSign => "reading_sign",
            Self::Standalone => "standalone",
        }
    }
}

impl Mark {
    pub fn category(self) -> Category {
        use Mark::*;
        match self {
            Fathah | Kasrah | Dammah | Sukun | Shaddah => Category::Harakah,
            TanwinAlFath | TanwinAlKasr | TanwinAlDamm => Category::Tanwin,
            Dot | TwoDots | ThreeDots => Category::LetterDot,
            Hamzah | HamzatAlWasl | OmittedAlif | Maddah | SmallWaw | SmallYaa | SmallNoon => Category::Orthographic,
            RoundedZero | RectangularZero | SmallMeem => Category::Dabt,
            WaqfJaizMustawiAlTarafayn
            | WaqfJaizWaslAwla
            | WaqfJaizWaqfAwla
            | WaqfLazim
            | WaqfAlMuanaqah
            | WaqfMamnu => Category::Waqf,
            Saktah | SeenAlQiraah | Imalah | Ishmam | Tashil => Category::ReadingSign,
            SajdahMark | SajdahLine | Sajdah | Hizb => Category::Standalone,
            None | Unknown => Category::None,
        }
    }
}

/// Bbox of a command list (control points included).
pub fn cmds_bbox(cmds: &[Cmd]) -> IBox {
    let mut bb = IBox::EMPTY;
    for c in cmds {
        match *c {
            Cmd::MoveTo(x, y) | Cmd::LineTo(x, y) => bb.add_point(x, y),
            Cmd::QuadTo(a, b, x, y) => {
                bb.add_point(a, b);
                bb.add_point(x, y)
            }
            Cmd::CubicTo(a, b, c2, d, x, y) => {
                bb.add_point(a, b);
                bb.add_point(c2, d);
                bb.add_point(x, y)
            }
            Cmd::Close => {}
        }
    }
    bb
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varint_roundtrip() {
        for v in [0i32, 1, -1, 63, -64, 64, 8191, -8192, 1 << 20, -(1 << 20), i32::MAX / 2, i32::MIN / 2] {
            let mut b = Vec::new();
            write_varint(&mut b, zigzag(v));
            let mut pos = 0;
            assert_eq!(unzigzag(read_varint(&b, &mut pos).unwrap()), v);
            assert_eq!(pos, b.len());
        }
    }

    #[test]
    fn cmds_roundtrip() {
        let cmds = vec![
            Cmd::MoveTo(1000, -2000),
            Cmd::LineTo(1010, -2005),
            Cmd::QuadTo(1020, -2010, 1030, -2000),
            Cmd::CubicTo(1, 2, 3, 4, 5, 6),
            Cmd::Close,
            Cmd::MoveTo(0, 0),
            Cmd::Close,
        ];
        let mut ops = Vec::new();
        let bb = encode_cmds(&cmds, 1000, -2000, &mut ops);
        assert_eq!(decode_cmds(&ops, 1000, -2000).unwrap(), cmds);
        assert_eq!(bb, IBox { x0: 0, y0: -2010, x1: 1030, y1: 6 });
    }

    #[test]
    fn a_delta_that_overflows_is_corrupt_not_a_panic() {
        let mut ops = vec![OP_MOVE];
        write_varint(&mut ops, zigzag(1));
        write_varint(&mut ops, zigzag(0));
        assert_eq!(decode_cmds(&ops, i32::MAX, 0), Err(Error::Corrupt("coordinate overflow")));
        let mut ops = vec![OP_LINE];
        write_varint(&mut ops, zigzag(0));
        write_varint(&mut ops, zigzag(i32::MIN));
        assert_eq!(decode_cmds(&ops, 0, -1), Err(Error::Corrupt("coordinate overflow")));
    }

    /// One word of one inline path, one ayah-mark decoration, one glyph outline placed
    /// once: every table has a record, so every cross reference can be broken.
    fn sample_page() -> PageData {
        let mut ops = Vec::new();
        let cmds = [Cmd::MoveTo(500, 600), Cmd::LineTo(700, 800), Cmd::Close];
        let bb = encode_cmds(&cmds, 500, 600, &mut ops);
        let p = PageData {
            header: Header {
                version: VERSION,
                quant: 100,
                page: 7,
                blank_top: 0,
                blank_bottom: 0,
                width: 345.0,
                height: 550.0,
            },
            lines: vec![LineRec { line_number: 1, first_word: 0, n_words: 1, bbox: bb }],
            ayahs: vec![AyahRec {
                surah: 2,
                ayah: 3,
                fragment: 1,
                fragments: 1,
                flags: AF_RUBU_AL_HIZB_START,
                first_word: 0,
                n_words: 1,
                ayah_mark_decoration: 0,
                rubu_al_hizb: 5,
                bbox: bb,
            }],
            signs: vec![SignRec { kind: SignKind::Waqf, before: false, sign: 0x6D6, first_path: 0, n_paths: 1 }],
            words: vec![WordRec {
                surah: 2,
                ayah: 3,
                word: 1,
                line_index: 0,
                ayah_index: 0,
                text: 0,
                text_standard: 0,
                search: 0,
                first_sign: 0,
                n_signs: 1,
                first_path: 0,
                n_paths: 1,
                bbox: bb,
            }],
            paths: vec![
                PathRec {
                    kind: PathKind::Body,
                    mark: Mark::None,
                    family: Family::None,
                    flags: PF_EVENODD,
                    ox: 500,
                    oy: 600,
                    op_off: 0,
                    op_len: ops.len() as u32,
                    bbox: bb,
                },
                PathRec {
                    kind: PathKind::AyahMarkOrnament,
                    mark: Mark::None,
                    family: Family::None,
                    flags: 0,
                    ox: 500,
                    oy: 600,
                    op_off: 0,
                    op_len: ops.len() as u32,
                    bbox: bb,
                },
            ],
            decorations: vec![DecoRec {
                kind: DecoKind::AyahMark,
                surah: 2,
                ayah: 3,
                text: NONE_U16,
                first_path: 1,
                n_paths: 1,
                line: 0,
                bbox: bb,
            }],
            glyphs: vec![GlyphRec { op_off: 0, op_len: ops.len() as u32, bbox: bb }],
            insts: vec![InstRec { glyph: 0, a: 2.0, b: 0.0, c: 0.0, d: 2.0, e: 10.0, f: 20.0 }],
            ops,
            strings: vec!["ذَٰلِكَ".to_owned()],
            riwayah: String::new(),
            mark_hands: Default::default(),
        };
        let mut p = p;
        p.paths.push(PathRec {
            kind: PathKind::AyahMarkOrnament,
            mark: Mark::None,
            family: Family::None,
            flags: PF_GLYPH,
            ox: 0,
            oy: 0,
            op_off: 0,
            op_len: 0,
            bbox: bb,
        });
        // `encode` expects converter-shaped input: one contiguous run per path.
        p.canonicalize_ops();
        p
    }

    #[test]
    fn page_roundtrip() {
        let p = sample_page();
        let bytes = encode(&p);
        let q = decode(&bytes).unwrap();
        assert_eq!(p, q);
        assert_eq!(decode(b"QVP1\x09\x00xx").unwrap_err(), Error::BadVersion(9));
        // instance: shared ops decode at glyph origin (0,0) → page (10,20) → quantised 1000,2000
        assert_eq!(q.path_cmds(2).unwrap()[0], Cmd::MoveTo(1000, 2000));
        assert_eq!(q.path_cmds(0).unwrap(), [Cmd::MoveTo(500, 600), Cmd::LineTo(700, 800), Cmd::Close]);
        assert!(matches!(decode(&bytes[..bytes.len() - 3]), Err(Error::Truncated(_))));
        assert_eq!(decode(b"nope").unwrap_err(), Error::BadMagic);
    }

    /// The riwayah stands after the last section, where a 1.0 reader reads nothing.
    #[test]
    fn a_page_states_its_riwayah_in_a_record_after_its_sections() {
        let plain = encode(&sample_page());
        let mut p = sample_page();
        p.riwayah = "duri".into();
        let bytes = encode(&p);
        // the last section ends with the list, one record of kind 1, and the record follows
        assert_eq!(bytes[bytes.len() - 8..], *b"\x01\x01\x01\x04duri");
        assert_eq!(bytes.len(), plain.len() + 8);
        assert_eq!(decode(&bytes).unwrap(), p);
        // a record of a kind this reader does not know is skipped, a cut one is an error
        let mut more = bytes.clone();
        more.extend_from_slice(&[200, 2, 0, 0]);
        assert_eq!(decode(&more).unwrap(), p);
        assert_eq!(decode(&bytes[..bytes.len() - 1]).unwrap_err(), Error::Truncated("record"));
    }

    #[test]
    fn a_cut_page_never_passes_for_a_page_without_its_records() {
        let mut p = sample_page();
        p.riwayah = "duri".into();
        p.mark_hands = MarkHands { print: "m-1".into(), marks: vec![0, HAND_UPPER] };
        let bytes = encode(&p);
        for n in 0..bytes.len() {
            assert!(decode(&bytes[..n]).is_err(), "a prefix of {n} bytes loaded");
        }
        // a 1.0 file has no list and no record, and one written before the list has records alone
        let plain = encode(&sample_page());
        assert_eq!(decode(&plain).unwrap(), sample_page());
        let mut unlisted = plain.clone();
        unlisted.extend_from_slice(b"\x01\x04duri");
        assert_eq!(decode(&unlisted).unwrap().riwayah, "duri");
    }

    #[test]
    fn a_page_says_which_side_marks_are_mirrored_in_a_record_of_its_own() {
        let plain = encode(&sample_page());
        let mut p = sample_page();
        p.mark_hands = MarkHands { print: "m-1".into(), marks: vec![0, HAND_UPPER | HAND_LOWER] };
        let bytes = encode(&p);
        assert_eq!(bytes[bytes.len() - 10..], *b"\x01\x02\x02\x06\x03m-1\x00\x03");
        assert_eq!(bytes.len(), plain.len() + 10);
        assert_eq!(decode(&bytes).unwrap(), p);
        assert_eq!(decode(&bytes[..bytes.len() - 1]).unwrap_err(), Error::Truncated("record"));
        // an id longer than its record is an error
        let mut cut = plain.clone();
        cut.extend_from_slice(b"\x02\x02\x09m");
        assert_eq!(decode(&cut).unwrap_err(), Error::Truncated("mark hands"));
        // "as drawn" is said too; only a page with nothing to say has no record
        p.mark_hands.marks = vec![0, 0];
        assert_eq!(decode(&encode(&p)).unwrap(), p);
        p.mark_hands = MarkHands::default();
        assert_eq!(encode(&p), plain);
    }

    /// Encode a page with one field broken and name the error the decoder returns.
    fn decoded_with(change: impl FnOnce(&mut PageData)) -> Result<PageData, Error> {
        let mut p = sample_page();
        change(&mut p);
        decode(&encode(&p))
    }

    #[test]
    fn a_dangling_index_is_bounds_not_a_panic() {
        assert_eq!(decoded_with(|p| p.words[0].text = 7).unwrap_err(), Error::Bounds("word text"));
        assert_eq!(decoded_with(|p| p.words[0].n_paths = 9).unwrap_err(), Error::Bounds("word paths"));
        assert_eq!(decoded_with(|p| p.words[0].line_index = 1).unwrap_err(), Error::Bounds("word line"));
        assert_eq!(decoded_with(|p| p.words[0].ayah_index = 3).unwrap_err(), Error::Bounds("word ayah"));
        assert_eq!(decoded_with(|p| p.lines[0].n_words = 2).unwrap_err(), Error::Bounds("line words"));
        assert_eq!(decoded_with(|p| p.ayahs[0].n_words = 2).unwrap_err(), Error::Bounds("ayah words"));
        assert_eq!(
            decoded_with(|p| p.ayahs[0].ayah_mark_decoration = 1).unwrap_err(),
            Error::Bounds("ayah decoration")
        );
        assert_eq!(decoded_with(|p| p.decorations[0].first_path = 3).unwrap_err(), Error::Bounds("decoration paths"));
        assert_eq!(decoded_with(|p| p.decorations[0].n_paths = 0).unwrap_err(), Error::Bounds("decoration paths"));
        assert_eq!(decoded_with(|p| p.decorations[0].line = 4).unwrap_err(), Error::Bounds("decoration line"));
        assert_eq!(decoded_with(|p| p.decorations[0].text = 1).unwrap_err(), Error::Bounds("decoration text"));
        assert_eq!(decoded_with(|p| p.paths[2].op_off = 1).unwrap_err(), Error::Bounds("path instance"));
        assert_eq!(decoded_with(|p| p.insts[0].glyph = 1).unwrap_err(), Error::Bounds("instance glyph"));
        // The absent marker stays legal everywhere it is allowed.
        decoded_with(|p| {
            p.words[0].text = NONE_U16;
            p.ayahs[0].ayah_mark_decoration = NONE_U16;
            p.decorations[0].line = NONE_U16;
        })
        .unwrap();
    }

    #[test]
    fn a_zero_quant_is_corrupt() {
        let mut bytes = encode(&sample_page());
        bytes[6] = 0;
        bytes[7] = 0;
        assert_eq!(decode(&bytes).unwrap_err(), Error::Corrupt("quant"));
        assert_eq!(svg_path_d(&[Cmd::MoveTo(150, -250)], 0), "M150 -250");
    }

    #[test]
    fn a_count_past_its_section_is_truncated_before_it_is_allocated() {
        let mut bytes = encode(&sample_page());
        bytes[28..32].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(decode(&bytes).unwrap_err(), Error::Truncated("tables"));
        let mut bytes = encode(&sample_page());
        bytes[24..26].copy_from_slice(&u16::MAX.to_le_bytes());
        assert_eq!(decode(&bytes).unwrap_err(), Error::Truncated("tables"));
    }

    #[test]
    fn every_prefix_of_a_page_is_an_error() {
        let bytes = encode(&sample_page());
        for n in 0..bytes.len() {
            assert!(decode(&bytes[..n]).is_err(), "a prefix of {n} bytes decoded");
        }
    }

    #[test]
    fn single_byte_mutations_decode_or_fail_without_panic() {
        let clean = encode(&sample_page());
        testing::each_mutation(&clean, 20_000, |at, value, bytes| {
            let result = std::panic::catch_unwind(|| decode(bytes).map(|_| ()));
            assert!(result.is_ok(), "byte {at} set to {value:#04x} panicked the decoder");
        });
    }

    #[test]
    fn a_coordinate_outside_the_envelope_is_corrupt() {
        let far = COORD_LIMIT as i32;
        let mut p = sample_page();
        let mut ops = Vec::new();
        let bb = encode_cmds(&[Cmd::MoveTo(far, 0), Cmd::LineTo(far + 1, 1)], far, 0, &mut ops);
        p.paths[0] = PathRec { ox: far, oy: 0, op_off: 0, op_len: ops.len() as u32, bbox: bb, ..p.paths[0] };
        p.paths[1] = PathRec { op_off: 0, op_len: 0, ..p.paths[1] };
        p.glyphs[0] = GlyphRec { op_off: 0, op_len: 0, ..p.glyphs[0] };
        p.ops = ops;
        assert_eq!(decode(&encode(&p)).unwrap_err(), Error::Corrupt("coordinate range"));
        let mut p = sample_page();
        p.paths[2].bbox = IBox { x0: -far, y0: 0, x1: 0, y1: 0 };
        assert_eq!(decode(&encode(&p)).unwrap_err(), Error::Corrupt("inst bbox"));
    }
}
