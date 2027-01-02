//! Reads one SVG of the `quran-assets` catalogue into the outline pool of an ornament set.
//!
//! Nothing about the artwork changes. `<use>` instances are expanded (an asset draws
//! one half and mirrors it, and ids are file-local), transforms are flattened into
//! asset units, and each outline keeps the part its `data-part` names and the layer its
//! `data-layer` names. A gradient is kept as a gradient.
//!
//! An `<ellipse>`, `<circle>`, `<rect>`, `<polygon>` or `<polyline>` becomes path data
//! and goes through the same parser as a `<path>`. An element the engine cannot draw, a
//! `<use>` that points to nothing, and a clip or a mask are warnings.
use crate::affine::Affine;
use qvp_format::ornaments::*;
use qvp_format::Cmd;
use roxmltree::Node;
use std::collections::HashMap;
use std::path::Path;

/// The colours of one ornament while its files are read.
#[derive(Clone, Debug, Default)]
pub(crate) struct Palette {
    pub parts: Vec<Part>,
    /// Every outline takes this part, whatever its `data-part` says: a label has one ink.
    pub single: Option<u16>,
}

impl Palette {
    /// The part for `data-part="name"` painted in `color`, or in no colour of its own (a
    /// gradient, `currentColor`).
    ///
    /// A name stands for a colour only inside one file: two files of one ornament can name
    /// the same colour `c4` and `c5`. So a part is taken by its name and its colour. When
    /// the palette has the name with another colour, the file's own colour becomes a part of
    /// its own, and the second value says which name it could not take.
    fn part_of(&mut self, name: &str, color: Option<u32>, stroke: bool) -> (u16, Option<String>) {
        if let Some(i) = self.single {
            return (i, None);
        }
        let named = self.parts.iter().position(|p| p.name == name);
        let Some(first) = named else {
            self.parts.push(Part { name: name.to_owned(), color: color.unwrap_or(0x000000ff), stroke });
            return ((self.parts.len() - 1) as u16, None);
        };
        let Some(color) = color.filter(|&c| c != self.parts[first].color) else { return (first as u16, None) };
        let other = format!("{name}-{:06x}", color >> 8);
        if let Some(i) = self.parts.iter().position(|p| p.name == other) {
            return (i as u16, None);
        }
        let clash = format!("{name} is #{:06x} in the palette", self.parts[first].color >> 8);
        self.parts.push(Part { name: other, color, stroke });
        ((self.parts.len() - 1) as u16, Some(clash))
    }
}

/// The lengths of the outline pool and the palette before a read. A read that fails
/// cuts them back, so the set keeps no outline that no asset owns.
pub(crate) struct Mark {
    paths: usize,
    gradients: usize,
    ops: usize,
    parts: usize,
}

impl Mark {
    pub fn of(set: &OrnamentSet, palette: &Palette) -> Mark {
        Mark { paths: set.paths.len(), gradients: set.gradients.len(), ops: set.ops.len(), parts: palette.parts.len() }
    }
    pub fn restore(&self, set: &mut OrnamentSet, palette: &mut Palette) {
        set.paths.truncate(self.paths);
        set.gradients.truncate(self.gradients);
        set.ops.truncate(self.ops);
        palette.parts.truncate(self.parts);
    }
}

/// Read one asset SVG (`rel` under `dir`) and append its outlines to `set`, in steps of
/// 1 / `quant` of an asset unit. What the walk cannot draw goes to `warnings`. A file that
/// fails leaves nothing behind.
pub(crate) fn read_svg(
    dir: &Path,
    rel: &str,
    quant: u16,
    set: &mut OrnamentSet,
    palette: &mut Palette,
    warnings: &mut Vec<String>,
) -> Result<Asset, String> {
    read_svg_scaled(dir, rel, quant, (1.0, 0.0), set, palette, warnings)
}

