// One print's page drawn line by line, so that its lines can be put where the lines of another
// print are. A line moves whole, with its marks, its ayah marks and its pause signs: the site
// only chooses where the engine's paths of that line are filled. No page file changes.
(function () {
  'use strict';
  const { KIND } = window.QVP;
  const PER_UNIT = 8;

  // the paths of each printed line of a page
  function rows(page) {
    const out = page.lines.map(() => []);
    for (let i = 0; i < page.nPaths; i++) out[page.pathLine(i)]?.push(i);
    return out;
  }
  function fill(c, page, paths, list) {
    for (const i of list) c.fill(paths[i], page.pathEvenOdd(i) ? 'evenodd' : 'nonzero');
  }

  // A surah name's line has no words, so its box is that of the decorations printed on it.
  function extent(page, n) {
    const l = page.lines[n];
    if (l.nWords) return l;
    const d = page.decorations.filter(x => x.line === n);
    return { x0: Math.min(...d.map(x => x.x0)), x1: Math.max(...d.map(x => x.x1)), y0: Math.min(...d.map(x => x.y0)), y1: Math.max(...d.map(x => x.y1)) };
  }
  // How much ink the letters' bodies of a line put on each row of pixels: the strokes that join
  // the letters make its baseline the fullest. `unit` is rows for each page unit, so the
  // profiles of two prints at their two sizes can be laid over each other.
  // A surah name and a basmalah are not made of words: all their ink is taken.
  function profile(page, n, list, unit) {
    const line = extent(page, n), body = page.lines[n].isHeader ? list : list.filter(i => page.pathKind(i) === KIND.BODY);
    const top = line.y0 - 4, h = Math.ceil((line.y1 - top + 4) * unit), w = Math.ceil((line.x1 - line.x0) * 2);
    const canvas = document.createElement('canvas'), c = canvas.getContext('2d', { willReadFrequently: true });
    canvas.width = w; canvas.height = h;
    c.setTransform(2, 0, 0, unit, -line.x0 * 2, -top * unit);
    fill(c, page, page.buildPaths(), body);
    const data = c.getImageData(0, 0, w, h).data, ink = new Float64Array(h);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) ink[y] += data[(y * w + x) * 4 + 3] / 255 / (line.x1 - line.x0);
    return { ink, top, unit };
  }
  const peak = a => { let best = 0; for (let y = 1; y < a.length; y++) if (a[y] > a[best]) best = y; return best; };
  // the lag at which `q` lies best on `p`: the sum of their products is largest there
  function lag(p, q) {
    const near = peak(p) - peak(q), span = Math.round(p.length / 5), sum = l => { let s = 0; for (let y = 0; y < p.length; y++) s += p[y] * (q[y - l] || 0); return s; };
    let best = near, most = -1;
    for (let l = near - span; l <= near + span; l++) { const v = sum(l); if (v > most) { most = v; best = l; } }
    const a = sum(best - 1), b = sum(best + 1), d = a - 2 * most + b;
    return best + (d ? (a - b) / (2 * d) : 0);
  }

  // where the text column is: the edges that most lines reach
  function column(page) {
    const middle = list => list.sort((a, b) => a - b)[list.length >> 1];
    const lines = page.lines.filter(l => !l.isHeader && l.nWords);
    return { x0: middle(lines.map(l => l.x0)), x1: middle(lines.map(l => l.x1)) };
  }

  // Where each printed line of a laid out page is drawn: [scale, x, y] in CSS px, as the
  // engine's renderer places it.
  function places(page, view) {
    const renderer = new window.QVP.CanvasRenderer(document.createElement('canvas'));
    return page.lines.map((_, n) => renderer.lineTransform(page, view, n, 1));
  }
  // Draw `page` so that its column covers the column of `to` on the screen and the baseline of
  // each of its lines is on the baseline of the same line of `to`, which is laid out.
  function facing(page, to, view) {
    const a = column(page), b = column(to), shown = places(to, view), [s, left] = shown[page.lines.findIndex(l => !l.isHeader && l.nWords)];
    const k = (b.x1 - b.x0) / (a.x1 - a.x0), scale = s * k, mine = rows(page), theirs = rows(to);
    const y = page.lines.map((_, n) => {
      const q = profile(page, n, mine[n], PER_UNIT * k), p = profile(to, n, theirs[n], PER_UNIT);
      // the baseline of the other print's line, and the row of this line that lies on it
      const row = peak(p.ink), at = q.top + (row - lag(p.ink, q.ink)) / q.unit;
      return shown[n][2] + shown[n][0] * (p.top + row / p.unit) - scale * at;
    });
    return { scale, x: left + s * b.x0 - scale * a.x0, y };
  }
  function draw(c, page, place, ink, dpr) {
    const paths = page.buildPaths();
    c.setTransform(1, 0, 0, 1, 0, 0); c.clearRect(0, 0, c.canvas.width, c.canvas.height);
    c.fillStyle = ink;
    rows(page).forEach((list, n) => {
      c.setTransform(place.scale * dpr, 0, 0, place.scale * dpr, place.x * dpr, place.y[n] * dpr);
      fill(c, page, paths, list);
    });
  }
  // the pages of two prints can be faced when they have the same lines of the same kinds
  const comparable = (a, b) => a.lines.length === b.lines.length && a.lines.every((l, i) => !!l.isHeader === !!b.lines[i].isHeader);

  window.ALIGN = { rows, fill, profile, lag, column, places, facing, draw, comparable };
})();
