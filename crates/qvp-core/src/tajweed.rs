//! Tajweed colours: a printed mushaf's colour scheme, applied to the letters of a page.
//!
//! A [`Tajweed`] is one scheme's colouring of the whole mushaf, decoded from a QTD1 file
//! (`qvp_format::tajweed`). It is optional, as the letter layer is: an app that does not
//! colour tajweed loads no file, and an app that offers one scheme ships one file.
//! [`Page::style_tajweed`] adds the scheme's colours to a page as style rules under one
//! handle. The rules take letters, so they need the page's letter layer; with no layer
//! they select nothing until one is attached.
use crate::json::Value;
use crate::style::{Handle, Paint, Selector};
use crate::{Page, Rgba};
use qvp_format::tajweed::{TajweedData, TajweedDraw};
use qvp_format::Error;

/// One scheme's colouring of the mushaf. Share it between pages: a page keeps no
/// reference to it.
#[derive(Clone, Debug)]
pub struct Tajweed {
    data: TajweedData,
    info: TajweedInfo,
}

/// What a scheme says of itself, read from its header.
#[derive(Clone, Debug, Default)]
pub struct TajweedInfo {
    /// The scheme's id, such as "dar-al-maarifa".
    pub scheme: String,
    pub riwayah: String,
    /// The mushaf's name, as (language, text).
    pub name: Vec<(String, String)>,
    /// Its short name; empty in a scheme that has none.
    pub short_name: Vec<(String, String)>,
    /// The classes, in class order.
    pub classes: Vec<TajweedClass>,
    /// The printed legend: one entry for each colour it explains.
    pub legend: Vec<TajweedLegendEntry>,
}

/// One class of a scheme.
#[derive(Clone, Debug, Default)]
pub struct TajweedClass {
    pub id: String,
    /// The label, as (language, text).
    pub label: Vec<(String, String)>,
    pub priority: i32,
}

/// One entry of a scheme's legend.
#[derive(Clone, Debug, Default)]
pub struct TajweedLegendEntry {
    /// The label, as (language, text).
    pub label: Vec<(String, String)>,
    pub color: Rgba,
    /// The classes the entry covers.
    pub classes: Vec<u32>,
}

impl TajweedInfo {
    /// `None` for a header that is not one JSON object, or that states one of these fields
    /// with another type. A field it leaves out is empty.
    fn read(header: &str) -> Option<TajweedInfo> {
        let h = Value::parse(header)?;
        if !matches!(h, Value::Object(_)) {
            return None;
        }
        fn text(v: &Value, key: &str) -> Option<String> {
            v.get(key).map_or(Some(String::new()), |s| s.str().map(str::to_owned))
        }
        fn texts(v: &Value, key: &str) -> Option<Vec<(String, String)>> {
            match v.get(key) {
                None | Some(Value::Null) => Some(Vec::new()),
                Some(Value::Object(o)) => o.iter().map(|(k, t)| Some((k.clone(), t.str()?.to_owned()))).collect(),
                Some(_) => None,
            }
        }
        fn list<'a>(v: &'a Value, key: &str) -> Option<&'a [Value]> {
            match v.get(key) {
                None => Some(&[]),
                Some(Value::Array(a)) => Some(a),
                Some(_) => None,
            }
        }
        let classes = list(&h, "classes")?
            .iter()
            .map(|c| {
                Some(TajweedClass {
                    id: text(c, "id")?,
                    label: texts(c, "label")?,
                    priority: c.get("priority").map_or(Some(0.0), Value::number)? as i32,
                })
            })
            .collect::<Option<_>>()?;
        let legend = list(&h, "legend")?
            .iter()
            .map(|e| {
                let color = text(e, "color")?;
                Some(TajweedLegendEntry {
                    label: texts(e, "label")?,
                    color: if color.is_empty() { 0 } else { crate::color::parse_color(&color)?.0 },
                    classes: list(e, "classes")?.iter().map(|c| c.number().map(|n| n as u32)).collect::<Option<_>>()?,
                })
            })
            .collect::<Option<_>>()?;
        Some(TajweedInfo {
            scheme: text(&h, "scheme")?,
            riwayah: text(&h, "riwayah")?,
            name: texts(&h, "name")?,
            short_name: texts(&h, "shortName")?,
            classes,
            legend,
        })
    }
}

