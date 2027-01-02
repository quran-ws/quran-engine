//! QVO2: an ornament set. The ayah medallions, surah bands, page borders and margin frames of
//! other printed mushafs and fonts, and the running heads, page numbers and margin marks
//! printed around them, converted from the `quran-ws/quran-assets` catalogue so the engine can
//! dress a page in them without an XML parser at runtime.
//!
//! One file holds many ornaments. An ornament carries its kind, style, lineage, riwayah,
//! licence, palette and one asset. A page border and a margin frame have no drawing of their
//! own: they carry the pieces they are put together from ([`Border`], [`MarginFrame`]). A
//! lettering carries its labels ([`Lettering`]).
//!
//! Outlines are in the asset's own units, quantised by the ornament's `quant`. Placement is
//! the engine's job, not the file's.
use crate::{cmds_bbox, decode_cmds, encode_cmds, read_varint, unzigzag, write_varint, zigzag, Cmd, Error, IBox};

/// The lettering the mushafs with page data print their labels in: their own page frames name it.
/// Labels are drawn in it when no worn frame names one.
pub const PAGE_LETTERING: &str = "hafs-kfgqpc-1441";

/// The mushafs whose own page frame names a lettering of another id, as quran-assets has them. A
/// set that lacks the frame still draws their labels as one that holds it.
pub const FRAME_LETTERINGS: &[(&str, &str)] = &[
    ("qalun-kfgqpc-1441", "qalun-kfgqpc-1443"),
    ("shubah-kfgqpc-1442", "shubah-kfgqpc-1443"),
    ("susi-kfgqpc-1437", "duri-kfgqpc-1443"),
    ("warsh-kfgqpc-1440", "warsh-kfgqpc-1442"),
];

pub const ORNAMENTS_MAGIC: &[u8; 4] = b"QVO2";
/// 1/1000 of an asset unit, for an asset about 100 units tall and for a label in points.
pub const ORNAMENT_QUANT: u16 = 1000;
/// No gradient: an outline is painted in its part's colour.
pub const NO_GRADIENT: u32 = u32::MAX;

/// Which piece of page furniture an ornament replaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OrnamentKind {
    /// The ring around an ayah number (`ayah-markers` in the catalogue).
    AyahMark = 0,
    /// The band a surah name is printed in (`surah-headers`).
    SurahHeader = 1,
    /// The border around the text area (`page-frames`).
    PageFrame = 2,
    /// The ornament around the words of a mark in the margin (`margin-frames`).
    MarginFrame = 3,
    /// The labels printed around the text: running heads, page number and margin marks
    /// (`label_layouts`).
    Lettering = 4,
    /// The decorated frame of the two opening pages (`opening-frames`). It comes in a file of
    /// its own, one for each style.
    OpeningFrame = 5,
}

impl OrnamentKind {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::AyahMark),
            1 => Some(Self::SurahHeader),
            2 => Some(Self::PageFrame),
            3 => Some(Self::MarginFrame),
            4 => Some(Self::Lettering),
            5 => Some(Self::OpeningFrame),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AyahMark => "ayah_mark",
            Self::SurahHeader => "surah_header",
            Self::PageFrame => "page_frame",
            Self::MarginFrame => "margin_frame",
            Self::Lettering => "lettering",
            Self::OpeningFrame => "opening_frame",
        }
    }
    /// The catalogue's name for the same thing.
    pub fn catalog_type(self) -> &'static str {
        match self {
            Self::AyahMark => "ayah-markers",
            Self::SurahHeader => "surah-headers",
            Self::PageFrame => "page-frames",
            Self::MarginFrame => "margin-frames",
            Self::Lettering => "label_layouts",
            Self::OpeningFrame => "opening-frames",
        }
    }
    pub const ALL: [OrnamentKind; 6] =
        [Self::AyahMark, Self::SurahHeader, Self::PageFrame, Self::MarginFrame, Self::Lettering, Self::OpeningFrame];
}

/// Where the artwork came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Lineage {
    /// Traced from a scan of a printed mushaf.
    Scan = 0,
    /// Taken from a glyph of a font.
    Font = 1,
    /// Taken from the outlines of the publisher's own page files.
    Vector = 2,
}

impl Lineage {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Scan),
            1 => Some(Self::Font),
            2 => Some(Self::Vector),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Scan => "scan",
            Self::Font => "font",
            Self::Vector => "vector",
        }
    }
}

/// One printed colour of a design. Every outline belongs to exactly one.
///
/// `slot` is the transparent window the design leaves for the thing it frames. It has
/// no colour of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub name: String,
    /// 0xRRGGBBAA; alpha 0 when the design leaves it open.
    pub color: u32,
    /// Painted as a stroke rather than a fill (the `line` part).
    pub stroke: bool,
}

pub const OPF_EVENODD: u8 = 1;
pub const OPF_STROKE: u8 = 2;
/// The outline is painted with a gradient: [`OrnamentPath::gradient`] names it.
pub const OPF_GRADIENT: u8 = 4;
/// The outline is another outline of the set seen in a mirror: it has that one's opcodes and
/// its own part and paint. [`OrnamentPath::mirror`] places the mirror.
pub const OPF_MIRRORED: u8 = 8;

/// One outline of an asset, in the asset's own units, quantised.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrnamentPath {
    /// Index into [`Ornament::parts`].
    pub part: u16,
    /// The layer of a piece of a border or a margin frame, bottom first. Equal layers of all the
    /// pieces are drawn as one shape, so no joint shows. 0 for every other asset.
    pub layer: u16,
    pub flags: u8,
    /// Stroke width in quantised asset units (0 when filled).
    pub stroke_width: i32,
    /// Index into [`OrnamentSet::gradients`], or [`NO_GRADIENT`].
    pub gradient: u32,
    pub op_off: u32,
    pub op_len: u32,
    /// With [`OPF_MIRRORED`], a point of the opcodes at `x` stands at `mirror - x`, in quantised
    /// units. 0 otherwise.
    pub mirror: i32,
    pub bbox: IBox,
}

/// How a gradient spreads its colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum GradientKind {
    /// Along the line from (0, 0) to (1, 0).
    Linear = 0,
    /// From (0, 0) out to the circle of radius 1.
    Radial = 1,
}

impl GradientKind {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Linear),
            1 => Some(Self::Radial),
            _ => None,
        }
    }
}

/// One colour of a gradient and where it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct GradientStop {
    /// 0 to 1, never less than the stop before it.
    pub offset: f32,
    /// 0xRRGGBBAA
    pub color: u32,
}

/// The shading of one outline. `matrix` puts the unit line or the unit circle on the asset.
#[derive(Clone, Debug, PartialEq)]
pub struct Gradient {
    pub kind: GradientKind,
    /// `a, b, c, d, e, f` of an SVG matrix, in asset units. Always invertible.
    pub matrix: [f32; 6],
    pub stops: Vec<GradientStop>,
}

/// A run of outlines in the set's pool.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outlines {
    pub first: u32,
    pub count: u32,
}

impl Outlines {
    /// The indices of the outlines, in drawing order.
    pub fn range(&self) -> std::ops::Range<u32> {
        self.first..self.first.saturating_add(self.count)
    }
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
}

/// A drawing with its own viewBox, and the window it leaves open.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Asset {
    /// `x, y, w, h` of the viewBox, in asset units (not quantised).
    pub view_box: [f32; 4],
    /// The catalogue's slot: the number box or the name box, in the same units.
    pub slot: Option<[f32; 4]>,
    pub outlines: Outlines,
}

impl Asset {
    pub fn width(&self) -> f32 {
        self.view_box[2]
    }
    pub fn height(&self) -> f32 {
        self.view_box[3]
    }
    /// The centre of the slot, or of the viewBox when the asset has no slot.
    pub fn slot_center(&self) -> (f32, f32) {
        let b = self.slot.unwrap_or(self.view_box);
        (b[0] + b[2] / 2.0, b[1] + b[3] / 2.0)
    }
}

/// What a page border is put together from, and the lengths that takes.
///
/// A piece is drawn for the top side: x runs along the side from the page's corner and y runs
/// into the page, both from the outer line. Every other side is a mirror image of it, so one
/// drawing makes the four sides and the four corners.
///
/// A side is a whole number of repeats between two corners. The ornament never stretches:
/// a page of another shape takes other counts, and the engine leaves the rest blank.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Border {
    /// From the corner to the axis of the first flower.
    pub axis: f32,
    /// From flower to flower.
    pub repeat: f32,
    /// The same for the shorter edge, or 0 when the design has none.
    pub repeat_short: f32,
    /// How deep the border goes into the page.
    pub inset: f32,
    /// How far the artwork stands out over the outer line.
    pub outset: f32,
    /// Outer line to outer line across the printed page.
    pub width: f32,
    pub corner: Outlines,
    /// The flower between two edges.
    pub joint: Outlines,
    pub edge: Outlines,
    pub edge_short: Outlines,
    /// Places for labels inside the border. Only some designs have them.
    pub plaque: Option<Plaque>,
    /// The filled layers that line art keeps, beside the pen lines: solid shapes in the ink.
    pub line_layers: Vec<u16>,
    /// The part the border is mostly painted in, an index into [`Ornament::parts`]. The marks
    /// in the margin beside the border take its colour, much lighter.
    pub ground: u16,
    /// The style of the lettering printed with this border, or empty.
    pub lettering: String,
    /// The lettering of this border's own print, where [`Border::lettering`] keeps another for
    /// readers of 1.0; empty otherwise. New in 1.1, in a section at the end of the file.
    pub own_lettering: String,
    /// The height of the print's frame against its pieces put together at the printed counts.
    /// The pieces are drawn that much taller; 0 stands for 1. New in 1.1, in a section at the end
    /// of the file.
    pub tall: f32,
    /// The sides as the print has them on its own pages. New in 1.1, in a section at the end
    /// of the file.
    pub printed: Option<Box<PrintedFrame>>,
    /// The pieces of its own that a design has besides these. Most designs have none.
    pub units: Option<Units>,
    /// On the left pages, those of an even page number, the whole frame is the mirror image of
    /// what it is on the right ones. New in 1.1, in a section at the end of the file.
    pub left_mirrored: bool,
}

/// A frame as its own mushaf prints it: the links of its sides, and where it stands around the
/// text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PrintedFrame {
    /// The links of the top side and of the bottom one, from left to right.
    pub top: Vec<Step>,
    pub bottom: Vec<Step>,
    /// The links of each upright side, from the top down.
    pub side: Vec<Step>,
    /// Where the frame stands on the pages of its mushaf, `None` where nobody measured it.
    pub place: Option<PrintedPlace>,
    /// The edges the print turns. New in 1.1, in a section of its own.
    pub turned: Turned,
}

/// The edges of a printed frame that are drawn the other way round along their side: positions
/// over the links of each side, from 0, the top and bottom ones from the left, the left and
/// right ones from the top.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Turned {
    pub top: Vec<u16>,
    pub right: Vec<u16>,
    pub bottom: Vec<u16>,
    pub left: Vec<u16>,
}

/// Where a printed frame stands, in page units. A page belongs to the mushaf when it has this
/// size and states this blank above its first row and below its last.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PrintedPlace {
    /// Width and height of a page.
    pub size: [f32; 2],
    pub blank: [f32; 2],
    /// `x, y, width, height` of the frame's whole drawing on a right page, and on a left one.
    pub right: [f32; 4],
    pub left: [f32; 4],
    /// The width of the surah header, or 0 for the width of the text column.
    pub band: f32,
}

impl Border {
    /// How much taller than its pieces the frame is drawn: [`Border::tall`], or 1.
    pub fn height_scale(&self) -> f32 {
        if self.tall > 0.0 {
            self.tall
        } else {
            1.0
        }
    }
}

/// One link of a side, between its two corners, as a file names it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Edge,
    EdgeShort,
    /// A plaque of this printed length.
    Plaque(f32),
    /// An index into [`Units::units`].
    Unit(u8),
}

/// A piece with a name of its own, and what stands differently beside it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Unit {
    pub outlines: Outlines,
    /// How much of a side it takes.
    pub length: f32,
    /// How far it stands out over the outer line.
    pub out: f32,
    /// The joint beside it, drawn with the piece on its right.
    pub joint: Option<Outlines>,
    /// The end of a plaque that has this piece beyond its joint, and that plaque's lines.
    pub end: Option<Outlines>,
    pub bar: Option<Outlines>,
    /// The place for a label inside it: `x0, y0, x1, y1` in the units of the piece.
    pub text: Option<[f32; 4]>,
}

/// A top side and the bottom side that goes with it, from left to right.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub top: Vec<Step>,
    pub bottom: Vec<Step>,
}

/// What a design with pieces of its own adds to a [`Border`].
///
/// With a `rail`, the sides are no repeating tile: `rows` and `sides` are all the sides there
/// are, shortest first, a side has no joints, and the rail is its straight lines, one piece
/// [`BAR_LENGTH`] long that is stretched from corner to corner. Without a rail, `rows` are the
/// sides as the print has them, which the plaques of a page can take as they are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Units {
    pub units: Vec<Unit>,
    pub rail: Outlines,
    /// [`Border::axis`] of the upright sides, 0 when they have the top's.
    pub axis_side: f32,
    /// [`Border::repeat`] of the upright sides, 0 when they have the top's.
    pub repeat_side: f32,
    /// The edge and the joint of the upright sides, empty when they have the top's.
    pub edge_side: Outlines,
    pub joint_side: Outlines,
    pub rows: Vec<Row>,
    pub sides: Vec<Vec<Step>>,
}

impl Units {
    fn runs_mut(&mut self) -> Vec<&mut Outlines> {
        let mut out = vec![&mut self.rail, &mut self.edge_side, &mut self.joint_side];
        for u in &mut self.units {
            out.push(&mut u.outlines);
            out.extend([&mut u.joint, &mut u.end, &mut u.bar].into_iter().flatten());
        }
        out
    }
    fn runs(&self) -> Vec<Outlines> {
        let mut out = vec![self.rail, self.edge_side, self.joint_side];
        for u in &self.units {
            out.push(u.outlines);
            out.extend([u.joint, u.end, u.bar].into_iter().flatten());
        }
        out
    }
}

impl Border {
    /// Whether labels stand inside the border: in its plaques, or in places its own pieces have.
    pub fn has_label_places(&self) -> bool {
        self.plaque.is_some() || self.units.iter().any(|u| u.units.iter().any(|u| u.text.is_some()))
    }

