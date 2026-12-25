//! A page border, put together from the pieces of its design ([`Border`]).
//!
//! A design is drawn for the page of one mushaf and goes around a page of any shape. The
//! ornament never changes: a side is a whole number of repeats between two corners, both
//! directions use one scale, and the second half of a side mirrors the first. Three things
//! change: the number of repeats, the size of a unit of the design, and the air around the
//! text. The solver looks for the counts that move the last two least.
//!
//! Lengths are in units of the design: along a side from the page's corner, and into the
//! page, both from the outer line. A length in page units says so.
use crate::dress::Tf;
use qvp_format::ornaments::{Border, Outlines, PLAQUE_BAR};

/// One link of a side, between its two corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Link {
    Edge,
    EdgeShort,
    /// A plaque of this length.
    Plaque(f32),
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
}

/// The text a border goes around, in page units, and what the page asks of the border.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Text {
    pub w: f32,
    pub h: f32,
    /// The air wanted between the text and the border.
    pub gap: f32,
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
/// A side of more links than this is no pattern but a damaged file.
const MOST_LINKS: u32 = 240;

/// A side of plain links: `count` long edges and `short` short ones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Run {
    pub length: f32,
    count: u32,
    short: u32,
}

impl Run {
    /// The links from left to right. The short edges stand in even places: in the middle of an
    /// even number of long ones, or at both ends of an odd number.
    pub fn links(&self) -> Vec<Link> {
        let of = |link: Link, n: u32| std::iter::repeat_n(link, n as usize);
        let (count, short) = (self.count, self.short);
        if count.is_multiple_of(2) {
            of(Link::Edge, count / 2).chain(of(Link::EdgeShort, short)).chain(of(Link::Edge, count / 2)).collect()
        } else {
            of(Link::EdgeShort, short / 2).chain(of(Link::Edge, count)).chain(of(Link::EdgeShort, short / 2)).collect()
        }
    }
}

/// How far a side takes from one link to the next.
fn step(b: &Border, link: Link) -> f32 {
    match link {
        Link::Edge => b.repeat,
        Link::EdgeShort => b.repeat_short,
        Link::Plaque(length) => length,
    }
}

/// How far a side of these links stands out over the outer line.
pub(crate) fn outset(b: &Border, links: &[Link]) -> f32 {
    let plaque = links.iter().any(|l| matches!(l, Link::Plaque(_)));
    b.plaque.as_ref().filter(|_| plaque).map_or(b.outset, |p| p.outset.max(b.outset))
}

/// Every plain side up to a length, the shortest first. There is always one, however short
/// the length is.
pub(crate) fn runs(b: &Border, longest: f32) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for short in 0..=if b.repeat_short > 0.0 { 3 } else { 0 } {
        for count in 0..=MOST_LINKS {
            let length = 2.0 * b.axis + count as f32 * b.repeat + short as f32 * b.repeat_short;
            if length > longest && count + short >= 2 {
                break;
            }
            // An odd short edge among an odd number of long ones has no place that looks the
            // same from both ends.
            if count + short > 0 && !(count % 2 == 1 && short % 2 == 1) {
                let shorter = |r: &Run| (r.length, r.count + r.short) < (length, count + short);
                out.insert(out.partition_point(shorter), Run { length, count, short });
            }
        }
    }
    out
}

/// The shortest plain side of at least this length.
pub(crate) fn run_of_at_least(b: &Border, length: f32) -> Run {
    let longest = length + b.repeat.max(b.repeat_short);
    let all = runs(b, longest);
    all.iter().find(|r| r.length >= length).or(all.last()).copied().unwrap_or(Run { length, count: 1, short: 0 })
}

/// A side of an exact length with one plaque in its middle, or two at its ends, and how far
/// the plaques are from the length wanted. `None` when no plaque fits.
fn with_plaques(b: &Border, length: f32, count: u32, wanted: f32) -> Option<(f32, Vec<Link>)> {
    let least = b.plaque.as_ref()?.least;
    let room = length - 2.0 * b.axis;
    let mut best: Option<(f32, Vec<Link>)> = None;
    let bare = Run { length: 2.0 * b.axis, count: 0, short: 0 };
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
        let (row, plaque) = (run.links(), [Link::Plaque(size)]);
        let links = if count == 2 {
            [&plaque[..], &row, &plaque].concat()
        } else {
            let back: Vec<Link> = row.iter().rev().copied().collect();
            [&row[..], &plaque, &back].concat()
        };
        best = Some((price, links));
    }
    best
}

