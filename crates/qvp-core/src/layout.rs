//! Vertical layout: line spacing, leading that fills a screen, padding.
//!
//! The point of these knobs is a phone: a printed mushaf page fitted to the width of a
//! tall screen leaves empty paper above and below, and the leading here fills it, so
//! the page fills the screen. Expansion only: the printed spacing is the floor, and the
//! text width is never a knob at all (the page is always fitted to the viewport width).
use crate::defaults;
use crate::reflow::{Placement, ReflowSpec, Reflowed};
use crate::surround::{Printed, Surround};
use crate::Page;

/// How much further apart than asked for the rows of a reflowed page may stand to reach the
/// end of its border, as a share of the space between two rows.
const MOST_SPREAD: f32 = 1.0;

/// How to place lines vertically. All lengths in *viewport pixels*.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutSpec {
    pub viewport_w: f32,
    pub viewport_h: f32,
    pub pad_top: f32,
    pub pad_bottom: f32,
    pub pad_left: f32,
    pub pad_right: f32,
    /// Multiplier on the printed line spacing (1.0 = as printed). The printed
    /// positions are kept; the same delta `line_spacing_printed·(line_spacing − 1)`
    /// is added between every pair of consecutive lines. Values below 1.0 are
    /// clamped to 1.0: spacing only ever opens up, never tightens.
    pub line_spacing: f32,
    /// Choose the delta so the page fills `viewport_h - pad_top - pad_bottom`
    /// (overrides line_spacing). A short page (fewer lines than the grid) has no
    /// height of its own to fill: it takes the rows a full page gets,
    /// `(viewport_h - pads) / grid_lines` each, centred. Never below the printed
    /// spacing: a page that cannot fit at it reports a `content_h` taller than
    /// the viewport.
    ///
    /// A border and the labels of a dressed page are part of the page, so they fill the box
    /// with the text. A border is a whole number of repeats: what they leave over stays blank
    /// around it, in equal shares.
    pub fill_height: bool,
    /// The line grid to lay the page out inside; 0 means the page's own grid
    /// ([`Page::grid`], 15 lines for this mushaf). Pass the page's line count to
    /// make a short page fill the viewport on its own.
    pub grid_lines: u32,
    /// Printed side margins to cut, in page units (0 = keep the print's margins). The
    /// ink then spans the padded viewport width instead of the full page width. On a
    /// printed layout of a dressed page, a crop that would cut into a medallion is
    /// narrowed to the medallion's edge, so every ornament stays on the laid-out page.
    /// A page dressed in a border has no printed margins left to cut: the border stands
    /// [`crate::DressSpec::gap`] from the text, and these two do nothing.
    pub crop_left: f32,
    pub crop_right: f32,
    /// Upper bound on the page's width inside the padding, as a multiple of its aspect ratio
    /// applied to the height there: never wider than
    /// `(viewport_h - pad_top - pad_bottom) · page_w / page_h · max_aspect_slack`, so a
    /// landscape screen does not stretch the lines to its full width. 0 turns the bound off.
    pub max_aspect_slack: f32,
    /// Break the words onto other rows instead of drawing the printed lines. The page keeps
    /// its width and grows taller; the host scrolls it. `None` lays the page out as printed.
    pub reflow: Option<ReflowSpec>,
    /// How big a banner — a surah name, a basmalah — may get as the reader zooms in, as a
    /// multiple of its PRINTED size. 0 or below leaves it uncapped, which is the drawing
    /// growing with the words around it until it fills the row: a surah name is about a fifth
    /// of the block wide, so uncapped it reaches roughly five times the print before it stops.
    /// 1.0 holds it at the printed size however far the reader zooms, and a host that draws
    /// its own frame around a banner wants something near that — the frame has a shape, and a
    /// name that has outgrown the text it decorates is a frame that no longer fits.
    ///
    /// It belongs here and not to [`ReflowSpec`] because the reader's zoom control builds that
    /// spec itself ([`crate::Page::zoom_spec`]), so a host that pinches never fills one in —
    /// and a banner only grows on a page that reflowed anyway.
    pub banner_zoom: f32,
    /// Draw source-native frames around surah names on the printed page. Reflowed titles stay
    /// frameless. Turn this off when the host supplies its own frame.
    pub surah_header_frames: bool,
    /// Keep what stands around the text of a dressed page, its border and its labels, when the
    /// reader enlarges it. By default an enlarged page leaves them out, and the text takes the
    /// whole width with an equal quiet margin on every side. At zoom 1 the page is the same
    /// either way.
    pub keep_surround: bool,
}

impl Default for LayoutSpec {
    fn default() -> Self {
        LayoutSpec {
            viewport_w: 345.0,
            viewport_h: 550.0,
            pad_top: 0.0,
            pad_bottom: 0.0,
            pad_left: 0.0,
            pad_right: 0.0,
            line_spacing: 1.0,
            fill_height: false,
            grid_lines: 0,
            crop_left: 0.0,
            crop_right: 0.0,
            max_aspect_slack: 0.0,
            reflow: None,
            banner_zoom: 0.0,
            surah_header_frames: true,
            keep_surround: false,
        }
    }
}

