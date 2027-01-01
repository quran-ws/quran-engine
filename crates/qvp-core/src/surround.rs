//! What stands around the text of a laid-out page, and how big the page comes out with it.
//!
//! A page border and the labels around it are part of the page: the padding of a layout runs
//! from the edge of the viewport to the edge of the artwork, and the content size holds all of
//! it. So a dressed page fits, fills, scrolls and zooms like a bare one.
//!
//! A bordered page is set around its text, not around its printed sheet. The print puts the
//! text column left of the middle of the sheet, by 3.4 page units on a right page and by 1.4
//! on a left one. Here the column stands in the middle of the border, and the air between the
//! two is the same on every page.
//!
//! The marks in the margin take the same room on every page of a mushaf, so its text has one
//! size. A mark has that room on its own side. A page without one stands in the middle of it,
//! and so does every page that leaves enough of the viewport free beside it. A page at the
//! binding of an open mushaf ([`crate::DressSpec::at_binding`]) has all of it on the outer side.
use crate::border::{self, Fit, Space, Text};
use crate::{defaults, LabelSide, LayoutSpec, Page};
use qvp_format::ornaments::{Border, LabelKind, Lettering};
use qvp_format::{DecoKind, PathKind};

/// The most of the page's width a border may take on each side on a phone, and the content
/// widths, in viewport px, between which that limit fades out. A deep border drawn at its
/// printed size would leave a phone too little room for the text.
const SIDE_SHARE: f32 = 0.075;
const PHONE_W: f32 = 430.0;
const TABLET_W: f32 = 700.0;
/// The least air kept above the text, as a share of the air asked for.
const LEAST_AIR: f32 = 0.4;
/// Added to the least air, in page units: the air is measured back from places far from 0, and
/// comes out a few hundred-thousandths short of what was laid.
const ROUNDING: f32 = 0.001;
/// Air between a medallion at the end of a line and the border, in page units.
const MARK_AIR: f32 = 2.0;
/// How far inside the text column the centre of a printed ring stands, in page units.
const RING_INSET: f32 = 7.0;
/// Air outside the labels, in units of the lettering.
const LABEL_AIR: f32 = 1.0;
/// Below the baseline of a page number, in units of the lettering.
const DIGIT_DESCENT: f32 = 0.2;
/// Where the labels stand when the set has no lettering: the measurements of the Hafs mushaf
/// of 1441 AH. The host then draws the labels itself.
pub(crate) const PRINTED: Lettered =
    Lettered { width: 293.23, baseline: 7.17, ascent: 13.24, number: 15.09, mark_gap: 8.25 };

/// The lengths of a lettering that make room for labels, in its own units.
#[derive(Clone, Copy)]
pub(crate) struct Lettered {
    /// The border these lengths belong to.
    pub width: f32,
    /// From the border up to the baseline of the running head, and what stands above that.
    pub baseline: f32,
    pub ascent: f32,
    /// From the border down to the baseline of the page number.
    pub number: f32,
    /// Between the border and a margin mark.
    pub mark_gap: f32,
}

/// The border and the room that stand around the text box of a page, in page units.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Surround {
    pub border: Option<Fit>,
    /// From the text box to the border's outer line, beside the text and above it.
    pub line: (f32, f32),
    /// From the text box to the edge of the artwork, without the room for labels: left, top,
    /// right, bottom.
    pub art: [f32; 4],
    /// The room for labels outside the artwork: left, top, right, bottom.
    pub room: [f32; 4],
    /// Page units for a unit of the lettering.
    pub label_unit: f32,
}

impl Surround {
    /// From the text box to the edge of everything.
    pub fn margin(&self) -> [f32; 4] {
        std::array::from_fn(|i| self.art[i] + self.room[i])
    }

    /// The same lengths on a page whose page unit is `zoom` times as big on the screen: what
    /// stands around the text keeps its size there.
    pub fn shrunk(&self, zoom: f32) -> Surround {
        let mut out = self.clone();
        for v in out.art.iter_mut().chain(&mut out.room).chain([&mut out.line.0, &mut out.line.1, &mut out.label_unit])
        {
            *v /= zoom;
        }
        if let Some(fit) = &mut out.border {
            fit.unit /= zoom;
        }
        out
    }
}

/// What a dress asks for around the text, before the page's shape is known.
struct Setting<'a> {
    border: Option<&'a Border>,
    gap: f32,
    gap_y: f32,
    /// The air above and below the text is the air beside it, as the engine laid a border
    /// before pages stated the blank of their mushaf.
    square: bool,
    least: (f32, f32),
    /// Page units wanted for a unit of the border.
    unit: f32,
    plaques: (u32, u32),
    /// The room for labels above the artwork and below it, and for a margin mark beside it.
    above: f32,
    below: f32,
    mark: f32,
    /// The side that has the room for a margin mark. `None` splits it between the two.
    /// How far the running head reaches out past the border.
    over: f32,
    mark_side: Option<LabelSide>,
    /// The page stands at the binding: the side across from `mark_side` has no room at all.
    at_binding: bool,
    label_unit: f32,
}

/// The text box of a printed page, in page units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TextBox {
    pub left: f32,
    pub width: f32,
    /// How much of the printed page above its first row is left out.
    pub head: f32,
    /// The same below its last row.
    pub foot: f32,
    /// The width of a surah band where the print of this page states it, and 0 for the text
    /// column.
    pub band: f32,
}

/// A printed layout before its lines are placed: how big the page is drawn, how much leading
/// its lines take, and what stands around them.
#[derive(Clone, Debug)]
pub(crate) struct Printed {
    pub content_w: f32,
    pub scale: f32,
    /// The rows of the grid the page sits on.
    pub nominal: f32,
    /// Leading added between two lines, in page units.
    pub delta: f32,
    /// The height of the lines with their leading, in page units, before the trim.
    pub block_h: f32,
    pub text: TextBox,
    pub around: Surround,
    /// What stays blank on the left of a page that fills its box, and above it, in viewport px.
    pub blank: (f32, f32),
    /// The height of everything, padding included, in viewport px.
    pub content_h: f32,
}

