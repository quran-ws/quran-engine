//! A loaded ornament set, and the outlines that are drawn from it.
//!
//! Every outline has a number that stays the same for as long as the set is loaded, on every
//! page and passage dressed from it. A host makes a native path of an outline once and keeps
//! it under that number, so turning a page costs no path building. An outline is in units of
//! its own; the draw that names it carries the transform into page units.
//!
//! Most outlines are the paths of the set. The layers of a page border and of a margin frame
//! are made here: equal layers of all the pieces are joined into one outline, and a pen line
//! that runs on from one piece into the next becomes one line, so no joint shows at any zoom.
//! They depend on how many repeats a border has and on how tall a mark is, so each set keeps the
//! ones it made last.
use crate::border::{self, Sides};
use crate::dress::Tf;
use crate::margin_frame;
use qvp_format::ornaments::*;
use qvp_format::{Cmd, IBox, OP_CLOSE, OP_CUBIC, OP_LINE, OP_MOVE, OP_QUAD};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};

/// How many borders a set keeps when no page wears them: the ones a reader comes back to
/// when they turn a page, rotate the screen or change the size.
const BORDERS_KEPT: usize = 8;
/// How many margin frames: one for each mark of a mushaf.
const MARGIN_FRAMES_KEPT: usize = 16;

/// One outline, ready for a canvas: path ops, and their points as x, y pairs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outline {
    /// [`OP_MOVE`], [`OP_LINE`], [`OP_QUAD`], [`OP_CUBIC`] and [`OP_CLOSE`].
    pub ops: Vec<u8>,
    pub pts: Vec<f32>,
}

/// One style of a set: the ornaments that were drawn to go together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrnamentStyle<'a> {
    pub style: &'a str,
    pub riwayah: &'a str,
    pub lineage: Lineage,
    /// The index of the style's ornament of each kind, or `None`.
    pub ayah_mark: Option<u32>,
    pub surah_header: Option<u32>,
    pub page_frame: Option<u32>,
    pub margin_frame: Option<u32>,
}

/// An ornament set loaded for drawing. Pages and passages that wear it share it.
#[derive(Debug, Default)]
pub struct Ornaments {
    set: OrnamentSet,
    /// The steps in one unit of the asset that draws each path.
    quants: Vec<u16>,
    /// The outline of every path, made the first time it is drawn.
    outlines: Vec<OnceLock<Outline>>,
    joined: Mutex<Cache>,
}

#[derive(Debug, Default)]
struct Cache {
    /// The number the next joined outline gets. A set and the sets made from it by [`Ornaments::with`]
    /// count in one place, so a number is one outline in all of them.
    next: Arc<AtomicU32>,
    /// Everything some page may still wear.
    made: Vec<Weak<Joined>>,
    /// The borders used last, the newest at the end, and the margin frames.
    borders: Vec<Arc<Joined>>,
    margin_frames: Vec<Arc<Joined>>,
}

impl Cache {
    /// Keep `joined` as the newest of its kind, and let go of the oldest.
    fn keep(&mut self, joined: &Arc<Joined>) {
        let (list, most) = match joined.shape {
            Shape::Border(_) => (&mut self.borders, BORDERS_KEPT),
            Shape::MarginFrame { .. } => (&mut self.margin_frames, MARGIN_FRAMES_KEPT),
        };
        list.retain(|j| !Arc::ptr_eq(j, joined));
        list.push(joined.clone());
        if list.len() > most {
            list.remove(0);
        }
    }
}

impl Ornaments {
    /// Prepare a set for drawing.
    pub fn new(set: OrnamentSet) -> Ornaments {
        let next = Arc::new(AtomicU32::new(set.paths.len() as u32));
        Ornaments::numbered(set, next)
    }

    /// Prepare a set whose joined outlines take their numbers from `next`.
    fn numbered(set: OrnamentSet, next: Arc<AtomicU32>) -> Ornaments {
        let n = set.paths.len();
        let mut quants = vec![ORNAMENT_QUANT; n];
        for o in &set.ornaments {
            for run in o.runs() {
                quants.get_mut(run.first as usize..run.range().end as usize).unwrap_or_default().fill(o.quant);
            }
        }
        let joined = Mutex::new(Cache { next, ..Cache::default() });
        Ornaments { set, quants, outlines: (0..n).map(|_| OnceLock::new()).collect(), joined }
    }

    /// Read an ornament file.
    pub fn load(bytes: &[u8]) -> Result<Ornaments, qvp_format::Error> {
        OrnamentSet::decode(bytes).map(Ornaments::new)
    }

    /// Add the ornaments of another file, after those of this one. No ornament or outline of this
    /// set changes its number. An ornament the set has already, of the same kind and style, is
    /// left as it is, so adding a file a second time changes nothing. When the bytes are no
    /// ornament file, the set stays as it was.
    ///
    /// A page that wears a set shares it, so a shared set cannot be changed in place:
    /// [`Ornaments::with`] makes the larger set beside it.
    pub fn add(&mut self, bytes: &[u8]) -> Result<(), qvp_format::Error> {
        if let Some(larger) = self.with(bytes)? {
            *self = larger;
        }
        Ok(())
    }