impl Tajweed {
    /// Decode a QTD1 file.
    pub fn decode(bytes: &[u8]) -> Result<Tajweed, Error> {
        let data = TajweedData::decode(bytes)?;
        let info = TajweedInfo::read(&data.header).ok_or(Error::Corrupt("tajweed header"))?;
        Ok(Tajweed { data, info })
    }
    /// The file's header JSON: the scheme's id and name, the text the offsets count in,
    /// and each class with its label and colour, in class order. A host reads the legend
    /// from it.
    pub fn header(&self) -> &str {
        &self.data.header
    }
    /// The header, read.
    pub fn info(&self) -> &TajweedInfo {
        &self.info
    }
    pub fn class_count(&self) -> u32 {
        self.data.class_count()
    }
    /// The colour the scheme gives a class, or `None` for a class it does not have.
    pub fn class_color(&self, class: u32) -> Option<Rgba> {
        self.data.colors.get(class as usize).copied()
    }
    /// The records of one ayah, in word order.
    pub fn draws(&self, surah: u16, ayah: u16) -> &[TajweedDraw] {
        self.data.ayah(surah, ayah)
    }
}

impl Page {
    /// Colour the page's letters as the scheme does, under one handle.
    ///
    /// `class` is one class, or `None` for every class. `color` replaces the scheme's
    /// colour, or `None` keeps it: a dark theme passes its own colours, one class at a
    /// time. Returns 0, and adds nothing, for a class the scheme does not have.
    ///
    /// A record that covers marks only takes the marks at its offsets and leaves their
    /// letter as it is. Every other record takes what `Selector::WordChars` takes. A word
    /// of the page finds its records by its surah, ayah and word number, so the page and
    /// the file must count the words of an ayah alike: the file counts the words of the
    /// KFGQPC text that `quran-svg-elements` draws.
    pub fn style_tajweed(
        &mut self,
        layer: i32,
        tajweed: &Tajweed,
        class: Option<u32>,
        color: Option<Rgba>,
        transition_ms: u32,
    ) -> Handle {
        if class.is_some_and(|c| c >= tajweed.class_count()) {
            return 0;
        }
        let mut rules = Vec::new();
        for (index, w) in self.data().words.iter().enumerate() {
            for d in tajweed.draws(w.surah, w.ayah) {
                if d.word as u16 != w.word || class.is_some_and(|c| c != d.class as u32) {
                    continue;
                }
                let (word, first, last) = (index as u32, d.first as u16, d.last as u16);
                let sel = if d.marks_only {
                    Selector::WordCharMarks(word, first, last)
                } else {
                    Selector::WordChars(word, first, last)
                };
                let rgba = color.or_else(|| tajweed.class_color(d.class as u32)).unwrap_or(0);
                rules.push((sel, Paint::fade(rgba, transition_ms)));
            }
        }
        let handle = self.styles.new_handle();
        for (sel, paint) in rules {
            self.styles.push_under(handle, layer, sel, paint);
        }
        handle
    }

    /// The class that colours character `at` of a page's word: the class of the record
    /// whose range holds `at`. `None` where the scheme colours nothing.
    pub fn tajweed_class_at(&self, tajweed: &Tajweed, word: u32, at: u32) -> Option<u32> {
        let w = self.data().words.get(word as usize)?;
        tajweed
            .draws(w.surah, w.ayah)
            .iter()
            .find(|d| d.word as u16 == w.word && d.first as u32 <= at && at <= d.last as u32)
            .map(|d| d.class as u32)
    }
}