/// The line grid a page is designed on: how many lines a full page has and the printed
/// spacing between them, in page units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub n_lines: u32,
    pub line_spacing: f32,
}
/// Result of [`Page::layout`]: page units → viewport px is
/// `view_x = offset_x + x*scale`, `view_y = offset_y + (y + line_dy[line])*scale`.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub scale: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    /// Per-line vertical shift in page units.
    pub line_dy: Vec<f32>,
    /// Laid-out vertical extent of each line in viewport px: (top, bottom).
    /// Boundaries sit halfway between neighbouring lines' laid-out centres —
    /// except beside a header line (surah name, basmalah), where a boundary
    /// stops half a line spacing from the centre. Slots never overlap.
    pub line_slots: Vec<(f32, f32)>,
    /// Total content height in viewport px including padding.
    pub content_h: f32,
    /// Content width in viewport px (the padded page width).
    pub content_w: f32,
    /// The laid-out text box in page units, in the space of a draw with no placement: its
    /// left edge and top, and its width and height as laid out. On a bare page it is the page
    /// inside the padding. Under reflow a row is the printed width divided by the zoom, so the
    /// width is not the printed one. A border goes around this box, inside the padding.
    pub laid_left: f32,
    pub laid_top: f32,
    pub laid_width: f32,
    pub laid_height: f32,
    /// The line spacing the layout produced, in page units (printed spacing + the added delta).
    pub line_spacing: f32,
    /// The view transform for the laid-out content. A host draws at
    /// `fit_x + fit_scale · vx`, `fit_y + fit_scale · vy`, and applies its own pan and
    /// zoom on top.
    ///
    /// A printed page shows whole: `fit_scale` shrinks the content to fit both the viewport
    /// width and height (it is never more than 1), and the content is centred. A reflowed
    /// page is scrolled, not shrunk: `fit_scale` is 1, the content is centred across the
    /// viewport, and its top is at the top of the viewport. The border and the labels of a
    /// dressed page are part of the content, so they are in view too.
    pub fit_scale: f32,
    pub fit_x: f32,
    pub fit_y: f32,
    /// The viewport this layout was made for, in px: what the fit is measured against.
    pub viewport_w: f32,
    pub viewport_h: f32,
    /// The spec this layout was made from. A page that is dressed or undressed is laid out
    /// again from this.
    pub spec: LayoutSpec,
    /// Where each group of paths is placed. Without reflow there is one group per printed
    /// line, holding that line's `line_dy`. With reflow the groups are the page's words and
    /// decorations: `path_group` says which group a path belongs to.
    pub groups: Vec<Placement>,
    /// Group of every path. Empty without reflow, where a path's group is its printed line.
    /// A reflowed layout shares the page's own table, so a relayout copies nothing.
    pub path_group: std::sync::Arc<[u32]>,
    /// Paths this layout does not draw: sheet furniture and a native surah frame hidden by
    /// the spec or by reflow. Sorted.
    pub omitted_paths: Vec<u32>,
    /// The rows the words were broken onto, when this layout reflowed the page.
    pub reflow: Option<Reflowed>,
    /// What stands around the text box: the border, and the room for labels.
    pub(crate) around: Surround,
    /// The left and right edges of a surah band, in the space of the laid-out text box.
    pub(crate) column: (f32, f32),
    /// The draw list this layout built last, and the band it was for.
    pub(crate) draw_list: DrawListCache,
}

/// The last draw list a layout built and the band it was asked for. A host asks twice each
/// frame, once for the count with no buffer and once to fill one, so the second answer is a
/// copy. A new layout starts with an empty one, so a relayout never reads a stale list.
///
/// It is not part of what the layout is: a clone starts empty, and two layouts compare equal
/// whatever their caches hold.
#[derive(Default)]
pub(crate) struct DrawListCache(std::cell::RefCell<CachedDrawList>);

#[derive(Default)]
struct CachedDrawList {
    /// The band `list` was built for, as bits, so a band compares exactly. `None` while
    /// nothing is built.
    band: Option<Option<(u32, u32)>>,
    list: Vec<Draw>,
}

impl DrawListCache {
    /// Forget the list, so the next request builds it again.
    pub(crate) fn clear(&self) {
        let mut cache = self.0.borrow_mut();
        cache.band = None;
        cache.list.clear();
    }
}

impl Clone for DrawListCache {
    fn clone(&self) -> Self {
        DrawListCache::default()
    }
}
impl PartialEq for DrawListCache {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl std::fmt::Debug for DrawListCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DrawListCache")
    }
}

/// One drawing of one path: the path, and which of [`Layout::placements`] it is drawn under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Draw {
    pub path: u32,
    pub placement: u32,
}

impl Layout {
    /// Placement of a path's group.
    pub fn placement(&self, path: u32, line: u32) -> Placement {
        let g = if self.path_group.is_empty() { line } else { self.path_group[path as usize] };
        self.groups.get(g as usize).copied().unwrap_or(Placement::IDENTITY)
    }
    /// Placement of a printed line. It is its shift, `line_dy`, on every page but a framed
    /// opening page, whose lines of text are bigger too.
    pub(crate) fn line_placement(&self, line: usize) -> Placement {
        self.groups.get(line).copied().unwrap_or(Placement::IDENTITY)
    }
    /// Placement of a word: where reflow put it, or its printed line's placement.
    pub fn word_placement(&self, word: u32, line: usize) -> Placement {
        match &self.reflow {
            Some(r) => r.word_place[word as usize],
            None => self.line_placement(line),
        }
    }
    /// Every placement this layout draws under: one per group, then one for each repeat, so a
    /// `Draw` indexes this one array and a renderer needs no second list.
    pub fn placements(&self) -> Vec<Placement> {
        self.placements_iter().collect()
    }
    /// The same placements, read in place: what a getter copies straight into a host's buffer.
    pub fn placements_iter(&self) -> impl ExactSizeIterator<Item = Placement> + '_ {
        let repeats = self.reflow.as_ref().map_or(&[][..], |r| &r.repeats[..]);
        let n = self.groups.len();
        (0..n + repeats.len()).map(move |i| if i < n { self.groups[i] } else { repeats[i - n].placement })
    }

    /// True when this layout broke the words onto rows of its own.
    pub fn is_reflowed(&self) -> bool {
        self.reflow.is_some()
    }

    /// Set the fit from the viewport: a printed page shrinks to be seen whole and is never
    /// enlarged, and a reflowed one keeps scale 1 and starts at the top.
    fn refit(&mut self) {
        let (vw, vh) = (self.viewport_w, self.viewport_h);
        let (w, h) = (self.content_w, self.content_h);
        if self.reflow.is_some() {
            // scrolled, never shrunk: a box wider than the screen loses as much on each side
            (self.fit_scale, self.fit_x, self.fit_y) = (1.0, (vw - w) / 2.0, 0.0);
        } else {
            let s = if h > 0.0 && w > 0.0 { (vh / h).min(vw / w).min(1.0) } else { 1.0 };
            let middle = |viewport: f32, content: f32| ((viewport - content * s) / 2.0).max(0.0);
            (self.fit_scale, self.fit_x, self.fit_y) = (s, middle(vw, w), middle(vh, h));
        }
    }
}

