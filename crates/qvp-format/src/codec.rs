//! The QVP page codec: `PageData` ⇄ bytes.
//!
//! The file stores only what cannot be worked out again, and groups like bytes together:
//!
//! * **Tables are struct-of-arrays, varint/zigzag-delta coded.** Their fields are
//!   sorted or near-sorted, so deltas are small; fixed 2/4-byte fields were not.
//! * **Bboxes are not stored.** A path's is the bbox of its own decoded points
//!   (control points included); a word's, ayah's, line's and decoration's is the union of
//!   its members'. They would be 16 bytes of near-random `i32` per record — also the
//!   part a compressor can do least with.
//! * **`PathRec::ox/oy` and `op_off` are not stored.** The origin is the owning group's
//!   bbox minimum, and runs are contiguous, so both fall out of the same pass that
//!   recomputes the bboxes.
//! * **The opcode stream is four streams.** Two bits of opcode per command packed four
//!   to a byte, an explicit-`Z` index list (only 5,031 of 805,655 contours carry one),
//!   and x and y deltas apart — which costs nothing raw but hands a compressor two
//!   homogeneous streams instead of one interleaved one.
//!
//! Together that is 27% smaller raw and 19.6% smaller brotli-11 than storing the
//! records as they sit in memory: over all 604 pages, 111.61 → 81.51 MB raw and
//! 46.30 → 37.25 MB brotli. The cost is paid at load, rebuilding what was dropped:
//! about 0.28 ms per page once decompression is counted.
//!
//! Two boxes are stored rather than derived: a glyph instance's (it was measured on the
//! original coordinates under the instance transform, so recomputing it from the
//! quantised outline can round a unit out) and a glyph outline's.
//!
//! Ops runs are written in **canonical order** — inline paths by path index, then glyph
//! outlines by glyph index. [`PageData::canonicalize_ops`] puts a page in that order and
//! the converter calls it, so `op_off` survives the round trip unchanged.

use crate::*;

/// magic(4) + version..pad(36) + six u32 section lengths(24).
const HEADER_LEN: usize = 64;

// ───────────────────────────── helpers ─────────────────────────────

fn vi(o: &mut Vec<u8>, v: u32) {
    write_varint(o, v);
}
fn zv(o: &mut Vec<u8>, v: i32) {
    write_varint(o, zigzag(v));
}
/// `NONE_U16` ↔ 0, everything else biased by one, so the common "absent" case is one byte.
fn opt(v: u16) -> u32 {
    if v == NONE_U16 {
        0
    } else {
        v as u32 + 1
    }
}
fn unopt(v: u32, what: &'static str) -> Result<u16, Error> {
    if v == 0 {
        Ok(NONE_U16)
    } else {
        u16::try_from(v - 1).map_err(|_| Error::Corrupt(what))
    }
}

/// Add a delta to a running value and check the result fits a `u16` field.
fn step_u16(acc: &mut i32, delta: i32, what: &'static str) -> Result<u16, Error> {
    *acc = acc.checked_add(delta).ok_or(Error::Corrupt(what))?;
    u16::try_from(*acc).map_err(|_| Error::Corrupt(what))
}

/// Add a delta to a running path index and check the result fits a `u32` field.
fn step_u32(acc: &mut i64, delta: i32, what: &'static str) -> Result<u32, Error> {
    *acc = acc.checked_add(delta as i64).ok_or(Error::Corrupt(what))?;
    u32::try_from(*acc).map_err(|_| Error::Corrupt(what))
}

/// True when a coordinate is inside the envelope every page keeps, so that a
/// difference of two of them fits an `i32` (`COORD_LIMIT`).
fn in_envelope(v: i32) -> bool {
    v.unsigned_abs() < COORD_LIMIT
}

/// A box stored as origin and size; every corner must lie inside the envelope.
fn sized_box(x0: i32, y0: i32, w: i32, h: i32, what: &'static str) -> Result<IBox, Error> {
    let x1 = x0.checked_add(w).ok_or(Error::Corrupt(what))?;
    let y1 = y0.checked_add(h).ok_or(Error::Corrupt(what))?;
    if ![x0, y0, x1, y1].iter().all(|v| in_envelope(*v)) {
        return Err(Error::Corrupt(what));
    }
    Ok(IBox { x0, y0, x1, y1 })
}