    /// This set with the ornaments of another file, as [`Ornaments::add`] puts them, or `None`
    /// when the file has nothing this set does not. This set is not changed, so the pages that
    /// wear it can be drawn on other threads meanwhile. An outline number of either set names the
    /// same outline for as long as either is loaded, so what a host keeps by number stays good.
    pub fn with(&self, bytes: &[u8]) -> Result<Option<Ornaments>, qvp_format::Error> {
        let mut other = OrnamentSet::decode(bytes)?;
        other.ornaments.retain(|o| !self.set.ornaments.iter().any(|h| h.kind == o.kind && h.style == o.style));
        if other.ornaments.is_empty() {
            return Ok(None);
        }
        let next = self.joined.lock().unwrap_or_else(|e| e.into_inner()).next.clone();
        let mut set = self.set.clone();
        // The new paths go past every number given out to a joined outline so far, and those
        // numbers stay theirs: the gap holds empty paths that nothing draws.
        let (len, added) = (set.paths.len() as u32, other.paths.len() as u32);
        let mut now = next.load(Ordering::Relaxed);
        let taken = loop {
            let taken = now.max(len);
            let after =
                taken.checked_add(added).ok_or(qvp_format::Error::Corrupt("ornament sets too large to join"))?;
            match next.compare_exchange(now, after, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => break taken,
                Err(seen) => now = seen,
            }
        };
        let empty = OrnamentPath {
            part: 0,
            layer: 0,
            flags: 0,
            stroke_width: 0,
            gradient: NO_GRADIENT,
            op_off: 0,
            op_len: 0,
            mirror: 0,
            bbox: IBox::default(),
        };
        set.paths.resize(taken as usize, empty);
        set.append(other)?;
        Ok(Some(Ornaments::numbered(set, next)))
    }

    /// The set's own data.
    pub fn set(&self) -> &OrnamentSet {
        &self.set
    }

    /// Every style of the set, in the set's order, with the ornament it has of each kind. A
    /// lettering is no part of a style.
    pub fn styles(&self) -> Vec<OrnamentStyle<'_>> {
        let mut out: Vec<OrnamentStyle> = Vec::new();
        for (i, o) in self.set.ornaments.iter().enumerate() {
            if matches!(o.kind, OrnamentKind::Lettering | OrnamentKind::OpeningFrame) {
                continue;
            }
            let k = out.iter().position(|s| s.style == o.style).unwrap_or_else(|| {
                out.push(OrnamentStyle {
                    style: &o.style,
                    riwayah: &o.riwayah,
                    lineage: o.lineage,
                    ayah_mark: None,
                    surah_header: None,
                    page_frame: None,
                    margin_frame: None,
                });
                out.len() - 1
            });
            let slot = match o.kind {
                OrnamentKind::AyahMark => &mut out[k].ayah_mark,
                OrnamentKind::SurahHeader => &mut out[k].surah_header,
                OrnamentKind::PageFrame => &mut out[k].page_frame,
                OrnamentKind::MarginFrame => &mut out[k].margin_frame,
                OrnamentKind::Lettering | OrnamentKind::OpeningFrame => continue,
            };
            *slot = Some(i as u32);
        }
        out
    }

    /// The outline of a path of the set. A flat path is in its asset's units. A path painted
    /// with a gradient is in the gradient's own space, where the gradient is the unit line or
    /// the unit circle.
    pub(crate) fn path_outline(&self, path: u32) -> Option<&Outline> {
        let slot = self.outlines.get(path as usize)?;
        Some(slot.get_or_init(|| self.flatten(path).unwrap_or_default()))
    }

    fn flatten(&self, path: u32) -> Option<Outline> {
        let p = self.set.paths.get(path as usize)?;
        let quant = *self.quants.get(path as usize)? as f32;
        let tf = Tf::scale(1.0 / quant, 1.0 / quant);
        let tf = match self.set.gradients.get(p.gradient as usize) {
            Some(g) => Tf::from(g.matrix).inverse()?.then(&tf),
            None => tf,
        };
        let mut out = Outline::default();
        Contour::all(&self.set.path_cmds(path as usize).ok()?, &tf).iter().for_each(|c| out.add(c));
        Some(out)
    }

    /// The border of page frame `index` with these sides.
    pub(crate) fn border(&self, index: u32, fit: &border::Fit) -> Option<Arc<Joined>> {
        let b = self.set.ornaments.get(index as usize)?.border()?;
        Some(self.joined(index, Shape::Border(fit.sides.clone()), || fit.pieces(b)))
    }

    /// The margin frame `index` around a mark.
    pub(crate) fn margin_frame(&self, index: u32, fit: &margin_frame::Fit) -> Option<Arc<Joined>> {
        let f = self.set.ornaments.get(index as usize)?.margin_frame()?;
        let plate = fit.is_plate.then(|| f.plate_frame()).flatten();
        let f = plate.as_ref().unwrap_or(f);
        let shape = Shape::MarginFrame {
            is_plate: fit.is_plate,
            length: fit.length,
            has_two_caps: fit.has_two_caps,
            is_round: fit.round.is_some(),
            is_box: fit.is_box,
            hand: fit.hand,
        };
        Some(self.joined(index, shape, || fit.pieces(f)))
    }

    /// The pieces of ornament `index` joined. The same shape is the same answer, with the same
    /// outline numbers, for as long as some page wears it or it is one of the last few.
    fn joined(&self, index: u32, shape: Shape, pieces: impl FnOnce() -> Vec<(Outlines, Tf)>) -> Arc<Joined> {
        // A panic while the lock is held leaves nothing half done that matters: the lists are
        // only a cache.
        let mut cache = self.joined.lock().unwrap_or_else(|e| e.into_inner());
        cache.made.retain(|w| w.strong_count() > 0);
        let known = cache.made.iter().filter_map(Weak::upgrade).find(|j| j.index == index && j.shape == shape);
        let joined = known.unwrap_or_else(|| {
            let mut j = Joined::new(&self.set, index, shape, pieces(), 0);
            j.first = cache.next.fetch_add(j.layers.len() as u32, Ordering::Relaxed);
            let j = Arc::new(j);
            cache.made.push(Arc::downgrade(&j));
            j
        });
        cache.keep(&joined);
        joined
    }

    /// The outline `number`, from the set's own paths or from what a page wears.
    pub(crate) fn outline<'a>(&'a self, worn: &'a [Arc<Joined>], number: u32) -> Option<&'a Outline> {
        match (number as usize) < self.outlines.len() {
            true => self.path_outline(number),
            false => worn.iter().find_map(|j| j.outline(&self.set, number)),
        }
    }
}

