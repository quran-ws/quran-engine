//! A page border, put together from the pieces of its design ([`Border`]).
//!
//! A design is drawn for the page of one mushaf and goes around a page of any shape. The
//! ornament never changes: a side is a whole number of repeats between two corners, both
//! directions use one scale, and the second half of a side mirrors the first. Three things
//! change: the number of repeats, the size of a unit of the design, and the air around the
//! text. The solver looks for the counts that move the last two least.
//!
//! Some designs have pieces of their own besides edges, joints and plaques. Where their sides are
//! no repeating tile, the file lists every side there is, and the solver takes its sides from the
//! list. Where the print draws a piece of its own among its plaques, its row is one more way to
//! set the plaques.
//!
//! Some designs draw their upright sides apart from the top: another repeat, edge and joint.
//!
//! Lengths are in units of the design: along a side from the page's corner, and into the
//! page, both from the outer line. A length in page units says so.
use crate::dress::Tf;
use qvp_format::ornaments::{Border, Outlines, PrintedFrame, Step, Unit, Units, BAR_LENGTH};

/// One link of a side, between its two corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Link {
    Edge,
    EdgeShort,
    /// A plaque of this length.
    Plaque(f32),
    /// A piece with a length of its own.
    Unit(u8),
}

impl From<Step> for Link {
    fn from(step: Step) -> Link {
        match step {
            Step::Edge => Link::Edge,
            Step::EdgeShort => Link::EdgeShort,
            Step::Plaque(length) => Link::Plaque(length),
            Step::Unit(i) => Link::Unit(i),
        }
    }
}

fn links_of(steps: &[Step]) -> Vec<Link> {
    steps.iter().map(|&s| s.into()).collect()
}

fn unit(b: &Border, link: Link) -> Option<&Unit> {
    match link {
        Link::Unit(i) => b.units.as_ref()?.units.get(i as usize),
        _ => None,
    }
}

/// From the corner of the outer line to the first link of a side.
fn start(b: &Border, upright: bool) -> f32 {
    b.units.as_ref().filter(|u| upright && u.axis_side > 0.0).map_or(b.axis, |u| u.axis_side)
}

/// From flower to flower of a side.
fn repeat(b: &Border, upright: bool) -> f32 {
    b.units.as_ref().filter(|u| upright && u.repeat_side > 0.0).map_or(b.repeat, |u| u.repeat_side)
}

/// The length of a side of these links, outer line to outer line.
pub(crate) fn side_length(b: &Border, links: &[Link], upright: bool) -> f32 {
    2.0 * start(b, upright) + links.iter().map(|&l| step(b, l, upright)).sum::<f32>()
}

/// The links of the four sides. The two upright sides are the same.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Sides {
    pub top: Vec<Link>,
    pub bottom: Vec<Link>,
    pub upright: Vec<Link>,
}

/// A border that fits a page: its sides, and how big it is drawn.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Fit {
    pub sides: Sides,
    /// Page units for each unit of the design.
    pub unit: f32,
    /// Outer line to outer line.
    pub width: f32,
    pub height: f32,
    /// [`Border::height_scale`]: a length down the frame is that much more than across it.
    pub tall: f32,
}

/// The text a border goes around, in page units, and what the page asks of the border.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Text {
    pub w: f32,
    pub h: f32,
    /// The air wanted between the text and the border beside it.
    pub gap: f32,
    /// The same above the text and below it.
    pub gap_y: f32,
    /// The least air beside the text, and above and below it.
    pub least: (f32, f32),
    /// The size wanted for a unit of the design.
    pub unit: f32,
    /// How many plaques stand in the top side, for names, and in the bottom side, for the
    /// page number.
    pub plaques: (u32, u32),
}

/// The box a dressed page fills, and the room kept around the border inside it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Space {
    /// The box's height for each unit of its width.
    pub shape: f32,
    /// Page units above, below and beside the border.
    pub above: f32,
    pub below: f32,
    pub beside: f32,
}

/// What a border may give to fit: a size 15 % off the wanted one costs as much as a blank
/// strip of 1 % of the box it fills, or as air 4 page units off around a printed page. Nobody
/// sees that an ornament is a little finer. Uneven air is seen at once.
const SIZE: f32 = 0.15;
const BLANK: f32 = 0.01;
const AIR: f32 = 4.0;
/// The most of a box that may stay blank beside a border as tall as the box. A box wider than
/// that is not filled: it shows a printed page.
const BLANK_BESIDE: f32 = 0.03;
/// How much bigger than wanted a border that fills a box may be drawn. A design of long repeats
/// has few sizes that fill a box, and without this limit one of several times the size wins.
const BIGGEST: f32 = 1.25;
/// A plaque 20 % longer than the printed one costs as much as one 10 % shorter: a name has
/// to fit in it.
const LONGER: f32 = 0.2;
const SHORTER: f32 = 0.1;
/// How much longer than wanted a side can come out and still be looked at.
const REACH: f32 = 1.6;
/// A side of more links than this is no pattern but a damaged file. The text of the longest page
/// at the largest zoom takes under 2000.
const MOST_LINKS: u32 = 5000;

/// A side without plaques: `count` long edges and `short` short ones, or one of those listed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Run {
    pub length: f32,
    count: u32,
    short: u32,
    /// Where it stands in the list of a design that has one.
    listed: Option<u32>,
    /// How many times a listed side is continued past the longest of its kind.
    more: u32,
}

impl Run {
    /// The links from left to right, of a top side or of an upright one. The short edges stand
    /// in even places: in the middle of an even number of long ones, or at both ends of an odd
    /// number.
    pub fn links(&self, b: &Border, upright: bool) -> Vec<Link> {
        if let (Some(i), Some(u)) = (self.listed, b.listed()) {
            if upright && self.more > 0 {
                return continued(u, i as usize, self.more).map_or_else(Vec::new, |s| links_of(&s));
            }
            let side = if upright { u.sides.get(i as usize) } else { u.rows.get(i as usize).map(|r| &r.top) };
            return side.map_or_else(Vec::new, |s| links_of(s));
        }
        let of = |link: Link, n: u32| std::iter::repeat_n(link, n as usize);
        let (count, short) = (self.count, self.short);
        if count.is_multiple_of(2) {
            of(Link::Edge, count / 2).chain(of(Link::EdgeShort, short)).chain(of(Link::Edge, count / 2)).collect()
        } else {
            of(Link::EdgeShort, short / 2).chain(of(Link::Edge, count)).chain(of(Link::EdgeShort, short / 2)).collect()
        }
    }