impl Page {
    /// The printed spacing between this page's lines, in page units.
    pub fn line_spacing(&self) -> f32 {
        self.line_spacing
    }
    /// The grid this page is laid out inside: the mushaf's line count (or this page's, when
    /// it has more) and the printed line spacing.
    pub fn grid(&self) -> Grid {
        Grid { n_lines: crate::defaults::GRID_LINES.max(self.data.lines.len() as u32), line_spacing: self.line_spacing }
    }
    pub(crate) fn grid_lines(&self, spec: &LayoutSpec) -> u32 {
        if spec.grid_lines > 0 {
            spec.grid_lines
        } else {
            self.grid().n_lines
        }
    }
    pub fn line_center(&self, li: usize) -> f32 {
        self.line_centre[li]
    }

    /// The `line_spacing` multiplier that makes this page fill the padded viewport of `spec`
    /// when fitted to width; `max` bounds the multiplier (`INFINITY` for none). 1 when the
    /// page already fills it.
    ///
    /// It is the spacing [`Page::layout`] gives a page with `fill_height` on, so a host sizes
    /// what it draws beside a line by the line it gets. On a page dressed in a border the
    /// border's repeats and the lines fill the viewport together.
    pub fn line_spacing_to_fill(&self, spec: &LayoutSpec, max: f32) -> f32 {
        if self.line_spacing <= 0.0 {
            return 1.0;
        }
        let max_gap = if max.is_finite() && max > 1.0 { (max - 1.0) * self.line_spacing } else { f32::INFINITY };
        let filled = self.printed(&LayoutSpec { fill_height: true, ..*spec });
        1.0 + filled.delta.min(max_gap) / self.line_spacing
    }
    /// The width the page is fitted into, in viewport px: the viewport, bounded by the page's
    /// aspect ratio when the host asks for it, so a wide screen does not stretch the lines. The
    /// bound is on the box inside the padding, so wide side padding, such as the safe area of a
    /// phone on its side, takes nothing from the page.
    pub(crate) fn content_width(&self, spec: &LayoutSpec) -> f32 {
        let (pw, ph) = (self.width(), self.height());
        if spec.max_aspect_slack > 0.0 {
            let avail_h = (spec.viewport_h - spec.pad_top - spec.pad_bottom).max(1.0);
            let widest = avail_h * pw / ph * spec.max_aspect_slack;
            spec.viewport_w.min(spec.pad_left + widest + spec.pad_right)
        } else {
            spec.viewport_w
        }
    }
    /// The share of the padded viewport of `spec` left empty when the page is fitted to width
    /// with its lines as printed.
    pub fn wasted_fraction(&self, spec: &LayoutSpec) -> f32 {
        let pads = spec.pad_top + spec.pad_bottom;
        let page = self.printed(&LayoutSpec { fill_height: false, line_spacing: 1.0, ..*spec });
        let avail_h = (spec.viewport_h - pads).max(1.0);
        ((avail_h - (page.content_h - pads)) / avail_h).clamp(0.0, 1.0)
    }
    /// The height of the page laid out for `spec` at the printed pitch, in viewport px: what
    /// [`Page::layout`] answers as `content_h` before fill-height adds any leading. It is the
    /// page fitted to the width, or the grid a short page sits on, with the padding and, on a
    /// dressed page, the border and the labels.
    ///
    /// A host deciding whether a page fits a box, or how far it would have to shrink the page
    /// to keep it whole, asks this BEFORE it sizes the page's canvas: the layout answers the
    /// same number, but only for the viewport it is given. With no padding the answer is in
    /// proportion to the width, except where [`crate::DressSpec::page_frame_scale`] leaves the
    /// size of a border to the engine.
    pub fn printed_height(&self, spec: &LayoutSpec) -> f32 {
        self.printed_as(&LayoutSpec { line_spacing: 1.0, ..*spec }, false).content_h
    }

