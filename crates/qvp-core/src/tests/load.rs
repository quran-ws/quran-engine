//! Loading a page: which line each path belongs to, and which ink gets an outline.
use super::*;

/// A tall sajdah sign on line 1 must not pull the line's centre. An ayah mark stored
/// without a line takes the line of the ayah it closes when it is drawn beside that line. The
/// sajdah line takes the line of the word under it, not the sign's line.
#[test]
fn decorations_follow_their_line() {
    let mut d = page_data();
    let mut add = |cmds: &[Cmd], kind: PathKind| add_path(&mut d, cmds, kind);
    // the sign spans from above line 1 to the middle of line 2
    let (sajdah, sb) = add(&square(200, 200, 400, 5500), PathKind::Other);
    // the sajdah line sits over word C on line 2, though its sign is on line 1
    let (sajdah_line, ob) = add(&square(1500, 4900, 3500, 4950), PathKind::Mark);
    // the mark sits low: its centre (y=33) is less than half a line spacing (20) below line 1
    let (mark, mb) = add(&square(4200, 3100, 4600, 3500), PathKind::AyahMarkOrnament);
    d.paths[sajdah_line as usize].mark = Mark::SajdahLine;
    let mut sb2 = sb;
    sb2.union(&ob);
    d.decorations = vec![
        DecoRec {
            kind: DecoKind::SajdahMark,
            surah: 1,
            ayah: 1,
            text: NONE_U16,
            first_path: sajdah,
            n_paths: 2,
            line: 0,
            bbox: sb2,
        },
        DecoRec {
            kind: DecoKind::AyahMark,
            surah: 1,
            ayah: 1,
            text: NONE_U16,
            first_path: mark,
            n_paths: 1,
            line: NONE_U16,
            bbox: mb,
        },
    ];
    d.ayahs[0].ayah_mark_decoration = 1;
    let mut p = Page::load(&encode(&d)).unwrap();
    assert_eq!(p.line_center(0), 15.0);
    assert_eq!(p.line_center(1), 55.0);
    assert_eq!(p.geometry().table[sajdah as usize].line, 0);
    assert_eq!(p.geometry().table[sajdah_line as usize].line, 1);
    assert_eq!(p.geometry().table[mark as usize].line, 0);
    let l = p
        .layout(&LayoutSpec {
            viewport_w: 100.0,
            viewport_h: 400.0,
            fill_height: true,
            grid_lines: 2,
            ..Default::default()
        })
        .clone();
    assert!(l.line_dy[1] > l.line_dy[0]);
}

/// The print of 1405 AH starts a line with the medallion of the ayah that ended the line above.
/// On a page stretched to a tall screen, the medallion keeps its place beside the line it is
/// drawn on.
#[test]
fn a_medallion_drawn_on_the_next_line_moves_with_that_line() {
    let (mut p, mark) = page_with_wrapped_mark(7);
    let (di, deco) = (0..).zip(&p.data().decorations).find(|(_, d)| d.first_path == mark).unwrap();
    let (q, b) = (p.quant(), deco.bbox);
    let (x, y) = ((b.x0 + b.x1) as f32 / 2.0 / q, (b.y0 + b.y1) as f32 / 2.0 / q);
    let ayah = p.data().ayahs.iter().find(|a| a.ayah_mark_decoration as u32 == di).unwrap();
    let last = p.data().words[(ayah.first_word + ayah.n_words - 1) as usize].line_index as usize;
    let (line, paths) = (last + 1, mark..mark + deco.n_paths as u32);
    for path in paths {
        assert_eq!(p.geometry().table[path as usize].line as usize, line);
    }
    let spec = LayoutSpec { viewport_w: 390.0, viewport_h: 1200.0, fill_height: true, ..Default::default() };
    let l = p.layout(&spec).clone();
    assert!(l.line_dy[line] - l.line_dy[last] > 5.0, "the page is not stretched");
    let centre = l.offset_y + (p.line_center(line) + l.line_dy[line]) * l.scale;
    let drawn = placed_point(&p, &l, mark, x, y).1 - centre;
    assert!((drawn - (y - p.line_center(line)) * l.scale).abs() < 0.01, "{drawn} px from the centre of its line");
}

/// A page's viewBox is what the page is, and ink outside it gets no outline to draw.
///
/// p17 of the Hafs KFGQPC mushaf is the only page of 604 whose artwork draws anything outside
/// the box: a page number below it and a running head above it, four paths in all. Up to
/// data-v0.7.0 the page carries them, and they load with no outline: the record and the box
/// stay — a crop still has them — but there is nothing for a host to stroke. From data-v0.8.0
/// (quran-svg-elements v2.0.1) the page no longer carries them, so every path of p17 is on
/// the page and has its outline. `a_letter_drawn_off_the_page_has_no_ink` keeps the rule for
/// ink outside the box tested without them.
///
/// Needs dist/pages from scripts/sync-test-data.sh, and is skipped without it unless
/// QVP_REQUIRE_DATA is set.
#[test]
fn ink_outside_the_page_box_gets_no_outline() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../dist/pages/017.qvp");
    if !path.exists() {
        assert!(
            std::env::var("QVP_REQUIRE_DATA").is_err(),
            "dist/pages is missing and QVP_REQUIRE_DATA is set; run scripts/sync-test-data.sh"
        );
        return;
    }
    let p = Page::load(&std::fs::read(&path).unwrap()).unwrap();
    let (w, h, q) = (p.width(), p.height(), p.quant());
    let mut off_page = 0;
    for (i, rec) in p.data.paths.iter().enumerate() {
        let bb = rec.bbox;
        let (x0, y0) = (bb.x0 as f32 / q, bb.y0 as f32 / q);
        let (x1, y1) = (bb.x1 as f32 / q, bb.y1 as f32 / q);
        let g = &p.geom.table[i];
        if x1 <= 0.0 || y1 <= 0.0 || x0 >= w || y0 >= h {
            off_page += 1;
            assert_eq!(g.op_count, 0, "path {i} is outside the {w}x{h} box and still has an outline");
            assert_eq!(g.pt_count, 0);
        } else {
            assert!(g.op_count > 0, "path {i} is on the page and lost its outline");
        }
    }
    assert_eq!(off_page, 0, "p17 carries no ink outside the box from data-v0.8.0");
    // the paths are still there to be counted, cropped and exported
    assert_eq!(p.geom.table.len(), p.data.paths.len());
}