    /// The bottom side that goes with this top side.
    fn bottom(&self, b: &Border) -> Vec<Link> {
        let row = self.listed.zip(b.listed()).and_then(|(i, u)| u.rows.get(i as usize));
        row.map_or_else(|| self.links(b, false), |r| links_of(&r.bottom))
    }
}

/// How far a side takes from one link to the next.
fn step(b: &Border, link: Link, upright: bool) -> f32 {
    match link {
        Link::Edge => repeat(b, upright),
        Link::EdgeShort => b.repeat_short,
        Link::Plaque(length) => length,
        Link::Unit(_) => unit(b, link).map_or(0.0, |u| u.length),
    }
}

/// How far a side of these links stands out over the outer line.
pub(crate) fn outset(b: &Border, links: &[Link]) -> f32 {
    let plaque = links.iter().any(|l| matches!(l, Link::Plaque(_)));
    let own = links.iter().filter_map(|&l| unit(b, l)).fold(b.outset, |out, u| out.max(u.out));
    b.plaque.as_ref().filter(|_| plaque).map_or(own, |p| p.outset.max(own))
}

/// Every top side without plaques up to a length, the shortest first. There is always one,
/// however short the length is.
pub(crate) fn runs(b: &Border, longest: f32) -> Vec<Run> {
    if let Some(u) = b.listed() {
        return listed(b, u.rows.iter().map(|r| &r.top[..]), longest, false);
    }
    plain(b, longest, false)
}

/// The sides of long and short edges up to a length.
fn plain(b: &Border, longest: f32, upright: bool) -> Vec<Run> {
    let (axis, repeat) = (start(b, upright), repeat(b, upright));
    let mut out: Vec<Run> = Vec::new();
    for short in 0..=if b.repeat_short > 0.0 { 3 } else { 0 } {
        for count in 0..=MOST_LINKS {
            let length = 2.0 * axis + count as f32 * repeat + short as f32 * b.repeat_short;
            if length > longest && count + short >= 2 {
                break;
            }
            // An odd short edge among an odd number of long ones has no place that looks the
            // same from both ends.
            if count + short > 0 && !(count % 2 == 1 && short % 2 == 1) {
                let shorter = |r: &Run| (r.length, r.count + r.short) < (length, count + short);
                out.insert(out.partition_point(shorter), Run { length, count, short, listed: None, more: 0 });
            }
        }
    }
    out
}

/// The upright sides, as [`runs`] gives the top ones.
pub(crate) fn uprights(b: &Border, longest: f32) -> Vec<Run> {
    match b.listed() {
        Some(u) => listed(b, u.sides.iter().map(|s| &s[..]), longest, true),
        None => plain(b, longest, true),
    }
}

fn listed<'a>(b: &Border, sides: impl Iterator<Item = &'a [Step]>, longest: f32, upright: bool) -> Vec<Run> {
    let mut out = Vec::new();
    for (i, side) in sides.enumerate() {
        let length = side_length(b, &links_of(side), upright);
        if length > longest && !out.is_empty() {
            break;
        }
        out.push(Run { length, count: side.len() as u32, short: 0, listed: Some(i as u32), more: 0 });
    }
    out
}

/// What the listed side `next` adds to the shorter side `prev`: one piece at `head` links from
/// the left and one at `tail` links from the right.
fn growth(prev: &[Step], next: &[Step]) -> Option<(usize, Step, usize, Step)> {
    if next.len() != prev.len() + 2 {
        return None;
    }
    (0..=prev.len()).find_map(|i| {
        (i..=prev.len()).rev().find_map(|j| {
            let grown = next[..i] == prev[..i] && next[i + 1..j + 1] == prev[i..j] && next[j + 2..] == prev[j..];
            grown.then(|| (i, next[i], prev.len() - j, next[j + 1]))
        })
    })
}

/// The listed upright side `i`, continued `more` times the way it grew from the shorter side of
/// its kind: with whole pieces of its own, each beside the neighbours the list gives it. `None`
/// when the list does not grow that way.
fn continued(u: &Units, i: usize, more: u32) -> Option<Vec<Step>> {
    let next = u.sides.get(i)?;
    let (head, a, tail, z) = grown(u, i)?;
    let n = more as usize;
    let (left, right) = next.split_at(head);
    let (middle, end) = right.split_at(right.len().checked_sub(tail)?);
    Some(
        [
            left,
            &std::iter::repeat_n(a, n).collect::<Vec<_>>(),
            middle,
            &std::iter::repeat_n(z, n).collect::<Vec<_>>(),
            end,
        ]
        .concat(),
    )
}

/// How the listed upright side `i` grew from the side before it of the same kind: the one before,
/// or two before where two kinds alternate.
fn grown(u: &Units, i: usize) -> Option<(usize, Step, usize, Step)> {
    let next = u.sides.get(i)?;
    (1..=2).find_map(|back| growth(u.sides.get(i.checked_sub(back)?)?, next))
}

/// The shortest continuation of a listed design's two longest upright sides of at least this
/// length, so that a border reaches as far as any text does.
fn continuation(b: &Border, length: f32) -> Option<Run> {
    let u = b.listed()?;
    let n = u.sides.len();
    let bases: Vec<_> = [n.wrapping_sub(2), n.wrapping_sub(1)]
        .into_iter()
        .filter_map(|i| {
            let (_, a, _, z) = grown(u, i)?;
            let side = u.sides.get(i)?;
            let step = step(b, a.into(), true) + step(b, z.into(), true);
            Some((i, side_length(b, &links_of(side), true), step, side.len() as u32))
        })
        .collect();
    (1..=MOST_LINKS / 2).flat_map(|more| bases.iter().map(move |&base| (base, more))).find_map(|(base, more)| {
        let (i, printed, step, links) = base;
        let reached = printed + more as f32 * step;
        (reached >= length).then_some(Run {
            length: reached,
            count: links + 2 * more,
            short: 0,
            listed: Some(i as u32),
            more,
        })
    })
}

/// The shortest upright side of at least this length.
pub(crate) fn run_of_at_least(b: &Border, length: f32) -> Run {
    let longest = match b.listed() {
        Some(_) => f32::INFINITY,
        None => length + repeat(b, true).max(b.repeat_short),
    };
    let all = uprights(b, longest);
    let none = Run { length, count: 1, short: 0, listed: None, more: 0 };
    let found = all.iter().find(|r| r.length >= length).copied().or_else(|| continuation(b, length));
    found.or(all.last().copied()).unwrap_or(none)
}