    /// The sides listed for a design whose sides are no repeating tile.
    pub fn listed(&self) -> Option<&Units> {
        self.units.as_ref().filter(|u| !u.rail.is_empty())
    }
}

/// A place for a label inside a border. It takes the length it is given: two ends, one the
/// mirror image of the other, and a run of straight lines between them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plaque {
    /// The length of one end.
    pub end: f32,
    /// The shortest plaque the ends allow.
    pub least: f32,
    /// The printed length of a plaque for a name, and of one for a page number.
    pub name: f32,
    pub number: f32,
    /// The place for the text: how far it stays off both ends, then its top and bottom.
    pub text: [f32; 3],
    /// How far a side with a plaque stands out over the outer line.
    pub outset: f32,
    pub start: Outlines,
    /// The straight lines, [`BAR_LENGTH`] units long.
    pub bar: Outlines,
}

/// The length the straight lines of a plaque and of a margin frame are drawn at. They are the
/// only pieces that are ever stretched, and they are stretched along themselves.
pub const BAR_LENGTH: f32 = 10.0;

/// What a margin frame is put together from, and the lengths that takes. It is the ornament
/// around the words of a mark in the margin.
///
/// It is drawn upright: x = 0 is its axis, and y = 0 the tip of its cap. Straight lines run down
/// from the cap, as far as the words need, to a foot or to a second cap, turned over.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarginFrame {
    /// Across the widest part of the artwork.
    pub width: f32,
    /// From the tip of the cap to the straight lines, and from them to the end of the foot.
    pub cap_length: f32,
    pub foot_length: f32,
    /// The place for the words: half its width, then how far it stays off the tip of a cap and
    /// off the end of the foot.
    pub text: [f32; 3],
    pub cap: Outlines,
    /// The straight lines, [`BAR_LENGTH`] units long.
    pub bar: Outlines,
    pub foot: Outlines,
    /// The filled layers that line art keeps, beside the pen lines: solid shapes in the ink.
    pub line_layers: Vec<u16>,
    /// The windows of a frame with two ends, where a print has drawings of its own for them.
    /// New in 1.1: it travels in a section at the end of the file, which 1.0 does not read.
    pub window: Option<Box<MarginWindow>>,
    /// The marks its print sets in a box with no ornament, one bit a [`MarkKind`]: the foot
    /// closes the box at both ends. New in 1.1, in a section like `window`.
    pub boxed: u16,
    /// As [`Border::own_lettering`], for a mushaf that has this frame and no border.
    pub own_lettering: String,
    /// The plate its print sets a saktah in. New in 1.1, in a section like `window`.
    pub plate: Option<Box<SaktahPlate>>,
}

/// The plate a print sets a saktah in: a cap, straight lines and a foot, as a [`MarginFrame`]
/// has them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SaktahPlate {
    pub width: f32,
    pub cap_length: f32,
    pub foot_length: f32,
    pub text: [f32; 3],
    pub cap: Outlines,
    pub bar: Outlines,
    pub foot: Outlines,
    pub line_layers: Vec<u16>,
}

impl MarginFrame {
    /// The plate as a frame of its own, where the print has one.
    pub fn plate_frame(&self) -> Option<MarginFrame> {
        let p = self.plate.as_deref()?.clone();
        Some(MarginFrame {
            width: p.width,
            cap_length: p.cap_length,
            foot_length: p.foot_length,
            text: p.text,
            cap: p.cap,
            bar: p.bar,
            foot: p.foot,
            line_layers: p.line_layers,
            window: None,
            boxed: 0,
            own_lettering: String::new(),
            plate: None,
        })
    }
}

/// What a margin frame with two ends is drawn from, where its print does not close it with two
/// plain caps: a rounded window between two caps of another drawing, and a round one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarginWindow {
    /// Where the straight lines leave `cap2`, from its tip.
    pub join: f32,
    /// How far the words stay off the tips of the two `cap2`.
    pub end: f32,
    /// The free place in the round window: half its width, and its height.
    pub ring_place: [f32; 2],
    /// The printed length of the frame with the round window.
    pub ring_length: f32,
    /// The two caps are the left to right mirror image of the single one.
    pub is_paired: bool,
    /// The cap of a frame with two ends: the ornament alone, without the straight lines. No
    /// outlines when the single cap serves.
    pub cap2: Outlines,
    /// The round window, from the end of a cap on. No outlines when the print has none.
    pub ring: Outlines,
}

/// What a label names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LabelKind {
    /// A surah's name; the number is the surah.
    Surah = 0,
    /// A juz's name; the number is the juz.
    Juz = 1,
    /// A hizb's name; the number is the hizb.
    Hizb = 2,
    /// One digit of a page number.
    Digit = 3,
}

impl LabelKind {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Surah),
            1 => Some(Self::Juz),
            2 => Some(Self::Hizb),
            3 => Some(Self::Digit),
            _ => None,
        }
    }
}

/// One label: a name set on a baseline, or a digit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Label {
    pub kind: LabelKind,
    pub number: u16,
    /// The label's box, from (0, 0).
    pub width: f32,
    pub height: f32,
    /// From the top of the box to the baseline.
    pub baseline: f32,
    /// Where the ink starts and ends inside the width. A digit has air on both sides.
    pub ink: [f32; 2],
    pub outlines: Outlines,
}

/// What a margin mark says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MarkKind {
    /// The first quarter of a hizb ends here.
    RubuAlHizb = 0,
    NisfAlHizb = 1,
    ThalathatArbaAlHizb = 2,
    /// A hizb starts here that starts no juz.
    Hizb = 3,
    /// A juz starts here, and a hizb with it.
    Juz = 4,
    Sajdah = 5,
    /// A silence without a breath, at the ayah the mark names.
    Saktah = 6,
}

impl MarkKind {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::RubuAlHizb),
            1 => Some(Self::NisfAlHizb),
            2 => Some(Self::ThalathatArbaAlHizb),
            3 => Some(Self::Hizb),
            4 => Some(Self::Juz),
            5 => Some(Self::Sajdah),
            6 => Some(Self::Saktah),
            _ => None,
        }
    }
}

/// Which number a margin mark shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MarkNumber {
    Juz = 0,
    Hizb = 1,
}

impl MarkNumber {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Juz),
            1 => Some(Self::Hizb),
            _ => None,
        }
    }
}

/// The place of a number inside a margin mark, from the mark's top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumberPlace {
    pub of: MarkNumber,
    pub center_x: f32,
    pub baseline: f32,
    /// Against the digits of the page number.
    pub scale: f32,
    /// Added between two digits.
    pub spacing: f32,
}

/// A mark that stands in the outer margin beside a line: words in a medallion, or in a
/// [`MarginFrame`] in its place.
#[derive(Clone, Debug, PartialEq)]
pub struct MarginMark {
    pub kind: MarkKind,
    /// The mark is for a division or a silence on the same line as a sajdah, and says both.
    pub with_sajdah: bool,
    /// The ayah of a silence, 0 and 0 for every other kind.
    pub surah: u16,
    pub ayah: u16,
    /// The medallion's size. Its top left corner is (0, 0).
    pub width: f32,
    pub height: f32,
    /// The medallion ends in the same ornament above and below, so a frame in its place has two
    /// caps. Every other medallion ends in a foot.
    pub has_two_caps: bool,
    pub medallion: Outlines,
    pub words: Outlines,
    /// Where the words go in the medallion, and the size of their box.
    pub words_at: [f32; 2],
    pub words_size: [f32; 2],
    pub numbers: Vec<NumberPlace>,
    /// From the medallion's top to the centre of the line the mark is for.
    pub drop: f32,
}

/// Where one label of the running head goes, in the lettering's units.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeadPlace {
    /// On the right side of the page, or on the left.
    pub on_right: bool,
    /// From the side of the border to the ink.
    pub inset: f32,
    /// From the border up to the baseline.
    pub baseline: f32,
    /// Between two names on one page.
    pub gap: f32,
}

/// The labels one printed mushaf sets around its text, and where it sets them. Lengths are
/// in points of the print, measured from the border.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lettering {
    /// The width of the border these measurements belong to.
    pub border_width: f32,
    pub surah: HeadPlace,
    /// The juz, or the hizb where the mushaf names hizbs.
    pub division: HeadPlace,
    /// From the border down to the baseline of the page number.
    pub page_number: f32,
    /// The size of the page number's digits against the drawings.
    pub digit_scale: f32,
    /// Centre the page number by its ink, not by the air around its digits.
    pub center_by_ink: bool,
    /// From the border to a margin mark.
    pub mark_gap: f32,
    /// How far a margin mark stands below the place its line gives it; negative is above.
    /// New in 1.1: it travels in a section at the end of the file, which 1.0 does not read.
    pub mark_down: f32,
    pub labels: Vec<Label>,
    pub marks: Vec<MarginMark>,
    /// Surah names as the running head has them, where its print sets the name alone and the
    /// surah's label says the word of surah too. New in 1.1, in a section like
    /// [`Lettering::mark_down`].
    pub head_surahs: Vec<Label>,
    /// The digits of the margin marks, where their print draws them apart from the page
    /// number's. They are drawn at the size of those, so a [`NumberPlace`] serves both. New in
    /// 1.1, in a section like [`Lettering::mark_down`].
    pub mark_digits: Vec<Label>,
    /// The pages of its mushaf on which the running head names each surah, as the print does.
    /// Empty when nobody noted them. New in 1.1, in a section like [`Lettering::mark_down`].
    pub head_pages: Vec<HeadPages>,
    /// Other drawings of a surah's or a juz's name, each for the pages its print sets it on. A
    /// page that none of them lists takes the one in [`Lettering::labels`], and so does a 1.0
    /// engine everywhere. New in 1.1, in a section.
    pub variants: Vec<LabelVariant>,
    /// The names as another riwayah than Hafs writes them. A page of that riwayah takes these,
    /// whatever frame it wears; [`Lettering::labels`] holds the Hafs writing, which every other
    /// page takes. New in 1.1, in a section.
    pub riwayah_names: Vec<RiwayahName>,
    /// Where the print has each surah name in the head of a page with several. New in 1.1, in a
    /// section.
    pub name_places: Vec<NamePlace>,
}

/// A drawing of a name that a print sets on some of its pages only.
#[derive(Clone, Debug, PartialEq)]
pub struct LabelVariant {
    pub label: Label,
    /// Runs of pages, first and last of each.
    pub pages: Vec<(u16, u16)>,
}

/// A name as one riwayah writes it.
#[derive(Clone, Debug, PartialEq)]
pub struct RiwayahName {
    pub riwayah: String,
    pub label: Label,
    /// Runs of pages this drawing is for, as in [`LabelVariant::pages`].
    pub pages: Vec<(u16, u16)>,
}

/// Where the print has a surah's name in the head of one page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NamePlace {
    pub surah: u16,
    pub page: u16,
    /// From the outer right edge of the page frame to the middle of the name, in the
    /// lettering's units.
    pub center: f32,
}

/// A run of pages whose running head names a surah.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeadPages {
    pub surah: u16,
    pub first: u16,
    pub last: u16,
}

impl Lettering {
    /// The drawing of a name on this page, where it is not the one of [`Lettering::labels`].
    pub fn variant(&self, kind: LabelKind, number: u16, page: u16) -> Option<&Label> {
        let of = |v: &&LabelVariant| v.label.kind == kind && v.label.number == number;
        let here = |v: &&LabelVariant| v.pages.iter().any(|&(first, last)| (first..=last).contains(&page));
        self.variants.iter().filter(of).find(here).map(|v| &v.label)
    }

    /// The drawing of a name as `riwayah` writes it, that of `page` before another. `None`
    /// where the set has none, and for Hafs, whose writing is the lettering's own.
    pub fn riwayah_name(&self, riwayah: &str, kind: LabelKind, number: u16, page: u16) -> Option<&Label> {
        let of = |r: &&RiwayahName| r.riwayah == riwayah && r.label.kind == kind && r.label.number == number;
        let here = |r: &&RiwayahName| r.pages.iter().any(|&(first, last)| (first..=last).contains(&page));
        let found = self.riwayah_names.iter().filter(of).find(here);
        found.or_else(|| self.riwayah_names.iter().find(of)).map(|r| &r.label)
    }

    /// Where the print has this surah's name in the head of this page.
    pub fn name_place(&self, surah: u16, page: u16) -> Option<f32> {
        self.name_places.iter().find(|p| (p.surah, p.page) == (surah, page)).map(|p| p.center)
    }

    /// The label of `kind` with this number.
    pub fn label(&self, kind: LabelKind, number: u16) -> Option<&Label> {
        self.labels.iter().find(|l| l.kind == kind && l.number == number)
    }

    /// The name of a surah as the running head takes it. The plaque of a border takes the
    /// surah's label.
    pub fn head_surah(&self, number: u16) -> Option<&Label> {
        let head = self.head_surahs.iter().find(|l| l.number == number);
        head.or_else(|| self.label(LabelKind::Surah, number))
    }
}

/// What the artwork may be redistributed under. It travels with the file so a host can
/// say so on screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct License {
    pub id: String,
    /// "confirmed", "provisional" or "pending".
    pub status: String,
    /// True when the status is "confirmed".
    pub redistributable: bool,
    pub attribution: String,
}

/// What the decorated frame of the two opening pages holds beside the drawing of page 1,
/// which is its asset.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Opening {
    /// The drawing of page 2, in the same view box. It is a drawing of its own, not a mirror.
    pub second: Outlines,
    /// For page 1 and page 2, the windows left for the text and for the surah name, `x, y, w, h`
    /// in asset units.
    pub text: [[f32; 4]; 2],
    pub name: [[f32; 4]; 2],
    /// Where the print of a mushaf puts its own pages in this frame, where that was measured.
    pub prints: Vec<PrintPlace>,
}

/// Where a print puts the words of one opening page in its frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PrintPlace {
    /// 1 or 2.
    pub page: u8,
    /// The box of the text on the page these places were measured with, `x0, y0, x1, y1` in
    /// page units. They hold for a page whose text has this box, and for no other.
    pub source: [f32; 4],
    /// `s, x, y`: a point `p` of the page stands at `s * p + (x, y)` in asset units. For the
    /// text and for the surah name.
    pub text: [f32; 3],
    pub name: [f32; 3],
    /// The `y` of each printed line of text, top to bottom, the line of the surah name left
    /// out, where the print sets the lines at another spacing than the page. A line past the end
    /// of the list takes `text`'s.
    pub rows: Vec<f32>,
}