/// [`read_svg`] with the drawing moved `dx` to the right and then `scale` times its size.
pub(crate) fn read_svg_scaled(
    dir: &Path,
    rel: &str,
    quant: u16,
    (scale, dx): (f64, f64),
    set: &mut OrnamentSet,
    palette: &mut Palette,
    warnings: &mut Vec<String>,
) -> Result<Asset, String> {
    let text = std::fs::read_to_string(dir.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
    parse_svg(&text, rel, quant, (scale, dx), set, palette, warnings).map_err(|e| format!("{rel}: {e}"))
}

/// [`read_svg`] on the text of the file. `file` is the name warnings give it.
fn parse_svg(
    text: &str,
    file: &str,
    quant: u16,
    (scale, dx): (f64, f64),
    set: &mut OrnamentSet,
    palette: &mut Palette,
    warnings: &mut Vec<String>,
) -> Result<Asset, String> {
    let doc = roxmltree::Document::parse(text).map_err(|e| format!("xml: {e}"))?;
    let root = doc.root_element();
    let view_box = numbers(root.attribute("viewBox").unwrap_or("")).ok_or("missing or bad viewBox")?;
    let slot = numbers(root.attribute("data-slot").unwrap_or(""));
    let mut by_id: HashMap<&str, Node> = HashMap::new();
    for n in root.descendants().filter(|n| n.is_element()) {
        if let Some(id) = n.attribute("id") {
            by_id.entry(id).or_insert(n);
        }
    }
    let first = set.paths.len() as u32;
    let mark = Mark::of(set, palette);
    let mut cx = Walk { quant: quant as f64, set, palette, by_id, depth: 0, file, warnings, warned_clip: false };
    cx.warn_clip(root);
    if let Err(e) =
        cx.walk(root, Affine { a: scale, b: 0.0, c: 0.0, d: scale, e: scale * dx, f: 0.0 }, &Paint::default())
    {
        mark.restore(set, palette);
        return Err(e);
    }
    Ok(Asset { view_box, slot, outlines: Outlines { first, count: set.paths.len() as u32 - first } })
}

/// `#rgb`, `#rrggbb`, `none` to 0xRRGGBBAA. Anything else is opaque black.
pub(crate) fn css_rgba(s: &str) -> u32 {
    let t = s.trim();
    if t.eq_ignore_ascii_case("none") || t.is_empty() {
        return 0;
    }
    let h = t.strip_prefix('#').unwrap_or(t);
    let full = match h.len() {
        3 | 4 => h.chars().flat_map(|c| [c, c]).collect::<String>(),
        _ => h.to_owned(),
    };
    match full.len() {
        6 => u32::from_str_radix(&full, 16).map(|v| v << 8 | 0xff).unwrap_or(0x000000ff),
        8 => u32::from_str_radix(&full, 16).unwrap_or(0x000000ff),
        _ => 0x000000ff,
    }
}

/// Inherited paint state while walking an asset.
#[derive(Clone)]
struct Paint {
    part: Option<u16>,
    layer: u16,
    stroke: bool,
    /// In user units. SVG's initial value is 1.
    stroke_width: f64,
    evenodd: bool,
    /// The id of the gradient the fill names.
    gradient: Option<String>,
}

impl Default for Paint {
    fn default() -> Self {
        Paint { part: None, layer: 0, stroke: false, stroke_width: 1.0, evenodd: false, gradient: None }
    }
}

struct Walk<'a, 'd, 'i> {
    set: &'a mut OrnamentSet,
    palette: &'a mut Palette,
    by_id: HashMap<&'d str, Node<'d, 'i>>,
    quant: f64,
    depth: u32,
    /// The asset's path in the catalogue, for warnings.
    file: &'a str,
    warnings: &'a mut Vec<String>,
    /// A clip or a mask is reported once per file.
    warned_clip: bool,
}

impl<'a, 'd, 'i> Walk<'a, 'd, 'i> {
    fn warn(&mut self, msg: String) {
        self.warnings.push(format!("{}: {msg}", self.file));
    }

    /// A clip or a mask is not applied: the outlines are drawn whole.
    fn warn_clip(&mut self, n: Node<'d, 'i>) {
        if !self.warned_clip && (n.attribute("clip-path").is_some() || n.attribute("mask").is_some()) {
            self.warned_clip = true;
            self.warn(format!("<{}> has a clip-path or a mask, which is ignored", n.tag_name().name()));
        }
    }

    /// Fold the paint attributes of `n` into `p`: its part, layer, stroke or fill colour,
    /// stroke width and fill rule. A child and a `<use>` target read them the same way.
    fn apply_attrs(&mut self, n: Node<'d, 'i>, p: &mut Paint) {
        self.warn_clip(n);
        let fill = n.attribute("fill");
        if let Some(v) = fill {
            p.gradient = url_id(v).map(str::to_owned);
        }
        if let Some(name) = n.attribute("data-part") {
            let stroke = n.attribute("stroke").filter(|v| *v != "none");
            // A shade names its colours in its gradient, and a label takes the page's ink.
            let own = |v: &str| (url_id(v).is_none() && v.trim() != "currentColor").then(|| css_rgba(v));
            let color = stroke.or(fill).and_then(own);
            p.stroke = stroke.is_some();
            let (part, clash) = self.palette.part_of(name, color, p.stroke);
            p.part = Some(part);
            if let Some(clash) = clash {
                self.warn(format!("part {clash}, the file's own colour is kept"));
            }
        }
        if let Some(v) = n.attribute("data-layer") {
            match v.trim().parse() {
                Ok(l) => p.layer = l,
                Err(_) => self.warn(format!("data-layer {v:?} is not a number, the inherited layer is kept")),
            }
        }
        if let Some(v) = n.attribute("stroke-width") {
            let t = v.trim();
            match t.strip_suffix("px").unwrap_or(t).trim().parse::<f64>() {
                Ok(w) => p.stroke_width = w,
                Err(_) => self.warn(format!("stroke-width {v:?} is not in user units, the inherited width is kept")),
            }
        }
        match n.attribute("fill-rule") {
            Some("evenodd") => p.evenodd = true,
            Some(_) => p.evenodd = false,
            None => {}
        }
    }