impl From<OrnamentSet> for Ornaments {
    fn from(set: OrnamentSet) -> Ornaments {
        Ornaments::new(set)
    }
}

/// What the outlines of a joined ornament depend on. The size it is drawn at is no part of it.
#[derive(Clone, Debug, PartialEq)]
enum Shape {
    Border(Sides),
    MarginFrame { length: f32, has_two_caps: bool, is_round: bool, is_box: bool, is_plate: bool, hand: Option<u8> },
}

/// One layer of a joined ornament: what all its pieces draw at one height of the stack in one
/// colour. A layer of shades has no outline of its own: each shade has its gradient, so its
/// paths are drawn one by one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct JoinedLayer {
    pub layer: u16,
    pub part: u16,
    pub flags: u8,
    /// In quantised units.
    pub stroke_width: i32,
}

impl JoinedLayer {
    fn of(p: &OrnamentPath) -> JoinedLayer {
        JoinedLayer { layer: p.layer, part: p.part, flags: p.flags, stroke_width: p.stroke_width }
    }
    /// True when a path of the set belongs to this layer.
    pub fn holds(&self, p: &OrnamentPath) -> bool {
        *self == JoinedLayer::of(p)
    }
    pub fn is_shade(&self) -> bool {
        self.flags & OPF_GRADIENT != 0
    }
}

/// A border or a margin frame put together from its pieces, in one shape.
#[derive(Debug)]
pub(crate) struct Joined {
    /// The ornament of the set it is.
    index: u32,
    shape: Shape,
    quant: f32,
    /// Every piece and where it goes, in units of the design.
    pub pieces: Vec<(Outlines, Tf)>,
    /// The number of the first layer's outline. The others follow.
    pub first: u32,
    /// From the bottom of the stack up. The flat shapes of a part lie under its shades.
    pub layers: Vec<JoinedLayer>,
    outlines: Vec<OnceLock<Outline>>,
}

impl Joined {
    fn new(set: &OrnamentSet, index: u32, shape: Shape, pieces: Vec<(Outlines, Tf)>, first: u32) -> Joined {
        let mut layers: Vec<JoinedLayer> = Vec::new();
        let mut seen: Vec<Outlines> = Vec::new();
        for (piece, _) in &pieces {
            if seen.contains(piece) {
                continue;
            }
            seen.push(*piece);
            for layer in piece.range().filter_map(|i| set.paths.get(i as usize)).map(JoinedLayer::of) {
                if !layers.contains(&layer) {
                    let height = |l: &JoinedLayer| (l.layer, l.part, l.is_shade());
                    layers.insert(layers.partition_point(|l| height(l) <= height(&layer)), layer);
                }
            }
        }
        Joined {
            index,
            shape,
            quant: set.ornaments[index as usize].quant as f32,
            pieces,
            first,
            outlines: layers.iter().map(|_| OnceLock::new()).collect(),
            layers,
        }
    }

    fn outline(&self, set: &OrnamentSet, number: u32) -> Option<&Outline> {
        let i = number.checked_sub(self.first)? as usize;
        let layer = self.layers.get(i).filter(|l| !l.is_shade())?;
        Some(self.outlines.get(i)?.get_or_init(|| self.join(set, layer)))
    }

    /// Every path of one layer, from every piece, as one outline.
    fn join(&self, set: &OrnamentSet, layer: &JoinedLayer) -> Outline {
        let mut contours = Vec::new();
        let unit = Tf::scale(1.0 / self.quant, 1.0 / self.quant);
        let is_pen = layer.flags & OPF_STROKE != 0;
        for (piece, tf) in &self.pieces {
            let tf = tf.then(&unit);
            for i in piece.range() {
                if set.paths.get(i as usize).is_none_or(|p| !layer.holds(p)) {
                    continue;
                }
                let Ok(cmds) = set.path_cmds(i as usize) else { continue };
                let drawn = Contour::all(&cmds, &tf);
                // The outline is filled by the nonzero rule, and the shapes of two pieces
                // overlap where they meet. A mirror image runs the other way round and would
                // cut a hole there, so it is turned back.
                match !is_pen && tf.a * tf.d - tf.b * tf.c < 0.0 {
                    true => contours.extend(drawn.iter().map(Contour::turned)),
                    false => contours.extend(drawn),
                }
            }
        }
        if is_pen {
            contours = welded(&contours);
        }
        let mut out = Outline::default();
        contours.iter().for_each(|c| out.add(c));
        out
    }
}

impl Outline {
    fn add(&mut self, c: &Contour) {
        self.ops.push(OP_MOVE);
        self.pts.extend(c.start);
        for s in &c.segments {
            self.ops.push(s.op);
            self.pts.extend(s.points().as_flattened());
        }
        if c.is_closed {
            self.ops.push(OP_CLOSE);
        }
    }

    /// The left and right ends of what this outline fills: the exact extremes of its lines
    /// and curves, not of their control points. `None` when it draws nothing.
    pub(crate) fn extent_x(&self) -> Option<(f32, f32)> {
        let xs: Vec<f32> = self.pts.iter().step_by(2).copied().collect();
        let (lo, hi) = extent(&self.ops, &xs);
        (lo <= hi).then_some((lo, hi))
    }

    /// The top and bottom ends of what this outline fills, measured the same way.
    pub(crate) fn extent_y(&self) -> Option<(f32, f32)> {
        let ys: Vec<f32> = self.pts.iter().skip(1).step_by(2).copied().collect();
        let (lo, hi) = extent(&self.ops, &ys);
        (lo <= hi).then_some((lo, hi))
    }
}

/// A line or a curve of a contour, from where the one before it ends.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Segment {
    op: u8,
    /// How many of `p` it has. The last of them is where it ends.
    n: usize,
    p: [[f32; 2]; 3],
}

