//! Dress a page in another mushaf's ornaments.
//!
//! The medallions, surah bands, page borders and margin frames of other mushafs are not part
//! of a QVP page. They are an [`Ornaments`] set, and this module puts them on a page they were
//! never drawn for.
//!
//! Every ornament is placed from a measurement, never a fixed offset: the medallion
//! from the printed ring's centre and radius, the band from the surah title's box and
//! the text column, the border and the labels from the laid-out text. The same rules
//! apply on every page.
//!
//! The result is a display list. Each draw names an outline of the set by number and
//! carries the transform that puts it on the page, in page units. A draw of a medallion or
//! a band also carries the placement index the page's own draws carry, so a host applies
//! the transform it already applies to the ink. A host paints the list behind the page ink.
//! Only the printed ring is hidden; the numeral inside it is the print's own ink and stays
//! on top.
use crate::labels::{
    Framed, Labelled, PageLabel, LABELS_ALL, LABELS_JUZ, LABELS_MARGIN_MARK, LABELS_PAGE_NUMBER, LABELS_SURAH_NAME,
    LABELS_SURAH_NUMBER,
};
use crate::margin_frame;
use crate::ornaments::{Joined, Ornaments, Outline};
use crate::style::{Paint, Selector};
use crate::{Handle, Page, Placement, Rgba, NONE};
use qvp_format::ornaments::*;
use qvp_format::PathKind;
use std::sync::Arc;

/// What to dress a page in: up to one ornament per kind, and the labels around the text.
#[derive(Clone, Debug, PartialEq)]
pub struct DressSpec {
    /// Index into [`OrnamentSet::ornaments`], or [`NONE`] for none.
    pub ayah_mark: u32,
    pub surah_header: u32,
    pub page_frame: u32,
    /// The ornament around the words of a mark in the margin. It shows with
    /// [`crate::LABELS_MARGIN_MARK`]. With [`NONE`] the words stand in the plain medallion of the
    /// lettering.
    pub margin_frame: u32,
    /// The lettering the labels are drawn in. [`NONE`] takes the one printed with the border,
    /// or that of the mushaf whose margin frame, band or ayah mark is worn, or
    /// `hafs-kfgqpc-1441`'s, or the first by style id.
    pub lettering: u32,
    /// Which labels the page shows: [`crate::LABELS_SURAH_NAME`] and the other bits, 0 for
    /// none. The two opening pages of a mushaf show none, as in print.
    pub labels: u32,
    /// Air between the text and the border, in page units. The same on all four sides, as
    /// close as whole repeats of the pattern allow.
    pub gap: f32,
    /// The same above the text and below it. `None` takes the mushaf's own: on a page that
    /// states the blank of its mushaf, [`crate::defaults::BORDER_GAP_Y`]; on a page that states
    /// none, as released before 1.0, the air beside the text. On enlarged text, `None` grows to
    /// the air beside the text, measured from the ink of the rows.
    pub gap_y: Option<f32>,
    /// How far a band stays inside the text column on each side, in page units. At 0 it is as
    /// wide as the text.
    pub band_gap: f32,
    /// The medallion's size against the printed ring: 1 is as tall as the ring. 0 takes the
    /// design's own: the size the set states for it (as measured on its print), else
    /// [`crate::defaults::AYAH_MARK_SCALE_SCAN`] for a scanned mushaf's medallion and 1 for a
    /// font marker.
    pub ayah_mark_scale: f32,
    /// The border's size against the design's own: 1 is the mushaf's proportion. The
    /// pattern scales as a whole, so a bigger border has fewer repeats on each side and a
    /// smaller one more; nothing is stretched. 0 is 1, but no more than a narrow screen has
    /// room for.
    pub page_frame_scale: f32,
    /// The size of the labels around the text against the print's. 0 is 1. Labels inside a
    /// border take the size of their plaque.
    pub label_scale: f32,
    /// The page is one of an open mushaf: it stands at the binding, on the left of an odd page
    /// and on the right of an even one. The room for the marks in the margin, and what a border
    /// leaves blank beside itself, are then on the outer side of every page, with a mark or
    /// without one, so the text keeps its place as the reader turns the pages. Without this a
    /// page stands in the middle of its room.
    pub at_binding: bool,
    /// Which kinds are drawn as line art: only their constant-width strokes, the same
    /// drawing with the fills taken away, in the page's own ink. A bitmask of
    /// [`LINE_ART_AYAH_MARK`], [`LINE_ART_SURAH_HEADER`], [`LINE_ART_PAGE_FRAME`] and
    /// [`LINE_ART_MARGIN_FRAME`]; 0 draws every kind in colour.
    pub line_art: u32,
    /// The page is dark. Every colour of the designs keeps its hue and takes a lightness that
    /// reads on a dark page: the pen lines turn light, the pale tints turn dark, and the
    /// strong colours stay in the middle. A colour of `colors` is used as it is.
    pub dark: bool,
    /// Colour overrides as (ornament, part, colour). Every part left out keeps the
    /// design's own printed colour.
    pub colors: Vec<(u32, u16, Rgba)>,
}

impl Default for DressSpec {
    fn default() -> Self {
        DressSpec {
            ayah_mark: NONE,
            surah_header: NONE,
            page_frame: NONE,
            margin_frame: NONE,
            lettering: NONE,
            labels: 0,
            gap: crate::defaults::BORDER_GAP,
            gap_y: None,
            band_gap: 0.0,
            ayah_mark_scale: 0.0,
            page_frame_scale: 0.0,
            label_scale: 0.0,
            at_binding: false,
            line_art: 0,
            dark: false,
            colors: vec![],
        }
    }
}

impl DressSpec {
    /// Whether the labels say anything of a surah, of a division, and the page number.
    pub(crate) fn label_groups(&self) -> (bool, bool, bool) {
        let has = |bits: u32| self.labels & bits != 0;
        (has(LABELS_SURAH_NAME | LABELS_SURAH_NUMBER), has(LABELS_JUZ), has(LABELS_PAGE_NUMBER))
    }
}

/// Line art for the medallions ([`DressSpec::line_art`]).
pub const LINE_ART_AYAH_MARK: u32 = 1;
/// Line art for the surah bands.
pub const LINE_ART_SURAH_HEADER: u32 = 2;
/// Line art for the border.
pub const LINE_ART_PAGE_FRAME: u32 = 4;
/// Line art for the frames around the marks in the margin.
pub const LINE_ART_MARGIN_FRAME: u32 = 8;
/// Line art for every kind.
pub const LINE_ART_ALL: u32 = 15;

/// The lettering of a spec that names none: the one the worn border names; else that of the
/// mushaf whose other ornaments are worn; else [`PAGE_LETTERING`]'s; else the first by style id.
/// Where a file or an add put a lettering in the set never decides.
fn default_lettering(set: &OrnamentSet, frame: Option<&Ornament>, worn: [Option<&Ornament>; 3]) -> u32 {
    let lettering = |style: &str| set.find(OrnamentKind::Lettering, style);
    let named = |frame: &Ornament| frame.border().and_then(|b| lettering(&b.lettering));
    let of_mushaf = |style: &str| match set.find(OrnamentKind::PageFrame, style) {
        Some(i) => named(&set.ornaments[i]),
        None => lettering(FRAME_LETTERINGS.iter().find(|m| m.0 == style).map_or(style, |m| m.1)),
    };
    let first = || {
        let all = set.ornaments.iter().enumerate().filter(|(_, o)| o.kind == OrnamentKind::Lettering);
        all.min_by_key(|(_, o)| &o.style).map(|(i, _)| i)
    };
    // a frame whose print letters in its own way says so beside what a 1.0 engine reads
    let own = |o: &Ornament| {
        let frame = o.border().map(|b| &b.own_lettering).or(o.margin_frame().map(|f| &f.own_lettering));
        frame.and_then(|style| lettering(style))
    };
    let found = frame
        .and_then(|f| own(f).or_else(|| named(f)))
        .or_else(|| worn.into_iter().flatten().find_map(own))
        .or_else(|| worn.into_iter().flatten().find_map(|o| of_mushaf(&o.style)));
    found.or_else(|| lettering(PAGE_LETTERING)).or_else(first).map_or(NONE, |i| i as u32)
}

/// The [`DressSpec::line_art`] bit of one kind. A lettering has none: it is one ink already.
pub fn line_art_bit(kind: OrnamentKind) -> u32 {
    // the frame of an opening page is the page frame of its two pages
    let kind = if kind == OrnamentKind::OpeningFrame { OrnamentKind::PageFrame } else { kind };
    (1 << kind as u32) & LINE_ART_ALL
}

/// One placed outline.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct OrnamentDraw {
    /// The outline's number: [`Page::dress_outline`] and [`crate::Passage::dress_outline`]
    /// answer its path. One set never gives a number to another outline.
    pub outline: u32,
    /// The colour of a flat draw, and the middle colour of a gradient.
    pub color: Rgba,
    /// `kind | ODF_EVENODD | ODF_STROKE | ODF_MITRE | ODF_LINEAR | ODF_RADIAL`
    pub flags: u32,
    /// Stroke width in the outline's own units (0 when filled).
    pub stroke_width: f32,
    /// Index into [`Ornament::parts`].
    pub part: u32,
    /// The placement this draw is drawn under: the same index a page draw carries, into
    /// the layout's placements. Without a layout it is the printed line. [`NONE`] for the
    /// border and the labels, which are drawn in layout space with no group transform.
    pub placement: u32,
    /// The gradient's stops: a run of [`Dress::stops`]. Empty for a flat colour.
    pub first_stop: u32,
    pub n_stops: u32,
    /// `a, b, c, d, e, f` of an SVG matrix: from the outline's units into page units.
    pub transform: [f32; 6],
}

pub const ODF_EVENODD: u32 = 1 << 8;
/// A stroke, with round caps and round joins.
pub const ODF_STROKE: u32 = 2 << 8;
/// The stroke's joins are mitred, up to 8 times its width, as the pen lines of a border are.
pub const ODF_MITRE: u32 = 4 << 8;
/// Painted with the stops from (0, 0) to (1, 0), in the outline's own units.
pub const ODF_LINEAR: u32 = 8 << 8;
/// Painted with the stops from (0, 0) out to the unit circle, in the outline's own units.
pub const ODF_RADIAL: u32 = 16 << 8;

/// The ornaments placed on a page.
#[derive(Clone, Debug)]
pub struct Dress {
    /// Everything to paint, in drawing order.
    pub draws: Vec<OrnamentDraw>,
    /// The colours of the gradients that `draws` name.
    pub stops: Vec<GradientStop>,
    /// The labels and their places, from the top of the page down.
    pub labels: Vec<PageLabel>,
    /// `x, y, w, h` in page units: everything the page shows, the border and the room for
    /// labels included. Without a layout it is in the space of the printed page.
    pub view_box: [f32; 4],
    pub n_ayah_marks: u32,
    pub n_surah_headers: u32,
    /// Repeats along the four sides of the border.
    pub n_frame_repeats: u32,
    /// Counts up when what is painted can have changed: a new dress, a layout that differs from
    /// the one before it, and a new page ink. A host caches the raster of this layer, and this
    /// is what tells it the raster is stale. Each page counts its own, so a raster belongs to
    /// one page.
    pub revision: u32,
    pub(crate) worn: Worn,
}

impl Dress {
    /// What the page was asked to wear.
    pub fn spec(&self) -> &DressSpec {
        &self.worn.spec
    }

    /// The lettering the labels are drawn in: the spec's own, or the one taken for it.
    /// [`NONE`] when the page shows no label, or the set has no lettering.
    pub fn lettering(&self) -> u32 {
        self.worn.lettering
    }
}

/// What a page wears, whatever its layout is.
#[derive(Clone, Debug)]
pub(crate) struct Worn {
    pub ornaments: Arc<Ornaments>,
    pub spec: DressSpec,
    /// The lettering the labels are drawn in, or [`NONE`].
    lettering: u32,
    /// The left and right ends of the medallions' ink in page units, where the print has the
    /// rings: what a printed layout's crop leaves room for. `None` without medallions.
    mark_reach: Option<(f32, f32)>,
    /// How far a medallion reaches from the centre of its ring, sideways, in page units.
    pub mark_half_width: Option<f32>,
    /// True when the labels put a mark in this page's margin.
    pub has_margin_mark: bool,
    /// How wide the widest mark of the margin is, in units of the lettering. It is the same on
    /// every page.
    pub mark_width: f32,
    /// The style rules hiding the printed rings and bands, so undressing puts them back.
    hidden: Vec<Handle>,
    /// The border and the margin frames as they were last put together. The page keeps them
    /// alive while it wears them.
    joined: Vec<Arc<Joined>>,
    /// The decorated frame of this opening page, when the set has one in the page frame's
    /// style. It takes the place of the page frame and the band on a page that is not reflowed.
    pub opening: Option<u32>,
    /// The page's ink the labels and the line art were last drawn in.
    ink: Rgba,
}

