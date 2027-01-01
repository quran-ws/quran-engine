//! `quran-assets` catalogue to QVO. Reads a checkout of `quran-ws/quran-assets`
//! (`catalog.json`, schema `quran-assets/catalog@1`, and the SVG files it names) and
//! writes one ornament set the engine loads without an XML parser.
//!
//! The catalogue calls the four asset types `ayah-markers`, `surah-headers`, `page-frames` and
//! `margin-frames`. The engine's own names are `ayah_mark`, `surah_header`, `page_frame` and
//! `margin_frame`. A medallion or a band is one drawing, its colour variant. A page frame is
//! a [`Border`]: the pieces of `slices` and the lengths a side is counted from. A margin frame
//! is a [`MarginFrame`]: its pieces and the place it leaves for words. The palette is the
//! catalogue's, in its order; a part a file draws and the palette lacks is added after it with
//! the file's own colour.
//!
//! Each entry of `label_layouts` becomes one `lettering`: the running heads, digits and
//! margin marks of a printed mushaf, and the distances it sets them at. Layouts that share
//! a label set share its outlines.
//!
//! White is paper, not ink, so it is left open and the host's page shows through.
use crate::border_units::{self, Names};
use crate::fit;
use crate::holes;
use crate::json::Json;
use crate::ornament_svg::{css_rgba, read_svg, read_svg_scaled, Mark, Palette};
use crate::words_index::RIWAYAH_IDS;
use qvp_format::ornaments::*;
use qvp_format::Cmd;
use std::collections::HashMap;
use std::path::Path;

/// The margin frames whose print sets a saktah in a box with no ornament. The catalogue does
/// not say it: it was read from page 293 of the print.
const SAKTAH_BOXED: [&str; 1] = ["hafs-kfgqpc-1405"];

/// The bits of [`MarginFrame::boxed`] for the frame of `style`.
fn boxed_marks(style: &str) -> u16 {
    u16::from(SAKTAH_BOXED.contains(&style)) << MarkKind::Saktah as u16
}

/// The pieces of a page border and of a margin frame are drawn to two decimals.
const SLICE_QUANT: u16 = 100;
/// The steps a traced drawing of an opening frame is read in, before it is thinned.
const TRACE_QUANT: u16 = 1000;
/// How far a thinned outline of an opening frame may leave its trace, in asset units, of which
/// the frame is 100 high: 0.3 of a pixel of a print 20 cm high at 600 dpi.
const THIN: f64 = 0.006;

#[derive(Clone, Debug, Default)]
pub struct BuildOptions {
    /// Only these styles; empty takes every style the catalogue lists. A page frame brings
    /// the lettering it names.
    pub styles: Vec<String>,
    /// Only these kinds; empty takes every kind. [`OrnamentKind::Lettering`] alone takes the
    /// letterings the page frames of the wanted styles name; [`OrnamentKind::OpeningFrame`]
    /// goes with [`BuildOptions::opening`].
    pub kinds: Vec<OrnamentKind>,
    /// Only assets whose licence status is `confirmed`.
    pub redistributable_only: bool,
    /// The decorated frames of the two opening pages instead of everything else. They are
    /// large, so they go into files of their own.
    pub opening: bool,
}

#[derive(Default)]
pub struct Report {
    pub warnings: Vec<String>,
    /// (style, kind, outlines) for each ornament that made it in.
    pub assets: Vec<(String, &'static str, u32)>,
}

/// Build an ornament set from a catalogue directory. An asset the catalogue names but
/// does not deliver is a warning, not an error.
pub fn build(dir: &Path, opts: &BuildOptions) -> Result<(OrnamentSet, Report), String> {
    let catalog_path = dir.join("catalog.json");
    let bytes = std::fs::read(&catalog_path).map_err(|e| format!("{}: {e}", catalog_path.display()))?;
    let cat = Json::parse(&bytes).map_err(|e| format!("{}: {e}", catalog_path.display()))?;
    let assets = cat.get("assets").map(|a| a.arr()).unwrap_or(&[]);
    if assets.is_empty() {
        return Err(format!("{}: no assets", catalog_path.display()));
    }
    let wanted = |style: &str| opts.styles.is_empty() || opts.styles.iter().any(|w| w == style);
    let kind_wanted = |kind: OrnamentKind| opts.kinds.is_empty() || opts.kinds.contains(&kind);
    let mut b = Builder { dir, set: OrnamentSet::default(), report: Report::default(), labels: HashMap::new() };
    // the decorated frames are built by themselves, when asked for by the flag or by their kind
    let opening = opts.opening || opts.kinds.contains(&OrnamentKind::OpeningFrame);
    for rec in assets {
        let style = rec.s("style");
        let Some(kind) = OrnamentKind::ALL.iter().copied().find(|k| k.catalog_type() == rec.s("type")) else {
            b.report.warnings.push(format!("{}: unknown type {:?}", rec.s("id"), rec.s("type")));
            continue;
        };
        if !wanted(style) || !kind_wanted(kind) || (kind == OrnamentKind::OpeningFrame) != opening {
            continue;
        }
        // a saktah plate is no frame of its own: it travels with the margin frame of its print
        if rec.s("form") == "saktah-plate" {
            continue;
        }
        let plate = assets.iter().find(|a| {
            kind == OrnamentKind::MarginFrame
                && (a.s("type"), a.s("style"), a.s("form")) == (rec.s("type"), style, "saktah-plate")
                && (!opts.redistributable_only || license_of(&[a]).redistributable)
        });
        let license = license_of(&[rec]);
        if opts.redistributable_only && !license.redistributable {
            b.report.warnings.push(format!("{style}/{}: {}, left out", kind.as_str(), license.status));
            continue;
        }
        let palette = Palette { parts: parts_of(rec), single: None };
        let lineage = if rec.s("lineage") == "font" { Lineage::Font } else { Lineage::Scan };
        let riwayah = rec.s("riwayah").to_owned();
        // A coloured drawing of an opening frame is worn with the frame of the style it is a
        // colouring of, which has no page frame of its own: a host adds one drawing or the other.
        let worn_with = match kind {
            OrnamentKind::OpeningFrame => style.strip_suffix("-coloured").unwrap_or(style),
            _ => style,
        };
        let ring_scale = match kind {
            OrnamentKind::AyahMark => rec.f("ring_scale").unwrap_or(0.0) as f32,
            _ => 0.0,
        };
        b.add(
            Head { kind, style: worn_with, lineage, riwayah, license, ring_scale },
            palette,
            |b, palette| match kind {
                OrnamentKind::PageFrame => b.border(rec, layout_style(&cat, rec, "label_layout"), palette),
                OrnamentKind::MarginFrame => b.margin_frame(rec, plate, palette),
                OrnamentKind::OpeningFrame => b.opening(rec, style, palette),
                _ => b.drawing(rec, lineage, palette),
            },
        )?;
        if let Some(o) = b.set.ornaments.last_mut().filter(|o| o.kind == kind && kind == OrnamentKind::AyahMark) {
            if o.style == worn_with {
                o.opening_inks = opening_inks(rec, &o.parts).map_err(|e| format!("{style}/{}: {e}", kind.as_str()))?;
            }
        }
        let own = layout_style(&cat, rec, "label_layout_own").unwrap_or_default();
        match b.set.ornaments.last_mut().filter(|o| o.kind == kind).map(|o| &mut o.extra) {
            Some(Extra::Border(f)) => f.own_lettering = own,
            Some(Extra::MarginFrame(f)) => f.own_lettering = own,
            _ => {}
        }
    }
    // The letterings the frames name, and those a style filter names itself.
    // Read from the catalogue, so that a set of letterings alone has those of its frames.
    let named: Vec<String> = assets
        .iter()
        .filter(|rec| {
            let frames = [OrnamentKind::PageFrame.catalog_type(), OrnamentKind::MarginFrame.catalog_type()];
            frames.contains(&rec.s("type")) && wanted(rec.s("style"))
        })
        .filter(|rec| !opts.redistributable_only || license_of(&[rec]).redistributable)
        .flat_map(|rec| {
            // a margin frame names no lettering to readers of 1.0
            let first = (rec.s("type") == OrnamentKind::PageFrame.catalog_type()).then_some("label_layout");
            first.into_iter().chain(["label_layout_own"]).filter_map(|key| layout_style(&cat, rec, key))
        })
        .collect();
    let letterings = !opening && kind_wanted(OrnamentKind::Lettering);
    let mut layouts: Vec<(&String, &Json)> =
        cat.get("label_layouts").and_then(|l| l.obj()).into_iter().flatten().filter(|_| letterings).collect();
    layouts.sort_by_key(|(_, layout)| layout.s("style") != PAGE_LETTERING);
    for (key, layout) in layouts {
        let style = layout.s("style");
        if !wanted(style) && !named.iter().any(|n| n == style) {
            continue;
        }
        let sets = label_sets(&cat, layout);
        let foreign = foreign_names(&cat, &sets, opts.redistributable_only);
        let mut drawn: Vec<&Json> = sets.iter().map(|s| s.1).collect();
        drawn.extend(foreign.hafs.iter().chain(&foreign.others).map(|f| f.1));
        let license = license_of(&drawn);
        if sets.is_empty() {
            b.report.warnings.push(format!("{key}/lettering: the catalogue has none of its label sets"));
            continue;
        }
        if opts.redistributable_only && !license.redistributable {
            b.report.warnings.push(format!("{style}/lettering: {}, left out", license.status));
            continue;
        }
        // The labels are set in the page's own ink: the palette holds no colour to paint.
        let part = |name: &str| Part { name: name.to_owned(), color: 0x000000ff, stroke: false };
        let palette = Palette { parts: vec![part("ink"), part("medallion")], single: None };
        let riwayah = layout.s("riwayah").to_owned();
        let head =
            Head { kind: OrnamentKind::Lettering, style, lineage: Lineage::Vector, riwayah, license, ring_scale: 0.0 };
        b.add(head, palette, |b, palette| b.lettering(layout, &sets, &foreign, palette))?;
    }
    if b.set.ornaments.is_empty() {
        return Err(format!("{}: nothing to build", catalog_path.display()));
    }
    Ok((b.set, b.report))
}

/// What an ornament is, before its drawing is read.
struct Head<'a> {
    kind: OrnamentKind,
    style: &'a str,
    lineage: Lineage,
    riwayah: String,
    license: License,
    ring_scale: f32,
}

struct Builder<'a> {
    dir: &'a Path,
    set: OrnamentSet,
    report: Report,
    /// The label files read so far, by path and part.
    labels: HashMap<(String, u16, u64), Outlines>,
}

/// The part of a lettering its words and digits are drawn in, and the part of the
/// medallions behind them.
const INK: u16 = 0;
const MEDALLION: u16 = 1;

/// "587" or "177-186": the first and the last page of a run.
fn page_run(run: &str) -> Option<(u16, u16)> {
    let (first, last) = run.split_once('-').unwrap_or((run, run));
    let (first, last) = (first.parse().ok()?, last.parse().ok()?);
    (first <= last).then_some((first, last))
}

