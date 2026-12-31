//! The air between two rows: what a laid-out page draws on one row never touches what it
//! draws on a row above, in any column.
//!
//! The rows are placed by the boxes of their words. A medallion, a sign or a banner is no word,
//! so this pass reads the ink itself: how high and how low every path reaches, column by
//! column. Where two rows come nearer than [`ROW_AIR`], the lower row and every row after it
//! move down by what is missing.
use crate::{defaults, Page, Placement};
use qvp_format::{OP_CLOSE, OP_CUBIC, OP_LINE, OP_MOVE, OP_QUAD};

/// The least air a reflowed page or a passage leaves between the ink of two rows, in page
/// units.
pub(crate) const ROW_AIR: f64 = 1.0;
/// The width of a column, in page units.
const COLUMN: f32 = ROW_AIR as f32 / 2.0;
/// The columns a path may span: far past any page.
const MAX_COLUMNS: i32 = 1 << 16;

/// How high and how low a path reaches in every column it covers: (top, bottom), y downward.
pub(crate) struct Columns {
    first: i32,
    spans: Vec<(f32, f32)>,
}

const EMPTY: (f32, f32) = (f32::INFINITY, f32::NEG_INFINITY);

fn column(x: f32) -> i32 {
    ((x / COLUMN).floor() as i32).clamp(-MAX_COLUMNS, MAX_COLUMNS)
}

/// Add a straight run of an outline: its ends, and where it crosses each column boundary, into
/// the columns on both sides.
fn segment(a: (f32, f32), b: (f32, f32), points: &mut Vec<(i32, f32)>) {
    points.push((column(a.0), a.1));
    points.push((column(b.0), b.1));
    let (left, right) = (a.0.min(b.0), a.0.max(b.0));
    for edge in column(left) + 1..=column(right) {
        let x = edge as f32 * COLUMN;
        let y = a.1 + (b.1 - a.1) * ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
        points.push((edge - 1, y));
        points.push((edge, y));
    }
}

/// The columns of every path of the page.
pub(crate) fn columns(page: &Page) -> Vec<Columns> {
    let geom = page.geometry();
    let (ops, pts) = (&geom.ops, &geom.pts);
    let mut points = Vec::new();
    geom.table
        .iter()
        .map(|g| {
            points.clear();
            let (mut k, mut here, mut start) = (g.pt_start as usize, (0.0f32, 0.0f32), (0.0f32, 0.0f32));
            let at = |k: usize| (pts[k], pts[k + 1]);
            for oi in g.op_start..g.op_start + g.op_count {
                match ops[oi as usize] {
                    OP_MOVE => {
                        here = at(k);
                        start = here;
                        points.push((column(here.0), here.1));
                        k += 2;
                    }
                    OP_LINE => {
                        let to = at(k);
                        segment(here, to, &mut points);
                        here = to;
                        k += 2;
                    }
                    op @ (OP_QUAD | OP_CUBIC) => {
                        let n = if op == OP_QUAD { 2 } else { 3 };
                        let mut prev = here;
                        for i in 1..=defaults::CURVE_STEPS {
                            let t = i as f32 / defaults::CURVE_STEPS as f32;
                            let u = 1.0 - t;
                            let p = if n == 2 {
                                let (c, to) = (at(k), at(k + 2));
                                (
                                    u * u * here.0 + 2.0 * u * t * c.0 + t * t * to.0,
                                    u * u * here.1 + 2.0 * u * t * c.1 + t * t * to.1,
                                )
                            } else {
                                let (c1, c2, to) = (at(k), at(k + 2), at(k + 4));
                                (
                                    u * u * u * here.0
                                        + 3.0 * u * u * t * c1.0
                                        + 3.0 * u * t * t * c2.0
                                        + t * t * t * to.0,
                                    u * u * u * here.1
                                        + 3.0 * u * u * t * c1.1
                                        + 3.0 * u * t * t * c2.1
                                        + t * t * t * to.1,
                                )
                            };
                            segment(prev, p, &mut points);
                            prev = p;
                        }
                        here = at(k + 2 * (n - 1));
                        k += 2 * n;
                    }
                    OP_CLOSE => {
                        segment(here, start, &mut points);
                        here = start;
                    }
                    _ => {}
                }
            }
            let first = points.iter().map(|p| p.0).min().unwrap_or(0);
            let last = points.iter().map(|p| p.0).max().unwrap_or(-1);
            let mut spans = vec![EMPTY; (last - first + 1).max(0) as usize];
            for &(c, y) in &points {
                let s = &mut spans[(c - first) as usize];
                *s = (s.0.min(y), s.1.max(y));
            }
            Columns { first, spans }
        })
        .collect()
}

/// How far each row has to move down so that its ink keeps [`ROW_AIR`] from everything above
/// it. `rows` holds what each row draws, a path and where it is placed. A row moves with every
/// row after it, so only the gap that was too narrow opens.
pub(crate) fn open_rows(columns: &[Columns], rows: &[Vec<(u32, Placement)>]) -> Vec<f32> {
    let air = ROW_AIR as f32;
    let reach = (air / COLUMN).ceil() as i32;
    // the columns a placed path covers, each with its (top, bottom)
    let placed = |&(path, p): &(u32, Placement)| {
        let c = &columns[path as usize];
        c.spans.iter().enumerate().filter(|(_, s)| s.0 <= s.1).map(move |(i, &(top, bottom))| {
            let x = (c.first + i as i32) as f32 * COLUMN;
            let (a, b) = (p.kx * x + p.dx, p.kx * (x + COLUMN) + p.dx);
            (column(a.min(b))..=column(a.max(b)), p.ky * top + p.dy, p.ky * bottom + p.dy)
        })
    };
    let (mut low, mut high) = (i32::MAX, i32::MIN);
    for (at, _, _) in rows.iter().flatten().flat_map(placed) {
        (low, high) = (low.min(*at.start()), high.max(*at.end()));
    }
    // the lowest ink of the rows above, column by column
    let mut above = vec![f32::NEG_INFINITY; if low > high { 0 } else { (high - low + 1) as usize }];
    let mut shift = 0.0f32;
    rows.iter()
        .map(|row| {
            let mut missing = 0.0f32;
            for (at, top, _) in row.iter().flat_map(placed) {
                let from = (at.start() - reach - low).max(0) as usize;
                let to = ((at.end() + reach - low) as usize).min(above.len() - 1);
                let lowest = above[from..=to].iter().copied().fold(f32::NEG_INFINITY, f32::max);
                missing = missing.max(lowest + air - (top + shift));
            }
            shift += missing;
            for (at, _, bottom) in row.iter().flat_map(placed) {
                for c in at {
                    let a = &mut above[(c - low) as usize];
                    *a = a.max(bottom + shift);
                }
            }
            shift
        })
        .collect()
}