    /// Compute and store a layout. Horizontal placement is as printed (scaled to
    /// the padded viewport width); vertical placement moves whole lines by `line_dy`.
    ///
    /// Printed lines are neither equally tall nor equally pitched, and ink often
    /// reaches into the neighbouring line, so lines are never re-spread onto a
    /// grid. Instead every line keeps its printed position and the *same* delta
    /// is inserted between each pair of consecutive lines: line `k` (0-based on
    /// the nominal grid) moves by `k·delta`. `delta = 0` reproduces the print.
    pub fn layout(&mut self, spec: &LayoutSpec) -> &Layout {
        // At the printed size the page is the printed page: the words are where the print has
        // them, and every layout knob — leading, fill height, the grid a short page sits on —
        // works exactly as it does without reflow. Rows only appear once the reader zooms in.
        if let Some(r) = spec.reflow.filter(|r| r.zoom > 1.0 + 1e-4) {
            let l = self.layout_reflow(spec, &r);
            return self.store_layout(l);
        }
        let ph = self.height();
        let printed = self.printed(spec);
        let column = self.printed_column(&printed.text);
        let Printed { content_w, scale, nominal, delta, block_h, text, around, blank, content_h } = printed;
        let n = self.data.lines.len();
        let line_spacing = self.line_spacing + delta;
        let [margin_left, margin_top, ..] = around.margin();
        let laid_top = (spec.pad_top + blank.1) / scale + margin_top;
        // short pages: the printed page is already centred; centre the added
        // leading the same way so the page stays in the middle of the grid
        let slot0 = (nominal - n as f32) / 2.0;
        let top_units = laid_top - text.head + (block_h - ph - (nominal - 1.0) * delta) / 2.0;
        let mut line_dy = Vec::with_capacity(n);
        for l in self.data.lines.iter() {
            let k = slot0 + (l.line_number.max(1) as f32 - 1.0).min(n as f32 - 1.0);
            line_dy.push(top_units + k * delta);
        }
        // a printed page places each line on its own: a shift, and on a framed opening page a
        // bigger text too
        let mut groups: Vec<Placement> = line_dy.iter().map(|&d| Placement::shifted(d)).collect();
        if self.is_framed_opening() {
            let leading = if spec.fill_height { 0.0 } else { delta };
            let height = block_h - text.head - text.foot;
            let box_of_text = [text.left, laid_top, text.width, height];
            let placed = self
                .place_in_art(&around, box_of_text)
                .or_else(|| self.place_opening(column, laid_top, height, leading));
            if let Some(placed) = placed {
                for (i, p) in placed.iter().enumerate() {
                    line_dy[i] = p.apply(0.0, self.line_centre[i]).1 - self.line_centre[i];
                }
                groups = placed;
            }
        }
        // laid-out centres in page units; slot boundaries halfway between neighbours — except
        // beside a header line, where the printed gap (the opening pages' banner sits pitches
        // above the text) is not the line's to claim: there a boundary stops half a line spacing out
        let centres: Vec<f32> = (0..n).map(|i| self.line_centre[i] + line_dy[i]).collect();
        let headers: Vec<bool> = (0..n).map(|i| self.line_is_header(i)).collect();
        let mut line_slots = Vec::with_capacity(n);
        for i in 0..n {
            let c = centres[i];
            let half = line_spacing * groups[i].ky / 2.0;
            let top = match i.checked_sub(1) {
                Some(j) if centres[j] < c => {
                    let mid = (centres[j] + c) / 2.0;
                    if headers[i] || headers[j] {
                        mid.max(c - half)
                    } else {
                        mid
                    }
                }
                _ => c - half,
            };
            let bottom = match centres.get(i + 1) {
                Some(&next) if next > c => {
                    let mid = (c + next) / 2.0;
                    if headers[i] || headers[i + 1] {
                        mid.min(c + half)
                    } else {
                        mid
                    }
                }
                _ => c + half,
            };
            line_slots.push((top * scale, bottom * scale));
        }
        let layout = Layout {
            scale,
            offset_x: spec.pad_left + blank.0 + (margin_left - text.left) * scale,
            offset_y: 0.0,
            line_dy,
            line_slots,
            content_h,
            content_w,
            laid_left: text.left,
            laid_top,
            laid_width: text.width,
            laid_height: block_h - text.head - text.foot,
            fit_scale: 1.0,
            fit_x: 0.0,
            fit_y: 0.0,
            viewport_w: spec.viewport_w,
            viewport_h: spec.viewport_h,
            spec: *spec,
            line_spacing,
            groups,
            path_group: std::sync::Arc::from(Vec::new()),
            omitted_paths: if spec.surah_header_frames { vec![] } else { self.surah_name_ornament_paths() },
            reflow: None,
            around,
            column,
            draw_list: DrawListCache::default(),
        };
        self.store_layout(layout)
    }

    /// Keep a layout, fit it to its viewport, and place the page's dress on it. A layout that
    /// is the one the page has leaves the dress as it is, so a host that asks again, on a page
    /// turn for example, still has the raster of it.
    fn store_layout(&mut self, mut layout: Layout) -> &Layout {
        layout.refit();
        if self.layout.as_ref() == Some(&layout) {
            self.refresh_dress_ink();
        } else {
            self.layout = Some(layout);
            self.redress();
        }
        self.layout.as_ref().unwrap()
    }