impl Setting<'_> {
    /// The room for labels on each side: left, top, right, bottom. `spare` is how much more
    /// than the room for a mark can stay blank beside the artwork.
    fn room(&self, spare: f32) -> [f32; 4] {
        let beside = self.mark + spare;
        let (outer, inner) = if self.at_binding { (beside, 0.0) } else { (self.mark, spare) };
        let left = match self.mark_side {
            Some(LabelSide::Left) => outer,
            Some(_) => inner,
            None => beside / 2.0,
        };
        [left.max(self.over), self.above, (beside - left).max(self.over), self.below]
    }

    fn text(&self, w: f32, h: f32) -> Text {
        Text { w, h, gap: self.gap, gap_y: self.gap_y, least: self.least, unit: self.unit, plaques: self.plaques }
    }

    /// The surround of a text box this big, with this border.
    fn with(&self, fit: Option<Fit>, w: f32, h: f32) -> Surround {
        let (line, art) = match (&fit, self.border) {
            (Some(fit), Some(b)) => {
                let line = ((fit.width * fit.unit - w) / 2.0, (fit.height * fit.unit * fit.tall - h) / 2.0);
                let out = fit.outsets(b);
                (line, [line.0 + out[0], line.1 + out[1], line.0 + out[2], line.1 + out[3]])
            }
            _ => ((0.0, 0.0), [0.0; 4]),
        };
        Surround { border: fit, line, art, room: self.room(0.0), label_unit: self.label_unit }
    }

    /// What goes around a page that keeps its printed lines.
    fn around(&self, w: f32, h: f32) -> Surround {
        self.with(self.border.map(|b| border::around(b, &self.text(w, h))), w, h)
    }

    /// What fills a box of `shape`, height over width, around text at least `least_h` tall,
    /// and the height the text then has. `None` when the box is too wide for that.
    fn filling(&self, w: f32, least_h: f32, shape: f32) -> Option<(Surround, f32)> {
        let (above, below) = (self.above, self.below);
        let Some(b) = self.border else {
            let h = shape * (w + self.mark) - above - below;
            return (h >= least_h).then(|| (self.with(None, w, h), h));
        };
        let space = Space { shape, above, below, beside: self.mark };
        let fit = border::filling(b, &self.text(w, least_h), &space)?;
        let h = (fit.height - 2.0 * b.inset) * fit.unit * fit.tall
            - match self.square {
                true => (fit.width - 2.0 * b.inset) * fit.unit - w,
                false => 2.0 * self.gap_y.max(self.least.1),
            };
        Some((self.with(Some(fit), w, h), h))
    }
}

impl Page {
    /// The middle of the text column, in page units: the middle of the lines that run its full
    /// width. The medallion that ends a line is a part of it: a page of short ayahs has few
    /// lines whose words alone run from edge to edge.
    pub(crate) fn column_centre(&self) -> f32 {
        *self.column_centre.get_or_init(|| {
            let (d, q) = (self.data(), self.quant());
            let mut lines: Vec<_> = d.lines.iter().map(|l| l.bbox).collect();
            for ring in d.decorations.iter().filter(|x| x.kind == DecoKind::AyahMark) {
                let line = self.geometry().table.get(ring.first_path as usize).map_or(crate::NONE, |t| t.line);
                if let Some(line) = lines.get_mut(line as usize) {
                    line.union(&ring.bbox);
                }
            }
            let of = |full: f32| -> Vec<f32> {
                (0..lines.len())
                    .filter(|&i| !self.line_is_header(i) && d.lines[i].n_words > 0)
                    .map(|i| lines[i])
                    .filter(|b| (b.x1 - b.x0) as f32 / q >= full)
                    .map(|b| (b.x0 + b.x1) as f32 / 2.0 / q)
                    .collect()
            };
            // The two opening pages have no full line: their lines are all centred.
            let mut centres = of(0.95 * self.column_width());
            if centres.is_empty() {
                centres = of(0.0);
            }
            centres.sort_by(f32::total_cmp);
            let centre = centres.get(centres.len() / 2).copied().unwrap_or(self.width() / 2.0);
            // a page of stray ink cannot push its own column off the sheet
            let off = self.width() * 0.05;
            centre.clamp(self.width() / 2.0 - off, self.width() / 2.0 + off)
        })
    }

    /// The width of the text column of this mushaf, in page units. It is the same on every
    /// page: a page of short lines is not measured from its ink.
    pub(crate) fn column_width(&self) -> f32 {
        self.width() * defaults::COLUMN
    }

    /// The text box a page border goes around. A border takes the place of the printed
    /// margins, so a crop does not change it.
    fn bordered_text(&self) -> TextBox {
        let width = self.column_width();
        let (head, foot) = self.row_blanks();
        TextBox { left: self.column_centre() - width / 2.0, width, head, foot, band: 0.0 }
    }

    /// True when the page states the blank of its mushaf. A page released before 1.0 states
    /// none, and a border stands around it as the engine of that release put it.
    fn states_blank(&self) -> bool {
        self.data().header.blank_top > 0 || self.data().header.blank_bottom > 0
    }

    /// The blank of the page box above the first row of the mushaf and below its last, in page
    /// units: no page of the mushaf draws there, so a border has one size and one place on every
    /// page. A page that does draw there, in a file that states nothing, keeps its ink clear.
    pub(crate) fn row_blanks(&self) -> (f32, f32) {
        let (d, q, h) = (self.data(), self.quant(), self.height());
        let margin = h * defaults::HEAD_MARGIN;
        if !self.states_blank() {
            return (margin, margin);
        }
        let stated = |v: u16| if v > 0 { f32::from(v) / q } else { margin };
        let ink = d.paths.iter().filter(|p| !matches!(p.kind, PathKind::PageNumber | PathKind::RunningHead));
        ink.fold((stated(d.header.blank_top), stated(d.header.blank_bottom)), |(top, bottom), p| {
            (top.min(p.bbox.y0 as f32 / q), bottom.min(h - p.bbox.y1 as f32 / q))
        })
    }