/// The top and the bottom side of a border `width` wide, and how far their plaques are from
/// the lengths wanted. `plain` is the side without plaques.
fn rows(b: &Border, width: f32, plain: &Run, plaques: (u32, u32)) -> Option<(f32, Vec<Link>, Vec<Link>)> {
    let row = |count: u32, wanted: f32| match count {
        0 => Some((0.0, plain.links())),
        _ => with_plaques(b, width, count, wanted),
    };
    let (name, number) = b.plaque.as_ref().map_or((0.0, 0.0), |p| (p.name, p.number));
    let (top, bottom) = (row(plaques.0, name)?, row(plaques.1, number)?);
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

/// The border that goes around a page of a fixed size best: a printed page, whose lines
/// stay where they are. What the counts leave over is air between the text and the border,
/// shared as evenly as the counts allow.
pub(crate) fn around(b: &Border, text: &Text) -> Fit {
    let plaques = plaques_of(b, text.plaques);
    let band = 2.0 * b.inset;
    let gap = text.gap.max(text.least.0);
    let (want_w, want_h) = (text.w + 2.0 * gap, text.h + 2.0 * gap);
    let air = |opening: f32, size: f32, unit: f32| (opening * unit - size) / 2.0;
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
                pull(across - down, text.w - text.h);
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
            + ((y - gap) / AIR).powi(2)
            + ((x - y) / AIR).powi(2)
    };
    let mut best = Best::new();
    let across = runs(b, REACH * want_w / text.unit + band);
    for upright in runs(b, REACH * want_h / text.unit + band) {
        let down = upright.length - band;
        if down <= 0.0 {
            continue;
        }
        let mut consider = |unit: f32, width: f32, plain: &Run, x: f32| {
            best.consider(price(unit, x, air(down, text.h, unit)), || {
                let (extra, top, bottom) = rows(b, width, plain, plaques)?;
                let sides = Sides { top, bottom, upright: upright.links() };
                Some((extra, Fit { sides, unit, width, height: upright.length }))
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
    let gap = text.gap.max(text.least.0);
    let want_w = text.w + 2.0 * gap;
    let (over, under) = (row_outset(b, plaques.0), row_outset(b, plaques.1));
    let beside = 2.0 * b.outset;
    let mut best = Best::new();
    let across = runs(b, REACH * want_w / text.unit + band);
    let tallest = REACH * space.shape * (want_w + (band + beside) * text.unit + space.beside) / text.unit;
    for upright in runs(b, tallest) {
        let mut consider = |unit: f32, width: f32, plain: &Run| {
            if unit > BIGGEST * text.unit || (upright.length - band) * unit - 2.0 * gap < text.h {
                return;
            }
            let wide = (width + beside) * unit + space.beside;
            let tall = (upright.length + over + under) * unit + space.above + space.below;
            let shape = tall / wide / space.shape;
            let blank = 1.0 - shape.min(1.0 / shape);
            if shape > 1.0 && blank > BLANK_BESIDE {
                return;
            }
            let price = (blank / BLANK).powi(2) + ((unit / text.unit).ln() / SIZE).powi(2);
            best.consider(price, || {
                let (extra, top, bottom) = rows(b, width, plain, plaques)?;
                let sides = Sides { top, bottom, upright: upright.links() };
                Some((extra, Fit { sides, unit, width, height: upright.length }))
            })
        };
        if plaques.0 > 0 && plaques.1 > 0 {
            // Both rows take any length, so one unit fills the box to its edges.
            let left = space.shape * (want_w + space.beside) - space.above - space.below;
            let unit = left / (upright.length + over + under - space.shape * (band + beside));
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
    let run = runs(b, 0.0).last().copied().unwrap_or(Run { length: 2.0 * b.axis + b.repeat, count: 1, short: 0 });
    let opening = (run.length - 2.0 * b.inset).max(run.length * 0.1);
    let unit = (text.w.max(text.h) + 2.0 * text.gap).max(1.0) / opening;
    let sides = Sides { top: run.links(), bottom: run.links(), upright: run.links() };
    Fit { sides, unit, width: run.length, height: run.length }
}

impl Fit {
    /// How far the artwork stands out over the outer line in page units: left, top, right,
    /// bottom.
    pub fn outsets(&self, b: &Border) -> [f32; 4] {
        let side = outset(b, &self.sides.upright) * self.unit;
        [side, outset(b, &self.sides.top) * self.unit, side, outset(b, &self.sides.bottom) * self.unit]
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
        for (links, side) in [
            (&sides.top, flip(0.0, 0.0)),
            (&sides.bottom, flip(0.0, h)),
            (&sides.upright, left),
            (&sides.upright, right),
        ] {
            out.extend(chain(b, links).into_iter().map(|(piece, along)| (piece, side.then(&along))));
        }
        out
    }

    /// The free space in every plaque of the top side, left to right, and of the bottom side:
    /// `x0, y0, x1, y1` from the corner of the outer line.
    pub fn plaques(&self, b: &Border) -> (Vec<[f32; 4]>, Vec<[f32; 4]>) {
        let Some(p) = &b.plaque else { return (vec![], vec![]) };
        let [ends, y0, y1] = p.text;
        let places = |links: &[Link], y: [f32; 2]| {
            let mut at = b.axis;
            let mut out = Vec::new();
            for &link in links {
                if let Link::Plaque(length) = link {
                    out.push([at + ends, y[0], at + length - ends, y[1]]);
                }
                at += step(b, link);
            }
            out
        };
        (places(&self.sides.top, [y0, y1]), places(&self.sides.bottom, [self.height - y1, self.height - y0]))
    }
}

/// The pieces between the two corners of a side, and where each goes along it.
///
/// The second half of a side is the mirror image of the first, so vines that cross over and
/// under do it the same way on both sides. Only the bar in the middle of a plaque is ever
/// stretched: it is a run of straight lines.
fn chain(b: &Border, links: &[Link]) -> Vec<(Outlines, Tf)> {
    let along = |piece: Outlines, at: f32, by: f32| (piece, Tf { a: by, e: at, ..Tf::IDENTITY });
    let mut out = Vec::with_capacity(links.len() * 2 + 4);
    let mut at = b.axis;
    let count = links.len();
    for (i, &link) in links.iter().enumerate() {
        let (length, mirrored) = (step(b, link), 2 * i + 1 > count);
        match (link, &b.plaque) {
            (Link::Plaque(_), Some(p)) => {
                out.push(along(p.start, at, 1.0));
                out.push(along(p.start, at + length, -1.0));
                out.push(along(p.bar, at + p.end, (length - 2.0 * p.end) / PLAQUE_BAR));
            }
            _ => {
                let piece = if link == Link::EdgeShort { b.edge_short } else { b.edge };
                out.push(if mirrored { along(piece, at + length, -1.0) } else { along(piece, at, 1.0) });
            }
        }
        at += length;
        if i + 1 < count {
            out.push(along(b.joint, at, if 2 * (i + 1) > count { -1.0 } else { 1.0 }));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use qvp_format::ornaments::Plaque;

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
    const PAGE: Text = Text { w: 325.5, h: 535.0, gap: 12.0, least: (4.8, 4.8), unit: 0.3294, plaques: (0, 0) };

    fn length(b: &Border, links: &[Link]) -> f32 {
        2.0 * b.axis + links.iter().map(|&l| step(b, l)).sum::<f32>()
    }

    #[test]
    fn a_side_looks_the_same_from_both_ends() {
        let b = with_plaque();
        for run in runs(&b, 4000.0) {
            let links = run.links();
            assert!(!links.is_empty());
            assert!(links.iter().eq(links.iter().rev()), "{links:?}");
            assert!((length(&b, &links) - run.length).abs() < 1e-2);
        }
        let plain = plain();
        assert_eq!(runs(&plain, 0.0).len(), 1, "one edge, however short the side");
        assert!(runs(&plain, 3000.0).windows(2).all(|r| r[0].length < r[1].length));
    }

    #[test]
    fn a_run_of_at_least_a_length_is_the_shortest_one() {
        let b = plain();
        let run = run_of_at_least(&b, 2000.0);
        assert!(run.length >= 2000.0 && run.length - b.repeat < 2000.0, "{run:?}");
        assert_eq!(run_of_at_least(&b, 1.0).links(), [Link::Edge]);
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
}
