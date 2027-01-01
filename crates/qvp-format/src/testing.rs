//! What the tests of every crate share: a seeded generator, the single-byte mutation sweep of
//! the malformed-file tests, and an ornament set made of plain shapes.
use crate::ornaments::*;
use crate::Cmd;

/// The seed every sweep starts from. One seed, so a failure names a reproducible
/// offset and byte on every machine.
pub const SEED: u64 = 0x5eed;

/// A small linear congruential generator.
pub struct Lcg(pub u64);

impl Lcg {
    /// The next 31 random bits.
    pub fn step(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32
    }
}

/// Call `check` on `rounds` copies of `clean`, each with one byte set to a random
/// value, with the offset and the value that were written.
pub fn each_mutation(clean: &[u8], rounds: usize, mut check: impl FnMut(usize, u8, &[u8])) {
    let mut rng = Lcg(SEED);
    let mut bytes = clean.to_vec();
    for _ in 0..rounds {
        let at = rng.step() as usize % bytes.len();
        let value = rng.step() as u8;
        let kept = bytes[at];
        bytes[at] = value;
        check(at, value, &bytes);
        bytes[at] = kept;
    }
}

/// Where each ornament of [`ornament_set`] stands in it.
pub const AYAH_MARK: u32 = 0;
pub const SURAH_HEADER: u32 = 1;
/// A border with no place for labels.
pub const PAGE_FRAME: u32 = 2;
/// A border with plaques.
pub const PLAQUED_FRAME: u32 = 3;
pub const LETTERING: u32 = 4;
pub const MARGIN_FRAME: u32 = 5;

/// An ornament set with one of everything the format holds, in plain shapes and with no
/// licensed artwork. Its proportions are close to the real designs, so the borders it gives
/// a page have about as many repeats as theirs.
///
/// Every tool that needs a set without a data release uses this one: the unit tests, the ABI
/// test and the conformance scenarios of the wrappers.
pub fn ornament_set() -> OrnamentSet {
    let mut set = OrnamentSet::default();
    let ayah_mark = ayah_mark(&mut set);
    let surah_header = surah_header(&mut set);
    let tiled = page_frame(&mut set, "test", false);
    let plaqued = page_frame(&mut set, "test-plaques", true);
    let lettering = lettering(&mut set);
    let margin_frame = margin_frame(&mut set);
    set.ornaments = vec![ayah_mark, surah_header, tiled, plaqued, lettering, margin_frame];
    set
}

/// The palette of every design of the set but the lettering.
fn parts() -> Vec<Part> {
    let part = |name: &str, color, stroke| Part { name: name.into(), color, stroke };
    vec![
        part("slot", 0x00000000, false),
        part("c1", 0x00649bff, false),
        part("c2", 0xd3d2d3ff, false),
        part("s1", 0xe363a1ff, false),
        part("line", 0x303641ff, true),
    ]
}
const SLOT: u16 = 0;
const GROUND: u16 = 1;
const TINT: u16 = 2;
const SHADE: u16 = 3;
const LINE: u16 = 4;

fn ornament(kind: OrnamentKind, style: &str, lineage: Lineage, quant: u16, asset: Asset, extra: Extra) -> Ornament {
    Ornament {
        kind,
        style: style.into(),
        lineage,
        quant,
        riwayah: "Hafs 'an 'Asim".into(),
        license: License {
            id: "CC0-1.0".into(),
            status: "confirmed".into(),
            redistributable: true,
            attribution: "plain shapes for tests".into(),
        },
        parts: parts(),
        asset,
        extra,
        ring_scale: 0.0,
        opening_inks: vec![],
    }
}

/// A closed loop through points given in units of the design.
fn polygon(quant: u16, points: &[(f32, f32)]) -> Vec<Cmd> {
    let at = |p: &(f32, f32)| ((p.0 * quant as f32).round() as i32, (p.1 * quant as f32).round() as i32);
    let mut out = Vec::with_capacity(points.len() + 1);
    for (i, p) in points.iter().enumerate() {
        let (x, y) = at(p);
        out.push(if i == 0 { Cmd::MoveTo(x, y) } else { Cmd::LineTo(x, y) });
    }
    out.push(Cmd::Close);
    out
}