    /// The frame of this page's own print, and the text box that stands in the middle of it.
    /// `None` when the page is not of that frame's mushaf, or the host asks for something the
    /// print has not: a page that fills its box, other air, another size of frame, or leading
    /// between the lines. Such a page takes the counts that fit it.
    fn own_print(&self, spec: &LayoutSpec) -> Option<(Fit, TextBox)> {
        let dress = &self.dress.as_ref()?.worn;
        let b = dress.frame()?.border()?;
        let printed = b.printed.as_deref()?;
        let place = printed.place.as_ref()?;
        let worn = &dress.spec;
        let as_printed = worn.gap == crate::DressSpec::default().gap
            && worn.gap_y.is_none()
            && (worn.page_frame_scale <= 0.0 || worn.page_frame_scale == 1.0)
            && spec.line_spacing == 1.0
            && !spec.fill_height
            && spec.reflow.is_none_or(|r| r.zoom <= 1.0 + 1e-4);
        let (d, quant) = (self.data(), self.quant());
        let same = |a: f32, b: f32| (a - b).abs() < 0.006;
        let of_this_mushaf = same(self.width(), place.size[0])
            && same(self.height(), place.size[1])
            && same(f32::from(d.header.blank_top) / quant, place.blank[0])
            && same(f32::from(d.header.blank_bottom) / quant, place.blank[1]);
        // the two opening pages are set in a frame of their own
        if !as_printed || !of_this_mushaf || self.is_opening_page() {
            return None;
        }
        let [x, y, w, h] = if self.is_right_page() { place.right } else { place.left };
        let sides = border::Sides::printed(printed);
        let width = border::side_length(b, &sides.top, false);
        let height = border::side_length(b, &sides.upright, true);
        let mut fit = Fit { sides, unit: 1.0, width, height, tall: 1.0 };
        let [left, top, right, bottom] = fit.outsets(b);
        // the whole drawing takes the box the print has it in
        fit.unit = w / (width + left + right);
        fit.tall = h / ((height + top + bottom) * fit.unit);
        let centre = (x + left * fit.unit + fit.width * fit.unit / 2.0, y + h / 2.0);
        let middle = centre.1 + (top - bottom) * fit.unit * fit.tall / 2.0;
        let head = f32::from(d.header.blank_top) / quant;
        let column = self.column_width();
        let text = TextBox {
            left: centre.0 - column / 2.0,
            width: column,
            head,
            foot: head + self.height() - 2.0 * middle,
            band: place.band,
        };
        Some((fit, text))
    }