    /// Lay the page out by breaking its words onto rows of the padded viewport width.
    ///
    /// The ink is `zoom` times the size it has at fit-to-width, so a row holds
    /// `page_w / zoom` page units and the page grows taller than the viewport. `fit_scale`
    /// stays 1: the content is meant to be scrolled, never shrunk back to the screen. The
    /// border and the labels of a dressed page keep the size they have on the printed page,
    /// so the rows keep their width: the border grows down by whole repeats.
    fn layout_reflow(&mut self, spec: &LayoutSpec, r: &ReflowSpec) -> Layout {
        let pw = self.width();
        let ph = self.height();
        let around = self.wears_surround().then(|| self.printed(spec));
        // Enlarged, a page leaves its surround out, unless the host keeps it. The text keeps the
        // size it has inside the surround and takes the whole width, less a quiet margin.
        let bare = around.is_some() && !spec.keep_surround;
        let content_w = match &around {
            Some(p) if !bare => p.content_w,
            _ => self.content_width(spec),
        };
        let avail_w = (content_w - spec.pad_left - spec.pad_right).max(1.0);
        let quiet = if bare { avail_w * crate::defaults::ENLARGED_MARGIN } else { 0.0 };
        let bordered = !bare && around.as_ref().is_some_and(|p| p.around.border.is_some());
        let (left, right, page_w) = match &around {
            Some(p) if bare => {
                let w = (avail_w - 2.0 * quiet).max(1.0) / p.scale;
                (p.text.left, p.text.left + p.text.width, w)
            }
            Some(p) => (p.text.left, p.text.left + p.text.width, p.text.width),
            None => {
                let (left, right) = (spec.crop_left.max(0.0), spec.crop_right.max(0.0));
                (left, pw - right, (pw - left - right).max(1.0))
            }
        };
        // An opening page in a page frame has words of its own size when it is not zoomed, and
        // its rows grow from that size, as far as its widest word lets them, never under the
        // size of a page at zoom 1.
        let opening = around.as_ref().map_or(1.0, |p| self.opening_scale(p));
        let wanted =
            if opening == 1.0 { r.zoom } else { (r.zoom * opening).max(1.0).min(self.reflow_max_zoom(r).max(r.zoom)) };
        let zoom = if r.breaks == crate::Breaks::Printed {
            wanted.min(self.reflow_max_zoom(r) * (page_w / pw))
        } else {
            wanted
        }
        .max(0.01);
        let prep = self.reflow_prepared();
        // A row holds the page's text block, not the whole sheet: the print keeps a margin on
        // each side, and a row that ignored it would put the words somewhere the print never
        // does. At zoom 1 this reproduces the printed lines where they are. Printed breaks
        // use the full sheet width so a short printed line can grow without changing its words.
        let block = prep.block;
        let (margin_l, margin_r) = if bare || r.breaks == crate::Breaks::Printed {
            (0.0, 0.0)
        } else {
            ((block.0 - left).max(0.0), (right - block.1).max(0.0))
        };
        let row_w = (page_w - margin_l - margin_r).max(1.0) / zoom;
        let scale = match &around {
            Some(p) => p.scale * zoom,
            None => avail_w / (page_w / zoom),
        };
        // the quiet margin in the units of the rows, which the margin signs stand in
        let beside = quiet / scale;
        let pitch = self.line_spacing * spec.line_spacing.max(1.0);
        // the reader asked for no more leading than the print has, so a page whose rows come
        // out as the printed lines can keep the printed line positions too. Inside a border the
        // rows open up to meet its sides instead.
        let printed_spacing = spec.line_spacing <= 1.0 + 1e-6 && !spec.fill_height && !bordered;
        // a surah band of a bare page is as wide as its rows
        let column = match bare {
            true => (0.0, row_w),
            false => self.row_column(row_w, zoom, (-margin_l / zoom, (page_w - margin_l) / zoom), bordered),
        };
        // A banner is drawn at `header_scale · layout scale`, and the layout scale carries the
        // reader's zoom, so a banner left at scale 1 grows with it. Its size against the print
        // is `header_scale · zoom`, and this holds that to what the host asked for. A dressed
        // band holds its title too: a name that outgrows the band it is dressed in is a band
        // that no longer fits.
        let banner_k = if spec.banner_zoom > 0.0 { spec.banner_zoom / zoom.max(f32::EPSILON) } else { f32::INFINITY }
            .min(self.band_banner_cap(column.1 - column.0));
        // the surah name of a framed opening page grows as the names of the other pages do
        let title = self.is_framed_opening().then(|| self.opening_band(column.1 - column.0)).flatten().map(|b| {
            crate::reflow::TitleRow {
                line: b.line,
                max_k: banner_k.min(1.0 / opening),
                half: b.above.max(b.below),
                center: b.center,
                air: pitch * crate::opening::OPENING_BAND_AIR,
            }
        });
        let band = self.reflow_band(column).filter(|_| bordered || bare);
        let rows = |pitch: f32, top: f32| {
            let shape = crate::reflow::RowSpec {
                block,
                margins: if bare { (beside, beside) } else { (margin_l / zoom, margin_r / zoom) },
                row_w,
                pitch,
                top: top + pitch / 2.0,
                printed_spacing,
                banner_k,
                title,
                surah_header_frames: spec.surah_header_frames,
                band,
                framed: bordered || bare,
                bare,
            };
            self.reflow(r, &shape)
        };
        // the content is the ink that was laid out; a page that came out as printed keeps the
        // printed page's own height, so zoom 1 gives the printed layout back whole
        let height_of = |flow: &Reflowed, pitch: f32| {
            if flow.as_printed {
                ph
            } else {
                (flow.y1 - flow.y0).max(flow.row_band.len() as f32 * pitch)
            }
        };
        let (flow, pitch, laid_top, laid_height, blank, around) = match around {
            Some(_) if bare => {
                let top = spec.pad_top / scale + beside;
                let flow = rows(pitch, top);
                let h = height_of(&flow, pitch);
                (flow, pitch, top, h, (0.0, 0.0), Surround::default())
            }
            None => {
                let top = spec.pad_top / scale;
                let flow = rows(pitch, top);
                let h = height_of(&flow, pitch);
                (flow, pitch, top, h, (0.0, 0.0), Surround::default())
            }
            Some(p) => {
                let mut flow = rows(pitch, 0.0);
                let (mut around, mut h, mut spread) = (p.around.shrunk(zoom), height_of(&flow, pitch), 0.0);
                let mut down = 0.0;
                if bordered {
                    // The sides of the border grow by whole repeats, so they end a little under
                    // the last row, and the rows open up to meet them.
                    let ink = flow.y1 - flow.y0;
                    let beside = (flow.x0 + margin_l / zoom).min((page_w - margin_l) / zoom - flow.x1);
                    let grown = ((r.zoom - 1.0) / (crate::defaults::BORDER_AIR_ZOOM - 1.0)).clamp(0.0, 1.0);
                    (around, h) = self.reflowed_surround(&p.around, zoom, ink, beside, grown);
                    let gaps = (flow.row_band.len() as f32 - 1.0).max(1.0);
                    // what the whole repeats leave over goes between the rows, so that the air
                    // above and below the ink stays that beside it. Rows that opened for their
                    // ink do not grow by all that is added, so it is asked for again.
                    for _ in 0..6 {
                        let short = h - (flow.y1 - flow.y0);
                        if short.abs() < 0.05 {
                            break;
                        }
                        spread = (spread + short / gaps).clamp(0.0, MOST_SPREAD * pitch);
                        flow = rows(pitch + spread, 0.0);
                    }
                    down = (h - (flow.y1 - flow.y0)).max(0.0) / 2.0;
                }
                let top = (spec.pad_top + p.blank.1) / scale + around.margin()[1];
                flow.shift(top + down);
                (flow, pitch + spread, top, h, p.blank, around)
            }
        };
        let [margin_left, margin_top, _, margin_bottom] = around.margin();
        let content_h = spec.pad_top
            + (margin_top + laid_height + margin_bottom) * scale
            + 2.0 * (blank.1 + quiet)
            + spec.pad_bottom;
        let line_slots: Vec<(f32, f32)> = flow.row_band.iter().map(|(t, b)| (t * scale, b * scale)).collect();
        // one group per word, then one per decoration, then one per decoration's sajdah line:
        // a path's group follows the job it does, not only the record it belongs to
        let n_words = self.data.words.len();
        let n_decos = self.data.decorations.len();
        let mut groups: Vec<Placement> = Vec::with_capacity(n_words + n_decos * 2);
        groups.extend_from_slice(&flow.word_place);
        groups.extend_from_slice(&flow.deco_place);
        groups.extend_from_slice(&flow.sajdah_line_place);
        let path_group = std::sync::Arc::clone(&prep.path_group);
        let mut omitted_paths: Vec<u32> = Vec::new();
        for &di in &flow.omitted {
            let deco = &self.data.decorations[di as usize];
            omitted_paths.extend(deco.first_path..deco.first_path + deco.n_paths as u32);
        }
        if !spec.surah_header_frames || !flow.as_printed {
            omitted_paths.extend_from_slice(&prep.surah_frame_paths);
        }
        omitted_paths.sort_unstable();
        omitted_paths.dedup();
        Layout {
            scale,
            // the block's own left margin, kept at the reader's size
            offset_x: spec.pad_left + blank.0 + quiet + (margin_left + margin_l / zoom) * scale,
            offset_y: 0.0,
            line_dy: vec![0.0; self.data.lines.len()],
            line_slots,
            content_h,
            content_w,
            laid_left: -(margin_l / zoom + beside),
            laid_top,
            laid_width: page_w / zoom + 2.0 * beside,
            laid_height,
            line_spacing: pitch,
            fit_scale: 1.0,
            fit_x: 0.0,
            fit_y: 0.0,
            viewport_w: spec.viewport_w,
            viewport_h: spec.viewport_h,
            spec: *spec,
            groups,
            path_group,
            omitted_paths,
            reflow: Some(flow),
            around,
            column,
            draw_list: DrawListCache::default(),
        }
    }

