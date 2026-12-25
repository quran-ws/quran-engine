//! The ornament around the words of a mark in the margin, put together from the pieces of its
//! design ([`MarginFrame`]).
//!
//! A frame is as wide as the medallion the print has in its place, and wider only for words
//! that need it. The straight lines between its two ends take up its height, so no ornament
//! changes its shape.
//!
//! Lengths are in units of the design. A length in units of the lettering says so.
use crate::dress::Tf;
use qvp_format::ornaments::{Lettering, MarginFrame, MarginMark, MarkKind, Outlines, BAR_LENGTH};

/// The size of a margin mark, in units of the lettering: the width of the widest medallion, and
/// the height of the one for a quarter.
pub(crate) const MARK_SIZE: [f32; 2] = [34.4, 71.0];
/// The height of the medallion where a juz or a hizb begins.
const TALL_MARK: f32 = 110.5;

/// What a mark asks of the frame around it, in units of the lettering.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Asked {
    /// The size of the medallion the print has there.
    size: [f32; 2],
    /// The size of the words. (0, 0) when the host writes them.
    words: [f32; 2],
    has_two_caps: bool,
}

impl Asked {
    /// What the mark `kind` asks, from its drawing in the lettering. Without one it is as big as
    /// the Hafs mushaf of 1441 AH has it.
    pub fn of(kind: MarkKind, drawing: Option<&MarginMark>) -> Asked {
        let is_tall = matches!(kind, MarkKind::Juz | MarkKind::Hizb);
        let printed = [MARK_SIZE[0], if is_tall { TALL_MARK } else { MARK_SIZE[1] }];
        match drawing {
            Some(m) => Asked { size: [m.width, m.height], words: m.words_size, has_two_caps: m.has_two_caps },
            None => Asked { size: printed, words: [0.0; 2], has_two_caps: is_tall },
        }
    }
}

/// A frame that fits one mark.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fit {
    /// Units of the lettering for each unit of the design.
    pub unit: f32,
    /// From the tip of the cap to the other end.
    pub length: f32,
    pub has_two_caps: bool,
}

/// The smallest frame that is as big as the printed medallion and has room for the words.
/// `None` for a mark of no size.
pub(crate) fn around(f: &MarginFrame, asked: &Asked) -> Option<Fit> {
    let [half, top, _] = f.text;
    let has_two_caps = asked.has_two_caps;
    let unit = (asked.size[0] / f.width).max(asked.words[0] / (2.0 * half));
    let shortest = f.cap_length + last_length(f, has_two_caps);
    let around_words = top + asked.words[1] / unit + below(f, has_two_caps);
    let length = shortest.max(asked.size[1] / unit).max(around_words);
    (unit > 0.0 && unit.is_finite() && length.is_finite()).then_some(Fit { unit, length, has_two_caps })
}

/// The width of the widest mark of a lettering in this frame, in units of the lettering. It is
/// never less than that of a mark without a frame, so the frame alone makes no page smaller.
pub(crate) fn widest(f: &MarginFrame, lettering: Option<&Lettering>) -> f32 {
    let asked = |m: &MarginMark| Asked::of(m.kind, Some(m));
    let units = lettering.map_or(&[][..], |l| &l.marks).iter().filter_map(|m| around(f, &asked(m)));
    units.map(|fit| fit.unit * f.width).fold(MARK_SIZE[0], f32::max)
}

/// The length of the piece at the lower end.
fn last_length(f: &MarginFrame, has_two_caps: bool) -> f32 {
    if has_two_caps {
        f.cap_length
    } else {
        f.foot_length
    }
}

/// How far the words stay off the lower end.
fn below(f: &MarginFrame, has_two_caps: bool) -> f32 {
    let [_, top, bottom] = f.text;
    if has_two_caps {
        top
    } else {
        bottom
    }
}

impl Fit {
    /// The size of the artwork, in units of the lettering.
    pub fn size(&self, f: &MarginFrame) -> [f32; 2] {
        [f.width * self.unit, self.length * self.unit]
    }

    /// The free place for the words: `x0, y0, x1, y1` in units of the lettering, from the top left
    /// corner of the artwork.
    pub fn place(&self, f: &MarginFrame) -> [f32; 4] {
        let ([half, top, _], middle) = (f.text, f.width / 2.0);
        [middle - half, top, middle + half, self.length - below(f, self.has_two_caps)].map(|v| v * self.unit)
    }

    /// Where the words of `mark` go in the frame, measured the same way. They stand halfway down
    /// the free place, and as far to one side as in the print, or as far as the place allows.
    pub fn words_at(&self, f: &MarginFrame, mark: &MarginMark) -> [f32; 2] {
        let [x0, y0, x1, y1] = self.place(f);
        let [w, h] = mark.words_size;
        let aside = mark.words_at[0] + (w - mark.width) / 2.0;
        let room = ((x1 - x0 - w) / 2.0).max(0.0);
        [(x0 + x1 - w) / 2.0 + aside.clamp(-room, room), (y0 + y1 - h) / 2.0]
    }