    /// What this page's dress asks for around the text, drawn `content_w` px wide. `None`
    /// when it wears neither a border nor labels.
    fn setting(&self, content_w: f32) -> Option<Setting<'_>> {
        let worn = &self.dress.as_ref()?.worn;
        let spec = &worn.spec;
        let border = worn.frame().and_then(|o| o.border());
        let (surah, division, number) = spec.label_groups();
        let marks = spec.labels & crate::LABELS_MARGIN_MARK != 0;
        if border.is_none() && !(surah || division || number || marks) {
            return None;
        }
        let lettering = worn.lettering();
        let l = lettering.map_or(PRINTED, |l| Lettered {
            width: l.border_width,
            baseline: l.surah.baseline.max(l.division.baseline),
            ascent: ascent(l, surah, division),
            number: l.page_number,
            mark_gap: l.mark_gap,
        });
        let label_scale = if spec.label_scale > 0.0 { spec.label_scale } else { 1.0 };
        let label_unit = self.width() * defaults::BORDER_WIDTH / l.width * label_scale;
        let (mut above, mut below) = (0.0, 0.0);
        // The room for labels and the plaques of a border are on the opening pages too, empty
        // there, so a border has one size and one place when the reader turns to page 3.
        let plaques = match border.is_some_and(Border::has_label_places) {
            true => (surah as u32 + division as u32, number as u32),
            false => {
                if surah || division {
                    above = (l.baseline + l.ascent + LABEL_AIR) * label_unit;
                }
                if number {
                    below = (l.number + DIGIT_DESCENT + LABEL_AIR) * label_unit;
                }
                (0, 0)
            }
        };
        let mark = if marks { (l.mark_gap + worn.mark_width + LABEL_AIR) * label_unit } else { 0.0 };
        // names that reach out past the border get that much room beside it, so none is cut
        let over = match lettering {
            Some(l) if border.is_some() && (surah || division) => {
                (-l.surah.inset.min(l.division.inset)).max(0.0) * label_unit
            }
            _ => 0.0,
        };
        let outer = if self.is_right_page() { LabelSide::Right } else { LabelSide::Left };
        let mark_side = (worn.has_margin_mark || spec.at_binding).then_some(outer);
        let gap = spec.gap.max(0.0);
        let square = spec.gap_y.is_none() && !self.states_blank();
        let gap_y = match spec.gap_y {
            Some(v) => v.max(0.0),
            None if square => gap,
            None => defaults::BORDER_GAP_Y,
        };
        let mut least = (LEAST_AIR * gap + ROUNDING, LEAST_AIR * gap_y + ROUNDING);
        if let Some(reach) = worn.mark_half_width {
            least.0 = least.0.max(reach - RING_INSET + MARK_AIR);
        }
        let unit = border.map_or(1.0, |b| {
            let opening = self.column_width() + 2.0 * gap.max(least.0);
            let wanted = |page_w: f32| wanted_unit(b, opening, spec.page_frame_scale, page_w);
            if !spec.at_binding || mark <= 0.0 {
                return wanted(content_w);
            }
            // The room beside a page at the binding is no part of the page: counted in, it would
            // make the border deeper and the text smaller than on the same page without marks.
            // How wide the page is without it hangs on the border's size, and settles in a few turns.
            (0..4).fold(wanted(content_w), |unit, _| {
                let page_w = opening + 2.0 * (b.inset + b.outset) * unit;
                wanted(content_w * page_w / (page_w + mark))
            })
        });
        // a square border wants the same air all round, so where a margin mark widens the air
        // beside the text it widens the air above it too
        let gap_y = if square { gap_y.max(least.0) } else { gap_y };
        Some(Setting {
            border,
            gap,
            gap_y,
            square,
            least,
            unit,
            plaques,
            above,
            below,
            mark,
            over,
            mark_side,
            at_binding: spec.at_binding,
            label_unit,
        })
    }

    /// True for the first two pages, the opening of a mushaf. The King Fahd Complex prints them
    /// with no running head, no page number and no mark in the margin.
    pub(crate) fn is_opening_page(&self) -> bool {
        self.page_number() <= 2
    }

    /// True for a page on the right of an open mushaf: an odd one.
    pub(crate) fn is_right_page(&self) -> bool {
        self.page_number() % 2 == 1
    }

    /// True when the page wears a border or labels, so there is something around its text.
    pub(crate) fn wears_surround(&self) -> bool {
        self.setting(f32::INFINITY).is_some()
    }

    /// The left and right edges of a surah band on the printed lines, in page units: the text
    /// column, held inside the text box and centred where the print centres its titles.
    pub(crate) fn printed_column(&self, text: &TextBox) -> (f32, f32) {
        // a band of a stated width stands in the middle of its frame, as the text box does
        if text.band > 0.0 {
            let centre = text.left + text.width / 2.0;
            return (centre - text.band / 2.0, centre + text.band / 2.0);
        }
        let centre = self.column_centre();
        let half = (self.column_width() / 2.0).min(centre - text.left).min(text.left + text.width - centre);
        (centre - half.max(0.5), centre + half.max(0.5))
    }

    /// The same edges on rows `row_w` wide that start at 0, with the page reflowed at `zoom`.
    /// `laid` holds the left and right edges of the laid-out text box. The column stands in the
    /// middle of the rows, and inside a border (`framed`) in the middle of the box.
    pub(crate) fn row_column(&self, row_w: f32, zoom: f32, laid: (f32, f32), framed: bool) -> (f32, f32) {
        let centre = if framed { (laid.0 + laid.1) / 2.0 } else { row_w / 2.0 };
        let half = (self.column_width() / zoom / 2.0).min(centre - laid.0).min(laid.1 - centre);
        (centre - half.max(0.5), centre + half.max(0.5))
    }

    /// What stands around the page where it is not laid out for a screen: the printed page.
    pub(crate) fn unlaid(&self) -> Printed {
        self.printed(&LayoutSpec { viewport_w: TABLET_W, ..LayoutSpec::default() })
    }

    /// The middle of the line or row a word is on, in the space of the current layout.
    pub(crate) fn laid_line_centre(&self, word: u32) -> Option<f32> {
        let line = self.data().words.get(word as usize)?.line_index as usize;
        match &self.layout {
            Some(l) => match &l.reflow {
                Some(flow) => {
                    let (top, bottom) = *flow.row_band.get(*flow.word_row.get(word as usize)? as usize)?;
                    Some((top + bottom) / 2.0)
                }
                None => Some(l.line_placement(line).apply(0.0, self.line_center(line)).1),
            },
            None => Some(self.line_center(line)),
        }
    }

    /// The printed layout of `spec`, up to the placing of its lines.
    pub(crate) fn printed(&self, spec: &LayoutSpec) -> Printed {
        self.printed_as(spec, spec.fill_height)
    }

    /// The same, and `fills` says whether the page grows to fill its box. A short page keeps
    /// the rows of a full one either way.
    pub(crate) fn printed_as(&self, spec: &LayoutSpec, fills: bool) -> Printed {
        let mut content_w = self.content_width(spec);
        let avail_w = (content_w - spec.pad_left - spec.pad_right).max(1.0);
        let avail_h = (spec.viewport_h - spec.pad_top - spec.pad_bottom).max(1.0);
        let n = self.data().lines.len();
        let nominal = self.grid_lines(spec).max(n as u32).max(2) as f32;
        // An opening page in a page frame has the frame of every other page, so it is measured
        // as a full page is: not as a short one, and at the pitch of a full page's rows, which
        // its own centred lines do not have.
        let framed = self.is_framed_opening();
        let on_grid = spec.fill_height && (n as f32) < nominal && !framed;
        let ph = self.height();
        let natural = match framed {
            true => {
                let (head, foot) = self.row_blanks();
                (ph - head - foot) / nominal
            }
            false => self.line_spacing(),
        };
        // the lines at the printed spacing, the least a page is laid out at
        let setting = self.setting(avail_w);
        // a page in the frame of its own print is that print, scaled as one piece
        let own = self.own_print(spec);
        let on_grid = on_grid && own.is_none();
        let floor = if on_grid { nominal * natural } else { ph };
        let text = match setting.as_ref().is_some_and(|s| s.border.is_some()) {
            _ if own.is_some() => own.as_ref().map_or_else(|| self.bordered_text(), |o| o.1),
            true => self.bordered_text(),
            false => {
                let (left, right) = self.dressed_crop(spec.crop_left, spec.crop_right);
                TextBox { left, width: (self.width() - left - right).max(1.0), head: 0.0, foot: 0.0, band: 0.0 }
            }
        };
        let trim = text.head + text.foot;
        let delta_of = |block_h: f32| match on_grid {
            _ if own.is_some() => 0.0,
            true => (block_h / nominal - natural).max(0.0),
            false => ((block_h - ph) / (nominal - 1.0)).max(0.0),
        };
        let leading = (natural * (spec.line_spacing - 1.0)).max(0.0);
        let fixed = if spec.fill_height { floor } else { ph + (nominal - 1.0) * leading };
        let mut blank = (0.0, 0.0);
        let (scale, block_h, around) = match &setting {
            None => {
                let scale = avail_w / text.width;
                (scale, if fills { (avail_h / scale).max(floor) } else { fixed }, Surround::default())
            }
            Some(s) => {
                let filled = match fills {
                    true => s.filling(text.width, floor - trim, avail_h / avail_w),
                    false => None,
                };
                let filled_box = filled.is_some();
                let (mut around, h) = match &own {
                    Some((fit, text)) => {
                        let h = ph - text.head - text.foot;
                        (s.with(Some(fit.clone()), text.width, h), h)
                    }
                    None => filled.unwrap_or_else(|| (s.around(text.width, fixed - trim), fixed - trim)),
                };
                let [left, top, right, bottom] = around.margin();
                let (wide, tall) = (text.width + left + right, h + top + bottom);
                // A page as tall as its box leaves some of the width free. The side without a
                // mark takes as much room there as the side with one, so the page stands in the
                // middle and gets no smaller.
                // At the binding there is nothing to balance: the room is all on the outer side.
                let most = if s.at_binding { 0.0 } else { s.mark };
                let spare = (avail_w / avail_h * tall - wide).clamp(0.0, most);
                let wide = wide + spare;
                let mut scale = avail_w / wide;
                if filled_box {
                    scale = scale.min(avail_h / tall);
                    let beside = avail_w - wide * scale;
                    let left = match s.mark_side {
                        Some(LabelSide::Left) if s.at_binding => beside,
                        Some(_) if s.at_binding => 0.0,
                        _ => beside / 2.0,
                    };
                    blank = (left, (avail_h - tall * scale) / 2.0);
                }
                // A page held narrower than the viewport has more room beside it.
                let more = ((spec.viewport_w - content_w) / scale).clamp(0.0, most - spare);
                content_w = (content_w + more * scale).min(spec.viewport_w);
                around.room = s.room(spare + more);
                (scale, h + trim, around)
            }
        };
        let [_, top, _, bottom] = around.margin();
        let tall = (block_h - trim + top + bottom) * scale + 2.0 * blank.1;
        Printed {
            content_w,
            scale,
            nominal,
            delta: if spec.fill_height { delta_of(block_h) } else { leading },
            block_h,
            text,
            around,
            blank,
            content_h: spec.pad_top + tall + spec.pad_bottom,
        }
    }

    /// The surround of a page that `zoom` reflowed onto rows whose ink is `ink_h` page units
    /// tall, from the surround `printed` it has at its printed size, and the height its text
    /// box then has. Nothing in it changes size on the screen: the sides grow by whole repeats,
    /// and never get shorter than on the printed page.
    ///
    /// The air above and below the ink comes to the air beside it: `beside` is how far the ink
    /// of the rows stays inside the text box on its closer side, and `grown`, 0 to 1, how much
    /// of the way the reader has come from the printed page to enlarged text. A `gap_y` the
    /// host names is kept, and so is the border of a page released before 1.0.
    pub(crate) fn reflowed_surround(
        &self,
        printed: &Surround,
        zoom: f32,
        ink_h: f32,
        beside: f32,
        grown: f32,
    ) -> (Surround, f32) {
        let mut out = printed.shrunk(zoom);
        let worn = self.dress.as_ref().map(|d| &d.worn);
        let Some(b) = worn.and_then(|w| w.frame()).and_then(|o| o.border()) else { return (out, ink_h) };
        let Some(fit) = &mut out.border else { return (out, ink_h) };
        // a square border takes the air beside the text; any other grows to it from the air of
        // the printed page, which keeps its own rows
        let own = worn.is_some_and(|w| w.spec.gap_y.is_none());
        let air = match (own, self.states_blank()) {
            (false, _) => out.line.1,
            (true, false) => out.line.0,
            // as much as beside the ink, more or less than the printed page has
            (true, true) => out.line.1 + (out.line.0 + beside - out.line.1) * grown,
        };
        let down = fit.unit * fit.tall;
        let gap = air - b.inset * down;
        let run = border::run_of_at_least(b, (ink_h + 2.0 * gap) / down + 2.0 * b.inset);
        if run.length > fit.height {
            fit.sides.upright = run.links(b, true);
            fit.height = run.length;
        }
        let h = fit.height * down - 2.0 * air;
        out.art[1] += air - out.line.1;
        out.art[3] += air - out.line.1;
        out.line.1 = air;
        (out, h)
    }
}

