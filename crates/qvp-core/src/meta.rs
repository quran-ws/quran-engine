//! Metadata read off the page: surahs, divisions, ayah_marks, sajdahs, rosettes.
use crate::{Page, NONE};
use qvp_format::atlas::Atlas;
use qvp_format::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurahInfo {
    pub number: u16,
    pub arabic: String,
    pub latin: String,
    pub english: String,
    /// "makkah" | "madinah" | ""
    pub revelation_place: String,
    pub ayah_count: u16,
    pub has_surah_header: bool,
    pub has_basmalah: bool,
    /// decoration index of the banner, or NONE
    pub surah_header_decoration: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Division {
    /// 0 juz, 1 hizb, 2 nisf, 3 rubu_al_hizb
    pub kind: u8,
    pub n: u16,
    pub surah: u16,
    pub ayah: u16,
    pub line: u8,
    pub ayah_index: u32,
}

/// A surah heading on the page: the box a frame fills, and the title ink inside it.
///
/// A host that turns `surah_header_frames` off supplies its own frame. It needs two boxes: the row
/// the heading occupies across the page's text block, and the calligraphy alone. Both leave
/// out a native frame, whether the layout draws one or not, so the same numbers work for a
/// page that carries a frame and a page that does not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurahHeader {
    pub decoration: u32,
    pub surah: u16,
    /// Line the heading sits in.
    pub line: u32,
    /// The box a frame fills: the text block's width, the heading row's height.
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    /// The title ink inside that box, with any native frame left out.
    pub title_x0: f32,
    pub title_y0: f32,
    pub title_x1: f32,
    pub title_y1: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarkerInfo {
    pub decoration: u32,
    pub surah: u16,
    pub ayah: u16,
    pub line: u32,
    /// medallion centre and radius in page units (from the ornament, or the whole group)
    pub cx: f32,
    pub cy: f32,
    pub r: f32,
    /// ornament and numeral path index ranges (NONE when absent)
    pub ornament_path: u32,
    pub ayah_number_path: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rosette {
    pub decoration: u32,
    pub surah: u16,
    pub ayah: u16,
    pub juz: u16,
    pub hizb: u16,
    pub nisf: u16,
    pub rubu_al_hizb: u16,
    pub rubu_al_hizb_in_hizb: u16,
}

/// The language of a label the engine writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
    Arabic,
}

impl Page {
    pub fn surahs(&self) -> Vec<SurahInfo> {
        let d = self.data();
        let mut out: Vec<SurahInfo> = Vec::new();
        for w in &d.words {
            if !out.iter().any(|s| s.number == w.surah) {
                out.push(SurahInfo {
                    number: w.surah,
                    arabic: String::new(),
                    latin: String::new(),
                    english: String::new(),
                    revelation_place: String::new(),
                    ayah_count: 0,
                    has_surah_header: false,
                    has_basmalah: false,
                    surah_header_decoration: NONE,
                });
            }
        }
        for (di, dc) in d.decorations.iter().enumerate() {
            if dc.kind != DecoKind::SurahName && dc.kind != DecoKind::Basmalah {
                continue;
            }
            let s = match out.iter_mut().find(|s| s.number == dc.surah) {
                Some(s) => s,
                None => {
                    out.push(SurahInfo {
                        number: dc.surah,
                        arabic: String::new(),
                        latin: String::new(),
                        english: String::new(),
                        revelation_place: String::new(),
                        ayah_count: 0,
                        has_surah_header: false,
                        has_basmalah: false,
                        surah_header_decoration: NONE,
                    });
                    out.last_mut().unwrap()
                }
            };
            if dc.text != NONE_U16 {
                let p: Vec<&str> = d.strings[dc.text as usize].split('|').collect();
                if p.len() >= 5 {
                    s.arabic = p[0].into();
                    s.latin = p[1].into();
                    s.english = p[2].into();
                    s.revelation_place = p[3].into();
                    s.ayah_count = p[4].parse().unwrap_or(0);
                }
            }
            if dc.kind == DecoKind::SurahName {
                s.has_surah_header = true;
                s.surah_header_decoration = di as u32;
            } else {
                s.has_basmalah = true;
            }
        }
        out.sort_by_key(|s| s.number);
        out
    }

    /// Divisions that start on this page, sorted by reading order.
    pub fn divisions(&self) -> Vec<Division> {
        let d = self.data();
        let mut out = Vec::new();
        for (ai, a) in d.ayahs.iter().enumerate() {
            if a.flags == 0 || a.rubu_al_hizb == 0 || a.fragment != 1 {
                continue;
            }
            let line = d
                .lines
                .get(d.words.get(a.first_word as usize).map(|w| w.line_index as usize).unwrap_or(0))
                .map_or(0, |l| l.line_number);
            let push = |out: &mut Vec<Division>, kind: u8, n: u16| {
                out.push(Division { kind, n, surah: a.surah, ayah: a.ayah, line, ayah_index: ai as u32 })
            };
            if a.flags & AF_JUZ_START != 0 {
                push(&mut out, 0, (a.rubu_al_hizb - 1) / 8 + 1);
            }
            if a.flags & AF_HIZB_START != 0 {
                push(&mut out, 1, (a.rubu_al_hizb - 1) / 4 + 1);
            }
            if a.flags & AF_NISF_START != 0 {
                push(&mut out, 2, (a.rubu_al_hizb - 1) / 2 + 1);
            }
            if a.flags & AF_RUBU_AL_HIZB_START != 0 {
                push(&mut out, 3, a.rubu_al_hizb);
            }
        }
        out
    }

    /// Drawn hizb rosettes.
    pub fn rosettes(&self) -> Vec<Rosette> {
        let d = self.data();
        d.decorations
            .iter()
            .enumerate()
            .filter(|(_, x)| x.kind == DecoKind::DivisionMark)
            .map(|(i, x)| {
                let mut r = Rosette {
                    decoration: i as u32,
                    surah: x.surah,
                    ayah: x.ayah,
                    juz: 0,
                    hizb: 0,
                    nisf: 0,
                    rubu_al_hizb: 0,
                    rubu_al_hizb_in_hizb: 0,
                };
                if x.text != NONE_U16 {
                    for kv in d.strings[x.text as usize].split(';') {
                        if let Some((k, v)) = kv.split_once('=') {
                            let n = v.parse().unwrap_or(0);
                            match k {
                                "juz" => r.juz = n,
                                "hizb" => r.hizb = n,
                                "nisf" => r.nisf = n,
                                "rubu_al_hizb" => r.rubu_al_hizb = n,
                                _ => {}
                            }
                        }
                    }
                    if r.hizb > 0 && r.rubu_al_hizb > 0 {
                        r.rubu_al_hizb_in_hizb = r.rubu_al_hizb - (r.hizb - 1) * 4;
                    }
                }
                r
            })
            .collect()
    }

    /// Sajdah sites: (decoration, surah, ayah, sign path index).
    pub fn sajdahs(&self) -> Vec<(u32, u16, u16, u32)> {
        let d = self.data();
        let mut out = Vec::new();
        for (di, dc) in d.decorations.iter().enumerate() {
            for p in dc.first_path..dc.first_path + dc.n_paths as u32 {
                if d.paths[p as usize].mark == Mark::SajdahMark {
                    out.push((di as u32, dc.surah, dc.ayah, p));
                }
            }
        }
        out
    }

    /// Real ayah medallions (with an ayah id). Decorative rosettes without an id are excluded.
    pub fn ayah_marks(&self) -> Vec<MarkerInfo> {
        let d = self.data();
        d.decorations
            .iter()
            .enumerate()
            .filter(|(_, x)| x.kind == DecoKind::AyahMark && x.ayah != 0)
            .map(|(i, x)| {
                let (cx, cy, r, ornament_path, ayah_number_path) = self.ring_of(x);
                MarkerInfo {
                    decoration: i as u32,
                    surah: x.surah,
                    ayah: x.ayah,
                    line: self.geometry().table[x.first_path as usize].line,
                    cx,
                    cy,
                    r,
                    ornament_path,
                    ayah_number_path,
                }
            })
            .collect()
    }

    /// The point a medallion's slot goes on: the centre of the printed numeral, so the numeral
    /// sits in the design's field as the print centres it, or the ring's centre where the
    /// medallion has no numeral. A print's ring box need not be centred on its field: that of
    /// the 1441H Hafs mushaf is centred 1.7 % of its height above its numerals.
    pub(crate) fn numeral_centre(&self, x: &DecoRec, ring: (f32, f32)) -> (f32, f32) {
        let d = self.data();
        let mut b = IBox::EMPTY;
        for p in x.first_path..x.first_path + x.n_paths as u32 {
            let pr = &d.paths[p as usize];
            if pr.kind == PathKind::AyahNumber {
                b.union(&pr.bbox);
            }
        }
        if b.is_empty() {
            return ring;
        }
        let q = self.quant();
        ((b.x0 + b.x1) as f32 / 2.0 / q, (b.y0 + b.y1) as f32 / 2.0 / q)
    }

    /// The printed ring of the medallion `x`: its centre and radius in page units, then its
    /// first ring path and its numeral path, or `NONE`. The ring is measured on the box of its
    /// own paths, or on the decoration's box when it has none. A page's dress and a passage's
    /// put a medallion on this ring.
    pub(crate) fn ring_of(&self, x: &DecoRec) -> (f32, f32, f32, u32, u32) {
        let d = self.data();
        let q = self.quant();
        let mut orn = NONE;
        let mut num = NONE;
        let mut ob = IBox::EMPTY;
        for p in x.first_path..x.first_path + x.n_paths as u32 {
            let pr = &d.paths[p as usize];
            match pr.kind {
                PathKind::AyahMarkOrnament => {
                    if orn == NONE {
                        orn = p;
                    }
                    ob.union(&pr.bbox);
                }
                PathKind::AyahNumber => num = p,
                _ => {}
            }
        }
        let b = if ob.is_empty() { x.bbox } else { ob };
        (
            (b.x0 + b.x1) as f32 / 2.0 / q,
            (b.y0 + b.y1) as f32 / 2.0 / q,
            ((b.x1 - b.x0).max(b.y1 - b.y0)) as f32 / 2.0 / q,
            orn,
            num,
        )
    }

    /// The surah headings drawn on this page, in page units.
    ///
    /// The frame box spans the page's text block and the heading's row. The title box holds
    /// the heading's own ink without its native frame, which is what a host draws around.
    pub fn surah_headers(&self) -> Vec<SurahHeader> {
        self.surah_headers_cached().to_vec()
    }

    /// The headings as measured once: a host overlay asks on every pan and zoom frame, and
    /// nothing here changes after the page is loaded.
    pub(crate) fn surah_headers_cached(&self) -> &[SurahHeader] {
        self.surah_headers.get_or_init(|| self.measure_surah_headers())
    }

    fn measure_surah_headers(&self) -> Vec<SurahHeader> {
        let d = self.data();
        let q = self.quant();
        let (bx0, bx1) = self.text_block();
        let ornaments = self.surah_name_ornament_paths();
        let half = self.line_spacing() / 2.0;
        d.decorations
            .iter()
            .enumerate()
            .filter(|(_, x)| x.kind == DecoKind::SurahName)
            .map(|(i, x)| {
                // A name whose every path is an ornament has no title ink of its own: its box
                // is the decoration's, rather than an empty box's sentinel corners.
                let title = self.decoration_bbox_without(i, &ornaments);
                let title = if title.is_empty() { x.bbox } else { title };
                let line = x.line as usize;
                let centre = if line < self.data().lines.len() {
                    self.line_center(line)
                } else {
                    (title.y0 + title.y1) as f32 / 2.0 / q
                };
                SurahHeader {
                    decoration: i as u32,
                    surah: x.surah,
                    line: x.line as u32,
                    x0: bx0,
                    y0: centre - half,
                    x1: bx1,
                    y1: centre + half,
                    title_x0: title.x0 as f32 / q,
                    title_y0: title.y0 as f32 / q,
                    title_x1: title.x1 as f32 / q,
                    title_y1: title.y1 as f32 / q,
                }
            })
            .collect()
    }

    /// The medallion that closes (surah, ayah), if drawn on this page.
    pub fn marker_of(&self, surah: u16, ayah: u16) -> Option<MarkerInfo> {
        self.ayah_marks().into_iter().find(|m| m.surah == surah && m.ayah == ayah)
    }

    /// True for banner lines (surah name / basmalah) that hold no words.
    pub fn line_is_header(&self, li: usize) -> bool {
        let d = self.data();
        d.lines[li].n_words == 0
            && d.decorations
                .iter()
                .any(|x| x.line as usize == li && matches!(x.kind, DecoKind::SurahName | DecoKind::Basmalah))
    }

    /// What a page view says of itself to a screen reader.
    pub fn page_label(&self, language: Language) -> String {
        match language {
            Language::English => format!("Mushaf page {}", self.page_number()),
            Language::Arabic => format!("صفحة المصحف {}", self.page_number()),
        }
    }

    /// [`Page::page_label`], then the surahs and the juz of the printed running head, the
    /// surahs by their names in `atlas`. The page holds no names: with no atlas, or one that
    /// names none of them, it is the label of the page alone.
    pub fn page_label_with(&self, language: Language, atlas: Option<&Atlas>) -> String {
        let mut label = self.page_label(language);
        let Some(atlas) = atlas else { return label };
        let head = self.running_head();
        let names: Vec<&str> = head
            .surahs
            .iter()
            .filter_map(|&n| atlas.surah(n))
            .map(|s| match language {
                Language::English => s.latin.as_str(),
                Language::Arabic => s.arabic.as_str(),
            })
            .filter(|name| !name.is_empty())
            .collect();
        if names.is_empty() {
            return label;
        }
        let (comma, surah, juz) = match language {
            Language::English => (", ", "Surah", "Juz"),
            Language::Arabic => ("، ", "سورة", "الجزء"),
        };
        for name in names {
            label.push_str(&format!("{comma}{surah} {name}"));
        }
        if head.juz > 0 {
            label.push_str(&format!("{comma}{juz} {}", head.juz));
        }
        label
    }

    /// Accessible label for a word: "text (s:a:w)".
    pub fn word_label(&self, wi: u32) -> String {
        let Some(w) = self.data().words.get(wi as usize) else { return String::new() };
        format!("{} ({}:{}:{})", self.word_text_standard(wi), w.surah, w.ayah, w.word)
    }
    /// Accessible label for an ayah fragment.
    pub fn ayah_label(&self, ai: u32) -> String {
        let Some(a) = self.data().ayahs.get(ai as usize) else { return String::new() };
        let name = self
            .surahs()
            .into_iter()
            .find(|s| s.number == a.surah)
            .map(|s| s.latin)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("surah {}", a.surah));
        if a.fragments > 1 {
            format!("Ayah {} of {}, fragment {} of {}", a.ayah, name, a.fragment, a.fragments)
        } else {
            format!("Ayah {} of {}", a.ayah, name)
        }
    }
}
