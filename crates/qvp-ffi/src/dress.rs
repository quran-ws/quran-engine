//! Dress: another mushaf's ornaments placed on this page, and the labels around its text.

use crate::abi::{caught, failed, fill_with, guard, guard_or, in_str, loaded, loading, read_spec, QvpStr};
use qvp_core::*;

/// The handle a host holds: an ornament set a dressed page keeps a share of, so a new
/// layout re-places the border without the host handing the set back.
pub type Ornaments = std::sync::Arc<qvp_core::Ornaments>;

/// One ornament of a set. The strings live as long as the set.
#[repr(C)]
pub struct QvpOrnament {
    pub kind: u32,
    pub lineage: u32,
    pub n_parts: u32,
    pub has_plaques: u32,
    pub redistributable: u32,
    pub _pad: u32,
    pub style: QvpStr,
    pub riwayah: QvpStr,
    pub license_id: QvpStr,
    pub license_status: QvpStr,
    pub attribution: QvpStr,
}

/// One printed colour of a design. Alpha 0 is the window the design leaves open.
#[repr(C)]
pub struct QvpOrnamentPart {
    pub color: u32,
    pub stroke: u32,
    pub name: QvpStr,
}

pub const QVP_DRAW_EVENODD: u32 = ODF_EVENODD;
pub const QVP_DRAW_STROKE: u32 = ODF_STROKE;
pub const QVP_DRAW_MITRE: u32 = ODF_MITRE;
pub const QVP_DRAW_LINEAR: u32 = ODF_LINEAR;
pub const QVP_DRAW_RADIAL: u32 = ODF_RADIAL;
/// `QvpDressSpec.line_art` bits: which kinds are drawn as line art.
pub const QVP_LINE_ART_AYAH_MARK: u32 = LINE_ART_AYAH_MARK;
pub const QVP_LINE_ART_SURAH_HEADER: u32 = LINE_ART_SURAH_HEADER;
pub const QVP_LINE_ART_PAGE_FRAME: u32 = LINE_ART_PAGE_FRAME;
pub const QVP_LINE_ART_MARGIN_FRAME: u32 = LINE_ART_MARGIN_FRAME;
pub const QVP_LINE_ART_ALL: u32 = LINE_ART_ALL;
/// `QvpDressSpec.labels` bits: which labels the page shows.
pub const QVP_LABELS_SURAH_NAME: u32 = LABELS_SURAH_NAME;
pub const QVP_LABELS_SURAH_NUMBER: u32 = LABELS_SURAH_NUMBER;
pub const QVP_LABELS_JUZ: u32 = LABELS_JUZ;
pub const QVP_LABELS_PAGE_NUMBER: u32 = LABELS_PAGE_NUMBER;
pub const QVP_LABELS_MARGIN_MARK: u32 = LABELS_MARGIN_MARK;
pub const QVP_LABELS_ALL: u32 = LABELS_ALL;

#[repr(C)]
pub struct QvpDressSpec {
    /// `sizeof(QvpDressSpec)` as the caller was built
    pub struct_size: u32,
    pub ayah_mark: u32,
    pub surah_header: u32,
    pub page_frame: u32,
    pub margin_frame: u32,
    pub lettering: u32,
    pub labels: u32,
    pub gap: f32,
    pub band_gap: f32,
    pub ayah_mark_scale: f32,
    pub page_frame_scale: f32,
    pub label_scale: f32,
    pub line_art: u32,
    pub dark: u8,
    pub at_binding: u8,
    pub _pad: [u8; 2],
    /// (ornament, part, rgba) triples; NULL for none.
    pub colors: *const u32,
    pub n_colors: u32,
    /// The air above the text and below it; 0 = the mushaf's own, negative = none.
    pub gap_y: f32,
}

#[repr(C)]
pub struct QvpDressInfo {
    pub ayah_mark: u32,
    pub surah_header: u32,
    pub page_frame: u32,
    pub margin_frame: u32,
    pub lettering: u32,
    pub n_ayah_marks: u32,
    pub n_surah_headers: u32,
    pub n_frame_repeats: u32,
    pub n_labels: u32,
    pub n_draws: u32,
    pub revision: u32,
    pub view_box: [f32; 4],
}

/// The display list of a dress. The pointers live until the next dress, undress or layout.
#[repr(C)]
pub struct QvpDressDraws {
    pub draws: *const OrnamentDraw,
    pub n_draws: u32,
    pub stops: *const GradientStop,
    pub n_stops: u32,
}

