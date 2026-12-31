//! Fewer points for a traced outline. A trace steps along its edge a few print pixels at a time;
//! one curve follows many of those steps within a tolerance no print shows.
use qvp_format::Cmd;
use std::collections::HashMap;

type P = (f64, f64);
fn add(a: P, b: P) -> P {
    (a.0 + b.0, a.1 + b.1)
}
fn sub(a: P, b: P) -> P {
    (a.0 - b.0, a.1 - b.1)
}
fn mul(a: P, k: f64) -> P {
    (a.0 * k, a.1 * k)
}
fn dot(a: P, b: P) -> f64 {
    a.0 * b.0 + a.1 * b.1
}
fn len(a: P) -> f64 {
    a.0.hypot(a.1)
}
fn unit(a: P) -> P {
    let l = len(a);
    if l < 1e-12 {
        (0.0, 0.0)
    } else {
        mul(a, 1.0 / l)
    }
}
fn bez(c: &[P; 4], t: f64) -> P {
    let u = 1.0 - t;
    add(add(mul(c[0], u * u * u), mul(c[1], 3.0 * u * u * t)), add(mul(c[2], 3.0 * u * t * t), mul(c[3], t * t * t)))
}
fn seg_dist(p: P, a: P, b: P) -> f64 {
    let d = sub(b, a);
    let t = (dot(sub(p, a), d) / dot(d, d).max(1e-18)).clamp(0.0, 1.0);
    len(sub(p, add(a, mul(d, t))))
}

/// The turn, in radians, from which a node is a corner and stays one.
/// The turn, in radians, from which a node is a corner and stays one.
const CORNER: f64 = 0.70;

/// One closed or open run of an outline as dense points, `node[i]` being the sample at its
/// `i`th original node.
struct Run {
    pts: Vec<P>,
    node: Vec<usize>,
}

impl Run {
    /// The direction leaving (`ahead`) or arriving at sample `i`, measured over `w` of length.
    fn dir(&self, i: usize, w: f64, ahead: bool) -> P {
        let mut j = i;
        while if ahead { j + 1 < self.pts.len() } else { j > 0 } {
            j = if ahead { j + 1 } else { j - 1 };
            if len(sub(self.pts[j], self.pts[i])) >= w {
                break;
            }
        }
        unit(if ahead { sub(self.pts[j], self.pts[i]) } else { sub(self.pts[i], self.pts[j]) })
    }

    /// One line or cubic over samples `a..=b` with these end directions, when it stays within
    /// `tol` of them.
    fn one(&self, a: usize, b: usize, ta: P, tb: P, tol: f64) -> Option<Option<(P, P)>> {
        let s = &self.pts[a..=b];
        let (p0, p3) = (s[0], s[s.len() - 1]);
        if s.iter().all(|&p| seg_dist(p, p0, p3) <= tol) {
            return Some(None);
        }
        let mut at = Vec::with_capacity(s.len());
        let mut sum = 0.0;
        for (i, &p) in s.iter().enumerate() {
            if i > 0 {
                sum += len(sub(p, s[i - 1]));
            }
            at.push(sum);
        }
        at.iter_mut().for_each(|t| *t /= sum);
        for _ in 0..4 {
            let (mut c00, mut c01, mut c11, mut x0, mut x1) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for (&p, &t) in s.iter().zip(&at) {
                let u = 1.0 - t;
                let a1 = mul(ta, 3.0 * u * u * t);
                let a2 = mul(tb, -3.0 * u * t * t);
                let rest = sub(p, bez(&[p0, p0, p3, p3], t));
                c00 += dot(a1, a1);
                c01 += dot(a1, a2);
                c11 += dot(a2, a2);
                x0 += dot(a1, rest);
                x1 += dot(a2, rest);
            }
            let det = c00 * c11 - c01 * c01;
            let (mut l1, mut l2) = ((x0 * c11 - x1 * c01) / det, (c00 * x1 - c01 * x0) / det);
            if !(l1 > 0.0 && l2 > 0.0 && l1 < sum && l2 < sum) {
                (l1, l2) = (sum / 3.0, sum / 3.0);
            }
            let c = [p0, add(p0, mul(ta, l1)), sub(p3, mul(tb, l2)), p3];
            let worst = s.iter().zip(&at).map(|(&p, &t)| len(sub(p, bez(&c, t)))).fold(0.0, f64::max);
            // and the other way: the curve may not bulge between two samples
            if worst <= tol
                && (1..16).all(|i| {
                    let p = bez(&c, f64::from(i) / 16.0);
                    s.windows(2).any(|w| seg_dist(p, w[0], w[1]) <= tol)
                })
            {
                return Some(Some((c[1], c[2])));
            }
            if worst > 8.0 * tol {
                return None;
            }
            // Newton: each sample's place on the curve
            for (&p, t) in s.iter().zip(at.iter_mut()) {
                let d1 = [mul(sub(c[1], c[0]), 3.0), mul(sub(c[2], c[1]), 3.0), mul(sub(c[3], c[2]), 3.0)];
                let u = 1.0 - *t;
                let q1 = add(add(mul(d1[0], u * u), mul(d1[1], 2.0 * u * *t)), mul(d1[2], *t * *t));
                let q2 = add(mul(sub(d1[1], d1[0]), 2.0 * u), mul(sub(d1[2], d1[1]), 2.0 * *t));
                let e = sub(bez(&c, *t), p);
                let den = dot(q1, q1) + dot(e, q2);
                if den.abs() > 1e-12 {
                    *t = (*t - dot(e, q1) / den).clamp(0.0, 1.0);
                }
            }
        }
        None
    }
}

