//! QTD1: a tajweed colour scheme's colouring of the whole mushaf, word by word.
//!
//! `quran-ws/quran-tajweed` builds one file for each scheme of a printed tajweed mushaf
//! (`draws/<scheme>.qtd` in the npm package `@quran.ws/tajweed-schemes`). A record says
//! that a class of the scheme colours characters `first` to `last` of word `word` of an
//! ayah. The file holds no Quranic text: only numbers, counted in the KFGQPC text whose
//! words the pages draw. Its header JSON names that text by its digest.
//!
//! Layout, little-endian:
//!
//! ```text
//! 0   "QTD1"
//! 4   u8   format version (1)
//! 5   u8   number of classes, at most 127
//! 6   u16  number of surahs
//! 8   u32  number of records
//! 12  u32  byte length of the header JSON (a multiple of 4)
//! 16  the header JSON, UTF-8
//! ..  u32 x classes: the colour of each class, 0xRRGGBBAA
//! ..  u16 x surahs: the number of ayahs of each surah, padded to 4 bytes
//! ..  u32 x (ayahs + 1): the first record of each ayah; the last is the record count
//! ..  4 bytes a record: word, first, last, class
//! ```
//!
//! `word` counts the words of the ayah from 1, as `WordRec::word` does. `first` and
//! `last` count the code points of the word's `qpc` text from 0, both included. The low
//! 7 bits of `class` index the classes; the high bit says the record covers marks only,
//! such as the dagger alif of ذَٰلِكَ, so the letter that carries them keeps its colour.
use crate::Error;

pub const TAJWEED_MAGIC: &[u8; 4] = b"QTD1";
pub const TAJWEED_VERSION: u8 = 1;
/// The high bit of a record's class byte: the record covers marks only.
pub const TAJWEED_MARKS_ONLY: u8 = 0x80;
/// A file larger than this is refused before it is read. The largest scheme is about
/// 340 KiB.
pub const MAX_TAJWEED_BYTES: usize = 16 << 20;

/// One record: characters `first..=last` of word `word` of an ayah, in class `class`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TajweedDraw {
    pub word: u8,
    pub first: u8,
    pub last: u8,
    pub class: u8,
    pub marks_only: bool,
}

/// A decoded QTD1 file.
#[derive(Clone, Debug)]
pub struct TajweedData {
    /// The header JSON: the scheme, its name, the edition and the classes with their
    /// labels. The engine does not read it; a host shows it.
    pub header: String,
    /// The colour of each class, 0xRRGGBBAA.
    pub colors: Vec<u32>,
    /// The index of each surah's first ayah, and the number of its ayahs.
    surahs: Vec<(u32, u16)>,
    /// The first record of each ayah, and one more: the record count.
    starts: Vec<u32>,
    records: Vec<TajweedDraw>,
}

fn u16_at(b: &[u8], at: usize) -> Result<u16, Error> {
    b.get(at..at + 2).map(|s| u16::from_le_bytes([s[0], s[1]])).ok_or(Error::Truncated("tajweed"))
}

fn u32_at(b: &[u8], at: usize) -> Result<u32, Error> {
    b.get(at..at + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]])).ok_or(Error::Truncated("tajweed"))
}

impl TajweedData {
    /// Decode a QTD1 file. Every count and offset is checked, so a reader indexes the
    /// result without a bounds failure.
    pub fn decode(b: &[u8]) -> Result<TajweedData, Error> {
        if b.len() > MAX_TAJWEED_BYTES {
            return Err(Error::Corrupt("tajweed file too large"));
        }
        if b.get(0..4) != Some(TAJWEED_MAGIC.as_slice()) {
            return Err(Error::BadMagic);
        }
        let version = *b.get(4).ok_or(Error::Truncated("tajweed"))?;
        if version != TAJWEED_VERSION {
            return Err(Error::BadVersion(version as u16));
        }
        let n_classes = *b.get(5).ok_or(Error::Truncated("tajweed"))? as usize;
        if n_classes > 127 {
            return Err(Error::Corrupt("tajweed class count"));
        }
        let n_surahs = u16_at(b, 6)? as usize;
        let n_records = u32_at(b, 8)? as usize;
        let json_len = u32_at(b, 12)? as usize;
        if !json_len.is_multiple_of(4) {
            return Err(Error::Corrupt("tajweed header length"));
        }
        let mut at = 16usize;
        let json = b.get(at..at + json_len).ok_or(Error::Truncated("tajweed header"))?;
        let header =
            std::str::from_utf8(json).map_err(|_| Error::Corrupt("tajweed header utf-8"))?.trim_end().to_owned();
        at += json_len;

        let colors = (0..n_classes).map(|i| u32_at(b, at + i * 4)).collect::<Result<Vec<_>, _>>()?;
        at += n_classes * 4;

        let mut surahs = Vec::with_capacity(n_surahs);
        let mut n_ayahs = 0u32;
        for i in 0..n_surahs {
            let count = u16_at(b, at + i * 2)?;
            surahs.push((n_ayahs, count));
            n_ayahs += count as u32;
        }
        at += (n_surahs * 2).div_ceil(4) * 4;

        let n_starts = n_ayahs as usize + 1;
        let starts = (0..n_starts).map(|i| u32_at(b, at + i * 4)).collect::<Result<Vec<_>, _>>()?;
        at += n_starts * 4;
        if starts.first() != Some(&0)
            || starts.last() != Some(&(n_records as u32))
            || starts.windows(2).any(|w| w[0] > w[1])
        {
            return Err(Error::Corrupt("tajweed ayah index"));
        }

        if b.len() != at + n_records * 4 {
            return Err(Error::Corrupt("tajweed file length"));
        }
        let mut records = Vec::with_capacity(n_records);
        for r in b[at..].as_chunks::<4>().0 {
            let class = r[3] & !TAJWEED_MARKS_ONLY;
            if r[0] == 0 || r[1] > r[2] || class as usize >= n_classes {
                return Err(Error::Corrupt("tajweed record"));
            }
            records.push(TajweedDraw {
                word: r[0],
                first: r[1],
                last: r[2],
                class,
                marks_only: r[3] & TAJWEED_MARKS_ONLY != 0,
            });
        }
        Ok(TajweedData { header, colors, surahs, starts, records })
    }