/// What an ornament is made of beside its asset.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Extra {
    /// The asset is the whole ornament.
    #[default]
    None,
    /// The pieces of a page border.
    Border(Box<Border>),
    /// The pieces of a margin frame.
    MarginFrame(Box<MarginFrame>),
    /// The labels around the text.
    Lettering(Box<Lettering>),
    /// The frame of the two opening pages.
    Opening(Box<Opening>),
}

/// One ornament: a kind, a style, a palette and what it is drawn from.
#[derive(Clone, Debug, PartialEq)]
pub struct Ornament {
    pub kind: OrnamentKind,
    /// The catalogue's style key, e.g. "qalun-kfgqpc-1441" or "font-003-regular".
    pub style: String,
    pub lineage: Lineage,
    /// The steps in one asset unit: an outline's point (x, y) stands at (x, y) / quant.
    pub quant: u16,
    /// The riwayah the mushaf prints; empty for a font.
    pub riwayah: String,
    pub license: License,
    /// The palette, in printing order.
    pub parts: Vec<Part>,
    pub asset: Asset,
    pub extra: Extra,
    /// The size of a medallion against the printed ring, as its print has it; 0 where nobody
    /// measured it, and on every other kind. New in 1.1, in a section at the end of the file.
    pub ring_scale: f32,
    /// The inks a medallion takes inside the decorated frame of its own print's opening
    /// pages, as pairs of a part and 0xRRGGBBAA. Empty where that print has it in the same
    /// inks everywhere, and on every other kind. New in 1.1, in a section at the end of the
    /// file.
    pub opening_inks: Vec<(u16, u32)>,
}

impl Ornament {
    pub fn part_index(&self, name: &str) -> Option<u16> {
        self.parts.iter().position(|p| p.name == name).and_then(|i| u16::try_from(i).ok())
    }
    /// The pieces of a page border.
    pub fn border(&self) -> Option<&Border> {
        match &self.extra {
            Extra::Border(b) => Some(b),
            _ => None,
        }
    }
    /// The pieces of a margin frame.
    pub fn margin_frame(&self) -> Option<&MarginFrame> {
        match &self.extra {
            Extra::MarginFrame(f) => Some(f),
            _ => None,
        }
    }
    /// The labels of a lettering.
    pub fn lettering(&self) -> Option<&Lettering> {
        match &self.extra {
            Extra::Lettering(l) => Some(l),
            _ => None,
        }
    }
    /// The filled layers that line art keeps of a border or a margin frame. Any other ornament
    /// has none.
    pub fn line_layers(&self) -> &[u16] {
        match &self.extra {
            Extra::Border(b) => &b.line_layers,
            Extra::MarginFrame(f) => &f.line_layers,
            _ => &[],
        }
    }
    /// Every run of outlines the ornament draws. Two ornaments may share a run.
    /// Every run of outlines moved `by` outlines up the pool.
    fn shift_outlines(&mut self, by: u32) {
        let mut moved = vec![&mut self.asset.outlines];
        match &mut self.extra {
            Extra::None => {}
            Extra::Border(b) => {
                moved.extend([&mut b.corner, &mut b.joint, &mut b.edge, &mut b.edge_short]);
                moved.extend(b.plaque.iter_mut().flat_map(|p| [&mut p.start, &mut p.bar]));
                moved.extend(b.units.iter_mut().flat_map(Units::runs_mut));
            }
            Extra::MarginFrame(f) => {
                moved.extend([&mut f.cap, &mut f.bar, &mut f.foot]);
                moved.extend(f.window.iter_mut().flat_map(|w| [&mut w.cap2, &mut w.ring]));
                moved.extend(f.plate.iter_mut().flat_map(|p| [&mut p.cap, &mut p.bar, &mut p.foot]));
            }
            Extra::Lettering(l) => {
                moved.extend(
                    l.labels.iter_mut().chain(&mut l.head_surahs).chain(&mut l.mark_digits).map(|l| &mut l.outlines),
                );
                moved.extend(l.variants.iter_mut().map(|v| &mut v.label.outlines));
                moved.extend(l.riwayah_names.iter_mut().map(|r| &mut r.label.outlines));
                moved.extend(l.marks.iter_mut().flat_map(|m| [&mut m.medallion, &mut m.words]));
            }
            Extra::Opening(o) => moved.push(&mut o.second),
        }
        for run in moved {
            run.first += by;
        }
    }

    pub fn runs(&self) -> Vec<Outlines> {
        let mut out = vec![self.asset.outlines];
        match &self.extra {
            Extra::None => {}
            Extra::Border(b) => {
                out.extend([b.corner, b.joint, b.edge, b.edge_short]);
                out.extend(b.plaque.iter().flat_map(|p| [p.start, p.bar]));
                out.extend(b.units.iter().flat_map(Units::runs));
            }
            Extra::MarginFrame(f) => {
                out.extend([f.cap, f.bar, f.foot]);
                out.extend(f.window.iter().flat_map(|w| [w.cap2, w.ring]));
                out.extend(f.plate.iter().flat_map(|p| [p.cap, p.bar, p.foot]));
            }
            Extra::Lettering(l) => {
                out.extend(l.labels.iter().chain(&l.head_surahs).chain(&l.mark_digits).map(|l| l.outlines));
                out.extend(l.variants.iter().map(|v| v.label.outlines));
                out.extend(l.riwayah_names.iter().map(|r| r.label.outlines));
                out.extend(l.marks.iter().flat_map(|m| [m.medallion, m.words]));
            }
            Extra::Opening(o) => out.push(o.second),
        }
        out
    }
}

/// A whole ornament set: many ornaments sharing one outline pool.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OrnamentSet {
    pub ornaments: Vec<Ornament>,
    pub paths: Vec<OrnamentPath>,
    pub gradients: Vec<Gradient>,
    pub ops: Vec<u8>,
}

/// How an outline is painted: everything of an [`OrnamentPath`] but its geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathPaint {
    pub part: u16,
    pub layer: u16,
    pub flags: u8,
    pub stroke_width: i32,
    pub gradient: u32,
}

impl Default for PathPaint {
    fn default() -> Self {
        PathPaint { part: 0, layer: 0, flags: 0, stroke_width: 0, gradient: NO_GRADIENT }
    }
}

/// Style ids that earlier data releases used, with the ids quran-assets 0.2.0 gives the same
/// drawings. A set of either age answers to both names. This is the one table of them.
pub const STYLE_ALIASES: &[(&str, &str)] = &[
    ("mushaf-hafs-1441", "hafs-kfgqpc-1441"),
    ("mushaf-hafs-adi", "hafs-kfgqpc-1441"),
    ("mushaf-hafs-madinah-1405", "hafs-kfgqpc-1405"),
    ("mushaf-hafs-madinah-1405-coloured", "hafs-kfgqpc-1405-coloured"),
    ("mushaf-hafs-madinah-mumtaza-1414", "hafs-kfgqpc-1414"),
    ("mushaf-hafs-madinah-kabir", "hafs-kfgqpc-1440-large"),
    ("mushaf-hafs-madinah-mumtaza", "hafs-kfgqpc-1443-premium"),
    ("mushaf-qalon", "qalun-kfgqpc-1441"),
    ("mushaf-qalun-1443", "qalun-kfgqpc-1443"),
    ("mushaf-warsh", "warsh-kfgqpc-1440"),
    ("mushaf-warsh-1442", "warsh-kfgqpc-1442"),
    ("mushaf-douri", "duri-kfgqpc-1443"),
    ("mushaf-duri-1443", "duri-kfgqpc-1443"),
    ("mushaf-sousi", "susi-kfgqpc-1437"),
    ("mushaf-shubah", "shubah-kfgqpc-1442"),
    ("mushaf-shubah-1443", "shubah-kfgqpc-1443"),
];

impl OrnamentSet {
    /// The index of the ornament of `kind` in `style`. A style the set does not have under
    /// that id is looked up under its other name in [`STYLE_ALIASES`].
    pub fn find(&self, kind: OrnamentKind, style: &str) -> Option<usize> {
        let exact = |name: &str| self.ornaments.iter().position(|o| o.kind == kind && o.style == name);
        exact(style).or_else(|| {
            STYLE_ALIASES.iter().find_map(|&(old, new)| match style {
                s if s == old => exact(new),
                s if s == new => exact(old),
                _ => None,
            })
        })
    }
    pub fn path_cmds(&self, i: usize) -> Result<Vec<Cmd>, Error> {
        let p = self.paths.get(i).ok_or(Error::Corrupt("ornament path index"))?;
        let end = p.op_off.checked_add(p.op_len).ok_or(Error::Corrupt("ornament op range"))? as usize;
        let ops = self.ops.get(p.op_off as usize..end).ok_or(Error::Truncated("ornament ops"))?;
        let mut cmds = decode_cmds(ops, 0, 0)?;
        if p.flags & OPF_MIRRORED != 0 {
            let m = |x: &mut i32| *x = p.mirror.saturating_sub(*x);
            for c in &mut cmds {
                match c {
                    Cmd::MoveTo(x, _) | Cmd::LineTo(x, _) => m(x),
                    Cmd::QuadTo(x1, _, x, _) => [x1, x].into_iter().for_each(m),
                    Cmd::CubicTo(x1, _, x2, _, x, _) => [x1, x2, x].into_iter().for_each(m),
                    Cmd::Close => {}
                }
            }
        }
        Ok(cmds)
    }
    /// Add the ornaments of `other` after this set's own, whose numbers do not change.
    pub fn append(&mut self, other: OrnamentSet) -> Result<(), Error> {
        let full = || Error::Corrupt("ornament sets too large to join");
        let paths = u32::try_from(self.paths.len()).map_err(|_| full())?;
        let ops = u32::try_from(self.ops.len()).map_err(|_| full())?;
        let gradients = u32::try_from(self.gradients.len()).map_err(|_| full())?;
        u32::try_from(self.ops.len() + other.ops.len()).map_err(|_| full())?;
        self.paths.extend(other.paths.into_iter().map(|mut p| {
            p.op_off += ops;
            if p.gradient != NO_GRADIENT {
                p.gradient += gradients;
            }
            p
        }));
        self.ornaments.extend(other.ornaments.into_iter().map(|mut o| {
            o.shift_outlines(paths);
            o
        }));
        self.gradients.extend(other.gradients);
        self.ops.extend(other.ops);
        Ok(())
    }
    /// Append one outline; returns its index.
    pub fn push_path(&mut self, paint: PathPaint, cmds: &[Cmd]) -> u32 {
        let op_off = self.ops.len() as u32;
        let bbox = encode_cmds(cmds, 0, 0, &mut self.ops);
        let op_len = self.ops.len() as u32 - op_off;
        let PathPaint { part, layer, flags, stroke_width, gradient } = paint;
        self.paths.push(OrnamentPath { part, layer, flags, stroke_width, gradient, op_off, op_len, mirror: 0, bbox });
        (self.paths.len() - 1) as u32
    }

    /// Append outline `source` seen in the mirror `x -> mirror - x`, with its own paint;
    /// returns its index. `source` is an outline with opcodes of its own.
    pub fn push_mirrored(&mut self, paint: PathPaint, source: u32, mirror: i32) -> Option<u32> {
        let from = *self.paths.get(source as usize).filter(|p| p.flags & OPF_MIRRORED == 0)?;
        let PathPaint { part, layer, flags, stroke_width, gradient } = paint;
        let b = from.bbox;
        let bbox = IBox { x0: mirror.saturating_sub(b.x1), x1: mirror.saturating_sub(b.x0), ..b };
        let flags = flags | OPF_MIRRORED;
        let (op_off, op_len) = (from.op_off, from.op_len);
        self.paths.push(OrnamentPath { part, layer, flags, stroke_width, gradient, op_off, op_len, mirror, bbox });
        Some((self.paths.len() - 1) as u32)
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(self.ops.len() + 64 * 1024);
        o.extend_from_slice(ORNAMENTS_MAGIC);
        write_varint(&mut o, self.ornaments.len() as u32);
        for orn in &self.ornaments {
            put_ornament(&mut o, orn);
        }
        write_varint(&mut o, self.gradients.len() as u32);
        for g in &self.gradients {
            o.push(g.kind as u8);
            put_floats(&mut o, &g.matrix);
            write_varint(&mut o, g.stops.len() as u32);
            for s in &g.stops {
                put_floats(&mut o, &[s.offset]);
                o.extend_from_slice(&s.color.to_le_bytes());
            }
        }
        // The outlines lie in the pool in the order of the paths, so a length is enough.
        write_varint(&mut o, self.paths.len() as u32);
        // where each outline's opcodes start, for the mirrored ones to name it
        let mut own = std::collections::HashMap::new();
        for (i, p) in self.paths.iter().enumerate() {
            write_varint(&mut o, p.part as u32);
            write_varint(&mut o, p.layer as u32);
            o.push(p.flags);
            if p.flags & OPF_STROKE != 0 {
                write_varint(&mut o, zigzag(p.stroke_width));
            }
            if p.flags & OPF_GRADIENT != 0 {
                write_varint(&mut o, p.gradient);
            }
            if p.flags & OPF_MIRRORED != 0 {
                write_varint(&mut o, own.get(&p.op_off).copied().unwrap_or(u32::MAX));
                write_varint(&mut o, zigzag(p.mirror));
            } else {
                own.insert(p.op_off, i as u32);
                write_varint(&mut o, p.op_len);
            }
        }
        write_varint(&mut o, self.ops.len() as u32);
        o.extend_from_slice(&self.ops);
        put_sections(&mut o, &self.ornaments);
        o
    }