    /// Every piece of the frame and where it goes, from the tip of the cap.
    pub fn pieces(&self, f: &MarginFrame) -> Vec<(Outlines, Tf)> {
        let last = last_length(f, self.has_two_caps);
        let down = |y: f32, by: f32| Tf { d: by, f: y, ..Tf::IDENTITY };
        let mut out = vec![(f.cap, Tf::IDENTITY)];
        let bar = self.length - f.cap_length - last;
        if bar > 0.0 {
            out.push((f.bar, down(f.cap_length, bar / BAR_LENGTH)));
        }
        out.push(match self.has_two_caps {
            true => (f.cap, down(self.length, -1.0)),
            false => (f.foot, down(self.length - last, 1.0)),
        });
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use qvp_format::testing::{ornament_set, LETTERING, MARGIN_FRAME};

    /// The numbers of the frame of the Hafs mushaf, without its pieces.
    fn hafs() -> MarginFrame {
        let text = [51.0, 177.5, 23.7];
        MarginFrame { width: 137.3, cap_length: 196.21, foot_length: 17.95, text, ..MarginFrame::default() }
    }
    fn asked(size: [f32; 2], words: [f32; 2], has_two_caps: bool) -> Asked {
        Asked { size, words, has_two_caps }
    }
    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn a_frame_is_the_smallest_one_around_its_medallion_and_its_words() {
        let f = hafs();
        // the same numbers as the layout of `quran-assets` gives for these words
        let fit = around(&f, &asked([34.4, 0.0], [22.0, 18.0], true)).unwrap();
        assert!(near(fit.unit, 0.250546) && (fit.length - 426.843).abs() < 1e-2, "{fit:?}");
        let [w, h] = fit.size(&f);
        assert!(near(w, 34.4) && near(h, 106.944), "{w} x {h}");
        let [x0, y0, x1, y1] = fit.place(&f);
        assert!(near(x0, 4.4221) && near(y0, 44.4720) && near(x1 - x0, 25.5557) && near(y1 - y0, 18.0));
        // a taller medallion makes the walls longer, and nothing else
        let tall = around(&f, &asked([34.4, 110.5], [22.0, 18.0], true)).unwrap();
        assert!(near(tall.unit, fit.unit) && near(tall.size(&f)[1], 110.5));
        // words wider than their place make the whole frame bigger
        let wide = around(&f, &asked([34.4, 0.0], [30.0, 18.0], false)).unwrap();
        assert!(near(wide.unit, 30.0 / 102.0) && near(wide.place(&f)[2] - wide.place(&f)[0], 30.0));
        // no words at all leave the cap and the foot
        let bare = around(&f, &asked([34.4, 0.0], [0.0; 2], false)).unwrap();
        assert!(near(bare.length, 196.21 + 17.95), "{bare:?}");
        for size in [[0.0, 0.0], [0.0, 71.0], [f32::MAX, 71.0]] {
            assert!(around(&MarginFrame { width: 1e-9, ..hafs() }, &asked(size, [0.0; 2], false)).is_none());
        }
    }

    #[test]
    fn the_pieces_of_a_frame_meet() {
        let (set, f) = (ornament_set(), hafs());
        for has_two_caps in [true, false] {
            let fit = around(&f, &asked([34.4, 200.0], [22.0, 18.0], has_two_caps)).unwrap();
            let [(_, cap), (_, bar), (_, last)] = fit.pieces(&f)[..] else { panic!() };
            assert_eq!(cap, Tf::IDENTITY);
            assert_eq!(bar.f, f.cap_length);
            let end = bar.f + bar.d * BAR_LENGTH;
            let joint = if has_two_caps { last.d * f.cap_length + last.f } else { last.f };
            assert!(near(end, joint), "{end} {joint}");
            assert!(near(if has_two_caps { last.f } else { last.f + f.foot_length }, fit.length));
        }
        // a frame with no room between its ends has no walls to draw
        let f = set.ornaments[MARGIN_FRAME as usize].margin_frame().unwrap();
        let fit = around(f, &asked([34.0, 0.0], [0.0; 2], true)).unwrap();
        assert_eq!((fit.length, fit.pieces(f).len()), (2.0 * f.cap_length, 2));
    }

    #[test]
    fn words_stand_in_the_middle_and_as_far_aside_as_there_is_room() {
        let set = ornament_set();
        let f = set.ornaments[MARGIN_FRAME as usize].margin_frame().unwrap();
        let mark = &set.ornaments[LETTERING as usize].lettering().unwrap().marks[0];
        let fit = around(f, &Asked::of(mark.kind, Some(mark))).unwrap();
        let [x0, y0, x1, y1] = fit.place(f);
        let at = |x: f32, w: f32| {
            let m = MarginMark { words_at: [x, 0.0], words_size: [w, 16.0], ..mark.clone() };
            fit.words_at(f, &m)
        };
        // 20 units of words in a medallion of 34, one to the left of its middle
        let [x, y] = at(6.0, 20.0);
        assert!(near(x + 10.0, (x0 + x1) / 2.0 - 1.0) && near(y + 8.0, (y0 + y1) / 2.0), "{x} {y}");
        assert!(near(at(0.0, 20.0)[0], x0) && near(at(30.0, 20.0)[0], x1 - 20.0));
        // words that fill the place cannot stand aside
        assert!(near(at(0.0, x1 - x0)[0], x0));
    }

    #[test]
    fn a_mark_without_a_drawing_has_the_size_of_the_print() {
        let f = hafs();
        for (kind, has_two_caps, height) in [(MarkKind::Juz, true, 110.5), (MarkKind::Sajdah, false, 71.0)] {
            let fit = around(&f, &Asked::of(kind, None)).unwrap();
            assert!(fit.has_two_caps == has_two_caps && near(fit.size(&f)[1], height), "{kind:?}: {fit:?}");
        }
        assert_eq!(widest(&f, None), MARK_SIZE[0]);
    }
}
