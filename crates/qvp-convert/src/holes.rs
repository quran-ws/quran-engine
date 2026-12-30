//! The holes of an ink silhouette.
//!
//! A traced drawing can have its ink as one silhouette with the light fields lying on it. Line art
//! keeps the silhouette and not the fields, so the fields named in `holes.line` are cut out of it:
//! as `recolored` in `qa/frame/build.py` of `quran-ws/quran-assets` does.
use qvp_format::Cmd;

type Point = (i32, i32);

/// A run of segments from one point: each is its control points and its end.
struct Sub {
    from: Point,
    segments: Vec<Vec<Point>>,
    closed: bool,
}

fn split(cmds: &[Cmd]) -> Vec<Sub> {
    let mut out: Vec<Sub> = Vec::new();
    let mut start = (0, 0);
    for c in cmds {
        let segment = match *c {
            Cmd::MoveTo(x, y) => {
                start = (x, y);
                out.push(Sub { from: start, segments: vec![], closed: false });
                continue;
            }
            Cmd::Close => {
                if let Some(s) = out.last_mut() {
                    s.closed = true;
                }
                continue;
            }
            Cmd::LineTo(x, y) => vec![(x, y)],
            Cmd::QuadTo(a, b, x, y) => vec![(a, b), (x, y)],
            Cmd::CubicTo(a, b, c, d, x, y) => vec![(a, b), (c, d), (x, y)],
        };
        // a segment after a close starts where the closed run did
        if out.last().is_none_or(|s| s.closed) {
            out.push(Sub { from: start, segments: vec![], closed: false });
        }
        if let Some(s) = out.last_mut() {
            s.segments.push(segment);
        }
    }
    out
}

/// The signed area of a run, its curves taken by their ends.
fn area(s: &Sub) -> f64 {
    let points: Vec<Point> =
        std::iter::once(s.from).chain(s.segments.iter().filter_map(|g| g.last().copied())).collect();
    let next = points.iter().cycle().skip(1);
    points.iter().zip(next).map(|(a, b)| f64::from(a.0) * f64::from(b.1) - f64::from(b.0) * f64::from(a.1)).sum()
}

fn emit(out: &mut Vec<Cmd>, s: &Sub, turned: bool) {
    let mut points: Vec<Point> = std::iter::once(s.from).chain(s.segments.iter().flatten().copied()).collect();
    let mut sizes: Vec<usize> = s.segments.iter().map(Vec::len).collect();
    if turned {
        points.reverse();
        sizes.reverse();
    }
    let mut at = points.into_iter();
    let Some(from) = at.next() else { return };
    out.push(Cmd::MoveTo(from.0, from.1));
    for n in sizes {
        let p: Vec<Point> = at.by_ref().take(n).collect();
        out.push(match p[..] {
            [a] => Cmd::LineTo(a.0, a.1),
            [a, b] => Cmd::QuadTo(a.0, a.1, b.0, b.1),
            [a, b, c] => Cmd::CubicTo(a.0, a.1, b.0, b.1, c.0, c.1),
            _ => continue,
        });
    }
    if s.closed {
        out.push(Cmd::Close);
    }
}

/// `shape` with the runs of `holes` cut out of it: those run the other way round than the
/// biggest run of the shape, so the nonzero rule leaves them open.
pub(crate) fn holed(shape: &[Cmd], holes: &[Vec<Cmd>]) -> Vec<Cmd> {
    let way = split(shape).iter().map(area).fold(0.0, |big: f64, a| if a.abs() > big.abs() { a } else { big });
    let mut out = shape.to_vec();
    for hole in holes.iter().flat_map(|h| split(h)) {
        let turned = area(&hole) * way > 0.0;
        emit(&mut out, &hole, turned);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hole_runs_the_other_way_round_than_its_shape() {
        use Cmd::{Close, LineTo, MoveTo};
        let square = |a: i32, b: i32| vec![MoveTo(a, a), LineTo(b, a), LineTo(b, b), LineTo(a, b), Close];
        let cut = holed(&square(0, 10), &[square(2, 4)]);
        assert_eq!(cut[..5], square(0, 10)[..]);
        assert_eq!(cut[5..], [MoveTo(2, 4), LineTo(4, 4), LineTo(4, 2), LineTo(2, 2), Close]);
        let back = split(&cut[5..]).iter().map(area).sum::<f64>();
        assert!(back < 0.0);
    }
}