    pub fn decode(b: &[u8]) -> Result<OrnamentSet, Error> {
        if b.len() < 4 || &b[0..4] != ORNAMENTS_MAGIC {
            return Err(Error::BadMagic);
        }
        let mut pos = 4;
        let n = read_varint(b, &mut pos)? as usize;
        let mut ornaments = Vec::with_capacity(n.min(4096));
        for _ in 0..n {
            ornaments.push(get_ornament(b, &mut pos)?);
        }
        let n = read_varint(b, &mut pos)? as usize;
        let mut gradients = Vec::with_capacity(n.min(4096));
        for _ in 0..n {
            gradients.push(get_gradient(b, &mut pos)?);
        }
        let n = read_varint(b, &mut pos)? as usize;
        let mut paths = Vec::with_capacity(n.min(1 << 20));
        let mut op_off = 0u32;
        for _ in 0..n {
            let part = get_u16(b, &mut pos, "ornament path part")?;
            let layer = get_u16(b, &mut pos, "ornament path layer")?;
            let flags = get_u8(b, &mut pos)?;
            let stroke_width = if flags & OPF_STROKE != 0 { unzigzag(read_varint(b, &mut pos)?) } else { 0 };
            let gradient = if flags & OPF_GRADIENT != 0 { read_varint(b, &mut pos)? } else { NO_GRADIENT };
            if gradient != NO_GRADIENT && gradient as usize >= gradients.len() {
                return Err(Error::Corrupt("ornament gradient index"));
            }
            let mut path = OrnamentPath {
                part,
                layer,
                flags,
                stroke_width,
                gradient,
                op_off,
                op_len: 0,
                mirror: 0,
                bbox: IBox::EMPTY,
            };
            if flags & OPF_MIRRORED != 0 {
                let source = read_varint(b, &mut pos)? as usize;
                let from: &OrnamentPath = paths
                    .get(source)
                    .filter(|p: &&OrnamentPath| p.flags & OPF_MIRRORED == 0)
                    .ok_or(Error::Corrupt("ornament mirrored path"))?;
                (path.op_off, path.op_len) = (from.op_off, from.op_len);
                path.mirror = unzigzag(read_varint(b, &mut pos)?);
            } else {
                path.op_len = read_varint(b, &mut pos)?;
                op_off = op_off.checked_add(path.op_len).ok_or(Error::Corrupt("ornament op range"))?;
            }
            paths.push(path);
        }
        let n_ops = read_varint(b, &mut pos)? as usize;
        let end = pos.checked_add(n_ops).ok_or(Error::Corrupt("ornament ops length"))?;
        let ops = b.get(pos..end).ok_or(Error::Truncated("ornament ops"))?.to_vec();
        get_sections(b, end, &mut ornaments)?;
        if op_off as usize != ops.len() {
            return Err(Error::Corrupt("ornament path ops out of range"));
        }
        // Every run is in the pool, and each outline names a part of the ornament that owns it.
        for o in &ornaments {
            for run in o.runs() {
                let end = run.first.checked_add(run.count).ok_or(Error::Corrupt("ornament outline range"))?;
                let owned = paths.get(run.first as usize..end as usize);
                let owned: &[OrnamentPath] = owned.ok_or(Error::Corrupt("ornament outline range"))?;
                if owned.iter().any(|p| p.part as usize >= o.parts.len()) {
                    return Err(Error::Corrupt("ornament path part"));
                }
            }
            if o.border().is_some_and(|b| b.ground as usize >= o.parts.len()) {
                return Err(Error::Corrupt("ornament border ground"));
            }
        }
        let mut set = OrnamentSet { ornaments, paths, gradients, ops };
        for i in 0..set.paths.len() {
            let bb = cmds_bbox(&set.path_cmds(i)?);
            set.paths[i].bbox = bb;
        }
        Ok(set)
    }
}

/// The sections after the outlines: a kind, the ornament it adds to, its length and its record.
/// 1.0 reads nothing after the outlines, so a set with sections still loads there. A reader
/// skips a kind it does not know.
const SECTION_MARGIN_WINDOW: u8 = 1;
/// The marks of a margin frame that stand in a box: a varint of bits.
const SECTION_MARGIN_BOXED: u8 = 2;
/// Where a lettering's print sets its marks, past what 1.0 reads: a float, [`Lettering::mark_down`].
const SECTION_MARK_DOWN: u8 = 3;
/// A lettering's surah names for the running head: a count, then each as a label.
const SECTION_HEAD_NAMES: u8 = 4;
/// A lettering's digits for its margin marks: a count, then each as a label.
const SECTION_MARK_DIGITS: u8 = 5;
/// The style of the lettering of a border's or a margin frame's own print: a string.
const SECTION_OWN_LETTERING: u8 = 6;
/// A medallion's size against the printed ring: a float, [`Ornament::ring_scale`].
const SECTION_RING_SCALE: u8 = 7;
/// The pages on which a lettering's running head names each surah: a count, then for each run
/// its surah, first page and last page.
const SECTION_HEAD_PAGES: u8 = 8;
/// A frame's height against its pieces: a float, [`Border::tall`].
const SECTION_TALL: u8 = 9;
/// A frame as its mushaf prints it, [`Border::printed`].
const SECTION_PRINTED: u8 = 12;
/// A medallion's inks on the opening pages: a count, then a part and a colour for each,
/// [`Ornament::opening_inks`].
const SECTION_OPENING_INKS: u8 = 13;
/// Names drawn otherwise on some pages: [`Lettering::variants`].
const SECTION_VARIANTS: u8 = 10;
/// The places of the names on shared pages: [`Lettering::name_places`].
const SECTION_NAME_PLACES: u8 = 11;
/// Names as a riwayah other than Hafs writes them: a count, then for each its riwayah, label and runs of
/// pages, [`Lettering::riwayah_names`].
const SECTION_RIWAYAH_NAMES: u8 = 14;
/// The edges a printed frame turns, [`PrintedFrame::turned`]: for the top, right, bottom and left
/// side a count and then the positions. It stands after the frame's [`SECTION_PRINTED`].
const SECTION_TURNED: u8 = 15;
/// A frame whose left pages carry its mirror image, [`Border::left_mirrored`]: an empty record.
const SECTION_LEFT_MIRRORED: u8 = 16;
/// The saktah plate of a margin frame.
const SECTION_SAKTAH_PLATE: u8 = 17;

fn put_sections(o: &mut Vec<u8>, ornaments: &[Ornament]) {
    for (i, orn) in ornaments.iter().enumerate() {
        if let Extra::Lettering(l) = &orn.extra {
            for (kind, labels) in [(SECTION_HEAD_NAMES, &l.head_surahs), (SECTION_MARK_DIGITS, &l.mark_digits)] {
                if labels.is_empty() {
                    continue;
                }
                let mut record = Vec::new();
                write_varint(&mut record, labels.len() as u32);
                for a in labels {
                    put_label(&mut record, a);
                }
                o.push(kind);
                write_varint(o, i as u32);
                write_varint(o, record.len() as u32);
                o.extend_from_slice(&record);
            }
            if !l.variants.is_empty() {
                let mut record = Vec::new();
                write_varint(&mut record, l.variants.len() as u32);
                for v in &l.variants {
                    put_label(&mut record, &v.label);
                    write_varint(&mut record, v.pages.len() as u32);
                    for &(first, last) in &v.pages {
                        write_varint(&mut record, first as u32);
                        write_varint(&mut record, last as u32);
                    }
                }
                o.push(SECTION_VARIANTS);
                write_varint(o, i as u32);
                write_varint(o, record.len() as u32);
                o.extend_from_slice(&record);
            }
            if !l.riwayah_names.is_empty() {
                let mut record = Vec::new();
                write_varint(&mut record, l.riwayah_names.len() as u32);
                for r in &l.riwayah_names {
                    put_str(&mut record, &r.riwayah);
                    put_label(&mut record, &r.label);
                    write_varint(&mut record, r.pages.len() as u32);
                    for &(first, last) in &r.pages {
                        write_varint(&mut record, first as u32);
                        write_varint(&mut record, last as u32);
                    }
                }
                o.push(SECTION_RIWAYAH_NAMES);
                write_varint(o, i as u32);
                write_varint(o, record.len() as u32);
                o.extend_from_slice(&record);
            }
            if !l.name_places.is_empty() {
                let mut record = Vec::new();
                write_varint(&mut record, l.name_places.len() as u32);
                for p in &l.name_places {
                    write_varint(&mut record, p.surah as u32);
                    write_varint(&mut record, p.page as u32);
                    put_floats(&mut record, &[p.center]);
                }
                o.push(SECTION_NAME_PLACES);
                write_varint(o, i as u32);
                write_varint(o, record.len() as u32);
                o.extend_from_slice(&record);
            }
            if !l.head_pages.is_empty() {
                let mut record = Vec::new();
                write_varint(&mut record, l.head_pages.len() as u32);
                for h in &l.head_pages {
                    for v in [h.surah, h.first, h.last] {
                        write_varint(&mut record, v as u32);
                    }
                }
                o.push(SECTION_HEAD_PAGES);
                write_varint(o, i as u32);
                write_varint(o, record.len() as u32);
                o.extend_from_slice(&record);
            }
            if l.mark_down != 0.0 {
                let mut record = Vec::new();
                put_floats(&mut record, &[l.mark_down]);
                o.push(SECTION_MARK_DOWN);
                write_varint(o, i as u32);
                write_varint(o, record.len() as u32);
                o.extend_from_slice(&record);
            }
        }
        let own = orn.border().map(|b| &b.own_lettering).or(orn.margin_frame().map(|f| &f.own_lettering));
        if let Some(own) = own.filter(|s| !s.is_empty()) {
            let mut record = Vec::new();
            put_str(&mut record, own);
            o.push(SECTION_OWN_LETTERING);
            write_varint(o, i as u32);
            write_varint(o, record.len() as u32);
            o.extend_from_slice(&record);
        }
        if orn.ring_scale > 0.0 {
            let mut record = Vec::new();
            put_floats(&mut record, &[orn.ring_scale]);
            o.push(SECTION_RING_SCALE);
            write_varint(o, i as u32);
            write_varint(o, record.len() as u32);
            o.extend_from_slice(&record);
        }
        if !orn.opening_inks.is_empty() {
            let mut record = Vec::new();
            write_varint(&mut record, orn.opening_inks.len() as u32);
            for &(part, color) in &orn.opening_inks {
                write_varint(&mut record, u32::from(part));
                write_varint(&mut record, color);
            }
            o.push(SECTION_OPENING_INKS);
            write_varint(o, i as u32);
            write_varint(o, record.len() as u32);
            o.extend_from_slice(&record);
        }
        if let Some(p) = orn.border().and_then(|b| b.printed.as_deref()) {
            let mut record = Vec::new();
            for side in [&p.top, &p.bottom, &p.side] {
                put_steps(&mut record, side);
            }
            record.push(p.place.is_some() as u8);
            if let Some(at) = &p.place {
                for values in [&at.size[..], &at.blank, &at.right, &at.left, &[at.band]] {
                    put_floats(&mut record, values);
                }
            }
            o.push(SECTION_PRINTED);
            write_varint(o, i as u32);
            write_varint(o, record.len() as u32);
            o.extend_from_slice(&record);
        }
        if let Some(t) = orn.border().and_then(|b| b.printed.as_deref()).map(|p| &p.turned) {
            if *t != Turned::default() {
                let mut record = Vec::new();
                for side in [&t.top, &t.right, &t.bottom, &t.left] {
                    write_varint(&mut record, side.len() as u32);
                    side.iter().for_each(|&at| write_varint(&mut record, at as u32));
                }
                o.push(SECTION_TURNED);
                write_varint(o, i as u32);
                write_varint(o, record.len() as u32);
                o.extend_from_slice(&record);
            }
        }
        if let Some(b) = orn.border().filter(|b| b.tall > 0.0) {
            let mut record = Vec::new();
            put_floats(&mut record, &[b.tall]);
            o.push(SECTION_TALL);
            write_varint(o, i as u32);
            write_varint(o, record.len() as u32);
            o.extend_from_slice(&record);
        }
        if orn.border().is_some_and(|b| b.left_mirrored) {
            o.push(SECTION_LEFT_MIRRORED);
            write_varint(o, i as u32);
            write_varint(o, 0);
        }
        let Some(f) = orn.margin_frame() else { continue };
        if f.boxed != 0 {
            let mut record = Vec::new();
            write_varint(&mut record, f.boxed as u32);
            o.push(SECTION_MARGIN_BOXED);
            write_varint(o, i as u32);
            write_varint(o, record.len() as u32);
            o.extend_from_slice(&record);
        }
        if let Some(p) = f.plate.as_deref() {
            let mut record = Vec::new();
            let lengths = [p.width, p.cap_length, p.foot_length, p.text[0], p.text[1], p.text[2]];
            put_floats(&mut record, &lengths);
            for run in [p.cap, p.bar, p.foot] {
                put_run(&mut record, run);
            }
            write_varint(&mut record, p.line_layers.len() as u32);
            for &layer in &p.line_layers {
                write_varint(&mut record, layer as u32);
            }
            o.push(SECTION_SAKTAH_PLATE);
            write_varint(o, i as u32);
            write_varint(o, record.len() as u32);
            o.extend_from_slice(&record);
        }
        let Some(w) = f.window.as_deref() else { continue };
        let mut record = Vec::new();
        put_floats(&mut record, &[w.join, w.end, w.ring_place[0], w.ring_place[1], w.ring_length]);
        record.push(w.is_paired as u8);
        put_run(&mut record, w.cap2);
        put_run(&mut record, w.ring);
        o.push(SECTION_MARGIN_WINDOW);
        write_varint(o, i as u32);
        write_varint(o, record.len() as u32);
        o.extend_from_slice(&record);
    }
}