struct Rd<'a> {
    b: &'a [u8],
    pos: usize,
}
impl<'a> Rd<'a> {
    fn vi(&mut self, what: &'static str) -> Result<u32, Error> {
        read_varint(self.b, &mut self.pos).map_err(|_| Error::Truncated(what))
    }
    fn zv(&mut self, what: &'static str) -> Result<i32, Error> {
        Ok(unzigzag(self.vi(what)?))
    }
    /// A varint that must fit a `u16` field.
    fn u16(&mut self, what: &'static str) -> Result<u16, Error> {
        u16::try_from(self.vi(what)?).map_err(|_| Error::Corrupt(what))
    }
    /// An `opt`: a `u16` index biased by one, 0 for none.
    fn opt(&mut self, what: &'static str) -> Result<u16, Error> {
        unopt(self.vi(what)?, what)
    }
    fn u8(&mut self, what: &'static str) -> Result<u8, Error> {
        let v = *self.b.get(self.pos).ok_or(Error::Truncated(what))?;
        self.pos += 1;
        Ok(v)
    }
    fn f32(&mut self, what: &'static str) -> Result<f32, Error> {
        let s = self.b.get(self.pos..self.pos + 4).ok_or(Error::Truncated(what))?;
        self.pos += 4;
        Ok(f32::from_bits(u32::from_le_bytes(s.try_into().unwrap())))
    }
}

/// The commands of one run, and how many of them are not `Close`.
struct Run {
    cmds: Vec<Cmd>,
    n_ops: u32,
}

fn split_runs(p: &PageData) -> Result<Vec<Run>, Error> {
    let mut runs = Vec::with_capacity(p.paths.len() + p.glyphs.len());
    for (i, r) in p.paths.iter().enumerate() {
        if r.flags & PF_GLYPH != 0 {
            continue;
        }
        let cmds = p.path_cmds(i)?;
        let n_ops = cmds.iter().filter(|c| !matches!(c, Cmd::Close)).count() as u32;
        runs.push(Run { cmds, n_ops });
    }
    for g in &p.glyphs {
        let ops = p.ops.get(g.op_off as usize..(g.op_off + g.op_len) as usize).ok_or(Error::Truncated("glyph ops"))?;
        let cmds = decode_cmds(ops, 0, 0)?;
        let n_ops = cmds.iter().filter(|c| !matches!(c, Cmd::Close)).count() as u32;
        runs.push(Run { cmds, n_ops });
    }
    Ok(runs)
}

// ───────────────────────────── encode ─────────────────────────────