/// A side of an exact length with one plaque in its middle, or two at its ends, and how far
/// the plaques are from the length wanted. `None` when no plaque fits.
fn with_plaques(b: &Border, length: f32, count: u32, wanted: f32, bottom: bool) -> Option<(f32, Vec<Link>)> {
    let least = b.plaque.as_ref()?.least;
    let room = length - 2.0 * b.axis;
    let mut best: Option<(f32, Vec<Link>)> = None;
    let bare = Run { length: 2.0 * b.axis, count: 0, short: 0, listed: None, more: 0 };
    for run in std::iter::once(bare).chain(runs(b, length)) {
        let filled = run.length - 2.0 * b.axis;
        let size = if count == 2 { (room - filled) / 2.0 } else { room - 2.0 * filled };
        // Two plaques side by side with nothing between them are one plaque with a scar.
        if size.is_nan() || size < least || (count == 2 && run == bare) {
            continue;
        }
        let price = ((size / wanted).ln() / if size > wanted { LONGER } else { SHORTER }).powi(2);
        if best.as_ref().is_some_and(|b| b.0 <= price) {
            continue;
        }
        let (row, plaque) = (run.links(b, false), [Link::Plaque(size)]);
        let links = if count == 2 {
            [&plaque[..], &row, &plaque].concat()
        } else {
            let back: Vec<Link> = row.iter().rev().copied().collect();
            [&row[..], &plaque, &back].concat()
        };
        best = Some((price, links));
    }
    // The print's own row, with pieces of its own among the plaques: its plaques take up what
    // the length gives or lacks, and it costs nothing at the printed length.
    for row in b.units.iter().flat_map(|u| &u.rows) {
        let links = links_of(if bottom { &row.bottom } else { &row.top });
        let printed: Vec<f32> =
            links.iter().filter_map(|&l| if let Link::Plaque(size) = l { Some(size) } else { None }).collect();
        if printed.len() != count as usize || !links.iter().any(|&l| matches!(l, Link::Unit(_))) {
            continue;
        }
        let more = (length - side_length(b, &links, false)) / count as f32;
        let mean = printed.iter().sum::<f32>() / count as f32;
        if printed.iter().any(|p| p + more < least) {
            continue;
        }
        let price = (((mean + more) / mean).ln() / if more > 0.0 { LONGER } else { SHORTER }).powi(2);
        if best.as_ref().is_some_and(|b| b.0 < price) {
            continue;
        }
        let stretch = |l: Link| {
            if let Link::Plaque(size) = l {
                Link::Plaque(size + more)
            } else {
                l
            }
        };
        best = Some((price, links.into_iter().map(stretch).collect()));
    }
    best
}

/// The top and the bottom side of a border `width` wide, and how far their plaques are from
/// the lengths wanted. `plain` is the side without plaques.
fn rows(b: &Border, width: f32, plain: &Run, plaques: (u32, u32)) -> Option<(f32, Vec<Link>, Vec<Link>)> {
    let row = |count: u32, wanted: f32, bottom: bool| match count {
        0 => Some((0.0, if bottom { plain.bottom(b) } else { plain.links(b, false) })),
        _ => with_plaques(b, width, count, wanted, bottom),
    };
    let (name, number) = b.plaque.as_ref().map_or((0.0, 0.0), |p| (p.name, p.number));
    let (top, bottom) = (row(plaques.0, name, false)?, row(plaques.1, number, true)?);
    Some((top.0 + bottom.0, top.1, bottom.1))
}

/// A design without plaques has no place for a label in its border.
fn plaques_of(b: &Border, wanted: (u32, u32)) -> (u32, u32) {
    if b.plaque.is_some() {
        (wanted.0.min(2), wanted.1.min(1))
    } else {
        (0, 0)
    }
}

/// Keeps the cheapest border of those it is shown.
struct Best(f32, Option<Fit>);

impl Best {
    fn new() -> Best {
        Best(f32::INFINITY, None)
    }
    fn consider(&mut self, price: f32, fit: impl FnOnce() -> Option<(f32, Fit)>) {
        // the plaques only add to a price, so they are fitted last
        if price < self.0 {
            if let Some((plaques, fit)) = fit() {
                if price + plaques < self.0 {
                    *self = Best(price + plaques, Some(fit));
                }
            }
        }
    }
}

impl Sides {
    /// The sides of a frame as its print has them.
    pub fn printed(p: &PrintedFrame) -> Sides {
        Sides { top: links_of(&p.top), bottom: links_of(&p.bottom), upright: links_of(&p.side) }
    }
}

/// The border that goes around a page of a fixed size best: a printed page, whose lines
/// stay where they are. What the counts leave over is air between the text and the border,
/// shared as evenly as the counts allow.
pub(crate) fn around(b: &Border, text: &Text) -> Fit {
    let plaques = plaques_of(b, text.plaques);
    let band = 2.0 * b.inset;
    let (gap, gap_y) = (text.gap.max(text.least.0), text.gap_y.max(text.least.1));
    let (want_w, want_h) = (text.w + 2.0 * gap, text.h + 2.0 * gap_y);
    let air = |opening: f32, size: f32, unit: f32| (opening * unit - size) / 2.0;
    let tall = b.height_scale();
    // The price is a sum of squares that are all straight in the unit, once a logarithm close
    // to 0 is taken as a difference, so the best unit has a formula.
    let unit_for = |across: Option<f32>, down: f32| -> f32 {
        let scale = 1.0 / (SIZE * text.unit).powi(2);
        let air = 1.0 / (2.0 * AIR).powi(2);
        let (mut num, mut den) = (scale * text.unit, scale);
        let mut pull = |opening: f32, wanted: f32| {
            num += air * opening * wanted;
            den += air * opening * opening;
        };
        pull(down, want_h);
        match across {
            Some(across) => {
                pull(across, want_w);
                pull(across - down, want_w - want_h);
            }
            // The width is free, so the air beside the text is the air asked for.
            None => pull(down, want_h),
        }
        let floor = |across: f32| (text.w + 2.0 * text.least.0) / across;
        let floor = ((text.h + 2.0 * text.least.1) / down).max(across.map_or(0.0, floor));
        (num / den).max(floor)
    };
    let price = |unit: f32, x: f32, y: f32| {
        ((unit / text.unit).ln() / SIZE).powi(2)
            + ((x - gap) / AIR).powi(2)
            + ((y - gap_y) / AIR).powi(2)
            + (((x - gap) - (y - gap_y)) / AIR).powi(2)
    };
    let mut best = Best::new();
    let across = runs(b, REACH * want_w / text.unit + band);
    for upright in uprights(b, REACH * want_h / text.unit / tall + band) {
        let down = (upright.length - band) * tall;
        if down <= 0.0 {
            continue;
        }
        let mut consider = |unit: f32, width: f32, plain: &Run, x: f32| {
            best.consider(price(unit, x, air(down, text.h, unit)), || {
                let (extra, top, bottom) = rows(b, width, plain, plaques)?;
                let sides = Sides { top, bottom, upright: upright.links(b, true) };
                Some((extra, Fit { sides, unit, width, height: upright.length, tall }))
            })
        };
        if plaques.0 > 0 && plaques.1 > 0 {
            let unit = unit_for(None, down);
            consider(unit, want_w / unit + band, &upright, gap);
            continue;
        }
        for run in across.iter().filter(|r| r.length > band) {
            let unit = unit_for(Some(run.length - band), down);
            consider(unit, run.length, run, air(run.length - band, text.w, unit));
        }
    }
    best.1.unwrap_or_else(|| smallest(b, text))
}