    /// Where the current layout put a decoration: the placement of its page coordinates. On a
    /// printed page that is its line's shift; on a reflowed one a decoration stands where its
    /// own group landed. `None` with no layout, no such decoration, or one a reflow leaves out.
    pub fn decoration_placement(&self, i: u32) -> Option<Placement> {
        let d = self.data().decorations.get(i as usize)?;
        let l = self.current_layout()?;
        if l.path_group.is_empty() {
            // a printed page: a group per line, and what belongs to no line does not move
            return Some(l.groups.get(d.line as usize).copied().unwrap_or(Placement::IDENTITY));
        }
        // reflowed: a path the layout leaves out has no group
        l.groups.get(*l.path_group.get(d.first_path as usize)? as usize).copied()
    }

    pub fn current_layout(&self) -> Option<&Layout> {
        self.layout.as_ref()
    }

    /// Counts up when the draw list can change while the layout and the band stay the same:
    /// a letter layer is attached, or a cut path starts or stops drawing its pieces. It starts
    /// at 0 and wraps. A host that keeps a draw list keys it on this number too.
    ///
    /// It never stays the same when the drawn set changes. It can count up with no visible
    /// change: a second attach of the same layer, or a swap outside the band a host draws.
    /// Colours that move leave it alone. On a page with no letter layer it stays 0, and a
    /// host that never attaches one need not read it. Like the draw list, it answers as of the
    /// last refresh: see [`Page::refresh_display`].
    pub fn draw_revision(&self) -> u32 {
        self.draw_revision
    }

    /// Apply pending rule changes to the colours, the targets and the cut paths that draw
    /// their pieces. Every call that reads colours, and [`Page::tick`], does it first. The
    /// draw list and [`Page::draw_revision`] take `&self` and answer for the page as it is, so
    /// a Rust host that adds a rule and asks for either before anything else calls this
    /// first. The C calls `qvp_layout_draw_list` and `qvp_layout_draw_revision` call it
    /// themselves. It does nothing when no rule or state changed since the last refresh.
    pub fn refresh_display(&mut self) {
        self.refresh_targets();
    }

    /// Everything the current layout draws, in drawing order: each path once under the
    /// placement it belongs to, and again for every row a decoration is repeated over.
    ///
    /// This is the whole of what a renderer needs to know about a laid-out page. The paths a
    /// layout leaves out never appear, a sajdah line stroked over two rows appears twice, and a
    /// printed page hands back each path under its own line — so one loop draws any page, and
    /// no host has to know which of those cases it is in.
    ///
    /// With a letter layer, a cut path whose pieces differ in colour is listed as its pieces,
    /// in its place and under its placement. Every other cut path is listed whole, and its
    /// pieces are not listed. The list holds the rules as of the last refresh: see
    /// [`Page::refresh_display`] and [`Page::draw_revision`].
    pub fn layout_draw_list(&self) -> Vec<Draw> {
        self.layout_draw_list_in(None)
    }

    /// The same, holding it to a band of the laid-out page: `(top, bottom)` in viewport px, as
    /// `Layout::line_slots` and every `…_view` answer are. Nothing else is drawn.
    ///
    /// This is what keeps a reflowed page smooth under a finger. The page is taller than the
    /// screen on purpose — at the largest step it is five screens of ink — and a renderer that
    /// walks the whole page on every frame spends most of it on rows nobody can see. The band a
    /// host asks for is its viewport, usually with a screen of slack either side so a fast drag
    /// has somewhere to go.
    pub fn layout_draw_list_in(&self, band: Option<(f32, f32)>) -> Vec<Draw> {
        self.with_layout_draw_list(band, <[Draw]>::to_vec)
    }

    /// Lend the same list to `f` instead of copying it. The current layout keeps the last list
    /// it built and the band it was for, so a host that asks for the count and then for the
    /// list in one frame builds it once, and a band that moves every frame reuses the memory.
    pub fn with_layout_draw_list<R>(&self, band: Option<(f32, f32)>, f: impl FnOnce(&[Draw]) -> R) -> R {
        let Some(l) = self.current_layout() else { return f(&[]) };
        let key = Some(band.map(|(top, bottom)| (top.to_bits(), bottom.to_bits())));
        let mut cache = l.draw_list.0.borrow_mut();
        if cache.band != key {
            // Marked empty first, so a list left half built is never read as complete.
            cache.band = None;
            cache.list.clear();
            self.build_draw_list(l, band, &mut cache.list);
            cache.band = key;
        }
        f(&cache.list)
    }