/// The commands of one contour with as few pieces as stay within `tol` of it.
/// `nodes` are its original points, `segs` what joins each to the next.
fn contour(start: P, segs: &[[P; 3]], straight: &[bool], closed: bool, tol: f64, out: &mut Vec<Seg>) {
    out.push(Seg::Move(start));
    let h = tol * 3.0;
    let mut run = Run { pts: vec![start], node: vec![0] };
    let mut from = start;
    for (s, &line) in segs.iter().zip(straight) {
        let c = if line {
            let d = sub(s[2], from);
            [from, add(from, mul(d, 1.0 / 3.0)), add(from, mul(d, 2.0 / 3.0)), s[2]]
        } else {
            [from, s[0], s[1], s[2]]
        };
        let l = len(sub(c[1], c[0])) + len(sub(c[2], c[1])) + len(sub(c[3], c[2]));
        let n = (l / h).ceil().max(1.0) as usize;
        for i in 1..=n {
            run.pts.push(bez(&c, i as f64 / n as f64));
        }
        run.node.push(run.pts.len() - 1);
        from = s[2];
    }
    if run.node.len() > 1 {
        let w = tol * 6.0;
        let corner = |k: usize| {
            let i = run.node[k];
            let (a, b) = (run.dir(i, w, false), run.dir(i, w, true));
            dot(a, b).clamp(-1.0, 1.0).acos() > CORNER
        };
        let last = run.node.len() - 1;
        let corners: Vec<bool> = (0..=last).map(|k| k == 0 || k == last || corner(k)).collect();
        // the directions at node `k`, the same on both sides of a smooth one
        let dirs = |k: usize, ahead: bool| {
            let i = run.node[k];
            if corners[k] {
                run.dir(i, w, ahead)
            } else {
                unit(add(run.dir(i, w, false), run.dir(i, w, true)))
            }
        };
        let mut k = 0;
        while k < last {
            let stop = (k + 1..=last).find(|&j| corners[j]).unwrap_or(last);
            let fits = |j: usize| run.one(run.node[k], run.node[j], dirs(k, true), dirs(j, false), tol);
            let (mut good, mut best, mut step, mut bad) = (k, None, 1usize, stop + 1);
            while good < stop {
                let j = (k + step).min(stop);
                match fits(j) {
                    Some(f) => (good, best) = (j, Some(f)),
                    None => {
                        bad = j;
                        break;
                    }
                }
                step *= 2;
            }
            while good > k && good + 1 < bad.min(stop + 1) {
                let j = (good + bad) / 2;
                match fits(j) {
                    Some(f) => (good, best) = (j, Some(f)),
                    None => bad = j,
                }
            }
            match best {
                Some(f) => {
                    let end = run.pts[run.node[good]];
                    out.push(f.map_or(Seg::Line(end), |(a, b)| Seg::Cubic(a, b, end)));
                    k = good;
                }
                // not even the next node: the original piece stays
                None => {
                    let s = segs[k];
                    out.push(if straight[k] { Seg::Line(s[2]) } else { Seg::Cubic(s[0], s[1], s[2]) });
                    k += 1;
                }
            }
        }
    }
    if closed {
        out.push(Seg::Close);
    }
}

enum Seg {
    Move(P),
    Line(P),
    Cubic(P, P, P),
    Close,
}