impl Segment {
    fn points(&self) -> &[[f32; 2]] {
        &self.p[..self.n]
    }
    fn end(&self) -> [f32; 2] {
        self.p[self.n - 1]
    }
}

/// One loop of an outline, or one line of the pen.
#[derive(Clone, Debug, Default, PartialEq)]
struct Contour {
    start: [f32; 2],
    segments: Vec<Segment>,
    is_closed: bool,
}

impl Contour {
    /// The contours of a path drawn through `tf`.
    fn all(cmds: &[Cmd], tf: &Tf) -> Vec<Contour> {
        let mut out: Vec<Contour> = Vec::new();
        let at = |x: i32, y: i32| <[f32; 2]>::from(tf.apply(x as f32, y as f32));
        for c in cmds {
            let (op, n, p) = match *c {
                Cmd::MoveTo(x, y) => {
                    out.push(Contour { start: at(x, y), ..Contour::default() });
                    continue;
                }
                Cmd::Close => {
                    if let Some(c) = out.last_mut() {
                        c.is_closed = true;
                    }
                    continue;
                }
                Cmd::LineTo(x, y) => (OP_LINE, 1, [at(x, y), [0.0; 2], [0.0; 2]]),
                Cmd::QuadTo(x1, y1, x, y) => (OP_QUAD, 2, [at(x1, y1), at(x, y), [0.0; 2]]),
                Cmd::CubicTo(x1, y1, x2, y2, x, y) => (OP_CUBIC, 3, [at(x1, y1), at(x2, y2), at(x, y)]),
            };
            // a path can draw on from the start of the loop it closed last
            if let Some(start) = out.last().filter(|c| c.is_closed).map(|c| c.start) {
                out.push(Contour { start, ..Contour::default() });
            }
            if let Some(c) = out.last_mut() {
                c.segments.push(Segment { op, n, p });
            }
        }
        out.retain(|c| !c.segments.is_empty());
        out
    }

    /// The same contour from its last point back to its start.
    fn turned(&self) -> Contour {
        let from = |i: usize| if i == 0 { self.start } else { self.segments[i - 1].end() };
        let turn = |(i, s): (usize, &Segment)| {
            let mut p = s.p;
            p[..s.n - 1].reverse();
            // the point this segment starts from is where it now ends
            p[s.n - 1] = from(i);
            Segment { p, ..*s }
        };
        Contour {
            start: from(self.segments.len()),
            segments: self.segments.iter().enumerate().rev().map(turn).collect(),
            is_closed: self.is_closed,
        }
    }

    /// The point where this line ends, and the direction the pen has there.
    fn tip(&self) -> Option<Tip> {
        let last = self.segments.last().filter(|_| !self.is_closed)?;
        let from = if let [.., before, _] = self.segments[..] { before.end() } else { self.start };
        let at = last.end();
        // a control point can lie on the end itself, so the direction is from the first that does not
        let before = last.points().iter().rev().skip(1).copied().chain([from]);
        before.map(|p| [at[0] - p[0], at[1] - p[1]]).find_map(|[x, y]| {
            let length = x.hypot(y);
            (length > 1e-3).then_some(Tip { at, heading: [x / length, y / length] })
        })
    }

    /// Draw on along `next`, which starts where this line ends.
    fn run_on(&mut self, next: &Contour, heading: [f32; 2]) {
        let mut segments = next.segments.iter().copied().peekable();
        // two straight lines in one direction are one line
        if let (Some(last), Some(first)) = (self.segments.last_mut(), segments.peek()) {
            let [x, y] = [first.p[0][0] - next.start[0], first.p[0][1] - next.start[1]];
            let is_straight =
                x * heading[0] + y * heading[1] > 0.0 && (x * heading[1] - y * heading[0]).abs() < 1e-4 * x.hypot(y);
            if last.op == OP_LINE && first.op == OP_LINE && is_straight {
                *last = *first;
                segments.next();
            }
        }
        self.segments.extend(segments);
    }
}

/// The end of a pen line.
#[derive(Clone, Copy, Debug)]
struct Tip {
    at: [f32; 2],
    /// The way the pen would go on, a unit vector.
    heading: [f32; 2],
}

/// How far apart two pen lines may end and still be one line, in units of the design: a small
/// part of the thinnest pen.
const WELD: f32 = 0.1;