    fn build_draw_list(&self, l: &Layout, band: Option<(f32, f32)>, out: &mut Vec<Draw>) {
        match self.letters.as_deref() {
            // a page with no layer builds the list it built before the layer existed
            None => self.build_draw_list_with(l, band, out, |path| self.data.paths[path as usize].bbox, |_| None),
            Some(lt) => self.build_draw_list_with(
                l,
                band,
                out,
                |path| lt.path_box(&self.data, path),
                |path| lt.drawn_pieces(path),
            ),
        }
    }

    /// The draw list, with `bbox` the box of any path and `pieces` the pieces a page path
    /// draws in its place now.
    fn build_draw_list_with(
        &self,
        l: &Layout,
        band: Option<(f32, f32)>,
        out: &mut Vec<Draw>,
        bbox: impl Fn(u32) -> qvp_format::IBox,
        pieces: impl Fn(u32) -> Option<std::ops::Range<u32>>,
    ) {
        let q = self.quant();
        // A path is kept when its ink reaches into the band. Its box is in page units, so it
        // goes through the placement it is drawn under and then the layout's own scale. A
        // piece is tested by its own box, which can reach past its word's.
        let visible = |path: u32, placement: &Placement| -> bool {
            let Some((top, bottom)) = band else { return true };
            let bb = bbox(path);
            let (y0, y1) = (bb.y0 as f32 / q, bb.y1 as f32 / q);
            let at = |y: f32| l.offset_y + l.scale * (placement.ky * y + placement.dy);
            at(y1) >= top && at(y0) <= bottom
        };
        // A page path, or the pieces it draws in its place, under one placement.
        let push = |out: &mut Vec<Draw>, path: u32, placement: u32, at: &Placement| match pieces(path) {
            Some(pieces) => out.extend(pieces.filter(|&p| visible(p, at)).map(|p| Draw { path: p, placement })),
            None if visible(path, at) => out.push(Draw { path, placement }),
            None => {}
        };
        let group = |i: usize| l.groups.get(i).copied().unwrap_or(Placement::IDENTITY);
        // the page's own paths: a letter layer's pieces come after them in the table, and are
        // listed only in place of their cut path
        let n = self.data.paths.len();
        out.reserve(n);
        for path in 0..n as u32 {
            if l.omitted_paths.binary_search(&path).is_ok() {
                continue;
            }
            let placement =
                if l.path_group.is_empty() { self.geom.table[path as usize].line } else { l.path_group[path as usize] };
            push(out, path, placement, &group(placement as usize));
        }
        if let Some(r) = &l.reflow {
            let base = l.groups.len() as u32;
            for (i, rep) in r.repeats.iter().enumerate() {
                for path in rep.first_path..rep.first_path + rep.n_paths {
                    push(out, path, base + i as u32, &rep.placement);
                }
            }
        }
    }

    /// The zoom each step of a reader's zoom control lands on for this page.
    ///
    /// Zoom is continuous, but the rows are not: a word stops fitting and the page rearranges,
    /// so some zooms break a page well and the zoom a hair above breaks it badly. A reader
    /// stepping through fixed sizes never has to find the good ones. The engine searches a
    /// band around each nominal zoom and returns the one whose rows come out best, which is a
    /// property of the page and the layout, so a host works it out once and keeps it.
    ///
    /// The returned zooms rise, and each is at least 8% above the one before it, so the steps
    /// stay apart. `nominals` empty takes [`defaults::ZOOM_LEVEL_NOMINALS`], `band` of 0 takes
    /// [`defaults::ZOOM_LEVEL_BAND`]. The printed page, zoom 1, is not among them: it is the
    /// step every control starts from.
    pub fn zoom_levels(&mut self, spec: &LayoutSpec, nominals: &[f32], band: f32) -> Vec<f32> {
        let owned;
        let nominals = if nominals.is_empty() {
            owned = defaults::ZOOM_LEVEL_NOMINALS.to_vec();
            &owned[..]
        } else {
            nominals
        };
        let mut out: Vec<f32> = Vec::with_capacity(nominals.len());
        let mut floor = 1.0 + defaults::ZOOM_LEVEL_STEP;
        for &nominal in nominals {
            let cand = self.zoom_level_candidates(spec, nominal, band, floor);
            let pick =
                cand.iter().fold((f32::INFINITY, cand[0].0), |best, &(z, c)| if c < best.0 { (c, z) } else { best }).1;
            out.push(pick);
            floor = pick * 1.08;
        }
        out
    }

    /// The zoom each step of this page's zoom control lands on, lowest first, read from the
    /// table the engine carries. The printed page, zoom 1, is the step every control starts
    /// from and is not among them.
    ///
    /// There is one table a mushaf, for the Hafs KFGQPC data of 1441 AH and of 1405 AH, and a
    /// table holds its own pages only: a page is looked up by number and then has to match the
    /// fingerprint of the page the steps were searched on. A page whose words or decorations
    /// moved since is not in it, and searches.
    ///
    /// The steps were chosen for the engine's own breaking and spacing, and for the whole
    /// mushaf at once, so the ink changes size as little as it can from one page to the next.
    /// A reader who changes a spacing knob keeps these steps and gets a page laid out with the
    /// settings they asked for, so a spacing knob never resizes the text. A page no table
    /// covers, such as any page of another mushaf, falls back to [`Page::zoom_levels`], which
    /// searches.
    pub fn zoom_steps(&mut self, spec: &LayoutSpec) -> Vec<f32> {
        if let Some(row) = self.shipped_zoom_steps() {
            return row.to_vec();
        }
        // a page the table does not cover searches, once: the answer is the page's, so a
        // second call cannot put 40 ms into a reader's hands
        if self.searched_steps.is_none() {
            self.searched_steps = Some(self.zoom_levels(spec, &[], 0.0));
        }
        self.searched_steps.clone().unwrap_or_default()
    }