/// The border that fills a box best, around text that can grow down. The air beside the text
/// is the air asked for. What the counts leave over stays blank around the border. `None`
/// when the box is too wide for text at least `text.h` tall, or only a border much bigger than
/// wanted fills it.
pub(crate) fn filling(b: &Border, text: &Text, space: &Space) -> Option<Fit> {
    let plaques = plaques_of(b, text.plaques);
    let band = 2.0 * b.inset;
    let (gap, gap_y) = (text.gap.max(text.least.0), text.gap_y.max(text.least.1));
    let want_w = text.w + 2.0 * gap;
    let (over, under) = (row_outset(b, plaques.0), row_outset(b, plaques.1));
    let beside = 2.0 * b.outset;
    let mut best = Best::new();
    let across = runs(b, REACH * want_w / text.unit + band);
    let y = b.height_scale();
    let tallest = REACH * space.shape * (want_w + (band + beside) * text.unit + space.beside) / text.unit / y;
    for upright in uprights(b, tallest) {
        let mut consider = |unit: f32, width: f32, plain: &Run| {
            if unit > BIGGEST * text.unit || (upright.length - band) * y * unit - 2.0 * gap_y < text.h {
                return;
            }
            let wide = (width + beside) * unit + space.beside;
            let tall = (upright.length + over + under) * y * unit + space.above + space.below;
            let shape = tall / wide / space.shape;
            let blank = 1.0 - shape.min(1.0 / shape);
            if shape > 1.0 && blank > BLANK_BESIDE {
                return;
            }
            let price = (blank / BLANK).powi(2) + ((unit / text.unit).ln() / SIZE).powi(2);
            best.consider(price, || {
                let (extra, top, bottom) = rows(b, width, plain, plaques)?;
                let sides = Sides { top, bottom, upright: upright.links(b, true) };
                Some((extra, Fit { sides, unit, width, height: upright.length, tall: y }))
            })
        };
        if plaques.0 > 0 && plaques.1 > 0 {
            // Both rows take any length, so one unit fills the box to its edges.
            let left = space.shape * (want_w + space.beside) - space.above - space.below;
            let unit = left / ((upright.length + over + under) * y - space.shape * (band + beside));
            if unit.is_finite() && unit > 0.0 {
                consider(unit, want_w / unit + band, &upright);
            }
            continue;
        }
        for run in across.iter().filter(|r| r.length > band) {
            consider(want_w / (run.length - band), run.length, run);
        }
    }
    best.1
}

/// How far a row with this many plaques stands out over the outer line.
fn row_outset(b: &Border, plaques: u32) -> f32 {
    outset(b, if plaques > 0 { &[Link::Plaque(0.0)] } else { &[Link::Edge] })
}

/// One link on each side, drawn as big as the text needs: for a page so small, or a design so
/// deep, that no better border exists.
fn smallest(b: &Border, text: &Text) -> Fit {
    let none = Run { length: 2.0 * b.axis + b.repeat, count: 1, short: 0, listed: None, more: 0 };
    let across = runs(b, 0.0).last().copied().unwrap_or(none);
    let upright = uprights(b, 0.0).last().copied().unwrap_or(none);
    let tall = b.height_scale();
    let down = (upright.length - 2.0 * b.inset) * tall;
    let opening = (across.length - 2.0 * b.inset).min(down).max(across.length * 0.1);
    let unit = (text.w + 2.0 * text.gap).max(text.h + 2.0 * text.gap_y).max(1.0) / opening;
    let sides = Sides { top: across.links(b, false), bottom: across.bottom(b), upright: upright.links(b, true) };
    Fit { sides, unit, width: across.length, height: upright.length, tall }
}

impl Fit {
    /// How far the artwork stands out over the outer line in page units: left, top, right,
    /// bottom.
    pub fn outsets(&self, b: &Border) -> [f32; 4] {
        let side = outset(b, &self.sides.upright) * self.unit;
        let down = self.unit * self.tall;
        [side, outset(b, &self.sides.top) * down, side, outset(b, &self.sides.bottom) * down]
    }

    /// Every piece of the border and where it goes, in units of the design from the corner
    /// of the outer line.
    pub fn pieces(&self, b: &Border) -> Vec<(Outlines, Tf)> {
        let (w, h) = (self.width, self.height);
        let flip = |x: f32, y: f32| Tf {
            a: if x > 0.0 { -1.0 } else { 1.0 },
            b: 0.0,
            c: 0.0,
            d: if y > 0.0 { -1.0 } else { 1.0 },
            e: x,
            f: y,
        };
        let mut out: Vec<(Outlines, Tf)> =
            [flip(0.0, 0.0), flip(w, 0.0), flip(0.0, h), flip(w, h)].map(|tf| (b.corner, tf)).into();
        let left = Tf { a: 0.0, b: 1.0, c: 1.0, d: 0.0, e: 0.0, f: 0.0 };
        let right = Tf { c: -1.0, e: w, ..left };
        let sides = &self.sides;
        // the edges the print turns are turned on a side that has the print's own links
        let printed = b.printed.as_deref();
        let turned = |links: &[Link], of: fn(&PrintedFrame) -> (&[Step], &[u16])| match printed.map(of) {
            Some((steps, at)) if links_of(steps) == links => at,
            _ => &[],
        };
        for (links, side, upright, turned) in [
            (&sides.top, flip(0.0, 0.0), false, turned(&sides.top, |p| (&p.top, &p.turned.top))),
            (&sides.bottom, flip(0.0, h), false, turned(&sides.bottom, |p| (&p.bottom, &p.turned.bottom))),
            (&sides.upright, left, true, turned(&sides.upright, |p| (&p.side, &p.turned.left))),
            (&sides.upright, right, true, turned(&sides.upright, |p| (&p.side, &p.turned.right))),
        ] {
            let chain = chain(b, links, upright, turned);
            out.extend(chain.into_iter().map(|(piece, along)| (piece, side.then(&along))));
        }
        out
    }