impl Builder<'_> {
    /// Read one ornament with `read` and append it. A read that fails drops the whole
    /// record with a warning, and the outlines it had added go too.
    fn add(
        &mut self,
        head: Head,
        mut palette: Palette,
        read: impl FnOnce(&mut Self, &mut Palette) -> Result<(u16, Asset, Extra), String>,
    ) -> Result<(), String> {
        let mark = Mark::of(&self.set, &palette);
        let first = self.set.paths.len();
        let Head { kind, style, lineage, riwayah, license, ring_scale } = head;
        match read(self, &mut palette) {
            Ok((quant, asset, extra)) => {
                let outlines = (self.set.paths.len() - first) as u32;
                self.report.assets.push((style.to_owned(), kind.as_str(), outlines));
                let style = style.to_owned();
                let parts = palette.parts;
                self.set.ornaments.push(Ornament {
                    kind,
                    style,
                    lineage,
                    quant,
                    riwayah,
                    license,
                    parts,
                    asset,
                    extra,
                    ring_scale,
                    opening_inks: vec![],
                });
            }
            Err(e) => {
                mark.restore(&mut self.set, &mut palette);
                self.labels.retain(|_, run| (run.range().end as usize) <= first);
                // A set without one of its page frames looks whole and is not.
                if kind == OrnamentKind::PageFrame {
                    return Err(format!("{style}/{}: {e}", kind.as_str()));
                }
                self.report.warnings.push(format!("{style}/{}: {e}", kind.as_str()));
            }
        }
        Ok(())
    }

    fn svg(&mut self, rel: &str, quant: u16, palette: &mut Palette) -> Result<Asset, String> {
        read_svg(self.dir, rel, quant, &mut self.set, palette, &mut self.report.warnings)
    }

    /// A medallion or a band: its colour variant, as it is.
    fn drawing(&mut self, rec: &Json, lineage: Lineage, palette: &mut Palette) -> Result<(u16, Asset, Extra), String> {
        let rel = rec.s("variants.color");
        if rel.is_empty() {
            return Err("no colour variant in the catalogue".into());
        }
        let mut asset = self.svg(rel, ORNAMENT_QUANT, palette)?;
        asset.slot = slot_of(rec).or(asset.slot);
        // A medallion is drawn as tall as the ring of the print times one size for every scanned
        // design, so a design much wider than the others would reach into the words beside it. Its
        // box is made as tall as theirs would be at that width, and it is drawn that much smaller.
        if lineage == Lineage::Scan && rec.s("type") == OrnamentKind::AyahMark.catalog_type() {
            let [_, y, w, h] = &mut asset.view_box;
            let tall = h.max(*w / WIDEST_MARK);
            *y -= (tall - *h) / 2.0;
            *h = tall;
        }
        // The lightest fill of a scanned design is the traced paper, quantised to pure
        // white. On a dark page it would paint white slabs behind the numbers and names.
        // It is left open, like the slot; a host repaints `c1` to put a paper colour back.
        if lineage == Lineage::Scan {
            for p in palette.parts.iter_mut().filter(|p| p.color == WHITE) {
                p.color = 0;
            }
        }
        Ok((ORNAMENT_QUANT, asset, Extra::None))
    }

    /// A page border: its pieces, and the lengths a side is counted from. The engine never
    /// stretches a border, so a frame without pieces is refused.
    fn border(
        &mut self,
        rec: &Json,
        lettering: Option<String>,
        palette: &mut Palette,
    ) -> Result<(u16, Asset, Extra), String> {
        let s = rec.get("slices").ok_or("no slices to put the border together from")?;
        let len = |key: &str| length(s, key);
        let first = self.set.paths.len();
        let mut read = std::collections::HashSet::new();
        let mut piece = |key: &str| {
            read.insert(key.to_owned());
            self.piece(s, key, palette)
        };
        let (axis, repeat) = (len("axis")?, len("repeat")?);
        let repeat_short = s.f("repeat_short").unwrap_or(0.0) as f32;
        let has_run = s.get("run").is_some();
        let names = match (s.path("run.steps"), s.get("lengths")) {
            (Some(of), _) | (None, Some(of)) => Some(Names::of(of)?),
            (None, None) if has_run => return Err("run has no steps".into()),
            (None, None) => None,
        };
        let printed = printed_length(s, repeat, repeat_short, names.as_ref())?;
        // a `run` has no joints and no repeating edge
        let mut shared = |key: &str| if has_run { Ok(Outlines::default()) } else { piece(key) };
        let (joint, edge) = (shared("joint")?, shared("edge")?);
        let mut border = Border {
            axis,
            repeat,
            repeat_short,
            inset: len("inset")?,
            outset: len("outset")?,
            width: 2.0 * axis + printed,
            corner: piece("corner")?,
            joint,
            edge,
            edge_short: if repeat_short > 0.0 { piece("edge-short")? } else { Outlines::default() },
            plaque: None,
            line_layers: line_layers(s),
            ground: 0,
            lettering: lettering.unwrap_or_default(),
            own_lettering: String::new(),
            tall: 0.0,
            printed: None,
            units: None,
            left_mirrored: false,
        };
        // upright sides drawn apart from the top
        let own_sides = ["axis_side", "repeat_side"].iter().any(|k| s.get(k).is_some())
            || ["edge-side", "joint-side"].iter().any(|k| s.path("files").is_some_and(|f| f.get(k).is_some()));
        if names.is_some() || own_sides {
            let none = Names(Vec::new());
            border.units = Some(units(s, names.as_ref().unwrap_or(&none), f64::from(axis), &mut piece)?);
        }
        if let Some(p) = s.get("plaque") {
            let len = |key: &str| p.f(key).map(|v| v as f32).ok_or_else(|| format!("slices.plaque has no {key}"));
            let text: Vec<f32> = p.get("text").map(|t| t.arr()).unwrap_or(&[]).iter().filter_map(float).collect();
            border.plaque = Some(Plaque {
                end: len("end")?,
                least: len("least")?,
                name: len("name")?,
                number: len("number")?,
                text: text.try_into().map_err(|_| "slices.plaque.text is not three numbers")?,
                outset: len("outset")?,
                start: piece("plaque")?,
                bar: piece("plaque-bar")?,
            });
        }
        border.tall = tall(rec, s, &border);
        border.printed = Some(Box::new(printed_frame(s, names.as_ref())?));
        // what the assets say of a frame and nothing reads would be drawn wrong without a sign
        for key in s.get("files").and_then(Json::obj).into_iter().flatten().map(|f| f.0.as_str()) {
            if !read.contains(key) {
                return Err(format!("slices.files.{key} is not read"));
            }
        }
        check_keys(s)?;
        if let Some(holes) = s.path("holes.line") {
            let holes: Vec<u16> = holes.arr().iter().filter_map(whole).collect();
            let mut pieces = vec![&mut border.corner, &mut border.joint, &mut border.edge, &mut border.edge_short];
            if holes.iter().any(|h| border.line_layers.contains(h)) || border.plaque.is_some() || border.units.is_some()
            {
                return Err("slices.holes on a frame of this kind is not read".into());
            }
            cut_holes(&mut self.set, &mut pieces, &holes, &mut border.line_layers, &palette.parts)?;
        }
        open_the_paper(&mut self.set.paths[first..], &mut palette.parts);
        border.ground = ground_of(&self.set, &border, &palette.parts);
        // stated of the right page's frame alone: there is no word for the other way round
        border.left_mirrored = match s.get("left_page").map(|v| v.str()) {
            None => false,
            Some(Some("mirrored")) => true,
            Some(_) => return Err("slices.left_page: only \"mirrored\" is known".into()),
        };
        // its places for names would move with it, and the writing does not mirror
        if border.left_mirrored && border.has_label_places() {
            return Err("slices.left_page: a frame with places for names is not mirrored".into());
        }
        Ok((SLICE_QUANT, printed_asset(rec), Extra::Border(Box::new(border))))
    }

    /// A margin frame: its cap, its walls and its foot, and the place they leave for words.
    fn margin_frame(
        &mut self,
        rec: &Json,
        plate: Option<&Json>,
        palette: &mut Palette,
    ) -> Result<(u16, Asset, Extra), String> {
        let s = rec.get("slices").ok_or("no slices to put the frame together from")?;
        let len = |key: &str| length(s, key);
        let first = self.set.paths.len();
        let frame = MarginFrame {
            width: len("width")?,
            cap_length: len("cap")?,
            foot_length: len("foot")?,
            text: [len("text.half")?, len("text.top")?, len("text.bottom")?],
            cap: self.piece(s, "cap", palette)?,
            bar: self.piece(s, "bar", palette)?,
            foot: self.piece(s, "foot", palette)?,
            line_layers: line_layers(s),
            window: self.window(s, palette)?,
            plate: plate.map(|p| self.saktah_plate(p, palette)).transpose()?,
            boxed: boxed_marks(rec.s("style")),
            own_lettering: String::new(),
        };
        open_the_paper(&mut self.set.paths[first..], &mut palette.parts);
        Ok((SLICE_QUANT, printed_asset(rec), Extra::MarginFrame(Box::new(frame))))
    }

    /// The plate a print sets a saktah in. Its colours join those of its margin frame.
    fn saktah_plate(&mut self, rec: &Json, palette: &mut Palette) -> Result<Box<SaktahPlate>, String> {
        let s = rec.get("slices").ok_or("no slices to put the saktah plate together from")?;
        let len = |key: &str| length(s, key);
        Ok(Box::new(SaktahPlate {
            width: len("width")?,
            cap_length: len("cap")?,
            foot_length: len("foot")?,
            // a plate may state the width of the place for its words, not half of it
            text: [
                len("text.half").or_else(|_| len("text.w").map(|w| w / 2.0))?,
                len("text.top")?,
                len("text.bottom")?,
            ],
            cap: self.piece(s, "cap", palette)?,
            bar: self.piece(s, "bar", palette)?,
            foot: self.piece(s, "foot", palette)?,
            line_layers: line_layers(s),
        }))
    }

    /// The drawings a margin frame has for its two ended windows, if it has any.
    fn window(&mut self, s: &Json, palette: &mut Palette) -> Result<Option<Box<MarginWindow>>, String> {
        let has = |key: &str| s.path("files").is_some_and(|f| f.get(key).is_some());
        let (has_cap2, has_ring) = (has("cap2"), has("ring"));
        if !has_cap2 && !has_ring {
            return Ok(None);
        }
        let len = |key: &str| length(s, key);
        let mut w = MarginWindow::default();
        if has_cap2 {
            (w.join, w.end) = (len("join")?, len("text.end")?);
            w.cap2 = self.piece(s, "cap2", palette)?;
        }
        if has_ring {
            w.ring_place = [len("text.ring.half")?, len("text.ring.height")?];
            w.ring_length = len("printed.two")?;
            w.ring = self.piece(s, "ring", palette)?;
        }
        w.is_paired = s.path("pair").is_some_and(|v| matches!(v, Json::Bool(true)));
        Ok(Some(Box::new(w)))
    }

    /// The frame of the two opening pages: the drawing of each, the windows each leaves for
    /// the text and the surah name, and where the print puts its own pages in it.
    fn opening(&mut self, rec: &Json, style: &str, palette: &mut Palette) -> Result<(u16, Asset, Extra), String> {
        let variant = |key: &str| {
            let rel = rec.s(&format!("variants.{key}"));
            (!rel.is_empty()).then(|| rel.to_owned()).ok_or_else(|| format!("no {key} variant in the catalogue"))
        };
        let (first, second) = (variant("color")?, variant("color-2")?);
        // Read finer than they are kept, then thinned: these drawings are traces, a few print
        // pixels a step, and by far the largest.
        let mut traced = OrnamentSet::default();
        let mut read =
            |rel: &str| read_svg(self.dir, rel, TRACE_QUANT, &mut traced, palette, &mut self.report.warnings);
        let (mut asset, other) = (read(&first)?, read(&second)?);
        if other.view_box != asset.view_box {
            return Err("the drawings of the two pages have different view boxes".into());
        }
        asset.slot = None;
        let (one, two) = thin(&mut self.set, &traced, asset.outlines, other.outlines, asset.view_box)?;
        asset.outlines = one;
        let mut opening = Opening { second: two, ..Opening::default() };
        for page in 1..=2usize {
            for (role, into) in [("text-area", &mut opening.text), ("surah-name", &mut opening.name)] {
                let slot = rec
                    .get("slots")
                    .map(|s| s.arr())
                    .unwrap_or(&[])
                    .iter()
                    .find(|s| s.s("role") == role && s.f("page") == Some(page as f64));
                let slot = slot.ok_or_else(|| format!("no {role} slot for page {page}"))?;
                let len = |key: &str| slot.f(key).map(|v| v as f32).ok_or_else(|| format!("a slot has no {key}"));
                into[page - 1] = [len("x")?, len("y")?, len("w")?, len("h")?];
            }
        }
        opening.prints = print_places(style)?;
        for p in palette.parts.iter_mut().filter(|p| p.color == WHITE) {
            p.color = 0;
        }
        Ok((SLICE_QUANT, asset, Extra::Opening(Box::new(opening))))
    }

    /// One piece of a border or of a margin frame.
    fn piece(&mut self, slices: &Json, key: &str, palette: &mut Palette) -> Result<Outlines, String> {
        let file = slices.path("files").and_then(|f| f.get(key)).and_then(|v| v.str());
        let file = file.ok_or_else(|| format!("slices.files has no {key:?}"))?;
        Ok(self.svg(file, SLICE_QUANT, palette)?.outlines)
    }

    /// One label file, drawn in `part`. A file several letterings use is read once.
    fn label(&mut self, file: &str, part: u16, scale: f32, palette: &mut Palette) -> Result<Outlines, String> {
        self.label_at(file, part, (scale, 0.0), palette)
    }

    /// The same, the drawing moved `dx` to the right before it is scaled.
    fn label_at(&mut self, file: &str, part: u16, at: (f32, f32), palette: &mut Palette) -> Result<Outlines, String> {
        let (scale, dx) = at;
        let key = (file.to_owned(), part, u64::from(scale.to_bits()) << 32 | u64::from(dx.to_bits()));
        if let Some(run) = self.labels.get(&key) {
            return Ok(*run);
        }
        palette.single = Some(part);
        let run = read_svg_scaled(
            self.dir,
            file,
            ORNAMENT_QUANT,
            (f64::from(scale), f64::from(dx)),
            &mut self.set,
            palette,
            &mut self.report.warnings,
        )?
        .outlines;
        self.labels.insert(key, run);
        Ok(run)
    }

    /// The labels of one printed mushaf and the distances it sets them at.
    /// A label's drawing at the size the layout sets its kind, and `k` times that.
    fn layout_label(
        &mut self,
        layout: &Json,
        kind: LabelKind,
        file: &str,
        l: &Json,
        k: f32,
        palette: &mut Palette,
    ) -> Result<Label, String> {
        let of = match kind {
            LabelKind::Surah => Some("running_head.surah.scale"),
            LabelKind::Juz => Some("running_head.juz.scale"),
            LabelKind::Hizb => Some("running_head.hizb.scale"),
            _ => None,
        };
        let k = k * of.and_then(|key| layout.f(key)).map_or(1.0, |v| v as f32);
        // a digit drawn to its ink alone stands its bearing into its advance
        let tight = l.get("ink").is_none();
        let dx = if tight { l.f("left_bearing").unwrap_or(0.0) as f32 } else { 0.0 };
        let outlines = self.label_at(file, INK, (k, dx), palette)?;
        let mut label = label(kind, l, outlines).ok_or_else(|| format!("{file}: bad numbers"))?;
        for v in [&mut label.width, &mut label.height, &mut label.baseline].into_iter().chain(&mut label.ink) {
            *v *= k;
        }
        Ok(label)
    }

    /// The drawings that one set has of one name, each with the pages it states.
    fn names_of(
        &mut self,
        layout: &Json,
        set: &Json,
        k: f32,
        (kind, number, is_head): (LabelKind, u16, bool),
        palette: &mut Palette,
    ) -> Result<Vec<Drawing>, String> {
        let (folder, json) = label_file(self.dir, set)?;
        let word = match (kind, is_head) {
            (LabelKind::Surah, true) => "surah_head",
            (LabelKind::Surah, false) => "surah",
            (LabelKind::Juz, _) => "juz",
            (LabelKind::Hizb, _) => "hizb",
            _ => return Ok(Vec::new()),
        };
        let mut found = Vec::new();
        for l in json.get("labels").map(|l| l.arr()).unwrap_or(&[]) {
            if l.s("of") != word || l.f("number") != Some(f64::from(number)) {
                continue;
            }
            let file = format!("{folder}/{}", l.s("file"));
            let mut pages = Vec::new();
            for run in l.get("pages").map(|p| p.arr()).unwrap_or(&[]) {
                pages.push(run.str().and_then(page_run).ok_or_else(|| format!("{file}: bad pages"))?);
            }
            found.push((self.layout_label(layout, kind, &file, l, k, palette)?, pages));
        }
        Ok(found)
    }

    fn lettering(
        &mut self,
        layout: &Json,
        sets: &[(&str, &Json)],
        foreign: &ForeignNames,
        palette: &mut Palette,
    ) -> Result<(u16, Asset, Extra), String> {
        let len = |key: &str| layout.f(key).map(|v| v as f32).ok_or_else(|| format!("the layout has no {key}"));
        let place = |of: &str| -> Result<HeadPlace, String> {
            Ok(HeadPlace {
                on_right: layout.s(&format!("running_head.{of}.side")) == "right",
                inset: len(&format!("running_head.{of}.ink_inset"))?,
                baseline: len(&format!("running_head.{of}.baseline_above_border"))?,
                gap: layout.f(&format!("running_head.{of}.gap_between_names")).unwrap_or(0.0) as f32,
            })
        };
        let of_page = |page: &str| -> Option<f64> {
            let b = layout.path(&format!("border.{page}"))?.arr();
            Some(b.get(2)?.num()? - b.first()?.num()?)
        };
        let widths = of_page("right_page").zip(of_page("left_page")).ok_or("the layout has no border")?;
        let by_hizb = layout.path("running_head.juz").is_none();
        let mut out = Lettering {
            border_width: ((widths.0 + widths.1) / 2.0) as f32,
            surah: place("surah")?,
            division: place(if by_hizb { "hizb" } else { "juz" })?,
            page_number: len("page_number.baseline_below_border")?,
            digit_scale: layout.f("page_number.scale").unwrap_or(1.0) as f32,
            center_by_ink: layout.s("page_number.centred_by") == "ink",
            mark_gap: len("margin_mark.medallion_gap_to_border")?,
            mark_down: layout.f("margin_mark.down").unwrap_or(0.0) as f32,
            mark_digits: Vec::new(),
            head_surahs: Vec::new(),
            head_pages: Vec::new(),
            variants: Vec::new(),
            riwayah_names: Vec::new(),
            name_places: Vec::new(),
            labels: Vec::new(),
            marks: Vec::new(),
        };
        // factors on the drawings, where a print sets one bigger or smaller than it is drawn
        let factor = |key: &str| layout.f(key).map_or(1.0, |v| v as f32);
        let mark_factor = factor("margin_mark.scale");
        let words_factor = factor("margin_mark.words_scale");
        let mut marks: Vec<(String, Json)> = Vec::new();
        let mut medallions: Vec<(String, Json)> = Vec::new();
        // the names already given: kind, number, the set that gave it and whether it states pages
        let mut given: Vec<(LabelKind, u16, usize, bool)> = Vec::new();
        // the names that a set of another riwayah than Hafs gave, and whether as a head name
        let mut unlike_hafs: Vec<(LabelKind, u16, bool)> = Vec::new();
        for (set_at, &(typ, rec)) in sets.iter().enumerate() {
            let index = rec.s("index");
            let folder = index.rsplit_once('/').map_or("", |(folder, _)| folder);
            let bytes = std::fs::read(self.dir.join(index)).map_err(|e| format!("{index}: {e}"))?;
            let json = Json::parse(&bytes).map_err(|e| format!("{index}: {e}"))?;
            for l in json.get("labels").map(|l| l.arr()).unwrap_or(&[]) {
                let file = format!("{folder}/{}", l.s("file"));
                match typ {
                    "margin-marks" => marks.push((file, l.clone())),
                    "margin-medallions" => medallions.push((file, l.clone())),
                    _ => {
                        // a surah's name as the running head has it, where that is not its label
                        let is_head = l.s("of") == "surah_head";
                        let Some(kind) = label_kind(if is_head { "surah" } else { l.s("of") }) else { continue };
                        let mut pages = Vec::new();
                        for run in l.get("pages").map(|p| p.arr()).unwrap_or(&[]) {
                            pages.push(run.str().and_then(page_run).ok_or_else(|| format!("{file}: bad pages"))?);
                        }
                        // The layout lists its own set first: a name that an earlier set gave
                        // is not drawn again from a later one.
                        let named = matches!(kind, LabelKind::Surah | LabelKind::Juz | LabelKind::Hizb);
                        let number = l.f("number").unwrap_or(0.0) as u16;
                        let head_pages = pages.iter().map(|&(first, last)| HeadPages { surah: number, first, last });
                        match given.iter_mut().find(|g| named && (g.0, g.1) == (kind, number)) {
                            Some(g) if g.2 != set_at => {
                                // where the first states no pages, those of the later one still hold
                                if kind == LabelKind::Surah && !g.3 {
                                    out.head_pages.extend(head_pages);
                                }
                                continue;
                            }
                            Some(g) => g.3 |= !pages.is_empty(),
                            None => given.push((kind, number, set_at, !pages.is_empty())),
                        }
                        if named && riwayah_of(rec).is_some_and(|r| r != HAFS) {
                            unlike_hafs.push((kind, number, is_head));
                        }
                        let label = self.layout_label(layout, kind, &file, l, 1.0, palette)?;
                        if kind == LabelKind::Surah {
                            out.head_pages.extend(head_pages);
                            for (page, center) in l.get("places").and_then(Json::obj).into_iter().flatten() {
                                let (Ok(page), Some(center)) = (page.parse(), float(center)) else {
                                    return Err(format!("{file}: bad places"));
                                };
                                out.name_places.push(NamePlace { surah: label.number, page, center });
                            }
                        }
                        // a second drawing of a name is for the pages it lists, after the first
                        if is_head {
                            out.head_surahs.push(label);
                        } else if named && out.label(kind, label.number).is_some() {
                            out.variants.push(LabelVariant { label, pages });
                        } else {
                            out.labels.push(label);
                        }
                    }
                }
            }
        }
        // The labels are the Hafs writing, which every page takes that states no other riwayah
        // of its own: a name that a set of another riwayah gave is drawn again from a Hafs set.
        let mine = name_height(self.dir, sets)?;
        for &(kind, number, is_head) in &unlike_hafs {
            for (source, rec) in &foreign.hafs {
                let k = name_scale(mine, name_height(self.dir, source)?);
                let found = self.names_of(layout, rec, k, (kind, number, is_head), palette)?;
                if found.is_empty() {
                    continue;
                }
                let other = |l: &Label| (l.kind, l.number) != (kind, number);
                if is_head {
                    out.head_surahs.retain(other);
                    out.head_surahs.extend(found.into_iter().map(|f| f.0));
                } else {
                    out.labels.retain(other);
                    out.variants.retain(|v| other(&v.label));
                    for (label, pages) in found {
                        match out.label(kind, number) {
                            Some(_) => out.variants.push(LabelVariant { label, pages }),
                            None => out.labels.push(label),
                        }
                    }
                }
                break;
            }
        }
        // the names as each other riwayah writes them, from the first of its sets that has one
        let names: Vec<(LabelKind, u16)> = out.labels.iter().map(|l| (l.kind, l.number)).collect();
        for (source, rec) in &foreign.others {
            let Some(riwayah) = riwayah_of(rec) else { continue };
            let in_layout = sets.iter().any(|s| s.1.s("id") == rec.s("id"));
            let k = if in_layout { 1.0 } else { name_scale(mine, name_height(self.dir, source)?) };
            for &(kind, number) in &names {
                if kind == LabelKind::Digit || out.riwayah_name(riwayah, kind, number, 0).is_some() {
                    continue;
                }
                for (label, pages) in self.names_of(layout, rec, k, (kind, number, false), palette)? {
                    out.riwayah_names.push(RiwayahName { riwayah: riwayah.to_owned(), label, pages });
                }
            }
        }
        // the digits of the margin marks, where they are drawn apart from the page number's: each
        // as high as the page's digit of its number, so that a number's place serves both
        // a number's place in a mark is for these digits: said for the page's, which 1.0 has
        let mut own_size = 1.0;
        for (file, l) in &marks {
            let (Some("digit"), Some(n)) = (l.get("of").and_then(|v| v.str()), l.f("number")) else { continue };
            let height = |j: &Json| j.get("view_box").and_then(|b| b.arr().get(1)?.num()).map(|v| v as f32);
            let page = out.label(LabelKind::Digit, n as u16).map(|d| d.height);
            let (Some(page), Some(own)) = (page, height(l)) else { continue };
            let k = page / own;
            let outlines = self.label(file, INK, k, palette)?;
            let mut digit = label(LabelKind::Digit, l, outlines).ok_or_else(|| format!("{file}: bad numbers"))?;
            for v in [&mut digit.width, &mut digit.height, &mut digit.baseline].into_iter().chain(&mut digit.ink) {
                *v *= k;
            }
            out.mark_digits.push(digit);
            own_size = 1.0 / k;
        }
        // the size of the medallion a print has where the layout states it and no set draws it
        let stated = |key: &str| -> Option<[f32; 2]> {
            let v = layout.path(key)?.arr();
            Some([v.first()?.num()? as f32, v.get(1)?.num()? as f32])
        };
        for (file, l) in &marks {
            // The page data marks no eighth of a hizb, so no page can ask for that mark.
            let Some((kind, with_sajdah)) = mark_kind(l.s("of")) else { continue };
            let ayah = l.s("ayah").split_once(':').and_then(|(s, a)| Some((s.parse().ok()?, a.parse().ok()?)));
            let (surah, ayah) = ayah.unwrap_or((0, 0));
            let known = |k: MarkKind, out: &Lettering| {
                out.marks.iter().any(|m| (m.kind, m.with_sajdah, m.surah, m.ayah) == (k, with_sajdah, surah, ayah))
            };
            // The layout's own set comes first: a later set only fills what is missing.
            if known(kind, &out) {
                continue;
            }
            let is_tall = matches!(kind, MarkKind::Juz | MarkKind::Hizb);
            let drawn = medallions.iter().find(|m| m.1.s("id") == l.s("medallion"));
            // a print may set a sajdah that stands alone in a shorter mark than its quarters
            let sajdah_size = (kind == MarkKind::Sajdah && !with_sajdah)
                .then(|| stated("margin_mark.sajdah_medallion_size"))
                .flatten();
            let size = sajdah_size.or_else(|| {
                stated(if is_tall { "margin_mark.tall_medallion_size" } else { "margin_mark.medallion_size" })
            });
            if drawn.is_none() && (size.is_none() || !l.s("medallion").is_empty()) {
                self.report.warnings.push(format!("{file}: medallion {:?} is in no set", l.s("medallion")));
                continue;
            }
            let sized = |j: &Json, i: usize| {
                j.get("view_box").and_then(|b| b.arr().get(i)?.num()).map(|v| v as f32).ok_or("a label has no view_box")
            };
            let at = |key: &str| l.f(&format!("in_medallion.{key}")).map(|v| v as f32).ok_or("no in_medallion");
            let mut words_size = [sized(l, 0)?, sized(l, 1)?];
            // with no medallion drawn, the words stand in the middle of the stated one
            let (size, words_at, has_two_caps, medallion) = match drawn {
                Some((behind, medallion)) => (
                    [sized(medallion, 0)?, sized(medallion, 1)?],
                    [at("x")?, at("y")?],
                    // the same after a half turn and in a mirror, so it ends above as it does below
                    medallion.s("symmetry") == "4",
                    self.label(behind, MEDALLION, mark_factor, palette)?,
                ),
                None => {
                    let size = size.ok_or("no medallion size")?;
                    // a number set under the words is centred with them
                    let slots = l.get("number_slots").map(|v| v.arr()).unwrap_or(&[]);
                    let under = slots.iter().filter_map(|n| Some(n.f("baseline")? as f32));
                    words_size[1] = under.fold(words_size[1], f32::max);
                    let at = [(size[0] - words_size[0]) / 2.0, (size[1] - words_size[1]) / 2.0];
                    (size, at, is_tall, Outlines::default())
                }
            };
            let mut mark = MarginMark {
                kind,
                with_sajdah,
                surah,
                ayah,
                width: size[0],
                height: size[1],
                has_two_caps,
                medallion,
                words: self.label(file, INK, mark_factor * words_factor, palette)?,
                words_at,
                words_size,
                numbers: l
                    .get("number_slots")
                    .map(|n| n.arr())
                    .unwrap_or(&[])
                    .iter()
                    .filter_map(|n| number_place(n, words_at))
                    .collect(),
                // The prints set the words level with the line the mark is for.
                drop: words_at[1] + words_size[1] / 2.0,
            };
            mark.numbers.iter_mut().for_each(|n| n.scale *= own_size);
            scale_mark(&mut mark, mark_factor, words_factor);
            // Warsh and Qalun print one mark for the first and the third quarter, and Qalun
            // names the hizb where a juz begins.
            let also = match kind {
                MarkKind::RubuAlHizb => Some(MarkKind::ThalathatArbaAlHizb),
                MarkKind::Hizb => Some(MarkKind::Juz),
                _ => None,
            };
            let printed = |kind| marks.iter().any(|m| mark_kind(m.1.s("of")) == Some((kind, with_sajdah)));
            if let Some(kind) = also.filter(|&k| !printed(k)) {
                out.marks.push(MarginMark { kind, ..mark.clone() });
            }
            out.marks.push(mark);
        }
        Ok((ORNAMENT_QUANT, Asset::default(), Extra::Lettering(Box::new(out))))
    }
}