fn rect(quant: u16, x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<Cmd> {
    polygon(quant, &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

/// Add paths to the pool as one run.
fn run(set: &mut OrnamentSet, paths: &[(PathPaint, Vec<Cmd>)]) -> Outlines {
    let first = set.paths.len() as u32;
    for (paint, cmds) in paths {
        set.push_path(*paint, cmds);
    }
    Outlines { first, count: paths.len() as u32 }
}

fn fill(part: u16, layer: u16) -> PathPaint {
    PathPaint { part, layer, ..PathPaint::default() }
}

fn pen(layer: u16, width: i32) -> PathPaint {
    PathPaint { part: LINE, layer, flags: OPF_STROKE, stroke_width: width, ..PathPaint::default() }
}

/// Paint with a new gradient that puts the unit line or circle on `matrix`.
fn shade(set: &mut OrnamentSet, layer: u16, kind: GradientKind, matrix: [f32; 6]) -> PathPaint {
    let stop = |offset, color| GradientStop { offset, color };
    set.gradients.push(Gradient {
        kind,
        matrix,
        stops: vec![stop(0.0, 0xffffffff), stop(0.6, 0xe363a1ff), stop(1.0, 0xe363a180)],
    });
    let gradient = set.gradients.len() as u32 - 1;
    PathPaint { part: SHADE, layer, flags: OPF_GRADIENT, gradient, ..PathPaint::default() }
}

/// A medallion wider than it is tall, as the scanned ones are: a filled octagon, a pen line
/// around it, a shaded petal on top and an open slot.
fn ayah_mark(set: &mut OrnamentSet) -> Ornament {
    let q = ORNAMENT_QUANT;
    let octagon = [
        (30.0, 0.0),
        (80.0, 0.0),
        (110.0, 30.0),
        (110.0, 70.0),
        (80.0, 100.0),
        (30.0, 100.0),
        (0.0, 70.0),
        (0.0, 30.0),
    ];
    let petal = shade(set, 0, GradientKind::Radial, [12.0, 0.0, 0.0, 12.0, 55.0, 12.0]);
    let outlines = run(
        set,
        &[
            (PathPaint { flags: OPF_EVENODD, ..fill(GROUND, 0) }, polygon(q, &octagon)),
            (fill(SLOT, 0), rect(q, 30.0, 25.0, 80.0, 75.0)),
            (petal, rect(q, 45.0, 4.0, 65.0, 20.0)),
            (pen(0, 2 * q as i32), polygon(q, &octagon)),
        ],
    );
    let asset = Asset { view_box: [0.0, 0.0, 110.0, 100.0], slot: Some([30.0, 25.0, 50.0, 50.0]), outlines };
    ornament(OrnamentKind::AyahMark, "test", Lineage::Scan, q, asset, Extra::None)
}

/// A band with a window for the surah's title.
fn surah_header(set: &mut OrnamentSet) -> Ornament {
    let q = ORNAMENT_QUANT;
    let mut band = rect(q, 0.0, 0.0, 1000.0, 100.0);
    band.extend(rect(q, 300.0, 10.0, 700.0, 90.0));
    let outlines = run(
        set,
        &[
            (PathPaint { flags: OPF_EVENODD, ..fill(GROUND, 0) }, band),
            (pen(0, 2 * q as i32), rect(q, 1.0, 1.0, 999.0, 99.0)),
        ],
    );
    let asset = Asset { view_box: [0.0, 0.0, 1000.0, 100.0], slot: Some([300.0, 10.0, 400.0, 80.0]), outlines };
    ornament(OrnamentKind::SurahHeader, "test", Lineage::Scan, q, asset, Extra::None)
}

/// The steps in a unit of a border and of a margin frame.
const BORDER_QUANT: u16 = 100;

/// A border of flowers on a band. With plaques, it has long and short repeats too.
///
/// The band has its ground and a pen line along its inner edge. At each joint stands a flower:
/// a tint, a solid shape that line art keeps, and a shade.
fn page_frame(set: &mut OrnamentSet, style: &str, with_plaques: bool) -> Ornament {
    let q = BORDER_QUANT;
    let (axis, repeat, repeat_short, inset, outset) =
        if with_plaques { (4.0, 40.0, 25.0, 7.0, 0.0) } else { (22.0, 20.0, 0.0, 6.0, 2.0) };
    let band = |length: f32| {
        [
            (fill(GROUND, 1), rect(q, 0.0, 0.0, length, inset)),
            (pen(4, 40), {
                let mut line = polygon(q, &[(0.0, inset), (length, inset)]);
                line.pop();
                line
            }),
        ]
    };
    let corner = {
        let ground = [(0.0, 0.0), (axis, 0.0), (axis, inset), (inset, inset), (inset, axis), (0.0, axis)];
        let mut line = polygon(q, &[(axis, inset), (inset, inset), (inset, axis)]);
        line.pop();
        // with an axis shorter than the band is deep, the corner is the whole square
        let ground: &[(f32, f32)] =
            if axis > inset { &ground } else { &[(0.0, 0.0), (inset, 0.0), (inset, inset), (0.0, inset)] };
        run(set, &[(fill(GROUND, 1), polygon(q, ground)), (pen(4, 40), line)])
    };
    let middle = inset / 2.0;
    // from the flower's left to its right
    let petal = shade(set, 3, GradientKind::Linear, [2.0, 0.0, 0.0, 2.0, -1.0, middle]);
    let flower = |r: f32, top: f32| polygon(q, &[(-r, middle), (0.0, top), (r, middle), (0.0, inset - 0.5)]);
    let joint = run(
        set,
        &[
            (fill(TINT, 2), flower(3.0, -outset)),
            (fill(LINE, 0), flower(3.4, -outset)),
            (petal, rect(q, -1.0, middle - 1.0, 1.0, middle + 1.0)),
        ],
    );
    let edge = run(set, &band(repeat));
    let edge_short = if repeat_short > 0.0 { run(set, &band(repeat_short)) } else { Outlines::default() };
    let plaque = with_plaques.then(|| {
        // the end of a plaque: the band with an open window that reaches out over it
        let frame = [
            (0.0, 0.0),
            (6.0, 0.0),
            (8.0, -2.0),
            (11.0, -2.0),
            (11.0, -1.0),
            (8.0, -1.0),
            (8.0, 6.0),
            (11.0, 6.0),
            (11.0, 7.0),
            (0.0, 7.0),
        ];
        let start = run(set, &[(fill(GROUND, 1), polygon(q, &frame))]);
        let bar = run(
            set,
            &[
                (fill(GROUND, 1), rect(q, 0.0, -2.0, BAR_LENGTH, -1.0)),
                (fill(GROUND, 1), rect(q, 0.0, 6.0, BAR_LENGTH, 7.0)),
            ],
        );
        Plaque { end: 11.0, least: 22.0, name: 39.0, number: 22.0, text: [8.0, -0.5, 5.5], outset: 2.0, start, bar }
    });
    let width = 2.0 * axis + if with_plaques { 39.0 + repeat_short + 39.0 } else { 6.0 * repeat };
    let border = Border {
        axis,
        repeat,
        repeat_short,
        inset,
        outset,
        width,
        corner,
        joint,
        edge,
        edge_short,
        plaque,
        line_layers: vec![0],
        ground: GROUND,
        lettering: "test".into(),
        own_lettering: String::new(),
        tall: 0.0,
        printed: None,
        units: None,
        left_mirrored: false,
    };
    ornament(OrnamentKind::PageFrame, style, Lineage::Scan, q, Asset::default(), Extra::Border(Box::new(border)))
}

/// A margin frame as wide as the medallions of the lettering below: a rod and a roof, two
/// straight walls, and a flat foot. The walls have their ground and a pen line along the inner
/// edge. A solid shape that line art keeps lies under the roof, and a shade on it.
fn margin_frame(set: &mut OrnamentSet) -> Ornament {
    let q = BORDER_QUANT;
    let (half, wall, cap, foot) = (17.0, 14.0, 40.0, 5.0);
    let walls = |y0: f32, y1: f32| {
        let side = |x: f32| {
            let mut line = polygon(q, &[(x, y0), (x, y1)]);
            line.pop();
            line
        };
        [rect(q, -half, y0, -wall, y1), rect(q, wall, y0, half, y1)]
            .map(|ground| (fill(GROUND, 1), ground))
            .into_iter()
            .chain([-wall, wall].map(|x| (pen(4, 40), side(x))))
            .collect::<Vec<_>>()
    };
    let right = [(1.0, 0.0), (1.0, 10.0), (half, 25.0), (half, cap), (wall, cap), (wall, 27.0)];
    let roof: Vec<(f32, f32)> = right.into_iter().chain(right.into_iter().rev().map(|(x, y)| (-x, y))).collect();
    let mut eaves = polygon(q, &[(-wall, cap), (-wall, 27.0), (wall, 27.0), (wall, cap)]);
    eaves.pop();
    let petal = shade(set, 3, GradientKind::Radial, [5.0, 0.0, 0.0, 5.0, 0.0, 18.0]);
    let cap_piece = run(
        set,
        &[
            (fill(GROUND, 1), polygon(q, &roof)),
            (fill(LINE, 0), polygon(q, &[(0.0, 8.0), (half, 24.6), (0.0, 30.0), (-half, 24.6)])),
            (petal, polygon(q, &[(0.0, 13.0), (5.0, 18.0), (0.0, 23.0), (-5.0, 18.0)])),
            (pen(4, 40), eaves),
        ],
    );
    let bar = run(set, &walls(0.0, BAR_LENGTH));
    let mut sill = polygon(q, &[(-wall, 0.0), (-wall, 2.0), (wall, 2.0), (wall, 0.0)]);
    sill.pop();
    let ground =
        [(-half, 0.0), (-wall, 0.0), (-wall, 2.0), (wall, 2.0), (wall, 0.0), (half, 0.0), (half, foot), (-half, foot)];
    let foot_piece = run(set, &[(fill(GROUND, 1), polygon(q, &ground)), (pen(4, 40), sill)]);
    let extra = Extra::MarginFrame(Box::new(MarginFrame {
        width: 2.0 * half,
        cap_length: cap,
        foot_length: foot,
        text: [13.0, 32.0, 6.0],
        cap: cap_piece,
        bar,
        foot: foot_piece,
        line_layers: vec![0],
        window: None,
        boxed: 0,
        plate: None,
        own_lettering: String::new(),
    }));
    ornament(OrnamentKind::MarginFrame, "test", Lineage::Scan, q, Asset::default(), extra)
}

/// A lettering whose names are bars, each as wide as its number makes it, and whose digits are
/// bars with air on both sides. It has every surah but the first, which no print names.
fn lettering(set: &mut OrnamentSet) -> Ornament {
    let q = ORNAMENT_QUANT;
    let ink = |set: &mut OrnamentSet, x0: f32, x1: f32, h: f32| run(set, &[(fill(0, 0), rect(q, x0, 0.0, x1, h))]);
    let mut labels = Vec::new();
    let mut name = |set: &mut OrnamentSet, kind, number: u16| {
        let width = 40.0 + (number % 10) as f32;
        let outlines = ink(set, 0.0, width, 14.0);
        labels.push(Label { kind, number, width, height: 14.0, baseline: 11.0, ink: [0.0, width], outlines });
    };
    (2..=114).for_each(|n| name(set, LabelKind::Surah, n));
    (1..=30).for_each(|n| name(set, LabelKind::Juz, n));
    for number in 0..=9 {
        let outlines = ink(set, 1.0, 4.0, 8.0);
        let digit =
            Label { kind: LabelKind::Digit, number, width: 5.0, height: 8.0, baseline: 8.0, ink: [1.0, 4.0], outlines };
        labels.push(digit);
    }
    let medallion = run(set, &[(fill(1, 0), rect(q, 0.0, 0.0, 34.0, 100.0))]);
    let words = ink(set, 0.0, 20.0, 16.0);
    let mark = |kind, with_sajdah| MarginMark {
        kind,
        with_sajdah,
        surah: 0,
        ayah: 0,
        width: 34.0,
        height: 100.0,
        has_two_caps: matches!(kind, MarkKind::Hizb | MarkKind::Juz),
        medallion,
        words,
        words_at: [7.0, 42.0],
        words_size: [20.0, 16.0],
        numbers: vec![],
        drop: 50.0,
    };
    let number = |of, baseline| NumberPlace { of, center_x: 11.0, baseline, scale: 0.6, spacing: -0.3 };
    let mut marks: Vec<MarginMark> =
        [MarkKind::RubuAlHizb, MarkKind::NisfAlHizb, MarkKind::ThalathatArbaAlHizb, MarkKind::Sajdah]
            .map(|kind| mark(kind, false))
            .into();
    marks.push(MarginMark { numbers: vec![number(MarkNumber::Hizb, 57.0)], ..mark(MarkKind::Hizb, false) });
    marks.push(MarginMark {
        numbers: vec![number(MarkNumber::Juz, 48.0), number(MarkNumber::Hizb, 57.0)],
        ..mark(MarkKind::Juz, false)
    });
    marks.push(MarginMark { height: 120.0, drop: 60.0, ..mark(MarkKind::RubuAlHizb, true) });
    marks.push(MarginMark { surah: 36, ayah: 52, ..mark(MarkKind::Saktah, false) });
    let place = HeadPlace { on_right: false, inset: 5.0, baseline: 7.0, gap: 14.0 };
    let extra = Extra::Lettering(Box::new(Lettering {
        head_pages: Vec::new(),
        riwayah_names: Vec::new(),
        variants: Vec::new(),
        name_places: Vec::new(),
        border_width: 290.0,
        surah: place,
        division: HeadPlace { on_right: true, gap: 0.0, ..place },
        page_number: 15.0,
        digit_scale: 1.0,
        center_by_ink: false,
        mark_gap: 8.0,
        mark_down: 0.0,
        mark_digits: Vec::new(),
        head_surahs: Vec::new(),
        labels,
        marks,
    }));
    let mut out = ornament(OrnamentKind::Lettering, "test", Lineage::Vector, q, Asset::default(), extra);
    out.parts = ["ink", "medallion"].map(|name| Part { name: name.into(), color: 0x000000ff, stroke: false }).into();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_test_set_comes_back_from_its_bytes() {
        let set = ornament_set();
        assert_eq!(OrnamentSet::decode(&set.encode()).unwrap(), set);
        let kinds: Vec<OrnamentKind> = set.ornaments.iter().map(|o| o.kind).collect();
        use OrnamentKind::*;
        assert_eq!(kinds, [AyahMark, SurahHeader, PageFrame, PageFrame, Lettering, MarginFrame]);
        assert!(set.ornaments[PLAQUED_FRAME as usize].border().unwrap().plaque.is_some());
    }
}