/// The pen lines, with the ones that meet at their ends made one. A pen line has round ends.
/// Two ends that lie over each other at a joint would paint the edges of the line twice, and a
/// line about as thin as a pixel then has a dark spot there.
fn welded(lines: &[Contour]) -> Vec<Contour> {
    // the end `2i` is where line `i` starts, and `2i + 1` where it ends
    let tips: Vec<Option<Tip>> = lines.iter().flat_map(|c| [c.turned().tip(), c.tip()]).collect();
    let cell = |at: [f32; 2]| at.map(|v| (v / WELD).floor() as i32);
    let mut near: HashMap<[i32; 2], Vec<usize>> = HashMap::new();
    for (i, tip) in tips.iter().enumerate() {
        if let Some(t) = tip {
            near.entry(cell(t.at)).or_default().push(i);
        }
    }
    let mut mates: Vec<Option<usize>> = vec![None; tips.len()];
    // first the lines that run on, then the corners: two lines that end where no third one does
    for corners in [false, true] {
        for (i, tip) in tips.iter().enumerate() {
            let Some(a) = tip.filter(|_| mates[i].is_none()) else { continue };
            let [x, y] = cell(a.at);
            let around = (x - 1..=x + 1).flat_map(|x| (y - 1..=y + 1).map(move |y| [x, y]));
            let mut met = around.filter_map(|c| near.get(&c)).flatten().filter_map(|&j| {
                let b = tips[j].filter(|_| j != i)?;
                let apart = (a.at[0] - b.at[0]).hypot(a.at[1] - b.at[1]);
                // the two pens point at each other, to within 15 degrees
                let runs_on = a.heading[0] * b.heading[0] + a.heading[1] * b.heading[1] < -0.966;
                (apart < WELD).then_some((j, apart, runs_on))
            });
            let mate = match corners {
                false => met.filter(|m| m.2 && mates[m.0].is_none()).min_by(|m, n| m.1.total_cmp(&n.1)),
                true => met.next().filter(|m| m.0 / 2 != i / 2 && mates[m.0].is_none() && met.next().is_none()),
            };
            if let Some((j, ..)) = mate {
                (mates[i], mates[j]) = (Some(j), Some(i));
            }
        }
    }
    // the line an end belongs to, drawn from that end
    let from = |end: usize| match end & 1 {
        0 => lines[end / 2].clone(),
        _ => lines[end / 2].turned(),
    };
    let (mut out, mut done) = (Vec::new(), vec![false; lines.len()]);
    // the chains with a free end first: what is left after them runs in rings
    for rings in [false, true] {
        for i in 0..lines.len() {
            let first = match (mates[2 * i], mates[2 * i + 1]) {
                _ if done[i] => continue,
                (None, _) => 2 * i,
                (_, None) => 2 * i + 1,
                _ if rings => 2 * i,
                _ => continue,
            };
            let mut line = from(first);
            done[i] = true;
            let mut last = first ^ 1;
            while let Some(next) = mates[last] {
                if std::mem::replace(&mut done[next / 2], true) {
                    line.is_closed = true;
                    break;
                }
                let heading = tips[last].map_or([0.0; 2], |t| t.heading);
                line.run_on(&from(next), heading);
                last = next ^ 1;
            }
            out.push(line);
        }
    }
    out
}