const WHITE: u32 = 0xffffffff;

/// Leave the paper of a border or a margin frame open.
///
/// White in the lowest layer is the paper the design is printed on. White above it was cut
/// out of a colour, as the petals of the Warsh border are, and stays white: it becomes the
/// part `white`. A tint that is almost white covers the paper with a little ink, so it
/// becomes that ink with the same share of paper showing through.
/// Where the print of a style's own mushaf puts the words of its opening pages, measured by
/// laying our pages on scans of the print. A style that was not measured has none, and its
/// pages are fitted into the frame's windows.
const PRINT_PLACES: &str = include_str!("opening_print.json");

fn print_places(style: &str) -> Result<Vec<PrintPlace>, String> {
    let all = Json::parse(PRINT_PLACES.as_bytes()).map_err(|e| format!("opening_print.json: {e}"))?;
    all.get(style)
        .map(|s| s.arr())
        .unwrap_or(&[])
        .iter()
        .map(|p| {
            let floats = |key: &str| -> Vec<f32> {
                p.get(key).map(|v| v.arr()).unwrap_or(&[]).iter().filter_map(float).collect()
            };
            let bad = || format!("opening_print.json: a place of {style} is incomplete");
            Ok(PrintPlace {
                page: p.f("page").ok_or_else(bad)? as u8,
                source: floats("source").try_into().map_err(|_| bad())?,
                text: floats("text").try_into().map_err(|_| bad())?,
                name: floats("name").try_into().map_err(|_| bad())?,
                rows: floats("rows"),
            })
        })
        .collect()
}

fn open_the_paper(paths: &mut [OrnamentPath], parts: &mut Vec<Part>) {
    let lowest = paths.iter().map(|p| p.layer).min().unwrap_or(0);
    let is_white = |parts: &[Part], p: u16| parts[p as usize].color == WHITE;
    if paths.iter().any(|p| p.layer != lowest && is_white(parts, p.part)) {
        parts.push(Part { name: "white".into(), color: WHITE, stroke: false });
        let white = (parts.len() - 1) as u16;
        for p in paths.iter_mut().filter(|p| p.layer != lowest) {
            if is_white(parts, p.part) {
                p.part = white;
            }
        }
    }
    for p in parts.iter_mut().filter(|p| p.name != "white") {
        p.color = without_paper(p.color);
    }
}

/// A colour whose channels are all above this is ink on almost bare paper.
const NEAR_WHITE: u32 = 224;

fn without_paper(rgba: u32) -> u32 {
    let rgb = [rgba >> 24, rgba >> 16 & 0xff, rgba >> 8 & 0xff];
    let darkest = rgb.into_iter().min().unwrap_or(0);
    if rgba & 0xff != 0xff || darkest < NEAR_WHITE {
        return rgba;
    }
    let alpha = (255 - darkest) as f64 / 255.0;
    if alpha == 0.0 {
        return 0;
    }
    let ink = |c: u32| (((c as f64 - 255.0 * (1.0 - alpha)) / alpha).round() as u32).min(255);
    ink(rgb[0]) << 24 | ink(rgb[1]) << 16 | ink(rgb[2]) << 8 | (alpha * 255.0).round() as u32
}

/// A colour whose strongest and weakest channels are closer than this is a grey or a tint of
/// the paper.
const COLOURED: u32 = 48;

/// The part a border is mostly painted in: the colour that covers most of one edge. Greys and
/// pale tints are not counted, and neither are the pen lines and the solid shapes under the
/// colours. A border in greys has the first part, which is not painted.
fn ground_of(set: &OrnamentSet, b: &Border, parts: &[Part]) -> u16 {
    let mut covered = vec![0.0; parts.len()];
    let own = b.units.iter().flat_map(|u| u.units.iter().map(|u| u.outlines));
    for i in std::iter::once(b.edge).chain(own).flat_map(|r| r.range()) {
        let p = &set.paths[i as usize];
        let color = parts[p.part as usize].color;
        let rgb = [color >> 24, color >> 16 & 0xff, color >> 8 & 0xff];
        let spread = rgb.iter().max().unwrap_or(&0) - rgb.iter().min().unwrap_or(&0);
        let solid = p.flags & OPF_STROKE == 0 && !b.line_layers.contains(&p.layer) && color & 0xff == 0xff;
        if solid && spread >= COLOURED {
            covered[p.part as usize] += set.path_cmds(i as usize).map_or(0.0, |cmds| area(&cmds));
        }
    }
    let most = covered.iter().enumerate().rev().max_by(|a, b| a.1.total_cmp(b.1));
    most.map_or(0, |(part, _)| part as u16)
}

/// The area a path encloses, its curves cut into chords.
fn area(cmds: &[Cmd]) -> f64 {
    const CHORDS: i32 = 4;
    let at = |p: (i32, i32)| (p.0 as f64, p.1 as f64);
    let (mut sum, mut start, mut pen) = (0.0, (0.0, 0.0), (0.0, 0.0));
    let mut to = |pen: &mut (f64, f64), p: (f64, f64)| {
        sum += pen.0 * p.1 - p.0 * pen.1;
        *pen = p;
    };
    for c in cmds {
        match *c {
            Cmd::MoveTo(x, y) => {
                to(&mut pen, start);
                start = at((x, y));
                pen = start;
            }
            Cmd::LineTo(x, y) => to(&mut pen, at((x, y))),
            Cmd::QuadTo(x1, y1, x, y) => {
                let (a, b, c) = (pen, at((x1, y1)), at((x, y)));
                for i in 1..=CHORDS {
                    let (t, u) = (i as f64 / CHORDS as f64, 1.0 - i as f64 / CHORDS as f64);
                    let mix = |a: f64, b: f64, c: f64| u * u * a + 2.0 * u * t * b + t * t * c;
                    to(&mut pen, (mix(a.0, b.0, c.0), mix(a.1, b.1, c.1)));
                }
            }
            Cmd::CubicTo(x1, y1, x2, y2, x, y) => {
                let (a, b, c, d) = (pen, at((x1, y1)), at((x2, y2)), at((x, y)));
                for i in 1..=CHORDS {
                    let (t, u) = (i as f64 / CHORDS as f64, 1.0 - i as f64 / CHORDS as f64);
                    let mix = |a: f64, b: f64, c: f64, d: f64| {
                        u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
                    };
                    to(&mut pen, (mix(a.0, b.0, c.0, d.0), mix(a.1, b.1, c.1, d.1)));
                }
            }
            Cmd::Close => to(&mut pen, start),
        }
    }
    to(&mut pen, start);
    sum.abs() / 2.0
}