    fn walk(&mut self, n: Node<'d, 'i>, tf: Affine, paint: &Paint) -> Result<(), String> {
        if self.depth > 32 {
            return Err("nested <use> too deep".into());
        }
        for child in n.children().filter(|c| c.is_element()) {
            let tag = child.tag_name().name();
            // `<defs>`, `<symbol>`, `<clipPath>`, `<mask>`, `<pattern>` and `<marker>` draw
            // nothing where they stand. A `<use>` reaches their children through `by_id`.
            if matches!(
                tag,
                "metadata" | "title" | "desc" | "defs" | "symbol" | "clipPath" | "mask" | "pattern" | "marker"
            ) {
                continue;
            }
            let local = match child.attribute("transform") {
                Some(t) => tf.then(&Affine::parse(t)?),
                None => tf,
            };
            let mut p = paint.clone();
            self.apply_attrs(child, &mut p);
            match tag {
                "use" => {
                    let href = child
                        .attribute("href")
                        .or_else(|| child.attribute(("http://www.w3.org/1999/xlink", "href")))
                        .unwrap_or("");
                    let Some(target) = href.strip_prefix('#').and_then(|id| self.by_id.get(id).copied()) else {
                        self.warn(format!("<use href={href:?}> points to nothing, it is not drawn"));
                        continue;
                    };
                    // `x` and `y` move the instance: SVG appends `translate(x, y)` to the
                    // `<use>`'s own transform. `width` and `height` only size a `<symbol>`
                    // or an `<svg>`, which an asset does not reference.
                    let mut at = [0.0f64; 2];
                    for (k, name) in ["x", "y"].iter().enumerate() {
                        let Some(v) = child.attribute(*name) else { continue };
                        let t = v.trim();
                        match t.strip_suffix("px").unwrap_or(t).trim().parse::<f64>() {
                            Ok(n) => at[k] = n,
                            Err(_) => self.warn(format!("<use {name}={v:?}> is not in user units, it is taken as 0")),
                        }
                    }
                    if child.attribute("width").is_some() || child.attribute("height").is_some() {
                        self.warn(format!("<use href={href:?}> has a width or a height, which is ignored"));
                    }
                    let local = local.then(&Affine::translate(at[0], at[1]));
                    // An instance is the referenced element drawn again, so the element
                    // itself is walked, not only its children.
                    let inner = match target.attribute("transform") {
                        Some(t) => local.then(&Affine::parse(t)?),
                        None => local,
                    };
                    self.depth += 1;
                    self.walk_element(target, inner, &p)?;
                    self.depth -= 1;
                }
                _ => {
                    if !self.leaf(child, &local, &p)? {
                        self.walk(child, local, &p)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Walk `n` itself as if it were a child: its own `data-part`, paint and shape count.
    fn walk_element(&mut self, n: Node<'d, 'i>, tf: Affine, paint: &Paint) -> Result<(), String> {
        let mut p = paint.clone();
        self.apply_attrs(n, &mut p);
        if self.leaf(n, &tf, &p)? {
            return Ok(());
        }
        self.walk(n, tf, &p)
    }

    /// Draw `n` when it is an element that draws. A basic shape becomes path data and
    /// goes through the same parser as a `<path>`. An element the engine cannot draw is
    /// a warning. Returns false for a container, which the caller walks.
    fn leaf(&mut self, n: Node<'d, 'i>, tf: &Affine, p: &Paint) -> Result<bool, String> {
        let tag = n.tag_name().name();
        match tag {
            "path" => {
                if let Some(d) = n.attribute("d") {
                    self.emit_d(n, d, tf, p)?;
                }
            }
            "ellipse" | "circle" | "rect" | "polygon" | "polyline" => {
                if let Some(d) = shape_d(n) {
                    self.emit_d(n, &d, tf, p)?;
                }
            }
            "text" | "image" | "line" | "foreignObject" => self.warn(format!("<{tag}> is not drawn")),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Push the outline of `n`, drawn from the path data `d`. An outline with no
    /// `data-part` on itself or an ancestor has no colour to take, so it is left out with a
    /// warning.
    fn emit_d(&mut self, n: Node<'d, 'i>, d: &str, tf: &Affine, p: &Paint) -> Result<(), String> {
        let Some(part) = p.part else {
            let id = n.attribute("id").map(|id| format!(" id={id:?}")).unwrap_or_default();
            let line = n.document().text_pos_at(n.range().start).row;
            self.warn(format!("<{}{id}> on line {line} has no data-part, it is not drawn", n.tag_name().name()));
            return Ok(());
        };
        let cmds = parse_d(d, tf, self.quant)?;
        if cmds.is_empty() {
            return Ok(());
        }
        let mut paint = PathPaint { part, layer: p.layer, ..Default::default() };
        if p.evenodd {
            paint.flags |= OPF_EVENODD;
        }
        if p.stroke {
            paint.flags |= OPF_STROKE;
            // a stroke is drawn in the space the path is in, so the width travels
            // through the same transform
            paint.stroke_width = (p.stroke_width * stroke_scale(tf) * self.quant).round() as i32;
        } else if let Some(id) = &p.gradient {
            match self.by_id.get(id.as_str()).ok_or("it is not in the file".to_owned()).and_then(|g| gradient(*g, tf)) {
                Ok(g) => {
                    self.set.gradients.push(g);
                    paint.flags |= OPF_GRADIENT;
                    paint.gradient = (self.set.gradients.len() - 1) as u32;
                }
                Err(e) => {
                    self.warn(format!("gradient {id:?}: {e}, its outline is not drawn"));
                    return Ok(());
                }
            }
        }
        self.set.push_path(paint, &cmds);
        Ok(())
    }
}

/// The id a paint such as `url(#id)` names.
fn url_id(v: &str) -> Option<&str> {
    let inner = v.trim().strip_prefix("url(")?.strip_suffix(')')?;
    inner.trim().trim_matches(['"', '\'']).strip_prefix('#')
}

/// A `<linearGradient>` or `<radialGradient>` in user space, with `tf`, the transform of the
/// outline it paints, folded into its matrix.
fn gradient(n: Node, tf: &Affine) -> Result<Gradient, String> {
    if n.attribute("gradientUnits") != Some("userSpaceOnUse") {
        return Err("only gradientUnits=\"userSpaceOnUse\" is read".into());
    }
    if n.attribute("spreadMethod").is_some_and(|v| v != "pad") {
        return Err("only spreadMethod=\"pad\" is read".into());
    }
    let num = |a: &str| -> Result<f64, String> {
        let v = n.attribute(a).ok_or_else(|| format!("it has no {a}"))?;
        v.trim().parse().map_err(|_| format!("{a}={v:?} is not a number"))
    };
    let (kind, unit) = match n.tag_name().name() {
        "linearGradient" => {
            let (x1, y1, x2, y2) = (num("x1")?, num("y1")?, num("x2")?, num("y2")?);
            let (dx, dy) = (x2 - x1, y2 - y1);
            (GradientKind::Linear, Affine { a: dx, b: dy, c: -dy, d: dx, e: x1, f: y1 })
        }
        "radialGradient" => {
            let r = num("r")?;
            (GradientKind::Radial, Affine { a: r, b: 0.0, c: 0.0, d: r, e: num("cx")?, f: num("cy")? })
        }
        tag => return Err(format!("<{tag}> is no gradient")),
    };
    let own = n.attribute("gradientTransform").map(Affine::parse).transpose()?.unwrap_or(Affine::IDENTITY);
    let m = tf.then(&own).then(&unit);
    if (m.a * m.d - m.b * m.c).abs() < 1e-9 {
        return Err("it has no length".into());
    }
    let mut stops: Vec<GradientStop> = Vec::new();
    for s in n.children().filter(|c| c.tag_name().name() == "stop") {
        let share = |a: &str, default: f64| -> Result<f64, String> {
            let Some(v) = s.attribute(a) else { return Ok(default) };
            let t = v.trim();
            let (t, unit) = t.strip_suffix('%').map_or((t, 1.0), |t| (t, 0.01));
            t.parse::<f64>().map(|v| (v * unit).clamp(0.0, 1.0)).map_err(|_| format!("stop {a}={v:?} is not a number"))
        };
        let color = css_rgba(s.attribute("stop-color").unwrap_or("#000000"));
        let alpha = (share("stop-opacity", 1.0)? * (color & 0xff) as f64).round() as u32;
        // SVG moves a stop that stands before the one above it up to that one.
        let offset = (share("offset", 0.0)? as f32).max(stops.last().map_or(0.0, |s| s.offset));
        stops.push(GradientStop { offset, color: color & 0xffffff00 | alpha });
    }
    if stops.is_empty() {
        return Err("it has no stops".into());
    }
    Ok(Gradient { kind, matrix: [m.a, m.b, m.c, m.d, m.e, m.f].map(|v| v as f32), stops })
}

fn numbers(s: &str) -> Option<[f32; 4]> {
    let v: Vec<f32> = s
        .split(|c: char| c == ',' || c.is_ascii_whitespace())
        .filter(|t| !t.is_empty())
        .filter_map(|t| t.parse().ok())
        .collect();
    (v.len() == 4).then(|| [v[0], v[1], v[2], v[3]])
}

/// The path data of a basic shape, or `None` when it draws nothing (a zero or missing
/// size, no points). Arcs stay arcs here; `parse_d` turns them into cubics, as it does
/// for a `<path>`.
fn shape_d(n: Node) -> Option<String> {
    let num =
        |a: &str| n.attribute(a).and_then(|v| v.trim().strip_suffix("px").unwrap_or(v.trim()).parse::<f64>().ok());
    match n.tag_name().name() {
        "ellipse" | "circle" => {
            let (cx, cy) = (num("cx").unwrap_or(0.0), num("cy").unwrap_or(0.0));
            let (rx, ry) = match n.tag_name().name() {
                "circle" => (num("r")?, num("r")?),
                _ => (num("rx")?, num("ry")?),
            };
            if rx <= 0.0 || ry <= 0.0 {
                return None;
            }
            Some(format!("M{},{} a{rx},{ry} 0 1 0 {},0 a{rx},{ry} 0 1 0 {},0 Z", cx - rx, cy, 2.0 * rx, -2.0 * rx))
        }
        "rect" => {
            let (x, y) = (num("x").unwrap_or(0.0), num("y").unwrap_or(0.0));
            let (w, h) = (num("width")?, num("height")?);
            if w <= 0.0 || h <= 0.0 {
                return None;
            }
            // one corner radius given stands for both; each is at most half the side
            let (rx, ry) = match (num("rx"), num("ry")) {
                (None, None) => (0.0, 0.0),
                (Some(r), None) | (None, Some(r)) => (r, r),
                (Some(rx), Some(ry)) => (rx, ry),
            };
            let (rx, ry) = (rx.clamp(0.0, w / 2.0), ry.clamp(0.0, h / 2.0));
            if rx == 0.0 || ry == 0.0 {
                return Some(format!("M{x},{y} H{} V{} H{x} Z", x + w, y + h));
            }
            let arc = |ex: f64, ey: f64| format!("A{rx},{ry} 0 0 1 {ex},{ey}");
            Some(format!(
                "M{},{y} H{} {} V{} {} H{} {} V{} {} Z",
                x + rx,
                x + w - rx,
                arc(x + w, y + ry),
                y + h - ry,
                arc(x + w - rx, y + h),
                x + rx,
                arc(x, y + h - ry),
                y + ry,
                arc(x + rx, y),
            ))
        }
        // After a moveto, more coordinate pairs are linetos: the points are path data.
        tag @ ("polygon" | "polyline") => {
            let pts = n.attribute("points")?.trim();
            if pts.is_empty() {
                return None;
            }
            Some(format!("M{pts}{}", if tag == "polygon" { " Z" } else { "" }))
        }
        _ => None,
    }
}

fn stroke_scale(m: &Affine) -> f64 {
    (m.a * m.d - m.b * m.c).abs().sqrt()
}

fn parse_d(d: &str, tf: &Affine, quant: f64) -> Result<Vec<Cmd>, String> {
    let mut cmds = Vec::new();
    let q = |x: f64, y: f64| {
        let (px, py) = tf.apply(x, y);
        ((px * quant).round() as i32, (py * quant).round() as i32)
    };
    for seg in svgtypes::SimplifyingPathParser::from(d) {
        let seg = seg.map_err(|e| format!("path d: {e}"))?;
        use svgtypes::SimplePathSegment as S;
        cmds.push(match seg {
            S::MoveTo { x, y } => {
                let (x, y) = q(x, y);
                Cmd::MoveTo(x, y)
            }
            S::LineTo { x, y } => {
                let (x, y) = q(x, y);
                Cmd::LineTo(x, y)
            }
            S::Quadratic { x1, y1, x, y } => {
                let (x1, y1) = q(x1, y1);
                let (x, y) = q(x, y);
                Cmd::QuadTo(x1, y1, x, y)
            }
            S::CurveTo { x1, y1, x2, y2, x, y } => {
                let (x1, y1) = q(x1, y1);
                let (x2, y2) = q(x2, y2);
                let (x, y) = q(x, y);
                Cmd::CubicTo(x1, y1, x2, y2, x, y)
            }
            S::ClosePath => Cmd::Close,
        });
    }
    Ok(cmds)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A set, a palette and the warnings of the files read into them.
    #[derive(Default)]
    struct Read {
        set: OrnamentSet,
        palette: Palette,
        warnings: Vec<String>,
    }

    impl Read {
        /// Read `body`, the content of an SVG of 200 by 100 units.
        fn body(&mut self, body: &str) -> Result<Asset, String> {
            let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 100">{body}</svg>"##);
            parse_svg(&svg, "a.svg", ORNAMENT_QUANT, (1.0, 0.0), &mut self.set, &mut self.palette, &mut self.warnings)
        }
        fn of(body: &str) -> Read {
            let mut out = Read::default();
            out.body(body).unwrap();
            out
        }
        /// The box of a path, in asset units.
        fn bbox(&self, path: usize) -> [f32; 4] {
            let b = self.set.paths[path].bbox;
            [b.x0, b.y0, b.x1, b.y1].map(|v| v as f32 / ORNAMENT_QUANT as f32)
        }
        /// The colour a path is painted in.
        fn color(&self, path: usize) -> u32 {
            self.palette.parts[self.set.paths[path].part as usize].color
        }
    }

    const NO_WARNING: [&str; 0] = [];

    /// The pieces of a border are drawn in files of their own, and a name such as `c4` was
    /// given to one colour in one file and to another in the next. A border read by the names
    /// alone painted its blue ground pink.
    #[test]
    fn a_name_that_means_two_colours_in_two_files_keeps_both() {
        let part = |name: &str, color| Part { name: name.into(), color, stroke: false };
        let mut read = Read::default();
        read.palette.parts = vec![part("c4", 0x5ba0d0ff), part("c5", 0xe8b0c8ff)];
        read.body(r##"<path data-part="c4" fill="#5ba0d0" d="M0 0h9v9z"/>"##).unwrap();
        read.body(r##"<path data-part="c4" fill="#e8b0c8" d="M0 0h9v9z"/><path data-part="c4" fill="#E8B0C8" d="M0 0h8v8z"/>"##)
            .unwrap();
        assert_eq!([0, 1, 2].map(|i| read.color(i)), [0x5ba0d0ff, 0xe8b0c8ff, 0xe8b0c8ff]);
        assert_eq!(read.palette.parts.len(), 3, "the second file's colour is one new part");
        assert_eq!(read.palette.parts[2].name, "c4-e8b0c8");
        assert_eq!(read.warnings, ["a.svg: part c4 is #5ba0d0 in the palette, the file's own colour is kept"]);
        // a shade and a label have no colour of their own to compare
        read.body(r##"<path data-part="c4" fill="currentColor" d="M0 0h9v9z"/>"##).unwrap();
        assert_eq!((read.set.paths[3].part, read.warnings.len()), (0, 1));
    }

    #[test]
    fn a_label_has_one_ink_whatever_its_file_says() {
        let mut read = Read { palette: Palette { parts: vec![], single: Some(1) }, ..Read::default() };
        read.body(r##"<g data-part="ink" fill="#231f20"><path d="M0 0h9v9z"/></g>"##).unwrap();
        assert_eq!((read.set.paths[0].part, read.palette.parts.len()), (1, 0));
    }

    #[test]
    fn a_layer_is_read_and_inherited() {
        let read = Read::of(
            r##"<g data-part="c1" fill="#112233" data-layer="7"><path d="M0 0h9v9z"/><path data-layer="2" d="M0 0h9v9z"/>
<path data-layer="top" d="M0 0h9v9z"/></g><path data-part="c1" fill="#112233" d="M0 0h9v9z"/>"##,
        );
        assert_eq!(read.set.paths.iter().map(|p| p.layer).collect::<Vec<_>>(), [7, 2, 7, 0]);
        assert_eq!(read.warnings, [r#"a.svg: data-layer "top" is not a number, the inherited layer is kept"#]);
    }

    #[test]
    fn a_shade_keeps_its_gradient_under_every_transform() {
        let read = Read::of(
            r##"<defs>
<linearGradient id="l" gradientUnits="userSpaceOnUse" x1="10" y1="20" x2="30" y2="20">
<stop offset="0" stop-color="#ffffff"/><stop offset="50%" stop-color="#e363a1" stop-opacity="0.5"/><stop offset="0.2" stop-color="#000"/></linearGradient>
<radialGradient id="r" gradientUnits="userSpaceOnUse" cx="5" cy="6" r="4" gradientTransform="translate(100 0)"><stop offset="1" stop-color="#010203"/></radialGradient></defs>
<g id="petal"><path data-part="s1" fill="url(#l)" d="M10 10h20v20z"/></g>
<use href="#petal" transform="matrix(0 2 2 0 0 0)"/>
<path data-part="s1" fill="url('#r')" d="M0 0h9v9z"/>"##,
        );
        assert_eq!(read.warnings, NO_WARNING);
        let shades: Vec<&Gradient> = read.set.paths.iter().map(|p| &read.set.gradients[p.gradient as usize]).collect();
        assert!(read.set.paths.iter().all(|p| p.flags == OPF_GRADIENT));
        // from (0, 0) to (1, 0) is from (10, 20) to (30, 20)
        assert_eq!((shades[0].kind, shades[0].matrix), (GradientKind::Linear, [20.0, 0.0, 0.0, 20.0, 10.0, 20.0]));
        // turned over the diagonal and drawn twice the size
        assert_eq!(shades[1].matrix, [0.0, 40.0, 40.0, 0.0, 40.0, 20.0]);
        assert_eq!((shades[2].kind, shades[2].matrix), (GradientKind::Radial, [4.0, 0.0, 0.0, 4.0, 105.0, 6.0]));
        // a stop that stands before the one above it moves up to it
        let stops: Vec<(f32, u32)> = shades[0].stops.iter().map(|s| (s.offset, s.color)).collect();
        assert_eq!(stops, [(0.0, 0xffffffff), (0.5, 0xe363a180), (0.5, 0x000000ff)]);
    }

    #[test]
    fn a_gradient_the_engine_cannot_draw_is_a_warning() {
        let read = Read::of(
            r##"<linearGradient id="box" x1="0" y1="0" x2="1" y2="0"><stop offset="0"/></linearGradient>
<linearGradient id="back" gradientUnits="userSpaceOnUse" spreadMethod="reflect" x1="0" y1="0" x2="1" y2="0"><stop offset="0"/></linearGradient>
<linearGradient id="flat" gradientUnits="userSpaceOnUse" x1="3" y1="3" x2="3" y2="3"><stop offset="0"/></linearGradient>
<linearGradient id="bare" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="1" y2="0"/>
<g data-part="s1"><path fill="url(#box)" d="M0 0h9v9z"/><path fill="url(#back)" d="M0 0h9v9z"/><path fill="url(#flat)" d="M0 0h9v9z"/>
<path fill="url(#bare)" d="M0 0h9v9z"/><path fill="url(#gone)" d="M0 0h9v9z"/></g>"##,
        );
        assert_eq!((read.set.paths.len(), read.set.gradients.len()), (0, 0));
        let says = ["gradientUnits", "spreadMethod", "no length", "no stops", "not in the file"];
        assert_eq!(read.warnings.len(), says.len(), "{:?}", read.warnings);
        assert!(read.warnings.iter().zip(says).all(|(w, says)| w.contains(says)), "{:?}", read.warnings);
    }

    #[test]
    fn use_x_and_y_move_the_instance() {
        let read = Read::of(
            r##"<g id="half" data-part="c1" fill="#ffffff"><path d="M0 0h100v50H0z"/></g>
<use href="#half" x="100"/>
<use href="#half" transform="translate(0 10)" x="100" y="40" width="5"/>"##,
        );
        assert_eq!(read.bbox(0), [0.0, 0.0, 100.0, 50.0], "the original stays where it is");
        assert_eq!(read.bbox(1), [100.0, 0.0, 200.0, 50.0], "x moves the copy");
        // translate(x, y) goes after the `<use>`'s own transform
        assert_eq!(read.bbox(2), [100.0, 50.0, 200.0, 100.0]);
        assert_eq!(read.warnings.len(), 1, "{:?}", read.warnings);
        assert!(read.warnings[0].contains("width or a height"), "{:?}", read.warnings);
    }

    #[test]
    fn an_outline_with_no_part_is_a_warning() {
        let read = Read::of(
            "\n<g data-part=\"c1\" fill=\"#ffffff\"><path d=\"M0 0h200v100H0z\"/></g>\n<path id=\"stray\" d=\"M0 0h10v10H0z\"/>",
        );
        assert_eq!(read.set.paths.len(), 1, "the stray outline is not drawn");
        assert_eq!(read.warnings, [r#"a.svg: <path id="stray"> on line 3 has no data-part, it is not drawn"#]);
    }

    #[test]
    fn a_use_target_keeps_its_fill_rule() {
        let read = Read::of(
            r##"<g id="half" data-part="c1" fill="#ffffff" fill-rule="evenodd"><path d="M0 0h100v100H0z"/></g>
<use href="#half" transform="matrix(-1 0 0 1 200 0)"/>"##,
        );
        assert!(read.set.paths.iter().all(|p| p.flags == OPF_EVENODD));
        assert_eq!(read.bbox(1), [100.0, 0.0, 200.0, 100.0]);
    }

    #[test]
    fn content_in_defs_is_drawn_only_through_use() {
        let read = Read::of(
            r##"<defs><g id="half" data-part="c1" fill="#ffffff"><path d="M0 0h100v100H0z"/></g></defs>
<use href="#half"/><use href="#half" transform="matrix(-1 0 0 1 200 0)"/>"##,
        );
        assert_eq!(read.set.paths.len(), 2);
        assert_eq!([read.bbox(0)[0], read.bbox(1)[0]], [0.0, 100.0]);
        // and what a mask holds is never drawn
        let masked = Read::of(
            r##"<mask id="m"><rect data-part="c1" x="0" y="0" width="10" height="10" fill="#ffffff"/></mask>
<g data-part="c1" fill="#ffffff"><path d="M0 0h10v10H0z"/></g>"##,
        );
        assert_eq!(masked.set.paths.len(), 1);
    }

    #[test]
    fn a_basic_shape_becomes_an_outline() {
        let read = Read::of(
            r##"<g data-part="c1" fill="#ffffff"><ellipse cx="100" cy="50" rx="40" ry="20"/><circle cx="50" cy="50" r="10"/>
<rect x="10" y="20" width="30" height="40"/><rect x="0" y="0" width="100" height="50" rx="5"/>
<polygon points="0,0 10,0 10,10"/><polyline points="0 0 5 5"/><rect width="0" height="5"/></g>"##,
        );
        assert_eq!(read.warnings, NO_WARNING);
        assert_eq!(read.set.paths.len(), 6, "a shape with no size draws nothing");
        let boxes = [
            [60.0, 30.0, 140.0, 70.0],
            [40.0, 40.0, 60.0, 60.0],
            [10.0, 20.0, 40.0, 60.0],
            [0.0, 0.0, 100.0, 50.0],
            [0.0, 0.0, 10.0, 10.0],
            [0.0, 0.0, 5.0, 5.0],
        ];
        for (i, want) in boxes.into_iter().enumerate() {
            let got = read.bbox(i);
            assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() < 2e-3), "shape {i}: {got:?} {want:?}");
        }
        let corners: Vec<_> = read.set.path_cmds(2).unwrap().into_iter().filter(|c| *c != Cmd::Close).collect();
        use Cmd::*;
        assert_eq!(corners, [MoveTo(10000, 20000), LineTo(40000, 20000), LineTo(40000, 60000), LineTo(10000, 60000)]);
    }

    #[test]
    fn what_cannot_be_drawn_is_a_warning() {
        let read = Read::of(
            r##"<g data-part="c1" fill="#ffffff" clip-path="url(#c)"><path d="M0 0h10v10H0z"/>
<text>x</text><use href="#gone"/><path d="M0 0h5v5H0z" mask="url(#m)"/></g>"##,
        );
        assert_eq!(read.set.paths.len(), 2);
        let w = &read.warnings;
        assert!(w.iter().all(|w| w.starts_with("a.svg: ")), "{w:?}");
        assert!(w.iter().any(|w| w.contains("<text>")), "{w:?}");
        assert!(w.iter().any(|w| w.contains("\"#gone\"")), "{w:?}");
        assert_eq!(w.iter().filter(|w| w.contains("clip-path")).count(), 1, "once per file: {w:?}");
        assert_eq!(w.len(), 3, "{w:?}");
    }

    #[test]
    fn a_pen_line_has_the_width_its_transform_gives_it() {
        let read = Read::of(
            r##"<g data-part="line" stroke="#000000" fill="none"><path d="M0 0h10"/><path stroke-width="2px" d="M0 0h10"/>
<path stroke-width="2em" d="M0 0h10"/><path stroke-width="2" transform="scale(3)" d="M0 0h10"/></g>"##,
        );
        // no width is SVG's own 1, and a width in other units keeps the inherited one
        assert_eq!(read.set.paths.iter().map(|p| p.stroke_width).collect::<Vec<_>>(), [1000, 2000, 1000, 6000]);
        assert!(read.set.paths.iter().all(|p| p.flags == OPF_STROKE));
        assert!(read.palette.parts[0].stroke);
        assert_eq!(read.warnings.len(), 1, "{:?}", read.warnings);
        assert!(read.warnings[0].contains("2em"));
    }

    #[test]
    fn a_failed_read_leaves_nothing_behind() {
        let mut read = Read::of(r##"<path data-part="c1" fill="#ffffff" d="M0 0h10v10H0z"/>"##);
        let (set, parts) = (read.set.clone(), read.palette.parts.clone());
        // a good outline and a good shade, then path data that does not parse, all in new parts
        let e = read.body(
            r##"<linearGradient id="l" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="1" y2="0"><stop offset="0"/></linearGradient>
<g data-part="extra" fill="#123456"><path d="M0 0h10v10H0z"/></g><path data-part="s1" fill="url(#l)" d="M0 0h9v9z"/>
<path data-part="extra" d="M0 0 X"/>"##,
        );
        assert!(e.unwrap_err().contains("path d"));
        assert_eq!(read.set, set);
        assert_eq!(read.palette.parts, parts);
        // and so does a file with no box to stand in
        let e = parse_svg("<svg/>", "b.svg", 100, (1.0, 0.0), &mut read.set, &mut read.palette, &mut read.warnings);
        assert!(e.unwrap_err().contains("viewBox"));
    }

    #[test]
    fn colours() {
        assert_eq!(css_rgba("#fff"), 0xffffffff);
        assert_eq!(css_rgba("#00649b"), 0x00649bff);
        assert_eq!(css_rgba("#00649b80"), 0x00649b80);
        assert_eq!(css_rgba("none"), 0);
    }

    #[test]
    fn view_box_numbers() {
        assert_eq!(numbers("0 0 73.162 100"), Some([0.0, 0.0, 73.162, 100.0]));
        assert_eq!(numbers("0 0 100"), None);
        assert_eq!(numbers("0\r\n0 73.162,\r100"), Some([0.0, 0.0, 73.162, 100.0]));
        assert_eq!(numbers("0\x0c0 1 2"), Some([0.0, 0.0, 1.0, 2.0]));
    }
}