fn get_sections(b: &[u8], mut pos: usize, ornaments: &mut [Ornament]) -> Result<(), Error> {
    while pos < b.len() {
        let kind = get_u8(b, &mut pos)?;
        let at = read_varint(b, &mut pos)? as usize;
        let n = read_varint(b, &mut pos)? as usize;
        let end = pos.checked_add(n).filter(|&end| end <= b.len()).ok_or(Error::Truncated("ornament section"))?;
        if kind == SECTION_MARGIN_BOXED {
            let bits = read_varint(&b[pos..end], &mut 0)?;
            match ornaments.get_mut(at).map(|o| &mut o.extra) {
                Some(Extra::MarginFrame(f)) => f.boxed = bits as u16,
                _ => return Err(Error::Corrupt("ornament section of no margin frame")),
            }
        }
        if kind == SECTION_HEAD_NAMES || kind == SECTION_MARK_DIGITS {
            let (record, mut p) = (&b[pos..end], 0);
            let n = read_varint(record, &mut p)? as usize;
            let mut names = Vec::with_capacity(n.min(128));
            for _ in 0..n {
                names.push(get_label(record, &mut p)?);
            }
            match ornaments.get_mut(at).map(|o| &mut o.extra) {
                Some(Extra::Lettering(l)) if kind == SECTION_HEAD_NAMES => l.head_surahs = names,
                Some(Extra::Lettering(l)) => l.mark_digits = names,
                _ => return Err(Error::Corrupt("ornament section of no lettering")),
            }
        }
        if kind == SECTION_OWN_LETTERING {
            let own = get_str(&b[pos..end], &mut 0)?;
            match ornaments.get_mut(at).map(|o| &mut o.extra) {
                Some(Extra::Border(f)) => f.own_lettering = own,
                Some(Extra::MarginFrame(f)) => f.own_lettering = own,
                _ => return Err(Error::Corrupt("ornament section of no frame")),
            }
        }
        if kind == SECTION_MARK_DOWN {
            let [down] = get_floats::<1>(&b[pos..end], &mut 0)?;
            match ornaments.get_mut(at).map(|o| &mut o.extra) {
                Some(Extra::Lettering(l)) => l.mark_down = down,
                _ => return Err(Error::Corrupt("ornament section of no lettering")),
            }
        }
        if kind == SECTION_VARIANTS || kind == SECTION_NAME_PLACES {
            let (record, mut p) = (&b[pos..end], 0);
            let Some(Extra::Lettering(l)) = ornaments.get_mut(at).map(|o| &mut o.extra) else {
                return Err(Error::Corrupt("ornament section of no lettering"));
            };
            let page = |p: &mut usize| {
                u16::try_from(read_varint(record, p)?).map_err(|_| Error::Corrupt("ornament page number"))
            };
            for _ in 0..read_varint(record, &mut p)? {
                if kind == SECTION_VARIANTS {
                    let label = get_label(record, &mut p)?;
                    let mut pages = Vec::new();
                    for _ in 0..read_varint(record, &mut p)? {
                        pages.push((page(&mut p)?, page(&mut p)?));
                    }
                    l.variants.push(LabelVariant { label, pages });
                } else {
                    let (surah, page) = (page(&mut p)?, page(&mut p)?);
                    let [center] = get_floats::<1>(record, &mut p)?;
                    l.name_places.push(NamePlace { surah, page, center });
                }
            }
        }
        if kind == SECTION_RIWAYAH_NAMES {
            let (record, mut p) = (&b[pos..end], 0);
            let Some(Extra::Lettering(l)) = ornaments.get_mut(at).map(|o| &mut o.extra) else {
                return Err(Error::Corrupt("ornament section of no lettering"));
            };
            let page = |p: &mut usize| {
                u16::try_from(read_varint(record, p)?).map_err(|_| Error::Corrupt("ornament page number"))
            };
            for _ in 0..read_varint(record, &mut p)? {
                let riwayah = get_str(record, &mut p)?;
                let label = get_label(record, &mut p)?;
                let mut pages = Vec::new();
                for _ in 0..read_varint(record, &mut p)? {
                    pages.push((page(&mut p)?, page(&mut p)?));
                }
                l.riwayah_names.push(RiwayahName { riwayah, label, pages });
            }
        }
        if kind == SECTION_HEAD_PAGES {
            let (record, mut p) = (&b[pos..end], 0);
            let n = read_varint(record, &mut p)? as usize;
            let mut runs = Vec::with_capacity(n.min(1024));
            for _ in 0..n {
                let mut next = || -> Result<u16, Error> {
                    u16::try_from(read_varint(record, &mut p)?).map_err(|_| Error::Corrupt("head pages"))
                };
                runs.push(HeadPages { surah: next()?, first: next()?, last: next()? });
            }
            match ornaments.get_mut(at).map(|o| &mut o.extra) {
                Some(Extra::Lettering(l)) => l.head_pages = runs,
                _ => return Err(Error::Corrupt("ornament section of no lettering")),
            }
        }
        if kind == SECTION_RING_SCALE {
            let [scale] = get_floats::<1>(&b[pos..end], &mut 0)?;
            match ornaments.get_mut(at) {
                Some(o) if o.kind == OrnamentKind::AyahMark => o.ring_scale = scale,
                _ => return Err(Error::Corrupt("ornament section of no medallion")),
            }
        }
        if kind == SECTION_OPENING_INKS {
            let (record, mut p) = (&b[pos..end], 0);
            let Some(o) = ornaments.get_mut(at).filter(|o| o.kind == OrnamentKind::AyahMark) else {
                return Err(Error::Corrupt("ornament section of no medallion"));
            };
            let n = read_varint(record, &mut p)? as usize;
            let mut inks = Vec::with_capacity(n.min(16));
            for _ in 0..n {
                let part = read_varint(record, &mut p)? as usize;
                if part >= o.parts.len() {
                    return Err(Error::Corrupt("opening ink of no part"));
                }
                inks.push((part as u16, read_varint(record, &mut p)?));
            }
            o.opening_inks = inks;
        }
        if kind == SECTION_LEFT_MIRRORED {
            match ornaments.get_mut(at).map(|o| &mut o.extra) {
                Some(Extra::Border(f)) => f.left_mirrored = true,
                _ => return Err(Error::Corrupt("ornament section of no border")),
            }
        }
        if kind == SECTION_TALL {
            let [tall] = get_floats::<1>(&b[pos..end], &mut 0)?;
            match ornaments.get_mut(at).map(|o| &mut o.extra) {
                Some(Extra::Border(f)) => f.tall = tall,
                _ => return Err(Error::Corrupt("ornament section of no border")),
            }
        }
        if kind == SECTION_PRINTED {
            let (record, mut p) = (&b[pos..end], 0);
            let Some(Extra::Border(f)) = ornaments.get_mut(at).map(|o| &mut o.extra) else {
                return Err(Error::Corrupt("ornament section of no border"));
            };
            let units = f.units.as_ref().map_or(0, |u| u.units.len());
            let mut side = || get_steps(record, &mut p, units);
            let (top, bottom, side) = (side()?, side()?, side()?);
            let place = match get_u8(record, &mut p)? {
                0 => None,
                _ => {
                    let size = get_floats::<2>(record, &mut p)?;
                    let blank = get_floats::<2>(record, &mut p)?;
                    let right = get_floats::<4>(record, &mut p)?;
                    let left = get_floats::<4>(record, &mut p)?;
                    let [band] = get_floats::<1>(record, &mut p)?;
                    Some(PrintedPlace { size, blank, right, left, band })
                }
            };
            f.printed = Some(Box::new(PrintedFrame { top, bottom, side, place, turned: Turned::default() }));
        }
        if kind == SECTION_TURNED {
            let (record, mut p) = (&b[pos..end], 0);
            let printed = match ornaments.get_mut(at).map(|o| &mut o.extra) {
                Some(Extra::Border(f)) => f.printed.as_deref_mut(),
                _ => None,
            };
            let Some(printed) = printed else {
                return Err(Error::Corrupt("ornament section of no printed frame"));
            };
            let t = &mut printed.turned;
            for side in [&mut t.top, &mut t.right, &mut t.bottom, &mut t.left] {
                for _ in 0..read_varint(record, &mut p)? {
                    side.push(u16::try_from(read_varint(record, &mut p)?).map_err(|_| Error::Corrupt("turned edge"))?);
                }
            }
        }
        if kind == SECTION_SAKTAH_PLATE {
            let (record, mut p) = (&b[pos..end], 0);
            let [width, cap_length, foot_length, half, top, bottom] = get_floats::<6>(record, &mut p)?;
            let mut plate = SaktahPlate {
                width,
                cap_length,
                foot_length,
                text: [half, top, bottom],
                cap: get_run(record, &mut p)?,
                bar: get_run(record, &mut p)?,
                foot: get_run(record, &mut p)?,
                line_layers: Vec::new(),
            };
            for _ in 0..read_varint(record, &mut p)? {
                plate.line_layers.push(read_varint(record, &mut p)? as u16);
            }
            match ornaments.get_mut(at).map(|o| &mut o.extra) {
                Some(Extra::MarginFrame(f)) => f.plate = Some(Box::new(plate)),
                _ => return Err(Error::Corrupt("ornament section of no margin frame")),
            }
        }
        if kind == SECTION_MARGIN_WINDOW {
            let (record, mut p) = (&b[pos..end], 0);
            let [join, edge, half, height, ring_length] = get_floats::<5>(record, &mut p)?;
            let window = MarginWindow {
                join,
                end: edge,
                ring_place: [half, height],
                ring_length,
                is_paired: get_u8(record, &mut p)? != 0,
                cap2: get_run(record, &mut p)?,
                ring: get_run(record, &mut p)?,
            };
            match ornaments.get_mut(at).map(|o| &mut o.extra) {
                Some(Extra::MarginFrame(f)) => f.window = Some(Box::new(window)),
                _ => return Err(Error::Corrupt("ornament section of no margin frame")),
            }
        }
        pos = end;
    }
    Ok(())
}

const EXTRA_NONE: u8 = 0;
const EXTRA_BORDER: u8 = 1;
const EXTRA_MARGIN_FRAME: u8 = 2;
const EXTRA_LETTERING: u8 = 3;
const EXTRA_OPENING: u8 = 4;
/// A border with [`Units`]: the record of a border, then theirs.
const EXTRA_UNITS_BORDER: u8 = 5;

fn put_ornament(o: &mut Vec<u8>, orn: &Ornament) {
    o.push(orn.kind as u8);
    o.push(orn.lineage as u8);
    o.extend_from_slice(&orn.quant.to_le_bytes());
    put_str(o, &orn.style);
    put_str(o, &orn.riwayah);
    put_str(o, &orn.license.id);
    put_str(o, &orn.license.status);
    o.push(orn.license.redistributable as u8);
    put_str(o, &orn.license.attribution);
    write_varint(o, orn.parts.len() as u32);
    for p in &orn.parts {
        put_str(o, &p.name);
        o.extend_from_slice(&p.color.to_le_bytes());
        o.push(p.stroke as u8);
    }
    put_floats(o, &orn.asset.view_box);
    o.push(orn.asset.slot.is_some() as u8);
    put_floats(o, orn.asset.slot.as_ref().map_or(&[][..], |s| s));
    put_run(o, orn.asset.outlines);
    match &orn.extra {
        Extra::None => o.push(EXTRA_NONE),
        Extra::Border(b) => {
            o.push(if b.units.is_some() { EXTRA_UNITS_BORDER } else { EXTRA_BORDER });
            put_floats(o, &[b.axis, b.repeat, b.repeat_short, b.inset, b.outset, b.width]);
            for run in [b.corner, b.joint, b.edge, b.edge_short] {
                put_run(o, run);
            }
            o.push(b.plaque.is_some() as u8);
            if let Some(p) = &b.plaque {
                put_floats(o, &[p.end, p.least, p.name, p.number, p.text[0], p.text[1], p.text[2], p.outset]);
                put_run(o, p.start);
                put_run(o, p.bar);
            }
            put_layers(o, &b.line_layers);
            write_varint(o, b.ground as u32);
            put_str(o, &b.lettering);
            if let Some(u) = &b.units {
                put_units(o, u);
            }
        }
        Extra::MarginFrame(f) => {
            o.push(EXTRA_MARGIN_FRAME);
            put_floats(o, &[f.width, f.cap_length, f.foot_length]);
            put_floats(o, &f.text);
            for run in [f.cap, f.bar, f.foot] {
                put_run(o, run);
            }
            put_layers(o, &f.line_layers);
        }
        Extra::Opening(f) => {
            o.push(EXTRA_OPENING);
            put_run(o, f.second);
            for slot in f.text.iter().chain(&f.name) {
                put_floats(o, slot);
            }
            write_varint(o, f.prints.len() as u32);
            for p in &f.prints {
                o.push(p.page);
                put_floats(o, &p.source);
                put_floats(o, &p.text);
                put_floats(o, &p.name);
                write_varint(o, p.rows.len() as u32);
                put_floats(o, &p.rows);
            }
        }
        Extra::Lettering(l) => {
            o.push(EXTRA_LETTERING);
            put_floats(o, &[l.border_width, l.page_number, l.digit_scale, l.mark_gap]);
            o.push(l.center_by_ink as u8);
            for h in [&l.surah, &l.division] {
                o.push(h.on_right as u8);
                put_floats(o, &[h.inset, h.baseline, h.gap]);
            }
            write_varint(o, l.labels.len() as u32);
            for a in &l.labels {
                put_label(o, a);
            }
            write_varint(o, l.marks.len() as u32);
            for m in &l.marks {
                o.push(m.kind as u8);
                o.push(m.with_sajdah as u8);
                write_varint(o, m.surah as u32);
                write_varint(o, m.ayah as u32);
                o.push(m.has_two_caps as u8);
                put_floats(o, &[m.width, m.height, m.drop]);
                put_floats(o, &m.words_at);
                put_floats(o, &m.words_size);
                put_run(o, m.medallion);
                put_run(o, m.words);
                write_varint(o, m.numbers.len() as u32);
                for n in &m.numbers {
                    o.push(n.of as u8);
                    put_floats(o, &[n.center_x, n.baseline, n.scale, n.spacing]);
                }
            }
        }
    }
}