    fn shipped_zoom_steps(&self) -> Option<&'static [f32; 3]> {
        let (page, fingerprint) = (self.page_number(), self.zoom_fingerprint());
        // one table a mushaf, and a table answers only for the pages it was searched on
        crate::zoom_table::steps(page, fingerprint).or_else(|| crate::zoom_table_1405::steps(page, fingerprint))
    }

    /// True when [`Page::zoom_steps`] reads this page's steps from the shipped table.
    #[doc(hidden)]
    pub fn has_shipped_zoom_steps(&self) -> bool {
        self.shipped_zoom_steps().is_some()
    }

    /// What tells this page from the page with the same number in another mushaf: a hash of the
    /// page's size and of where its words and decorations stand. For the table's generator.
    #[doc(hidden)]
    pub fn zoom_fingerprint(&self) -> u64 {
        let d = &self.data;
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut put = |v: u32| {
            for b in v.to_le_bytes() {
                h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        put(d.header.quant as u32);
        put(d.header.width.to_bits());
        put(d.header.height.to_bits());
        put(d.lines.len() as u32);
        put(d.words.len() as u32);
        for w in &d.words {
            put(w.surah as u32);
            put(w.ayah as u32);
            put(w.word as u32);
            put(w.line_index as u32);
            for v in [w.bbox.x0, w.bbox.y0, w.bbox.x1, w.bbox.y1] {
                put(v as u32);
            }
        }
        for deco in &d.decorations {
            put(deco.line as u32);
            for v in [deco.bbox.x0, deco.bbox.y0, deco.bbox.x1, deco.bbox.y1] {
                put(v as u32);
            }
        }
        h
    }

    /// Every zoom the search considers for one step, with what its rows cost: what
    /// [`Page::zoom_levels`] picks the least of. A generator choosing the steps for a whole
    /// mushaf uses this to weigh a page's own rows against how much the ink changes size from
    /// the page before it.
    pub fn zoom_level_candidates(&mut self, spec: &LayoutSpec, nominal: f32, band: f32, floor: f32) -> Vec<(f32, f32)> {
        let band = if band > 0.0 { band } else { defaults::ZOOM_LEVEL_BAND };
        let reflow = spec.reflow.unwrap_or_default();
        let cap = self.reflow_max_zoom(&reflow);
        let floor = floor.max(1.0 + defaults::ZOOM_LEVEL_STEP);
        let (lo, hi) = ((nominal * (1.0 - band)).max(floor), (nominal * (1.0 + band)).min(cap));
        let mut out = Vec::new();
        let mut z = lo;
        while z <= hi + 1e-6 {
            let mut total = 0.0;
            for step in [-defaults::ZOOM_LEVEL_STEP, 0.0, defaults::ZOOM_LEVEL_STEP] {
                let zz = (z + step).clamp(1.0 + defaults::ZOOM_LEVEL_STEP, cap);
                total += self.zoom_cost(spec, &reflow, zz, nominal);
            }
            out.push((z, total));
            z += defaults::ZOOM_LEVEL_STEP;
        }
        if out.is_empty() {
            out.push((lo.min(hi).min(cap), 0.0));
        }
        out
    }

    /// What the rows of this page cost at one zoom: how short its rows come out, how much they
    /// differ from the row above, how tall the page grows, and how far the zoom is from the one
    /// the reader asked for. Lower is better. The row that ends the page is not counted, since
    /// it is short only because the text ran out.
    fn zoom_cost(&mut self, spec: &LayoutSpec, reflow: &ReflowSpec, zoom: f32, nominal: f32) -> f32 {
        let l = self.layout_reflow(spec, &ReflowSpec { zoom, ..*reflow });
        let Some(flow) = l.reflow.as_ref() else { return f32::INFINITY };
        let q = self.quant();
        let mut fills: Vec<f32> = Vec::with_capacity(flow.row_words.len());
        for words in flow.row_words.iter() {
            if words.is_empty() {
                continue;
            }
            let (mut x0, mut x1) = (f32::MAX, f32::MIN);
            for &wi in words {
                let w = &self.data.words[wi as usize];
                let p = flow.word_place[wi as usize];
                x0 = x0.min(p.apply(w.bbox.x0 as f32 / q, 0.0).0);
                x1 = x1.max(p.apply(w.bbox.x1 as f32 / q, 0.0).0);
            }
            fills.push((x1 - x0) / flow.row_w);
        }
        fills.pop();
        if fills.is_empty() {
            return 0.0;
        }
        let n = fills.len() as f32;
        let short: f32 = fills.iter().map(|v| (0.75 - v).max(0.0).powi(2)).sum::<f32>() / n;
        let steps: f32 = fills.windows(2).map(|p| (p[1] - p[0]).powi(2)).sum::<f32>() / n;
        let height = flow.row_words.len() as f32 / 15.0 / zoom;
        let near = (zoom / nominal).ln();
        3.0 * short + steps + 0.10 * height + 0.8 * near * near
    }

    /// Word ink box in viewport px through the current layout (for scroll-into-view etc.).
    pub fn word_bounds_view(&self, wi: u32) -> (f32, f32, f32, f32) {
        let q = self.quant();
        let w = &self.data.words[wi as usize];
        let (x0, y0, x1, y1) = (w.bbox.x0 as f32 / q, w.bbox.y0 as f32 / q, w.bbox.x1 as f32 / q, w.bbox.y1 as f32 / q);
        match &self.layout {
            Some(l) => {
                let p = l.word_placement(wi, w.line_index as usize);
                let (ax0, ay0) = p.apply(x0, y0);
                let (ax1, ay1) = p.apply(x1, y1);
                (
                    l.offset_x + ax0 * l.scale,
                    l.offset_y + ay0 * l.scale,
                    l.offset_x + ax1 * l.scale,
                    l.offset_y + ay1 * l.scale,
                )
            }
            None => (x0, y0, x1, y1),
        }
    }
}