/// The palette of an asset, in the catalogue's order and colours.
fn parts_of(rec: &Json) -> Vec<Part> {
    let palette = rec.get("palette").map(|p| p.arr()).unwrap_or(&[]);
    let part = |p: &Json| Part {
        name: p.s("name").to_owned(),
        color: css_rgba(p.s("hex")),
        stroke: p.path("stroke").and_then(|v| v.bool()).unwrap_or(false),
    };
    palette.iter().map(part).collect()
}

/// The most a scanned medallion is wide, against the height it is drawn by. The widest of the
/// designs but the green print's is 0.874; that one, with its two side leaves, is 1.06.
const WIDEST_MARK: f32 = 0.875;

/// The keys of `slices` that a frame is put together from.
const SLICES: [&str; 17] = [
    "files",
    "axis",
    "repeat",
    "repeat_short",
    "axis_side",
    "repeat_side",
    "inset",
    "outset",
    "printed",
    "printed_page",
    "turned",
    "left_page",
    "plaque",
    "run",
    "lengths",
    "solid",
    "holes",
];
/// Keys that say how the pieces were cut and how the finished files were drawn, and nothing of how
/// a border is put together: the drawing units of the finished files, the reach of a joint, and how
/// much higher than the pieces the finished files of a print are drawn. `grey` are the greys of a
/// drawing the engine does not make; its line art is one ink.
const RECORDS: [&str; 6] = ["scale", "cut", "stretch", "grey", "one_outline", "pointed"];
/// The keys inside `run` and `plaque`.
const RUN: [&str; 11] =
    ["top", "side", "bottom", "steps", "axis_side", "spare", "after", "drop", "even", "text", "over"];
const PLAQUE: [&str; 6] = ["end", "least", "name", "number", "text", "outset"];

/// Every key of `slices` is one that is read here, or a record.
fn check_keys(s: &Json) -> Result<(), String> {
    let of = |object: Option<&Json>, known: &[&str], name: &str| {
        let unknown = object.and_then(Json::obj).into_iter().flatten().find(|(k, _)| !known.contains(&k.as_str()));
        unknown.map_or(Ok(()), |(k, _)| Err(format!("{name}.{k} is not read")))
    };
    of(Some(s), &[&SLICES[..], &RECORDS[..]].concat(), "slices")?;
    of(s.get("run"), &RUN, "slices.run")?;
    of(s.get("plaque"), &PLAQUE, "slices.plaque")
}

/// Give every piece a second silhouette with its holes cut out, under all its layers, and let line
/// art keep that one. The drawing in colour is as it was: the fields lie on the whole silhouette.
fn cut_holes(
    set: &mut OrnamentSet,
    pieces: &mut [&mut Outlines],
    holes: &[u16],
    line_layers: &mut [u16],
    parts: &[Part],
) -> Result<(), String> {
    const UNDER: u16 = 0;
    let silhouette = |p: &OrnamentPath, layers: &[u16]| {
        p.flags & (OPF_STROKE | OPF_GRADIENT) == 0
            && layers.contains(&p.layer)
            && parts.get(p.part as usize).is_some_and(|part| part.name == "line")
    };
    let mut moved = Vec::new();
    for run in pieces.iter_mut() {
        if run.is_empty() {
            continue;
        }
        let paths = &set.paths[run.first as usize..(run.first + run.count) as usize];
        if paths.iter().any(|p| p.layer == UNDER) {
            return Err("a piece with holes has no layer free under its silhouette".into());
        }
        let cmds = |i: u32| set.path_cmds(i as usize).map_err(|e| e.to_string());
        let cut: Vec<Vec<Cmd>> = run
            .range()
            .filter(|&i| holes.contains(&set.paths[i as usize].layer))
            .map(cmds)
            .collect::<Result<_, _>>()?;
        // the piece again, as one run with the new silhouettes
        let mut again = Vec::new();
        for i in run.range() {
            let p = &set.paths[i as usize];
            let paint = PathPaint {
                part: p.part,
                layer: p.layer,
                flags: p.flags,
                stroke_width: p.stroke_width,
                gradient: p.gradient,
            };
            again.push((paint, cmds(i)?));
            if silhouette(p, line_layers) {
                moved.push(p.layer);
                again.push((PathPaint { layer: UNDER, ..paint }, holes::holed(&cmds(i)?, &cut)));
            }
        }
        let first = set.paths.len() as u32;
        for (paint, cmds) in again {
            set.push_path(paint, &cmds);
        }
        **run = Outlines { first, count: set.paths.len() as u32 - first };
    }
    for layer in line_layers.iter_mut().filter(|l| moved.contains(l)) {
        *layer = UNDER;
    }
    Ok(())
}

/// The pieces of a page frame that have a length of their own, and the sides made of them.
fn units(
    s: &Json,
    names: &Names,
    axis: f64,
    piece: &mut impl FnMut(&str) -> Result<Outlines, String>,
) -> Result<Units, String> {
    let has_file = |key: &str| s.path("files").is_some_and(|f| f.get(key).is_some());
    let mut units = Vec::new();
    for (name, length) in &names.0 {
        let outlines = piece(name)?;
        let mut beside = |prefix: &str| -> Result<Option<Outlines>, String> {
            let key = format!("{prefix}-{name}");
            has_file(&key).then(|| piece(&key)).transpose()
        };
        let (joint, end, bar) = (beside("joint")?, beside("plaque")?, beside("plaque-bar")?);
        let text = s.path("run.text").and_then(|t| t.get(name)).map(|t| {
            let v: Vec<f32> = t.arr().iter().filter_map(float).collect();
            <[f32; 4]>::try_from(v).map_err(|_| format!("run.text.{name} is not four numbers"))
        });
        let out = s.path("run.over").and_then(|o| o.get(name)).and_then(float).unwrap_or(0.0);
        units.push(Unit { outlines, length: *length, out, joint, end, bar, text: text.transpose()? });
    }
    let mut made = Units { units, ..Units::default() };
    let number = |key: &str| s.f(key).unwrap_or(0.0) as f32;
    made.axis_side = number("axis_side");
    made.repeat_side = number("repeat_side");
    for (key, side) in [("edge-side", &mut made.edge_side), ("joint-side", &mut made.joint_side)] {
        if has_file(key) {
            *side = piece(key)?;
        }
    }
    if let Some(run) = s.get("run") {
        made.rail = piece("rail")?;
        made.axis_side = run.f("axis_side").ok_or("run has no axis_side")? as f32;
        (made.rows, made.sides) = border_units::run_sides(s, names, axis)?;
    } else if !names.0.is_empty() {
        let row = |half: &str| -> Result<Vec<Step>, String> {
            let links = s.path("printed").and_then(|p| p.get(half)).map(Json::arr).unwrap_or(&[]);
            links.iter().map(|l| border_units::printed_step(l, names)).collect()
        };
        made.rows = vec![Row { top: row("top")?, bottom: row("bottom")? }];
    }
    Ok(made)
}

/// Move the two drawings of an opening frame from `traced` to `set` with fewer points. An
/// outline of the second page that is one of the first in a mirror is kept as that.
fn thin(
    set: &mut OrnamentSet,
    traced: &OrnamentSet,
    first: Outlines,
    second: Outlines,
    view_box: [f32; 4],
) -> Result<(Outlines, Outlines), String> {
    let (fine, quant) = (f64::from(TRACE_QUANT), f64::from(SLICE_QUANT));
    let axis = f64::from(view_box[0]) * 2.0 + f64::from(view_box[2]);
    let gradients = set.gradients.len() as u32;
    set.gradients.extend(traced.gradients.iter().cloned());
    let paint = |p: &OrnamentPath| PathPaint {
        part: p.part,
        layer: p.layer,
        flags: p.flags,
        stroke_width: (f64::from(p.stroke_width) * quant / fine).round() as i32,
        gradient: if p.flags & OPF_GRADIENT != 0 { p.gradient + gradients } else { p.gradient },
    };
    let cmds = |i: u32| traced.path_cmds(i as usize).map_err(|e| e.to_string());
    let start = set.paths.len() as u32;
    let middle = start + first.count;
    let firsts: Vec<_> = first.range().map(cmds).collect::<Result<_, _>>()?;
    let seconds: Vec<_> = second.range().map(cmds).collect::<Result<Vec<_>, _>>()?;
    let push = |set: &mut OrnamentSet, shape: &dyn Fn(&[Cmd]) -> Vec<Cmd>| {
        for (i, a) in first.range().zip(&firsts) {
            set.push_path(paint(&traced.paths[i as usize]), &shape(a));
        }
        for (n, (i, b)) in second.range().zip(&seconds).enumerate() {
            let how = paint(&traced.paths[i as usize]);
            // the outlines of the two drawings stand in the same order
            match firsts.get(n).filter(|a| fit::is_mirror(a, b, fine, axis)) {
                Some(_) => {
                    set.push_mirrored(how, start + n as u32, (axis * quant).round() as i32);
                }
                None => {
                    set.push_path(how, &shape(b));
                }
            }
        }
    };
    // Curves do not pay on a drawing that is mostly dots: there the points are kept as traced.
    let mut traced_points = OrnamentSet::default();
    push(&mut traced_points, &|c| fit::rounded(c, quant / fine));
    let (paths, ops) = (set.paths.len(), set.ops.len());
    push(set, &|c| fit::fit(c, fine, quant, THIN));
    if (set.ops.len() - ops) * 10 > traced_points.ops.len() * 9 {
        set.paths.truncate(paths);
        set.ops.truncate(ops);
        push(set, &|c| fit::rounded(c, quant / fine));
    }
    let end = set.paths.len() as u32;
    Ok((Outlines { first: start, count: middle - start }, Outlines { first: middle, count: end - middle }))
}

/// The `opening` of a medallion, `{part: colour}`: its inks on the opening pages of the
/// print, where they are not those of its other pages.
fn opening_inks(rec: &Json, parts: &[Part]) -> Result<Vec<(u16, u32)>, String> {
    let Some(stated) = rec.get("opening").and_then(Json::obj) else {
        return Ok(vec![]);
    };
    let ink = |(name, color): (&String, &Json)| {
        let part =
            parts.iter().position(|p| &p.name == name).ok_or_else(|| format!("opening names no part: {name}"))?;
        match color.str().map(css_rgba) {
            Some(rgba) if rgba & 0xff != 0 => Ok((part as u16, rgba)),
            _ => Err(format!("opening.{name} is not a colour")),
        }
    };
    stated.iter().map(ink).collect()
}

/// A length of `slices`, in units of the design.
fn length(slices: &Json, key: &str) -> Result<f32, String> {
    slices.f(key).map(|v| v as f32).ok_or_else(|| format!("slices has no {key}"))
}

/// The filled layers that line art keeps.
fn line_layers(slices: &Json) -> Vec<u16> {
    slices.path("solid.line").map(|l| l.arr()).unwrap_or(&[]).iter().filter_map(whole).collect()
}

/// The sides as the print has them, and where the print has the frame on its pages.
fn printed_frame(slices: &Json, names: Option<&Names>) -> Result<PrintedFrame, String> {
    let side = |key: &str| -> Result<Vec<Step>, String> {
        let stated = slices.path(&format!("printed.{key}")).ok_or_else(|| format!("slices has no printed.{key}"))?;
        if let Some(count) = stated.num() {
            return Ok(vec![Step::Edge; count as usize]);
        }
        let none = Names(Vec::new());
        stated.arr().iter().map(|l| border_units::printed_step(l, names.unwrap_or(&none))).collect()
    };
    let place = match slices.get("printed_page") {
        None => None,
        Some(p) => {
            fn values<const N: usize>(p: &Json, key: &str) -> Result<[f32; N], String> {
                let all: Vec<f32> = p.get(key).map(|v| v.arr()).unwrap_or(&[]).iter().filter_map(float).collect();
                all.try_into().map_err(|_| format!("slices.printed_page.{key} is not {N} numbers"))
            }
            Some(PrintedPlace {
                size: values(p, "size")?,
                blank: values(p, "blank")?,
                right: values(p, "right")?,
                left: values(p, "left")?,
                band: p.f("band").unwrap_or(0.0) as f32,
            })
        }
    };
    let (top, bottom, side) = (side("top")?, side("bottom")?, side("side")?);
    // the edges the print turns, each at an edge of the side it names
    let turned_of = |key: &str, steps: &[Step]| -> Result<Vec<u16>, String> {
        let stated = slices.path(&format!("turned.{key}")).map(|v| v.arr()).unwrap_or(&[]);
        stated
            .iter()
            .map(|v| {
                let at = whole(v).filter(|&at| steps.get(usize::from(at)) == Some(&Step::Edge));
                at.ok_or_else(|| format!("slices.turned.{key}: {:?} is not an edge of that side", v.num()))
            })
            .collect()
    };
    let turned = Turned {
        top: turned_of("top", &top)?,
        right: turned_of("right", &side)?,
        bottom: turned_of("bottom", &bottom)?,
        left: turned_of("left", &side)?,
    };
    Ok(PrintedFrame { top, bottom, side, place, turned })
}

/// The height of a frame's finished drawing against its pieces put together at the printed
/// counts, 0 where they agree. Only a frame of one run of edges states the two counts.
fn tall(rec: &Json, slices: &Json, border: &Border) -> f32 {
    let count = |side: &str| slices.path(&format!("printed.{side}")).and_then(Json::num);
    let (Some(top), Some(side), None, None) = (count("top"), count("side"), &border.units, &border.plaque) else {
        return 0.0;
    };
    let across = |n: f64| 2.0 * (border.axis + border.outset) + n as f32 * border.repeat;
    let [_, _, width, height] = printed_asset(rec).view_box;
    let tall = (height / width) / (across(side) / across(top));
    if tall.is_finite() && (tall - 1.0).abs() > 1e-3 {
        tall
    } else {
        0.0
    }
}

/// The box of the printed ornament. Its pieces are the drawing, so it has no outlines.
fn printed_asset(rec: &Json) -> Asset {
    let view_box = rec.s("viewBox").split_whitespace().filter_map(|v| v.parse().ok()).collect::<Vec<f32>>();
    Asset { view_box: view_box.try_into().unwrap_or_default(), slot: slot_of(rec), outlines: Outlines::default() }
}

fn slot_of(rec: &Json) -> Option<[f32; 4]> {
    let s = rec.get("slots")?.arr().first()?;
    Some([s.f("x")? as f32, s.f("y")? as f32, s.f("w")? as f32, s.f("h")? as f32])
}

/// The licence several records share. It is redistributable when each of them is; the
/// first that is not gives its status.
fn license_of(recs: &[&Json]) -> License {
    let open = recs.iter().find(|r| r.s("license.status") != "confirmed");
    let Some(rec) = open.or(recs.first()) else { return License::default() };
    License {
        id: rec.s("license.id").to_owned(),
        status: rec.s("license.status").to_owned(),
        redistributable: open.is_none(),
        attribution: rec.s("license.attribution").to_owned(),
    }
}

/// The style of the lettering that goes with a page frame.
fn layout_style(cat: &Json, rec: &Json, key: &str) -> Option<String> {
    let layout = cat.get("label_layouts")?.get(rec.s(key))?;
    Some(layout.s("style").to_owned())
}

/// The riwayah whose writing a lettering's labels are.
const HAFS: &str = "hafs";

/// The riwayah a label set is marked for: the first part of the id of its print.
fn riwayah_of(set: &Json) -> Option<&str> {
    let first = set.s("id").rsplit('/').next()?.split('-').next()?;
    RIWAYAH_IDS.contains(&first).then_some(first)
}

/// The running heads outside a lettering's own order of sets that it takes names from.
struct ForeignNames<'a> {
    /// The Hafs sets, the layout's own first and then the shared ones of [`PAGE_LETTERING`]'s
    /// layout, each with the list it stands in.
    hafs: Vec<(Sets<'a>, &'a Json)>,
    /// The sets of every other riwayah, the layout's own first.
    others: Vec<(Sets<'a>, &'a Json)>,
}