/// `cmds`, in steps of `1 / fine`, as commands in steps of `1 / quant` that stay within `tol`
/// units of them (before rounding).
pub(crate) fn fit(cmds: &[Cmd], fine: f64, quant: f64, tol: f64) -> Vec<Cmd> {
    let p = |x: i32, y: i32| (f64::from(x) / fine, f64::from(y) / fine);
    let mut segs = Vec::new();
    let mut parts: Vec<[P; 3]> = Vec::new();
    let mut straight = Vec::new();
    let (mut start, mut at, mut open) = ((0.0, 0.0), (0.0, 0.0), false);
    let mut flush = |start: P, parts: &mut Vec<[P; 3]>, straight: &mut Vec<bool>, closed: bool| {
        contour(start, parts, straight, closed, tol, &mut segs);
        parts.clear();
        straight.clear();
    };
    for c in cmds {
        match *c {
            Cmd::MoveTo(x, y) => {
                if open {
                    flush(start, &mut parts, &mut straight, false);
                }
                start = p(x, y);
                at = start;
                open = true;
            }
            Cmd::LineTo(x, y) => {
                let e = p(x, y);
                if e != at {
                    parts.push([e, e, e]);
                    straight.push(true);
                    at = e;
                }
            }
            Cmd::QuadTo(x1, y1, x, y) => {
                let (q, e) = (p(x1, y1), p(x, y));
                parts.push([add(at, mul(sub(q, at), 2.0 / 3.0)), add(e, mul(sub(q, e), 2.0 / 3.0)), e]);
                straight.push(false);
                at = e;
            }
            Cmd::CubicTo(x1, y1, x2, y2, x, y) => {
                let s = [p(x1, y1), p(x2, y2), p(x, y)];
                if s.iter().any(|&q| q != at) {
                    parts.push(s);
                    straight.push(false);
                    at = s[2];
                }
            }
            Cmd::Close => {
                if at != start {
                    parts.push([start, start, start]);
                    straight.push(true);
                }
                flush(start, &mut parts, &mut straight, true);
                open = false;
                at = start;
            }
        }
    }
    if open {
        flush(start, &mut parts, &mut straight, false);
    }
    let q = |a: P| ((a.0 * quant).round() as i32, (a.1 * quant).round() as i32);
    let mut out = Vec::with_capacity(segs.len());
    let mut last = (0, 0);
    for s in segs {
        match s {
            Seg::Move(a) => {
                last = q(a);
                out.push(Cmd::MoveTo(last.0, last.1));
            }
            Seg::Line(a) => {
                if q(a) != last {
                    last = q(a);
                    out.push(Cmd::LineTo(last.0, last.1));
                }
            }
            Seg::Cubic(a, b, c) => {
                let ((x1, y1), (x2, y2), e) = (q(a), q(b), q(c));
                out.push(Cmd::CubicTo(x1, y1, x2, y2, e.0, e.1));
                last = e;
            }
            Seg::Close => out.push(Cmd::Close),
        }
    }
    out
}

/// How far apart, in asset units, two outlines may be and still be the same one in a mirror.
const SAME: f64 = 0.03;

/// Points along every contour of `cmds`, in units, no further apart than `SAME`, and the contours.
fn trace(cmds: &[Cmd], quant: f64, mirror: Option<f64>) -> (usize, Vec<P>) {
    let p = |x: i32, y: i32| {
        let x = f64::from(x) / quant;
        (mirror.map_or(x, |m| m - x), f64::from(y) / quant)
    };
    let (mut pts, mut n) = (Vec::new(), 0);
    let (mut at, mut start) = ((0.0, 0.0), (0.0, 0.0));
    let walk = |at: P, c: [P; 3], pts: &mut Vec<P>| {
        let l = len(sub(c[0], at)) + len(sub(c[1], c[0])) + len(sub(c[2], c[1]));
        let k = (l / SAME * 4.0).ceil().max(1.0) as usize;
        pts.extend((0..=k).map(|i| bez(&[at, c[0], c[1], c[2]], i as f64 / k as f64)));
    };
    let line = |a: P, b: P| [add(a, mul(sub(b, a), 1.0 / 3.0)), add(a, mul(sub(b, a), 2.0 / 3.0)), b];
    for c in cmds {
        match *c {
            Cmd::MoveTo(x, y) => {
                at = p(x, y);
                start = at;
                n += 1;
            }
            Cmd::LineTo(x, y) => {
                let e = p(x, y);
                walk(at, line(at, e), &mut pts);
                at = e;
            }
            Cmd::QuadTo(a, b, x, y) => {
                let (q, e) = (p(a, b), p(x, y));
                walk(at, [add(at, mul(sub(q, at), 2.0 / 3.0)), add(e, mul(sub(q, e), 2.0 / 3.0)), e], &mut pts);
                at = e;
            }
            Cmd::CubicTo(a, b, c, d, x, y) => {
                let s = [p(a, b), p(c, d), p(x, y)];
                walk(at, s, &mut pts);
                at = s[2];
            }
            Cmd::Close => {
                walk(at, line(at, start), &mut pts);
                at = start;
            }
        }
    }
    (n, pts)
}