    /// The top sides as long as this one that give the two names more room: `want` is the
    /// length each needs, left and right. Plaques that stretch share their length as the names
    /// need it. A side of pieces takes a longer piece with a place in it, and narrows its
    /// middle by as much. The least widening comes first.
    pub fn name_rows(&self, b: &Border, want: [f32; 2]) -> Vec<Vec<Link>> {
        let top = &self.sides.top;
        if let Some(p) = &b.plaque {
            let ends = 2.0 * p.text[0];
            let at: Vec<usize> = (0..top.len()).filter(|&i| matches!(top[i], Link::Plaque(_))).collect();
            match at[..] {
                [left, right] => {
                    let total = step(b, top[left], false) + step(b, top[right], false);
                    let need = [want[0] + ends, want[1] + ends];
                    let first = (total * need[0] / (need[0] + need[1])).max(p.least).min(total - p.least);
                    let mut row = top.clone();
                    (row[left], row[right]) = (Link::Plaque(first), Link::Plaque(total - first));
                    return vec![row];
                }
                [_] => {
                    let wanted = want[0] + ends;
                    return with_plaques(b, self.width, 1, wanted, false).into_iter().map(|r| r.1).collect();
                }
                _ => {}
            }
        }
        widened_rows(b, top)
    }

    /// The free space in every plaque of the top side, left to right, and of the bottom side:
    /// `x0, y0, x1, y1` from the corner of the outer line. A piece with a place of its own for a
    /// label gives it as a plaque does.
    pub fn plaques(&self, b: &Border) -> (Vec<[f32; 4]>, Vec<[f32; 4]>) {
        if !b.has_label_places() {
            return (vec![], vec![]);
        }
        let places = |links: &[Link], bottom: bool| {
            let mut at = b.axis;
            let mut out = Vec::new();
            for (i, &link) in links.iter().enumerate() {
                let length = step(b, link, false);
                if let (Link::Plaque(_), Some(p)) = (link, &b.plaque) {
                    let [ends, y0, y1] = p.text;
                    out.push([at + ends, y0, at + length - ends, y1]);
                }
                if let Some([x0, y0, x1, y1]) = unit(b, link).and_then(|u| u.text) {
                    let mirrored = 2 * i + 1 > links.len();
                    let from = if mirrored { at + length - x1 } else { at + x0 };
                    out.push([from, y0, from + x1 - x0, y1]);
                }
                at += length;
            }
            if bottom {
                out.iter_mut().for_each(|p| (p[1], p[3]) = (self.height - p[3], self.height - p[1]));
            }
            out
        };
        (places(&self.sides.top, false), places(&self.sides.bottom, true))
    }
}

