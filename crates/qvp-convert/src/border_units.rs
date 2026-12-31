//! The pieces of a page frame that has pieces of its own, and the sides it is made in.
//!
//! The rules are those of `qa/frame/border.py` in `quran-ws/quran-assets`. They are worked out
//! here, so that the engine only has to take the side that fits.
use crate::json::Json;
use qvp_format::ornaments::{Row, Step};

/// The middle piece of the top, of an upright side and of the bottom of a frame with a `run`.
const MID: [&str; 3] = ["mid", "mid-side", "mid-bottom"];
const TOP: usize = 0;
const SIDE: usize = 1;
const BOTTOM: usize = 2;
const HALF: [&str; 3] = ["top", "side", "bottom"];
/// The longest side listed, against the printed one: longer than any screen asks for.
const LONGEST: f64 = 6.0;
const MOST_LINKS: usize = 400;

/// The pieces that have a length of their own, by name, in the order a [`Step::Unit`] counts.
pub(crate) struct Names(pub Vec<(String, f32)>);

impl Names {
    fn step(&self, name: &str) -> Result<Step, String> {
        let i = self.0.iter().position(|(n, _)| n == name);
        let i = i.ok_or_else(|| format!("{name:?} is a link with no length"))?;
        u8::try_from(i).map(Step::Unit).map_err(|_| "too many pieces".to_owned())
    }
    fn length(&self, name: &str) -> Result<f64, String> {
        let found = self.0.iter().find(|(n, _)| n == name);
        found.map(|(_, l)| f64::from(*l)).ok_or_else(|| format!("{name:?} is a link with no length"))
    }
    /// The names of `lengths`, or of `run.steps`, and their lengths.
    pub fn of(object: &Json) -> Result<Names, String> {
        let entry = |(name, v): (&String, &Json)| {
            let l = v.num().filter(|l| *l > 0.0).ok_or_else(|| format!("{name} has no length"))?;
            Ok((name.clone(), l as f32))
        };
        object.obj().ok_or("lengths are not a map")?.iter().map(entry).collect::<Result<_, String>>().map(Names)
    }
}

fn names(list: Option<&Json>) -> Vec<String> {
    list.map(Json::arr).unwrap_or(&[]).iter().filter_map(Json::str).map(str::to_owned).collect()
}

/// One side of a `run`: its links by name, and how long it is.
struct Side {
    length: f64,
    links: Vec<String>,
}

/// The corner to the first link of this side: the upright sides have a corner of their own.
fn start(links: &[String], axis: f64, axis_side: f64) -> f64 {
    if links.iter().any(|l| l == MID[SIDE]) {
        axis_side
    } else {
        axis
    }
}

/// Every side of a `run` of one kind up to `longest`, the shortest first: the print's units, some
/// of them left out in the order of `drop`, or the spare unit repeated. `even` names a single
/// knot that goes before the spare one, so that a side also grows by one knot.
fn variants(run: &Json, names_of: &Names, which: usize, longest: f64, axis: f64) -> Result<Vec<Side>, String> {
    let which = if which == BOTTOM && run.get("bottom").is_none() { TOP } else { which };
    let half = HALF[which];
    let units = names(run.get(half));
    let spare = run.path("spare").map(|s| s.s(half)).unwrap_or("").to_owned();
    if units.is_empty() || spare.is_empty() {
        return Err(format!("run has no {half} or no spare for it"));
    }
    let axis_side = run.f("axis_side").ok_or("run has no axis_side")?;
    let length = |links: &[String]| -> Result<f64, String> {
        links.iter().try_fold(2.0 * start(links, axis, axis_side), |sum, l| Ok(sum + names_of.length(l)?))
    };
    let whole = |half: &[String], middle: &[&str]| -> Vec<String> {
        let back = half.iter().rev().cloned();
        half.iter().cloned().chain(middle.iter().map(|m| (*m).to_owned())).chain(back).collect()
    };
    let mut halves = vec![units.clone()];
    for unit in names(run.path("drop").and_then(|d| d.get(half))) {
        // one entry drops one unit, the outermost of that name
        let mut shorter = halves.last().cloned().unwrap_or_default();
        let at = shorter.iter().rposition(|u| *u == unit).ok_or_else(|| format!("drop names {unit:?} too often"))?;
        shorter.remove(at);
        halves.push(shorter);
    }
    let after = run.path("after").map(|a| a.s(half)).unwrap_or("");
    let at = match units.iter().position(|u| u == if after.is_empty() { &spare } else { after }) {
        Some(i) => i + usize::from(!after.is_empty()),
        None => return Err(format!("run.{half} has no unit to repeat the spare one at")),
    };
    for more in 1.. {
        let mut longer = units[..at].to_vec();
        longer.extend(std::iter::repeat_n(spare.clone(), more));
        longer.extend_from_slice(&units[at..]);
        let done = length(&whole(&longer, &[MID[which]]))? > longest || 2 * longer.len() > MOST_LINKS;
        halves.push(longer);
        if done {
            break;
        }
    }
    let mut sides: Vec<Vec<String>> = halves.iter().map(|h| whole(h, &[MID[which]])).collect();
    if let Some(even) = run.path("even").map(|e| e.s(half)).filter(|e| !e.is_empty()) {
        sides.extend(halves.iter().map(|h| whole(h, &[even, &spare])));
    }
    let mut out: Vec<Side> =
        sides.into_iter().map(|links| Ok(Side { length: length(&links)?, links })).collect::<Result<_, String>>()?;
    out.sort_by(|a, b| a.length.total_cmp(&b.length).then(a.links.len().cmp(&b.links.len())));
    Ok(out)
}