fn get_ornament(b: &[u8], pos: &mut usize) -> Result<Ornament, Error> {
    let kind = OrnamentKind::from_u8(get_u8(b, pos)?).ok_or(Error::Corrupt("ornament kind"))?;
    let lineage = Lineage::from_u8(get_u8(b, pos)?).ok_or(Error::Corrupt("ornament lineage"))?;
    let quant = u16::from_le_bytes([get_u8(b, pos)?, get_u8(b, pos)?]);
    if quant == 0 {
        return Err(Error::Corrupt("ornament quant"));
    }
    let style = get_str(b, pos)?;
    let riwayah = get_str(b, pos)?;
    let license = License {
        id: get_str(b, pos)?,
        status: get_str(b, pos)?,
        redistributable: get_u8(b, pos)? != 0,
        attribution: get_str(b, pos)?,
    };
    let n = read_varint(b, pos)? as usize;
    let mut parts = Vec::with_capacity(n.min(256));
    for _ in 0..n {
        parts.push(Part { name: get_str(b, pos)?, color: get_u32(b, pos)?, stroke: get_u8(b, pos)? != 0 });
    }
    let view_box = get_floats::<4>(b, pos)?;
    let slot = if get_u8(b, pos)? != 0 { Some(get_floats::<4>(b, pos)?) } else { None };
    let asset = Asset { view_box, slot, outlines: get_run(b, pos)? };
    let extra = match get_u8(b, pos)? {
        EXTRA_NONE => Extra::None,
        EXTRA_BORDER => Extra::Border(Box::new(get_border(b, pos)?)),
        EXTRA_MARGIN_FRAME => Extra::MarginFrame(Box::new(get_margin_frame(b, pos)?)),
        EXTRA_LETTERING => Extra::Lettering(Box::new(get_lettering(b, pos)?)),
        EXTRA_OPENING => Extra::Opening(Box::new(get_opening(b, pos)?)),
        EXTRA_UNITS_BORDER => {
            let mut border = get_border(b, pos)?;
            border.units = Some(get_units(b, pos)?);
            Extra::Border(Box::new(border))
        }
        _ => return Err(Error::Corrupt("ornament extra")),
    };
    // A border or a margin frame without its pieces draws nothing, and a lettering without its
    // labels neither.
    let fits = match kind {
        OrnamentKind::PageFrame => matches!(extra, Extra::Border(_)),
        OrnamentKind::MarginFrame => matches!(extra, Extra::MarginFrame(_)),
        OrnamentKind::Lettering => matches!(extra, Extra::Lettering(_)),
        OrnamentKind::OpeningFrame => matches!(extra, Extra::Opening(_)),
        _ => matches!(extra, Extra::None),
    };
    if !fits {
        return Err(Error::Corrupt("ornament kind without its record"));
    }
    Ok(Ornament {
        kind,
        style,
        lineage,
        quant,
        riwayah,
        license,
        parts,
        asset,
        extra,
        ring_scale: 0.0,
        opening_inks: vec![],
    })
}

fn get_opening(b: &[u8], pos: &mut usize) -> Result<Opening, Error> {
    let mut o = Opening { second: get_run(b, pos)?, ..Opening::default() };
    for slot in o.text.iter_mut().chain(&mut o.name) {
        *slot = get_floats(b, pos)?;
    }
    for _ in 0..read_varint(b, pos)?.min(64) {
        o.prints.push(PrintPlace {
            page: get_u8(b, pos)?,
            source: get_floats(b, pos)?,
            text: get_floats(b, pos)?,
            name: get_floats(b, pos)?,
            rows: (0..read_varint(b, pos)?.min(64))
                .map(|_| get_floats::<1>(b, pos).map(|[y]| y))
                .collect::<Result<_, _>>()?,
        });
    }
    Ok(o)
}

fn get_border(b: &[u8], pos: &mut usize) -> Result<Border, Error> {
    let [axis, repeat, repeat_short, inset, outset, width] = get_floats::<6>(b, pos)?;
    let [corner, joint, edge, edge_short] = [get_run(b, pos)?, get_run(b, pos)?, get_run(b, pos)?, get_run(b, pos)?];
    let plaque = if get_u8(b, pos)? != 0 {
        let [end, least, name, number, t0, t1, t2, outset] = get_floats::<8>(b, pos)?;
        let (start, bar) = (get_run(b, pos)?, get_run(b, pos)?);
        Some(Plaque { end, least, name, number, text: [t0, t1, t2], outset, start, bar })
    } else {
        None
    };
    let line_layers = get_layers(b, pos)?;
    let ground = get_u16(b, pos, "ornament border ground")?;
    let lettering = get_str(b, pos)?;
    // The lengths a side is counted from. A repeat of nothing would make a side of any count.
    let whole = |v: f32| v.is_finite() && v > 0.0;
    let sound = whole(axis)
        && whole(repeat)
        && repeat_short.is_finite()
        && repeat_short >= 0.0
        && inset.is_finite()
        && inset >= 0.0
        && outset.is_finite()
        && outset >= 0.0
        && whole(width - 2.0 * inset)
        && plaque.as_ref().is_none_or(|p| {
            whole(p.end) && p.least >= 2.0 * p.end && whole(p.name) && whole(p.number) && p.outset.is_finite()
        });
    if !sound {
        return Err(Error::Corrupt("ornament border lengths"));
    }
    Ok(Border {
        units: None,
        axis,
        repeat,
        repeat_short,
        inset,
        outset,
        width,
        corner,
        joint,
        edge,
        edge_short,
        plaque,
        line_layers,
        ground,
        lettering,
        own_lettering: String::new(),
        tall: 0.0,
        printed: None,
        left_mirrored: false,
    })
}

fn get_margin_frame(b: &[u8], pos: &mut usize) -> Result<MarginFrame, Error> {
    let [width, cap_length, foot_length] = get_floats::<3>(b, pos)?;
    let text = get_floats::<3>(b, pos)?;
    let (cap, bar, foot) = (get_run(b, pos)?, get_run(b, pos)?, get_run(b, pos)?);
    let line_layers = get_layers(b, pos)?;
    // The words set the size of the frame, so their place cannot be empty or outside it.
    let whole = |v: f32| v.is_finite() && v > 0.0;
    let [half, top, bottom] = text;
    let sound = [width, cap_length, foot_length, half].into_iter().all(whole)
        && 2.0 * half <= width
        && [top, bottom].into_iter().all(|v| v.is_finite() && v >= 0.0);
    if !sound {
        return Err(Error::Corrupt("ornament margin frame lengths"));
    }
    Ok(MarginFrame {
        width,
        cap_length,
        foot_length,
        text,
        cap,
        bar,
        foot,
        line_layers,
        window: None,
        boxed: 0,
        plate: None,
        own_lettering: String::new(),
    })
}

fn get_lettering(b: &[u8], pos: &mut usize) -> Result<Lettering, Error> {
    let [border_width, page_number, digit_scale, mark_gap] = get_floats::<4>(b, pos)?;
    if !(border_width > 0.0 && border_width.is_finite()) {
        return Err(Error::Corrupt("ornament lettering width"));
    }
    let center_by_ink = get_u8(b, pos)? != 0;
    let mut head = || -> Result<HeadPlace, Error> {
        let on_right = get_u8(b, pos)? != 0;
        let [inset, baseline, gap] = get_floats::<3>(b, pos)?;
        Ok(HeadPlace { on_right, inset, baseline, gap })
    };
    let (surah, division) = (head()?, head()?);
    let n = read_varint(b, pos)? as usize;
    let mut labels = Vec::with_capacity(n.min(1024));
    for _ in 0..n {
        labels.push(get_label(b, pos)?);
    }
    let n = read_varint(b, pos)? as usize;
    let mut marks = Vec::with_capacity(n.min(256));
    for _ in 0..n {
        let kind = MarkKind::from_u8(get_u8(b, pos)?).ok_or(Error::Corrupt("ornament mark kind"))?;
        let with_sajdah = get_u8(b, pos)? != 0;
        let surah = get_u16(b, pos, "ornament mark surah")?;
        let ayah = get_u16(b, pos, "ornament mark ayah")?;
        let has_two_caps = get_u8(b, pos)? != 0;
        let [width, height, drop] = get_floats::<3>(b, pos)?;
        let (words_at, words_size) = (get_floats::<2>(b, pos)?, get_floats::<2>(b, pos)?);
        if [width, height].iter().chain(&words_size).any(|v| !v.is_finite() || *v < 0.0) {
            return Err(Error::Corrupt("ornament mark size"));
        }
        let (medallion, words) = (get_run(b, pos)?, get_run(b, pos)?);
        let k = read_varint(b, pos)? as usize;
        let mut numbers = Vec::with_capacity(k.min(8));
        for _ in 0..k {
            let of = MarkNumber::from_u8(get_u8(b, pos)?).ok_or(Error::Corrupt("ornament mark number"))?;
            let [center_x, baseline, scale, spacing] = get_floats::<4>(b, pos)?;
            numbers.push(NumberPlace { of, center_x, baseline, scale, spacing });
        }
        marks.push(MarginMark {
            kind,
            with_sajdah,
            surah,
            ayah,
            width,
            height,
            has_two_caps,
            medallion,
            words,
            words_at,
            words_size,
            numbers,
            drop,
        });
    }
    Ok(Lettering {
        head_pages: Vec::new(),
        variants: Vec::new(),
        riwayah_names: Vec::new(),
        name_places: Vec::new(),
        border_width,
        surah,
        division,
        page_number,
        digit_scale,
        center_by_ink,
        mark_gap,
        labels,
        marks,
        mark_down: 0.0,
        head_surahs: Vec::new(),
        mark_digits: Vec::new(),
    })
}

fn get_gradient(b: &[u8], pos: &mut usize) -> Result<Gradient, Error> {
    let kind = GradientKind::from_u8(get_u8(b, pos)?).ok_or(Error::Corrupt("ornament gradient kind"))?;
    let matrix = get_floats::<6>(b, pos)?;
    let det = matrix[0] * matrix[3] - matrix[1] * matrix[2];
    if !det.is_finite() || det == 0.0 || matrix.iter().any(|v| !v.is_finite()) {
        return Err(Error::Corrupt("ornament gradient matrix"));
    }
    let n = read_varint(b, pos)? as usize;
    let mut stops: Vec<GradientStop> = Vec::with_capacity(n.min(256));
    for _ in 0..n {
        let [offset] = get_floats::<1>(b, pos)?;
        let least = stops.last().map_or(0.0, |s| s.offset);
        if !(least..=1.0).contains(&offset) {
            return Err(Error::Corrupt("ornament gradient stop"));
        }
        stops.push(GradientStop { offset, color: get_u32(b, pos)? });
    }
    if stops.is_empty() {
        return Err(Error::Corrupt("ornament gradient without a colour"));
    }
    Ok(Gradient { kind, matrix, stops })
}

fn put_str(o: &mut Vec<u8>, s: &str) {
    write_varint(o, s.len() as u32);
    o.extend_from_slice(s.as_bytes());
}

fn put_floats(o: &mut Vec<u8>, v: &[f32]) {
    for x in v {
        o.extend_from_slice(&x.to_le_bytes());
    }
}

fn put_run(o: &mut Vec<u8>, r: Outlines) {
    write_varint(o, r.first);
    write_varint(o, r.count);
}

const STEP_EDGE: u8 = 0;
const STEP_EDGE_SHORT: u8 = 1;
const STEP_PLAQUE: u8 = 2;
const STEP_UNIT: u8 = 3;

fn put_steps(o: &mut Vec<u8>, steps: &[Step]) {
    write_varint(o, steps.len() as u32);
    for &s in steps {
        match s {
            Step::Edge => o.push(STEP_EDGE),
            Step::EdgeShort => o.push(STEP_EDGE_SHORT),
            Step::Plaque(length) => {
                o.push(STEP_PLAQUE);
                put_floats(o, &[length]);
            }
            Step::Unit(i) => o.extend([STEP_UNIT, i]),
        }
    }
}

/// The links of one side, none naming a unit past `units`.
fn get_steps(b: &[u8], pos: &mut usize, units: usize) -> Result<Vec<Step>, Error> {
    let n = read_varint(b, pos)? as usize;
    let mut out = Vec::with_capacity(n.min(256));
    for _ in 0..n {
        out.push(match get_u8(b, pos)? {
            STEP_EDGE => Step::Edge,
            STEP_EDGE_SHORT => Step::EdgeShort,
            STEP_PLAQUE => Step::Plaque(get_floats::<1>(b, pos)?[0]),
            STEP_UNIT => {
                let i = get_u8(b, pos)?;
                if i as usize >= units {
                    return Err(Error::Corrupt("ornament border unit"));
                }
                Step::Unit(i)
            }
            _ => return Err(Error::Corrupt("ornament border link")),
        });
    }
    Ok(out)
}

fn put_units(o: &mut Vec<u8>, u: &Units) {
    write_varint(o, u.units.len() as u32);
    for unit in &u.units {
        put_run(o, unit.outlines);
        put_floats(o, &[unit.length, unit.out]);
        let more = [unit.joint, unit.end, unit.bar];
        let has = more.iter().enumerate().fold(0u8, |a, (i, m)| a | (u8::from(m.is_some()) << i));
        o.push(has | (u8::from(unit.text.is_some()) << 3));
        more.into_iter().flatten().for_each(|run| put_run(o, run));
        if let Some(t) = unit.text {
            put_floats(o, &t);
        }
    }
    put_run(o, u.rail);
    put_floats(o, &[u.axis_side, u.repeat_side]);
    put_run(o, u.edge_side);
    put_run(o, u.joint_side);
    write_varint(o, u.rows.len() as u32);
    for row in &u.rows {
        put_steps(o, &row.top);
        put_steps(o, &row.bottom);
    }
    write_varint(o, u.sides.len() as u32);
    for side in &u.sides {
        put_steps(o, side);
    }
}

fn get_units(b: &[u8], pos: &mut usize) -> Result<Units, Error> {
    let n = read_varint(b, pos)? as usize;
    if n > 256 {
        return Err(Error::Corrupt("ornament border units"));
    }
    let mut units = Vec::with_capacity(n);
    for _ in 0..n {
        let outlines = get_run(b, pos)?;
        let [length, out] = get_floats::<2>(b, pos)?;
        if !(length.is_finite() && length > 0.0 && out.is_finite()) {
            return Err(Error::Corrupt("ornament border unit length"));
        }
        let has = get_u8(b, pos)?;
        let mut more = [None; 3];
        for (i, m) in more.iter_mut().enumerate() {
            if has & (1 << i) != 0 {
                *m = Some(get_run(b, pos)?);
            }
        }
        let [joint, end, bar] = more;
        let text = if has & 8 != 0 { Some(get_floats::<4>(b, pos)?) } else { None };
        units.push(Unit { outlines, length, out, joint, end, bar, text });
    }
    let rail = get_run(b, pos)?;
    let [axis_side, repeat_side] = get_floats::<2>(b, pos)?;
    let (edge_side, joint_side) = (get_run(b, pos)?, get_run(b, pos)?);
    if !(axis_side >= 0.0 && axis_side.is_finite() && repeat_side >= 0.0 && repeat_side.is_finite()) {
        return Err(Error::Corrupt("ornament border upright sides"));
    }
    let mut rows = Vec::new();
    for _ in 0..read_varint(b, pos)? {
        rows.push(Row { top: get_steps(b, pos, n)?, bottom: get_steps(b, pos, n)? });
    }
    let mut sides = Vec::new();
    for _ in 0..read_varint(b, pos)? {
        sides.push(get_steps(b, pos, n)?);
    }
    // a design whose sides are listed has some
    if !rail.is_empty() && (rows.is_empty() || sides.is_empty() || axis_side == 0.0) {
        return Err(Error::Corrupt("ornament border without sides"));
    }
    Ok(Units { units, rail, axis_side, repeat_side, edge_side, joint_side, rows, sides })
}

