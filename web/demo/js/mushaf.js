// The one view: a mushaf of one or two leaves, and the state of what it wears and shows.
// Every tool reads and writes that state through `set`; nothing else keeps a setting.
(function () {
  'use strict';
  const { CanvasRenderer, T, Sel, LAYER, QvpEngine } = window.QVP;
  const { state: site, set: siteSet, on, el, pad, loadPage, pagesOf, engine, base, file, bytes, theme, query, reduced } = window.SITE;

  const id = m => 'hafs-kfgqpc-' + m;
  const num = (v, lo, hi, d) => (Number.isFinite(+v) && v !== null && v !== '' ? Math.min(hi, Math.max(lo, +v)) : d);
  const hex = v => (/^#?[0-9a-f]{6}$/i.test(v || '') ? '#' + v.replace('#', '') : null);
  const SCHEMES = ['dar-al-maarifa', 'dar-al-maarifa-tahfeez', 'lafz-e-noor', 'tajweed-quran-16-line', 'qurancom'];
  // The plain print of a mushaf wears its own published ornaments. `own` follows the mushaf.
  // head, number and margin are the labels of a page; dots, marks and waqf are null, a colour or
  // 'hide'; tint is the reader's own colour of a part of an ornament, by kind and part number.
  const PLAIN = {
    frame: 'own', header: 'own', marker: 'own', head: true, number: true, margin: true,
    lines: [], tint: {}, frameScale: 0, frameGap: 0, bandGap: 0, markScale: 0, labelScale: 0,
    paper: null, ink: null, dots: null, marks: null, waqf: null, band: null, bandMode: 'band',
    wordFx: null, letterFx: null, tajweed: null, off: [], zoom: 1, zframe: false, hide: null, q: '', sel: null, passage: null,
    zmode: 'steps', fill: 'centered', gaps: 'uniform', breaks: 'fitted', wgap: 1, relax: 0.5, stretch: 2, lead: 1, fillH: false, padTop: 0, padBottom: 0, opening: null, book: true,
  };
  const PARAMS = {
    zframe: 'zf',
    frame: 'frame', header: 'head', marker: 'mark', head: 'ph', number: 'pn', margin: 'pm', lines: 'lines', tint: 'tint',
    frameScale: 'fs', frameGap: 'fg', bandGap: 'bg', markScale: 'ms', labelScale: 'ls', paper: 'paper', ink: 'ink',
    dots: 'dots', marks: 'marks', waqf: 'waqf', band: 'band', bandMode: 'bm', wordFx: 'word', letterFx: 'letter', tajweed: 'tj', off: 'off', zoom: 'z', hide: 'hide', q: 'q', sel: 'sel', passage: 'pa',
    zmode: 'zm', fill: 'zf', gaps: 'zg', breaks: 'zb', wgap: 'wg', relax: 'zr', stretch: 'zs', lead: 'ld', fillH: 'fh', padTop: 'pt', padBottom: 'pb', opening: 'op', book: 'bk',
  };
  const KINDS = { frame: 'page_frame', header: 'surah_header', marker: 'ayah_mark', margin: 'margin_frame' };
  const flag = v => v !== '0', part = v => (v === 'hide' ? v : hex(v));
  const dotted = v => v.split('.');
  // how a value is written in the address, and read back from it
  const write = {
    lines: v => v.join('.'), off: v => v.join('.'), fillH: v => String(+v), head: v => String(+v), number: v => String(+v), margin: v => String(+v), book: v => String(+v), zframe: v => String(+v),
    tint: v => Object.entries(v).flatMap(([k, parts]) => Object.entries(parts).map(([n, c]) => `${k}.${n}.${c.slice(1)}`)).join('~'),
    sel: v => v.join('~'), q: v => v, passage: v => v,
    wordFx: v => `${v.key}.${v.value.replace('#', '')}`, letterFx: v => `${v.key}.${v.index}.${v.value.replace('#', '')}`,
  };
  const read = {
    opening: v => (v === 'coloured' ? v : null),
    passage: v => (/^\d+:\d+-\d+$/.test(v) ? v : null),
    q: v => v.slice(0, 60), sel: v => { const k = v.split('~'); return k.length === 2 && k.every(x => /^\d+:\d+:\d+$/.test(x)) ? k : null; },
    frame: v => v, header: v => v, marker: v => v, head: flag, number: flag, margin: flag, book: flag, zframe: flag,
    lines: v => dotted(v).filter(k => k in KINDS),
    tint: v => v.split('~').reduce((out, s) => { const [k, n, c] = dotted(s); if (k in KINDS && /^\d+$/.test(n) && hex(c)) (out[k] ||= {})[n] = hex(c); return out; }, {}),
    frameScale: v => num(v, 0, 2, 0), frameGap: v => num(v, 0, 40, 0), bandGap: v => num(v, 0, 20, 0), markScale: v => num(v, 0, 2, 0), labelScale: v => num(v, 0, 2, 0),
    paper: hex, ink: hex, dots: part, marks: part, waqf: part, band: hex, bandMode: v => (v === 'ink' ? v : 'band'),
    wordFx: v => { const [key, c] = dotted(v); return /^\d+:\d+:\d+$/.test(key) && part(c) ? { key, value: part(c) } : null; },
    letterFx: v => { const [key, i, c] = dotted(v); return /^\d+:\d+:\d+$/.test(key) && part(c) ? { key, index: num(i, 0, 40, 0), value: part(c) } : null; },
    tajweed: v => (SCHEMES.includes(v) ? v : null), off: v => v.split('.').map(Number).filter(Number.isInteger),
    zoom: v => num(v, 1, 4, 1), fillH: v => v === '1', wgap: v => num(v, 0.5, 3, 1), relax: v => num(v, 0, 1, 0.5), stretch: v => num(v, 1, 3.5, 2), lead: v => num(v, 1, 2.2, 1), padTop: v => num(v, 0, 120, 0), padBottom: v => num(v, 0, 120, 0),
    zmode: v => (['free', 'lens'].includes(v) ? v : 'steps'), fill: v => (['ragged', 'justified'].includes(v) ? v : 'centered'), gaps: v => (v === 'printed' ? v : 'uniform'), breaks: v => (['even', 'greedy'].includes(v) ? v : 'fitted'), hide: v => (['hide', 'block'].includes(v) ? v : null),
  };
  if (document.documentElement.classList.contains('app')) PLAIN.margin = false;
  const view = { ...PLAIN, page: num(query.get('page'), 1, 604, 41) };
  for (const [k, p] of Object.entries(PARAMS)) if (query.has(p)) view[k] = read[k](query.get(p)) ?? PLAIN[k];

  // The text is enlarged in fixed steps, chosen by how the lines set on each width over pages of
  // both mushafs: beyond a phone's last step words begin to stand alone on their lines.
  const zooms = () => (document.documentElement.classList.contains('app') ? [1, 1.3, 1.55, 1.85, 2.2] : [1, 1.45, 1.8, 2.1, 2.5, 3]);
  const snap = z => zooms().reduce((best, s) => (Math.abs(s - z) < Math.abs(best - z) ? s : best));

  if (view.zmode === 'steps') view.zoom = snap(view.zoom);

  const listeners = [];
  const changed = keys => { address(); for (const f of listeners) f(keys); };
  let shared = false;
  function address() {
    if (!shared) return;
    const u = new URL(location.href);
    for (const [k, p] of Object.entries(PARAMS)) {
      const v = view[k], same = JSON.stringify(v) === JSON.stringify(PLAIN[k]);
      if (same) u.searchParams.delete(p); else u.searchParams.set(p, v === null ? '' : write[k] ? write[k](v) : String(v).replace('#', ''));
    }
    u.searchParams.set('page', view.page);
    u.searchParams.set('m', site.mushaf);
    history.replaceState(null, '', u);
  }

  // ── what the data of a mushaf holds ──
  const sets = new Map(), atlases = new Map(), schemes = new Map();
  const once = (map, key, make) => map.get(key) || map.set(key, make().catch(e => { map.delete(key); throw e; })).get(key);
  // The ornaments are published a file a kind for each mushaf (window.QVP_ORN names the
  // release). A mushaf's set starts with what the first screen wears of its own and grows, one
  // file at a time, by what is worn or pictured later. ornaments() is the one place that reads them.
  const KIND = { pageFrame: 'page-frames', surahHeader: 'surah-headers', ayahMark: 'ayah-markers', marginFrame: 'margin-frames' };
  const sheets = new Map();
  // The head names, page numbers and margin words of the print of 1405 are not in the release
  // yet, which takes a mushaf's writing only when it is whole. Until then the site serves the
  // pieces that are drawn, and the places of the others stay empty. Delete the entry when the
  // release holds them.
  const OWN_LABELS = { 'hafs-kfgqpc-1405/labels': 'engine/site/v1/labels-hafs-kfgqpc-1405.qvo' };
  const ownLabels = style => `${style}/labels` in OWN_LABELS;
  const sheet = name => once(sheets, name, () => bytes(OWN_LABELS[name] ? (window.QVP_CDN || '') + OWN_LABELS[name] : `${window.QVP_ORN}${name}.qvo`));
  let listed = null;
  // what the release holds: a Map of '<mushaf>/<kind>' to its size in bytes
  const ornamentFiles = () => listed || (listed = bytes(window.QVP_ORN + 'manifest.json')
    .then(b => (have = new Map(JSON.parse(new TextDecoder().decode(b)).files.map(f => [f.file.replace(/\.qvo$/, ''), f.bytes]))))
    .catch(e => { listed = null; throw e; }));
  // the files a spec wears; all of one mushaf's as its one file
  function wornFiles(m, spec) {
    const of = new Map(), want = (style, kind) => (of.get(style) || of.set(style, []).get(style)).push(kind);
    for (const [part, kind] of Object.entries(KIND)) if (spec[part]) want(spec[part], kind);
    if (spec.labels) want(spec.lettering || spec.pageFrame || id(m), 'labels');
    return [...of].flatMap(([style, kinds]) => (kinds.length === 5 && !ownLabels(style) ? [`${style}/all`] : kinds.map(k => `${style}/${k}`)));
  }
  const holds = (s, n) => s.has.has(n) || (!n.endsWith('/opening-frames') && !(n in OWN_LABELS) && s.has.has(n.replace(/[^/]+$/, 'all')));
  function hold(m, names, key = m) {
    const s = sets.get(key) || sets.set(key, { set: null, has: new Set(), turn: Promise.resolve() }).get(key);
    const held = n => holds(s, n);
    const coming = names.filter(n => !held(n)).map(n => [n, sheet(n)]);
    // each is awaited in its turn below; one that fails before then is not left unheard
    for (const [, b] of coming) b.catch(() => {});
    const run = s.turn.then(async () => {
      for (const [n, b] of coming) {
        if (held(n)) continue;
        try {
          if (s.set) s.set.add(await b); else s.set = (await engine()).loadOrnaments(await b);
        } catch (e) {
          // a print's writing is its own file: without it the frame and the medallions are still drawn
          if (!n.endsWith('/labels')) throw e;
          console.error(`the ornament file ${n}.qvo did not load, so head names, page numbers and side words are missing: ${e.message || e}`);
          if (s.set) s.set.unlabelled = true;
          continue;   // not marked as held: asked again the next time it is worn
        }
        if (n.endsWith('/labels')) s.set.unlabelled = false;
        s.has.add(n);
      }
      return s.set;
    });
    s.turn = run.catch(() => {});
    return run;
  }
  // The engine refuses a whole dress that asks for labels the set does not hold, so a set whose
  // labels did not come is worn without them.
  const wearable = (set, spec) => (set?.unlabelled && spec ? { ...spec, labels: false, lettering: undefined } : spec);
  // The set of mushaf m with all that `spec` wears; with `kinds`, the files of those kinds of
  // every mushaf too, for a list of designs. With neither, all of the mushaf's own.
  let have = null;
  function needed(m, spec, kinds) {
    let names = spec ? wornFiles(m, spec) : [];
    if (kinds) names = names.concat(`${id(m)}/all`, [...have.keys()].filter(n => kinds.includes(n.split('/')[1]) && !n.startsWith(id(m) + '/')));
    return names.length ? names : [`${id(m)}/all`];
  }
  async function ornaments(m, spec, kinds) {
    if (kinds) have = await ornamentFiles();
    return hold(m, needed(m, spec, kinds));
  }
  // A phone's first pages wear their frame from a small file of its own (first-ornaments.py): the
  // whole set follows once they are drawn. Without the file the whole set is asked for at once.
  let opener = null;
  const opensWith = (m, n, spec) => window.QVP_FIRST && m === '1441' && n >= 40 && n <= 42 && phone.matches && !sets.get(m)?.set && [spec.pageFrame, spec.surahHeader, spec.ayahMark].every(v => v === id(m));
  const firstSet = () => opener || (opener = bytes(window.QVP_FIRST).then(async b => {
    const set = (await engine()).loadOrnaments(b);
    // after the first drawing, so that it does not share the line with what that waits for
    const rest = () => (window.FIRST_PAGE ? ornaments('1441', dressSpec(false, '1441')).catch(e => console.error(e)) : setTimeout(rest, 300));
    setTimeout(rest, 300);
    return set;
  }));
  // the same set, when it holds all of that already
  function ready(m, spec, kinds) {
    const s = sets.get(m);
    return s?.set && (!kinds || have) && needed(m, spec, kinds).every(n => holds(s, n)) ? s.set : null;
  }
  const atlas = m => once(atlases, m, async () => (await engine()).loadAtlas(await file(base(m) + 'atlas.qva')));
  const scheme = (m, s) => once(schemes, m + '/' + s, async () => (await engine()).loadTajweed(await file(`${window.QVP_CDN || ''}tajweed/v0.6.0/${id(m)}/${s}.qtd`)));
  // The decorated frames of pages 1 and 2 are one more file of the prints that have them,
  // read when such a frame is first worn there. A mushaf's `all` file does not hold them.
  const OPENINGS = ['hafs-kfgqpc-1405', 'hafs-kfgqpc-1414', 'hafs-kfgqpc-1441'];
  const opening = async (m, style) => { if (OPENINGS.includes(style)) await hold(m, [`${style}/opening-frames`]); };
  // the names the engine takes for each kind: 'own' is the mushaf's own, '' is the printed one
  const worn = (k, m = site.mushaf) => { const v = view[k]; return v === 'own' ? id(m) : v; };
  // the head of a page, its number and its margin words
  const LABELS = ['surah_name', 'juz', 'page_number', 'margin_mark'];
  // In the hand of the border, but a page of one print of al-Madinah never wears the other's
  // writing: a mushaf of 1405 keeps its own in any border, and none lends it its own.
  const hand = (m, frame) => (m === '1405' || !frame || frame.startsWith(id('1405')) ? id(m) : frame);
  const wants = { surah_name: 'head', juz: 'head', page_number: 'number', margin_mark: 'margin' };
  function dressSpec(spread, m = site.mushaf) {
    const frame = worn('frame', m), header = worn('header', m), marker = worn('marker', m);
    const labels = LABELS.filter(l => view[wants[l]]);
    if (!frame && !header && !marker && !labels.length) return null;
    const spec = {};
    if (frame) spec.pageFrame = frame;
    if (header) spec.surahHeader = header;
    if (marker) spec.ayahMark = marker;
    if (labels.length) { spec.labels = labels; spec.marginFrame = frame || id(m); }
    // the mushaf's own writing is named; another design's frame names its own
    if (labels.length && hand(m, frame) === id(m)) spec.lettering = id(m);
    if (frame && view.frameScale) spec.pageFrameScale = view.frameScale;
    if (frame && view.frameGap) spec.gap = view.frameGap;
    if (header && view.bandGap) spec.bandGap = view.bandGap;
    if (marker && view.markScale) spec.ayahMarkScale = view.markScale;
    if (labels.length && view.labelScale) spec.labelScale = view.labelScale;
    if (view.lines.length) spec.lineArt = view.lines.map(k => KINDS[k]);
    if (lum(inkOf()) > lum(paperOf())) spec.dark = true;
    // the room for the side signs is on the outer side of every page, also of one that stands alone
    spec.atBinding = true;
    return spec;
  }

  // The paper around the frame, as shares of the page's width, measured on an open printed mushaf of
  // 1406, the format of 1405: the side away from the fold holds the signs, the top the head names and
  // the foot the page number, so a page stands the same with them and without. The mushaf of 1441
  // wears them too: it is of the same format, and its PDF has single pages with no fold.
  const PAPER = { outer: 0.155, inner: 0.05, top: 0.12, bottom: 0.127 };
  // On a phone the paper is only what the signs, the head names and the number take, as shares of
  // the frame's width: print margins would make the text smaller there.
  const TIGHT = { outer: 0.03, inner: 0.03, top: 0.062, bottom: 0.062 };
  // On a phone the side signs are left off, and the margins are the same on both sides: the text
  // is as large as the screen allows.
  const phone = { get matches() { return document.documentElement.classList.contains('app'); } };
  // The pads that put the frame there, in a leaf of W by H. `frame` is the box of the page with
  // its frame and `all` with its labels too, both in page units. An odd page has the fold at its left.
  // Beside the frame the labels' room is on one side; above and below it is the same.
  function margins({ frame, all }, W, H, odd) {
    let left, top, wide, high;
    if (phone.matches) {
      // the frame as large as the paper takes it, the same on every page
      wide = Math.min(W / (1 + TIGHT.inner + TIGHT.outer), H / (frame[3] / frame[2] + TIGHT.top + TIGHT.bottom));
      left = (W - wide * (1 + TIGHT.inner + TIGHT.outer)) / 2 + wide * (odd ? TIGHT.inner : TIGHT.outer);
      top = wide * TIGHT.top; high = H - top - wide * TIGHT.bottom;
    } else {
      left = W * (odd ? PAPER.inner : PAPER.outer); top = W * PAPER.top;
      wide = W * (1 - PAPER.inner - PAPER.outer); high = H - top - W * PAPER.bottom;
    }
    const k = Math.min(wide / frame[2], high / frame[3]);
    const x = left + (wide - frame[2] * k) / 2 - (frame[0] - all[0]) * k, y = top + (high - frame[3] * k) / 2 - (all[3] - frame[3]) / 2 * k;
    return { padLeft: Math.max(0, x), padTop: Math.max(0, y), padRight: Math.max(0, W - x - all[2] * k), padBottom: Math.max(0, H - y - all[3] * k) };
  }

  // the reader's own colours of ornament parts, as the engine takes them: [ornament, part, colour]
  function tinted(spec, set) {
    const of = { frame: spec.pageFrame, header: spec.surahHeader, marker: spec.ayahMark, margin: spec.marginFrame };
    const colors = Object.entries(view.tint).flatMap(([k, parts]) => {
      const o = of[k] && set.find(KINDS[k], of[k]);
      return o ? Object.entries(parts).map(([n, c]) => [o.index, +n, c]) : [];
    });
    return colors.length ? { ...spec, colors } : spec;
  }
  // dots, marks and waqf signs: the engine's categories of a mark
  const CATEGORIES = { dots: [3], marks: [1, 2, 4, 5], waqf: [6] };
  const wordOf = (page, key) => page.words.find(w => `${w.surah}:${w.ayah}:${w.word}` === key);
  function paintParts(p) {
    const apply = (sel, value) => (value === 'hide' ? p.hide(sel) : p.style(sel, value, { layer: LAYER.THEME }));
    for (const [k, list] of Object.entries(CATEGORIES)) if (view[k]) for (const c of list) apply(Sel.category(c), view[k]);
    const w = view.wordFx && wordOf(p, view.wordFx.key);
    if (w) apply(Sel.word(w.index), view.wordFx.value);
    const l = view.letterFx && wordOf(p, view.letterFx.key);
    if (l && view.letterFx.index < p.letters(l.index).length) apply(Sel.letter(l.index, view.letterFx.index, 'all'), view.letterFx.value);
  }

  // ── colours ──
  const paperOf = () => view.paper || theme().paper;
  const inkOf = () => view.ink || theme().ink;
  const long = c => (c.length === 4 ? '#' + [...c.slice(1)].map(x => x + x).join('') : c);
  const lum = c => { const [r, g, b] = [1, 3, 5].map(i => parseInt(long(c).slice(i, i + 2), 16) / 255).map(v => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  // At a phone's size a pale ruling colour makes its letter look missing. There a colour under
  // 3:1 on the paper is taken a step deeper (or lighter on a dark paper), its hue kept, until it
  // reaches it. The printed colour stays wherever it is already readable.
  const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
  function readable(colour, paper = paperOf()) {
    let c = colour.slice(0, 7);
    if (!phone.matches) return c;
    const to = lum(paper) > 0.4 ? 0 : 255;
    for (let k = 1; k <= 20 && ratio(c, paper) < 3; k++) c = '#' + [1, 3, 5].map(i => Math.round(parseInt(colour.slice(i, i + 2), 16) * (1 - k / 25) + to * k / 25).toString(16).padStart(2, '0')).join('');
    return c;
  }
  // a ruling's name as it is shown; the data of one scheme lacks a space
  const ruling = (entry, lang) => ((lang === 'en' && entry.label.en) || entry.label.ar).replace('مدّواجب', 'مدّ واجب');
  const contrast = () => { const a = lum(paperOf()), b = lum(inkOf()); return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05); };

  // Enlarged text takes the leaf for itself: the frame, the head names, the side signs and the
  // page number leave, and the surah header and ayah marks stay, being part of the text. Two
  // thresholds, so a size near the printed one does not flicker. `zframe` keeps the frame.
  const bareAt = was => !view.zframe && view.zoom > (was ? 1.02 : 1.05);
  const barely = spec => (spec && (spec.surahHeader || spec.ayahMark) ? Object.fromEntries(['surahHeader', 'ayahMark', 'dark'].filter(k => spec[k]).map(k => [k, spec[k]])) : null);

  // ── the leaves ──
  class Leaf {
    constructor(host, book, held) {
      this.book = book; this.page = null; this.n = 0; this.raf = 0; this.turn = 0; this.asked = 0; this.hl = 0; this.word = -1; this.open = new Set(); this.writing = false; this.dims = [];
      // the two leaves stand in the page from the first paint, as plain paper
      this.el = held || host.appendChild(el('div', 'leaf mpage'));
      this.canvas = this.el.appendChild(document.createElement('canvas'));
      this.renderer = new CanvasRenderer(this.canvas);
      this.el.tabIndex = 0; this.el.setAttribute('role', 'application');
      this.gestures();
    }
    // what the state asks of page n beyond its own file
    async assets(m, n) {
      let spec = this.book.bare ? barely(dressSpec(this.book.spread)) : dressSpec(this.book.spread), refused = [];
      let set = null, tj = null;
      const done = this.book.loading(this);
      let lost = false;
      if (spec) {
        try {
          // the coloured frames of the first two pages of 1405 take the place of the print's
          // own in a set of their own: the engine knows both by the same name
          if (n <= 2 && m === '1405' && view.opening && spec.pageFrame === id(m)) set = await hold(m, [...wornFiles(m, spec), `${id(m)}-coloured/opening-frames`], m + '/coloured');
          else {
            if (opensWith(m, n, spec)) set = await firstSet().catch(() => null);
            // no surah begins on those pages, and the small file holds no header
            if (set) spec = { ...spec, surahHeader: undefined };
            if (!set) { set = await ornaments(m, spec); if (n <= 2) await opening(m, spec.pageFrame); }
          }
        }
        catch (e) { console.error(e); window.FAILED?.(e); refused.push('ornaments'); lost = true; }
      }
      if (view.tajweed) { try { tj = await scheme(m, view.tajweed); } catch (e) { console.error(e); refused.push('tajweed'); lost = true; } }
      done(lost);
      return { spec, set, tj, refused };
    }
    // The drawing of page n's text in its decorated frame, when the page wears what the site's
    // first view wears: build.py places it for that only.
    stillOf(m, n) {
      const own = ['frame', 'header', 'marker', 'head', 'number', 'margin', 'frameScale', 'frameGap', 'bandGap', 'markScale', 'labelScale', 'lines', 'zoom', 'lead', 'fillH', 'padTop', 'padBottom', 'opening'];
      if (n > 2 || own.some(k => JSON.stringify(view[k]) !== JSON.stringify(PLAIN[k]))) return null;
      return file(`openings/${id(m)}-${n}-${+this.book.spread}.svg`).then(b => URL.createObjectURL(new Blob([b], { type: 'image/svg+xml' }))).catch(() => null);
    }
    // Page n and all it wears, read while the old page stays. `wait` is how long the ornaments
    // may keep the text waiting: after it the page shows without them. Pages 1 and 2 cannot show
    // without their frame, which places their lines: after the wait their text is shown from the
    // drawing made for it, and the page takes its place around the same words.
    async prepare(n, wait = 0) {
      const m = site.mushaf;
      if (!n) return { n };
      let page;
      const e = await engine();
      try { page = await loadPage(m, n, { letters: true }); }
      catch (e) { console.error(e); window.FAILED?.(e); return { n, failed: true }; }
      const drawing = wait && n <= 2 ? this.stillOf(m, n) : null;
      const at = this.book.changes, all = this.assets(m, n);
      let got = wait ? await Promise.race([all, new Promise(r => setTimeout(r, wait))]) : await all, still = null;
      if (!got && n <= 2) {
        still = await drawing;
        if (!still) got = await all;
      }
      return { n, m, e, page, got, still, at, later: got ? null : all };
    }
    adopt({ n, m, e, page, got, still, later, failed }) {
      this.turn++;
      this.unstill();
      if (failed) { this.fail(n); return; }
      if (this.page) this.page.free();
      if (!n) { this.page = null; this.n = 0; this.el.hidden = true; return; }
      this.e = e; this.page = page; this.n = n; this.m = m; this.dims = []; this.hl = 0; this.word = -1; this.open.clear();
      this.el.hidden = false; this.el.querySelector('.mpage-error')?.remove();
      if (still) this.hold(still);
      else this.wear(got || { spec: dressSpec(this.book.spread), set: null, tj: null, refused: [] });
      // the frame that was late comes in by a fade
      if (later) later.then(all => { if (this.page !== page) return; if (still) { if (this.still && !all.refused.includes('ornaments')) this.wear(all); } else this.dress(this.turn, ['frame']); });
    }
    // the text alone, in the ink of the page, where the frame will leave it
    hold(url) {
      this.el.classList.toggle('odd', this.n % 2 === 1);
      this.still = this.el.appendChild(el('div', 'still-text'));
      this.still.setAttribute('aria-hidden', 'true');
      this.still.style.cssText = `background:${inkOf()};-webkit-mask-image:url(${url});mask-image:url(${url})`;
      this.paint(); this.el.classList.add('framed');
      this.canvas.style.visibility = 'hidden';
      this.el.dataset.page = this.n;
      this.name();
      window.FIRST_PAGE = window.FIRST_PAGE || performance.now();
      for (const f of this.book.stoodFns) f(this);
    }
    unstill() {
      if (!this.still) return;
      this.still.remove(); this.still = null; this.canvas.style.visibility = '';
    }
    name() { if (this.n) this.el.setAttribute('aria-label', window.SITE.t('pageAria', this.n, window.SITE.t('y' + this.m))); }
    fail(n) { this.el.hidden = false; this.el.querySelector('.mpage-error')?.remove(); this.el.append(el('p', 'mpage-error', window.SITE.t('failed', n))); }
    async dress(turn = this.turn, change = null) {
      const p = this.page; if (!p) return;
      // a later request for this leaf makes this answer stale: it is dropped when it comes
      const asked = ++this.asked;
      const got = await this.assets(this.m, this.n);
      // without its frame a page of the drawing stays as it is, with the line that asks again
      if (this.still && got.refused.includes('ornaments')) return;
      if (turn === this.turn && p === this.page && asked === this.asked) this.wear(got, change);
    }
    // everything the state asks of this page, from a clean page each time
    wear({ spec, set, tj, refused }, change = null) {
      const p = this.page;
      // the page fades in once over the drawing of its text, which lies where its words are
      const drawn = this.still;
      if (drawn) {
        this.still = null; this.canvas.style.visibility = '';
        const in_ = window.MOTION.still ? 0 : 300;
        if (in_) this.canvas.animate([{ opacity: 0 }, { opacity: 1 }], { duration: in_, fill: 'backwards' });
        setTimeout(() => drawn.remove(), in_ + 50);
      }
      this.refused = refused;
      // a change the reader asked for shows as a change: the old drawing fades over the new one
      const faded = change && !change.includes('zoom') && !change.includes('tajweed') ? window.MOTION.fade(this.el, this.canvas, change.includes('paper') ? 400 : 220) : null;
      clearTimeout(this.rules);
      p.clearStyles(); p.removeMask(); p.undress(); this.dims = [];
      p.setDefaultColor(inkOf());
      this.paint();
      this.el.classList.toggle('framed', !!(spec && spec.pageFrame) || (this.book.bare && view.frame !== ''));
      this.spec = spec; this.tj = tj;
      this.fit();
      // the frame's own box first, then the page as it is worn: the paper is measured from the frame
      this.boxes = null;
      if (spec && set) {
        const on = wearable(set, spec);
        const bare = on.pageFrame && on.labels && p.dress(set, { ...tinted(on, set), labels: false, marginFrame: null }) && p.dressInfo().viewBox;
        if (!p.dress(set, tinted(on, set))) this.refused.push('dress');
        else if (on.pageFrame) this.boxes = { frame: bare || p.dressInfo().viewBox, all: p.dressInfo().viewBox };
      }
      this.el.classList.toggle('odd', this.n % 2 === 1);
      paintParts(p);
      this.matches = window.WORDS.search(p, view.q);
      for (const f of this.matches) p.style(Sel.word(f.word), theme().mark, { layer: LAYER.THEME });
      this.select();
      this.dim();
      if (tj) this.colour(tj, change?.includes('tajweed') && !window.MOTION.still);
      if (view.hide) { p.maskTransition(window.MOTION.still ? 0 : 200); p.maskOptions({ blockColor: '#cfc6ae' }); p.mask(T.page(), view.hide); for (const w of this.open) p.unmaskWord(w); }
      this.fit();
      // the new drawing is made now, under the old one, so the fade does not wait for it
      if (faded && this.view) { this.renderer.baseKey = ''; this.renderer.draw(p, this.view, this.dpr); }
      faded?.();
      this.el.dataset.ready = '1'; this.el.dataset.page = this.n;
      this.name();
      window.FIRST_PAGE = window.FIRST_PAGE || performance.now();
      this.book.ready(this);
    }
    // the colours of a tajweed mushaf come in one ruling after another, within 300 ms
    colour(tj, inTurn) {
      const p = this.page, rules = tj.header.legend.map((entry, i) => ({ classes: view.off.includes(i) ? [] : entry.classes, color: readable(entry.color) })).filter(r => r.classes.length);
      const gap = Math.min(40, 160 / Math.max(1, rules.length));
      let i = 0;
      const next = () => {
        const rule = rules[i++];
        for (const c of rule?.classes || []) p.styleTajweed(tj, { classIndex: c, color: rule.color === tj.header.legend.find(l => l.classes.includes(c)).color.slice(0, 7) ? null : rule.color, transitionMs: inTurn ? 120 : 0 });
        this.draw();
        if (i < rules.length) { if (inTurn) this.rules = setTimeout(() => { if (p === this.page) next(); }, gap); else next(); }
      };
      next();
    }
    // the selection is two words of one page; the engine draws its band and moves it
    select() {
      const p = this.page, [a, b] = (view.sel || []).map(key => wordOf(p, key));
      p.selectionBand({ mode: 'band', band: theme().select, radius: 1.5 });
      if (a && b) p.select(a.index, b.index); else p.clearSelection();
    }
    // what the layout is asked for at a size of the text: the printed size asks for no new rows
    layoutSpec(zoom = view.zoom) {
      const pad = zoom > 1 ? (this.book.bare ? 12 : 6) : 4, W = this.el.clientWidth, H = this.el.clientHeight;
      // enlarged text takes the paper for itself
      const around = zoom > 1 || !this.boxes ? { padTop: pad, padBottom: pad, padLeft: pad, padRight: pad } : margins(this.boxes, W, H, this.n % 2 === 1);
      const spec = { viewportW: W, viewportH: H, ...around, padTop: around.padTop + view.padTop, padBottom: around.padBottom + view.padBottom, surahHeaderFrames: true };
      if (view.fillH) spec.fillHeight = true; else if (view.lead > 1) spec.lineSpacing = view.lead;
      // On a desk the leaf widens for enlarged text (site.css). The letters keep the size they
      // would have on a leaf of the printed page's shape, and the lines take the added width.
      const wide = this.book.bare && !phone.matches ? Math.min(1, (H * 0.712 - 2 * pad) / (W - 2 * pad)) : 1;
      if (zoom > 1 && view.zmode !== 'lens') spec.reflow = { zoom: Math.max(1.01, zoom * wide), fill: view.fill, gaps: view.gaps, breaks: view.breaks, wordGap: view.wgap, relax: view.relax, maxStretch: view.stretch };
      return spec;
    }
    // the word the reader is at, and where it is on the screen: it stays there through a new layout
    place() {
      const p = this.page; if (!this.view || !this.L) return null;
      const W = this.el.clientWidth, H = this.el.clientHeight, scrolled = this.view.offsetY < -2;
      let x = W / 2, y = H * 0.4, word = -1;
      // under the fingers, when they are what changes the size
      if (this.pin) { [x, y] = this.pin; const q = p.viewToLayout(this.view, x, y), hit = p.hitTestView(q.x, q.y, { maxDistance: 80 }); if (hit && hit.word >= 0) return { word: hit.word, x, y }; }
      if (!scrolled && this.word >= 0) {
        const w = p.words[this.word], L = p.currentLayout;
        if (w) { x = this.view.offsetX + this.view.scale * ((w.x0 + w.x1) / 2 * L.scale + L.offsetX); y = this.view.offsetY + this.view.scale * (((w.y0 + w.y1) / 2 + (L.lineDy?.[w.line] || 0)) * L.scale + L.offsetY); if (!L.reflowed) word = this.word; }
      }
      if (word < 0 && scrolled) { const q = p.viewToLayout(this.view, x, y), hit = p.hitTestView(q.x, q.y, { maxDistance: 80 }); word = hit ? hit.word : -1; }
      return word < 0 ? null : { word, x, y };
    }
    // the page without its words: what leaves or comes when the text is enlarged
    shell() {
      const p = this.page; if (!p || !this.view || this.el.hidden || !this.canvas.width) return null;
      p.maskTransition(0); p.mask(T.page(), 'hide'); this.renderer.baseKey = ''; this.renderer.draw(p, this.view, this.dpr);
      const copy = document.createElement('canvas'); copy.width = this.canvas.width; copy.height = this.canvas.height; copy.className = 'ghost';
      copy.getContext('2d').drawImage(this.canvas, 0, 0);
      p.removeMask();
      if (view.hide) { p.maskOptions({ blockColor: '#cfc6ae' }); p.mask(T.page(), view.hide); for (const w of this.open) p.unmaskWord(w); }
      this.renderer.baseKey = ''; this.draw();
      return copy;
    }
    // the leaf's paper; the fold's shade lies over its colour, and the page edges take it
    paint() { this.el.style.backgroundColor = paperOf(); this.el.style.setProperty('--leaf', paperOf()); }
    // The pages behind this one, at its outer side: thin where few, by the page's place in the
    // mushaf. The book is read from the right, so what is read lies there.
    edges3d() {
      if (!this.n) return;
      const side = this.n % 2 ? 1 : -1, behind = side > 0 ? this.n / 604 : (604 - this.n) / 604;
      // the leaves under this page: one to five edges, each a cream strip of 1.5px and a fine line,
      // stepped outwards and downwards
      const sheets = 1 + Math.round(4 * behind);
      const lines = Array.from({ length: sheets }, (_, i) => i + 1).map(i => `${side * (2 * i - 0.5)}px ${1.25 * i - 0.5}px 0 0 var(--under),${side * 2 * i}px ${1.25 * i}px 0 0 var(--edge)`);
      // under the last one the cover: a thin rim at the outer side and the bottom, none at the top
      lines.push(`${side * 2 * sheets}px ${1.25 * sheets}px 0 1.25px var(--cover)`);
      this.el.style.setProperty('--sheets', lines.join(','));
    }
    fit(keep = false) {
      const p = this.page; if (!p || this.still) return;
      const W = this.el.clientWidth, H = this.el.clientHeight; if (!W || !H) return;
      this.dpr = Math.min(Math.max(2, devicePixelRatio || 1), 3);
      // a new size empties the canvas
      const resized = this.canvas.width !== Math.round(W * this.dpr) || this.canvas.height !== Math.round(H * this.dpr);
      if (resized) { this.canvas.width = Math.round(W * this.dpr); this.canvas.height = Math.round(H * this.dpr); }
      const at = keep ? this.place() : null;
      const L = p.layout(this.layoutSpec());
      this.L = L; this.view = { scale: L.fitScale, offsetX: L.fitX, offsetY: L.fitY };
      const lens = view.zmode === 'lens' && view.zoom > 1;
      if (lens) this.view = this.e.viewClamp(this.e.viewZoomAbout(this.view, W / 2, H * 0.3, view.zoom), L.contentW, L.contentH, W, H);
      else if (at) this.view = this.e.viewClamp(p.viewAnchor(this.view, at.word, 0.5, 0.5, at.x, at.y, W, H), L.contentW, L.contentH, W, H);
      this.el.classList.toggle('scrolls', lens || L.contentH * L.fitScale > H + 2);
      this.renderer.baseKey = ''; this.edges();
      // drawn at once after a new size, so that no frame shows an empty leaf
      if (resized) this.renderer.draw(p, this.view, this.dpr);
      this.draw();
    }
    draw() {
      if (!this.raf && this.page && this.view) this.raf = requestAnimationFrame(now => {
        this.raf = 0; if (!this.page) return;
        const moving = this.page.tick(now);
        this.renderer.draw(this.page, this.view, this.dpr);
        if (moving) this.draw();
      });
    }
    async scroll(dy, dx = 0) {
      const e = await engine();
      const was = this.view.offsetY;
      this.view = e.viewClamp(e.viewPan(this.view, dx, dy), this.L.contentW, this.L.contentH, this.el.clientWidth, this.el.clientHeight);
      this.edges(); this.draw();
      return Math.abs(this.view.offsetY - was) > 0.5;
    }
    // the band sits behind the ink: nothing covers the text
    choose(word) {
      const p = this.page; this.word = word;
      // a page being written has no mark on it until its words are there
      if (this.writing) return;
      if (word < 0) { if (this.hl) { p.removeHighlight(this.hl); this.hl = 0; } }
      else if (this.hl) p.moveHighlight(this.hl, T.word(word));
      else {
        const ink = view.bandMode === 'ink';
        this.hl = p.highlight(T.word(word), { mode: view.bandMode, ...(ink ? { ink: view.band || theme().mark } : { band: view.band ? view.band + '66' : theme().band }), radius: 1.5, transitionMs: reduced ? 0 : 180, layer: LAYER.SELECTION });
      }
      this.dim();
      this.draw();
    }
    // while the book is asked to, the other words of the page step back to 42%
    dim() {
      const p = this.page; if (!p) return;
      for (const h of this.dims) p.removeStyle(h);
      this.dims = [];
      if (!this.book.focus || this.word < 0 || this.writing || view.hide || view.tajweed) return;
      // below the top layer, where a letter under the pointer is lit
      const how = { layer: LAYER.THEME };
      this.dims = [p.style(Sel.page(), inkOf() + '6b', how), p.style(Sel.word(this.word), inkOf(), how)];
    }
    // the word panel is drawn from the page as it is without the dimming
    undimmed(draw) {
      const p = this.page, dimmed = this.dims.length > 0;
      for (const h of this.dims) p.removeStyle(h);
      this.dims = [];
      draw();
      if (dimmed) this.dim();
    }
    // a page longer than its window says so at the edge, and a button goes on to its end
    edges() {
      const scrolls = this.el.classList.contains('scrolls') && !(view.zmode === 'lens' && view.zoom > 1), room = scrolls ? this.L.contentH * this.view.scale - this.el.clientHeight : 0;
      const up = scrolls && -this.view.offsetY > 2, down = scrolls && -this.view.offsetY < room - 2;
      this.el.classList.toggle('more-up', up); this.el.classList.toggle('more-down', down);
      this.el.style.setProperty('--fade', paperOf());
      this.more.hidden = !scrolls;
      this.more.textContent = down ? '↓' : '↑';
      this.more.setAttribute('aria-label', window.SITE.t(down ? 'moreDown' : 'moreUp'));
    }
    tap(x, y) {
      // the drawing of the text is not yet a page: nothing on it answers
      if (this.still) return;
      if (this.book.parts && this.book.parts.tap(this, x, y)) return;
      const q = this.page.viewToLayout(this.view, x, y);
      const hit = this.page.hitTestView(q.x, q.y, { maxDistance: 6 });
      const word = hit && hit.word >= 0 ? hit.word : -1;
      if (word >= 0 && view.hide && !this.open.has(word)) { this.open.add(word); this.page.unmaskWord(word); this.draw(); this.book.did('hide'); }
      this.book.pick(this, word);
    }
    gestures() {
      let down = null, moved = false;
      this.more = this.el.appendChild(el('button', 'more', '↓')); this.more.type = 'button'; this.more.hidden = true;
      for (const k of ['pointerdown', 'pointerup', 'keydown']) this.more.addEventListener(k, e => e.stopPropagation());
      this.more.onclick = () => this.scroll(this.el.classList.contains('more-down') ? -this.el.clientHeight * 0.75 : 1e6);
      const local = e => { const r = this.el.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
      const fingers = new Map(); let span = null;
      const apart = () => { const [a, b] = [...fingers.values()]; return Math.hypot(a[0] - b[0], a[1] - b[1]); };
      this.el.addEventListener('pointerdown', e => {
        if (e.pointerType === 'touch') fingers.set(e.pointerId, local(e));
        if (fingers.size === 2) { const [a, b] = [...fingers.values()]; this.pin = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]; if (this.n && this.book.spread) view.page = this.n; span = { d: apart(), zoom: view.zoom }; down = null; return; }
        down = { at: local(e), x: local(e)[0], y: local(e)[1], cy: e.clientY }; moved = false;
      });
      for (const k of ['pointerup', 'pointercancel', 'pointerleave']) this.el.addEventListener(k, e => { fingers.delete(e.pointerId); if (fingers.size < 2 && span) { span = null; window.ZOOM.release(); setTimeout(() => { this.pin = null; }, 300); } });
      this.el.addEventListener('pointermove', e => {
        if (!this.page || this.still) return;
        const [x, y] = local(e);
        if (fingers.has(e.pointerId)) fingers.set(e.pointerId, [x, y]);
        if (span && fingers.size === 2) { window.ZOOM.pinch(span.zoom, apart() / span.d, this); return; }
        if (!down) { if (e.pointerType === 'mouse') this.book.parts?.hover(this, x, y); return; }
        if (Math.hypot(x - down.at[0], y - down.at[1]) > 8) moved = true;
        if (moved && !this.el.classList.contains('scrolls') && Math.abs(x - down.at[0]) > Math.abs(y - down.at[1]) && !this.book.strip.drag(x - down.at[0])) for (const l of this.book.leaves) window.MOTION.drag(l, x - down.at[0]);
        if (moved && this.el.classList.contains('scrolls')) {
          // a finger that has reached the end of the page goes on to scroll the site
          const by = e.clientY - down.cy, touch = e.pointerType === 'touch', across = view.zmode === 'lens' ? x - down.x : 0;
          down.cy = e.clientY; down.y = y; down.x = x;
          this.scroll(by, across).then(went => { if (!went && touch) scrollBy({ top: -by, behavior: 'instant' }); });
        }
      });
      this.el.addEventListener('pointerup', async e => {
        if (!down || !this.page) return;
        const [x, y] = local(e), dx = x - down.at[0], dy = y - down.at[1], was = moved; down = null;
        if (!was) { this.tap(x, y); return; }
        const turns = (await engine()).swipePages(dx, dy, 0, 0);
        if (turns) this.book.turnBy(turns); else this.book.settle();
      });
      this.el.addEventListener('pointercancel', () => { down = null; this.book.settle?.(); });
      this.el.addEventListener('pointerleave', () => this.book.parts?.hover(null));
      let wheel = null;
      // two fingers across a trackpad move the page as a finger on a screen does
      let pan = null;
      this.el.addEventListener('wheel', e => {
        if (!this.page || this.still || e.ctrlKey || e.metaKey || this.el.classList.contains('scrolls') || (!pan && Math.abs(e.deltaX) <= Math.abs(e.deltaY))) return;
        e.preventDefault();
        pan ||= { dx: 0, turned: false };
        clearTimeout(pan.end);
        pan.end = setTimeout(() => { if (!pan.turned) this.book.settle(); pan = null; }, 180);
        if (pan.turned) return;
        pan.dx -= e.deltaX;
        if (Math.abs(pan.dx) > 120) { pan.turned = true; this.book.turnBy(pan.dx > 0 ? 1 : -1); return; }
        if (!this.book.strip.drag(pan.dx)) for (const l of this.book.leaves) window.MOTION.drag(l, pan.dx);
      }, { passive: false });
      this.el.addEventListener('wheel', e => {
        if (this.page && !this.still && (e.ctrlKey || e.metaKey)) {
          e.preventDefault();
          if (!wheel) { wheel = { zoom: view.zoom, by: 0 }; if (this.n && this.book.spread) view.page = this.n; }
          this.pin = local(e);
          wheel.by -= e.deltaY * 0.01; window.ZOOM.pinch(wheel.zoom, Math.exp(wheel.by), this);
          clearTimeout(wheel.end); wheel.end = setTimeout(() => { wheel = null; window.ZOOM.release(); this.pin = null; }, 250);
          return;
        }
        if (!this.page || !this.el.classList.contains('scrolls')) return;
        const was = this.view.offsetY, room = this.L.contentH * this.view.scale - this.el.clientHeight;
        if ((e.deltaY > 0 && -was < room - 1) || (e.deltaY < 0 && was < -1)) { e.preventDefault(); this.scroll(-e.deltaY); }
      }, { passive: false });
      this.el.addEventListener('keydown', e => this.book.key(this, e));
    }
    words() { return window.WORDS.list(this.page); }
  }

  // ── the pages beside the one shown ──
  // On a phone the page before and the page after are drawn in idle time, at the size of the
  // screen, so a turn shows them beside the leaving page as a strip of paper. Three leaves stand
  // at most: the two beside are dropped when the page takes more than one leaf or is enlarged.
  const GAP = 12;
  class Strip {
    constructor(book) {
      this.book = book; this.sides = {}; this.key = 0; this.timer = 0; this.moving = null; this.at = 0;
      // a leaf of the strip answers nothing: it is a drawing only
      this.quiet = { bare: false, spread: false, focus: false, parts: null, stoodFns: [], loading: () => () => {}, ready: () => {} };
    }
    get on() { return phone.matches && !window.MOTION.still && !this.book.spread && !this.book.bare && view.zoom <= 1; }
    side(k) {
      let s = this.sides[k];
      if (!s) {
        const host = this.book.host.appendChild(el('div', 'mpage side-leaf'));
        host.setAttribute('aria-hidden', 'true');
        s = this.sides[k] = { leaf: new Leaf(host, this.quiet, host), n: 0, key: -1 };
        host.tabIndex = -1;
      }
      return s;
    }
    drop() {
      for (const s of Object.values(this.sides)) { s.leaf.page?.free(); s.leaf.page = null; s.leaf.canvas.width = 0; s.leaf.el.remove(); }
      this.sides = {}; this.rest();
    }
    // what is drawn is out of date; it is drawn again when the reader has been still a moment
    stale() { this.key++; this.later(); }
    later() { clearTimeout(this.timer); this.timer = setTimeout(() => (window.requestIdleCallback || setTimeout)(() => this.draw(), { timeout: 1200 }), 450); }
    async draw() {
      if (this.moving) return this.later();
      if (!this.on) return this.drop();
      const cur = this.book.leaves[0]; if (!cur.page) return this.later();
      const have = await pagesOf(site.mushaf), key = this.key;
      for (const k of [1, -1]) {
        const n = cur.n + k;
        if (!have.includes(n)) { const s = this.sides[k]; if (s) s.n = 0; continue; }
        const s = this.side(k);
        if (s.n === n && s.key === key && s.m === site.mushaf) continue;
        this.place(k);
        const got = await s.leaf.prepare(n);
        if (key !== this.key || this.moving || !this.sides[k]) { got.page?.free(); return this.later(); }
        s.leaf.adopt(got); s.leaf.edges3d(); s.n = n; s.m = site.mushaf; s.key = key;
        // one leaf in each idle turn
        return this.later();
      }
    }
    // the next page lies at the left of the page shown, as in the print
    place(k) {
      const s = this.sides[k], cur = this.book.leaves[0].el; if (!s) return;
      s.leaf.el.style.width = `${cur.offsetWidth}px`; s.leaf.el.style.height = `${cur.offsetHeight}px`;
      s.leaf.el.style.left = `${cur.offsetLeft - k * (cur.offsetWidth + GAP)}px`; s.leaf.el.style.top = `${cur.offsetTop}px`;
    }
    ready(k) {
      const s = this.sides[k], cur = this.book.leaves[0];
      return !!(this.on && s && s.n === cur.n + k && s.key === this.key && s.m === site.mushaf && s.leaf.canvas.width);
    }
    all() { return [this.book.leaves[0].el, ...Object.values(this.sides).map(s => s.leaf.el)]; }
    move(x) {
      this.at = x;
      for (const k of Object.keys(this.sides)) { this.place(+k); this.sides[k].leaf.el.style.visibility = 'visible'; }
      for (const e of this.all()) e.style.transform = `translateX(${x}px)`;
    }
    rest() {
      this.at = 0;
      for (const e of this.all()) e.style.transform = '';
      for (const s of Object.values(this.sides)) s.leaf.el.style.visibility = '';
    }
    // the finger holds the strip; where there is no page to come it gives only a little
    drag(dx) {
      if (this.moving) return true;
      const k = dx > 0 ? 1 : -1;
      if (!this.on || !(this.ready(1) || this.ready(-1))) return false;
      this.move(this.ready(k) ? dx : dx * 0.25);
      return true;
    }
    slide(to, ms) {
      const from = this.at;
      this.move(to);
      return Promise.all(this.all().map(e => e.animate([{ transform: `translateX(${from}px)` }, { transform: `translateX(${to}px)` }], { duration: ms, easing: 'cubic-bezier(.2,.7,.2,1)' }).finished.catch(() => {})));
    }
    settle() { if (!this.moving && this.at) this.slide(0, window.MOTION.ms('fast')).then(() => { if (!this.moving) this.rest(); }); }
    // the strip goes on by one page, then the page shown takes the place of the one that came
    turn(k, n) {
      const to = k * (this.book.leaves[0].el.offsetWidth + GAP);
      this.moving = (async () => {
        await this.slide(to, window.MOTION.ms('base'));
        await this.book.show(n);
        // the leaf has drawn by the second frame
        await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
        this.rest(); this.moving = null; this.later();
      })();
      return this.moving;
    }
  }

  class Book {
    constructor(host) {
      this.host = host; this.turn = 0; this.changes = 0; this.pickers = []; this.stoodFns = []; this.readyFns = []; this.didFns = []; this.picked = null; this.spread = false;
      this.busy = new Set(); this.broken = new Set(); this.bare = bareAt(false);
      this.note = host.parentElement.appendChild(el('div', 'stagenote')); this.note.hidden = true;
      const held = host.querySelectorAll('.leaf');
      this.leaves = [new Leaf(host, this, held[0]), new Leaf(host, this, held[1])];
      this.measure();
      this.strip = new Strip(this);
      listeners.push(keys => { if (keys.some(k => !['page', 'sel', 'q'].includes(k))) this.strip.stale(); else this.strip.later(); });
      new ResizeObserver(() => {
        const was = this.spread; this.measure(); this.strip.stale();
        if (was !== this.spread) this.show(view.page, true);
        for (const l of this.leaves) l.fit();
      }).observe(host.parentElement);
      on('mushaf', () => { this.show(view.page, true); changed(['mushaf']); });
      const again = () => requestAnimationFrame(() => { for (const l of this.leaves) l.fit(); });
      addEventListener('resize', again); on('lang', () => this.leaves.forEach(l => l.name()));
      on('theme', () => this.redress());
      this.show(view.page);
    }
    // What a page wears is still being read, or did not come: the stage says so, over the page.
    // A wait shorter than 400 ms says nothing.
    loading(leaf) {
      this.broken.delete(leaf);
      const timer = setTimeout(() => { this.busy.add(leaf); this.tell(); }, 400);
      return lost => { clearTimeout(timer); this.busy.delete(leaf); if (lost) this.broken.add(leaf); this.tell(); };
    }
    tell() {
      const { waitLine, failLine, t } = window.SITE;
      this.note.hidden = !this.broken.size && !this.busy.size;
      if (this.broken.size) this.note.replaceChildren(failLine(t('loadFail'), () => { const lost = [...this.broken]; this.broken.clear(); this.tell(); for (const l of lost) l.dress(); }));
      else if (this.busy.size) this.note.replaceChildren(waitLine());
      else this.note.textContent = '';
    }
    // two facing pages where there is room for both at the printed size
    measure() {
      this.spread = this.host.parentElement.clientWidth >= 760 && view.zoom <= 1;
      this.host.classList.toggle('spread', this.spread);
      this.host.classList.add('measured');
      this.look();
    }
    // the open book around the pages: the reader's choice, put away while the text is enlarged
    look() { this.host.classList.toggle('look', view.book && view.zoom <= 1); this.host.classList.toggle('bare', !!this.bare); }
    show(n, again = false) { return (this.showing = this.turnTo(n, again)); }
    async turnTo(n, again) {
      const have = await pagesOf(site.mushaf);
      // a build with no pages of this mushaf: the other one
      if (!have.length) { siteSet('mushaf', site.mushaf === '1405' ? '1441' : '1405'); return; }
      if (!have.includes(n)) n = have.reduce((a, b) => (Math.abs(b - n) < Math.abs(a - n) ? b : a));
      view.page = n;
      // the odd page is on the right, as in the print
      const want = this.spread ? [n % 2 ? n : n - 1, n % 2 ? n + 1 : n].map(k => (have.includes(k) ? k : 0)) : [n, 0];
      // both pages are read while the old ones stay, and they change together
      const turn = ++this.turn, first = !this.host.dataset.shown;
      const todo = [...want.keys()].filter(i => again || this.leaves[i].n !== want[i] || !this.leaves[i].page || this.leaves[i].m !== site.mushaf);
      const ready = await Promise.all(todo.map(i => this.leaves[i].prepare(want[i], first ? (want[i] > 2 ? 3000 : 1500) : 0)));
      // a change made while a page was on its way was worn by the old pages only: ask again
      for (let old; turn === this.turn && (old = todo.map((i, k) => [this.leaves[i], ready[k]]).filter(([, x]) => x.got && x.at !== this.changes)).length;) {
        await Promise.all(old.map(async ([l, x]) => { x.at = this.changes; x.got = await l.assets(x.m, x.n); }));
      }
      if (turn !== this.turn) { for (const x of ready) x.page?.free(); return this.showing; }
      // another mushaf fades in over the one it replaces
      const faded = !first && todo.some(i => this.leaves[i].page && this.leaves[i].m !== site.mushaf) ? todo.map(i => this.leaves[i]).filter(l => l.page).map(l => window.MOTION.fade(l.el, l.canvas)) : [];
      todo.forEach((i, k) => this.leaves[i].adopt(ready[k]));
      for (const f of faded) f?.();
      for (const l of this.leaves) l.edges3d();
      this.host.dataset.shown = '1';
      // the files of the pages on both sides are read in idle time, so a turn does not wait for them
      (window.requestIdleCallback || setTimeout)(() => {
        const near = this.spread ? [want[0] - 2, want[0] - 1, want[0] + 2, want[0] + 3] : [n - 1, n + 1];
        for (const k of near) if (have.includes(k)) for (const x of ['.qvp', '.qvl']) file(base(site.mushaf) + pad(k) + x).catch(() => {});
      });
      this.leaves[0].el.classList.toggle('lone', this.spread && !want[1]);
      // the word panel is never empty: the site's example, فَهَزَمُوهُم (2:251:1, seven letters, on page
      // 41 in both mushafs); on another page a word of a middle line, four letters or more
      const at = this.leaves.find(l => l.n === n) || this.leaves[0];
      if (at.page && (!this.picked || !this.picked.leaf.page || this.picked.page !== this.picked.leaf.n || this.picked.m !== site.mushaf)) {
        const w = at.page.words.find(x => x.surah === 2 && x.ayah === 251 && x.word === 1) || at.page.words.find(x => x.line >= 5 && at.page.letters(x.index).length >= 4) || at.words()[0];
        if (w) this.pick(at, w.index, true);
      }
      changed(['page']);
    }
    // a page let go too soon goes back
    settle() { this.strip.settle(); for (const l of this.leaves) window.MOTION.settle(l); }
    async turnBy(k) {
      // a second turn lands the first
      if (this.strip.moving) { for (const e of this.strip.all()) for (const a of e.getAnimations()) a.finish(); await this.strip.moving; }
      const have = await pagesOf(site.mushaf), step = this.spread ? 2 : 1;
      const from = this.spread ? (view.page % 2 ? view.page : view.page - 1) : view.page;
      const next = k > 0 ? have.find(x => x >= from + step * k) : [...have].reverse().find(x => x < from);
      if (!next) { this.settle(); return; }
      if (this.strip.ready(k) && next === view.page + k) return this.strip.turn(k, next);
      this.strip.rest();
      const go = window.MOTION.turn(this.leaves, k > 0 ? 1 : -1);
      await this.show(next);
      go();
    }
    setFocus(on) {
      if (!!this.focus === on) return;
      this.focus = on;
      // the old drawing fades over the new one: the engine's own transition would be cut
      // short each time the word panel is drawn
      for (const l of this.leaves) if (l.page) { const faded = window.MOTION.fade(l.el, l.canvas); l.dim(); l.draw(); faded(); }
    }
    pick(leaf, word, quiet = false) {
      for (const l of this.leaves) if (l !== leaf && l.page) l.choose(-1);
      leaf.choose(word);
      if (word >= 0) this.picked = { leaf, word, page: leaf.n, m: leaf.m };
      for (const f of this.pickers) f(leaf, word, quiet);
    }
    key(leaf, e) {
      if (!leaf.page) return;
      if (e.key === 'PageDown' || e.key === 'PageUp') { e.preventDefault(); this.turnBy(e.key === 'PageDown' ? 1 : -1); return; }
      if (leaf.still) return;
      if (e.key === 'Enter' && view.hide && leaf.word >= 0) { leaf.open.add(leaf.word); leaf.page.unmaskWord(leaf.word); leaf.draw(); this.did('hide'); return; }
      if (!['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Escape'].includes(e.key)) return;
      e.preventDefault();
      if (e.key === 'Escape') { this.pick(leaf, -1); return; }
      const list = leaf.words();
      let i = list.findIndex(w => w.index === leaf.word);
      if (i < 0) i = 0;
      else if (e.key === 'ArrowLeft') i = Math.min(list.length - 1, i + 1);
      else if (e.key === 'ArrowRight') i = Math.max(0, i - 1);
      else {
        const cur = list[i], row = list.filter(w => w.line === cur.line + (e.key === 'ArrowDown' ? 1 : -1));
        const near = row.sort((a, b) => Math.abs(a.x0 + a.x1 - cur.x0 - cur.x1) - Math.abs(b.x0 + b.x1 - cur.x0 - cur.x1))[0];
        if (near) i = list.indexOf(near);
      }
      this.pick(leaf, list[i].index);
      leaf.el.scrollIntoView({ block: 'nearest' });
    }
    ready(leaf) {
      if (this.picked && this.picked.leaf === leaf && this.picked.page === leaf.n && this.picked.m === leaf.m) { leaf.hl = 0; leaf.page.clearHighlights(); leaf.choose(this.picked.word); }
      for (const f of this.readyFns) f(leaf);
    }
    did(step) { for (const f of this.didFns) f(step); }
    async redress(change = null) {
      this.changes++;
      this.measure();
      const was = this.leaves.map(l => ({ l, p: l.page, turn: l.turn, asked: ++l.asked })).filter(x => x.p);
      const got = await Promise.all(was.map(x => x.l.assets(x.l.m, x.l.n)));
      was.forEach(({ l, p, turn, asked }, i) => { if (l.page === p && l.turn === turn && l.asked === asked) l.wear(got[i], change); });
    }
  }

  let book = null;
  // what mushaf m needs for the pages that stand open, read ahead of the choice
  const warmed = new Set();
  function warm(m) {
    if (!book || warmed.has(m)) return;
    warmed.add(m);
    const spec = dressSpec(book.spread, m), lost = () => warmed.delete(m);
    for (const l of book.leaves) if (l.n) for (const ext of ['.qvp', '.qvl']) file(base(m) + pad(l.n) + ext).catch(lost);
    if (spec) ornaments(m, spec).catch(lost);
    if (view.tajweed) scheme(m, view.tajweed).catch(lost);
  }

  async function set(patch) {
    if ((patch.zmode ?? view.zmode) === 'steps' && (patch.zoom !== undefined || patch.zmode)) patch = { ...patch, zoom: snap(patch.zoom ?? view.zoom) };
    const keys = Object.keys(patch).filter(k => JSON.stringify(view[k]) !== JSON.stringify(patch[k]));
    if (!keys.length) return;
    Object.assign(view, patch);
    changed(keys);
    if (!book) return;
    book.look();
    // across the border of the printed size the frame leaves or comes while the words move
    if ((keys.includes('zoom') || keys.includes('zframe')) && bareAt(book.bare) !== book.bare) {
      const moving = window.MOTION.places(book.leaves), still = window.MOTION.still;
      book.bare = !book.bare; book.look();
      const leaving = book.bare && !still ? book.leaves.map(l => l.shell()) : [];
      const was = book.spread; book.measure();
      if (was !== book.spread) await book.show(view.page, true);
      else await book.redress(['zoom']);
      if (still) return;
      window.MOTION.slide(moving, book.leaves);
      book.leaves.forEach((l, i) => window.MOTION.veil(l.el, book.bare ? leaving[i] : l.shell(), book.bare));
      return;
    }
    if (keys.length === 1 && keys[0] === 'book') { for (const l of book.leaves) l.fit(true); return; }
    if (keys.every(k => window.ZOOM.KEYS.includes(k) && k !== 'markScale')) {
      const moving = window.ZOOM.dragging ? null : window.MOTION.places(book.leaves);
      const was = book.spread; book.measure();
      if (was !== book.spread) await book.show(view.page, true); else for (const l of book.leaves) l.fit(true);
      if (moving) window.MOTION.slide(moving, book.leaves);
      return;
    }
    if (keys.includes('hide')) for (const l of book.leaves) l.open.clear();
    // a new size moves the words to new lines: they slide there
    const before = keys.includes('zoom') ? window.MOTION.places(book.leaves) : null;
    let shown = false;
    if (keys.includes('zoom')) { const was = book.spread; book.measure(); if (was !== book.spread) { await book.show(view.page, true); shown = true; } }
    if (!shown) await book.redress(keys);
    if (before) window.MOTION.slide(before, book.leaves);
  }

  window.MUSHAF = {
    share(on) {
      if (shared === on) return;
      shared = on;
      if (on) { address(); return; }
      const u = new URL(location.href);
      for (const p of [...Object.values(PARAMS), 'page']) u.searchParams.delete(p);
      history.replaceState(null, '', u);
    },
    view, set, zooms, PLAIN, PARAMS, SCHEMES, KINDS, CATEGORIES, wordOf, id, worn, warm, dressSpec, wearable, ornaments, ready, ornamentFiles, have: () => have, KIND_FILES: KIND, atlas, scheme, paperOf, inkOf, contrast, readable, ruling,
    on: f => listeners.push(f),
    reset: () => set(structuredClone(PLAIN)),
    start: host => (book = new Book(host)),
    get book() { return book; },
  };
})();