/// The highest a label of these kinds stands over its baseline.
fn ascent(l: &Lettering, surah: bool, division: bool) -> f32 {
    let wanted = |k: LabelKind| match k {
        LabelKind::Surah => surah,
        LabelKind::Juz | LabelKind::Hizb => division,
        LabelKind::Digit => false,
    };
    l.labels.iter().filter(|l| wanted(l.kind)).map(|l| l.baseline).fold(0.0, f32::max)
}

/// The size wanted for a unit of a border around an opening this wide, for a page `content_w`
/// px wide. A `size` of 1 is the printed proportion. 0 is that too, until the page is so narrow
/// that the border would take too much of it.
fn wanted_unit(b: &Border, opening: f32, size: f32, content_w: f32) -> f32 {
    let printed = opening / (b.width - 2.0 * b.inset).max(f32::EPSILON);
    if size > 0.0 {
        return printed * size;
    }
    let depth = b.inset + b.outset;
    // the unit at which each side takes its share of the whole width
    let limited = SIDE_SHARE * opening / (depth * (1.0 - 2.0 * SIDE_SHARE)).max(f32::EPSILON);
    let wide = ((content_w - PHONE_W) / (TABLET_W - PHONE_W)).clamp(0.0, 1.0);
    let limit = limited + (printed.max(limited) - limited) * wide;
    printed.min(limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{mushaf, mushaf_page, ornaments, COLUMN_CENTRE, COLUMN_W};
    use crate::{DressSpec, ReflowSpec, LABELS_ALL, LABELS_MARGIN_MARK};
    use qvp_format::ornaments::{Extra, PrintedFrame, PrintedPlace, Step};
    use qvp_format::testing::{ornament_set, PAGE_FRAME, PLAQUED_FRAME};

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 2e-2
    }
    fn screen(w: f32, h: f32) -> LayoutSpec {
        LayoutSpec { viewport_w: w, viewport_h: h, ..LayoutSpec::default() }
    }

    #[test]
    fn the_text_column_is_found_whatever_ends_its_lines() {
        assert!(near(mushaf(3).column_centre(), COLUMN_CENTRE[0]) && near(mushaf(4).column_centre(), COLUMN_CENTRE[1]));
        assert!((mushaf(3).column_width() - COLUMN_W).abs() < 0.1);
        // Every line of this page ends in a medallion, so no line's words alone reach the edge.
        let mut data = mushaf_page(3, 0);
        let keep = [2, 5, 9, 12, 14];
        for (i, line) in data.lines.iter_mut().enumerate() {
            if !keep.contains(&i) {
                line.n_words = 0;
            }
        }
        assert!(near(Page::from_data(data).unwrap().column_centre(), COLUMN_CENTRE[0]));
        // a page with no full line is measured from the ones it has, and stray ink cannot push
        // the column off the sheet: this one is 100 units wide with its words on the left
        let (page, ..) = crate::fixtures::page_with_surah_frame(false);
        assert!(near(page.column_centre(), 45.0), "{}", page.column_centre());
    }

    #[test]
    fn a_frame_that_states_its_height_is_drawn_that_tall() {
        let laid = |tall: f32, fill_height: bool| {
            let mut set = ornament_set();
            let Extra::Border(b) = &mut set.ornaments[PAGE_FRAME as usize].extra else { panic!() };
            b.tall = tall;
            let (inset, outset) = (b.inset, b.outset);
            let mut p = Page::from_data(mushaf_page(3, 0)).unwrap();
            let set = std::sync::Arc::new(crate::Ornaments::new(set));
            p.dress(&set, &DressSpec { page_frame: PAGE_FRAME, ..DressSpec::default() }).unwrap();
            let l = p.layout(&LayoutSpec { fill_height, ..screen(390.0, 844.0) }).clone();
            let fit = l.around.border.clone().unwrap();
            let y = fit.unit * if tall > 0.0 { tall } else { 1.0 };
            // the height of the text, and how far the drawing stands out above it
            let text = fit.height * y - 2.0 * l.around.line.1;
            assert!(near(l.around.art[1], l.around.line.1 + outset * y), "{:?}", l.around.art);
            let air = l.around.line.1 - inset * y;
            (text, air, l.content_h / l.content_w)
        };
        // a printed page: the text is the same, and the frame still has air above and below it
        let (printed, taller) = (laid(0.0, false), laid(1.1, false));
        assert!(near(printed.0, taller.0) && taller.1 >= 0.0, "{printed:?} {taller:?}");
        // a box the frame fills stays filled
        let (filled, tall_filled) = (laid(0.0, true), laid(1.1, true));
        assert!((tall_filled.2 / filled.2 - 1.0).abs() < 0.04, "{filled:?} {tall_filled:?}");
    }

    #[test]
    fn a_printed_page_shows_the_counts_of_its_own_print() {
        // a frame of 3 repeats across and 11 down: not what would be picked for this page
        let (top, side) = (3, 11);
        let dressed = |blank: f32, spec: LayoutSpec, knobs: DressSpec| {
            let mut set = ornament_set();
            let Extra::Border(b) = &mut set.ornaments[PAGE_FRAME as usize].extra else { panic!() };
            b.printed = Some(Box::new(PrintedFrame {
                turned: Default::default(),
                top: vec![Step::Edge; top],
                bottom: vec![Step::Edge; top],
                side: vec![Step::Edge; side],
                place: Some(PrintedPlace {
                    size: [345.0, 550.0],
                    blank: [blank, blank],
                    right: [-16.0, -2.0, 378.0, 554.0],
                    left: [-15.0, -2.0, 378.0, 554.0],
                    band: 300.0,
                }),
            }));
            let mut data = mushaf_page(3, 0);
            (data.header.blank_top, data.header.blank_bottom) = (1000, 1000);
            let mut p = Page::from_data(data).unwrap();
            let set = std::sync::Arc::new(crate::Ornaments::new(set));
            p.dress(&set, &DressSpec { page_frame: PAGE_FRAME, ..knobs }).unwrap();
            let l = p.layout(&spec).clone();
            (p, l)
        };
        let shows = |l: &crate::Layout| {
            let sides = &l.around.border.as_ref().unwrap().sides;
            (sides.top.len(), sides.upright.len()) == (top, side)
        };
        // a box to be filled is filled as ever, with the counts that fit it
        let filled = LayoutSpec { fill_height: true, ..screen(390.0, 844.0) };
        assert!(!shows(&dressed(10.0, filled, DressSpec::default()).1));
        for (w, h) in [(320.0, 640.0), (390.0, 844.0), (1280.0, 800.0)] {
            let (p, l) = dressed(10.0, screen(w, h), DressSpec::default());
            assert!(shows(&l), "{w}x{h}");
            // the drawing takes the box the print has it in, and the band its width
            let art = l.around.art;
            assert!(near(l.laid_width + art[0] + art[2], 378.0), "{art:?}");
            assert!(near(l.laid_height + art[1] + art[3], 554.0), "{art:?}");
            assert!(near(l.laid_left - art[0], -16.0), "{art:?}");
            assert!(near(l.column.1 - l.column.0, 300.0), "{:?}", l.column);
            // no leading: the lines stand to each other as in print
            assert!(l.line_dy.windows(2).all(|d| near(d[0], d[1])), "{:?}", l.line_dy);
            assert!(p.dress_of().unwrap().n_frame_repeats as usize == 2 * (top + side));
        }
        // a page of another mushaf, other air, another size of frame or leading takes what fits
        let another = dressed(11.0, screen(390.0, 844.0), DressSpec::default()).1;
        assert!(!shows(&another));
        let wide = DressSpec { gap: DressSpec::default().gap + 4.0, ..DressSpec::default() };
        assert!(!shows(&dressed(10.0, screen(390.0, 844.0), wide).1));
        let small = DressSpec { page_frame_scale: 0.6, ..DressSpec::default() };
        assert!(!shows(&dressed(10.0, screen(390.0, 844.0), small).1));
        let leaded = LayoutSpec { line_spacing: 1.2, ..screen(390.0, 844.0) };
        assert!(!shows(&dressed(10.0, leaded, DressSpec::default()).1));
    }

    #[test]
    fn a_deep_border_leaves_a_phone_its_text() {
        let set = ornament_set();
        let plain = set.ornaments[PAGE_FRAME as usize].border().unwrap();
        // the deepest printed border takes almost a seventh of the page on each side
        let deep = Border { inset: 25.0, outset: 5.0, ..plain.clone() };
        let opening = COLUMN_W + 24.0;
        let share = |b: &Border, size: f32, content_w: f32| {
            let side = (b.inset + b.outset) * wanted_unit(b, opening, size, content_w);
            side / (opening + 2.0 * side)
        };
        let printed = share(&deep, 1.0, 390.0);
        assert!(printed > 0.12, "{printed}");
        assert!(near(share(&deep, 0.0, 320.0), SIDE_SHARE) && near(share(&deep, 0.0, 430.0), SIDE_SHARE));
        // the limit fades out on the way to a tablet
        let half_way = share(&deep, 0.0, 565.0);
        assert!(half_way > SIDE_SHARE && half_way < printed, "{half_way}");
        assert!(near(share(&deep, 0.0, 700.0), printed) && near(share(&deep, 0.0, 5120.0), printed));
        // a slim border has its printed size everywhere, and a size the host names is used as it is
        assert!(near(share(plain, 0.0, 320.0), share(plain, 1.0, 1000.0)));
        assert!(near(wanted_unit(&deep, opening, 0.5, 320.0), 0.5 * wanted_unit(&deep, opening, 1.0, 1000.0)));
    }

    #[test]
    fn a_right_and_a_left_page_have_the_same_surround() {
        let set = ornaments();
        for page_frame in [PAGE_FRAME, PLAQUED_FRAME] {
            // a page with a mark in its margin, or without one
            let around = |number: u16, quarter: u16, h: f32| {
                let mut p = Page::from_data(mushaf_page(number, quarter)).unwrap();
                p.dress(&set, &DressSpec { page_frame, labels: LABELS_ALL, ..DressSpec::default() }).unwrap();
                p.layout(&LayoutSpec { fill_height: true, ..screen(390.0, h) }).around.clone()
            };
            for h in [844.0, 900.0, 1000.0] {
                let (r, l) = (around(3, 6, h), around(4, 6, h));
                // the room for the mark is on the outer side of each
                assert!(near(r.room[2], l.room[0]) && near(r.room[0], l.room[2]));
                assert!(r.room[2] > 5.0 * r.room[0], "{:?}", r.room);
                for bare in [around(3, 0, h), around(4, 0, h)] {
                    // a page with no mark has half of the whole on each side
                    let half = (r.room[0] + r.room[2]) / 2.0;
                    assert!(near(bare.room[0], half) && near(bare.room[2], half));
                    for with_mark in [&r, &l] {
                        assert_eq!(bare.border, with_mark.border);
                        assert_eq!((bare.room[1], bare.room[3], bare.art), (r.room[1], r.room[3], with_mark.art));
                    }
                }
            }
        }
    }

    #[test]
    fn a_mark_in_the_margin_changes_no_size_and_moves_the_page_no_more_than_it_must() {
        let set = ornaments();
        // the size of the text on the screen, how far it is off the middle, and the page
        let placed = |number: u16, quarter: u16, page_frame: u32, spec: &LayoutSpec| {
            let mut p = Page::from_data(mushaf_page(number, quarter)).unwrap();
            p.dress(&set, &DressSpec { page_frame, labels: LABELS_ALL, ..DressSpec::default() }).unwrap();
            let l = p.layout(spec).clone();
            let unit = l.scale * l.fit_scale;
            let left = l.fit_x + l.fit_scale * (l.offset_x + l.laid_left * l.scale);
            (unit, left + l.laid_width * unit / 2.0 - spec.viewport_w / 2.0, l)
        };
        // A phone has no width to spare, and a landscape screen has all it takes, also when the
        // host holds the page narrower than that.
        let screens = [
            (390.0, 844.0, 0.0, false),
            (768.0, 1024.0, 0.0, false),
            (844.0, 390.0, 0.0, true),
            (1440.0, 900.0, 0.0, true),
            (1440.0, 900.0, 1.15, true),
            (1920.0, 1080.0, 0.8, true),
        ];
        for page_frame in [crate::NONE, PAGE_FRAME, PLAQUED_FRAME] {
            for (fills, (w, h, slack, is_wide)) in [false, true].into_iter().flat_map(|f| screens.map(|s| (f, s))) {
                let pads = LayoutSpec { pad_top: 10.0, pad_bottom: 10.0, ..screen(w, h) };
                let spec = LayoutSpec { fill_height: fills, max_aspect_slack: slack, ..pads };
                let (size, off, _) = placed(4, 0, page_frame, &spec);
                assert!(off.abs() < 0.05, "{w}x{h}: {off} px off the middle with no mark");
                for (number, side) in [(3, -1.0), (4, 1.0)] {
                    let (with_mark, off, l) = placed(number, 6, page_frame, &spec);
                    assert!((with_mark / size - 1.0).abs() < 1e-3, "{w}x{h}: {with_mark} for {size}");
                    let [left, _, right, _] = l.around.room;
                    let (mark, opposite) = if side < 0.0 { (right, left) } else { (left, right) };
                    // away from the mark, by half of what the other side has less
                    let aside = side * (mark - opposite) / 2.0 * with_mark;
                    assert!((off - aside).abs() < 0.05, "{w}x{h}: {off} px off the middle for {aside}");
                    assert!(!is_wide || near(opposite, mark), "{w}x{h}: {opposite} beside {mark}");
                    // it is off the middle only where the page is as wide as the screen
                    let blank = l.viewport_w - l.content_w * l.fit_scale;
                    assert!(near(opposite, mark) || blank < 0.5, "{w}x{h}: {blank} px stay free");
                }
            }
        }
        // a host that scrolls down a page of no given height has no width to spare
        let (_, _, l) = placed(4, 6, PAGE_FRAME, &screen(390.0, f32::INFINITY));
        assert_eq!(l.around.room[2], 0.0);
    }

    #[test]
    fn a_page_at_the_binding_has_all_its_room_on_the_outer_side() {
        let set = ornaments();
        // the size of the text, the page's artwork from the left and from the right of the
        // viewport, and the page
        let placed = |number: u16, quarter: u16, dress: &DressSpec, spec: &LayoutSpec| {
            let mut p = Page::from_data(mushaf_page(number, quarter)).unwrap();
            p.dress(&set, dress).unwrap();
            let l = p.layout(spec).clone();
            let left = l.offset_x + (l.laid_left - l.around.art[0]) * l.scale;
            let right = l.offset_x + (l.laid_left + l.laid_width + l.around.art[2]) * l.scale;
            (l.scale, left, l.viewport_w - right, l)
        };
        for page_frame in [crate::NONE, PAGE_FRAME, PLAQUED_FRAME] {
            let dress = DressSpec { page_frame, labels: LABELS_ALL, at_binding: true, ..DressSpec::default() };
            for (fills, h) in [false, true].into_iter().flat_map(|f| [600.0, 844.0, 1000.0].map(|h| (f, h))) {
                let spec = LayoutSpec { fill_height: fills, ..screen(390.0, h) };
                let odd = placed(3, 6, &dress, &spec);
                // the binding is on the left of an odd page, and on the right of an even one
                assert!(near(odd.1, 0.0) && odd.2 > 5.0, "{h}: {} and {}", odd.1, odd.2);
                assert!(near(odd.3.around.room[0], 0.0) && odd.3.around.room[2] > 0.0);
                let even = placed(4, 6, &dress, &spec);
                assert!(near(even.2, 0.0) && near(even.1, odd.2), "{h}: {} and {}", even.1, even.2);
                // a page with no mark stands where a page with one does, and is as big
                for (number, marked) in [(3, &odd), (4, &even)] {
                    let bare = placed(number, 0, &dress, &spec);
                    assert!(near(bare.0, marked.0) && near(bare.1, marked.1) && near(bare.2, marked.2), "{h}");
                    assert_eq!(bare.3.around, marked.3.around);
                }
            }
        }
        // a zoomed page stands there too, with its rows broken again
        for page_frame in [crate::NONE, PAGE_FRAME] {
            let dress = DressSpec { page_frame, labels: LABELS_MARGIN_MARK, at_binding: true, ..DressSpec::default() };
            let reflow = Some(ReflowSpec { zoom: 2.0, ..ReflowSpec::default() });
            let spec = LayoutSpec { fill_height: true, reflow, keep_surround: true, ..screen(390.0, 844.0) };
            let (odd, even) = (placed(3, 6, &dress, &spec), placed(4, 6, &dress, &spec));
            assert!(near(odd.1, 0.0) && odd.2 > 5.0, "zoomed: {} and {}", odd.1, odd.2);
            assert!(near(even.2, 0.0) && near(even.1, odd.2), "zoomed: {} and {}", even.1, even.2);
            let bare = placed(3, 0, &dress, &spec);
            assert!(near(bare.0, odd.0) && near(bare.1, odd.1) && near(bare.2, odd.2), "zoomed");
        }
        // with no marks there is no room to give, and only what a border leaves blank moves
        let plain = DressSpec { page_frame: PAGE_FRAME, ..DressSpec::default() };
        let bound = DressSpec { at_binding: true, ..plain.clone() };
        let spec = LayoutSpec { fill_height: true, ..screen(390.0, 700.0) };
        let (middle, left) = (placed(3, 6, &plain, &spec), placed(3, 6, &bound, &spec));
        assert!(near(middle.1, middle.2) && near(left.1, 0.0) && near(left.2, 2.0 * middle.1));
        assert_eq!((middle.0, &middle.3.around), (left.0, &left.3.around));
    }

    #[test]
    fn the_room_beside_a_page_at_the_binding_makes_no_border_deeper() {
        // a border so deep that a narrow page holds it back, and a wider page has it deeper
        let mut set = ornament_set();
        let Extra::Border(b) = &mut set.ornaments[PAGE_FRAME as usize].extra else { panic!("a border") };
        b.outset += 20.0;
        let depth = b.inset + b.outset;
        let set = std::sync::Arc::new(crate::Ornaments::new(set));
        let mut p = mushaf(3);
        // the size wanted for the border on a page this wide, and the room for a mark
        let mut wanted = |labels: u32, at_binding: bool, w: f32| {
            let dress = DressSpec { page_frame: PAGE_FRAME, labels, at_binding, ..DressSpec::default() };
            p.dress(&set, &dress).unwrap();
            let s = p.setting(w).unwrap();
            (s.unit, s.mark)
        };
        for w in [440.0, 500.0, 600.0] {
            let (alone, _) = wanted(0, false, w);
            let (_, mark) = wanted(LABELS_MARGIN_MARK, true, w);
            // the same page, with the room for a mark beside it
            let page_w = COLUMN_W + 2.0 * DressSpec::default().gap + 2.0 * depth * alone;
            let wider = w * (page_w + mark) / page_w;
            let (beside, _) = wanted(LABELS_MARGIN_MARK, true, wider);
            assert!((beside / alone - 1.0).abs() < 5e-3, "{w}: {beside} for {alone}");
            // in the middle of its room the whole width counts, as it always has
            assert_eq!(wanted(LABELS_MARGIN_MARK, false, wider).0, wanted(0, false, wider).0);
            assert!(wanted(0, false, wider).0 > alone * 1.005, "{w}");
        }
    }

    #[test]
    fn what_stands_around_a_zoomed_page_keeps_its_size_on_the_screen() {
        let set = ornaments();
        // a page that states the blank of its mushaf, and one released before 1.0 that states none
        for (page_frame, stated) in [PAGE_FRAME, PLAQUED_FRAME].into_iter().flat_map(|f| [(f, true), (f, false)]) {
            let mut data = mushaf_page(3, 0);
            if stated {
                (data.header.blank_top, data.header.blank_bottom) = (700, 700);
            }
            let mut p = Page::from_data(data).unwrap();
            p.dress(&set, &DressSpec { page_frame, labels: LABELS_ALL, ..DressSpec::default() }).unwrap();
            let printed = p.layout(&screen(390.0, 844.0)).clone();
            let px = |l: &crate::Layout| {
                let a = &l.around;
                let border = a.border.as_ref().unwrap();
                [a.line.0, a.art[0], a.room[1], a.room[2], a.room[3], a.label_unit, border.unit].map(|v| v * l.scale)
            };
            let height = |l: &crate::Layout| l.around.border.as_ref().unwrap().height;
            for zoom in [1.4, 2.2, 4.0] {
                let reflow = Some(ReflowSpec { zoom, ..ReflowSpec::default() });
                let l = p.layout(&LayoutSpec { reflow, keep_surround: true, ..screen(390.0, 844.0) }).clone();
                assert!(px(&l).iter().zip(px(&printed)).all(|(a, b)| near(*a, b)), "zoom {zoom}: {:?}", px(&l));
                assert!(height(&l) >= height(&printed), "zoom {zoom}");
                // the air above the text is the air beside it: the border's side and what the ink
                // leaves inside the text box. On a page that states no blank, the border's side
                // alone, as the release before 1.0 did
                let (above, side) = (l.around.line.1 * l.scale, l.around.line.0 * l.scale);
                match stated {
                    true => assert!(above >= side - 2e-2, "zoom {zoom}: {above} under {side}"),
                    false => assert!(near(above, side), "zoom {zoom}: {above} beside {side}"),
                }
                // every row is inside the box
                let inside = |(top, bottom): (f32, f32)| {
                    let middle = (top + bottom) / 2.0;
                    middle > l.laid_top && middle < l.laid_top + l.laid_height
                };
                assert!(l.reflow.as_ref().unwrap().row_band.iter().all(|&row| inside(row)));
            }
        }
    }

    #[test]
    fn labels_alone_make_room_and_take_no_border() {
        let set = ornaments();
        let room = |quarter: u16, labels: u32| {
            let mut p = Page::from_data(mushaf_page(4, quarter)).unwrap();
            p.dress(&set, &DressSpec { labels, ..DressSpec::default() }).unwrap();
            let around = p.layout(&screen(390.0, 844.0)).around.clone();
            assert!(around.border.is_none() && around.art == [0.0; 4]);
            around.room.map(|v| v > 0.0)
        };
        assert_eq!(room(6, crate::LABELS_SURAH_NAME), [false, true, false, false]);
        assert_eq!(room(6, crate::LABELS_JUZ), [false, true, false, false]);
        assert_eq!(room(6, crate::LABELS_PAGE_NUMBER), [false, false, false, true]);
        assert_eq!(room(6, crate::LABELS_MARGIN_MARK), [true, false, false, false], "left of an even page");
        assert_eq!(room(0, crate::LABELS_MARGIN_MARK), [true, false, true, false], "a page with no mark");
        // a medallion or a band alone stands around nothing
        let mut p = mushaf(4);
        p.dress(&set, &DressSpec { ayah_mark: 0, surah_header: 1, ..DressSpec::default() }).unwrap();
        assert!(!p.wears_surround());
    }

    #[test]
    fn a_medallion_at_the_end_of_a_line_keeps_off_the_border() {
        let set = ornaments();
        let mut p = mushaf(3);
        let mut air = |ayah_mark_scale: f32| {
            let spec =
                DressSpec { ayah_mark: 0, page_frame: PAGE_FRAME, gap: 3.0, ayah_mark_scale, ..DressSpec::default() };
            p.dress(&set, &spec).unwrap();
            let l = p.layout(&screen(390.0, 844.0));
            let b = set.set().ornaments[PAGE_FRAME as usize].border().unwrap();
            l.around.line.0 - b.inset * l.around.border.as_ref().unwrap().unit
        };
        // the fixture's rings reach 8 units from their centre: 8 in from the edge of the column
        let (small, big) = (air(1.0), air(3.0));
        assert!(small < 9.0, "{small}");
        assert!(big >= 3.0 * 8.0 * 1.1 - RING_INSET + MARK_AIR - 0.1, "{big}");
    }
}