pub fn encode(p: &PageData) -> Vec<u8> {
    let runs = split_runs(p).expect("page geometry must be walkable to encode it");

    // ── ops: 2-bit opcodes, explicit-Z indices, x and y deltas ──
    let (mut opbits, mut zs, mut xs, mut ys) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut z_at: Vec<u32> = Vec::new();
    let mut bit = 0u32;
    let mut acc = 0u8;
    let mut n_ops_total: u32 = 0;
    let mut push_op = |code: u8, opbits: &mut Vec<u8>| {
        acc |= code << (bit * 2);
        bit += 1;
        if bit == 4 {
            opbits.push(acc);
            acc = 0;
            bit = 0;
        }
    };
    let (mut cx, mut cy) = (0i32, 0i32);
    for run in &runs {
        // Each run starts from the previous run's first point; glyph runs start at 0,0.
        let put = |x: i32, y: i32, cx: &mut i32, cy: &mut i32, xs: &mut Vec<u8>, ys: &mut Vec<u8>| {
            zv(xs, x - *cx);
            zv(ys, y - *cy);
            *cx = x;
            *cy = y;
        };
        for c in &run.cmds {
            match *c {
                Cmd::MoveTo(x, y) => {
                    push_op(0, &mut opbits);
                    n_ops_total += 1;
                    put(x, y, &mut cx, &mut cy, &mut xs, &mut ys);
                }
                Cmd::LineTo(x, y) => {
                    push_op(1, &mut opbits);
                    n_ops_total += 1;
                    put(x, y, &mut cx, &mut cy, &mut xs, &mut ys);
                }
                Cmd::QuadTo(x1, y1, x, y) => {
                    push_op(2, &mut opbits);
                    n_ops_total += 1;
                    put(x1, y1, &mut cx, &mut cy, &mut xs, &mut ys);
                    put(x, y, &mut cx, &mut cy, &mut xs, &mut ys);
                }
                Cmd::CubicTo(x1, y1, x2, y2, x, y) => {
                    push_op(3, &mut opbits);
                    n_ops_total += 1;
                    put(x1, y1, &mut cx, &mut cy, &mut xs, &mut ys);
                    put(x2, y2, &mut cx, &mut cy, &mut xs, &mut ys);
                    put(x, y, &mut cx, &mut cy, &mut xs, &mut ys);
                }
                // A Close carries no point; record where it sat so it can be put back.
                Cmd::Close => z_at.push(n_ops_total),
            }
        }
        // The next run's deltas are measured from this one's first point, not its last.
        if let Some(&Cmd::MoveTo(x, y)) = run.cmds.first() {
            cx = x;
            cy = y;
        }
    }
    if bit != 0 {
        opbits.push(acc);
    }
    vi(&mut zs, z_at.len() as u32);
    let mut prev = 0u32;
    for z in &z_at {
        vi(&mut zs, z - prev);
        prev = *z;
    }

    // ── tables ──
    let mut t: Vec<u8> = Vec::with_capacity(p.paths.len() * 8 + p.words.len() * 16 + 512);
    for l in &p.lines {
        t.push(l.line_number);
        vi(&mut t, l.n_words as u32);
    }
    let (mut ps, mut pa) = (0i32, 0i32);
    for a in &p.ayahs {
        zv(&mut t, a.surah as i32 - ps);
        zv(&mut t, a.ayah as i32 - pa);
        ps = a.surah as i32;
        pa = a.ayah as i32;
        t.push(a.fragment);
        t.push(a.fragments);
        t.push(a.flags);
        vi(&mut t, a.n_words as u32);
        vi(&mut t, opt(a.ayah_mark_decoration));
        vi(&mut t, a.rubu_al_hizb as u32);
    }
    let (mut ws, mut wa, mut ww, mut wl, mut wai) = (0i32, 0i32, 0i32, 0i32, 0i32);
    let mut wend = 0i64;
    for x in &p.words {
        zv(&mut t, (x.first_path as i64 - wend) as i32);
        wend = x.first_path as i64 + x.n_paths as i64;
        zv(&mut t, x.surah as i32 - ws);
        zv(&mut t, x.ayah as i32 - wa);
        zv(&mut t, x.word as i32 - ww);
        zv(&mut t, x.line_index as i32 - wl);
        zv(&mut t, x.ayah_index as i32 - wai);
        ws = x.surah as i32;
        wa = x.ayah as i32;
        ww = x.word as i32;
        wl = x.line_index as i32;
        wai = x.ayah_index as i32;
        for v in [x.text, x.text_standard, x.search] {
            vi(&mut t, opt(v));
        }
        let signs = &p.signs[x.first_sign as usize..x.first_sign as usize + x.n_signs as usize];
        t.push(x.n_signs);
        for s in signs {
            t.push(s.kind as u8);
            t.push(s.before as u8);
            vi(&mut t, s.sign as u32);
            vi(&mut t, s.first_path);
            vi(&mut t, s.n_paths as u32);
        }
        vi(&mut t, x.n_paths as u32);
    }
    // paths, column by column: like bytes next to like bytes
    for x in &p.paths {
        t.push(x.kind as u8);
    }
    for x in &p.paths {
        t.push(x.mark as u8);
    }
    for x in &p.paths {
        t.push(x.family as u8);
    }
    for x in &p.paths {
        t.push(x.flags);
    }
    let mut ri = 0usize;
    for x in &p.paths {
        if x.flags & PF_GLYPH != 0 {
            vi(&mut t, x.op_off); // instance index
        } else {
            vi(&mut t, runs[ri].n_ops);
            ri += 1;
        }
    }
    // A glyph instance's box was measured on the ORIGINAL coordinates under the instance
    // transform. Recomputing it from the already-quantised outline rounds twice and can
    // land a unit out (page 144, 6:128), so these few thousand boxes are stored.
    for x in p.paths.iter().filter(|x| x.flags & PF_GLYPH != 0) {
        zv(&mut t, x.bbox.x0);
        zv(&mut t, x.bbox.y0);
        zv(&mut t, x.bbox.x1 - x.bbox.x0);
        zv(&mut t, x.bbox.y1 - x.bbox.y0);
    }
    let mut dend = 0i64;
    let mut ds = 0i32;
    for d in &p.decorations {
        zv(&mut t, (d.first_path as i64 - dend) as i32);
        dend = d.first_path as i64 + d.n_paths as i64;
        t.push(d.kind as u8);
        zv(&mut t, d.surah as i32 - ds);
        ds = d.surah as i32;
        vi(&mut t, d.ayah as u32);
        vi(&mut t, opt(d.text));
        vi(&mut t, d.n_paths as u32);
        vi(&mut t, opt(d.line));
    }
    for (g, r) in p.glyphs.iter().zip(&runs[p.paths.iter().filter(|x| x.flags & PF_GLYPH == 0).count()..]) {
        vi(&mut t, r.n_ops);
        zv(&mut t, g.bbox.x0);
        zv(&mut t, g.bbox.y0);
        zv(&mut t, g.bbox.x1 - g.bbox.x0);
        zv(&mut t, g.bbox.y1 - g.bbox.y0);
    }
    for i in &p.insts {
        t.extend_from_slice(&i.glyph.to_le_bytes());
        for v in [i.a, i.b, i.c, i.d, i.e, i.f] {
            t.extend_from_slice(&v.to_bits().to_le_bytes());
        }
    }

    let mut strings: Vec<u8> = Vec::new();
    for s in &p.strings {
        let b = s.as_bytes();
        vi(&mut strings, b.len() as u32);
        strings.extend_from_slice(b);
    }

    // ── the records, and their list at the end of the last section ──
    let mut records: Vec<(u8, Vec<u8>)> = Vec::new();
    if !p.riwayah.is_empty() {
        records.push((PAGE_RECORD_RIWAYAH, p.riwayah.as_bytes().to_vec()));
    }
    let hands = &p.mark_hands;
    if !hands.marks.is_empty() {
        let mut record = Vec::new();
        write_varint(&mut record, hands.print.len() as u32);
        record.extend_from_slice(hands.print.as_bytes());
        record.extend_from_slice(&hands.marks);
        records.push((PAGE_RECORD_MARK_HANDS, record));
    }
    if !records.is_empty() {
        vi(&mut strings, records.len() as u32);
        strings.extend(records.iter().map(|r| r.0));
    }

    // ── header ──
    let mut o =
        Vec::with_capacity(HEADER_LEN + t.len() + opbits.len() + zs.len() + xs.len() + ys.len() + strings.len());
    o.extend_from_slice(MAGIC);
    let u16v = |o: &mut Vec<u8>, v: u16| o.extend_from_slice(&v.to_le_bytes());
    u16v(&mut o, VERSION);
    u16v(&mut o, p.header.quant);
    u16v(&mut o, p.header.page);
    u16v(&mut o, p.header.blank_top);
    o.extend_from_slice(&p.header.width.to_bits().to_le_bytes());
    o.extend_from_slice(&p.header.height.to_bits().to_le_bytes());
    u16v(&mut o, p.lines.len() as u16);
    u16v(&mut o, p.ayahs.len() as u16);
    u16v(&mut o, p.words.len() as u16);
    u16v(&mut o, p.decorations.len() as u16);
    o.extend_from_slice(&(p.paths.len() as u32).to_le_bytes());
    u16v(&mut o, p.strings.len() as u16);
    u16v(&mut o, p.glyphs.len() as u16);
    u16v(&mut o, p.insts.len() as u16);
    u16v(&mut o, p.header.blank_bottom);
    for len in [t.len(), opbits.len(), zs.len(), xs.len(), ys.len(), strings.len()] {
        o.extend_from_slice(&(len as u32).to_le_bytes());
    }
    assert_eq!(o.len(), HEADER_LEN, "v2 header length");
    for s in [&t, &opbits, &zs, &xs, &ys, &strings] {
        o.extend_from_slice(s);
    }
    for (kind, record) in records {
        o.push(kind);
        write_varint(&mut o, record.len() as u32);
        o.extend_from_slice(&record);
    }
    o
}