impl Worn {
    pub(crate) fn ornament(&self, index: u32, kind: OrnamentKind) -> Option<&Ornament> {
        self.ornaments.set().ornaments.get(index as usize).filter(|o| o.kind == kind)
    }
    /// The page border.
    pub fn frame(&self) -> Option<&Ornament> {
        self.ornament(self.spec.page_frame, OrnamentKind::PageFrame)
    }
    pub fn lettering(&self) -> Option<&Lettering> {
        self.ornament(self.lettering, OrnamentKind::Lettering)?.lettering()
    }
}

/// `[a c e; b d f]`, enough for everything placement needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tf {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub e: f32,
    pub f: f32,
}

impl Tf {
    pub const IDENTITY: Tf = Tf { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };
    /// `self` applied after `o` (SVG nesting order).
    pub fn then(&self, o: &Tf) -> Tf {
        Tf {
            a: self.a * o.a + self.c * o.b,
            b: self.b * o.a + self.d * o.b,
            c: self.a * o.c + self.c * o.d,
            d: self.b * o.c + self.d * o.d,
            e: self.a * o.e + self.c * o.f + self.e,
            f: self.b * o.e + self.d * o.f + self.f,
        }
    }
    pub fn apply(&self, x: f32, y: f32) -> (f32, f32) {
        (self.a * x + self.c * y + self.e, self.b * x + self.d * y + self.f)
    }
    /// The factor a stroke width is multiplied by (SVG's rule for a non-uniform matrix).
    pub fn stroke_scale(&self) -> f32 {
        (self.a * self.d - self.b * self.c).abs().sqrt()
    }
    pub fn scale(sx: f32, sy: f32) -> Tf {
        Tf { a: sx, d: sy, ..Tf::IDENTITY }
    }
    /// The transform that takes this one back, or `None` when it flattens the plane.
    pub fn inverse(&self) -> Option<Tf> {
        let det = self.a * self.d - self.b * self.c;
        if !det.is_finite() || det == 0.0 {
            return None;
        }
        let (a, b, c, d) = (self.d / det, -self.b / det, -self.c / det, self.a / det);
        Some(Tf { a, b, c, d, e: -(a * self.e + c * self.f), f: -(b * self.e + d * self.f) })
    }
    fn matrix(&self) -> [f32; 6] {
        [self.a, self.b, self.c, self.d, self.e, self.f]
    }
}

impl From<[f32; 6]> for Tf {
    fn from([a, b, c, d, e, f]: [f32; 6]) -> Tf {
        Tf { a, b, c, d, e, f }
    }
}

/// How much of a band's slot height a surah title may fill under reflow; the rest is air.
const BAND_FILL: f32 = 0.9;

/// The stroke width of line art drawn from a design's fills, in asset units: the width
/// the catalogue's own linework has on a design 100 units tall.
const LINE_ART_WIDTH: f32 = 1.25;

/// The medallion of a margin mark is a light tint behind its words: this much of the colour of
/// the border beside it, or this much of the page's ink where there is no colour to take. Both
/// are out of 255.
const MEDALLION_TINT: u32 = 80;
const MEDALLION_INK: u32 = 40;

/// One ornament's colours after the spec's overrides.
pub(crate) struct Palette {
    colors: Vec<Rgba>,
    /// The parts the host gave a colour of its own.
    given: Vec<bool>,
    dark: bool,
    /// The part of the design's own linework, if it has any.
    line: Option<u16>,
    /// The one colour of line art.
    ink: Rgba,
}

impl Palette {
    fn color(&self, part: u16) -> Rgba {
        self.colors.get(part as usize).copied().unwrap_or(0)
    }

    /// A stop of a gradient in `part`. A colour the host gives keeps the shading: it takes the
    /// place of the hue, and the stop's own alpha stays.
    fn stop(&self, part: u16, color: Rgba) -> Rgba {
        if self.given.get(part as usize).copied().unwrap_or(false) {
            let given = self.color(part);
            let alpha = ((color & 0xff) * (given & 0xff) + 127) / 255;
            return given & 0xffff_ff00 | alpha;
        }
        if self.dark {
            on_dark(color, false)
        } else {
            color
        }
    }
}

impl Palette {
    /// Take the design's other inks, but for the parts the host has coloured itself.
    fn take_inks(&mut self, inks: &[(u16, Rgba)]) {
        for &(part, rgba) in inks {
            let part = usize::from(part);
            if self.given.get(part) == Some(&false) {
                self.colors[part] = if self.dark { on_dark(rgba, self.line == Some(part as u16)) } else { rgba };
            }
        }
    }
}

/// The colours of ornament `index` under `spec`. Line art takes the `ink` of the page's text. A
/// passage has no ink of its own, and `None` keeps the pen colour of the design.
pub(crate) fn palette(o: &Ornament, index: u32, spec: &DressSpec, ink: Option<Rgba>) -> Palette {
    let line = o.part_index("line");
    let shown = |(i, p): (usize, &Part)| {
        if spec.dark {
            on_dark(p.color, line == Some(i as u16))
        } else {
            p.color
        }
    };
    let mut colors: Vec<Rgba> = o.parts.iter().enumerate().map(shown).collect();
    let mut given = vec![false; colors.len()];
    for &(oi, part, rgba) in &spec.colors {
        if oi == index {
            if let Some(slot) = colors.get_mut(part as usize) {
                *slot = rgba;
                given[part as usize] = true;
            }
        }
    }
    // A design with no linework is drawn as the outlines of its fills. Its last painted part is
    // the one a host names to give them a colour.
    let last = || colors.iter().rposition(|c| c & 0xff != 0);
    let ink = match (line.map(usize::from).or_else(last), ink) {
        (Some(i), ink) => ink.filter(|_| !given[i]).unwrap_or(colors[i]),
        (None, ink) => ink.unwrap_or(crate::DEFAULT_INK),
    };
    Palette { colors, given, dark: spec.dark, line, ink }
}