/// One outline a draw names, in units of its own.
#[repr(C)]
pub struct QvpOutline {
    pub ops: *const u8,
    pub ops_len: u32,
    pub pts: *const f32,
    pub pts_len: u32,
}

/// One label around the text of a page, in viewport px.
#[repr(C)]
pub struct QvpPageLabel {
    pub label: u8,
    pub side: u8,
    pub is_drawn: u8,
    pub _pad: u8,
    pub number: u32,
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub ink_x0: f32,
    pub ink_y0: f32,
    pub ink_x1: f32,
    pub ink_y1: f32,
    pub baseline: f32,
}

/// The set behind a handle. Taking the reference here keeps the raw deref in one place.
unsafe fn oset<'a>(s: *const Ornaments) -> &'a OrnamentSet {
    (*s).set()
}

/// The page with its labels in its current ink, so a host that sets a theme and then reads the
/// dress gets the new colours. It changes nothing else on the page, and starts no transition.
///
/// The header keeps these calls' `const QvpPage*`, on the terms `layout::refreshed` states.
unsafe fn dressed<'a>(page: *const Page) -> &'a Page {
    let page = &mut *page.cast_mut();
    page.refresh_dress_ink();
    page
}

#[no_mangle]
pub unsafe extern "C" fn qvp_ornaments_load(bytes: *const u8, len: usize) -> *mut Ornaments {
    loading();
    guard(|| {
        if bytes.is_null() {
            failed("no bytes");
            return std::ptr::null_mut();
        }
        loaded(qvp_core::Ornaments::load(std::slice::from_raw_parts(bytes, len)).map(std::sync::Arc::new))
    })
}
/// Add the ornaments of another file to a set, at any time: see `qvp.h`. 0 and a reason in
/// `qvp_last_error` when the bytes are no ornament file, and the set then stays as it was.
#[no_mangle]
pub unsafe extern "C" fn qvp_ornaments_add(s: *mut Ornaments, bytes: *const u8, len: usize) -> i32 {
    loading();
    guard_or(0, || {
        if s.is_null() || bytes.is_null() {
            failed("no bytes");
            return 0;
        }
        // A page that wears the set keeps the one it was dressed with, and draws it unchanged.
        match (**s).with(std::slice::from_raw_parts(bytes, len)) {
            Ok(larger) => {
                if let Some(larger) = larger {
                    *s = std::sync::Arc::new(larger);
                }
                1
            }
            Err(e) => {
                failed(&e.to_string());
                0
            }
        }
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_ornaments_free(s: *mut Ornaments) {
    guard(|| {
        if !s.is_null() {
            drop(Box::from_raw(s));
        }
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_ornament_count(s: *const Ornaments) -> u32 {
    guard(|| {
        if s.is_null() {
            return 0;
        }
        oset(s).ornaments.len() as u32
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_ornament_find(s: *const Ornaments, kind: u32, style: *const u8, len: u32) -> i32 {
    guard_or(-1, || {
        if s.is_null() {
            return -1;
        }
        let Some(kind) = u8::try_from(kind).ok().and_then(OrnamentKind::from_u8) else { return -1 };
        oset(s).find(kind, in_str(style, len)).map(|i| i as i32).unwrap_or(-1)
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_ornament_info(s: *const Ornaments, i: u32, out: *mut QvpOrnament) -> i32 {
    guard_or(0, || {
        if s.is_null() || out.is_null() {
            return 0;
        }
        let Some(o) = oset(s).ornaments.get(i as usize) else { return 0 };
        let q = |t: &str| QvpStr { ptr: t.as_ptr(), len: t.len() as u32 };
        *out = QvpOrnament {
            kind: o.kind as u32,
            lineage: o.lineage as u32,
            n_parts: o.parts.len() as u32,
            has_plaques: o.border().is_some_and(|b| b.plaque.is_some()) as u32,
            redistributable: o.license.redistributable as u32,
            _pad: 0,
            style: q(&o.style),
            riwayah: q(&o.riwayah),
            license_id: q(&o.license.id),
            license_status: q(&o.license.status),
            attribution: q(&o.license.attribution),
        };
        1
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_ornament_part(s: *const Ornaments, i: u32, part: u32, out: *mut QvpOrnamentPart) -> i32 {
    guard_or(0, || {
        if s.is_null() || out.is_null() {
            return 0;
        }
        let Some(p) = oset(s).ornaments.get(i as usize).and_then(|o| o.parts.get(part as usize)) else { return 0 };
        *out = QvpOrnamentPart {
            color: p.color,
            stroke: p.stroke as u32,
            name: QvpStr { ptr: p.name.as_ptr(), len: p.name.len() as u32 },
        };
        1
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_dress(page: *mut Page, set: *const Ornaments, spec: *const QvpDressSpec) -> i32 {
    keeping_layout(page, || {
        if page.is_null() || set.is_null() {
            return 0;
        }
        let Some(spec) = read_spec(spec).and_then(|s| dress_spec(&s)) else { return 0 };
        (*page).dress(&*set, &spec).is_some() as i32
    })
    .unwrap_or(0)
}

/// Run a call that lays a page out again. After a panic in it the page is undressed and laid out
/// from the spec it had, so it is not left with no layout and drawing nothing.
unsafe fn keeping_layout<T>(page: *mut Page, body: impl FnOnce() -> T) -> Option<T> {
    let spec = if page.is_null() { None } else { (*page).current_layout().map(|l| l.spec) };
    let done = caught(body);
    if done.is_none() && !page.is_null() {
        // not `caught`: the reason in qvp_last_error stays that of the call
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            (*page).undress();
            if let Some(spec) = spec {
                (*page).layout(&spec);
            }
        }));
    }
    done
}

/// The engine's spec from the C one. `None` when the colour count overflows.
pub(crate) unsafe fn dress_spec(s: &QvpDressSpec) -> Option<DressSpec> {
    // A triple whose part does not fit in a u16 names no part, so it is skipped.
    let colors = if s.colors.is_null() {
        vec![]
    } else {
        let n = (s.n_colors as usize).checked_mul(3)?;
        std::slice::from_raw_parts(s.colors, n)
            .as_chunks::<3>()
            .0
            .iter()
            .filter_map(|&[o, part, rgba]| Some((o, u16::try_from(part).ok()?, rgba)))
            .collect()
    };
    Some(DressSpec {
        ayah_mark: s.ayah_mark,
        surah_header: s.surah_header,
        page_frame: s.page_frame,
        margin_frame: s.margin_frame,
        lettering: s.lettering,
        labels: s.labels & LABELS_ALL,
        gap: s.gap,
        gap_y: (s.gap_y != 0.0).then_some(s.gap_y.max(0.0)),
        band_gap: s.band_gap,
        ayah_mark_scale: s.ayah_mark_scale,
        page_frame_scale: s.page_frame_scale,
        label_scale: s.label_scale,
        at_binding: s.at_binding != 0,
        line_art: s.line_art & LINE_ART_ALL,
        dark: s.dark != 0,
        colors,
    })
}

/// The C view of an ornament display list. Empty for `None`.
pub(crate) fn draws(d: Option<(&[OrnamentDraw], &[GradientStop])>) -> QvpDressDraws {
    match d {
        Some((draws, stops)) => QvpDressDraws {
            draws: draws.as_ptr(),
            n_draws: draws.len() as u32,
            stops: stops.as_ptr(),
            n_stops: stops.len() as u32,
        },
        None => QvpDressDraws { draws: std::ptr::null(), n_draws: 0, stops: std::ptr::null(), n_stops: 0 },
    }
}

/// The C view of an outline.
pub(crate) fn outline(o: &Outline) -> QvpOutline {
    QvpOutline { ops: o.ops.as_ptr(), ops_len: o.ops.len() as u32, pts: o.pts.as_ptr(), pts_len: o.pts.len() as u32 }
}

#[no_mangle]
pub unsafe extern "C" fn qvp_undress(page: *mut Page) {
    keeping_layout(page, || {
        if !page.is_null() {
            (*page).undress()
        }
    });
}
#[no_mangle]
pub unsafe extern "C" fn qvp_dress_info(page: *const Page, out: *mut QvpDressInfo) -> i32 {
    guard_or(0, || {
        if page.is_null() || out.is_null() {
            return 0;
        }
        let Some(d) = dressed(page).dress_of() else { return 0 };
        let spec = d.spec();
        *out = QvpDressInfo {
            ayah_mark: spec.ayah_mark,
            surah_header: spec.surah_header,
            page_frame: spec.page_frame,
            margin_frame: spec.margin_frame,
            lettering: d.lettering(),
            n_ayah_marks: d.n_ayah_marks,
            n_surah_headers: d.n_surah_headers,
            n_frame_repeats: d.n_frame_repeats,
            n_labels: d.labels.len() as u32,
            n_draws: d.draws.len() as u32,
            revision: d.revision,
            view_box: d.view_box,
        };
        1
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_dress_draw_list(page: *const Page, out: *mut QvpDressDraws) {
    guard(|| {
        if out.is_null() {
            return;
        }
        // A null page is not dressed: it gets the empty list.
        let d = if page.is_null() { None } else { dressed(page).dress_of() };
        *out = draws(d.map(|d| (&d.draws[..], &d.stops[..])))
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_dress_outline(page: *const Page, number: u32, out: *mut QvpOutline) -> i32 {
    guard_or(0, || {
        if page.is_null() || out.is_null() {
            return 0;
        }
        let Some(o) = (*page).dress_outline(number) else { return 0 };
        *out = outline(o);
        1
    })
}
#[no_mangle]
pub unsafe extern "C" fn qvp_dress_labels(page: *const Page, out: *mut QvpPageLabel, cap: u32) -> u32 {
    guard(|| {
        if page.is_null() {
            return 0;
        }
        let labels = (*page).dress_labels();
        fill_with(
            out,
            cap,
            labels.iter().map(|l| QvpPageLabel {
                label: l.kind as u8,
                side: l.side as u8,
                is_drawn: l.is_drawn as u8,
                _pad: 0,
                number: l.number,
                x0: l.place[0],
                y0: l.place[1],
                x1: l.place[2],
                y1: l.place[3],
                ink_x0: l.ink[0],
                ink_y0: l.ink[1],
                ink_x1: l.ink[2],
                ink_y1: l.ink[3],
                baseline: l.baseline,
            }),
        )
    })
}

/// One style of a set: the ornaments drawn to go together, by index, `QVP_NONE` for a kind the
/// style lacks. The strings live as long as the set.
#[repr(C)]
pub struct QvpOrnamentStyle {
    pub style: QvpStr,
    pub riwayah: QvpStr,
    pub lineage: u32,
    pub ayah_mark: u32,
    pub surah_header: u32,
    pub page_frame: u32,
    pub margin_frame: u32,
}

/// Name the ornaments of one style in a dress spec: its ayah mark, surah header, page frame and
/// margin frame, `QVP_NONE` for each the style has none of. The rest of the spec is left as it
/// is, so fill it with `qvp_dress_spec_default` first. 0 for a style the set does not hold or a
/// spec too small to hold the four.
#[no_mangle]
pub unsafe extern "C" fn qvp_dress_spec_style(
    s: *const Ornaments,
    style: *const u8,
    len: u32,
    spec: *mut QvpDressSpec,
) -> i32 {
    guard_or(0, || {
        let end = std::mem::offset_of!(QvpDressSpec, margin_frame) + std::mem::size_of::<u32>();
        if s.is_null() || spec.is_null() || (spec.cast::<u32>().read() as usize) < end {
            return 0;
        }
        let name = in_str(style, len);
        let mut styles = (*s).styles();
        let at = styles.iter().position(|x| x.style == name).or_else(|| {
            // an id of the other age (qvp_format::ornaments::STYLE_ALIASES), by way of any kind it has
            let found = OrnamentKind::ALL
                .iter()
                .filter(|&&k| k != OrnamentKind::Lettering)
                .find_map(|&k| oset(s).find(k, name))?;
            let id = &oset(s).ornaments.get(found)?.style;
            styles.iter().position(|x| x.style == id.as_str())
        });
        let Some(at) = at else { return 0 };
        let style = styles.swap_remove(at);
        std::ptr::addr_of_mut!((*spec).ayah_mark).write(style.ayah_mark.unwrap_or(NONE));
        std::ptr::addr_of_mut!((*spec).surah_header).write(style.surah_header.unwrap_or(NONE));
        std::ptr::addr_of_mut!((*spec).page_frame).write(style.page_frame.unwrap_or(NONE));
        std::ptr::addr_of_mut!((*spec).margin_frame).write(style.margin_frame.unwrap_or(NONE));
        1
    })
}

/// How many styles the set has.
#[no_mangle]
pub unsafe extern "C" fn qvp_ornament_style_count(s: *const Ornaments) -> u32 {
    guard(|| if s.is_null() { 0 } else { (*s).styles().len() as u32 })
}
/// Style `i` of the set, in the set's order. 0 for no such style.
#[no_mangle]
pub unsafe extern "C" fn qvp_ornament_style(s: *const Ornaments, i: u32, out: *mut QvpOrnamentStyle) -> i32 {
    guard_or(0, || {
        if s.is_null() || out.is_null() {
            return 0;
        }
        let Some(style) = (*s).styles().get(i as usize).copied() else { return 0 };
        let q = |t: &str| QvpStr { ptr: t.as_ptr(), len: t.len() as u32 };
        *out = QvpOrnamentStyle {
            style: q(style.style),
            riwayah: q(style.riwayah),
            lineage: style.lineage as u32,
            ayah_mark: style.ayah_mark.unwrap_or(NONE),
            surah_header: style.surah_header.unwrap_or(NONE),
            page_frame: style.page_frame.unwrap_or(NONE),
            margin_frame: style.margin_frame.unwrap_or(NONE),
        };
        1
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::{qvp_page_free, qvp_page_load};
    use qvp_core::qvp_format::ornaments::{OrnamentKind, OrnamentSet};
    use qvp_core::qvp_format::testing::{ornament_set, PAGE_FRAME};

    /// A page that wears a set draws on its own thread while the set takes more files: it reads
    /// the ornaments it was dressed with, never a set half added.
    #[test]
    fn a_page_draws_on_another_thread_while_its_set_grows() {
        let Ok(bytes) = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../dist/pages/042.qvp")) else {
            assert!(std::env::var_os("QVP_REQUIRE_DATA").is_none(), "dist/pages/042.qvp is missing");
            return;
        };
        let part = |kind| {
            let mut set: OrnamentSet = ornament_set();
            set.ornaments.retain(|o| o.kind == kind);
            set.encode()
        };
        let frame = part(OrnamentKind::PageFrame);
        let others =
            [OrnamentKind::AyahMark, OrnamentKind::SurahHeader, OrnamentKind::MarginFrame, OrnamentKind::Lettering]
                .map(part);
        assert_eq!(PAGE_FRAME, 2);
        // SAFETY: the handles are those the loads answer; the page is used by one thread only, and
        // the set handle by this thread only
        unsafe {
            let page = qvp_page_load(bytes.as_ptr(), bytes.len());
            let set = qvp_ornaments_load(frame.as_ptr(), frame.len());
            let mut spec: QvpDressSpec = std::mem::zeroed();
            spec.struct_size = std::mem::size_of::<QvpDressSpec>() as u32;
            assert_eq!(crate::defaults::qvp_dress_spec_default(&mut spec), 1);
            spec.page_frame = 0;
            assert_eq!(qvp_dress(page, set, &spec), 1);
            let address = page as usize;
            let drawn = move || {
                let page = address as *const Page;
                let mut draws: QvpDressDraws = std::mem::zeroed();
                qvp_dress_draw_list(page, &mut draws);
                std::slice::from_raw_parts(draws.draws, draws.n_draws as usize)
                    .iter()
                    .map(|d| {
                        let mut o: QvpOutline = std::mem::zeroed();
                        assert_eq!(qvp_dress_outline(page, d.outline, &mut o), 1);
                        (d.outline, std::slice::from_raw_parts(o.pts, o.pts_len as usize).to_vec())
                    })
                    .collect::<Vec<_>>()
            };
            let before = drawn();
            assert!(!before.is_empty());
            let stop = std::sync::atomic::AtomicBool::new(false);
            std::thread::scope(|scope| {
                let drawing = scope.spawn(|| {
                    while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                        assert_eq!(drawn(), before);
                    }
                });
                for other in &others {
                    assert_eq!(qvp_ornaments_add(set, other.as_ptr(), other.len()), 1);
                    std::thread::yield_now();
                }
                stop.store(true, std::sync::atomic::Ordering::Relaxed);
                drawing.join().unwrap();
            });
            assert_eq!(qvp_ornament_count(set) as usize, ornament_set().ornaments.len());
            assert_eq!(drawn(), before, "the page keeps its look until it is dressed again");
            qvp_page_free(page);
            qvp_ornaments_free(set);
        }
    }
}