// ───────────────────────────── decode ─────────────────────────────

/// The fewest bytes one record of each table can take, in table order: lines, ayahs,
/// words, paths (four column bytes and one varint), decorations, glyph outlines, glyph
/// instances. A count whose records cannot fit in the tables section is rejected before
/// anything is allocated for it.
const MIN_RECORD_BYTES: [u64; 7] = [2, 8, 11, 5, 7, 5, 26];

/// Decode a page from its bytes. A file that fails any check in `docs/FORMAT.md`'s
/// "What a reader rejects" is an error: `Bounds` for a cross reference, `Truncated` for
/// a count or run its section cannot hold, `Corrupt` for a value outside its field.
pub fn decode(b: &[u8]) -> Result<PageData, Error> {
    if b.len() < 6 || &b[0..4] != MAGIC {
        return Err(Error::BadMagic);
    }
    let version = u16::from_le_bytes([b[4], b[5]]);
    if version != VERSION {
        return Err(Error::BadVersion(version));
    }
    if b.len() < HEADER_LEN {
        return Err(Error::Truncated("header"));
    }
    let u16a = |at: usize| u16::from_le_bytes([b[at], b[at + 1]]);
    let u32a = |at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap());
    let header = Header {
        version,
        quant: u16a(6),
        page: u16a(8),
        blank_top: u16a(10),
        blank_bottom: u16a(38),
        width: f32::from_bits(u32a(12)),
        height: f32::from_bits(u32a(16)),
    };
    if header.quant == 0 {
        return Err(Error::Corrupt("quant"));
    }
    let (n_lines, n_ayahs, n_words, n_decorations) =
        (u16a(20) as usize, u16a(22) as usize, u16a(24) as usize, u16a(26) as usize);
    let n_paths = u32a(28) as usize;
    let (n_strings, n_glyphs, n_insts) = (u16a(32) as usize, u16a(34) as usize, u16a(36) as usize);
    let mut at = HEADER_LEN;
    let mut sec = [0usize; 6];
    let mut sec_len = [0usize; 6];
    for (i, s) in sec.iter_mut().enumerate() {
        let len = u32a(40 + i * 4) as usize;
        *s = at;
        sec_len[i] = len;
        at = at.checked_add(len).ok_or(Error::Truncated("section"))?;
        if at > b.len() {
            return Err(Error::Truncated("section"));
        }
    }
    let (o_t, o_op, o_zs, o_xs, o_ys, o_str) = (sec[0], sec[1], sec[2], sec[3], sec[4], sec[5]);
    // Every count must fit its section before a vector is sized from it.
    let counts = [n_lines, n_ayahs, n_words, n_paths, n_decorations, n_glyphs, n_insts];
    let need: u64 = counts.iter().zip(MIN_RECORD_BYTES).map(|(n, m)| *n as u64 * m).sum();
    if need > sec_len[0] as u64 {
        return Err(Error::Truncated("tables"));
    }
    if n_strings > sec_len[5] {
        return Err(Error::Truncated("strings"));
    }
    let mut t = Rd { b, pos: o_t };

    // ── tables (bboxes and origins are filled in after the geometry is decoded) ──
    let mut lines = Vec::with_capacity(n_lines);
    let mut fw = 0u32;
    for _ in 0..n_lines {
        let line_number = t.u8("line")?;
        let n_words = t.u16("line")?;
        let first_word = u16::try_from(fw).map_err(|_| Error::Bounds("line words"))?;
        lines.push(LineRec { line_number, first_word, n_words, bbox: IBox::EMPTY });
        fw += n_words as u32;
    }
    let mut ayahs = Vec::with_capacity(n_ayahs);
    let (mut ps, mut pa) = (0i32, 0i32);
    let mut afw = 0u32;
    for _ in 0..n_ayahs {
        let surah = step_u16(&mut ps, t.zv("ayah")?, "ayah")?;
        let ayah = step_u16(&mut pa, t.zv("ayah")?, "ayah")?;
        let fragment = t.u8("ayah")?;
        let fragments = t.u8("ayah")?;
        let flags = t.u8("ayah")?;
        let n_words = t.u16("ayah")?;
        let ayah_mark_decoration = t.opt("ayah")?;
        let rubu_al_hizb = t.u16("ayah")?;
        let first_word = u16::try_from(afw).map_err(|_| Error::Bounds("ayah words"))?;
        ayahs.push(AyahRec {
            surah,
            ayah,
            fragment,
            fragments,
            flags,
            first_word,
            n_words,
            ayah_mark_decoration,
            rubu_al_hizb,
            bbox: IBox::EMPTY,
        });
        afw += n_words as u32;
    }
    let mut words = Vec::with_capacity(n_words);
    let mut signs = Vec::new();
    let (mut ws, mut wa, mut ww, mut wl, mut wai) = (0i32, 0i32, 0i32, 0i32, 0i32);
    let mut wend = 0i64;
    for _ in 0..n_words {
        let first_path = step_u32(&mut wend, t.zv("word")?, "word")?;
        let surah = step_u16(&mut ws, t.zv("word")?, "word")?;
        let ayah = step_u16(&mut wa, t.zv("word")?, "word")?;
        let word = step_u16(&mut ww, t.zv("word")?, "word")?;
        let line_index = step_u16(&mut wl, t.zv("word")?, "word")?;
        let ayah_index = step_u16(&mut wai, t.zv("word")?, "word")?;
        let text = t.opt("word")?;
        let text_standard = t.opt("word")?;
        let search = t.opt("word")?;
        let n_signs = t.u8("sign")?;
        let first_sign = u16::try_from(signs.len()).map_err(|_| Error::Bounds("signs"))?;
        for _ in 0..n_signs {
            let kind = SignKind::from_u8(t.u8("sign")?).ok_or(Error::Corrupt("sign kind"))?;
            let before = match t.u8("sign")? {
                0 => false,
                1 => true,
                _ => return Err(Error::Corrupt("sign side")),
            };
            let sign = t.u16("sign")?;
            let first_path = t.vi("sign")?;
            let n_paths = t.u16("sign")?;
            signs.push(SignRec { kind, before, sign, first_path, n_paths });
        }
        let n_paths = t.u16("word")?;
        wend = first_path as i64 + n_paths as i64;
        words.push(WordRec {
            surah,
            ayah,
            word,
            line_index,
            ayah_index,
            text,
            text_standard,
            search,
            first_sign,
            n_signs,
            first_path,
            n_paths,
            bbox: IBox::EMPTY,
        });
    }
    // Four column bytes per path, inside the tables section. The product fits: the
    // tables check above bounded `n_paths` by the section length. The reader may already
    // have run past the section; the final position check reports that, so only the
    // columns' end is tested here.
    if t.pos + n_paths * 4 > o_op {
        return Err(Error::Truncated("paths"));
    }
    let (c_kind, c_mark, c_family, c_flags) = (t.pos, t.pos + n_paths, t.pos + n_paths * 2, t.pos + n_paths * 3);
    t.pos += n_paths * 4;
    let mut paths = Vec::with_capacity(n_paths);
    let mut n_ops_of = Vec::with_capacity(n_paths);
    let mut n_inst_paths = 0usize;
    for i in 0..n_paths {
        let flags = b[c_flags + i];
        let v = t.vi("path")?;
        let (op_off, n_ops) = if flags & PF_GLYPH != 0 {
            n_inst_paths += 1;
            (v, 0)
        } else {
            (0, v)
        };
        n_ops_of.push(n_ops);
        paths.push(PathRec {
            kind: PathKind::from_u8(b[c_kind + i]),
            mark: Mark::from_u8(b[c_mark + i]),
            family: Family::from_u8(b[c_family + i]),
            flags,
            ox: 0,
            oy: 0,
            op_off,
            op_len: 0,
            bbox: IBox::EMPTY,
        });
    }
    let mut inst_bbox = Vec::with_capacity(n_inst_paths);
    for _ in 0..n_inst_paths {
        let x0 = t.zv("inst bbox")?;
        let y0 = t.zv("inst bbox")?;
        let w = t.zv("inst bbox")?;
        let h = t.zv("inst bbox")?;
        inst_bbox.push(sized_box(x0, y0, w, h, "inst bbox")?);
    }
    let mut decorations = Vec::with_capacity(n_decorations);
    let mut dend = 0i64;
    let mut ds = 0i32;
    for _ in 0..n_decorations {
        let first_path = step_u32(&mut dend, t.zv("decoration")?, "decoration")?;
        let kind = DecoKind::from_u8(t.u8("decoration")?);
        let surah = step_u16(&mut ds, t.zv("decoration")?, "decoration")?;
        let ayah = t.u16("decoration")?;
        let text = t.opt("decoration")?;
        let n_paths = t.u16("decoration")?;
        let line = t.opt("decoration")?;
        dend = first_path as i64 + n_paths as i64;
        decorations.push(DecoRec { kind, surah, ayah, text, first_path, n_paths, line, bbox: IBox::EMPTY });
    }
    let mut glyph_ops = Vec::with_capacity(n_glyphs);
    let mut glyph_bbox = Vec::with_capacity(n_glyphs);
    for _ in 0..n_glyphs {
        glyph_ops.push(t.vi("glyph")?);
        let x0 = t.zv("glyph bbox")?;
        let y0 = t.zv("glyph bbox")?;
        let w = t.zv("glyph bbox")?;
        let h = t.zv("glyph bbox")?;
        glyph_bbox.push(sized_box(x0, y0, w, h, "glyph bbox")?);
    }
    let mut insts = Vec::with_capacity(n_insts);
    for _ in 0..n_insts {
        let glyph = u16::from_le_bytes([t.u8("inst")?, t.u8("inst")?]);
        let (a, bb, c, d, e, f) =
            (t.f32("inst")?, t.f32("inst")?, t.f32("inst")?, t.f32("inst")?, t.f32("inst")?, t.f32("inst")?);
        insts.push(InstRec { glyph, a, b: bb, c, d, e, f });
    }

    // The tables are one varint run: if the reader did not land exactly on the next
    // section, the file disagrees with this reader and every value after the first
    // mismatch is noise. Fail here rather than hand back a plausible-looking page.
    if t.pos != o_op {
        return Err(Error::Corrupt("tables"));
    }
    // Every cross reference, before anything indexes by one.
    validate::check(&validate::Tables {
        lines: &lines,
        ayahs: &ayahs,
        words: &words,
        signs: &signs,
        paths: &paths,
        decorations: &decorations,
        insts: &insts,
        n_glyphs,
        n_strings,
    })?;

    // ── geometry: walk the four streams once, rebuilding absolute commands ──
    let n_inline = n_paths - n_inst_paths;
    let mut run_lens: Vec<u32> = Vec::with_capacity(n_inline + n_glyphs);
    run_lens.extend(n_ops_of.iter().zip(&paths).filter(|(_, p)| p.flags & PF_GLYPH == 0).map(|(n, _)| *n));
    run_lens.extend(glyph_ops.iter().copied());
    // Every operation takes a quarter of an opcode byte and at least one byte of x and
    // of y, so the three sections bound the run lengths before the buffer is sized.
    let total: u64 = run_lens.iter().map(|n| *n as u64).sum();
    if total > sec_len[1] as u64 * 4 || total > sec_len[3] as u64 || total > sec_len[4] as u64 {
        return Err(Error::Truncated("opcodes"));
    }
    let total = total as usize;
    let mut zr = Rd { b, pos: o_zs };
    let n_z = zr.vi("z")? as usize;
    // Each close index is at least one byte of its section.
    if n_z > sec_len[2] {
        return Err(Error::Truncated("z"));
    }
    let mut z_next: Vec<u32> = Vec::with_capacity(n_z);
    let mut acc = 0u32;
    for _ in 0..n_z {
        acc = acc.checked_add(zr.vi("z")?).ok_or(Error::Corrupt("close indices"))?;
        z_next.push(acc);
    }
    if zr.pos != o_xs {
        return Err(Error::Corrupt("close indices"));
    }
    let mut z_i = 0usize;
    let mut xr = Rd { b, pos: o_xs };
    let mut yr = Rd { b, pos: o_ys };
    let opbits = &b[o_op..o_zs];
    let mut op_i = 0usize;
    let mut seen: u32 = 0;
    let (mut cx, mut cy) = (0i32, 0i32);

    // One buffer for the whole page, sliced per run: a Vec per run costs more in
    // allocator time than the whole varint pass.
    let mut cmds: Vec<Cmd> = Vec::with_capacity(total + n_z);
    let mut run_at: Vec<u32> = Vec::with_capacity(run_lens.len() + 1);

    for n_ops in &run_lens {
        run_at.push(cmds.len() as u32);
        for _ in 0..*n_ops {
            let byte = *opbits.get(op_i / 4).ok_or(Error::Truncated("opcodes"))?;
            let code = (byte >> ((op_i % 4) * 2)) & 3;
            op_i += 1;
            macro_rules! pt {
                () => {{
                    cx = cx.checked_add(xr.zv("x")?).ok_or(Error::Corrupt("coordinate overflow"))?;
                    cy = cy.checked_add(yr.zv("y")?).ok_or(Error::Corrupt("coordinate overflow"))?;
                    if !in_envelope(cx) || !in_envelope(cy) {
                        return Err(Error::Corrupt("coordinate range"));
                    }
                    (cx, cy)
                }};
            }
            cmds.push(match code {
                0 => {
                    let (x, y) = pt!();
                    Cmd::MoveTo(x, y)
                }
                1 => {
                    let (x, y) = pt!();
                    Cmd::LineTo(x, y)
                }
                2 => {
                    let (x1, y1) = pt!();
                    let (x, y) = pt!();
                    Cmd::QuadTo(x1, y1, x, y)
                }
                _ => {
                    let (x1, y1) = pt!();
                    let (x2, y2) = pt!();
                    let (x, y) = pt!();
                    Cmd::CubicTo(x1, y1, x2, y2, x, y)
                }
            });
            seen += 1;
            while z_i < z_next.len() && z_next[z_i] == seen {
                cmds.push(Cmd::Close);
                z_i += 1;
            }
        }
        if let Some(&Cmd::MoveTo(x, y)) = cmds.get(*run_at.last().unwrap() as usize) {
            cx = x;
            cy = y;
        }
    }
    run_at.push(cmds.len() as u32);
    // The streams end together, and every close index named an operation.
    if xr.pos != o_ys || yr.pos != o_str || z_i != z_next.len() {
        return Err(Error::Corrupt("coordinates"));
    }
    let run = |i: usize| &cmds[run_at[i] as usize..run_at[i + 1] as usize];

    // ── derive: path bbox from its own points, group origin from the group's union ──
    let mut run_of = vec![usize::MAX; paths.len()];
    let mut k = 0usize;
    for (i, r) in paths.iter().enumerate() {
        if r.flags & PF_GLYPH == 0 {
            run_of[i] = k;
            k += 1;
        }
    }
    let mut gi = 0usize;
    for (i, r) in paths.iter_mut().enumerate() {
        r.bbox = if r.flags & PF_GLYPH != 0 {
            gi += 1;
            inst_bbox[gi - 1]
        } else {
            cmds_bbox(run(run_of[i]))
        };
    }
    let group_bbox = |paths: &[PathRec], first: u32, n: u16| {
        let mut bb = IBox::EMPTY;
        for r in paths.iter().skip(first as usize).take(n as usize) {
            bb.union(&r.bbox);
        }
        bb
    };
    let set_origin = |paths: &mut Vec<PathRec>, first: u32, n: u16| -> IBox {
        let bb = group_bbox(paths, first, n);
        let (ox, oy) = if bb.is_empty() { (0, 0) } else { (bb.x0, bb.y0) };
        for r in paths.iter_mut().skip(first as usize).take(n as usize) {
            if r.flags & PF_GLYPH == 0 {
                r.ox = ox;
                r.oy = oy;
            }
        }
        bb
    };
    for w in words.iter_mut() {
        w.bbox = set_origin(&mut paths, w.first_path, w.n_paths);
    }
    for d in decorations.iter_mut() {
        d.bbox = set_origin(&mut paths, d.first_path, d.n_paths);
    }
    let wbox = |first: u16, n: u16| {
        let mut bb = IBox::EMPTY;
        for w in words.iter().skip(first as usize).take(n as usize) {
            bb.union(&w.bbox);
        }
        bb
    };
    for a in &mut ayahs {
        a.bbox = wbox(a.first_word, a.n_words);
    }
    for l in &mut lines {
        l.bbox = wbox(l.first_word, l.n_words);
    }

    // ── re-emit the v1 opcode stream in canonical order ──
    let mut ops: Vec<u8> = Vec::with_capacity(o_str - o_xs);
    for (i, r) in paths.iter_mut().enumerate() {
        if r.flags & PF_GLYPH != 0 {
            r.op_len = 0;
            continue;
        }
        let off = ops.len() as u32;
        encode_cmds(run(run_of[i]), r.ox, r.oy, &mut ops);
        r.op_off = off;
        r.op_len = ops.len() as u32 - off;
    }
    let mut glyphs = Vec::with_capacity(n_glyphs);
    for (gi, bbox) in glyph_bbox.iter().enumerate().take(n_glyphs) {
        let off = ops.len() as u32;
        encode_cmds(run(n_inline + gi), 0, 0, &mut ops);
        glyphs.push(GlyphRec { op_off: off, op_len: ops.len() as u32 - off, bbox: *bbox });
    }

    let mut sr = Rd { b, pos: o_str };
    let mut strings = Vec::with_capacity(n_strings);
    for _ in 0..n_strings {
        let len = sr.vi("string")? as usize;
        let end = sr.pos.checked_add(len).ok_or(Error::Truncated("string"))?;
        let s = b.get(sr.pos..end).ok_or(Error::Truncated("string"))?;
        sr.pos = end;
        strings.push(String::from_utf8_lossy(s).into_owned());
    }
    // What is left of the last section lists the records that follow it. A 1.0 file has nothing
    // left, and a 1.0 reader does not look.
    let mut listed: &[u8] = &[];
    if sr.pos < at {
        let n = sr.vi("record list")? as usize;
        listed = b.get(sr.pos..at).filter(|l| l.len() == n).ok_or(Error::Corrupt("record list"))?;
    }

    // `at` is the end of the last section
    let mut riwayah = String::new();
    let mut mark_hands = MarkHands::default();
    let mut rr = Rd { b, pos: at };
    let mut found = Vec::new();
    while rr.pos < b.len() {
        let kind = rr.u8("record")?;
        found.push(kind);
        let len = rr.vi("record")? as usize;
        let end = rr.pos.checked_add(len).ok_or(Error::Truncated("record"))?;
        let record = b.get(rr.pos..end).ok_or(Error::Truncated("record"))?;
        rr.pos = end;
        if kind == PAGE_RECORD_RIWAYAH {
            riwayah = String::from_utf8_lossy(record).into_owned();
        }
        if kind == PAGE_RECORD_MARK_HANDS {
            let mut r = Rd { b: record, pos: 0 };
            let n = r.vi("mark hands")? as usize;
            let print = record.get(r.pos..r.pos.saturating_add(n)).ok_or(Error::Truncated("mark hands"))?;
            mark_hands =
                MarkHands { print: String::from_utf8_lossy(print).into_owned(), marks: record[r.pos + n..].to_vec() };
        }
    }

    if !found.starts_with(listed) {
        return Err(Error::Truncated("record"));
    }

    Ok(PageData {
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
    })
}