/// A printed colour as a dark page shows it, at the same hue. Lightness is OKLab's, which is
/// close to what the eye sees.
///
/// An ink, and every grey, has its lightness turned round: black lines come out light and pale
/// tints dark. A strong colour is not turned round. On a page this dark the brown or the navy a
/// border is painted in would come out as salmon or sky blue, the brightest thing on the
/// screen. It goes to the middle instead, dark enough under the light lines and light enough
/// over the page.
pub(crate) fn on_dark(rgba: Rgba, is_ink: bool) -> Rgba {
    /// The lightness white turns into, a little above a dark page's, and that of black.
    const FROM: f32 = 0.27;
    const TO: f32 = 0.93;
    /// The lightness of a strong colour, and how much of what it lacks from the middle a
    /// darker one keeps.
    const MIDDLE: f32 = 0.55;
    const SHADE: f32 = 0.25;
    /// The chroma up to which a colour is a grey, and from which it is a strong colour.
    const GREY: f32 = 0.03;
    const STRONG: f32 = 0.075;
    let linear = |c: u32| {
        let c = c as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let coded = |c: f32| {
        let c = if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
        (c.clamp(0.0, 1.0) * 255.0).round() as u32
    };
    let (r, g, b) = (linear(rgba >> 24), linear(rgba >> 16 & 0xff), linear(rgba >> 8 & 0xff));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    let light = 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s;
    let a = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
    let bb = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;
    let light = light.clamp(0.0, 1.0);
    let turned = FROM + (1.0 - light) * (TO - FROM);
    let middle = (MIDDLE - SHADE * (0.5 - light).max(0.0)).min(FROM + 0.9 * (1.0 - light));
    let strong = if is_ink { 0.0 } else { ((a.hypot(bb) - GREY) / (STRONG - GREY)).clamp(0.0, 1.0) };
    let light = turned + (middle - turned) * strong;
    // A strong colour can leave the screen's range at its new lightness: it is paled until it
    // is back inside, so its hue does not turn.
    let at = |chroma: f32| {
        let (a, b) = (a * chroma, bb * chroma);
        let l = (light + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
        let m = (light - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
        let s = (light - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
        [
            4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
            -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
            -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
        ]
    };
    let mut chroma = 1.0;
    while chroma > 0.05 && at(chroma).iter().any(|&c| !(-0.001..=1.001).contains(&c)) {
        chroma -= 0.05;
    }
    let [r, g, b] = at(chroma).map(coded);
    r << 24 | g << 16 | b << 8 | rgba & 0xff
}

/// Collects the draws of a dress.
pub(crate) struct Builder<'a> {
    pub ornaments: &'a Ornaments,
    line_art: u32,
    /// The colours of a lettering's two parts.
    label_colors: [Rgba; 2],
    pub draws: Vec<OrnamentDraw>,
    pub stops: Vec<GradientStop>,
    /// The borders and margin frames whose outlines `draws` name.
    joined: Vec<Arc<Joined>>,
}

impl<'a> Builder<'a> {
    pub fn new(ornaments: &'a Ornaments, line_art: u32) -> Builder<'a> {
        Builder { ornaments, line_art, label_colors: [0; 2], draws: vec![], stops: vec![], joined: vec![] }
    }

    /// Draw a medallion or a band through `tf`.
    pub fn place(&mut self, o: &Ornament, pal: &Palette, tf: &Tf, placement: u32) {
        self.run(o.asset.outlines, o, pal, tf, placement);
    }

    /// Draw one run of the outlines of `o` through `tf`.
    pub fn run(&mut self, outlines: Outlines, o: &Ornament, pal: &Palette, tf: &Tf, placement: u32) {
        // Line art keeps the design's own linework. A design with none (a font marker)
        // is drawn as the outlines of its fills instead.
        let line_art = self.line_art & line_art_bit(o.kind) != 0;
        for path in outlines.range() {
            let Some(p) = self.ornaments.set().paths.get(path as usize) else {
                continue;
            };
            if line_art && pal.line.is_some() && Some(p.part) != pal.line {
                continue;
            }
            self.path(path, p, o, pal, tf, placement);
        }
    }

    fn path(&mut self, path: u32, p: &OrnamentPath, o: &Ornament, pal: &Palette, tf: &Tf, placement: u32) {
        let line_art = self.line_art & line_art_bit(o.kind) != 0;
        let own = pal.color(p.part);
        if own & 0xff == 0 {
            return;
        }
        let evenodd = if p.flags & OPF_EVENODD != 0 { ODF_EVENODD } else { 0 };
        let mut draw = OrnamentDraw {
            outline: path,
            color: if line_art { pal.ink } else { own },
            flags: o.kind as u32 | evenodd,
            part: p.part as u32,
            placement,
            transform: tf.matrix(),
            ..OrnamentDraw::default()
        };
        if p.flags & OPF_STROKE != 0 {
            draw.flags |= ODF_STROKE;
            draw.stroke_width = p.stroke_width as f32 / o.quant as f32;
        } else if line_art && pal.line.is_none() {
            draw.flags |= ODF_STROKE;
            draw.stroke_width = LINE_ART_WIDTH;
        }
        if let Some(g) = self.ornaments.set().gradients.get(p.gradient as usize) {
            draw.transform = tf.then(&Tf::from(g.matrix)).matrix();
            draw.first_stop = self.stops.len() as u32;
            draw.n_stops = g.stops.len() as u32;
            draw.flags |= match g.kind {
                GradientKind::Linear => ODF_LINEAR,
                GradientKind::Radial => ODF_RADIAL,
            };
            let stop = |s: &GradientStop| GradientStop { color: pal.stop(p.part, s.color), ..*s };
            self.stops.extend(g.stops.iter().map(stop));
            draw.color = self.stops[draw.first_stop as usize + g.stops.len() / 2].color;
        }
        self.draws.push(draw);
    }

    /// Draw a border or a margin frame. `tf` takes its units into page units.
    pub fn joined(&mut self, joined: Arc<Joined>, o: &Ornament, pal: &Palette, tf: &Tf) {
        self.layers(&joined, o, pal, tf);
        self.joined.push(joined);
    }

    fn layers(&mut self, joined: &Joined, o: &Ornament, pal: &Palette, tf: &Tf) {
        if self.line_art & line_art_bit(o.kind) != 0 {
            // the solid shapes that line art keeps lie under every pen line
            for (i, l) in joined.layers.iter().enumerate() {
                if l.flags & (OPF_STROKE | OPF_GRADIENT) == 0 && o.line_layers().contains(&l.layer) {
                    self.layer(joined, i, pal.ink, o, tf);
                }
            }
            for (i, l) in joined.layers.iter().enumerate() {
                if l.flags & OPF_STROKE != 0 {
                    self.layer(joined, i, pal.ink, o, tf);
                }
            }
            return;
        }
        for (i, l) in joined.layers.iter().enumerate() {
            if !l.is_shade() {
                self.layer(joined, i, pal.color(l.part), o, tf);
                continue;
            }
            for (piece, at) in &joined.pieces {
                let tf = tf.then(at);
                for path in piece.range() {
                    if let Some(p) = self.ornaments.set().paths.get(path as usize).filter(|p| l.holds(p)) {
                        self.path(path, p, o, pal, &tf, NONE);
                    }
                }
            }
        }
    }

    /// Draw layer `i`, which all the pieces share, in one colour.
    fn layer(&mut self, joined: &Joined, i: usize, color: Rgba, o: &Ornament, tf: &Tf) {
        if color & 0xff == 0 {
            return;
        }
        let l = &joined.layers[i];
        let stroke = l.flags & OPF_STROKE != 0;
        self.draws.push(OrnamentDraw {
            outline: joined.first + i as u32,
            color,
            flags: o.kind as u32
                | if l.flags & OPF_EVENODD != 0 { ODF_EVENODD } else { 0 }
                | if stroke { ODF_STROKE | ODF_MITRE } else { 0 },
            stroke_width: if stroke { l.stroke_width as f32 / o.quant as f32 } else { 0.0 },
            part: l.part as u32,
            placement: NONE,
            transform: tf.matrix(),
            ..OrnamentDraw::default()
        });
    }

    /// Draw a label of the lettering, in its ink or its medallion colour.
    pub fn label(&mut self, outlines: Outlines, part: u16, quant: f32, tf: &Tf) {
        let color = self.label_colors[part.min(1) as usize];
        for path in outlines.range() {
            let Some(p) = self.ornaments.set().paths.get(path as usize) else {
                continue;
            };
            if color & 0xff == 0 {
                continue;
            }
            let stroke = p.flags & OPF_STROKE != 0;
            self.draws.push(OrnamentDraw {
                outline: path,
                color,
                flags: OrnamentKind::Lettering as u32
                    | if p.flags & OPF_EVENODD != 0 { ODF_EVENODD } else { 0 }
                    | if stroke { ODF_STROKE } else { 0 },
                stroke_width: if stroke { p.stroke_width as f32 / quant } else { 0.0 },
                part: part as u32,
                placement: NONE,
                transform: tf.matrix(),
                ..OrnamentDraw::default()
            });
        }
    }
}

/// The size of a medallion against the ring it replaces.
fn ayah_mark_scale(o: &Ornament, spec: &DressSpec) -> f32 {
    if spec.ayah_mark_scale > 0.0 {
        spec.ayah_mark_scale
    } else if o.ring_scale > 0.0 {
        o.ring_scale
    } else if o.lineage == Lineage::Scan {
        crate::defaults::AYAH_MARK_SCALE_SCAN
    } else {
        1.0
    }
}

/// Where a medallion goes on a printed ring of radius `r`: as tall as the ring times the spec's
/// size, its aspect kept, and its slot centre on `(cx, cy)`, the numeral's centre, so the
/// numeral sits where the design leaves room for it. A page's dress and a passage's place their medallions with this.
pub(crate) fn ayah_mark_tf(o: &Ornament, spec: &DressSpec, cx: f32, cy: f32, r: f32) -> Tf {
    let (scx, scy) = o.asset.slot_center();
    let s = 2.0 * r * ayah_mark_scale(o, spec) / o.asset.height().max(f32::EPSILON);
    Tf { a: s, b: 0.0, c: 0.0, d: s, e: cx - s * scx, f: cy - s * scy }
}

/// Every outline a medallion can draw, whatever its colours and line art: each path but the
/// slot, with the transform into the units of its asset. With them, the widest half stroke
/// that the colour drawing or the line art puts down, in the same units. A page and a passage
/// measure the room a medallion takes from this, so a host that turns line art on, as in dark
/// mode, does not move the page or a row break.
pub(crate) fn ayah_mark_reach<'a>(ornaments: &'a Ornaments, o: &Ornament) -> (Vec<(&'a Outline, Tf)>, f32) {
    let set = ornaments.set();
    let (line, slot) = (o.part_index("line"), o.part_index("slot"));
    // a design with no linework is drawn as line art from its fills, at this width
    let mut half = if line.is_none() { LINE_ART_WIDTH / 2.0 } else { 0.0 };
    let mut out = Vec::new();
    for path in o.asset.outlines.range() {
        let Some(p) = set.paths.get(path as usize).filter(|p| Some(p.part) != slot) else {
            continue;
        };
        let Some(outline) = ornaments.path_outline(path) else {
            continue;
        };
        if p.flags & OPF_STROKE != 0 {
            half = half.max(p.stroke_width as f32 / o.quant as f32 / 2.0);
        }
        out.push((outline, set.gradients.get(p.gradient as usize).map_or(Tf::IDENTITY, |g| g.matrix.into())));
    }
    (out, half)
}

/// The left and right ends of the ink a medallion can put down, in the units of its asset.
fn ayah_mark_extent(ornaments: &Ornaments, o: &Ornament) -> Option<(f32, f32)> {
    ayah_mark_box(ornaments, o).map(|[x0, _, x1, _]| (x0, x1))
}

/// The box a medallion draws in, `x0, y0, x1, y1` in the units of its asset.
pub(crate) fn ayah_mark_box(ornaments: &Ornaments, o: &Ornament) -> Option<[f32; 4]> {
    let (outlines, half) = ayah_mark_reach(ornaments, o);
    let boxes = outlines.iter().filter_map(|(outline, tf)| {
        // a gradient's space is turned against the asset's: its corners bound the drawing
        let ((x0, x1), (y0, y1)) = (outline.extent_x()?, outline.extent_y()?);
        let corners = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| tf.apply(x, y));
        let start = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
        Some(corners.iter().fold(start, |b, c| [b[0].min(c.0), b[1].min(c.1), b[2].max(c.0), b[3].max(c.1)]))
    });
    let b = boxes.reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])?;
    Some([b[0] - half, b[1] - half, b[2] + half, b[3] + half])
}

/// Where the text and the bands of a page are, in the space of its layout.
struct Laid {
    /// The text box: left, top, width, height.
    text: [f32; 4],
    /// The left and right edges of a band.
    column: (f32, f32),
}

impl Page {
    /// The placement a path is drawn under: its reflow group, or its printed line.
    pub(crate) fn placement_of_path(&self, path: u32) -> u32 {
        match &self.layout {
            Some(l) if !l.path_group.is_empty() => l.path_group[path as usize],
            _ => self.geom.table[path as usize].line,
        }
    }

    /// The transform a placement index stands for: the layout's group, or identity
    /// without a layout.
    fn placement_at(&self, index: u32) -> Placement {
        let p = self.layout.as_ref().and_then(|l| l.groups.get(index as usize)).copied().unwrap_or(Placement::IDENTITY);
        Placement { kx: if p.kx != 0.0 { p.kx } else { 1.0 }, ky: if p.ky != 0.0 { p.ky } else { 1.0 }, ..p }
    }

    /// How far a surah title may grow under reflow before it outgrows the band it is
    /// dressed in: the most a title's `header_scale` may be, in page units, so that the
    /// tallest title still sits inside the band's slot with some air. Infinite when the
    /// page is not dressed in a band. `column` is how wide a band is on this layout.
    pub(crate) fn band_banner_cap(&self, column: f32) -> f32 {
        let Some(worn) = self.dress.as_ref().map(|d| &d.worn) else {
            return f32::INFINITY;
        };
        let band = worn.ornament(worn.spec.surah_header, OrnamentKind::SurahHeader);
        let Some((o, slot)) = band.and_then(|o| Some((o, o.asset.slot?))) else {
            return f32::INFINITY;
        };
        let bw = (column - 2.0 * worn.spec.band_gap).max(f32::EPSILON);
        let slot_h = slot[3] * bw / o.asset.width().max(f32::EPSILON);
        let title_h = self.surah_headers().iter().map(|h| h.title_y1 - h.title_y0).fold(0.0, f32::max);
        if title_h <= 0.0 {
            return f32::INFINITY;
        }
        BAND_FILL * slot_h / title_h
    }

    /// The band behind a surah name on a reflowed page whose column runs from `column.0` to
    /// `column.1`: its left and right edges, and how far it reaches above and below the middle
    /// of the name, in page units. `None` when the page is not dressed in a band.
    pub(crate) fn reflow_band(&self, column: (f32, f32)) -> Option<[f32; 4]> {
        let worn = self.dress.as_ref().map(|d| &d.worn)?;
        let o = worn.ornament(worn.spec.surah_header, OrnamentKind::SurahHeader)?;
        let (vb, centre) = (o.asset.view_box, o.asset.slot_center().1);
        let bw = (column.1 - column.0 - 2.0 * worn.spec.band_gap).max(f32::EPSILON);
        let k = bw / o.asset.width().max(f32::EPSILON);
        let left = (column.0 + column.1 - bw) / 2.0;
        Some([left, left + bw, (centre - vb[1]) * k, (vb[1] + vb[3] - centre) * k])
    }

    /// The crop a printed layout makes, `(left, right)` in page units: the host's, each 0 or
    /// more, narrowed where a medallion reaches past it. A medallion is centred on its printed
    /// ring and is often wider than the ring, so at the end of a line it can reach past a crop
    /// the host measured from the words. The crop gives way rather than the medallion: moved
    /// off its ring, the numeral inside it would be off centre.
    pub(crate) fn dressed_crop(&self, left: f32, right: f32) -> (f32, f32) {
        let (left, right) = (left.max(0.0), right.max(0.0));
        match self.dress.as_ref().and_then(|d| d.worn.mark_reach) {
            Some((x0, x1)) => (left.min(x0.max(0.0)), right.min((self.width() - x1).max(0.0))),
            None => (left, right),
        }
    }

    /// The page's viewBox: `x, y, w, h`. A dressed page's border and labels grow it.
    pub fn view_box(&self) -> [f32; 4] {
        match &self.dress {
            Some(d) => d.view_box,
            None => [0.0, 0.0, self.width(), self.height()],
        }
    }

    /// What the page wears, placed on its current layout.
    pub fn dress_of(&self) -> Option<&Dress> {
        self.dress.as_ref()
    }

    /// The path of an outline that a draw of this page's dress names. `None` for any other
    /// number.
    pub fn dress_outline(&self, outline: u32) -> Option<&Outline> {
        let worn = &self.dress.as_ref()?.worn;
        worn.ornaments.outline(&worn.joined, outline)
    }

    /// The labels of the page and their places, in viewport px through the current layout, or
    /// in page units with no layout. Empty when the page shows none.
    pub fn dress_labels(&self) -> Vec<PageLabel> {
        let Some(d) = &self.dress else { return vec![] };
        let (scale, ox, oy) = self.layout.as_ref().map_or((1.0, 0.0, 0.0), |l| (l.scale, l.offset_x, l.offset_y));
        let at = |b: [f32; 4]| [ox + b[0] * scale, oy + b[1] * scale, ox + b[2] * scale, oy + b[3] * scale];
        let view = |l: &PageLabel| PageLabel {
            place: at(l.place),
            ink: if l.is_drawn { at(l.ink) } else { l.ink },
            baseline: oy + l.baseline * scale,
            ..*l
        };
        d.labels.iter().map(view).collect()
    }

    /// Take the ornaments off: the printed rings and bands come back, and the page is laid
    /// out again without the border and the labels.
    pub fn undress(&mut self) {
        if self.take_dress() {
            self.relayout_dressed();
        }
    }

    /// Remove the dress and its hiding rules, and leave the layout alone. True when the page
    /// was dressed.
    fn take_dress(&mut self) -> bool {
        let Some(d) = self.dress.take() else {
            return false;
        };
        for h in d.worn.hidden {
            self.styles.remove_engine(h);
        }
        self.state_dirty = true;
        true
    }

    /// Bring the current layout up to date with a new dress, or with none: it is made again
    /// from its own spec. A border and labels are part of the page, so the scale and the
    /// leading follow them; a band caps how far a reflowed title may grow; and the crop gives
    /// way to the medallions.
    fn relayout_dressed(&mut self) {
        // Taken out, so the new layout is not compared with it: the dress has to be placed even
        // when the page stays where it was.
        match self.layout.take().map(|l| l.spec) {
            Some(spec) => {
                self.layout(&spec);
            }
            None => self.redress(),
        }
    }

    /// Place the ornaments against the current layout. It bumps the revision whether or not the
    /// draws come out the same, because a layout can move their placements alone.
    pub(crate) fn redress(&mut self) {
        // The page keeps its dress meanwhile: what stands around the text is measured from it.
        let Some(worn) = self.dress.as_ref().map(|d| d.worn.clone()) else {
            return;
        };
        self.dress_revision = self.dress_revision.wrapping_add(1);
        self.dress = Some(self.build_dress(worn));
    }

    /// Draw the labels and the line art in the page's ink when it has changed: a theme, or a
    /// new default ink. [`Page::refresh_display`] does it too. This one starts no transition, so
    /// a host can read a dress before it ticks the page.
    pub fn refresh_dress_ink(&mut self) {
        let ink = self.styles.page_ink();
        let Some(worn) = self.dress.as_ref().map(|d| &d.worn).filter(|w| w.ink != ink) else {
            return;
        };
        if worn.spec.labels != 0 || worn.spec.line_art != 0 {
            self.redress();
        }
    }

    /// Put other ornaments on this page, and labels around it. Returns `None`, and leaves the
    /// page undressed, when an index is out of range or names an ornament of another kind,
    /// when a band has no slot or a frame no pieces, or when the spec asks for nothing.
    /// Replaces any previous dress. A laid-out page is laid out again from its own spec: the
    /// border and the labels are part of the page, inside its padding.
    pub fn dress(&mut self, ornaments: &Arc<Ornaments>, spec: &DressSpec) -> Option<&Dress> {
        let was_dressed = self.take_dress();
        let Some(mut worn) = self.worn(ornaments, spec) else {
            if was_dressed {
                self.relayout_dressed();
            }
            return None;
        };
        if spec.ayah_mark != NONE {
            worn.hidden.push(self.styles.add_engine(Selector::Kind(PathKind::AyahMarkOrnament), Paint::HIDDEN));
        }
        if spec.surah_header != NONE || worn.opening.is_some() {
            for p in self.surah_name_ornament_paths() {
                worn.hidden.push(self.styles.add_engine(Selector::Path(p), Paint::HIDDEN));
            }
        }
        self.state_dirty = true;
        self.dress = Some(Dress {
            draws: vec![],
            stops: vec![],
            labels: vec![],
            view_box: [0.0; 4],
            n_ayah_marks: 0,
            n_surah_headers: 0,
            n_frame_repeats: 0,
            revision: self.dress_revision,
            worn,
        });
        self.relayout_dressed();
        self.dress.as_ref()
    }

    /// Check a spec against the set, and measure what no layout changes.
    fn worn(&self, ornaments: &Arc<Ornaments>, spec: &DressSpec) -> Option<Worn> {
        let set = ornaments.set();
        let pick = |i: u32, kind: OrnamentKind| -> Option<Option<&Ornament>> {
            if i == NONE {
                return Some(None);
            }
            set.ornaments.get(i as usize).filter(|o| o.kind == kind).map(Some)
        };
        let mark = pick(spec.ayah_mark, OrnamentKind::AyahMark)?;
        let header = pick(spec.surah_header, OrnamentKind::SurahHeader)?;
        let frame = pick(spec.page_frame, OrnamentKind::PageFrame)?;
        let margin_frame = pick(spec.margin_frame, OrnamentKind::MarginFrame)?;
        let lettering = pick(spec.lettering, OrnamentKind::Lettering)?;
        let labels = spec.labels & LABELS_ALL;
        if mark.is_none() && header.is_none() && frame.is_none() && labels == 0 {
            return None;
        }
        // A band is placed by its slot, the title's window, and a frame is made of pieces. One
        // without them cannot be placed, so it is refused, not drawn as nothing.
        if header.is_some_and(|o| o.asset.slot.is_none())
            || frame.is_some_and(|o| o.border().is_none())
            || margin_frame.is_some_and(|o| o.margin_frame().is_none())
        {
            return None;
        }
        let lettering = match lettering {
            Some(_) => spec.lettering,
            None if labels == 0 => NONE,
            None => default_lettering(set, frame, [margin_frame, header, mark]),
        };
        let extent = mark.and_then(|o| Some((o, ayah_mark_extent(ornaments, o)?)));
        let mut mark_reach: Option<(f32, f32)> = None;
        let mut half: Option<f32> = None;
        if let Some((o, (x0, x1))) = extent {
            for m in self.ayah_marks().iter().filter(|m| m.r > 0.0) {
                let (cx, cy) = self.numeral_centre(&self.data().decorations[m.decoration as usize], (m.cx, m.cy));
                let tf = ayah_mark_tf(o, spec, cx, cy, m.r);
                let (lo, hi) = (tf.a * x0 + tf.e, tf.a * x1 + tf.e);
                mark_reach = Some(mark_reach.map_or((lo, hi), |(a, b)| (a.min(lo), b.max(hi))));
                half = Some(half.unwrap_or(0.0).max(m.cx - lo).max(hi - m.cx));
            }
        }
        let letters = set.ornaments.get(lettering as usize).and_then(|o| o.lettering());
        let has_margin_mark =
            labels & LABELS_MARGIN_MARK != 0 && !self.is_opening_page() && self.has_margin_mark(letters);
        let framed = margin_frame.and_then(|o| o.margin_frame());
        let mark_width =
            framed.map_or_else(|| margin_frame::widest_plain(letters), |f| margin_frame::widest(f, letters));
        Some(Worn {
            ornaments: ornaments.clone(),
            spec: DressSpec { labels, ..spec.clone() },
            lettering,
            mark_reach,
            mark_half_width: half,
            has_margin_mark,
            mark_width,
            hidden: vec![],
            joined: vec![],
            opening: frame
                .filter(|_| self.is_opening_page())
                .and_then(|f| set.find(OrnamentKind::OpeningFrame, &f.style))
                .map(|i| i as u32),
            ink: self.styles.page_ink(),
        })
    }

    /// Where the text is on the current layout, or on the printed page without one.
    fn laid(&self) -> (Laid, crate::surround::Surround) {
        if let Some(l) = &self.layout {
            let text = [l.laid_left, l.laid_top, l.laid_width, l.laid_height];
            return (Laid { text, column: l.column }, l.around.clone());
        }
        let p = self.unlaid();
        let text = [p.text.left, p.text.head, p.text.width, p.block_h - p.text.head - p.text.foot];
        (Laid { text, column: self.printed_column(&p.text) }, p.around)
    }

    /// Place everything the page wears and make the display list. Pure: it reads the page
    /// and the current layout and changes neither.
    fn build_dress(&self, mut worn: Worn) -> Dress {
        let (laid, around) = self.laid();
        let [left, top, w, h] = laid.text;
        let margin = around.margin();
        let view_box = [left - margin[0], top - margin[1], w + margin[0] + margin[2], h + margin[1] + margin[3]];
        let ornaments = worn.ornaments.clone();
        let spec = &worn.spec;
        let mut b = Builder::new(&ornaments, spec.line_art);
        worn.ink = self.styles.page_ink();
        b.label_colors = label_colors(&worn);

        // the decorated frame of an opening page, on the printed layout alone
        let printed = self.layout.as_ref().is_some_and(|l| l.reflow.is_none());
        let art = worn.opening.filter(|_| printed);
        // the style of the decorated frame, where one is drawn
        let mut opening_of = None;
        if let Some((o, index)) = art.and_then(|i| Some((worn.ornament(i, OrnamentKind::OpeningFrame)?, i))) {
            if let Some(frame) = self.opening_art(o, &around, laid.text) {
                opening_of = Some(o.style.as_str());
                let tf = Tf { a: frame.scale, b: 0.0, c: 0.0, d: frame.scale, e: frame.x, f: frame.y };
                b.run(frame.outlines, o, &palette(o, index, spec, Some(worn.ink)), &tf, NONE);
            }
        }

        // the labels are prepared first: a border is made as its names need it
        let lettering = worn.ornament(worn.lettering, OrnamentKind::Lettering);
        let margin_frame = worn.ornament(spec.margin_frame, OrnamentKind::MarginFrame).map(|o| Framed {
            index: spec.margin_frame,
            ornament: o,
            palette: palette(o, spec.margin_frame, spec, Some(worn.ink)),
        });
        // an enlarged page that left its surround out has no labels either
        let bare = self.layout.as_ref().is_some_and(|l| l.reflow.is_some() && !l.spec.keep_surround);
        let labelled = (spec.labels != 0 && !bare && !self.is_opening_page()).then(|| Labelled {
            page: self,
            labels: spec.labels,
            lettering: lettering.and_then(|o| o.lettering()),
            quant: lettering.map_or(1.0, |o| o.quant as f32),
            border: worn.frame().and_then(|o| o.border()),
            margin_frame,
            around: &around,
            text: laid.text,
        });
        let head = labelled.as_ref().and_then(Labelled::plaque_head);

        let mut n_frame_repeats = 0;
        let fit = head.as_ref().map(|h| &h.fit).or(around.border.as_ref());
        if let (Some(o), Some(fit), None) = (worn.frame(), fit, art) {
            if let Some(joined) = ornaments.border(spec.page_frame, fit) {
                let (x, y) = (left - around.line.0, top - around.line.1);
                let mut tf = Tf { a: fit.unit, b: 0.0, c: 0.0, d: fit.unit * fit.tall, e: x, f: y };
                // The number of the page says which side of the opening it is, not where a host
                // shows it. The frame's art alone mirrors, never the writing.
                if o.border().is_some_and(|b| b.left_mirrored) && self.data().header.page.is_multiple_of(2) {
                    (tf.a, tf.e) = (-fit.unit, x + fit.width * fit.unit);
                }
                b.joined(joined, o, &palette(o, spec.page_frame, spec, Some(worn.ink)), &tf);
                let sides = &fit.sides;
                n_frame_repeats = (sides.top.len() + sides.bottom.len() + 2 * sides.upright.len()) as u32;
            }
        }

        // The band is as wide as the text column and its slot's vertical centre sits on the
        // printed title's. The column is a measurement of the mushaf, never of this page's
        // ink: pages 1 and 2 hold one short surah centred in the column, and a band measured
        // from their lines would come out a third of the width it has on the other 602 pages.
        let mut n_surah_headers = 0;
        if let Some(o) = worn.ornament(spec.surah_header, OrnamentKind::SurahHeader).filter(|_| art.is_none()) {
            let pal = palette(o, spec.surah_header, spec, Some(worn.ink));
            let vb = o.asset.view_box;
            let (_, scy) = o.asset.slot_center();
            let (x0, x1) = laid.column;
            let bw = (x1 - x0 - 2.0 * spec.band_gap).max(f32::EPSILON);
            let k = bw / o.asset.width().max(f32::EPSILON);
            for h in self.surah_headers() {
                if h.title_x1 <= h.title_x0 || h.title_y1 <= h.title_y0 {
                    continue;
                }
                // The column is a laid-out measurement and the title's placement maps its
                // printed ink into the laid-out page, moving it and, under reflow, scaling
                // it. The band is worked out where it must land, then taken back through the
                // inverse of that placement, so the host's transform puts it there.
                let placement = self.placement_of_path(self.data.decorations[h.decoration as usize].first_path);
                let pl = self.placement_at(placement);
                let tcy = pl.ky * (h.title_y0 + h.title_y1) / 2.0 + pl.dy;
                let (x, y) = ((x0 + x1 - bw) / 2.0 - vb[0] * k, tcy - scy * k);
                let tf =
                    Tf { a: k / pl.kx, b: 0.0, c: 0.0, d: k / pl.ky, e: (x - pl.dx) / pl.kx, f: (y - pl.dy) / pl.ky };
                b.place(o, &pal, &tf, placement);
                n_surah_headers += 1;
            }
        }

        // The medallion is as tall as the printed ring, keeps its aspect, and puts its
        // slot centre on the ring's centre, so the numeral sits where the design leaves
        // room for it. Only the ring is replaced; the numeral is the print's own ink.
        let mut n_ayah_marks = 0;
        if let Some(o) = worn.ornament(spec.ayah_mark, OrnamentKind::AyahMark) {
            let mut pal = palette(o, spec.ayah_mark, spec, Some(worn.ink));
            // inside the frame of its own print's opening, that print may ink it otherwise
            if opening_of == Some(o.style.as_str()) {
                pal.take_inks(&o.opening_inks);
            }
            for m in self.ayah_marks() {
                if m.r <= 0.0 {
                    continue;
                }
                let path = if m.ornament_path != NONE {
                    m.ornament_path
                } else {
                    self.data.decorations[m.decoration as usize].first_path
                };
                let (cx, cy) = self.numeral_centre(&self.data().decorations[m.decoration as usize], (m.cx, m.cy));
                b.place(o, &pal, &ayah_mark_tf(o, spec, cx, cy, m.r), self.placement_of_path(path));
                n_ayah_marks += 1;
            }
        }

        let labels = labelled.map_or_else(Vec::new, |l| l.place(&mut b, head));
        let Builder { draws, stops, joined, .. } = b;
        worn.joined = joined;
        Dress {
            draws,
            stops,
            labels,
            view_box,
            n_ayah_marks,
            n_surah_headers,
            n_frame_repeats,
            revision: self.dress_revision,
            worn,
        }
    }
}

/// The colours a page's labels are drawn in, unless the host gives others: the page's ink, and
/// a light tint for the medallions behind the marks in the margin.
fn label_colors(worn: &Worn) -> [Rgba; 2] {
    let given = |part: u16| {
        let hits = worn.spec.colors.iter().rev().find(|c| c.0 == worn.lettering && c.1 == part);
        hits.map(|c| c.2)
    };
    let tint = |color: Rgba, share: u32| color & 0xffff_ff00 | ((color & 0xff) * share / 255);
    let spec = &worn.spec;
    let ground = worn.frame().filter(|_| spec.line_art & LINE_ART_PAGE_FRAME == 0).and_then(|o| {
        let color = palette(o, spec.page_frame, spec, None).color(o.border()?.ground);
        (color & 0xff != 0).then_some(color)
    });
    let medallion = ground.map_or(tint(worn.ink, MEDALLION_INK), |color| tint(color, MEDALLION_TINT));
    [given(0).unwrap_or(worn.ink), given(1).unwrap_or(medallion)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{mushaf, mushaf_page, ornaments, COLUMN_CENTRE, COLUMN_W};
    use crate::style::LAYER_TOP;
    use crate::{LayoutSpec, ReflowSpec};
    use qvp_format::ornaments::Opening;
    use qvp_format::testing::{
        ornament_set, AYAH_MARK, LETTERING, MARGIN_FRAME, PAGE_FRAME, PLAQUED_FRAME, SURAH_HEADER,
    };

    /// One ornament of each kind and every label.
    fn all() -> DressSpec {
        DressSpec { margin_frame: MARGIN_FRAME, labels: LABELS_ALL, ..unlabelled() }
    }
    fn unlabelled() -> DressSpec {
        DressSpec { ayah_mark: AYAH_MARK, surah_header: SURAH_HEADER, page_frame: PAGE_FRAME, ..DressSpec::default() }
    }
    fn screen(w: f32, h: f32) -> LayoutSpec {
        LayoutSpec { viewport_w: w, viewport_h: h, ..LayoutSpec::default() }
    }
    /// Enlarged with the surround kept: these tests read the border and the labels.
    fn zoomed(zoom: f32) -> LayoutSpec {
        let reflow = Some(ReflowSpec { zoom, ..ReflowSpec::default() });
        LayoutSpec { reflow, keep_surround: true, ..screen(390.0, 844.0) }
    }
    fn of_kind(d: &Dress, kind: OrnamentKind) -> Vec<OrnamentDraw> {
        d.draws.iter().filter(|t| t.flags & 0xff == kind as u32).copied().collect()
    }
    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 2e-2
    }

    /// A print may ink its medallion otherwise inside the frame of its opening pages.
    #[test]
    fn a_medallion_takes_other_inks_inside_its_own_decorated_frame_alone() {
        const PLANTED: u32 = 0xff00ffff;
        let mut raw = ornament_set();
        let style = raw.ornaments[PAGE_FRAME as usize].style.clone();
        let medallion = &mut raw.ornaments[AYAH_MARK as usize];
        assert_eq!(medallion.style, style);
        medallion.opening_inks = vec![(1, PLANTED)];
        let mut frame = raw.ornaments[AYAH_MARK as usize].clone();
        (frame.kind, frame.opening_inks) = (OrnamentKind::OpeningFrame, vec![]);
        let window = [frame.asset.view_box; 2];
        let second = frame.asset.outlines;
        frame.extra = Extra::Opening(Box::new(Opening { second, text: window, name: window, prints: vec![] }));
        let plain = Arc::new(Ornaments::new(raw.clone()));
        raw.ornaments.push(frame);
        let framed = Arc::new(Ornaments::new(raw.clone()));
        raw.ornaments.last_mut().unwrap().style = "another".into();
        let other = Arc::new(Ornaments::new(raw));

        // whether any part of a medallion of the laid-out page takes the planted ink
        let inked = |set: &Arc<Ornaments>, page: u16, spec: DressSpec, layout: LayoutSpec| {
            let mut p = mushaf(page);
            p.dress(set, &spec).unwrap();
            p.layout(&layout);
            let d = p.dress(set, &spec).unwrap();
            let marks = of_kind(d, OrnamentKind::AyahMark);
            assert!(marks.iter().any(|t| t.part == 1), "no medallion drawn");
            marks.iter().any(|t| t.part == 1 && t.color == PLANTED)
        };
        let page = screen(390.0, 844.0);
        assert!(inked(&framed, 1, unlabelled(), page));
        assert!(inked(&framed, 2, unlabelled(), page));
        assert!(!inked(&framed, 3, unlabelled(), page), "another page");
        assert!(!inked(&plain, 1, unlabelled(), page), "no decorated frame in the set");
        assert!(!inked(&other, 1, unlabelled(), page), "no decorated frame of this style");
        let unframed = DressSpec { page_frame: NONE, ..unlabelled() };
        assert!(!inked(&framed, 1, unframed, page), "no page frame worn");
        assert!(!inked(&framed, 1, unlabelled(), zoomed(2.0)), "not the printed layout");
        let given = DressSpec { colors: vec![(AYAH_MARK, 1, 0x00ff00ff)], ..unlabelled() };
        assert!(!inked(&framed, 1, given, page), "the host's colour wins");
    }

    /// A frame may name the lettering of its own print beside the one 1.0 takes.
    /// A left page, one of an even number, carries the mirror image of the right page's frame:
    /// the frame's art and nothing else.
    #[test]
    fn a_mirrored_frame_is_mirrored_on_left_pages_and_nothing_else_is() {
        let worn = |page: u16, mirrored: bool| {
            let mut raw = ornament_set();
            if let Extra::Border(b) = &mut raw.ornaments[PAGE_FRAME as usize].extra {
                b.left_mirrored = mirrored;
            }
            let mut p = mushaf(page);
            let spec = DressSpec { labels: LABELS_ALL, ..unlabelled() };
            p.dress(&Arc::new(Ornaments::new(raw)), &spec).unwrap().clone()
        };
        // what the frame draws that a plain one does not, and the other way round
        let (plain, mirrored) = (worn(6, false), worn(6, true));
        assert_eq!(plain.draws.len(), mirrored.draws.len());
        let frame = |d: &Dress| of_kind(d, OrnamentKind::PageFrame);
        // the middle line of the frame, the same for every one of its draws
        let (a, z) = (frame(&plain), frame(&mirrored));
        let middle = (a[0].transform[4] + z[0].transform[4]) / 2.0;
        assert!(!a.is_empty());
        for (a, z) in a.iter().zip(&z) {
            let [sa, sd] = [a.transform, z.transform];
            assert!(near(sd[0], -sa[0]) && near(sd[3], sa[3]) && near(sd[5], sa[5]), "{sa:?} {sd:?}");
            assert!(near(sd[4], 2.0 * middle - sa[4]), "one line for all: {sa:?} {sd:?}");
        }
        let rest = |d: &Dress| {
            let other = d.draws.iter().filter(|t| t.flags & 0xff != OrnamentKind::PageFrame as u32);
            other.map(|t| (t.outline, t.transform)).collect::<Vec<_>>()
        };
        assert_eq!(rest(&plain), rest(&mirrored), "no writing and no other ornament moves");
        // a right page is the same either way
        assert_eq!(frame(&worn(5, false)), frame(&worn(5, true)));
    }

    #[test]
    fn a_frame_s_own_lettering_comes_before_the_one_1_0_takes() {
        let taken = |own: bool| {
            let mut raw = ornament_set();
            let mut mine = raw.ornaments[LETTERING as usize].clone();
            mine.style = "mine".into();
            raw.ornaments.push(mine);
            if let Extra::Border(b) = &mut raw.ornaments[PAGE_FRAME as usize].extra {
                b.own_lettering = if own { "mine".into() } else { String::new() };
            }
            let set = Arc::new(Ornaments::new(raw));
            let mut p = Page::from_data(mushaf_page(3, 5)).unwrap();
            let spec = DressSpec { page_frame: PAGE_FRAME, labels: LABELS_ALL, ..DressSpec::default() };
            let lettering = p.dress(&set, &spec).unwrap().lettering();
            set.set().ornaments[lettering as usize].style.clone()
        };
        assert_eq!(taken(true), "mine");
        assert_ne!(taken(false), "mine");
    }

    /// With no frame to name one, the labels take the same lettering whatever order the files of
    /// a set were added in.
    #[test]
    fn the_default_lettering_does_not_depend_on_the_order_of_a_set() {
        let named = |styles: &[&str]| {
            let mut set = ornament_set();
            let one = set.ornaments[LETTERING as usize].clone();
            for style in styles {
                set.ornaments.push(Ornament { style: (*style).to_owned(), ..one.clone() });
            }
            set.ornaments.remove(LETTERING as usize);
            let set: Arc<Ornaments> = Arc::new(set.into());
            let mut p = mushaf(3);
            let spec = DressSpec { labels: LABELS_ALL, ..DressSpec::default() };
            let taken = p.dress(&set, &spec).unwrap().lettering();
            set.set().ornaments[taken as usize].style.clone()
        };
        assert_eq!(named(&["b", "a"]), "a");
        assert_eq!(named(&["a", "b"]), "a");
        assert_eq!(named(&["a", PAGE_LETTERING, "b"]), PAGE_LETTERING);
    }

    /// The pieces of a letter layer are drawn under indices past the page's own paths. A border
    /// around enlarged text is measured from all that is drawn, the pieces too.
    #[test]
    fn a_border_fits_enlarged_text_of_a_page_with_its_letter_layer() {
        let mut p = crate::fixtures::letters_page();
        p.layout(&zoomed(2.0));
        assert!(p.dress(&ornaments(), &all()).is_some());
        assert!(!p.layout_draw_list().is_empty());
        p.layout(&zoomed(3.0));
        assert!(p.dress_of().is_some_and(|d| !d.draws.is_empty()));
    }

    /// The box of a draw, `x0, y0, x1, y1`, in the space of the layout: through its own matrix
    /// and the placement a host draws it under.
    fn draw_box(p: &Page, t: &OrnamentDraw) -> [f32; 4] {
        let o = p.dress_outline(t.outline).unwrap();
        let ((x0, x1), (y0, y1)) = (o.extent_x().unwrap(), o.extent_y().unwrap());
        let (tf, pl) = (Tf::from(t.transform), p.placement_at(t.placement));
        let corners = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| {
            let (x, y) = tf.apply(x, y);
            (pl.kx * x + pl.dx, pl.ky * y + pl.dy)
        });
        corners.iter().fold([f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY], |b, c| {
            [b[0].min(c.0), b[1].min(c.1), b[2].max(c.0), b[3].max(c.1)]
        })
    }

    /// The box everything of the dress is in, in viewport px.
    fn view_box_px(p: &Page) -> [f32; 4] {
        let (l, [x, y, w, h]) = (p.current_layout().unwrap(), p.view_box());
        let at = |x: f32, y: f32| [l.offset_x + x * l.scale, l.offset_y + y * l.scale];
        let ([x0, y0], [x1, y1]) = (at(x, y), at(x + w, y + h));
        [x0, y0, x1, y1]
    }

    #[test]
    fn every_ornament_is_placed_from_the_page_s_own_measurements() {
        for number in [3u16, 4] {
            let mut p = mushaf(number);
            let d = p.dress(&ornaments(), &unlabelled()).unwrap().clone();
            assert_eq!((d.n_ayah_marks, d.n_surah_headers), (5, 1));
            assert!(d.n_frame_repeats > 20, "{}", d.n_frame_repeats);

            // the scanned medallion is half as tall again as the ring, with its slot's centre on
            // the ring's; its octagon is 110 by 100 units and the slot's centre is (55, 50)
            let ring = p.ayah_marks()[0];
            let marks = of_kind(&d, OrnamentKind::AyahMark);
            assert_eq!(marks.len(), 5 * 3, "an octagon, a petal and a pen line, and no slot");
            assert_eq!(marks[1].flags & !0xff, ODF_RADIAL);
            let [x0, y0, x1, y1] = draw_box(&p, &marks[0]);
            assert!(near(y1 - y0, 3.0 * ring.r) && near((x1 - x0) / (y1 - y0), 1.1), "{x0} {y0} {x1} {y1}");
            assert!(near((x0 + x1) / 2.0, ring.cx) && near((y0 + y1) / 2.0, ring.cy));
            assert!(marks.iter().all(|t| t.placement != NONE), "a medallion moves with its line");

            // the band is as wide as the text and centred where the print centres its titles
            let [x0, y0, x1, y1] = draw_box(&p, &of_kind(&d, OrnamentKind::SurahHeader)[0]);
            let title = p.surah_headers()[0];
            assert!(near(x1 - x0, COLUMN_W), "{}", x1 - x0);
            assert!(near((x0 + x1) / 2.0, COLUMN_CENTRE[usize::from(number % 2 == 0)]));
            assert!(near((y0 + y1) / 2.0, (title.title_y0 + title.title_y1) / 2.0));

            // the border has the same air on both sides of the column, not of the sheet
            let border = of_kind(&d, OrnamentKind::PageFrame);
            assert!(border.iter().all(|t| t.placement == NONE), "a border belongs to no line");
            let [x0, _, x1, _] = draw_box(&p, &border[0]);
            assert!(near((x0 + x1) / 2.0, COLUMN_CENTRE[usize::from(number % 2 == 0)]));
            assert!(
                d.view_box[0] < 0.0 && d.view_box[1] < 0.0 && d.view_box[2] > p.width() && d.view_box[3] > p.height()
            );
        }
    }

    #[test]
    fn a_border_is_a_few_outlines_in_the_order_they_are_painted() {
        let mut p = mushaf(3);
        let d = p.dress(&ornaments(), &DressSpec { page_frame: PAGE_FRAME, ..DressSpec::default() }).unwrap().clone();
        let flat: Vec<_> = d.draws.iter().filter(|t| t.n_stops == 0).collect();
        // the ground, the tint of the flowers, the pen line and the solid line-art shape
        assert_eq!(flat.len(), 4, "a layer is one outline, whatever the number of repeats");
        assert_eq!(flat.iter().map(|t| t.part).collect::<Vec<_>>(), [4, 1, 2, 4], "bottom layer first");
        let pen = flat[3];
        assert_eq!(pen.flags & !0xff, ODF_STROKE | ODF_MITRE);
        assert!(near(pen.stroke_width, 0.4));
        assert!(flat.iter().all(|t| t.transform == flat[0].transform));
        // each joint has its own shade, in its own place
        let shades: Vec<_> = d.draws.iter().filter(|t| t.n_stops > 0).collect();
        assert_eq!(shades.len() as u32, d.n_frame_repeats - 4, "a flower between two repeats");
        for t in &shades {
            assert_eq!(t.flags & !0xff, ODF_LINEAR);
            assert!((t.first_stop + t.n_stops) as usize <= d.stops.len());
            assert_eq!(d.stops[t.first_stop as usize].offset, 0.0);
        }
        // every draw names an outline, and no other number does
        assert!(d.draws.iter().all(|t| p.dress_outline(t.outline).is_some_and(|o| !o.ops.is_empty())));
        assert_eq!(p.dress_outline(u32::MAX), None);
        p.undress();
        assert_eq!(p.dress_outline(d.draws[0].outline), None);
    }

    #[test]
    fn hides_the_printed_ring_and_undress_puts_the_page_back() {
        let mut p = mushaf(3);
        let plain = p.layout(&screen(390.0, 844.0)).clone();
        let mark = p.ayah_marks()[0];
        assert_ne!(p.color_of(mark.ornament_path) & 0xff, 0);
        p.dress(&ornaments(), &all()).unwrap();
        assert_eq!(p.color_of(mark.ornament_path) & 0xff, 0, "the ring is hidden");
        assert_ne!(p.color_of(mark.ayah_number_path) & 0xff, 0, "the numeral is the print's own ink");
        assert_ne!(p.current_layout().unwrap().scale, plain.scale);
        p.undress();
        assert!(p.dress_of().is_none() && p.dress_labels().is_empty());
        assert_ne!(p.color_of(mark.ornament_path) & 0xff, 0);
        assert_eq!(p.view_box(), [0.0, 0.0, p.width(), p.height()]);
        assert_eq!(*p.current_layout().unwrap(), plain);
    }

    #[test]
    fn a_native_surah_frame_is_hidden_under_a_band() {
        let (mut p, frame, _, _) = crate::fixtures::page_with_surah_frame(true);
        let frame = frame.unwrap();
        assert_ne!(p.color_of(frame) & 0xff, 0);
        p.dress(&ornaments(), &DressSpec { surah_header: SURAH_HEADER, ..DressSpec::default() }).unwrap();
        assert_eq!(p.color_of(frame) & 0xff, 0);
        p.undress();
        assert_ne!(p.color_of(frame) & 0xff, 0);
    }

    #[test]
    fn the_hiding_survives_a_style_clear_a_host_rule_and_a_host_s_handle() {
        let mut p = mushaf(3);
        let mark = p.ayah_marks()[0];
        p.dress(&ornaments(), &all()).unwrap();
        p.styles.clear();
        p.styles.clear_layer(LAYER_TOP);
        assert_eq!(p.color_of(mark.ornament_path) & 0xff, 0, "the ring stays hidden");
        p.style_in(LAYER_TOP, Selector::Ayah(mark.surah, mark.ayah), Paint::new(0xff0000ff));
        assert_eq!(p.color_of(mark.ayah_number_path), 0xff0000ff, "the host rule covers the ayah");
        assert_eq!(p.color_of(mark.ornament_path) & 0xff, 0, "an ayah rule does not bring the ring back");
        let hidden = p.dress.as_ref().unwrap().worn.hidden.clone();
        assert!(!hidden.is_empty());
        for &h in &hidden {
            assert_eq!(p.remove_style(h), 0);
            assert_eq!(p.recolor_style(h, Paint::new(0xff0000ff)), 0);
        }
        assert_eq!(p.color_of(mark.ornament_path) & 0xff, 0);
        p.undress();
        assert_eq!(p.color_of(mark.ornament_path), 0xff0000ff, "undressed, the host rule shows on the ring");
    }

    #[test]
    fn refuses_what_it_cannot_place() {
        let set = ornaments();
        let mut p = mushaf(3);
        p.layout(&screen(390.0, 844.0));
        let plain = p.current_layout().unwrap().clone();
        let refused = [
            DressSpec::default(),
            DressSpec { gap: 3.0, line_art: LINE_ART_ALL, ..DressSpec::default() },
            DressSpec { ayah_mark: SURAH_HEADER, ..all() },
            DressSpec { page_frame: LETTERING, ..all() },
            DressSpec { lettering: AYAH_MARK, ..all() },
            DressSpec { margin_frame: PAGE_FRAME, ..all() },
            // a frame around the marks of a page that shows none
            DressSpec { margin_frame: MARGIN_FRAME, ..DressSpec::default() },
            DressSpec { page_frame: 99, ..all() },
            // bits that stand for no label
            DressSpec { labels: 1 << 12, ..DressSpec::default() },
        ];
        for spec in refused {
            p.dress(&set, &all()).unwrap();
            assert!(p.dress(&set, &spec).is_none(), "{spec:?}");
            assert!(p.dress_of().is_none(), "a refused dress leaves the page undressed");
            assert_eq!(*p.current_layout().unwrap(), plain);
        }
        // a band is placed by its slot, and a frame is put together from its pieces
        let mut broken = ornament_set();
        broken.ornaments[SURAH_HEADER as usize].asset.slot = None;
        broken.ornaments[PAGE_FRAME as usize].extra = Extra::None;
        broken.ornaments[MARGIN_FRAME as usize].extra = Extra::None;
        let broken = Arc::new(Ornaments::new(broken));
        assert!(p.dress(&broken, &DressSpec { surah_header: SURAH_HEADER, ..DressSpec::default() }).is_none());
        assert!(p.dress(&broken, &DressSpec { page_frame: PAGE_FRAME, ..DressSpec::default() }).is_none());
        let marks = DressSpec { labels: LABELS_ALL, ..DressSpec::default() };
        assert!(p.dress(&broken, &DressSpec { margin_frame: MARGIN_FRAME, ..marks }).is_none());
        assert!(p.dress(&broken, &DressSpec { ayah_mark: AYAH_MARK, ..DressSpec::default() }).is_some());
        // labels alone are a dress, and so is each kind alone
        for spec in [
            DressSpec { labels: LABELS_PAGE_NUMBER, ..DressSpec::default() },
            DressSpec { ayah_mark: AYAH_MARK, ..DressSpec::default() },
            DressSpec { surah_header: SURAH_HEADER, ..DressSpec::default() },
            DressSpec { page_frame: PLAQUED_FRAME, ..DressSpec::default() },
        ] {
            assert!(p.dress(&set, &spec).is_some_and(|d| !d.draws.is_empty()), "{spec:?}");
        }
    }

    #[test]
    fn a_dressed_page_is_inside_its_padding() {
        let set = ornaments();
        // a page with no mark in its margin, with a hizb's, and with a quarter's
        for (number, quarter) in [(3u16, 0), (3, 5), (4, 6)] {
            for (frame, labels) in [
                (PAGE_FRAME, 0),
                (PAGE_FRAME, LABELS_ALL),
                (PLAQUED_FRAME, LABELS_ALL),
                (PLAQUED_FRAME, LABELS_PAGE_NUMBER),
                (NONE, LABELS_ALL),
            ] {
                let mut p = Page::from_data(mushaf_page(number, quarter)).unwrap();
                let spec = DressSpec { page_frame: frame, labels, ..all() };
                p.dress(&set, &spec).unwrap();
                for screen in [
                    screen(320.0, 568.0),
                    LayoutSpec { fill_height: true, ..screen(390.0, 844.0) },
                    LayoutSpec { fill_height: true, max_aspect_slack: 1.15, ..screen(1440.0, 900.0) },
                    zoomed(1.8),
                ] {
                    let screen =
                        LayoutSpec { pad_top: 24.0, pad_bottom: 20.0, pad_left: 8.0, pad_right: 6.0, ..screen };
                    let l = p.layout(&screen).clone();
                    let [x0, y0, x1, y1] = view_box_px(&p);
                    let name = format!("page {number}, frame {frame}, labels {labels:05b}, {screen:?}");
                    // the padding is outside everything, and a page that fills its box may leave a
                    // narrow blank strip on two opposite sides
                    let (left, right) = (x0 - 8.0, l.content_w - 6.0 - x1);
                    let (top, bottom) = (y0 - 24.0, l.content_h - 20.0 - y1);
                    assert!(near(left, right) && near(top, bottom), "{left} {right} {top} {bottom}: {name}");
                    assert!(left >= -0.02 && left < 0.05 * l.content_w, "{left}: {name}");
                    assert!(top >= -0.02 && top < 0.05 * l.content_h, "{top}: {name}");
                    // everything drawn is inside the box the page reports
                    let d = p.dress_of().unwrap();
                    let [vx, vy, vw, vh] = d.view_box;
                    for t in &d.draws {
                        let b = draw_box(&p, t);
                        let inside =
                            b[0] >= vx - 0.5 && b[1] >= vy - 0.5 && b[2] <= vx + vw + 0.5 && b[3] <= vy + vh + 0.5;
                        assert!(inside, "{b:?} in {:?}: {name}", d.view_box);
                    }
                }
            }
        }
    }

    #[test]
    fn a_bordered_page_fills_a_tall_box_and_plans_its_height() {
        let mut p = mushaf(3);
        p.dress(&ornaments(), &all()).unwrap();
        let box_ = LayoutSpec { fill_height: true, ..screen(390.0, 844.0) };
        let l = p.layout(&box_).clone();
        assert!((l.content_h - 844.0).abs() < 0.03 * 844.0, "{}", l.content_h);
        assert_eq!(l.fit_scale, 1.0);
        // the printed height is what the same page takes with no leading added
        let printed = p.printed_height(&box_);
        assert!(near(printed, p.layout(&screen(390.0, 844.0)).content_h));
        assert!(printed < l.content_h);
        // a box too wide for the page shows it whole, centred
        let wide = p.layout(&LayoutSpec { fill_height: true, ..screen(1200.0, 700.0) }).clone();
        assert!(wide.fit_scale < 1.0);
        assert!(near(wide.fit_scale * wide.content_h, 700.0));
        assert!(near(wide.fit_x, (1200.0 - wide.fit_scale * wide.content_w) / 2.0));
    }

    #[test]
    fn a_zoomed_border_keeps_its_size_and_grows_by_whole_repeats() {
        let mut p = mushaf(3);
        p.dress(&ornaments(), &unlabelled()).unwrap();
        let unit_px = |p: &Page| {
            let t = of_kind(p.dress_of().unwrap(), OrnamentKind::PageFrame)[0];
            t.transform[0] * p.current_layout().unwrap().scale
        };
        p.layout(&screen(390.0, 844.0));
        let (printed, repeats) = (unit_px(&p), p.dress_of().unwrap().n_frame_repeats);
        let mut before = 0;
        for zoom in [1.4, 1.8, 2.2] {
            let l = p.layout(&zoomed(zoom)).clone();
            assert!(l.reflow.is_some());
            assert!((unit_px(&p) / printed - 1.0).abs() < 1e-3, "{} at zoom {zoom}", unit_px(&p));
            let n = p.dress_of().unwrap().n_frame_repeats;
            assert!(n >= repeats && n >= before, "{n} repeats at zoom {zoom}, {repeats} printed");
            before = n;
            // the border starts at the top of the scrolled page
            assert!(near(view_box_px(&p)[1], 0.0));
        }
        assert!(before > repeats, "the page got longer");
    }

    #[test]
    fn under_reflow_an_ornament_takes_the_group_of_what_it_stands_on() {
        let mut p = mushaf(3);
        p.dress(&ornaments(), &unlabelled()).unwrap();
        let l = p.layout(&zoomed(2.0)).clone();
        assert!(!l.path_group.is_empty());
        let d = p.dress_of().unwrap();
        for (m, draws) in p.ayah_marks().iter().zip(of_kind(d, OrnamentKind::AyahMark).chunks(3)) {
            assert!(draws.iter().all(|t| t.placement == l.path_group[m.ornament_path as usize]));
        }
        let title = p.data().decorations[p.surah_headers()[0].decoration as usize].first_path;
        assert_eq!(of_kind(d, OrnamentKind::SurahHeader)[0].placement, l.path_group[title as usize]);
    }

    #[test]
    fn a_band_spans_the_text_at_every_zoom_with_its_title_inside() {
        let set = ornaments();
        for (page_frame, band_gap) in [(PAGE_FRAME, 0.0), (NONE, 0.0), (NONE, 5.0)] {
            let spec = DressSpec { surah_header: SURAH_HEADER, page_frame, band_gap, ..DressSpec::default() };
            let mut p = mushaf(4);
            for (layout, banner_zoom) in [(screen(390.0, 844.0), 0.0), (zoomed(2.0), 0.0), (zoomed(2.0), 1.0)] {
                p.undress();
                p.layout(&LayoutSpec { banner_zoom, ..layout });
                p.dress(&set, &spec).unwrap();
                let l = p.current_layout().unwrap().clone();
                let band = of_kind(p.dress_of().unwrap(), OrnamentKind::SurahHeader)[0];
                let [x0, y0, x1, y1] = draw_box(&p, &band);
                let (left, right) = l.column;
                assert!(near(x0 - left, band_gap) && near(right - x1, band_gap), "{x0}..{x1} in {left}..{right}");
                assert!(near((x0 + x1) / 2.0, (left + right) / 2.0));
                // the title is in the middle of the slot, which is 80 of the band's 100 units tall
                let title = p.surah_headers()[0];
                let pl = p.placement_at(band.placement);
                let (ty0, ty1) = (pl.ky * title.title_y0 + pl.dy, pl.ky * title.title_y1 + pl.dy);
                assert!(near((ty0 + ty1) / 2.0, (y0 + y1) / 2.0), "{ty0}..{ty1} in {y0}..{y1}");
                assert!(ty1 - ty0 <= 0.8 * (y1 - y0) + 0.02, "{ty0}..{ty1} in {y0}..{y1}");
            }
        }
    }

    #[test]
    fn the_sizes_are_knobs() {
        let set = ornaments();
        let mut p = mushaf(3);
        let r = p.ayah_marks()[0].r;
        for (scale, tall) in [(0.0, 3.0 * r), (1.0, 2.0 * r), (2.0, 4.0 * r)] {
            p.dress(&set, &DressSpec { ayah_mark: AYAH_MARK, ayah_mark_scale: scale, ..DressSpec::default() }).unwrap();
            let [_, y0, _, y1] = draw_box(&p, &p.dress_of().unwrap().draws[0]);
            assert!(near(y1 - y0, tall), "{} at {scale}", y1 - y0);
        }
        let mut border = |page_frame_scale: f32| {
            let spec = DressSpec { page_frame: PAGE_FRAME, page_frame_scale, ..DressSpec::default() };
            let d = p.dress(&set, &spec).unwrap();
            (d.draws[0].transform[0], d.n_frame_repeats)
        };
        let ((small, many), (own, some), (big, few)) = (border(0.5), border(1.0), border(2.0));
        assert!(small < 0.6 * own && big > 1.7 * own, "{small} {own} {big}");
        assert!(many > some && some > few, "{many} {some} {few}: a bigger pattern repeats less");
    }

    #[test]
    fn a_medallion_that_states_its_size_is_dressed_at_it() {
        let mut set = OrnamentSet::clone(&ornament_set());
        set.ornaments[AYAH_MARK as usize].ring_scale = 1.25;
        let set = Arc::new(Ornaments::new(OrnamentSet::decode(&set.encode()).unwrap()));
        let mut p = mushaf(3);
        let r = p.ayah_marks()[0].r;
        for (scale, tall) in [(0.0, 2.5 * r), (2.0, 4.0 * r)] {
            p.dress(&set, &DressSpec { ayah_mark: AYAH_MARK, ayah_mark_scale: scale, ..DressSpec::default() }).unwrap();
            let [_, y0, _, y1] = draw_box(&p, &p.dress_of().unwrap().draws[0]);
            assert!(near(y1 - y0, tall), "{} at {scale}", y1 - y0);
        }
    }

    #[test]
    fn a_medallion_follows_the_printed_numeral() {
        use qvp_format::{IBox, PathKind};
        let set = ornaments();
        let spec = DressSpec { ayah_mark: AYAH_MARK, ..DressSpec::default() };
        let drawn = |dx: i32, dy: i32| {
            let mut data = mushaf_page(3, 0);
            for p in data.paths.iter_mut().filter(|p| p.kind == PathKind::AyahNumber) {
                p.bbox = IBox { x0: p.bbox.x0 + dx, y0: p.bbox.y0 + dy, x1: p.bbox.x1 + dx, y1: p.bbox.y1 + dy };
            }
            let q = f32::from(data.header.quant);
            let mut p = Page::from_data(data).unwrap();
            p.dress(&set, &spec).unwrap();
            (draw_box(&p, &p.dress_of().unwrap().draws[0]), q)
        };
        let ([x0, y0, ..], q) = drawn(0, 0);
        let ([mx0, my0, ..], _) = drawn(30, 50);
        assert!(near(mx0 - x0, 30.0 / q) && near(my0 - y0, 50.0 / q), "moved {} {}", mx0 - x0, my0 - y0);
    }

    #[test]
    fn a_crop_gives_way_to_the_medallions_and_a_border_takes_the_margins() {
        let set = ornaments();
        let mut p = mushaf(3);
        let spec = DressSpec { ayah_mark: AYAH_MARK, ..DressSpec::default() };
        // the rings stand at the left end of their lines, so the left crop is the one that gives way
        let cropped = LayoutSpec { crop_left: 6.0, crop_right: 6.0, ..screen(390.0, 844.0) };
        let bare = p.layout(&cropped).clone();
        p.dress(&set, &spec).unwrap();
        let l = p.current_layout().unwrap().clone();
        assert!(l.scale < bare.scale);
        let reach = p.dress_of().unwrap().draws.iter().map(|t| draw_box(&p, t)[0]).fold(f32::INFINITY, f32::min);
        assert!(l.offset_x + reach * l.scale >= -0.02, "{reach}");
        // the other order gives the same page
        let mut q = mushaf(3);
        q.dress(&set, &spec).unwrap();
        q.layout(&cropped);
        assert_eq!(q.current_layout(), p.current_layout());
        assert_eq!(q.dress_of().unwrap().draws, p.dress_of().unwrap().draws);
        // a border takes the place of the printed margins, so a crop changes nothing
        p.dress(&set, &all()).unwrap();
        let with_crop = p.current_layout().unwrap().clone();
        let without = p.layout(&screen(390.0, 844.0)).clone();
        assert_eq!((with_crop.scale, with_crop.offset_x), (without.scale, without.offset_x));
    }

    #[test]
    fn a_tap_still_names_the_word_under_the_finger() {
        let mut p = mushaf(4);
        p.dress(&ornaments(), &all()).unwrap();
        for spec in [LayoutSpec { fill_height: true, ..screen(390.0, 844.0) }, zoomed(1.8)] {
            let l = p.layout(&spec).clone();
            for i in [0u32, 7, 31, 60] {
                let w = p.data().words[i as usize];
                let q = p.quant();
                let (x, y) = ((w.bbox.x0 + w.bbox.x1) as f32 / 2.0 / q, (w.bbox.y0 + w.bbox.y1) as f32 / 2.0 / q);
                let (vx, vy) = crate::fixtures::placed_point(&p, &l, w.first_path, x, y);
                assert_eq!(p.hit_test_view(vx, vy, &crate::HitOptions::default()).map(|h| h.word), Some(i));
            }
        }
    }

    #[test]
    fn line_art_keeps_the_pen_lines_in_the_page_s_ink() {
        let set = ornaments();
        let mut p = mushaf(3);
        p.set_default_ink(0x102030ff);
        let line_art = |bits| DressSpec { line_art: bits, ..unlabelled() };
        let d = p.dress(&set, &line_art(LINE_ART_ALL)).unwrap().clone();
        assert!(d.stops.is_empty() && d.draws.iter().all(|t| t.color == 0x102030ff && t.n_stops == 0));
        assert_eq!(of_kind(&d, OrnamentKind::AyahMark).len(), 5, "one pen line for each medallion");
        assert_eq!(of_kind(&d, OrnamentKind::SurahHeader).len(), 1);
        // a border keeps the solid shapes its design names as line art, under every pen line
        let border = of_kind(&d, OrnamentKind::PageFrame);
        assert_eq!(border.iter().map(|t| t.flags & ODF_STROKE).collect::<Vec<_>>(), [0, ODF_STROKE]);
        // and so does the frame of a mark in the margin
        let mut marked = Page::from_data(mushaf_page(3, 6)).unwrap();
        marked.set_default_ink(0x102030ff);
        let mark = |line_art| DressSpec { line_art, labels: LABELS_MARGIN_MARK, ..all() };
        let d = marked.dress(&set, &mark(LINE_ART_MARGIN_FRAME)).unwrap().clone();
        let frame = of_kind(&d, OrnamentKind::MarginFrame);
        assert_eq!(frame.iter().map(|t| t.flags & ODF_STROKE).collect::<Vec<_>>(), [0, ODF_STROKE]);
        assert!(frame.iter().all(|t| t.color == 0x102030ff));
        assert!(of_kind(&d, OrnamentKind::PageFrame).len() > 2, "the border keeps its colours");
        let d = marked.dress(&set, &mark(LINE_ART_PAGE_FRAME)).unwrap().clone();
        assert_eq!(of_kind(&d, OrnamentKind::MarginFrame).len(), 4);
        // one kind at a time
        let d = p.dress(&set, &line_art(LINE_ART_SURAH_HEADER)).unwrap().clone();
        assert_eq!(of_kind(&d, OrnamentKind::SurahHeader).len(), 1);
        assert_eq!(of_kind(&d, OrnamentKind::AyahMark).len(), 5 * 3);
        assert!(!d.stops.is_empty());
        // a colour the host gives the pen line wins over the page's ink
        let given = DressSpec { colors: vec![(AYAH_MARK, 4, 0xff0000ff)], ..line_art(LINE_ART_ALL) };
        let d = p.dress(&set, &given).unwrap().clone();
        assert!(of_kind(&d, OrnamentKind::AyahMark).iter().all(|t| t.color == 0xff0000ff));
        assert!(of_kind(&d, OrnamentKind::PageFrame).iter().all(|t| t.color == 0x102030ff));
    }

    #[test]
    fn line_art_outlines_a_design_that_has_no_pen_lines() {
        let mut raw = ornament_set();
        let marker = &mut raw.ornaments[AYAH_MARK as usize];
        marker.lineage = Lineage::Font;
        marker.asset.outlines.count = 1;
        marker.parts = [("c1", 0xfff8e7ff), ("c2", 0x083a3aff)]
            .map(|(name, color)| Part { name: name.into(), color, stroke: false })
            .into();
        let set = Arc::new(Ornaments::new(raw));
        let mut p = mushaf(3);
        let spec = DressSpec { ayah_mark: AYAH_MARK, line_art: LINE_ART_AYAH_MARK, ..DressSpec::default() };
        let d = p.dress(&set, &spec).unwrap().clone();
        for t in &d.draws {
            assert_ne!(t.flags & ODF_STROKE, 0);
            assert_eq!((t.stroke_width, t.color), (LINE_ART_WIDTH, crate::DEFAULT_INK));
        }
        // the part a host names to colour it is the last painted one
        let d = p.dress(&set, &DressSpec { colors: vec![(AYAH_MARK, 1, 0x00ff00ff)], ..spec }).unwrap().clone();
        assert!(d.draws.iter().all(|t| t.color == 0x00ff00ff));
        // a font marker is as tall as the ring it replaces, a scanned medallion half as much again
        let [_, y0, _, y1] = draw_box(&p, &d.draws[0]);
        assert!(near(y1 - y0, 2.0 * p.ayah_marks()[0].r));
    }

    #[test]
    fn a_colour_of_the_host_keeps_the_shading_of_its_part() {
        let mut p = mushaf(3);
        let own = p.dress(&ornaments(), &unlabelled()).unwrap().clone();
        let spec = DressSpec { colors: vec![(PAGE_FRAME, 3, 0x0080ff80), (PAGE_FRAME, 1, 0x00ff00ff)], ..unlabelled() };
        let d = p.dress(&ornaments(), &spec).unwrap().clone();
        let shade = |d: &Dress| {
            let t = *of_kind(d, OrnamentKind::PageFrame).iter().find(|t| t.n_stops > 0).unwrap();
            let run = t.first_stop as usize..(t.first_stop + t.n_stops) as usize;
            (t.color, d.stops[run].iter().map(|s| s.color).collect::<Vec<_>>())
        };
        assert_eq!(shade(&own), (0xe363a1ff, vec![0xffffffff, 0xe363a1ff, 0xe363a180]));
        // one hue, with the alpha of each stop on top of the given one
        assert_eq!(shade(&d), (0x0080ff80, vec![0x0080ff80, 0x0080ff80, 0x0080ff40]));
        assert!(of_kind(&d, OrnamentKind::PageFrame).iter().any(|t| t.part == 1 && t.color == 0x00ff00ff));
        assert!(of_kind(&d, OrnamentKind::SurahHeader).iter().any(|t| t.part == 1 && t.color == 0x00649bff));
        // a colour for a part that does not exist changes nothing
        let odd = DressSpec { colors: vec![(PAGE_FRAME, 77, 0xff), (99, 0, 0xff)], ..unlabelled() };
        assert_eq!(p.dress(&ornaments(), &odd).unwrap().stops, own.stops);
    }

    /// OKLab's lightness of a grey is its linear light's cube root.
    fn grey(level: u32) -> f32 {
        let c = level as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }.cbrt()
    }

    #[test]
    fn a_dark_page_turns_greys_round_and_keeps_strong_colours_in_the_middle() {
        let channels = |c: Rgba| [c >> 24, c >> 16 & 0xff, c >> 8 & 0xff];
        // black, white and a grey stay grey, and change places
        let [black, white, middle] = [0x000000ff, 0xffffffff, 0x808080ff].map(|c| channels(on_dark(c, false)));
        for [r, g, b] in [black, white, middle] {
            assert!(r.abs_diff(g) <= 1 && g.abs_diff(b) <= 1, "{r} {g} {b}");
        }
        assert!((grey(black[0]) - 0.93).abs() < 0.01 && (grey(white[0]) - 0.27).abs() < 0.01, "{black:?} {white:?}");
        assert!(white[0] < middle[0] && middle[0] < black[0]);
        // a dark brown and a navy keep their hue and end up neither as bright as a line nor as
        // dark as the page
        for (color, order) in [(0x6b3a16ffu32, [0, 1, 2]), (0x101a5cff, [2, 1, 0])] {
            let c = channels(on_dark(color, false));
            assert!(c[order[0]] > c[order[1]] && c[order[1]] >= c[order[2]], "{color:08x} became {c:?}");
            assert!((0x40..0xb0).contains(&c[order[0]]), "{color:08x} became {c:?}");
            // drawn as an ink, the same colour turns light
            assert!(channels(on_dark(color, true))[order[0]] > c[order[0]] + 0x20, "{color:08x}");
        }
        assert_eq!(on_dark(0x12345678, false) & 0xff, 0x78, "the alpha stays");

        // the pen lines of a dressed page come out light, its colours do not, and a host's own
        // colour is used as it is
        let mut p = mushaf(3);
        let dark = DressSpec { dark: true, colors: vec![(PAGE_FRAME, 2, 0xfedcbaff)], ..unlabelled() };
        let d = p.dress(&ornaments(), &dark).unwrap().clone();
        for t in of_kind(&d, OrnamentKind::PageFrame) {
            match t.part {
                4 => assert!(channels(t.color)[1] > 0x98, "{:08x}", t.color),
                2 => assert_eq!(t.color, 0xfedcbaff),
                _ => assert!(channels(t.color)[1] < 0x90, "{:08x}", t.color),
            }
        }
        assert_eq!(d.stops[0].color, on_dark(0xffffffff, false), "a shade turns with its part");
    }

    #[test]
    fn labels_and_line_art_follow_the_page_s_ink() {
        let set = ornaments();
        let mut p = mushaf(3);
        let ink = |p: &Page| of_kind(p.dress_of().unwrap(), OrnamentKind::Lettering)[0].color;
        p.dress(&set, &all()).unwrap();
        assert_eq!(ink(&p), crate::DEFAULT_INK);
        let before = p.dress_of().unwrap().revision;
        p.set_default_ink(0xe8e4dcff);
        p.refresh_dress_ink();
        assert_eq!(ink(&p), 0xe8e4dcff);
        assert_ne!(p.dress_of().unwrap().revision, before, "a host's cached raster is stale");
        let after = p.dress_of().unwrap().revision;
        p.refresh_dress_ink();
        assert_eq!(p.dress_of().unwrap().revision, after, "the same ink changes nothing");
        // a theme colours the whole page by a rule, and hiding the text is no colour
        p.style(Selector::Page, Paint::new(0x224466ff));
        p.style(Selector::Page, Paint::HIDDEN);
        p.refresh_dress_ink();
        assert_eq!(ink(&p), 0x224466ff);
        // a dress in the designs' own colours has nothing in the page's ink
        p.dress(&set, &unlabelled()).unwrap();
        let before = p.dress_of().unwrap().revision;
        p.set_default_ink(0x445566ff);
        p.refresh_dress_ink();
        assert_eq!(p.dress_of().unwrap().revision, before);
        // a colour of the host's own wins
        let given = DressSpec { colors: vec![(LETTERING, 0, 0xabcdefff)], ..all() };
        p.dress(&set, &given).unwrap();
        assert_eq!(ink(&p), 0xabcdefff);
    }

    #[test]
    fn a_margin_mark_is_tinted_by_the_border_beside_it() {
        let set = ornaments();
        let mut p = Page::from_data(mushaf_page(3, 6)).unwrap();
        let mut medallion = |spec: DressSpec| {
            let d = p.dress(&set, &DressSpec { labels: LABELS_ALL, ..spec }).unwrap();
            of_kind(d, OrnamentKind::Lettering).iter().find(|t| t.part == 1).map(|t| t.color).unwrap()
        };
        let frame = DressSpec { page_frame: PAGE_FRAME, ..DressSpec::default() };
        assert_eq!(medallion(frame.clone()), 0x00649b00 | MEDALLION_TINT);
        let dark = medallion(DressSpec { dark: true, ..frame.clone() });
        assert_eq!(dark, on_dark(0x00649bff, false) & 0xffffff00 | MEDALLION_TINT);
        // with no colour beside it, it is a tint of the page's ink
        let tint = crate::DEFAULT_INK & 0xffffff00 | MEDALLION_INK;
        assert_eq!(medallion(DressSpec { line_art: LINE_ART_ALL, ..frame.clone() }), tint);
        assert_eq!(medallion(DressSpec::default()), tint);
        assert_eq!(medallion(DressSpec { colors: vec![(LETTERING, 1, 0x12345678)], ..frame }), 0x12345678);
    }

    #[test]
    fn a_margin_frame_has_the_colours_of_its_own_design() {
        let set = ornaments();
        let mut p = Page::from_data(mushaf_page(3, 6)).unwrap();
        let ground = |d: &Dress| of_kind(d, OrnamentKind::MarginFrame).iter().find(|t| t.part == 1).unwrap().color;
        let own = p.dress(&set, &all()).unwrap().clone();
        assert_eq!(ground(&own), 0x00649bff);
        let dark = p.dress(&set, &DressSpec { dark: true, ..all() }).unwrap().clone();
        assert_eq!(ground(&dark), on_dark(0x00649bff, false));
        let given = DressSpec { colors: vec![(MARGIN_FRAME, 1, 0x12345678)], ..all() };
        let given = p.dress(&set, &given).unwrap().clone();
        assert_eq!(ground(&given), 0x12345678);
        // the page keeps every outline that its draws name, and no other page's
        for t in &own.draws {
            assert!(!p.dress_outline(t.outline).unwrap().ops.is_empty());
        }
        p.undress();
        assert!(own.draws.iter().all(|t| p.dress_outline(t.outline).is_none()));
    }

    #[test]
    fn a_new_layout_and_every_dress_has_a_new_revision() {
        let set = ornaments();
        let mut p = mushaf(3);
        let filled = LayoutSpec { fill_height: true, ..screen(390.0, 844.0) };
        let mut seen = vec![p.dress(&set, &all()).unwrap().revision];
        p.layout(&screen(390.0, 844.0));
        seen.push(p.dress_of().unwrap().revision);
        p.layout(&filled);
        seen.push(p.dress_of().unwrap().revision);
        // the same dress again, and one that leaves the text where it was
        seen.push(p.dress(&set, &all()).unwrap().revision);
        seen.push(p.dress(&set, &DressSpec { dark: true, ..all() }).unwrap().revision);
        p.undress();
        seen.push(p.dress(&set, &all()).unwrap().revision);
        assert!(seen.windows(2).all(|r| r[0] < r[1]), "{seen:?}");
    }

    #[test]
    fn the_same_layout_again_keeps_the_dress_and_its_revision() {
        let set = ornaments();
        let mut p = mushaf(3);
        p.dress(&set, &all()).unwrap();
        let reflowed = LayoutSpec {
            reflow: Some(ReflowSpec { zoom: 1.6, ..ReflowSpec::default() }),
            keep_surround: true,
            ..screen(390.0, 844.0)
        };
        for (spec, ink) in [(screen(390.0, 844.0), 0x336699ff), (reflowed, 0x996633ff)] {
            p.layout(&spec);
            let before = p.dress_of().unwrap().clone();
            assert!(!before.draws.is_empty());
            p.layout(&spec);
            let after = p.dress_of().unwrap();
            assert_eq!((after.revision, &after.draws, &after.labels), (before.revision, &before.draws, &before.labels));
            // a new ink is still taken up
            p.set_default_ink(ink);
            p.layout(&spec);
            assert_ne!(p.dress_of().unwrap().revision, before.revision);
        }
    }

    #[test]
    fn a_stroke_scales_by_the_square_root_of_the_area() {
        assert_eq!(Tf::scale(4.0, 9.0).stroke_scale(), 6.0);
        assert_eq!(Tf::scale(-1.0, 1.0).stroke_scale(), 1.0);
        let tf = Tf { a: 2.0, b: 1.0, c: -1.0, d: 3.0, e: 5.0, f: 7.0 };
        let (x, y) = tf.inverse().unwrap().then(&tf).apply(11.0, 13.0);
        assert!(near(x, 11.0) && near(y, 13.0));
        assert_eq!(Tf::scale(0.0, 1.0).inverse(), None);
    }
}