/// The rows like `top` with a longer piece in the first place for a label, in the last, or
/// in both, and as much less between them.
fn widened_rows(b: &Border, top: &[Link]) -> Vec<Vec<Link>> {
    let Some(u) = b.units.as_ref() else {
        return vec![];
    };
    let has_place = |l: &Link| unit(b, *l).is_some_and(|u| u.text.is_some());
    let (Some(i), Some(j)) = (top.iter().position(has_place), top.iter().rposition(has_place)) else {
        return vec![];
    };
    if i == j {
        return vec![];
    }
    // the piece a side grows and shrinks by: the shortest without a place that any row has
    let spare = u.rows.iter().flat_map(|r| &r.top).map(|&s| Link::from(s)).filter(|l| !has_place(l));
    let spare = spare.min_by(|a, c| step(b, *a, false).total_cmp(&step(b, *c, false)));
    let Some(spare) = spare else { return vec![] };
    let (one, near) = (step(b, spare, false), 0.05 * step(b, spare, false));
    let middle = &top[i + 1..j];
    let between: f32 = middle.iter().map(|&l| step(b, l, false)).sum();
    // the knot in the middle, where the row has one of its own
    let knot = middle.get(middle.len() / 2).copied().filter(|&k| k != spare);
    // the pieces without a place that no listed side has: they are only for a widened row
    let listed: Vec<Link> = u
        .rows
        .iter()
        .flat_map(|r| r.top.iter().chain(&r.bottom))
        .chain(u.sides.iter().flatten())
        .map(|&s| s.into())
        .collect();
    let own: Vec<Link> =
        (0..u.units.len()).map(|n| Link::Unit(n as u8)).filter(|l| !has_place(l) && !listed.contains(l)).collect();
    let longer = |than: Link| {
        let least = step(b, than, false);
        let all = (0..u.units.len()).map(|n| Link::Unit(n as u8));
        all.filter(move |l| *l == than || (has_place(l) && step(b, *l, false) > least)).collect::<Vec<_>>()
    };
    let mut out: Vec<(f32, Vec<Link>)> = Vec::new();
    for first in longer(top[i]) {
        for last in longer(top[j]) {
            let extra = step(b, first, false) - step(b, top[i], false) + step(b, last, false) - step(b, top[j], false);
            let room = between - extra;
            if extra <= 0.0 || room < -near {
                continue;
            }
            let whole = |of: f32| {
                let n = (of / one).round();
                (n >= 0.0 && (of - n * one).abs() <= near).then_some(n as usize)
            };
            let with_knot = knot.and_then(|k| {
                let left = room - step(b, k, false);
                if left.abs() <= near {
                    return Some(vec![k]);
                }
                let n = whole(left)?;
                let mut fill = vec![spare; n / 2];
                fill.push(k);
                fill.extend(vec![spare; n - n / 2]);
                Some(fill)
            });
            // a narrower middle drawn for this, when the design has one of the right length
            let narrow = own.iter().copied().find(|&l| (step(b, l, false) - room).abs() <= near);
            let fill = narrow.map(|l| vec![l]).or(with_knot).or_else(|| whole(room).map(|n| vec![spare; n]));
            let Some(fill) = fill else { continue };
            let row = [&top[..i], &[first], &fill, &[last], &top[j + 1..]].concat();
            out.push((extra, row));
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.into_iter().map(|r| r.1).collect()
}

/// The pieces between the two corners of a side, and where each goes along it.
///
/// The second half of a side is the mirror image of the first, so vines that cross over and
/// under do it the same way on both sides. Only the straight lines are ever stretched: the bar
/// in the middle of a plaque, and the rail of a design whose sides are listed. Such a side has
/// no joints.
fn chain(b: &Border, links: &[Link], upright: bool, turned: &[u16]) -> Vec<(Outlines, Tf)> {
    let along = |piece: Outlines, at: f32, by: f32| (piece, Tf { a: by, e: at, ..Tf::IDENTITY });
    let mut out = Vec::with_capacity(links.len() * 2 + 4);
    let from = start(b, upright);
    let mut at = from;
    let count = links.len();
    let listed = b.listed();
    let own_side = |of: fn(&Units) -> Outlines, top: Outlines| {
        let side = b.units.as_ref().filter(|_| upright).map(of).filter(|r| !r.is_empty());
        side.unwrap_or(top)
    };
    let (edge, joint) = (own_side(|u| u.edge_side, b.edge), own_side(|u| u.joint_side, b.joint));
    let beside = |i: Option<usize>| i.and_then(|i| links.get(i)).and_then(|&l| unit(b, l));
    for (i, &link) in links.iter().enumerate() {
        let (length, mut mirrored) = (step(b, link, upright), 2 * i + 1 > count);
        mirrored ^= turned.iter().any(|&at| usize::from(at) == i);
        match (link, &b.plaque) {
            (Link::Plaque(_), Some(p)) => {
                // an end is drawn as the print has it beside the piece beyond its joint
                let (left, right) = (beside(i.checked_sub(1)), beside(Some(i + 1)));
                let end = |u: Option<&Unit>| u.and_then(|u| u.end).unwrap_or(p.start);
                out.push(along(end(left), at, 1.0));
                out.push(along(end(right), at + length, -1.0));
                let bar = [left, right].into_iter().flatten().find_map(|u| u.end.and(u.bar)).unwrap_or(p.bar);
                out.push(along(bar, at + p.end, (length - 2.0 * p.end) / BAR_LENGTH));
            }
            _ => {
                let piece = match link {
                    Link::EdgeShort => b.edge_short,
                    Link::Unit(_) => unit(b, link).map(|u| u.outlines).unwrap_or_default(),
                    _ => edge,
                };
                out.push(if mirrored { along(piece, at + length, -1.0) } else { along(piece, at, 1.0) });
            }
        }
        at += length;
        if i + 1 < count && listed.is_none() {
            // a joint of a kind is drawn with its piece on the right
            let own = |u: Option<&Unit>| u.and_then(|u| u.joint);
            out.push(match (own(beside(Some(i + 1))), own(beside(Some(i)))) {
                (Some(joint), _) => along(joint, at, 1.0),
                (None, Some(joint)) => along(joint, at, -1.0),
                (None, None) => along(joint, at, if 2 * (i + 1) > count { -1.0 } else { 1.0 }),
            });
        }
    }
    if let Some(u) = listed {
        out.push(along(u.rail, from, (at - from) / BAR_LENGTH));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use qvp_format::ornaments::{Plaque, Row, Turned};

    /// The lengths of real designs: a plain one, one of long repeats, and the one with short edges
    /// and plaques.
    fn plain() -> Border {
        let piece = |first| Outlines { first, count: 1 };
        Border {
            axis: 214.81,
            repeat: 189.25,
            inset: 54.5,
            outset: 24.18,
            width: 1186.62,
            corner: piece(0),
            joint: piece(1),
            edge: piece(2),
            ..Border::default()
        }
    }
    /// The deepest printed design, whose repeat is the longest of all.
    fn long_repeats() -> Border {
        Border { axis: 328.42, repeat: 435.0, inset: 268.7, outset: 47.9, width: 1961.84, ..plain() }
    }
    fn with_plaque() -> Border {
        let piece = |first| Outlines { first, count: 1 };
        Border {
            axis: 40.17,
            repeat: 409.04,
            repeat_short: 255.1,
            inset: 69.8,
            outset: 0.93,
            width: 1122.1,
            corner: piece(0),
            joint: piece(1),
            edge: piece(2),
            edge_short: piece(3),
            plaque: Some(Plaque {
                end: 111.5,
                least: 223.0,
                name: 393.33,
                number: 223.68,
                text: [83.0, -5.0, 53.0],
                outset: 20.71,
                start: piece(4),
                bar: piece(5),
            }),
            ..Border::default()
        }
    }
    /// The text box of a full page, with the air a dress asks for when the host names none.
    const PAGE: Text =
        Text { w: 325.5, h: 535.0, gap: 12.0, gap_y: 12.0, least: (4.8, 4.8), unit: 0.3294, plaques: (0, 0) };

    fn length(b: &Border, links: &[Link]) -> f32 {
        2.0 * b.axis + links.iter().map(|&l| step(b, l, false)).sum::<f32>()
    }

    #[test]
    fn a_side_looks_the_same_from_both_ends() {
        let b = with_plaque();
        for run in runs(&b, 4000.0) {
            let links = run.links(&b, false);
            assert!(!links.is_empty());
            assert!(links.iter().eq(links.iter().rev()), "{links:?}");
            assert!((length(&b, &links) - run.length).abs() < 1e-2);
        }
        let plain = plain();
        assert_eq!(runs(&plain, 0.0).len(), 1, "one edge, however short the side");
        assert!(runs(&plain, 3000.0).windows(2).all(|r| r[0].length < r[1].length));
    }

    #[test]
    fn a_listed_side_goes_on_past_its_longest_with_whole_pieces() {
        let b = listed();
        let longest = uprights(&b, f32::INFINITY).last().unwrap().length;
        for wanted in [longest + 1.0, 3.0 * longest, 40.0 * longest] {
            let run = run_of_at_least(&b, wanted);
            let links = run.links(&b, true);
            let length = side_length(&b, &links, true);
            assert!((length - run.length).abs() < 1e-2 && length >= wanted, "{wanted}: {length}");
            // no longer than one more pair of pieces than asked
            assert!(length < wanted + 4.0 * 100.0, "{wanted}: {length}");
            // the middle piece stays in the middle
            let back: Vec<Link> = links.iter().rev().copied().collect();
            assert_eq!(links, back, "{wanted}");
        }
        // a list that does not grow by one piece at each end keeps its longest
        let mut odd = listed();
        odd.units.as_mut().unwrap().sides.truncate(1);
        assert_eq!(run_of_at_least(&odd, 1e5).links(&odd, true).len(), 1);
    }

    #[test]
    fn a_run_of_at_least_a_length_is_the_shortest_one() {
        let b = plain();
        let run = run_of_at_least(&b, 2000.0);
        assert!(run.length >= 2000.0 && run.length - b.repeat < 2000.0, "{run:?}");
        assert_eq!(run_of_at_least(&b, 1.0).links(&b, true), [Link::Edge]);
    }

    /// The air a border leaves beside the text and above it.
    fn air(b: &Border, text: &Text, fit: &Fit) -> (f32, f32) {
        let inside = |outer: f32, text: f32| ((outer - 2.0 * b.inset) * fit.unit - text) / 2.0;
        (inside(fit.width, text.w), inside(fit.height, text.h))
    }

    #[test]
    fn a_printed_page_has_the_air_it_asked_for_on_all_four_sides() {
        let b = plain();
        let fit = around(&b, &PAGE);
        assert_eq!((fit.sides.top.len(), fit.sides.upright.len()), (5, 9));
        assert_eq!(fit.sides.top, fit.sides.bottom);
        let (x, y) = air(&b, &PAGE, &fit);
        assert!((x - PAGE.gap).abs() < 0.5 && (y - PAGE.gap).abs() < 0.5, "{x} {y}");
    }

    /// Text boxes of many shapes and sizes: whole repeats, the least air kept, and a scale and
    /// a width of air that stay close to what was asked for.
    #[test]
    fn every_shape_gets_whole_repeats_and_even_air() {
        for b in [plain(), with_plaque()] {
            for k in 0..60 {
                let h = 480.0 * 1.03f32.powi(k);
                let text = Text { h, ..PAGE };
                let fit = around(&b, &text);
                let (x, y) = air(&b, &text, &fit);
                assert!(x >= text.least.0 - 1e-2 && y >= text.least.1 - 1e-2, "{h}: {x} {y}");
                assert!(x < 16.0 && y < 16.0, "{h}: air {x} and {y}");
                assert!((fit.unit / text.unit).ln().abs() < 0.22, "{h}: {}", fit.unit / text.unit);
                assert!((length(&b, &fit.sides.top) - fit.width).abs() < 0.02);
                assert!((length(&b, &fit.sides.upright) - fit.height).abs() < 0.02);
            }
        }
    }

    #[test]
    fn a_tall_box_is_filled_and_a_wide_one_is_left_to_the_printed_page() {
        for b in [plain(), with_plaque()] {
            let mut worst = 0f32;
            for k in 0..60 {
                let shape = 1.7 + 0.02 * k as f32;
                let space = Space { shape, above: 28.0, below: 22.0, beside: 0.0 };
                let fit = filling(&b, &PAGE, &space).expect("a tall box has a border");
                let (over, under) = (outset(&b, &fit.sides.top), outset(&b, &fit.sides.bottom));
                let wide = (fit.width + 2.0 * b.outset) * fit.unit;
                let tall = (fit.height + over + under) * fit.unit + 50.0;
                worst = worst.max((tall / wide / shape - 1.0).abs());
                assert!((air(&b, &PAGE, &fit).0 - PAGE.gap).abs() < 0.05);
            }
            assert!(worst < 0.05, "{worst} of the box is blank");
            let wide = Space { shape: 1.2, above: 0.0, below: 0.0, beside: 0.0 };
            assert_eq!(filling(&b, &PAGE, &wide), None);
        }
    }

    /// A design of long repeats has few sizes that fill a box. Where none of them is close to the
    /// size wanted, the page is shown as printed, and huge ornaments do not squeeze its text.
    #[test]
    fn a_border_that_fills_a_box_is_close_to_the_size_wanted() {
        for b in [plain(), with_plaque(), long_repeats()] {
            let printed = (PAGE.w + 2.0 * PAGE.gap) / (b.width - 2.0 * b.inset);
            for unit in [printed, 0.45 * printed] {
                let text = Text { unit, ..PAGE };
                for k in 0..200 {
                    let space = Space { shape: 1.0 + 0.01 * k as f32, above: 28.0, below: 22.0, beside: 0.0 };
                    if let Some(fit) = filling(&b, &text, &space) {
                        let size = fit.unit / unit;
                        assert!((0.6..=BIGGEST).contains(&size), "{}: {size} times the size", space.shape);
                    }
                }
            }
        }
    }

    #[test]
    fn plaques_stand_where_the_labels_go() {
        let b = with_plaque();
        let text = |plaques| Text { unit: 0.3613, plaques, ..PAGE };
        let both = around(&b, &text((2, 1)));
        let (top, bottom) = both.plaques(&b);
        assert_eq!((top.len(), bottom.len()), (2, 1));
        assert!(matches!(both.sides.top[..], [Link::Plaque(_), .., Link::Plaque(_)]));
        // one name stands in the middle
        let one = around(&b, &text((1, 0)));
        let (top, bottom) = one.plaques(&b);
        assert_eq!((top.len(), bottom.len()), (1, 0));
        assert!(((top[0][0] + top[0][2]) / 2.0 - one.width / 2.0).abs() < 0.05);
        assert!(one.sides.bottom.iter().all(|l| !matches!(l, Link::Plaque(_))));
        // with a plaque in each row the width is free, so the air beside the text is exact
        assert!((air(&b, &PAGE, &both).0 - PAGE.gap).abs() < 0.05);
        let shape = 2.1;
        let space = Space { shape, above: 0.0, below: 0.0, beside: 0.0 };
        let full = filling(&b, &text((2, 1)), &space).unwrap();
        let out = 2.0 * b.plaque.as_ref().unwrap().outset;
        let (wide, tall) = (full.width + 2.0 * b.outset, full.height + out);
        assert!((tall / wide / shape - 1.0).abs() < 1e-3, "one unit fills the box to its edges");
        // a design without plaques has no place for them
        assert_eq!(around(&plain(), &Text { plaques: (2, 1), ..PAGE }), around(&plain(), &PAGE));
    }

    #[test]
    fn the_pieces_meet_and_the_second_half_mirrors_the_first() {
        let b = plain();
        let fit = around(&b, &PAGE);
        let pieces = fit.pieces(&b);
        // four corners, then an edge for each link and a joint between two
        let links = 2 * (fit.sides.top.len() + fit.sides.upright.len());
        assert_eq!(pieces.len(), 4 + links + links - 4);
        // every piece has its twin on the other side of the middle
        let (w, h) = (fit.width, fit.height);
        for (piece, tf) in &pieces {
            let (x, y) = tf.apply(3.0, 7.0);
            let twin = |tx: f32, ty: f32| {
                pieces.iter().any(|(p, t)| {
                    let (px, py) = t.apply(3.0, 7.0);
                    p == piece && (px - tx).abs() < 0.01 && (py - ty).abs() < 0.01
                })
            };
            // A piece that lies across the middle is its own twin: its two halves are alike in
            // the drawing.
            let length = if *piece == b.edge { b.repeat } else { 0.0 };
            let (mx, my) = tf.apply(length / 2.0, 0.0);
            assert!(twin(w - x, y) || (mx - w / 2.0).abs() < 0.05, "{x} {y}");
            assert!(twin(x, h - y) || (my - h / 2.0).abs() < 0.05, "{x} {y}");
        }
    }

    #[test]
    fn the_side_pieces_go_on_the_left_and_right_and_nowhere_else() {
        let piece = |first| Outlines { first, count: 1 };
        let units = Units { edge_side: piece(7), joint_side: piece(8), ..Units::default() };
        let b = Border { edge: piece(1), joint: piece(2), units: Some(units), ..plain() };
        let mut seen = [vec![], vec![]];
        for (p, tf) in around(&b, &PAGE).pieces(&b).into_iter().skip(4) {
            // a piece of the left or right side is turned: its length runs down the page
            seen[usize::from(tf.a == 0.0)].push(p.first);
        }
        for s in &mut seen {
            s.sort_unstable();
            s.dedup();
        }
        assert_eq!(seen, [[1, 2], [7, 8]]);
    }

    /// A print turns single rings of its weave: on the sides it lists them for, at its own counts.
    #[test]
    fn a_printed_frame_turns_the_edges_it_lists_at_its_own_counts_alone() {
        let plain = plain();
        let fit = around(&plain, &PAGE);
        let steps = |links: &[Link]| vec![Step::Edge; links.len()];
        let (top, side) = (steps(&fit.sides.top), steps(&fit.sides.upright));
        assert!(side.len() > 2);
        let turned = Turned { left: vec![1], ..Turned::default() };
        let printed = PrintedFrame { top: top.clone(), bottom: top, side: side.clone(), place: None, turned };
        let with = |p: PrintedFrame| Border { printed: Some(Box::new(p)), ..plain.clone() };
        // the pieces whose direction differs from the plain border's
        let differing = |b: &Border| -> Vec<(f32, f32, f32)> {
            let all = fit.pieces(b).into_iter().zip(fit.pieces(&plain));
            all.filter(|(a, z)| a.1 != z.1)
                .map(|(a, _)| a.1.apply(b.repeat / 2.0, 0.0))
                .map(|(x, y)| (x, y, 0.0))
                .collect()
        };
        let found = differing(&with(printed.clone()));
        assert_eq!(found.len(), 1, "one ring, on the left side alone");
        assert!(found[0].0 < fit.width / 2.0);
        // a side of other counts than the print's is drawn plain
        let mut longer = printed;
        longer.side.push(Step::Edge);
        assert!(differing(&with(longer)).is_empty());
    }

    #[test]
    fn a_page_too_small_for_the_design_still_gets_a_border() {
        let mut deep = plain();
        deep.inset = 400.0;
        let fit = around(&deep, &Text { w: 4.0, h: 4.0, ..PAGE });
        assert!(fit.unit.is_finite() && fit.unit > 0.0);
        assert!(!fit.sides.top.is_empty());
        // a repeat so short that no count is a pattern ends the search, not the program
        let tiny = Border { repeat: 1e-3, ..plain() };
        assert!(runs(&tiny, 1e9).len() <= MOST_LINKS as usize);
    }

    /// A design whose sides are listed, with a unit at both ends, a knot of its own in the middle
    /// and a rail.
    fn listed() -> Border {
        let piece = |first| Outlines { first, count: 1 };
        let unit = |first, length, out| Unit { outlines: piece(first), length, out, ..Unit::default() };
        let knot = Unit { text: Some([5.0, -2.0, 45.0, 30.0]), ..unit(2, 50.0, 0.0) };
        let side = |knots: usize| -> Vec<Step> {
            let units = std::iter::repeat_n(Step::Unit(0), knots);
            units.clone().chain([Step::Unit(1)]).chain(units).collect()
        };
        Border {
            units: Some(Units {
                units: vec![unit(1, 100.0, 0.0), knot],
                rail: piece(3),
                axis_side: 80.0,
                repeat_side: 0.0,
                edge_side: Outlines::default(),
                joint_side: Outlines::default(),
                rows: (0..3).map(|n| Row { top: side(n), bottom: side(n) }).collect(),
                sides: (0..5).map(side).collect(),
            }),
            ..plain()
        }
    }

    #[test]
    fn a_design_with_listed_sides_takes_one_of_them_and_has_no_joints() {
        let b = listed();
        assert_eq!(runs(&b, 0.0).len(), 1, "there is always one");
        let top: Vec<f32> = runs(&b, 1e6).iter().map(|r| r.length).collect();
        assert_eq!(top, [2.0, 4.0, 6.0].map(|k| k * 100.0 - 200.0 + 2.0 * b.axis + 50.0));
        let upright = run_of_at_least(&b, 260.0);
        assert_eq!(upright.length, 2.0 * 80.0 + 4.0 * 100.0 + 50.0 - 2.0 * 100.0, "from the side's own corner");
        let links = upright.links(&b, true);
        let pieces = chain(&b, &links, true, &[]);
        assert_eq!(pieces.iter().map(|p| p.0.first).collect::<Vec<_>>(), [1, 2, 1, 3], "no joint");
        let (mirrored, rail) = (pieces[2].1, pieces[3].1);
        assert_eq!((mirrored.a, mirrored.e), (-1.0, 80.0 + 250.0), "the second half is the mirror of the first");
        assert_eq!((rail.a * BAR_LENGTH, rail.e), (250.0, 80.0));
    }

    #[test]
    fn upright_sides_drawn_apart_have_their_own_repeat_edge_and_joint() {
        let piece = |first| Outlines { first, count: 1 };
        let units = Units {
            axis_side: 60.0,
            repeat_side: 120.0,
            edge_side: piece(7),
            joint_side: piece(8),
            ..Units::default()
        };
        let b = Border { edge: piece(1), joint: piece(2), units: Some(units), ..plain() };
        let across = runs(&b, 2.0 * b.axis + b.repeat);
        assert_eq!(across.last().map(|r| r.length), Some(2.0 * b.axis + b.repeat));
        let upright = run_of_at_least(&b, 200.0);
        assert_eq!(upright.length, 2.0 * 60.0 + 120.0);
        let links = upright.links(&b, true);
        let two = [links.clone(), links].concat();
        assert_eq!(chain(&b, &two, true, &[]).iter().map(|p| p.0.first).collect::<Vec<_>>(), [7, 8, 7]);
        assert_eq!(chain(&b, &two, false, &[]).iter().map(|p| p.0.first).collect::<Vec<_>>(), [1, 2, 1]);
    }
}