fn steps(links: &[String], names_of: &Names) -> Result<Vec<Step>, String> {
    links.iter().map(|l| names_of.step(l)).collect()
}

/// The rows and the upright sides of a frame with a `run`. A bottom with units of its own goes
/// with the top that is as long as it.
pub(crate) fn run_sides(s: &Json, names_of: &Names, axis: f64) -> Result<(Vec<Row>, Vec<Vec<Step>>), String> {
    let run = s.get("run").ok_or("no run")?;
    let printed = |half: &str| -> Result<f64, String> {
        let links = names(s.path("printed").and_then(|p| p.get(half)));
        let axis_side = run.f("axis_side").ok_or("run has no axis_side")?;
        links.iter().try_fold(2.0 * start(&links, axis, axis_side), |sum, l| Ok(sum + names_of.length(l)?))
    };
    let longest = LONGEST * printed("top")?.max(printed("side")?);
    let mut rows = Vec::new();
    for top in variants(run, names_of, TOP, longest, axis)? {
        let bottom = if run.get("bottom").is_none() {
            Some(top.links.clone())
        } else {
            let below = variants(run, names_of, BOTTOM, top.length + 1.0, axis)?;
            below.into_iter().find(|b| (b.length - top.length).abs() < 0.5).map(|b| b.links)
        };
        if let Some(bottom) = bottom {
            rows.push(Row { top: steps(&top.links, names_of)?, bottom: steps(&bottom, names_of)? });
        }
    }
    let uprights = variants(run, names_of, SIDE, longest, axis)?;
    let sides = uprights.iter().map(|u| steps(&u.links, names_of)).collect::<Result<_, _>>()?;
    Ok((rows, sides))
}

/// One link of the printed page of a frame with `lengths`.
pub(crate) fn printed_step(link: &Json, names_of: &Names) -> Result<Step, String> {
    match link.str() {
        Some("edge") => Ok(Step::Edge),
        Some("edge-short") => Ok(Step::EdgeShort),
        Some(name) => names_of.step(name),
        None => link.f("plaque").map(|v| Step::Plaque(v as f32)).ok_or_else(|| "a printed link is not read".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUN: &str = r##"{"run":{"top":["u"],"side":["s","t","t"],"spare":{"top":"v","side":"t"},"after":{"top":"u"},
        "drop":{"side":["t","t"]},"even":{"top":"e"},"axis_side":30,
        "steps":{"u":100,"v":40,"e":10,"mid":50,"s":20,"t":15,"mid-side":60}},
        "printed":{"top":["u","mid","u"],"side":["s","t","mid-side","t","s"]}}"##;

    /// The sides of a frame with a `run`, by the names of their links, the shortest first.
    #[test]
    fn a_side_leaves_units_out_or_repeats_the_spare_one() {
        let s = Json::parse(RUN.as_bytes()).unwrap();
        let names = Names::of(s.path("run.steps").unwrap()).unwrap();
        let (rows, sides) = run_sides(&s, &names, 25.0).unwrap();
        let name = |steps: &[Step]| -> String {
            let of = |s: &Step| match s {
                Step::Unit(i) => names.0[*i as usize].0.clone(),
                other => panic!("{other:?}"),
            };
            steps.iter().map(of).collect::<Vec<_>>().join(" ")
        };
        let shortest: Vec<String> = sides.iter().take(5).map(|s| name(s)).collect();
        assert_eq!(
            shortest,
            [
                "s mid-side s",
                "s t mid-side t s",
                "s t t mid-side t t s",
                "s t t t mid-side t t t s",
                "s t t t t mid-side t t t t s",
            ]
        );
        assert_eq!(name(&rows[0].top), "u mid u");
        assert_eq!(rows[0].top, rows[0].bottom, "a bottom without units of its own is the top");
        assert_eq!(name(&rows[1].top), "u e v u", "the even knot goes before the spare one");
        assert_eq!(name(&rows[2].top), "u v mid v u");
    }
}