    /// The records of one ayah, in word order. Empty for an ayah the file does not hold.
    pub fn ayah(&self, surah: u16, ayah: u16) -> &[TajweedDraw] {
        let Some(&(first, count)) = (surah as usize).checked_sub(1).and_then(|s| self.surahs.get(s)) else {
            return &[];
        };
        if ayah == 0 || ayah > count {
            return &[];
        }
        let i = (first + ayah as u32 - 1) as usize;
        &self.records[self.starts[i] as usize..self.starts[i + 1] as usize]
    }

    pub fn class_count(&self) -> u32 {
        self.colors.len() as u32
    }
}

/// Encode a QTD1 file: the inverse of [`TajweedData::decode`], for tests and tools.
/// `ayahs` holds the records of every ayah, surah by surah, and `surahs` the number of
/// ayahs of each surah.
pub fn encode_tajweed(header: &str, colors: &[u32], surahs: &[u16], ayahs: &[Vec<TajweedDraw>]) -> Vec<u8> {
    let mut json = header.as_bytes().to_vec();
    while !json.len().is_multiple_of(4) {
        json.push(b' ');
    }
    let n_records: usize = ayahs.iter().map(Vec::len).sum();
    let mut b = Vec::new();
    b.extend_from_slice(TAJWEED_MAGIC);
    b.push(TAJWEED_VERSION);
    b.push(colors.len() as u8);
    b.extend_from_slice(&(surahs.len() as u16).to_le_bytes());
    b.extend_from_slice(&(n_records as u32).to_le_bytes());
    b.extend_from_slice(&(json.len() as u32).to_le_bytes());
    b.extend_from_slice(&json);
    for c in colors {
        b.extend_from_slice(&c.to_le_bytes());
    }
    for s in surahs {
        b.extend_from_slice(&s.to_le_bytes());
    }
    while b.len() % 4 != 0 {
        b.push(0);
    }
    let mut start = 0u32;
    for a in ayahs {
        b.extend_from_slice(&start.to_le_bytes());
        start += a.len() as u32;
    }
    b.extend_from_slice(&start.to_le_bytes());
    for a in ayahs {
        for d in a {
            b.extend_from_slice(&[
                d.word,
                d.first,
                d.last,
                d.class | if d.marks_only { TAJWEED_MARKS_ONLY } else { 0 },
            ]);
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(word: u8, first: u8, last: u8, class: u8, marks_only: bool) -> TajweedDraw {
        TajweedDraw { word, first, last, class, marks_only }
    }

    #[test]
    fn round_trip() {
        let ayahs = vec![vec![draw(1, 0, 1, 0, false)], vec![], vec![draw(2, 3, 3, 1, true), draw(3, 0, 4, 0, false)]];
        let b = encode_tajweed("{\"scheme\":\"x\"}", &[0xff0000ff, 0x00ff00ff], &[2, 1], &ayahs);
        let d = TajweedData::decode(&b).unwrap();
        assert_eq!(d.header, "{\"scheme\":\"x\"}");
        assert_eq!(d.colors, vec![0xff0000ff, 0x00ff00ff]);
        assert_eq!(d.ayah(1, 1), &ayahs[0][..]);
        assert!(d.ayah(1, 2).is_empty());
        assert_eq!(d.ayah(2, 1), &ayahs[2][..]);
        assert!(d.ayah(2, 2).is_empty());
        assert!(d.ayah(3, 1).is_empty());
        assert!(d.ayah(0, 1).is_empty());
        assert!(d.ayah(1, 0).is_empty());
    }

    #[test]
    fn refuses_damage() {
        let b = encode_tajweed("{}", &[0xff0000ff], &[1], &[vec![draw(1, 0, 1, 0, false)]]);
        assert!(TajweedData::decode(&b).is_ok());
        assert!(matches!(TajweedData::decode(&b[..b.len() - 1]), Err(Error::Corrupt(_))));
        let mut bad = b.clone();
        bad[0] = b'X';
        assert!(matches!(TajweedData::decode(&bad), Err(Error::BadMagic)));
        let mut bad = b.clone();
        bad[4] = 2;
        assert!(matches!(TajweedData::decode(&bad), Err(Error::BadVersion(2))));
        // a class beyond the class table
        let mut bad = b.clone();
        let last = bad.len() - 1;
        bad[last] = 1;
        assert!(matches!(TajweedData::decode(&bad), Err(Error::Corrupt(_))));
        // first after last
        let mut bad = b.clone();
        bad[last - 2] = 2;
        assert!(matches!(TajweedData::decode(&bad), Err(Error::Corrupt(_))));
        assert!(TajweedData::decode(&[]).is_err());
    }
}