type Sets<'a> = Vec<(&'a str, &'a Json)>;

/// A name as drawn, and the runs of pages it states.
type Drawing = (Label, Vec<(u16, u16)>);

const HEADS: &str = "running-heads";

fn foreign_names<'a>(cat: &'a Json, sets: &[(&'a str, &'a Json)], redistributable_only: bool) -> ForeignNames<'a> {
    let every = || cat.get("label_layouts").and_then(|l| l.obj()).into_iter().flatten();
    // the layout's own sets, then the shared ones: these two say what Hafs writes here
    let mut layouts: Vec<Sets<'a>> = vec![sets.to_vec()];
    layouts.extend(every().filter(|(_, l)| l.s("style") == PAGE_LETTERING).map(|(_, l)| label_sets(cat, l)));
    let near = layouts.len();
    layouts.extend(every().map(|(_, l)| label_sets(cat, l)));
    let mut found = ForeignNames { hafs: Vec::new(), others: Vec::new() };
    for (at, list) in layouts.iter().enumerate() {
        for &(typ, rec) in list {
            if typ != HEADS || (redistributable_only && !license_of(&[rec]).redistributable) {
                continue;
            }
            let into = match riwayah_of(rec) {
                // a Hafs set that only another print's layout has is that print's alone
                Some(HAFS) if at < near => &mut found.hafs,
                Some(HAFS) | None => continue,
                Some(_) => &mut found.others,
            };
            if !into.iter().any(|s| s.1.s("id") == rec.s("id")) {
                into.push((list.clone(), rec));
            }
        }
    }
    found
}

/// A label set's folder and its file, read.
fn label_file<'a>(dir: &Path, set: &'a Json) -> Result<(&'a str, Json), String> {
    let index = set.s("index");
    let folder = index.rsplit_once('/').map_or("", |(folder, _)| folder);
    let bytes = std::fs::read(dir.join(index)).map_err(|e| format!("{index}: {e}"))?;
    Ok((folder, Json::parse(&bytes).map_err(|e| format!("{index}: {e}"))?))
}

/// The middle height of the surah names of a list of sets, which says how big its print sets
/// them. 0 where it has none.
fn name_height(dir: &Path, sets: &[(&str, &Json)]) -> Result<f32, String> {
    let mut heights = Vec::new();
    for (_, set) in sets.iter().filter(|s| s.0 == HEADS) {
        let (_, json) = label_file(dir, set)?;
        for l in json.get("labels").map(|l| l.arr()).unwrap_or(&[]) {
            if l.s("of") == "surah" {
                heights.extend(l.get("view_box").and_then(|b| b.arr().get(1)?.num()).map(|v| v as f32));
            }
        }
    }
    heights.sort_by(f32::total_cmp);
    Ok(heights.get(heights.len() / 2).copied().unwrap_or(0.0))
}

/// How much to scale a name of a print that sets its names `theirs` high for one that sets
/// them `mine` high. Prints within a tenth of each other share a drawing at one size.
fn name_scale(mine: f32, theirs: f32) -> f32 {
    let k = mine / theirs;
    if k.is_finite() && k > 0.0 && (k - 1.0).abs() > 0.1 {
        k
    } else {
        1.0
    }
}

/// The label sets a layout names, each with its type, in the layout's order.
fn label_sets<'a>(cat: &'a Json, layout: &'a Json) -> Vec<(&'a str, &'a Json)> {
    let all = cat.get("label_sets").map(|s| s.arr()).unwrap_or(&[]);
    let named = layout.get("sets").and_then(|s| s.obj()).into_iter().flatten();
    named
        .flat_map(|(typ, ids)| ids.arr().iter().map(move |id| (typ.as_str(), id)))
        .filter_map(|(typ, id)| Some((typ, all.iter().find(|s| Some(s.s("id")) == id.str())?)))
        .collect()
}

/// The length of the printed top side between its two corners: a count of plain edges, or a
/// list of edges and plaques.
fn printed_length(slices: &Json, repeat: f32, repeat_short: f32, names: Option<&Names>) -> Result<f32, String> {
    let top = slices.path("printed.top").ok_or("slices has no printed.top")?;
    if let Some(count) = top.num() {
        return Ok(count as f32 * repeat);
    }
    let link = |l: &Json| match l.str() {
        Some("edge") => Some(repeat),
        Some("edge-short") => Some(repeat_short),
        Some(name) => names.and_then(|n| n.0.iter().find(|u| u.0 == name)).map(|u| u.1),
        None => l.f("plaque").map(|v| v as f32),
    };
    let links: Option<Vec<f32>> = top.arr().iter().map(link).collect();
    links.filter(|l| !l.is_empty()).map(|l| l.iter().sum()).ok_or_else(|| "slices.printed.top is not read".into())
}

fn whole(v: &Json) -> Option<u16> {
    v.num().map(|v| v as u16)
}

fn float(v: &Json) -> Option<f32> {
    v.num().map(|v| v as f32)
}

fn label_kind(of: &str) -> Option<LabelKind> {
    match of {
        "surah" => Some(LabelKind::Surah),
        "juz" => Some(LabelKind::Juz),
        "hizb" => Some(LabelKind::Hizb),
        "digit" => Some(LabelKind::Digit),
        _ => None,
    }
}

fn label(kind: LabelKind, l: &Json, outlines: Outlines) -> Option<Label> {
    let size = |i: usize| l.get("view_box")?.arr().get(i)?.num().map(|v| v as f32);
    let (width, height) = (size(0)?, size(1)?);
    // A digit has air on both sides; a name's box is its ink.
    let (width, ink) = match (l.f("left_bearing"), l.get("ink")) {
        (Some(left), Some(ink)) => (width, [left as f32, (left + ink.arr().first()?.num()?) as f32]),
        // drawn to its ink alone: the air is in its bearing and its advance
        (Some(left), None) => (l.f("advance")? as f32, [left as f32, left as f32 + width]),
        (None, _) => (width, [0.0, width]),
    };
    let (number, baseline) = (l.f("number")? as u16, l.f("baseline")? as f32);
    Some(Label { kind, number, width, height, baseline, ink, outlines })
}

/// A mark `k` times the size of its drawings, its words `words` times that about their middle.
fn scale_mark(m: &mut MarginMark, k: f32, words: f32) {
    let middle = |m: &MarginMark| [m.words_at[0] + m.words_size[0] / 2.0, m.words_at[1] + m.words_size[1] / 2.0];
    let [cx, cy] = middle(m);
    for n in &mut m.numbers {
        n.center_x = k * (cx + (n.center_x - cx) * words);
        n.baseline = k * (cy + (n.baseline - cy) * words);
        n.scale *= k * words;
        n.spacing *= k * words;
    }
    m.words_size = m.words_size.map(|v| v * k * words);
    m.words_at = [k * cx - m.words_size[0] / 2.0, k * cy - m.words_size[1] / 2.0];
    m.width *= k;
    m.height *= k;
    m.drop *= k;
}

/// The kind of a margin mark, and whether it says the sajdah too.
fn mark_kind(of: &str) -> Option<(MarkKind, bool)> {
    let (of, with_sajdah) = of.strip_prefix("sajdah_").map_or((of, false), |rest| (rest, true));
    let kind = match of {
        "rubu_al_hizb" => MarkKind::RubuAlHizb,
        "nisf_al_hizb" => MarkKind::NisfAlHizb,
        "thalathat_arba_al_hizb" => MarkKind::ThalathatArbaAlHizb,
        "hizb" => MarkKind::Hizb,
        "juz" => MarkKind::Juz,
        "sajdah" => MarkKind::Sajdah,
        "saktah" => MarkKind::Saktah,
        _ => return None,
    };
    Some((kind, with_sajdah))
}

/// The place of a number in a margin mark. The catalogue measures it from the box of the words,
/// which stand at `words_at` in the medallion.
fn number_place(n: &Json, words_at: [f32; 2]) -> Option<NumberPlace> {
    let of = match n.s("number") {
        "juz" => MarkNumber::Juz,
        "hizb" => MarkNumber::Hizb,
        _ => return None,
    };
    let get = |key: &str| n.f(key).map(|v| v as f32);
    Some(NumberPlace {
        of,
        center_x: words_at[0] + get("center_x")?,
        baseline: words_at[1] + get("baseline")?,
        scale: get("scale")?,
        spacing: get("digit_spacing").unwrap_or(0.0),
    })
}

/// The running heads a lettering of the set lacks, one line a lettering: a page would show none
/// there. A lettering with no surah or division names at all has no running head to lack.
pub fn missing_heads(set: &OrnamentSet) -> Vec<String> {
    let lack = |o: &Ornament| {
        let l = o.lettering()?;
        let without = |kind, last: u16| -> Vec<u16> { (1..=last).filter(|&n| l.label(kind, n).is_none()).collect() };
        let has = |kind| l.labels.iter().any(|label| label.kind == kind);
        let mut lacks = Vec::new();
        for (kind, name, last) in
            [(LabelKind::Surah, "surah", 114), (LabelKind::Juz, "juz", 30), (LabelKind::Hizb, "hizb", 60)]
        {
            // a mushaf's first surah has no running head: it is on an opening page
            let first = u16::from(kind == LabelKind::Surah);
            let gone: Vec<u16> = without(kind, last).into_iter().filter(|&n| n > first).collect();
            if has(kind) && !gone.is_empty() {
                lacks.push(format!("{name} {gone:?}"));
            }
        }
        (!lacks.is_empty()).then(|| format!("{}: no running head for {}", o.style, lacks.join(", ")))
    };
    set.ornaments.iter().filter_map(lack).collect()
}

/// A human summary of what a set holds, for the converter's output.
pub fn describe(set: &OrnamentSet) -> String {
    let mut s = String::new();
    for o in &set.ornaments {
        let made_of = match &o.extra {
            Extra::None => format!("{} outlines", o.asset.outlines.count),
            Extra::Border(b) => {
                let n = [b.corner, b.joint, b.edge, b.edge_short].iter().map(|r| r.count).sum::<u32>()
                    + b.plaque.as_ref().map_or(0, |p| p.start.count + p.bar.count);
                let plaques = if b.plaque.is_some() { ", plaques" } else { "" };
                let ground = o.parts.get(b.ground as usize).map_or("", |p| p.name.as_str());
                format!("{n} outlines on {ground}, a repeat of {}{plaques}, labels of {}", b.repeat, b.lettering)
            }
            Extra::MarginFrame(f) => {
                let n = [f.cap, f.bar, f.foot].iter().map(|r| r.count).sum::<u32>();
                format!("{n} outlines, {} wide with {} for words", f.width, 2.0 * f.text[0])
            }
            Extra::Lettering(l) => format!("{} labels, {} margin marks", l.labels.len(), l.marks.len()),
            Extra::Opening(f) => format!(
                "{} and {} outlines for pages 1 and 2, {} places measured on print",
                o.asset.outlines.count,
                f.second.count,
                f.prints.len()
            ),
        };
        s.push_str(&format!(
            "{} {}: {} parts, {made_of}, {} {}, redistributable: {}\n",
            o.style,
            o.kind.as_str(),
            o.parts.len(),
            if o.license.id.is_empty() { "unstated licence" } else { &o.license.id },
            o.license.status,
            o.license.redistributable
        ));
    }
    s
}

/// A dressed page as one standalone SVG, the way `qvp2svg` is for the page itself. The
/// ornament layer comes first so it paints behind the print, as a host must draw it.
/// It shows the printed page: the placements of a layout are left out.
pub fn dress_svg(page: &mut qvp_core::Page) -> String {
    use std::fmt::Write;
    let vb = page.view_box();
    let mut s = String::with_capacity(256 * 1024);
    write!(
        s,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{:.3} {:.3} {:.3} {:.3}\">",
        vb[0], vb[1], vb[2], vb[3]
    )
    .unwrap();
    if let Some(dress) = page.dress_of() {
        s.push_str("<g class=\"ornaments\">");
        for (i, d) in dress.draws.iter().enumerate() {
            let Some(outline) = page.dress_outline(d.outline) else { continue };
            let gradient = (d.flags & (qvp_core::ODF_LINEAR | qvp_core::ODF_RADIAL) != 0).then(|| {
                let first = d.first_stop as usize;
                put_gradient(&mut s, i, d.flags, &dress.stops[first..first + d.n_stops as usize]);
                format!("url(#g{i})")
            });
            let paint = gradient.unwrap_or_else(|| format!("#{:06x}", d.color >> 8));
            let alpha = if d.n_stops > 0 { 0xff } else { d.color };
            let [a, b, c, dd, e, f] = d.transform;
            write!(s, "<path transform=\"matrix({a} {b} {c} {dd} {e} {f})\" d=\"{}\"", outline_d(outline)).unwrap();
            if d.flags & qvp_core::ODF_STROKE != 0 {
                let join = if d.flags & qvp_core::ODF_MITRE != 0 { "miter" } else { "round" };
                write!(s, " fill=\"none\" stroke=\"{paint}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"{join}\" stroke-miterlimit=\"8\"", d.stroke_width).unwrap();
                put_opacity(&mut s, "stroke-opacity", alpha);
            } else {
                write!(s, " fill=\"{paint}\"").unwrap();
                put_opacity(&mut s, "fill-opacity", alpha);
                if d.flags & qvp_core::ODF_EVENODD != 0 {
                    s.push_str(" fill-rule=\"evenodd\"");
                }
            }
            s.push_str("/>");
        }
        s.push_str("</g>");
    }
    // The print on top, in each path's current colour. The rings the dress hid are
    // transparent and are left out.
    let colors = page.colors().to_vec();
    let p = page.data();
    for (i, r) in p.paths.iter().enumerate() {
        let color = colors[i];
        if color & 0xff == 0 {
            continue;
        }
        let Ok(cmds) = p.path_cmds(i) else { continue };
        write!(s, "<path d=\"{}\" fill=\"#{:06x}\"", qvp_format::svg_path_d(&cmds, p.header.quant), color >> 8)
            .unwrap();
        put_opacity(&mut s, "fill-opacity", color);
        if r.flags & qvp_format::PF_EVENODD != 0 {
            s.push_str(" fill-rule=\"evenodd\"");
        }
        s.push_str("/>");
    }
    s.push_str("</svg>");
    s
}

/// The gradient of one draw, in the units of its outline.
fn put_gradient(s: &mut String, id: usize, flags: u32, stops: &[GradientStop]) {
    use std::fmt::Write;
    let linear = flags & qvp_core::ODF_LINEAR != 0;
    let (tag, at) =
        if linear { ("linearGradient", "x1=\"0\" x2=\"1\"") } else { ("radialGradient", "cx=\"0\" cy=\"0\" r=\"1\"") };
    write!(s, "<{tag} id=\"g{id}\" gradientUnits=\"userSpaceOnUse\" {at}>").unwrap();
    for stop in stops {
        write!(s, "<stop offset=\"{}\" stop-color=\"#{:06x}\"", stop.offset, stop.color >> 8).unwrap();
        put_opacity(s, "stop-opacity", stop.color);
        s.push_str("/>");
    }
    write!(s, "</{tag}>").unwrap();
}

/// An outline as SVG path data.
fn outline_d(outline: &qvp_core::Outline) -> String {
    use std::fmt::Write;
    let mut d = String::with_capacity(outline.pts.len() * 8);
    let mut at = 0;
    for &op in &outline.ops {
        let (letter, n) = match op {
            qvp_format::OP_MOVE => ('M', 1),
            qvp_format::OP_LINE => ('L', 1),
            qvp_format::OP_QUAD => ('Q', 2),
            qvp_format::OP_CUBIC => ('C', 3),
            _ => ('Z', 0),
        };
        d.push(letter);
        for v in &outline.pts[at..at + 2 * n] {
            write!(d, "{v:.6} ").unwrap();
        }
        at += 2 * n;
    }
    d
}

