//! What the data-gated tests share: where the data release is, and how a test skips without it.
//!
//! Each test file compiles this module on its own and uses part of it.
#![allow(dead_code)]
use qvp_core::qvp_format::ornaments::OrnamentKind;
use qvp_core::qvp_format::{testing, OP_CUBIC, OP_LINE, OP_MOVE, OP_QUAD};
use qvp_core::{OrnamentDraw, Ornaments, Outline, Page, Placement, ODF_STROKE};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A file of the data release, under `dist/` at the repository root.
pub fn dist_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../dist").join(name)
}

/// Whether a file of the data release is there. A missing file is a skip with a notice, or a
/// panic when `QVP_REQUIRE_DATA` is set, as it is in CI.
pub fn present(name: &str) -> bool {
    if dist_path(name).exists() {
        return true;
    }
    if std::env::var("QVP_REQUIRE_DATA").is_ok() {
        panic!("dist/{name} is missing and QVP_REQUIRE_DATA is set; run scripts/sync-test-data.sh");
    }
    eprintln!("skip: dist/{name} is missing; run scripts/sync-test-data.sh to enable this test");
    false
}

/// The bytes of a file of the data release, or `None` when the release is not synced.
pub fn data(name: &str) -> Option<Vec<u8>> {
    present(name).then(|| std::fs::read(dist_path(name)).unwrap())
}

/// Page `n` of the data release, or `None` when the release is not synced.
pub fn page(n: u32) -> Option<Page> {
    data(&format!("pages/{n:03}.qvp")).map(|bytes| Page::load(&bytes).unwrap())
}

/// Whether the test data is the Hafs mushaf of 1405 AH: its page drawings name it. The released
/// data, of 1441 AH, is the default, also where the drawings are not synced.
pub fn is_1405() -> bool {
    let svg = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pages/001.svg");
    std::fs::read_to_string(svg).is_ok_and(|s| s.contains("data-mushaf=\"hafs") && s.contains("-1405\""))
}

/// The directory of the release's pages, or `None` when the release is not synced.
pub fn pages_dir() -> Option<PathBuf> {
    present("pages/001.qvp").then(|| dist_path("pages"))
}

/// The ornament set of the data release, or `None` when the release is not synced.
pub fn released_ornaments() -> Option<Arc<Ornaments>> {
    data("pages/ornaments.qvo").map(|bytes| Arc::new(Ornaments::load(&bytes).unwrap()))
}

/// The ornament set of plain shapes the unit tests use too: one of each kind, a border with
/// plaques and a lettering. Its indices are the constants beside [`testing::ornament_set`].
pub fn plain_ornaments() -> Arc<Ornaments> {
    Arc::new(testing::ornament_set().into())
}

/// The indices of a set's ornaments of one kind.
pub fn of_kind(set: &Ornaments, kind: OrnamentKind) -> Vec<u32> {
    let all = set.set().ornaments.iter().enumerate();
    all.filter(|(_, o)| o.kind == kind).map(|(i, _)| i as u32).collect()
}

/// The box of what a draw puts down, `x0, y0, x1, y1`: its curves walked in small steps
/// through its own matrix and the placement it is drawn under, and grown by half its stroke.
pub fn ink_box(outline: &Outline, t: &OrnamentDraw, under: Placement) -> [f32; 4] {
    const STEPS: u32 = 24;
    let m = t.transform;
    let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    let mut add = |x: f32, y: f32| {
        let (x, y) = (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
        let (x, y) = (under.kx * x + under.dx, under.ky * y + under.dy);
        b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
    };
    let (mut here, mut k) = ((0.0f32, 0.0f32), 0usize);
    for &op in &outline.ops {
        let n = match op {
            OP_MOVE | OP_LINE => 1,
            OP_QUAD => 2,
            OP_CUBIC => 3,
            _ => 0,
        };
        let p: Vec<(f32, f32)> = (0..n).map(|i| (outline.pts[k + 2 * i], outline.pts[k + 2 * i + 1])).collect();
        for s in 1..=STEPS {
            let (t, u) = (s as f32 / STEPS as f32, 1.0 - s as f32 / STEPS as f32);
            match p[..] {
                [a] => {
                    add(a.0, a.1);
                    break;
                }
                [a, c] => add(
                    u * u * here.0 + 2.0 * u * t * a.0 + t * t * c.0,
                    u * u * here.1 + 2.0 * u * t * a.1 + t * t * c.1,
                ),
                [a, c, e] => add(
                    u * u * u * here.0 + 3.0 * u * u * t * a.0 + 3.0 * u * t * t * c.0 + t * t * t * e.0,
                    u * u * u * here.1 + 3.0 * u * u * t * a.1 + 3.0 * u * t * t * c.1 + t * t * t * e.1,
                ),
                _ => break,
            }
        }
        here = p.last().copied().unwrap_or(here);
        k += 2 * n;
    }
    let stroke = if t.flags & ODF_STROKE != 0 { t.stroke_width / 2.0 } else { 0.0 };
    let half = stroke * (m[0] * m[3] - m[1] * m[2]).abs().sqrt() * under.kx.max(under.ky);
    [b[0] - half, b[1] - half, b[2] + half, b[3] + half]
}

/// The placement a draw of a page's dress is drawn under.
pub fn placement_of(page: &Page, t: &OrnamentDraw) -> Placement {
    page.current_layout().and_then(|l| l.groups.get(t.placement as usize)).copied().unwrap_or(Placement::IDENTITY)
}