/// True when `b` draws what `a` draws in the mirror `x -> axis - x`: as many contours, and every
/// point of each within `SAME` of the other.
pub(crate) fn is_mirror(a: &[Cmd], b: &[Cmd], quant: f64, axis: f64) -> bool {
    let ((na, a), (nb, b)) = (trace(a, quant, Some(axis)), trace(b, quant, None));
    if na != nb {
        return false;
    }
    let cell = |p: P| ((p.0 / SAME).floor() as i64, (p.1 / SAME).floor() as i64);
    let within = |from: &[P], to: &[P]| {
        let mut grid: HashMap<(i64, i64), Vec<P>> = HashMap::new();
        to.iter().for_each(|&p| grid.entry(cell(p)).or_default().push(p));
        from.iter().all(|&p| {
            let (x, y) = cell(p);
            (x - 1..=x + 1).any(|i| {
                (y - 1..=y + 1).any(|j| grid.get(&(i, j)).is_some_and(|c| c.iter().any(|&q| len(sub(p, q)) <= SAME)))
            })
        })
    };
    within(&a, &b) && within(&b, &a)
}

/// The same commands with every coordinate times `by`, rounded.
pub(crate) fn rounded(cmds: &[Cmd], by: f64) -> Vec<Cmd> {
    let at = |v: i32| (f64::from(v) * by).round() as i32;
    let one = |c: &Cmd| match *c {
        Cmd::MoveTo(x, y) => Cmd::MoveTo(at(x), at(y)),
        Cmd::LineTo(x, y) => Cmd::LineTo(at(x), at(y)),
        Cmd::QuadTo(a, b, x, y) => Cmd::QuadTo(at(a), at(b), at(x), at(y)),
        Cmd::CubicTo(a, b, c, d, x, y) => Cmd::CubicTo(at(a), at(b), at(c), at(d), at(x), at(y)),
        Cmd::Close => Cmd::Close,
    };
    cmds.iter().map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A circle of radius 10 about (20, 20), traced in 400 steps of one thousandth.
    fn circle(cx: f64) -> Vec<Cmd> {
        let at = |i: i32| {
            let a = f64::from(i) * std::f64::consts::TAU / 400.0;
            (((cx + 10.0 * a.cos()) * 1000.0).round() as i32, ((20.0 + 10.0 * a.sin()) * 1000.0).round() as i32)
        };
        let mut c = vec![Cmd::MoveTo(at(0).0, at(0).1)];
        c.extend((1..400).map(|i| Cmd::LineTo(at(i).0, at(i).1)));
        c.push(Cmd::Close);
        c
    }

    #[test]
    fn a_traced_circle_becomes_a_few_curves_within_the_tolerance() {
        let thinned = fit(&circle(20.0), 1000.0, 1000.0, 0.006);
        assert!(thinned.len() < 40, "{} commands", thinned.len());
        let (n, pts) = trace(&thinned, 1000.0, None);
        assert_eq!(n, 1);
        for p in pts {
            let off = (len(sub(p, (20.0, 20.0))) - 10.0).abs();
            assert!(off <= 0.008, "{off}");
        }
    }

    #[test]
    fn a_corner_stays() {
        let square = [
            Cmd::MoveTo(0, 0),
            Cmd::LineTo(5000, 0),
            Cmd::LineTo(10000, 0),
            Cmd::LineTo(10000, 10000),
            Cmd::LineTo(0, 10000),
            Cmd::Close,
        ];
        let got = fit(&square, 1000.0, 100.0, 0.006);
        assert!(got.contains(&Cmd::LineTo(1000, 0)) && got.contains(&Cmd::LineTo(1000, 1000)), "{got:?}");
        assert!(!got.iter().any(|c| matches!(c, Cmd::CubicTo(..))), "{got:?}");
    }

    #[test]
    fn a_mirrored_outline_is_known() {
        assert!(is_mirror(&circle(20.0), &circle(60.0), 1000.0, 80.0));
        assert!(!is_mirror(&circle(20.0), &circle(60.1), 1000.0, 80.0));
    }
}