fn put_layers(o: &mut Vec<u8>, layers: &[u16]) {
    write_varint(o, layers.len() as u32);
    for &l in layers {
        write_varint(o, l as u32);
    }
}

fn get_u8(b: &[u8], pos: &mut usize) -> Result<u8, Error> {
    let v = *b.get(*pos).ok_or(Error::Truncated("ornament byte"))?;
    *pos += 1;
    Ok(v)
}

fn get_u16(b: &[u8], pos: &mut usize, what: &'static str) -> Result<u16, Error> {
    u16::try_from(read_varint(b, pos)?).map_err(|_| Error::Corrupt(what))
}

fn get_str(b: &[u8], pos: &mut usize) -> Result<String, Error> {
    let len = read_varint(b, pos)? as usize;
    let end = pos.checked_add(len).ok_or(Error::Corrupt("ornament string length"))?;
    let s = b.get(*pos..end).ok_or(Error::Truncated("ornament string"))?;
    *pos += len;
    Ok(std::str::from_utf8(s).map_err(|_| Error::Corrupt("utf8"))?.to_owned())
}

fn get_u32(b: &[u8], pos: &mut usize) -> Result<u32, Error> {
    let end = pos.checked_add(4).ok_or(Error::Truncated("ornament u32"))?;
    let s = b.get(*pos..end).ok_or(Error::Truncated("ornament u32"))?;
    *pos += 4;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn get_floats<const N: usize>(b: &[u8], pos: &mut usize) -> Result<[f32; N], Error> {
    let mut out = [0f32; N];
    for v in out.iter_mut() {
        *v = f32::from_bits(get_u32(b, pos)?);
    }
    Ok(out)
}

fn put_label(o: &mut Vec<u8>, a: &Label) {
    o.push(a.kind as u8);
    write_varint(o, a.number as u32);
    put_floats(o, &[a.width, a.height, a.baseline, a.ink[0], a.ink[1]]);
    put_run(o, a.outlines);
}

fn get_label(b: &[u8], pos: &mut usize) -> Result<Label, Error> {
    let kind = LabelKind::from_u8(get_u8(b, pos)?).ok_or(Error::Corrupt("ornament label kind"))?;
    let number = get_u16(b, pos, "ornament label number")?;
    let [width, height, baseline, ink0, ink1] = get_floats::<5>(b, pos)?;
    Ok(Label { kind, number, width, height, baseline, ink: [ink0, ink1], outlines: get_run(b, pos)? })
}

fn get_run(b: &[u8], pos: &mut usize) -> Result<Outlines, Error> {
    Ok(Outlines { first: read_varint(b, pos)?, count: read_varint(b, pos)? })
}

fn get_layers(b: &[u8], pos: &mut usize) -> Result<Vec<u16>, Error> {
    let n = read_varint(b, pos)? as usize;
    let mut layers = Vec::with_capacity(n.min(256));
    for _ in 0..n {
        layers.push(get_u16(b, pos, "ornament line layer")?);
    }
    Ok(layers)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Cmd;

    fn square(set: &mut OrnamentSet, paint: PathPaint) -> Outlines {
        let cmds = [Cmd::MoveTo(0, 0), Cmd::LineTo(1000, 0), Cmd::LineTo(1000, 1000), Cmd::Close];
        Outlines { first: set.push_path(paint, &cmds), count: 1 }
    }

    #[test]
    fn a_medallions_size_travels_in_a_section_of_its_own() {
        let mut set = sample();
        let plain = set.encode();
        set.ornaments[0].ring_scale = 1.38;
        let sized = set.encode();
        // a 1.0 reader stops where the plain file ends
        assert!(sized.starts_with(&plain) && sized.len() > plain.len());
        assert_eq!(OrnamentSet::decode(&sized).unwrap(), set);
    }

    #[test]
    fn a_medallions_opening_inks_travel_in_a_section_of_their_own() {
        let mut set = sample();
        let plain = set.encode();
        set.ornaments[0].opening_inks = vec![(1, 0x2e944eff)];
        let inked = set.encode();
        // a 1.0 reader stops where the plain file ends
        assert!(inked.starts_with(&plain) && inked.len() > plain.len());
        assert_eq!(OrnamentSet::decode(&inked).unwrap(), set);
        set.ornaments[0].opening_inks = vec![(99, 0x2e944eff)];
        assert!(OrnamentSet::decode(&set.encode()).is_err(), "no such part");
    }

    #[test]
    fn a_letterings_head_pages_travel_in_a_section_of_their_own() {
        let mut set = crate::testing::ornament_set();
        let plain = set.encode();
        let l = set.ornaments.iter_mut().find_map(|o| match &mut o.extra {
            Extra::Lettering(l) => Some(l),
            _ => None,
        });
        l.unwrap().head_pages = vec![HeadPages { surah: 82, first: 587, last: 587 }];
        let noted = set.encode();
        assert!(noted.len() > plain.len());
        assert_eq!(OrnamentSet::decode(&noted).unwrap(), set);
    }

    #[test]
    fn a_lettering_s_other_drawings_move_with_their_set_when_sets_are_joined() {
        let mut set = crate::testing::ornament_set();
        let l = set.ornaments.iter_mut().find_map(|o| match &mut o.extra {
            Extra::Lettering(l) => Some(l),
            _ => None,
        });
        let l = l.unwrap();
        let label = l.labels[0];
        l.variants = vec![LabelVariant { label, pages: vec![] }];
        l.riwayah_names = vec![RiwayahName { riwayah: "duri".into(), label, pages: vec![] }];
        let mut joined = set.clone();
        joined.append(set.clone()).unwrap();
        let moved = set.paths.len() as u32;
        let added = joined.ornaments[set.ornaments.len()..].iter().find_map(|o| match &o.extra {
            Extra::Lettering(l) => Some(l),
            _ => None,
        });
        let added = added.unwrap();
        let want = label.outlines.first + moved;
        assert_eq!(added.variants[0].label.outlines.first, want);
        assert_eq!(added.riwayah_names[0].label.outlines.first, want);
    }

    #[test]
    fn a_name_s_other_drawings_and_places_travel_in_sections_of_their_own() {
        let mut set = crate::testing::ornament_set();
        let plain = set.encode();
        let l = set.ornaments.iter_mut().find_map(|o| match &mut o.extra {
            Extra::Lettering(l) => Some(l),
            _ => None,
        });
        let l = l.unwrap();
        let label = l.labels[0];
        l.variants = vec![LabelVariant { label, pages: vec![(193, 193), (529, 530)] }];
        l.name_places = vec![NamePlace { surah: 110, page: 603, center: 334.4 }];
        let noted = set.encode();
        assert!(noted.len() > plain.len());
        assert_eq!(OrnamentSet::decode(&noted).unwrap(), set);
    }

    #[test]
    fn a_frames_height_travels_in_a_section_of_its_own() {
        let mut set = crate::testing::ornament_set();
        let plain = set.encode();
        let b = set.ornaments.iter_mut().find_map(|o| match &mut o.extra {
            Extra::Border(b) => Some(b),
            _ => None,
        });
        b.unwrap().tall = 1.0101;
        let noted = set.encode();
        assert!(noted.len() > plain.len());
        assert_eq!(OrnamentSet::decode(&noted).unwrap(), set);
    }

    #[test]
    fn the_print_s_own_frame_travels_in_a_section_of_its_own() {
        let mut set = crate::testing::ornament_set();
        let plain = set.encode();
        let b = set.ornaments.iter_mut().find_map(|o| match &mut o.extra {
            Extra::Border(b) => Some(b),
            _ => None,
        });
        let b = b.unwrap();
        b.left_mirrored = true;
        b.printed = Some(Box::new(PrintedFrame {
            turned: Turned { top: vec![1], right: vec![0, 300], bottom: Vec::new(), left: vec![2] },
            top: vec![Step::Edge, Step::EdgeShort, Step::Plaque(397.5)],
            bottom: vec![Step::Edge],
            side: vec![Step::Edge; 27],
            place: Some(PrintedPlace {
                size: [345.0, 550.0],
                blank: [17.87, 17.87],
                right: [-16.39, -1.792, 378.95, 554.389],
                left: [-16.162, -1.458, 378.494, 553.721],
                band: 319.5,
            }),
        }));
        let noted = set.encode();
        assert!(noted.len() > plain.len());
        assert_eq!(OrnamentSet::decode(&noted).unwrap(), set);
    }

    fn sample() -> OrnamentSet {
        let mut set = OrnamentSet::default();
        square(&mut set, PathPaint { part: 1, ..Default::default() });
        set.push_path(
            PathPaint { part: 2, flags: OPF_EVENODD | OPF_STROKE, stroke_width: 42, ..Default::default() },
            &[Cmd::MoveTo(10, 10), Cmd::CubicTo(20, 20, 30, 30, 40, 40)],
        );
        set.ornaments.push(Ornament {
            ring_scale: 0.0,
            opening_inks: vec![],
            kind: OrnamentKind::AyahMark,
            style: "mushaf-qalon".into(),
            lineage: Lineage::Scan,
            quant: ORNAMENT_QUANT,
            riwayah: "Qalun 'an Nafi'".into(),
            license: License {
                id: "CC-BY-NC-SA-4.0".into(),
                status: "provisional".into(),
                redistributable: false,
                attribution: "Traced from a printed mushaf".into(),
            },
            parts: vec![
                Part { name: "slot".into(), color: 0, stroke: false },
                Part { name: "c1".into(), color: 0xffffffff, stroke: false },
                Part { name: "line".into(), color: 0x303641ff, stroke: true },
            ],
            asset: Asset {
                view_box: [0.0, 0.0, 73.162, 100.0],
                slot: Some([13.2353, 23.1618, 46.3235, 54.0441]),
                outlines: Outlines { first: 0, count: 2 },
            },
            extra: Extra::None,
        });
        set
    }

    /// The sample with a border whose edge is shaded, the labels printed with it and the frame
    /// around its margin marks.
    fn whole() -> OrnamentSet {
        let mut a = sample();
        for o in &mut a.ornaments {
            if let Extra::Lettering(l) = &mut o.extra {
                l.head_surahs = l.labels.first().cloned().into_iter().collect();
                l.mark_digits = l.head_surahs.clone();
            }
        }
        a.gradients.push(Gradient {
            kind: GradientKind::Radial,
            matrix: [26.06, 0.0, 0.0, 26.06, 0.0, 22.48],
            stops: vec![
                GradientStop { offset: 0.0, color: 0x0096e3ff },
                GradientStop { offset: 1.0, color: 0x0392ec00 },
            ],
        });
        let shade = PathPaint { part: 1, layer: 6, flags: OPF_GRADIENT, gradient: 0, ..Default::default() };
        let (corner, edge) = (square(&mut a, PathPaint { layer: 3, ..Default::default() }), square(&mut a, shade));
        let mut frame = a.ornaments[0].clone();
        frame.kind = OrnamentKind::PageFrame;
        frame.quant = 100;
        frame.asset = Asset::default();
        frame.extra = Extra::Border(Box::new(Border {
            axis: 40.17,
            repeat: 409.04,
            repeat_short: 255.1,
            inset: 69.8,
            outset: 0.93,
            width: 1122.1,
            corner,
            joint: corner,
            edge,
            edge_short: edge,
            plaque: Some(Plaque {
                end: 111.5,
                least: 223.0,
                name: 393.33,
                number: 223.68,
                text: [83.0, -5.0, 53.0],
                outset: 20.71,
                start: corner,
                bar: corner,
            }),
            line_layers: vec![3, 6],
            ground: 1,
            lettering: "mushaf-hafs-1441".into(),
            own_lettering: String::new(),
            tall: 0.0,
            printed: None,
            units: Some(Units {
                units: vec![
                    Unit { outlines: edge, length: 287.0, out: 47.9, ..Unit::default() },
                    Unit {
                        outlines: corner,
                        length: 144.4,
                        out: 0.0,
                        joint: Some(edge),
                        end: Some(corner),
                        bar: Some(edge),
                        text: Some([10.0, -2.0, 90.0, 40.0]),
                    },
                ],
                rail: corner,
                axis_side: 53.5,
                repeat_side: 188.88,
                edge_side: edge,
                joint_side: corner,
                rows: vec![Row {
                    top: vec![Step::Unit(0), Step::Plaque(397.5), Step::Unit(1)],
                    bottom: vec![Step::Edge, Step::EdgeShort],
                }],
                sides: vec![vec![Step::Unit(1)], vec![]],
            }),
            left_mirrored: false,
        }));
        a.ornaments.push(frame);
        let mut labels = a.ornaments[0].clone();
        labels.kind = OrnamentKind::Lettering;
        labels.asset = Asset::default();
        labels.extra = Extra::Lettering(Box::new(Lettering {
            head_pages: Vec::new(),
            variants: Vec::new(),
            riwayah_names: Vec::new(),
            name_places: Vec::new(),
            border_width: 293.23,
            surah: HeadPlace { on_right: false, inset: 5.45, baseline: 7.17, gap: 13.61 },
            division: HeadPlace { on_right: true, inset: 5.45, baseline: 7.17, gap: 0.0 },
            page_number: 15.09,
            digit_scale: 1.0,
            center_by_ink: true,
            mark_gap: 8.25,
            mark_digits: Vec::new(),
            head_surahs: Vec::new(),
            mark_down: 4.5,
            labels: vec![Label {
                kind: LabelKind::Surah,
                number: 2,
                width: 45.195,
                height: 13.598,
                baseline: 10.682,
                ink: [0.0, 45.195],
                outlines: corner,
            }],
            marks: vec![MarginMark {
                kind: MarkKind::Juz,
                with_sajdah: false,
                surah: 0,
                ayah: 0,
                width: 34.4,
                height: 110.5,
                has_two_caps: true,
                medallion: corner,
                words: corner,
                words_at: [5.012, 46.472],
                words_size: [24.21, 18.04],
                numbers: vec![NumberPlace {
                    of: MarkNumber::Hizb,
                    center_x: 3.8,
                    baseline: 15.283,
                    scale: 0.56667,
                    spacing: -0.315,
                }],
                drop: 54.64,
            }],
        }));
        a.ornaments.push(labels);
        let mut margin = a.ornaments[1].clone();
        margin.kind = OrnamentKind::MarginFrame;
        margin.extra = Extra::MarginFrame(Box::new(MarginFrame {
            width: 137.3,
            cap_length: 196.21,
            foot_length: 17.95,
            text: [51.0, 177.5, 23.7],
            cap: edge,
            bar: corner,
            foot: corner,
            line_layers: vec![8],
            window: Some(Box::new(MarginWindow {
                join: 636.152,
                end: 667.948,
                ring_place: [165.0, 298.08],
                ring_length: 1646.803,
                is_paired: true,
                cap2: edge,
                ring: corner,
            })),
            boxed: 1 << MarkKind::Saktah as u16,
            plate: Some(Box::new(SaktahPlate {
                width: 45.059,
                cap_length: 38.747,
                foot_length: 38.747,
                text: [16.934, 32.144, 32.144],
                cap: corner,
                bar: edge,
                foot: corner,
                line_layers: vec![2],
            })),
            own_lettering: "of-its-print".into(),
        }));
        a.ornaments.push(margin);
        a
    }

    #[test]
    fn a_window_travels_after_the_outlines_where_1_0_does_not_read() {
        let a = whole();
        let new = a.encode();
        let mut plain = a.clone();
        for o in &mut plain.ornaments {
            match &mut o.extra {
                Extra::MarginFrame(f) => (f.window, f.boxed, f.own_lettering, f.plate) = (None, 0, String::new(), None),
                Extra::Border(b) => b.own_lettering = String::new(),
                Extra::Lettering(l) => (l.mark_down, l.head_surahs, l.mark_digits) = (0.0, Vec::new(), Vec::new()),
                _ => {}
            }
        }
        let old = plain.encode();
        // all of a 1.0 file is there as it was, and the windows follow it
        assert_eq!(new[..old.len()], old[..]);
        assert!(new.len() > old.len());
        // a set without them reads, and a section of a later kind is stepped over
        assert!(OrnamentSet::decode(&old)
            .unwrap()
            .ornaments
            .iter()
            .all(|o| o.margin_frame().is_none_or(|f| f.window.is_none())));
        let mut later = new.clone();
        later.extend([200, 0, 3, 1, 2, 3]);
        assert_eq!(OrnamentSet::decode(&later).unwrap(), OrnamentSet::decode(&new).unwrap());
        assert!(OrnamentSet::decode(&new[..new.len() - 1]).is_err(), "a section cut short");
        // joined to another set, a window keeps its outlines
        let mut joined = whole();
        let by = joined.paths.len() as u32;
        joined.append(whole()).unwrap();
        let window = |i: usize, s: &OrnamentSet| s.ornaments[i].margin_frame().and_then(|f| f.window.clone()).unwrap();
        let at = a.ornaments.iter().position(|o| o.margin_frame().is_some()).unwrap();
        assert_eq!(window(at + a.ornaments.len(), &joined).cap2.first, window(at, &a).cap2.first + by);
        // the saktah plate reads back as it was written, and moves with the outlines too
        let plate = |i: usize, s: &OrnamentSet| s.ornaments[i].margin_frame().and_then(|f| f.plate.clone()).unwrap();
        assert_eq!(plate(at, &OrnamentSet::decode(&new).unwrap()), plate(at, &a));
        assert_eq!(plate(at + a.ornaments.len(), &joined).bar.first, plate(at, &a).bar.first + by);
    }

    #[test]
    fn a_mirrored_outline_has_its_source_s_opcodes() {
        let mut a = sample();
        let shape = [Cmd::MoveTo(1, 2), Cmd::CubicTo(3, 4, 5, 6, 7, 8), Cmd::LineTo(9, 2), Cmd::Close];
        let paint = PathPaint { part: 0, ..Default::default() };
        let first = a.push_path(paint, &shape);
        let ops = a.ops.len();
        let second = a.push_mirrored(paint, first, 100).unwrap();
        assert_eq!(a.ops.len(), ops);
        assert_eq!(a.push_mirrored(paint, second, 100), None, "a mirror of a mirror");
        let b = OrnamentSet::decode(&a.encode()).unwrap();
        assert_eq!(a, b);
        let seen = [Cmd::MoveTo(99, 2), Cmd::CubicTo(97, 4, 95, 6, 93, 8), Cmd::LineTo(91, 2), Cmd::Close];
        assert_eq!(b.path_cmds(second as usize).unwrap(), seen);
        assert_eq!(b.paths[second as usize].bbox, cmds_bbox(&seen));
        // joined after another set, it still draws the same
        let mut joined = sample();
        let at = joined.paths.len();
        joined.append(b).unwrap();
        assert_eq!(joined.path_cmds(at + second as usize).unwrap(), seen);
        let joined_again = OrnamentSet::decode(&joined.encode()).unwrap();
        assert_eq!(joined_again.path_cmds(at + second as usize).unwrap(), seen);
    }

    #[test]
    fn round_trips() {
        let a = sample();
        let b = OrnamentSet::decode(&a.encode()).unwrap();
        assert_eq!(a, b);
        assert_eq!(b.ornaments[0].part_index("line"), Some(2));
        assert_eq!(b.path_cmds(1).unwrap().len(), 2);
        assert_eq!(b.find(OrnamentKind::AyahMark, "mushaf-qalon"), Some(0));
        assert_eq!(b.find(OrnamentKind::PageFrame, "mushaf-qalon"), None);
    }

    #[test]
    fn round_trips_a_border_its_labels_and_a_margin_frame() {
        let a = whole();
        let b = OrnamentSet::decode(&a.encode()).unwrap();
        assert_eq!(b, a);
        assert_eq!(b.ornaments[1].border().unwrap().line_layers, [3, 6]);
        let l = b.ornaments[2].lettering().unwrap();
        assert_eq!(l.label(LabelKind::Surah, 2).unwrap().baseline, 10.682);
        assert!(l.label(LabelKind::Juz, 2).is_none());
        assert_eq!((l.marks[0].has_two_caps, l.marks[0].words_size), (true, [24.21, 18.04]));
        let f = b.ornaments[3].margin_frame().unwrap();
        assert_eq!((f.text, f.line_layers.as_slice()), ([51.0, 177.5, 23.7], [8].as_slice()));
        let plain = &b.ornaments[0];
        assert!(plain.border().is_none() && plain.lettering().is_none() && plain.margin_frame().is_none());
    }

    #[test]
    fn slot_centre_falls_back_to_the_view_box() {
        let a = Asset { view_box: [2.0, 4.0, 10.0, 20.0], slot: None, outlines: Outlines::default() };
        assert_eq!(a.slot_center(), (7.0, 14.0));
        let b = Asset { slot: Some([4.0, 6.0, 2.0, 2.0]), ..a };
        assert_eq!(b.slot_center(), (5.0, 7.0));
    }

    #[test]
    fn rejects_foreign_bytes() {
        assert!(matches!(OrnamentSet::decode(b"QVP1\x64\x00").unwrap_err(), Error::BadMagic));
        assert!(matches!(OrnamentSet::decode(b"QVO1\xe8\x03\x00").unwrap_err(), Error::BadMagic), "the old format");
    }

    #[test]
    fn a_truncated_set_is_an_error_not_a_panic() {
        let bytes = whole().encode();
        for n in 0..bytes.len() {
            match OrnamentSet::decode(&bytes[..n]) {
                Err(Error::Truncated(_) | Error::Corrupt(_) | Error::BadMagic) => {}
                // The sections follow all that 1.0 reads, so a cut between two of them leaves a
                // whole set without the later ones: the very bytes that set is written as.
                Ok(set) if set.encode() == bytes[..n] => {}
                other => panic!("{n} of {} bytes: {other:?}", bytes.len()),
            }
        }
    }

    /// Change the sample, encode it and return what the decoder says is wrong.
    fn corrupt(change: impl Fn(&mut OrnamentSet)) -> &'static str {
        let mut a = whole();
        change(&mut a);
        match OrnamentSet::decode(&a.encode()) {
            Err(Error::Corrupt(what)) => what,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_run_past_the_pool_is_corrupt() {
        let past = Outlines { first: u32::MAX, count: 1 };
        assert_eq!(corrupt(|a| a.ornaments[0].asset.outlines.count = 90), "ornament outline range");
        assert_eq!(corrupt(|a| a.ornaments[0].asset.outlines = past), "ornament outline range");
        let border = |a: &mut OrnamentSet, f: fn(&mut Border)| match &mut a.ornaments[1].extra {
            Extra::Border(b) => f(b),
            _ => unreachable!(),
        };
        assert_eq!(corrupt(|a| border(a, |b| b.edge_short.count = 90)), "ornament outline range");
        assert_eq!(corrupt(|a| border(a, |b| b.plaque.as_mut().unwrap().bar.count = 90)), "ornament outline range");
        let labels = |a: &mut OrnamentSet, f: fn(&mut Lettering)| match &mut a.ornaments[2].extra {
            Extra::Lettering(l) => f(l),
            _ => unreachable!(),
        };
        assert_eq!(corrupt(|a| labels(a, |l| l.labels[0].outlines.count = 90)), "ornament outline range");
        assert_eq!(corrupt(|a| labels(a, |l| l.marks[0].words.count = 90)), "ornament outline range");
        let foot = |a: &mut OrnamentSet| match &mut a.ornaments[3].extra {
            Extra::MarginFrame(f) => f.foot.count = 90,
            _ => unreachable!(),
        };
        assert_eq!(corrupt(foot), "ornament outline range");
    }

    #[test]
    fn a_path_naming_a_missing_part_is_corrupt() {
        assert_eq!(corrupt(|a| a.ornaments[0].parts.truncate(2)), "ornament path part");
    }

    #[test]
    fn a_border_naming_a_missing_part_is_corrupt() {
        let ground = |a: &mut OrnamentSet| match &mut a.ornaments[1].extra {
            Extra::Border(b) => b.ground = 90,
            _ => unreachable!(),
        };
        assert_eq!(corrupt(ground), "ornament border ground");
    }

    #[test]
    fn a_path_naming_a_missing_gradient_is_corrupt() {
        assert_eq!(corrupt(|a| a.gradients.clear()), "ornament gradient index");
    }

    #[test]
    fn ops_that_do_not_add_up_are_corrupt() {
        assert_eq!(corrupt(|a| a.paths[1].op_len += 1), "ornament path ops out of range");
    }

    #[test]
    fn a_border_that_no_side_can_be_counted_from_is_corrupt() {
        let border = |f: fn(&mut Border)| {
            corrupt(|a| match &mut a.ornaments[1].extra {
                Extra::Border(b) => f(b),
                _ => unreachable!(),
            })
        };
        for change in [
            (|b| b.repeat = 0.0) as fn(&mut Border),
            |b| b.axis = f32::NAN,
            |b| b.repeat_short = -1.0,
            |b| b.width = 100.0,
            |b| b.outset = f32::INFINITY,
            |b| b.plaque.as_mut().unwrap().least = 10.0,
        ] {
            assert_eq!(border(change), "ornament border lengths");
        }
    }

    #[test]
    fn a_margin_frame_with_no_place_for_its_words_is_corrupt() {
        for change in [
            (|f| f.width = 0.0) as fn(&mut MarginFrame),
            |f| f.cap_length = f32::NAN,
            |f| f.foot_length = -1.0,
            |f| f.text[0] = 0.0,
            |f| f.text[0] = 70.0,
            |f| f.text[1] = f32::INFINITY,
            |f| f.text[2] = -0.5,
        ] {
            let wrong = |a: &mut OrnamentSet| match &mut a.ornaments[3].extra {
                Extra::MarginFrame(f) => change(f),
                _ => unreachable!(),
            };
            assert_eq!(corrupt(wrong), "ornament margin frame lengths");
        }
        for change in [(|m| m.width = f32::NAN) as fn(&mut MarginMark), |m| m.words_size[1] = -1.0] {
            let wrong = |a: &mut OrnamentSet| match &mut a.ornaments[2].extra {
                Extra::Lettering(l) => change(&mut l.marks[0]),
                _ => unreachable!(),
            };
            assert_eq!(corrupt(wrong), "ornament mark size");
        }
    }

    #[test]
    fn a_kind_without_its_record_is_corrupt() {
        assert_eq!(corrupt(|a| a.ornaments[1].extra = Extra::None), "ornament kind without its record");
        assert_eq!(corrupt(|a| a.ornaments[3].kind = OrnamentKind::PageFrame), "ornament kind without its record");
        assert_eq!(corrupt(|a| a.ornaments[2].kind = OrnamentKind::AyahMark), "ornament kind without its record");
    }

    #[test]
    fn a_gradient_that_cannot_be_drawn_is_corrupt() {
        assert_eq!(corrupt(|a| a.gradients[0].matrix = [1.0, 2.0, 2.0, 4.0, 0.0, 0.0]), "ornament gradient matrix");
        assert_eq!(corrupt(|a| a.gradients[0].stops[1].offset = 1.5), "ornament gradient stop");
        assert_eq!(corrupt(|a| a.gradients[0].stops.reverse()), "ornament gradient stop");
        assert_eq!(corrupt(|a| a.gradients[0].stops.clear()), "ornament gradient without a colour");
    }

    #[test]
    fn a_zero_quant_and_a_bad_kind_are_corrupt() {
        assert_eq!(corrupt(|a| a.ornaments[0].quant = 0), "ornament quant");
        // after the magic and the one-byte ornament count
        for (at, what) in [(5, "ornament kind"), (6, "ornament lineage")] {
            let mut bytes = sample().encode();
            bytes[at] = 200;
            assert!(matches!(OrnamentSet::decode(&bytes), Err(Error::Corrupt(w)) if w == what));
        }
    }

    #[test]
    fn part_index_finds_a_part_by_name() {
        let o = &sample().ornaments[0];
        assert_eq!(o.part_index(&o.parts[0].name), Some(0));
        assert_eq!(o.part_index("no such part"), None);
    }
}
