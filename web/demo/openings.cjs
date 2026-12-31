// The text of pages 1 and 2 where their decorated frame will put it, as one small drawing each:
// the first view shows it when the frame's file is slow, and the frame then comes in around it
// without moving a word. The places are the engine's own, found when the site is built.
//   node web/demo/openings.cjs <pages dir> <ornament release dir> <mushaf> <out directory>
'use strict';
const { readFileSync, writeFileSync, mkdirSync } = require('node:fs');
const { join } = require('node:path');
const { QvpEngine } = require('../index.cjs');

const [pages, release, mushaf, out] = process.argv.slice(2);
// the page's padding in the site, and the width the frame is laid out at
const PAD = 4, WIDE = 900;
// the kinds of path that are text: letters, marks, ayah numbers and the ink of a heading (the basmalah)
const TEXT = new Set([0, 1, 2, 4]);
// the outline of path i, from the page's own table of drawing commands
function outline(p, i) {
  const t = p.table, count = [2, 2, 4, 6, 0];
  let k = t[i * 8 + 2], d = '';
  for (let o = t[i * 8]; o < t[i * 8] + t[i * 8 + 1]; o++) {
    const op = p.ops[o];
    d += 'MLQCZ'[op] + Array.from(p.pts.subarray(k, k + count[op]), v => +v.toFixed(2)).join(' ');
    k += count[op];
  }
  return d;
}
(async () => {
  const engine = await QvpEngine.init(readFileSync(join(__dirname, '..', 'qvp_ffi.wasm')));
  const set = engine.loadOrnaments(readFileSync(join(release, mushaf, 'all.qvo')));
  set.add(readFileSync(join(release, mushaf, 'opening-frames.qvo')));
  // what the site's first view wears: see dressSpec in js/mushaf.js
  const labels = mushaf.endsWith('1441') ? { labels: ['surah_name', 'juz', 'page_number', 'margin_mark'], marginFrame: mushaf } : {};
  mkdirSync(out, { recursive: true });
  for (const n of [1, 2]) {
    const p = engine.loadPage(readFileSync(join(pages, `00${n}.qvp`)));
    for (const spread of [0, 1]) {
      if (!p.dress(set, { pageFrame: mushaf, surahHeader: mushaf, ayahMark: mushaf, ...labels, atBinding: !!spread })) throw new Error(`${mushaf} ${n}: the engine does not dress it`);
      const lay = height => p.layout({ viewportW: WIDE + 2 * PAD, viewportH: height, padTop: PAD, padBottom: PAD, padLeft: PAD, padRight: PAD, surahHeaderFrames: true });
      let L = lay(9000);
      // the frame's box has the same shape at every size: lay it out again in a window of that shape
      const shape = (L.contentW * L.fitScale - 2 * PAD) / (L.contentH * L.fitScale - 2 * PAD), high = Math.round(WIDE / shape);
      lay(high + 2 * PAD); L = p.currentLayout;
      // a frame moves and sizes each printed line for itself: a point p of line i is drawn at
      // (kx·p.x + dx, ky·p.y + dy) in page units, as the engine's renderer draws it
      if (L.pathGroup || L.reflowed) throw new Error(`${mushaf} ${n}: the lines are not placed as lines`);
      // the text of the lines, the basmalah with them; the surah's title is the frame's to write
      const headers = new Set(p.surahHeaders().map(h => h.line)), k = L.fitScale * L.scale, lines = new Map();
      let shape_ = '';
      for (let i = 0; i < p.nPaths; i++) {
        shape_ += outline(p, i);
        // the hole of a letter comes as a path of its own, filled with the one before it
        if (i + 1 < p.nPaths && p.pathContinues(i + 1)) continue;
        const line = p.pathLine(i);
        if (TEXT.has(p.pathKind(i)) && !headers.has(line) && !L.omitted?.has(i))
          lines.set(line, (lines.get(line) || '') + `<path d="${shape_}"${p.pathEvenOdd(i) ? ' fill-rule="evenodd"' : ''}/>`);
        shape_ = '';
      }
      let body = '';
      for (const [line, paths] of lines) {
        const [dx, dy, kx, ky] = L.groups.slice(line * 4, line * 4 + 4);
        const x = L.fitX + L.fitScale * (L.offsetX + L.scale * dx) - PAD, y = L.fitY + L.fitScale * (L.offsetY + L.scale * dy) - PAD;
        body += `<g transform="matrix(${(k * kx).toFixed(5)} 0 0 ${(k * ky).toFixed(5)} ${x.toFixed(2)} ${y.toFixed(2)})">${paths}</g>`;
      }
      writeFileSync(join(out, `${mushaf}-${n}-${spread}.svg`), `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${WIDE} ${high}" width="${WIDE}" height="${high}">${body}</svg>`);
    }
    p.free();
  }
})();