/// Write the opacity attribute `name` when `color` is not fully opaque.
fn put_opacity(s: &mut String, name: &str, color: u32) {
    use std::fmt::Write;
    let a = color & 0xff;
    if a < 0xff {
        write!(s, " {name}=\"{:.4}\"", a as f32 / 255.0).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A catalogue in a folder of its own, which goes when the test ends.
    struct Catalogue {
        dir: PathBuf,
        assets: Vec<String>,
        label_sets: Vec<String>,
        label_layouts: Vec<String>,
    }

    impl Drop for Catalogue {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    impl Catalogue {
        fn new() -> Catalogue {
            static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let dir = std::env::temp_dir().join(format!("qvp-ornaments-{}-{n}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            Catalogue { dir, assets: vec![], label_sets: vec![], label_layouts: vec![] }
        }
        fn write(&self, name: &str, text: &str) {
            let path = self.dir.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        /// Write an SVG with a view box of `w` by `h`.
        fn svg(&self, name: &str, w: f32, h: f32, body: &str) {
            let open = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}">"##);
            self.write(name, &format!("{open}{body}</svg>"));
        }
        /// List an asset of the style `t` with `rest`, the fields a test needs.
        fn asset(&mut self, kind: &str, rest: &str) {
            self.assets.push(format!(
                r##"{{"id":"{kind}/t","type":"{kind}","style":"t","lineage":"scan","riwayah":"Hafs 'an 'Asim","viewBox":"0 0 60 100",
 "license":{{"id":"CC0-1.0","status":"confirmed","attribution":"x"}},{rest}}}"##
            ));
        }
        fn build_with(&self, opts: &BuildOptions) -> Result<(OrnamentSet, Report), String> {
            let json = format!(
                r##"{{"schema":"quran-assets/catalog@1","assets":[{}],"label_sets":[{}],"label_layouts":{{{}}}}}"##,
                self.assets.join(","),
                self.label_sets.join(","),
                self.label_layouts.join(",")
            );
            self.write("catalog.json", &json);
            build(&self.dir, opts)
        }
        fn build(&self) -> (OrnamentSet, Report) {
            self.build_with(&BuildOptions::default()).unwrap()
        }
    }

    const NO_WARNING: [&str; 0] = [];

    /// A band with a window, drawn as one half and its mirror, and a font's medallion.
    fn band_and_medallion() -> Catalogue {
        let mut c = Catalogue::new();
        c.svg(
            "band.svg",
            200.0,
            100.0,
            r##"<g data-part="slot" fill="none"><path d="M50 10h100v80h-100z"/></g>
<g id="half"><g data-part="c1" fill="#ffffff"><path d="M0 0h100v100H0z"/></g>
<g data-part="line" stroke="#343f49" fill="none" stroke-width="1.5"><path d="M0 50h100"/></g></g>
<use href="#half" transform="matrix(-1 0 0 1 200 0)"/>"##,
        );
        c.svg(
            "medallion.svg",
            99.456,
            100.0,
            r##"<g data-part="c1" fill="#fff8e7"><path d="M0 0h99.456v100H0z" fill-rule="evenodd"/></g>"##,
        );
        c.assets = vec![
            r##"{"id":"surah-headers/mushaf-test","type":"surah-headers","style":"mushaf-test","lineage":"scan","riwayah":"Hafs 'an 'Asim",
 "variants":{"color":"band.svg"},
 "palette":[{"name":"slot","hex":"none"},{"name":"c1","hex":"#ffffff"},{"name":"line","hex":"#343f49","stroke":true}],
 "slots":[{"role":"surah-name","x":50,"y":10,"w":100,"h":80}],
 "license":{"id":"CC-BY-NC-SA-4.0","status":"provisional","attribution":"Traced from a scan"}}"##
                .into(),
            r##"{"id":"ayah-markers/font-001","type":"ayah-markers","style":"font-001","lineage":"font","riwayah":null,
 "variants":{"color":"medallion.svg"},"palette":[{"name":"c1","hex":"#fff8e7"}],
 "slots":[{"role":"ayah-number","x":32.7,"y":40.5,"w":34.1,"h":19.1}],
 "license":{"id":"OFL-1.1","status":"confirmed","attribution":"From an OFL font"}}"##
                .into(),
        ];
        c
    }

    #[test]
    fn a_run_of_pages_is_read() {
        assert_eq!((page_run("587"), page_run("177-186")), (Some((587, 587)), Some((177, 186))));
        assert_eq!((page_run("186-177"), page_run("x")), (None, None));
    }

    #[test]
    fn a_medallions_measured_size_is_carried() {
        let mut c = band_and_medallion();
        let last = c.assets.len() - 1;
        c.assets[last] = c.assets[last].replace(r##""lineage":"font","##, r##""lineage":"font","ring_scale":1.38,"##);
        let (set, _) = c.build();
        let scales: Vec<(OrnamentKind, f32)> = set.ornaments.iter().map(|o| (o.kind, o.ring_scale)).collect();
        assert!(
            scales.contains(&(OrnamentKind::AyahMark, 1.38)) && scales.contains(&(OrnamentKind::SurahHeader, 0.0)),
            "{scales:?}"
        );
    }

    #[test]
    fn builds_every_asset_of_the_catalogue() {
        let (set, report) = band_and_medallion().build();
        assert_eq!(report.warnings, NO_WARNING);
        let band = &set.ornaments[set.find(OrnamentKind::SurahHeader, "mushaf-test").unwrap()];
        assert_eq!(
            (band.lineage, band.riwayah.as_str(), band.quant),
            (Lineage::Scan, "Hafs 'an 'Asim", ORNAMENT_QUANT)
        );
        assert_eq!((band.license.redistributable, band.license.status.as_str()), (false, "provisional"));
        assert_eq!(band.asset.view_box, [0.0, 0.0, 200.0, 100.0]);
        assert_eq!(band.asset.slot, Some([50.0, 10.0, 100.0, 80.0]));
        // the palette comes from the catalogue, in its order
        assert_eq!(band.parts.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["slot", "c1", "line"]);
        assert_eq!(band.parts[1].color, 0, "the paper of a scanned design is left open");
        assert_eq!((band.parts[2].color, band.parts[2].stroke), (0x343f49ff, true));
        // slot + (c1 + line) drawn twice: the `<use>` mirror is expanded
        let paths = &set.paths[band.asset.outlines.first as usize..][..band.asset.outlines.count as usize];
        assert_eq!(paths.len(), 5);
        assert_eq!((paths[2].part, paths[2].flags, paths[2].stroke_width), (2, OPF_STROKE, 1500));
        // the mirrored copy lands on the right half, in asset units
        assert_eq!((paths[3].bbox.x0, paths[3].bbox.x1), (100_000, 200_000));

        let marker = &set.ornaments[set.find(OrnamentKind::AyahMark, "font-001").unwrap()];
        assert_eq!((marker.lineage, marker.riwayah.as_str()), (Lineage::Font, ""));
        assert!(marker.license.redistributable);
        assert_eq!(marker.asset.slot.map(|s| s[0]), Some(32.7));
        assert_eq!(set.paths[marker.asset.outlines.first as usize].flags, OPF_EVENODD);
    }

    #[test]
    fn a_licence_or_a_style_can_leave_an_asset_out() {
        let c = band_and_medallion();
        let (set, report) = c.build_with(&BuildOptions { redistributable_only: true, ..Default::default() }).unwrap();
        assert_eq!(set.ornaments.iter().map(|o| o.style.as_str()).collect::<Vec<_>>(), ["font-001"]);
        assert_eq!(report.warnings, ["mushaf-test/surah_header: provisional, left out"]);
        let only = |style: &str| c.build_with(&BuildOptions { styles: vec![style.into()], ..Default::default() });
        assert_eq!(only("mushaf-test").unwrap().0.ornaments.len(), 1);
        assert!(only("nope").is_err());
    }

    /// The pieces of a border whose paper is white: a corner, a joint and an edge. The edge has
    /// a blue ground with white petals, a pink stripe, a grey one, the solid shape line art keeps
    /// and a pen line.
    const EDGE: &str = r##"<g data-layer="0"><path data-part="c1" fill="#ffffff" d="M0 0h40v10H0z"/></g>
<g data-layer="1"><path data-part="line" fill="#303641" d="M0 0h40v10H0z"/></g>
<g data-layer="2"><path data-part="c2" fill="#5ba0d0" d="M0 0h40v6H0z"/><path data-part="c3" fill="#e8b0c8" d="M0 6h40v3H0z"/>
<path data-part="c4" fill="#d3d2d3" d="M0 0h40v9H0z"/></g>
<g data-layer="3"><path data-part="c1" fill="#ffffff" d="M10 2h2v2h-2z"/></g>
<g data-layer="4"><path data-part="line" stroke="#303641" stroke-width="0.4" fill="none" d="M0 9h40"/></g>"##;
    const DOT: &str = r##"<path data-part="c2" fill="#5ba0d0" data-layer="2" d="M0 0h2v2H0z"/>"##;
    const PALETTE: &str = r##""palette":[{"name":"c1","hex":"#ffffff"},{"name":"c2","hex":"#5ba0d0"},{"name":"c3","hex":"#e8b0c8"},
 {"name":"c4","hex":"#d3d2d3"},{"name":"c5","hex":"#f7fbfd"},{"name":"line","hex":"#303641","stroke":true}]"##;

    /// A border `t` with `slices`, the fields after the files, and the pieces `drawn`.
    fn border(slices: &str, drawn: &[&str]) -> Catalogue {
        let mut c = Catalogue::new();
        let mut files = vec![];
        for name in ["corner", "joint", "edge", "edge-short", "plaque", "plaque-bar", "edge-side", "joint-side"] {
            let needed = match name {
                "edge-short" => slices.contains("repeat_short"),
                "plaque" | "plaque-bar" => slices.contains(r##""plaque":{"##),
                "edge-side" | "joint-side" => false,
                _ => true,
            };
            if !needed && !drawn.contains(&name) {
                continue;
            }
            if drawn.contains(&name) {
                c.svg(&format!("{name}.svg"), 40.0, 10.0, if name == "edge" { EDGE } else { DOT });
            }
            files.push(format!(r##""{name}":"{name}.svg""##));
        }
        c.asset("page-frames", &format!(r##"{PALETTE},"slices":{{"files":{{{}}},{slices}}}"##, files.join(",")));
        c
    }
    const PLAIN: &str =
        r##""axis":20,"repeat":40,"inset":9,"outset":2,"solid":{"line":[1]},"printed":{"top":4,"side":7,"bottom":4}"##;
    const PLAQUED: &str = r##""axis":4,"repeat":40,"repeat_short":25,"inset":7,"outset":0,"solid":{"line":[]},
 "printed":{"top":[{"plaque":39},"edge-short",{"plaque":39}],"side":4,"bottom":["edge",{"plaque":22},"edge"]},
 "plaque":{"end":11,"least":22,"name":39,"number":22,"text":[8,-0.5,5.5],"outset":2}"##;

    #[test]
    fn a_page_frame_becomes_a_border_of_pieces() {
        let (set, report) = border(PLAIN, &["corner", "joint", "edge"]).build();
        assert_eq!(report.warnings, NO_WARNING);
        let o = &set.ornaments[0];
        assert_eq!(
            (o.kind, o.quant, o.asset.view_box),
            (OrnamentKind::PageFrame, SLICE_QUANT, [0.0, 0.0, 60.0, 100.0])
        );
        assert_eq!(o.asset.outlines.count, 0, "the pieces are the whole drawing");
        let b = o.border().unwrap();
        assert_eq!((b.axis, b.repeat, b.repeat_short, b.inset, b.outset), (20.0, 40.0, 0.0, 9.0, 2.0));
        assert_eq!(b.width, 200.0, "two corners and four repeats");
        assert_eq!([b.corner.count, b.joint.count, b.edge.count, b.edge_short.count], [1, 1, 7, 0]);
        assert_eq!((b.line_layers.as_slice(), b.plaque.is_none(), b.lettering.as_str()), ([1].as_slice(), true, ""));
        // the blue covers more of an edge than the pink, and a grey or a solid shape is no ground
        assert_eq!(o.parts[b.ground as usize].name, "c2");
    }

    #[test]
    fn a_frame_keeps_the_side_pieces_apart_from_those_of_the_top() {
        let mut c = border(PLAIN, &["corner", "joint", "edge"]);
        // told apart by their outlines: two for the edge of the sides, three for their joint
        c.svg("edge-side.svg", 40.0, 10.0, &DOT.repeat(2));
        c.svg("joint-side.svg", 40.0, 10.0, &DOT.repeat(3));
        let sided = r##""files":{"edge-side":"edge-side.svg","joint-side":"joint-side.svg","##;
        c.assets[0] = c.assets[0].replace(r##""files":{"##, sided);
        let (set, report) = c.build();
        assert_eq!(report.warnings, NO_WARNING);
        let b = set.ornaments[0].border().unwrap();
        let u = b.units.as_ref().unwrap();
        assert_eq!([b.edge.count, b.joint.count, u.edge_side.count, u.joint_side.count], [7, 1, 2, 3]);
    }

    #[test]
    fn a_frame_drawn_taller_than_its_pieces_says_so() {
        // two corners, seven repeats and the reach over the outer line, down against across
        let sliced = (2.0 * 22.0 + 7.0 * 40.0) / (2.0 * 22.0 + 4.0 * 40.0);
        let tall = |height: f32| {
            let mut c = border(PLAIN, &["corner", "joint", "edge"]);
            c.assets[0] = c.assets[0].replace("0 0 60 100", &format!("0 0 60 {height}"));
            c.build().0.ornaments[0].border().unwrap().tall
        };
        assert_eq!(tall(60.0 * sliced), 0.0, "a drawing of the pieces' own shape states nothing");
        assert!((tall(60.0 * sliced * 1.01) - 1.01).abs() < 1e-4);
    }

    #[test]
    fn a_medallion_keeps_the_inks_of_its_opening() {
        let inks = |opening: &str| {
            let mut c = band_and_medallion();
            let last = c.assets.len() - 1;
            let stated = format!(r##""lineage":"font",{opening}"##);
            c.assets[last] = c.assets[last].replace(r##""lineage":"font","##, &stated);
            c.build_with(&BuildOptions::default())
                .map(|(set, _)| set.ornaments.iter().flat_map(|o| o.opening_inks.clone()).collect::<Vec<_>>())
        };
        assert_eq!(inks("").unwrap(), [], "none stated: the inks of every page");
        assert_eq!(inks(r##""opening":{"c1":"#2e944e"},"##).unwrap(), [(0, 0x2e944eff)]);
        assert!(inks(r##""opening":{"c9":"#2e944e"},"##).unwrap_err().contains("c9"));
        assert!(inks(r##""opening":{"c1":"none"},"##).unwrap_err().contains("c1"));
    }

    #[test]
    fn a_page_frame_keeps_the_print_s_counts_and_place() {
        let read = |slices: &str| {
            let set = border(slices, &["corner", "joint", "edge"]).build().0;
            set.ornaments[0].border().unwrap().printed.clone().unwrap()
        };
        let counts = read(PLAIN);
        assert_eq!((counts.top.len(), counts.side.len(), counts.bottom.len()), (4, 7, 4));
        assert!(counts.place.is_none(), "nothing is stated of where the print has it");
        let stated = format!(
            r##"{PLAIN},"printed_page":{{"size":[345,550],"blank":[4,2],"right":[-26,-25,391,600],"left":[-24,-25,391,600],"band":319.5}}"##
        );
        let at = read(&stated).place.unwrap();
        assert_eq!((at.size, at.blank, at.band), ([345.0, 550.0], [4.0, 2.0], 319.5));
        assert_eq!((at.right[0], at.left[0]), (-26.0, -24.0));
    }

    /// A frame is drawn as its right page; the one thing to say of the left is that it mirrors.
    #[test]
    fn a_page_frame_says_that_its_left_pages_mirror_it() {
        let build = |slices: &str| {
            let built = border(slices, &["corner", "joint", "edge"]).build_with(&BuildOptions::default());
            built.map(|(set, _)| set.ornaments[0].border().unwrap().left_mirrored)
        };
        assert_eq!(build(PLAIN), Ok(false));
        assert_eq!(build(&format!(r##"{PLAIN},"left_page":"mirrored""##)), Ok(true));
        for wrong in [r##""same""##, r##""mirrored-right""##, "true"] {
            let error = build(&format!(r##"{PLAIN},"left_page":{wrong}"##)).unwrap_err();
            assert!(error.contains("slices.left_page"), "{wrong}: {error}");
        }
    }

    #[test]
    fn a_page_frame_keeps_the_edges_the_print_turns() {
        let build = |slices: &str| {
            let (set, report) = border(slices, &["corner", "joint", "edge"]).build();
            (set.ornaments.first().and_then(|o| o.border()?.printed.clone()), report)
        };
        let stated = format!(r##"{PLAIN},"turned":{{"top":[1],"left":[3],"right":[0,6]}}"##);
        let turned = build(&stated).0.unwrap().turned;
        assert_eq!((turned.top, turned.right, turned.bottom, turned.left), (vec![1], vec![0, 6], vec![], vec![3]));
        // the sides have four links, and seven
        let past = format!(r##"{PLAIN},"turned":{{"top":[4]}}"##);
        let built = border(&past, &["corner", "joint", "edge"]).build_with(&BuildOptions::default());
        let error = built.map(|_| ()).unwrap_err();
        assert!(error.contains("slices.turned.top"), "{error}");
    }

    #[test]
    fn a_border_with_plaques_counts_them_in_its_width() {
        let all = ["corner", "joint", "edge", "edge-short", "plaque", "plaque-bar"];
        let (set, report) = border(PLAQUED, &all).build();
        assert_eq!(report.warnings, NO_WARNING);
        let b = set.ornaments[0].border().unwrap();
        assert_eq!((b.width, b.repeat_short, b.edge_short.count), (8.0 + 39.0 + 25.0 + 39.0, 25.0, 1));
        let p = b.plaque.as_ref().unwrap();
        assert_eq!(
            (p.end, p.least, p.name, p.number, p.text, p.outset),
            (11.0, 22.0, 39.0, 22.0, [8.0, -0.5, 5.5], 2.0)
        );
        assert_eq!((p.start.count, p.bar.count), (1, 1));
    }

    #[test]
    fn a_margin_frame_is_a_cap_a_bar_and_a_foot_around_a_place_for_words() {
        let slices = r##""slices":{"files":{"cap":"cap.svg","bar":"bar.svg","foot":"foot.svg"},"scale":0.35,"width":137.3,
 "cap":196.21,"foot":17.95,"text":{"half":51,"top":177.5,"bottom":23.7},"solid":{"line":[8],"mono":[4,5,8]}}"##;
        let built = |drawn: &[&str], slices: &str| {
            let mut c = Catalogue::new();
            for name in drawn {
                c.svg(&format!("{name}.svg"), 40.0, 10.0, if *name == "cap" { EDGE } else { DOT });
            }
            // a second ornament, so a set without the frame is still a set
            c.svg("band.svg", 9.0, 9.0, DOT);
            c.asset("surah-headers", r##""variants":{"color":"band.svg"},"palette":[]"##);
            c.asset("margin-frames", &format!("{PALETTE},{slices}"));
            c.build()
        };
        let (set, report) = built(&["cap", "bar", "foot"], slices);
        assert_eq!(report.warnings, NO_WARNING);
        let o = &set.ornaments[set.find(OrnamentKind::MarginFrame, "t").unwrap()];
        assert_eq!((o.quant, o.asset.outlines.count), (SLICE_QUANT, 0));
        let f = o.margin_frame().unwrap();
        assert_eq!((f.width, f.cap_length, f.foot_length, f.text), (137.3, 196.21, 17.95, [51.0, 177.5, 23.7]));
        assert_eq!((f.cap.count, f.bar.count, f.foot.count, f.line_layers.as_slice()), (7, 1, 1, [8].as_slice()));
        assert_eq!(o.parts[0].color, 0, "the paper under it is left open");
        assert!(describe(&set).contains("t margin_frame: 7 parts, 9 outlines, 137.3 wide with 102 for words"));
        // a frame that lacks a piece or a length is no frame
        for (drawn, slices, says) in [
            (vec!["cap", "bar"], slices.to_owned(), "foot.svg"),
            (vec!["cap", "bar", "foot"], slices.replace(r##""half":51,"##, ""), "no text.half"),
        ] {
            let (set, report) = built(&drawn, &slices);
            assert_eq!(set.ornaments.iter().map(|o| o.kind).collect::<Vec<_>>(), [OrnamentKind::SurahHeader]);
            let [warning] = &report.warnings[..] else { panic!("{:?}", report.warnings) };
            assert!(warning.starts_with("t/margin_frame: ") && warning.contains(says), "{warning}");
        }
    }

    /// A border is never stretched, so one that lacks a piece is no border, and a set without one
    /// of its page frames is not built.
    #[test]
    fn a_page_frame_that_cannot_be_read_stops_the_build() {
        // the later list of files is the one read
        let unread = format!(
            r##"{PLAIN},"files":{{"corner":"corner.svg","joint":"joint.svg","edge":"edge.svg","crest":"edge.svg"}}"##
        );
        for (slices, drawn, says) in [
            (PLAIN, vec!["corner", "joint"], "edge.svg"),
            (PLAQUED, vec!["corner", "joint", "edge", "edge-short", "plaque"], "plaque-bar.svg"),
            (r##""axis":20,"repeat":40,"inset":9,"printed":{"top":4}"##, vec!["corner", "joint", "edge"], "no outset"),
            (r##""axis":20,"repeat":40,"inset":9,"outset":2,"printed":{"side":4}"##, vec!["corner"], "no printed.top"),
            (unread.as_str(), vec!["corner", "joint", "edge"], "slices.files.crest is not read"),
        ] {
            let mut c = border(slices, &drawn);
            c.svg("band.svg", 9.0, 9.0, DOT);
            c.asset("surah-headers", r##""variants":{"color":"band.svg"},"palette":[]"##);
            let e = c.build_with(&BuildOptions::default()).err().expect(says);
            assert!(e.starts_with("t/page_frame: ") && e.contains(says), "{e}");
        }
        // a frame that was never cut into pieces
        let mut c = Catalogue::new();
        c.svg("whole.svg", 60.0, 100.0, DOT);
        c.asset("page-frames", r##""variants":{"color":"whole.svg"},"palette":[]"##);
        assert!(c.build_with(&BuildOptions::default()).is_err(), "nothing to build");
    }

    #[test]
    fn the_paper_of_a_border_is_left_open_and_its_white_petals_stay() {
        let (set, _) = border(PLAIN, &["corner", "joint", "edge"]).build();
        let o = &set.ornaments[0];
        let edge = &set.paths[o.border().unwrap().edge.first as usize..];
        assert_eq!(o.parts[edge[0].part as usize].color, 0, "white under everything is the paper");
        let petal = edge.iter().find(|p| p.layer == 3).unwrap();
        assert_eq!((o.parts[petal.part as usize].name.as_str(), o.parts[petal.part as usize].color), ("white", WHITE));
        // a tint that is almost white is its ink on the paper: the same colour over white
        let tint = o.parts.iter().find(|p| p.name == "c5").unwrap().color;
        let alpha = tint & 0xff;
        assert!(alpha < 0x20, "{tint:08x}");
        for (shift, printed) in [(24, 0xf7), (16, 0xfb), (8, 0xfd)] {
            let ink = tint >> shift & 0xff;
            let over_white = (ink * alpha + 255 * (255 - alpha)) as f32 / 255.0;
            assert!((over_white - printed as f32).abs() < 1.0, "{tint:08x}");
        }
        // every other colour is the catalogue's
        assert_eq!(o.parts[1].color, 0x5ba0d0ff);
        assert_eq!(o.parts[3].color, 0xd3d2d3ff);
    }

    /// Two mushafs' labels. The first names juzs, and has marks with numbers. The second names
    /// hizbs, prints one mark for two quarters and none for a juz, and takes its digits from the
    /// first.
    fn labels() -> Catalogue {
        let mut c = border(PLAIN, &["corner", "joint", "edge"]);
        c.assets[0] = c.assets[0].replacen("\"type\"", r##""label_layout":"other","type""##, 1);
        for name in
            ["surah-002", "juz-01", "hizb-01", "digit-1", "rubu-al-hizb", "hizb", "juz", "saktah", "thumn", "ring"]
        {
            c.svg(
                &format!("labels/{name}.svg"),
                20.0,
                10.0,
                r##"<g data-part="ink" fill="currentColor"><path d="M0 0h20v10H0z"/></g>"##,
            );
        }
        let set = |typ: &str, style: &str| {
            format!(
                r##"{{"id":"{typ}/{style}","type":"{typ}","index":"labels/{style}-{typ}.json",
 "license":{{"id":"LicenseRef-X","status":"provisional","attribution":"x"}}}}"##
            )
        };
        let sets = [
            ("running-heads", "pages"),
            ("page-numbers", "pages"),
            ("margin-marks", "pages"),
            ("margin-medallions", "pages"),
            ("running-heads", "other"),
            ("margin-marks", "other"),
        ];
        c.label_sets = sets.iter().map(|(typ, style)| set(typ, style)).collect();
        let index = |typ: &str, style: &str, labels: &str| {
            c.write(&format!("labels/{style}-{typ}.json"), &format!(r##"{{"labels":[{labels}]}}"##))
        };
        index(
            "running-heads",
            "pages",
            r##"{"of":"surah","number":2,"file":"surah-002.svg","view_box":[45.2,13.6],"baseline":10.7},
{"of":"juz","number":1,"file":"juz-01.svg","view_box":[40.3,14.9],"baseline":12.2},{"of":"basmalah","file":"none.svg"}"##,
        );
        index(
            "page-numbers",
            "pages",
            r##"{"of":"digit","number":1,"file":"digit-1.svg","view_box":[4.1,8],"baseline":7.9,"left_bearing":1.1,"ink":[2,2.4]}"##,
        );
        index(
            "margin-marks",
            "pages",
            r##"
{"id":"rubu_al_hizb","of":"rubu_al_hizb","file":"rubu-al-hizb.svg","view_box":[17,20],"medallion":"ring","in_medallion":{"x":8,"y":44},
 "number_slots":[{"number":"hizb","center_x":8.5,"baseline":20.5,"scale":0.6,"digit_spacing":-0.3},{"number":"thumn","center_x":1,"baseline":1,"scale":1}]},
{"id":"juz","of":"juz","file":"juz.svg","view_box":[23,18],"medallion":"tall","in_medallion":{"x":6,"y":40},
 "number_slots":[{"number":"juz","center_x":4.6,"baseline":6.3,"scale":0.7},{"number":"hizb","center_x":4.6,"baseline":16,"scale":0.7}]},
{"id":"sajdah_rubu_al_hizb","of":"sajdah_rubu_al_hizb","file":"rubu-al-hizb.svg","view_box":[17,20],"medallion":"ring","in_medallion":{"x":8,"y":44}},
{"id":"saktah","of":"saktah","ayah":"36:52","file":"saktah.svg","view_box":[17,20],"medallion":"ring","in_medallion":{"x":8,"y":44}},
{"id":"thumn","of":"thumn","file":"thumn.svg","view_box":[13,17],"medallion":"ring","in_medallion":{"x":8,"y":44}},
{"id":"hizb","of":"hizb","file":"hizb.svg","view_box":[17,20],"medallion":"gone","in_medallion":{"x":8,"y":44}}"##,
        );
        index(
            "margin-medallions",
            "pages",
            r##"{"id":"ring","of":"quarter","file":"ring.svg","view_box":[34.4,71],"symmetry":"2"},
{"id":"tall","of":"hizb","file":"ring.svg","view_box":[34.4,110.5],"symmetry":"4"}"##,
        );
        index(
            "running-heads",
            "other",
            r##"{"of":"surah","number":2,"file":"surah-002.svg","view_box":[45.2,13.6],"baseline":10.7},
{"of":"hizb","number":1,"file":"hizb-01.svg","view_box":[40.3,15],"baseline":12}"##,
        );
        index(
            "margin-marks",
            "other",
            r##"
{"id":"rubu_al_hizb","of":"rubu_al_hizb","file":"rubu-al-hizb.svg","view_box":[10,14],"medallion":"ring","in_medallion":{"x":8,"y":45}},
{"id":"hizb","of":"hizb","file":"hizb.svg","view_box":[17,20],"medallion":"ring","in_medallion":{"x":8,"y":44}}"##,
        );
        let place = |side: &str, gap: &str| {
            format!(r##"{{"side":"{side}","ink_inset":5.4,"baseline_above_border":7.2{gap}}}"##)
        };
        let common = r##""border":{"right_page":[21,48,314,499],"left_page":[68,48,362,499]},"margin_mark":{"medallion_gap_to_border":8.25}"##;
        c.label_layouts = vec![
            format!(
                r##""other":{{"style":"mushaf-other","riwayah":"Qalun 'an Nafi'",{common},
 "sets":{{"running-heads":["running-heads/other"],"page-numbers":["page-numbers/pages"],"margin-marks":["margin-marks/other"],"margin-medallions":["margin-medallions/pages"]}},
 "running_head":{{"surah":{},"hizb":{}}},"page_number":{{"centred_by":"ink","baseline_below_border":15.1,"scale":0.9}}}}"##,
                place("right", r##","gap_between_names":13.6"##),
                place("left", "")
            ),
            format!(
                r##""pages":{{"style":"{PAGE_LETTERING}","riwayah":"Hafs 'an 'Asim",{common},
 "sets":{{"running-heads":["running-heads/pages"],"page-numbers":["page-numbers/pages"],"margin-marks":["margin-marks/pages"],"margin-medallions":["margin-medallions/pages"]}},
 "running_head":{{"surah":{},"juz":{}}},"page_number":{{"centred_by":"advance","baseline_below_border":15.1,"scale":1}}}}"##,
                place("left", r##","gap_between_names":13.6"##),
                place("right", "")
            ),
        ];
        c
    }

    fn lettering<'a>(set: &'a OrnamentSet, style: &str) -> &'a Lettering {
        set.ornaments[set.find(OrnamentKind::Lettering, style).unwrap()].lettering().unwrap()
    }

    /// A print with a few names of its own lists its set before the one it shares.
    #[test]
    fn a_name_comes_from_the_first_set_of_the_layout_that_has_it() {
        let mut c = labels();
        let set = |style: &str, names: &str| {
            c.write(&format!("labels/{style}-running-heads.json"), &format!(r##"{{"labels":[{names}]}}"##));
        };
        let surah = |number: u16, width: f32, pages: &str| {
            format!(
                r##"{{"of":"surah","number":{number},"file":"surah-002.svg","view_box":[{width},13.6],"baseline":10.7{pages}}}"##
            )
        };
        set("pages", &surah(2, 30.0, ""));
        let shared = [surah(2, 45.0, r##","pages":["3-4"]"##), surah(3, 40.0, r##","pages":["50"]"##)];
        set("other", &shared.join(","));
        let layout = c.label_layouts.last_mut().unwrap();
        *layout = layout.replace(
            r##""running-heads":["running-heads/pages"]"##,
            r##""running-heads":["running-heads/pages","running-heads/other"]"##,
        );
        let (set, _) = c.build();
        let l = lettering(&set, PAGE_LETTERING);
        let width = |n| l.label(LabelKind::Surah, n).unwrap().width;
        assert_eq!((width(2), width(3)), (30.0, 40.0), "its own, and the shared one where it has none");
        assert_eq!(l.labels.iter().filter(|x| (x.kind, x.number) == (LabelKind::Surah, 2)).count(), 1);
        assert!(l.variants.is_empty(), "the shared drawing of a name takes no page from the first");
        let named: Vec<_> = l.head_pages.iter().map(|h| (h.surah, h.first, h.last)).collect();
        assert_eq!(named, [(2, 3, 4), (3, 50, 50)], "pages the first set does not state");
    }

    /// A lettering's labels are the Hafs writing, and beside them every other riwayah's, whichever
    /// print's layout lists its set.
    #[test]
    fn a_name_is_kept_as_each_riwayah_writes_it() {
        let mut c = labels();
        let surah = |number: u16, width: f32| {
            format!(
                r##"{{"of":"surah","number":{number},"file":"surah-002.svg","view_box":[{width},13.6],"baseline":10.7}}"##
            )
        };
        for (style, width) in [("duri-kfgqpc-1443", 45.0), ("qalun-kfgqpc-1443", 50.0), ("hafs-kfgqpc-1441", 30.0)] {
            c.write(&format!("labels/{style}-running-heads.json"), &format!(r##"{{"labels":[{}]}}"##, surah(2, width)));
            c.label_sets.push(format!(
                r##"{{"id":"running-heads/{style}","type":"running-heads","index":"labels/{style}-running-heads.json",
 "license":{{"id":"LicenseRef-X","status":"provisional","attribution":"x"}}}}"##
            ));
        }
        // the shared print is Hafs; the other lists its own Qalun set, and a Duri one stands first
        let heads = |layout: &mut String, from: &str, to: &str| {
            let old = format!(r##""running-heads":["running-heads/{from}"]"##);
            assert!(layout.contains(&old));
            *layout = layout.replace(&old, &format!(r##""running-heads":{to}"##));
        };
        heads(&mut c.label_layouts[0], "other", r##"["running-heads/qalun-kfgqpc-1443"]"##);
        heads(
            &mut c.label_layouts[1],
            "pages",
            r##"["running-heads/duri-kfgqpc-1443","running-heads/hafs-kfgqpc-1441"]"##,
        );
        let (set, _) = c.build();
        for style in [PAGE_LETTERING, "mushaf-other"] {
            let l = lettering(&set, style);
            let width = |label: Option<&Label>| label.unwrap().width;
            assert_eq!(width(l.label(LabelKind::Surah, 2)), 30.0, "{style}: Hafs");
            assert_eq!(width(l.riwayah_name("duri", LabelKind::Surah, 2, 1)), 45.0, "{style}");
            assert_eq!(width(l.riwayah_name("qalun", LabelKind::Surah, 2, 1)), 50.0, "{style}");
            assert!(l.riwayah_name("hafs", LabelKind::Surah, 2, 1).is_none());
        }
    }

    #[test]
    fn a_layout_sets_its_drawings_bigger_and_its_marks_lower() {
        let plain = labels();
        let (as_drawn, _) = plain.build();
        let mut scaled = labels();
        let layout = scaled.label_layouts.last_mut().unwrap();
        *layout = layout
            .replace(r##""side":"left","##, r##""side":"left","scale":0.5,"##)
            .replace(r##""medallion_gap_to_border":8.25"##, r##""medallion_gap_to_border":8.25,"scale":2,"down":3.5"##);
        let (set, _) = scaled.build();
        let (a, b) = (lettering(&as_drawn, PAGE_LETTERING), lettering(&set, PAGE_LETTERING));
        assert_eq!((a.mark_down, b.mark_down), (0.0, 3.5));
        let name = |l: &Lettering| {
            let l = l.label(LabelKind::Surah, 2).unwrap();
            [l.width, l.height, l.baseline]
        };
        assert_eq!(name(b), name(a).map(|v| v * 0.5));
        let digit = |l: &Lettering| l.label(LabelKind::Digit, 1).unwrap().width;
        assert_eq!(digit(a), digit(b), "nothing else is touched");
        for (a, b) in a.marks.iter().zip(&b.marks) {
            assert_eq!([b.width, b.height, b.drop], [a.width, a.height, a.drop].map(|v| v * 2.0));
            assert_eq!(b.words_size, a.words_size.map(|v| v * 2.0));
            assert_eq!(b.words_at, a.words_at.map(|v| v * 2.0));
        }
    }

    #[test]
    fn a_lettering_with_a_head_missing_is_named() {
        let (set, _) = labels().build();
        let lacks = missing_heads(&set);
        assert!(lacks[0].starts_with(&format!("{PAGE_LETTERING}: no running head for surah [3, 4,")), "{lacks:?}");
        assert!(lacks[0].contains("juz [2, 3,"), "{lacks:?}");
    }

    #[test]
    fn marks_with_digits_of_their_own_give_their_places_for_the_page_s_too() {
        let c = labels();
        let (plain, _) = c.build();
        let index = c.dir.join("labels/pages-margin-marks.json");
        let marks = std::fs::read_to_string(&index).unwrap();
        // half as high as the page's digit, which is 8 high
        let digit = r##"{"labels":[{"of":"digit","number":1,"file":"digit-1.svg","view_box":[2,4],"baseline":4},"##;
        std::fs::write(&index, marks.replacen(r##"{"labels":["##, digit, 1)).unwrap();
        let (set, _) = c.build();
        let (a, b) = (lettering(&plain, PAGE_LETTERING), lettering(&set, PAGE_LETTERING));
        let own = b.mark_digits.iter().find(|d| d.number == 1).unwrap();
        assert_eq!((own.width, own.height, own.baseline), (4.0, 8.0, 8.0), "as high as the page's");
        let scale = |l: &Lettering| l.marks.iter().flat_map(|m| &m.numbers).map(|n| n.scale).collect::<Vec<_>>();
        assert_eq!(scale(b), scale(a).iter().map(|v| v * 0.5).collect::<Vec<_>>());
    }

    #[test]
    fn a_label_layout_becomes_a_lettering() {
        let (set, report) = labels().build();
        // a mark whose medallion no set has cannot be drawn
        assert_eq!(report.warnings, [r#"labels/hizb.svg: medallion "gone" is in no set"#]);
        // the lettering of the mushaf the pages come from stands first, whatever the catalogue's order
        let styles: Vec<&str> =
            set.ornaments.iter().filter(|o| o.kind == OrnamentKind::Lettering).map(|o| o.style.as_str()).collect();
        assert_eq!(styles, [PAGE_LETTERING, "mushaf-other"]);
        assert_eq!(set.ornaments[0].border().unwrap().lettering, "mushaf-other", "the frame's layout");

        let l = lettering(&set, PAGE_LETTERING);
        assert_eq!((l.border_width, l.page_number, l.digit_scale, l.mark_gap), (293.5, 15.1, 1.0, 8.25));
        assert_eq!((l.surah.on_right, l.surah.gap, l.division.on_right, l.center_by_ink), (false, 13.6, true, false));
        let kinds: Vec<(LabelKind, u16)> = l.labels.iter().map(|l| (l.kind, l.number)).collect();
        // `sets` is an object, read in its own order
        assert!(
            kinds.contains(&(LabelKind::Surah, 2)) && kinds.contains(&(LabelKind::Juz, 1)) && kinds.len() == 3,
            "{kinds:?}"
        );
        let digit = l.label(LabelKind::Digit, 1).unwrap();
        assert_eq!((digit.width, digit.baseline, digit.ink), (4.1, 7.9, [1.1, 3.1]), "a digit has air on both sides");
        assert_eq!(l.label(LabelKind::Surah, 2).unwrap().ink, [0.0, 45.2]);

        let other = lettering(&set, "mushaf-other");
        assert_eq!(
            (other.surah.on_right, other.division.on_right, other.center_by_ink, other.digit_scale),
            (true, false, true, 0.9)
        );
        assert!(other.label(LabelKind::Hizb, 1).is_some() && other.label(LabelKind::Juz, 1).is_none());
        // two letterings that use one file share its outlines
        assert_eq!(other.label(LabelKind::Digit, 1).unwrap().outlines, digit.outlines);
        // a label is drawn in the page's ink, whatever its file says
        let ornament = &set.ornaments[set.find(OrnamentKind::Lettering, "mushaf-other").unwrap()];
        assert_eq!(ornament.parts.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["ink", "medallion"]);
        assert_eq!(set.paths[digit.outlines.first as usize].part, INK);
    }

    #[test]
    fn a_second_drawing_of_a_name_is_kept_for_the_pages_it_lists_with_the_name_s_places() {
        let c = labels();
        let index = c.dir.join("labels/pages-running-heads.json");
        let heads = std::fs::read_to_string(&index).unwrap();
        let second = r##"{"of":"surah","number":2,"file":"surah-002.svg","view_box":[50,13.6],"baseline":10.7,
 "pages":["7","9-10"],"places":{"7":120.5}},{"of":"basmalah","##;
        std::fs::write(&index, heads.replacen(r##"{"of":"basmalah","##, second, 1)).unwrap();
        let (set, _) = c.build();
        let l = lettering(&set, PAGE_LETTERING);
        assert_eq!(l.label(LabelKind::Surah, 2).unwrap().width, 45.2);
        assert_eq!(l.variant(LabelKind::Surah, 2, 9).map(|v| v.width), Some(50.0));
        assert_eq!((l.variant(LabelKind::Surah, 2, 8), l.name_place(2, 7)), (None, Some(120.5)));
        assert_eq!(l.labels.iter().filter(|x| x.kind == LabelKind::Surah).count(), 1, "1.0 sees one");
    }

    #[test]
    fn a_margin_mark_is_its_medallion_its_words_and_the_places_of_its_numbers() {
        let (set, _) = labels().build();
        let l = lettering(&set, PAGE_LETTERING);
        let mark = |l: &Lettering, kind, with_sajdah| {
            l.marks.iter().find(|m| (m.kind, m.with_sajdah) == (kind, with_sajdah)).cloned()
        };
        let rubu_al_hizb = mark(l, MarkKind::RubuAlHizb, false).unwrap();
        assert_eq!(
            (rubu_al_hizb.width, rubu_al_hizb.height, rubu_al_hizb.words_at, rubu_al_hizb.drop),
            (34.4, 71.0, [8.0, 44.0], 54.0)
        );
        assert_eq!((rubu_al_hizb.has_two_caps, rubu_al_hizb.words_size), (false, [17.0, 20.0]));
        assert_eq!(set.paths[rubu_al_hizb.medallion.first as usize].part, MEDALLION);
        assert_eq!(set.paths[rubu_al_hizb.words.first as usize].part, INK);
        // the catalogue measures a number from the words, and the engine from the medallion
        let hizb = &rubu_al_hizb.numbers[0];
        assert_eq!(
            (hizb.of, hizb.center_x, hizb.baseline, hizb.scale, hizb.spacing),
            (MarkNumber::Hizb, 16.5, 64.5, 0.6, -0.3)
        );
        assert_eq!(rubu_al_hizb.numbers.len(), 1, "the page data has no eighths to number");
        let juz = mark(l, MarkKind::Juz, false).unwrap();
        assert_eq!(juz.numbers.iter().map(|n| n.of).collect::<Vec<_>>(), [MarkNumber::Juz, MarkNumber::Hizb]);
        assert_eq!((juz.has_two_caps, juz.height, juz.words_size), (true, 110.5, [23.0, 18.0]));
        assert!(mark(l, MarkKind::RubuAlHizb, true).is_some(), "a quarter with a sajdah");
        let saktah = mark(l, MarkKind::Saktah, false).unwrap();
        assert_eq!((saktah.surah, saktah.ayah), (36, 52));
        // a set that prints one mark for the first and the third quarter has it for both, and one
        // that prints none for a juz takes the hizb's
        let other = lettering(&set, "mushaf-other");
        for (kind, like) in [(MarkKind::ThalathatArbaAlHizb, MarkKind::RubuAlHizb), (MarkKind::Juz, MarkKind::Hizb)] {
            let (one, two) = (mark(other, kind, false).unwrap(), mark(other, like, false).unwrap());
            assert_eq!(MarginMark { kind: like, ..one }, two);
        }
        assert_eq!(other.marks.len(), 4);
    }

    #[test]
    fn a_frame_brings_the_lettering_printed_with_it() {
        let c = labels();
        let only =
            |style: &str| c.build_with(&BuildOptions { styles: vec![style.into()], ..Default::default() }).unwrap().0;
        let styles = |set: &OrnamentSet| set.ornaments.iter().map(|o| o.style.clone()).collect::<Vec<_>>();
        assert_eq!(styles(&only("t")), ["t", "mushaf-other"]);
        assert_eq!(styles(&only(PAGE_LETTERING)), [PAGE_LETTERING]);
        // and a lettering whose licence is open stays out of a set to redistribute
        let (set, report) = c.build_with(&BuildOptions { redistributable_only: true, ..Default::default() }).unwrap();
        assert_eq!(styles(&set), ["t"]);
        assert_eq!(report.warnings.len(), 2, "{:?}", report.warnings);
    }

    #[test]
    fn a_kind_is_built_alone_and_labels_alone_are_those_of_the_frames() {
        let c = labels();
        let only = |style: &str, kind| {
            let opts = BuildOptions { styles: vec![style.into()], kinds: vec![kind], ..Default::default() };
            c.build_with(&opts).map(|(set, _)| set.ornaments.iter().map(|o| (o.kind, o.style.clone())).collect())
        };
        type Held = Result<Vec<(OrnamentKind, String)>, String>;
        let frame: Held = only("t", OrnamentKind::PageFrame);
        assert_eq!(frame.unwrap(), [(OrnamentKind::PageFrame, "t".to_owned())]);
        // the frame of `t` is printed with the lettering of another style
        let letterings: Held = only("t", OrnamentKind::Lettering);
        assert_eq!(letterings.unwrap(), [(OrnamentKind::Lettering, "mushaf-other".to_owned())]);
        let none: Held = only("t", OrnamentKind::SurahHeader);
        assert!(none.is_err());
    }

    #[test]
    fn a_set_is_described_and_drawn_as_svg() {
        let (set, _) = labels().build();
        let text = describe(&set);
        assert!(
            text.contains("t page_frame: ") && text.contains("on c2, a repeat of 40, labels of mushaf-other"),
            "{text}"
        );
        assert!(text.contains("hafs-kfgqpc-1441 lettering: 2 parts, 3 labels, 6 margin marks"), "{text}");

        // the page of the letter scenarios, in a border with every label
        let hex = include_str!("../../../conformance/qvp1-letters.hex");
        let digits: Vec<u8> = hex.bytes().filter(u8::is_ascii_hexdigit).collect();
        let byte = |two: &[u8]| u8::from_str_radix(std::str::from_utf8(two).unwrap(), 16).unwrap();
        let mut page = qvp_core::Page::load(&digits.chunks(2).map(byte).collect::<Vec<_>>()).unwrap();
        let plain = dress_svg(&mut page);
        assert!(!plain.contains("class=\"ornaments\""));
        let set = std::sync::Arc::new(qvp_core::Ornaments::new(qvp_format::testing::ornament_set()));
        let spec = qvp_core::DressSpec { page_frame: qvp_format::testing::PAGE_FRAME, ..Default::default() };
        page.dress(&set, &spec).unwrap();
        let svg = dress_svg(&mut page);
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let count = |tag: &str| doc.descendants().filter(|n| n.tag_name().name() == tag).count();
        let dress = page.dress_of().unwrap();
        let shades = dress.draws.iter().filter(|d| d.n_stops > 0).count();
        assert!(shades > 0 && count("linearGradient") == shades, "{shades} shades");
        assert!(svg.contains("stroke-linejoin=\"miter\"") && svg.contains("url(#g"));
    }

    #[test]
    fn opacity_is_written_only_below_full_alpha() {
        let mut s = String::new();
        put_opacity(&mut s, "fill-opacity", 0x231f20ff);
        assert_eq!(s, "");
        put_opacity(&mut s, "fill-opacity", 0x231f2080);
        assert_eq!(s, " fill-opacity=\"0.5020\"");
    }
}