/// The least and the most of one coordinate over a path: `v` holds that coordinate of every
/// point.
fn extent(ops: &[u8], v: &[f32]) -> (f32, f32) {
    let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
    let mut add = |x: f32| {
        lo = lo.min(x);
        hi = hi.max(x);
    };
    // the extremes of a curve over 0 < t < 1, where its derivative is zero
    let quad = |p0: f32, p1: f32, p2: f32, add: &mut dyn FnMut(f32)| {
        let den = p0 - 2.0 * p1 + p2;
        if den.abs() > f32::EPSILON {
            let t = (p0 - p1) / den;
            if t > 0.0 && t < 1.0 {
                let u = 1.0 - t;
                add(u * u * p0 + 2.0 * u * t * p1 + t * t * p2);
            }
        }
    };
    let cubic = |p0: f32, p1: f32, p2: f32, p3: f32, add: &mut dyn FnMut(f32)| {
        // the derivative is a t² + b t + c
        let (a, b, c) = (-p0 + 3.0 * p1 - 3.0 * p2 + p3, 2.0 * (p0 - 2.0 * p1 + p2), p1 - p0);
        let mut at = |t: f32| {
            if t > 0.0 && t < 1.0 {
                let u = 1.0 - t;
                add(u * u * u * p0 + 3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t * p3);
            }
        };
        if a.abs() <= f32::EPSILON {
            if b.abs() > f32::EPSILON {
                at(-c / b);
            }
        } else {
            let disc = b * b - 4.0 * a * c;
            if disc >= 0.0 {
                let s = disc.sqrt();
                at((-b + s) / (2.0 * a));
                at((-b - s) / (2.0 * a));
            }
        }
    };
    let (mut i, mut at) = (0usize, 0.0f32);
    for &op in ops {
        let n = match op {
            OP_MOVE | OP_LINE => 1,
            OP_QUAD => 2,
            OP_CUBIC => 3,
            _ => 0,
        };
        let Some(p) = v.get(i..i + n) else { break };
        match *p {
            [x1] => add(x1),
            [x1, x2] => {
                quad(at, x1, x2, &mut add);
                add(x2);
            }
            [x1, x2, x3] => {
                cubic(at, x1, x2, x3, &mut add);
                add(x3);
            }
            _ => {}
        }
        if let Some(&last) = p.last() {
            at = last;
        }
        i += n;
    }
    (lo, hi)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::border::{Fit, Link};
    use qvp_format::testing::{ornament_set, MARGIN_FRAME};

    fn area(o: &Outline) -> f32 {
        // the signed area of the polygons through the end points: enough for straight loops
        let (mut sum, mut loop_) = (0.0, Vec::<(f32, f32)>::new());
        let mut i = 0;
        let close = |l: &mut Vec<(f32, f32)>| -> f32 {
            let s =
                (0..l.len()).map(|k| l[k].0 * l[(k + 1) % l.len()].1 - l[(k + 1) % l.len()].0 * l[k].1).sum::<f32>();
            l.clear();
            s / 2.0
        };
        for &op in &o.ops {
            let n = [1, 1, 2, 3, 0][op as usize];
            if op == OP_MOVE {
                sum += close(&mut loop_);
            }
            if n > 0 {
                loop_.push((o.pts[i + 2 * n - 2], o.pts[i + 2 * n - 1]));
            }
            i += 2 * n;
        }
        sum + close(&mut loop_)
    }

    fn paint(part: u16, layer: u16, flags: u8) -> PathPaint {
        PathPaint {
            part,
            layer,
            flags,
            stroke_width: if flags & OPF_STROKE != 0 { 150 } else { 0 },
            gradient: NO_GRADIENT,
        }
    }

    /// A page frame of three square pieces that overlap where they meet, and a pen line.
    fn framed() -> OrnamentSet {
        let mut set = OrnamentSet::default();
        let square = |set: &mut OrnamentSet, p: PathPaint, x1: i32, y1: i32| {
            set.push_path(
                p,
                &[Cmd::MoveTo(-10, 0), Cmd::LineTo(x1, 0), Cmd::LineTo(x1, y1), Cmd::LineTo(-10, y1), Cmd::Close],
            )
        };
        let corner = Outlines { first: square(&mut set, paint(0, 1, 0), 1010, 1010), count: 1 };
        let joint = Outlines { first: square(&mut set, paint(0, 1, 0), 10, 500), count: 1 };
        let first = square(&mut set, paint(0, 1, 0), 2010, 500);
        set.push_path(paint(1, 2, OPF_STROKE), &[Cmd::MoveTo(0, 250), Cmd::LineTo(2000, 250)]);
        let edge = Outlines { first, count: 2 };
        let border =
            Border { axis: 10.0, repeat: 20.0, inset: 5.0, width: 60.0, corner, joint, edge, ..Border::default() };
        let part = |name: &str, stroke| Part { name: name.into(), color: 0x112233ff, stroke };
        set.ornaments.push(Ornament {
            ring_scale: 0.0,
            opening_inks: vec![],
            kind: OrnamentKind::PageFrame,
            style: "test".into(),
            lineage: Lineage::Scan,
            quant: 100,
            riwayah: String::new(),
            license: License::default(),
            parts: vec![part("c1", false), part("line", true)],
            asset: Asset::default(),
            extra: Extra::Border(Box::new(border)),
        });
        set
    }
    fn fit(across: usize, down: usize) -> Fit {
        let side = |n: usize| vec![Link::Edge; n];
        let sides = Sides { top: side(across), bottom: side(across), upright: side(down) };
        Fit { sides, unit: 1.0, width: 20.0 + 20.0 * across as f32, height: 20.0 + 20.0 * down as f32, tall: 1.0 }
    }

    #[test]
    fn a_layer_of_all_the_pieces_is_one_outline_with_no_holes() {
        let set = Ornaments::new(framed());
        let worn = [set.border(0, &fit(2, 3)).unwrap()];
        let b = &worn[0];
        assert_eq!(b.layers.len(), 2, "one fill and one pen line");
        let fill = set.outline(&worn, b.first).unwrap();
        // 4 corners, 2 edges and a joint in each row, 3 edges and 2 joints in each upright side
        assert_eq!(fill.ops.iter().filter(|&&o| o == OP_MOVE).count(), 4 + 2 * (2 + 1) + 2 * (3 + 2));
        // every loop runs the same way round, so where two overlap the shape stays filled
        let mut one = Outline::default();
        let mut i = 0;
        for &op in &fill.ops {
            let n = [1, 1, 2, 3, 0][op as usize];
            one.ops.push(op);
            one.pts.extend_from_slice(&fill.pts[i..i + 2 * n]);
            i += 2 * n;
            if op == OP_CLOSE {
                assert!(area(&one) > 0.0, "{one:?}");
                one = Outline::default();
            }
        }
        // the pen lines of the edges of a side run on into each other, and each side has one line
        let pen = set.outline(&worn, b.first + 1).unwrap();
        assert_eq!(pen.ops, [OP_MOVE, OP_LINE].repeat(4));
        assert_eq!(set.outline(&worn, b.first + 2), None);
        assert_eq!(set.outline(&[], b.first), None);
    }

    #[test]
    fn a_margin_frame_is_one_outline_for_each_layer() {
        let set = Ornaments::new(ornament_set());
        for (has_two_caps, length) in [(false, 100.0), (true, 104.0)] {
            let fit = margin_frame::Fit {
                unit: 1.0,
                length,
                has_two_caps,
                round: None,
                is_box: false,
                is_plate: false,
                hand: None,
            };
            let worn = [set.margin_frame(MARGIN_FRAME, &fit).unwrap()];
            let layers = &worn[0].layers;
            // the solid shape under the roof, the ground, the shade and the pen line
            assert_eq!(layers.iter().map(|l| l.layer).collect::<Vec<_>>(), [0, 1, 3, 4]);
            let of = |layer: u16| {
                let i = layers.iter().position(|l| l.layer == layer).unwrap() as u32;
                set.outline(&worn, worn[0].first + i)
            };
            let ground = of(1).unwrap();
            assert_eq!((ground.extent_x(), ground.extent_y()), (Some((-17.0, 17.0)), Some((0.0, length))));
            // the pen line of the eaves runs down one wall, along the sill or the lower eaves, and
            // up the other
            let pen = of(4).unwrap();
            assert_eq!(pen.ops.iter().filter(|&&o| o == OP_MOVE).count(), 1);
            assert!(pen.ops.contains(&OP_CLOSE), "{:?}", pen.ops);
            assert!(of(3).is_none(), "a shade is drawn piece by piece");
        }
    }

    #[test]
    fn the_same_sides_keep_their_numbers() {
        let set = Ornaments::new(framed());
        let a = set.border(0, &fit(2, 3)).unwrap();
        let again = set.border(0, &Fit { unit: 7.0, ..fit(2, 3) }).unwrap();
        assert!(Arc::ptr_eq(&a, &again), "the size is no part of an outline");
        let other = set.border(0, &fit(2, 4)).unwrap();
        assert_eq!(other.first, a.first + a.layers.len() as u32);
        // borders nobody wears are forgotten in turn, and one that is worn is not
        for n in 5..40 {
            set.border(0, &fit(2, n)).unwrap();
        }
        assert!(Arc::ptr_eq(&a, &set.border(0, &fit(2, 3)).unwrap()));
        assert_eq!(set.joined.lock().unwrap().borders.len(), BORDERS_KEPT);
        assert_eq!(Arc::strong_count(&other), 1, "only this test still holds it");
    }

    #[test]
    fn a_margin_frame_keeps_its_numbers_whatever_borders_come_and_go() {
        let mut both = ornament_set();
        both.ornaments.swap(0, MARGIN_FRAME as usize);
        let page_frame = both.ornaments.iter().position(|o| o.kind == OrnamentKind::PageFrame).unwrap() as u32;
        let set = Ornaments::new(both);
        let of = |length: f32| {
            set.margin_frame(
                0,
                &margin_frame::Fit {
                    unit: 2.0,
                    length,
                    has_two_caps: false,
                    round: None,
                    is_box: false,
                    is_plate: false,
                    hand: None,
                },
            )
            .unwrap()
        };
        let first = of(100.0).first;
        for n in 2..40 {
            set.border(page_frame, &fit(2, n)).unwrap();
        }
        assert_eq!(of(100.0).first, first);
        // and it is let go in its turn
        for n in 1..=MARGIN_FRAMES_KEPT {
            of(100.0 + n as f32);
        }
        assert_ne!(of(100.0).first, first);
        assert_eq!(set.joined.lock().unwrap().margin_frames.len(), MARGIN_FRAMES_KEPT);
    }

    /// A file with the ornaments of `set` that `keep` takes.
    fn file(set: &OrnamentSet, keep: impl Fn(&Ornament) -> bool) -> Vec<u8> {
        let mut part = set.clone();
        part.ornaments.retain(|o| keep(o));
        part.encode()
    }

    #[test]
    fn a_set_grows_while_it_is_worn_and_keeps_every_number() {
        let whole = framed();
        let mut set = Ornaments::load(&file(&whole, |o| o.kind == OrnamentKind::PageFrame)).unwrap();
        let worn = [set.border(0, &fit(2, 3)).unwrap()];
        let numbers: Vec<u32> = (0..worn[0].layers.len() as u32).map(|i| worn[0].first + i).collect();
        let before: Vec<Outline> = numbers.iter().map(|&n| set.outline(&worn, n).unwrap().clone()).collect();
        let mut more = ornament_set();
        more.ornaments.retain(|o| o.kind == OrnamentKind::SurahHeader);
        let larger = set.with(&more.encode()).unwrap().unwrap();
        // the set a page wears is as it was
        assert_eq!(set.set().ornaments.len(), 1);
        assert_eq!(numbers.iter().map(|&n| set.outline(&worn, n).unwrap().clone()).collect::<Vec<_>>(), before);
        // the new paths stand past the numbers given out, and both sets count on in one place
        assert_eq!(larger.set().ornaments.len(), 2);
        let added = larger.set().ornaments[1].runs()[0].first;
        assert!(added > *numbers.last().unwrap(), "{added}");
        assert!(larger.path_outline(added).is_some_and(|o| !o.ops.is_empty()));
        let old = set.border(0, &fit(2, 4)).unwrap();
        let new = larger.border(0, &fit(2, 5)).unwrap();
        assert!(old.first as usize >= larger.outlines.len(), "no path of the larger set has its number");
        assert!(new.first >= old.first + old.layers.len() as u32, "no two outlines have one number");
        set.add(&more.encode()).unwrap();
        assert_eq!(set.set().ornaments.len(), 2);
    }

    #[test]
    fn a_file_added_twice_or_a_broken_one_leaves_the_set_as_it_was() {
        let whole = ornament_set();
        let marks = file(&whole, |o| o.kind == OrnamentKind::AyahMark);
        let bands = file(&whole, |o| o.kind == OrnamentKind::SurahHeader);
        let mut set = Ornaments::load(&marks).unwrap();
        set.add(&bands).unwrap();
        let grown = set.set().clone();
        set.add(&bands).unwrap();
        set.add(&marks).unwrap();
        assert!(set.with(&bands).unwrap().is_none());
        assert_eq!(*set.set(), grown);
        for broken in [&b"not an ornament file"[..], &bands[..bands.len() - 3], &[]] {
            assert!(set.add(broken).is_err());
            assert_eq!(*set.set(), grown);
        }
    }

    #[test]
    fn files_added_in_another_order_give_the_same_outlines() {
        let whole = ornament_set();
        let kinds = [OrnamentKind::AyahMark, OrnamentKind::SurahHeader, OrnamentKind::PageFrame];
        let files: Vec<Vec<u8>> = kinds.iter().map(|&k| file(&whole, |o| o.kind == k)).collect();
        let joined = |order: [usize; 3]| {
            let mut set = Ornaments::load(&files[order[0]]).unwrap();
            set.add(&files[order[1]]).unwrap();
            set.add(&files[order[2]]).unwrap();
            let mut out: Vec<(String, Vec<Outline>)> = set
                .set()
                .ornaments
                .iter()
                .map(|o| {
                    let paths = o.runs().iter().flat_map(|r| r.range()).collect::<Vec<_>>();
                    let outlines = paths.iter().map(|&i| set.path_outline(i).unwrap().clone()).collect();
                    (format!("{}/{}", o.style, o.kind.as_str()), outlines)
                })
                .collect();
            out.sort_by(|a, b| a.0.cmp(&b.0));
            out
        };
        assert_eq!(joined([0, 1, 2]), joined([2, 1, 0]));
        assert_eq!(joined([1, 2, 0]), joined([2, 0, 1]));
    }

    /// The outline of a path in its own units.
    fn outline(contours: &[Contour]) -> Outline {
        let mut out = Outline::default();
        contours.iter().for_each(|c| out.add(c));
        out
    }

    #[test]
    fn a_turned_loop_has_the_same_shape() {
        let cmds = [
            Cmd::MoveTo(0, 0),
            Cmd::LineTo(100, 0),
            Cmd::QuadTo(150, 50, 100, 100),
            Cmd::CubicTo(80, 120, 20, 120, 0, 100),
            Cmd::Close,
            Cmd::MoveTo(300, 300),
            Cmd::LineTo(400, 300),
            Cmd::LineTo(400, 400),
        ];
        let contours = Contour::all(&cmds, &Tf::IDENTITY);
        let plain = outline(&contours);
        let turned = outline(&contours.iter().map(Contour::turned).collect::<Vec<_>>());
        assert_eq!(plain.ops, [OP_MOVE, OP_LINE, OP_QUAD, OP_CUBIC, OP_CLOSE, OP_MOVE, OP_LINE, OP_LINE]);
        assert_eq!(plain.pts.len(), turned.pts.len());
        assert_eq!(plain.extent_x(), turned.extent_x());
        assert_eq!(plain.extent_y(), turned.extent_y());
        assert!((area(&plain) + area(&turned)).abs() < 1e-3 * area(&plain).abs());
        assert_eq!(turned.ops, [OP_MOVE, OP_CUBIC, OP_QUAD, OP_LINE, OP_CLOSE, OP_MOVE, OP_LINE, OP_LINE]);
        assert_eq!(&turned.pts[..8], [0.0, 100.0, 20.0, 120.0, 80.0, 120.0, 100.0, 100.0]);
    }

    #[test]
    fn pen_lines_that_run_on_are_one_line() {
        let weld = |cmds: &[Cmd]| outline(&welded(&Contour::all(cmds, &Tf::IDENTITY)));
        // three straight lines, one of them drawn the other way round
        let straight = [
            Cmd::MoveTo(0, 5),
            Cmd::LineTo(10, 5),
            Cmd::MoveTo(20, 5),
            Cmd::LineTo(10, 5),
            Cmd::MoveTo(20, 5),
            Cmd::LineTo(40, 5),
        ];
        assert_eq!(weld(&straight), Outline { ops: vec![OP_MOVE, OP_LINE], pts: vec![0.0, 5.0, 40.0, 5.0] });
        // a curve that runs on into its mirror image, and the points in between are kept
        let curve = [
            Cmd::MoveTo(0, 0),
            Cmd::CubicTo(0, 10, 10, 20, 20, 20),
            Cmd::MoveTo(40, 0),
            Cmd::CubicTo(40, 10, 30, 20, 20, 20),
        ];
        let arch = weld(&curve);
        assert_eq!(arch.ops, [OP_MOVE, OP_CUBIC, OP_CUBIC]);
        assert_eq!(arch.pts, [0.0, 0.0, 0.0, 10.0, 10.0, 20.0, 20.0, 20.0, 30.0, 20.0, 40.0, 10.0, 40.0, 0.0]);
        // two halves of a ring close it
        let ring = [
            Cmd::MoveTo(0, 0),
            Cmd::CubicTo(0, 10, 20, 10, 20, 0),
            Cmd::MoveTo(0, 0),
            Cmd::CubicTo(0, -10, 20, -10, 20, 0),
        ];
        assert_eq!(weld(&ring).ops, [OP_MOVE, OP_CUBIC, OP_CUBIC, OP_CLOSE]);
        // two lines that meet at an angle make a corner, and with a third one there they do not
        let corner = [Cmd::MoveTo(0, 0), Cmd::LineTo(10, 0), Cmd::MoveTo(20, 10), Cmd::LineTo(10, 0)];
        assert_eq!(weld(&corner).ops, [OP_MOVE, OP_LINE, OP_LINE]);
        let fork = [&corner[..], &[Cmd::MoveTo(10, 0), Cmd::LineTo(20, -10)]].concat();
        assert_eq!(weld(&fork).ops, [OP_MOVE, OP_LINE].repeat(3));
        // where one line runs on past the end of another, only the first two are joined
        let branch = [&fork[..], &[Cmd::MoveTo(10, 0), Cmd::LineTo(30, 0)]].concat();
        assert_eq!(weld(&branch).ops, [OP_MOVE, OP_LINE].repeat(3));
        assert_eq!(weld(&branch).pts[..4], [0.0, 0.0, 30.0, 0.0]);
        // lines that end apart, a loop, and a line that comes back to its start at an angle stay
        let apart = [
            Cmd::MoveTo(30, 10),
            Cmd::LineTo(40, 10),
            Cmd::MoveTo(41, 10),
            Cmd::LineTo(50, 10),
            Cmd::Close,
            Cmd::MoveTo(60, 0),
            Cmd::CubicTo(80, 10, 80, -10, 60, 0),
        ];
        assert_eq!(weld(&apart), outline(&Contour::all(&apart, &Tf::IDENTITY)));
    }

    #[test]
    fn a_shaded_path_is_drawn_in_the_space_of_its_gradient() {
        let mut set = framed();
        set.gradients.push(Gradient {
            kind: GradientKind::Linear,
            // from (2, 1) to (2, 5): a line of length 4 straight down
            matrix: [0.0, 4.0, -4.0, 0.0, 2.0, 1.0],
            stops: vec![GradientStop { offset: 0.0, color: 0xff }, GradientStop { offset: 1.0, color: 0xffff }],
        });
        let shaded = PathPaint { gradient: 0, ..paint(0, 3, OPF_GRADIENT) };
        let i =
            set.push_path(shaded, &[Cmd::MoveTo(200, 100), Cmd::LineTo(200, 500), Cmd::LineTo(600, 500), Cmd::Close]);
        set.ornaments[0].asset.outlines = Outlines { first: i, count: 1 };
        let set = Ornaments::new(set);
        let o = set.outline(&[], i).unwrap();
        for (p, want) in o.pts.as_chunks::<2>().0.iter().zip([[0.0, 0.0], [1.0, 0.0], [1.0, -1.0]]) {
            assert!((p[0] - want[0]).abs() < 1e-6 && (p[1] - want[1]).abs() < 1e-6, "{p:?}");
        }
    }

    #[test]
    fn the_extent_of_a_curve_is_its_own_and_not_that_of_its_points() {
        let o = Outline { ops: vec![OP_MOVE, OP_CUBIC], pts: vec![0.0, 0.0, 40.0, 0.0, 40.0, 10.0, 0.0, 10.0] };
        assert_eq!(o.extent_x(), Some((0.0, 30.0)));
        assert_eq!(o.extent_y(), Some((0.0, 10.0)));
        assert_eq!(Outline::default().extent_x(), None);
    }
}
