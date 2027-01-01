//! The room a mushaf leaves blank above and below its writing, which a page border takes.
use qvp_format::{PageData, PathKind};

/// The fewest pages the values are taken from: fewer pages are a sample of a mushaf, and their
/// marks reach less far than the mushaf's.
pub const LEAST_PAGES: usize = 100;

/// The least blank above and below the ink of any of `pages`, in quant units. Pages 1 and 2 are
/// set apart from the rest and do not count; nor do the page number and the running head, which
/// stand outside the border. `None` with fewer than [`LEAST_PAGES`] pages.
pub fn blanks<'a>(pages: impl Iterator<Item = &'a PageData>) -> Option<(u16, u16)> {
    let (mut top, mut bottom, mut n) = (i32::MAX, i32::MAX, 0);
    for p in pages.filter(|p| p.header.page > 2) {
        let height = (p.header.height * f32::from(p.header.quant)).round() as i32;
        let ink = p.paths.iter().filter(|x| !matches!(x.kind, PathKind::PageNumber | PathKind::RunningHead));
        for x in ink {
            top = top.min(x.bbox.y0);
            bottom = bottom.min(height - x.bbox.y1);
        }
        n += 1;
    }
    // 0 says "not given", so ink that reaches the edge of the page box counts as one unit short
    let unit = |v: i32| v.clamp(1, i32::from(u16::MAX)) as u16;
    (n >= LEAST_PAGES).then(|| (unit(top), unit(bottom)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use qvp_format::{Family, Header, IBox, Mark, PathRec, VERSION};

    fn page(page: u16, ink: &[(PathKind, i32, i32)]) -> PageData {
        let header =
            Header { version: VERSION, quant: 100, page, blank_top: 0, blank_bottom: 0, width: 345.0, height: 550.0 };
        let paths = ink
            .iter()
            .map(|&(kind, y0, y1)| {
                let bbox = IBox { x0: 0, y0, x1: 1, y1 };
                let (mark, family) = (Mark::None, Family::None);
                PathRec { kind, mark, family, flags: 0, ox: 0, oy: 0, op_off: 0, op_len: 0, bbox }
            })
            .collect();
        let (lines, ayahs, words, signs, decorations) = (vec![], vec![], vec![], vec![], vec![]);
        let (glyphs, insts, ops, strings) = (vec![], vec![], vec![], vec![]);
        let riwayah = String::new();
        let mark_hands = Default::default();
        PageData {
            header,
            lines,
            ayahs,
            words,
            signs,
            paths,
            decorations,
            glyphs,
            insts,
            ops,
            strings,
            riwayah,
            mark_hands,
        }
    }

    #[test]
    fn the_blanks_are_the_least_of_any_page() {
        let mut pages: Vec<_> = (3..103).map(|n| page(n, &[(PathKind::Body, 2000, 52_000)])).collect();
        pages.push(page(1, &[(PathKind::Body, 0, 55_000)]));
        pages.push(page(103, &[(PathKind::Mark, 1790, 53_210), (PathKind::PageNumber, 54_000, 54_900)]));
        assert_eq!(blanks(pages.iter()), Some((1790, 1790)));
        assert_eq!(blanks(pages.iter().take(99)), None);
    }
}
