// From the page to the pen: the engine draws the page from its file at every step, from the
// whole page to the line, the ayah, the word, its letters in colours, the edge of a letter with
// its points, and the inked word again. The points are read from the SVG the engine exports.
(function () {
  'use strict';
  const { CanvasRenderer, Sel } = window.QVP;
  const { state, t, el, loadPage } = window.SITE;
  const M = window.MUSHAF;
  const LETTERS = ['#c62828', '#1a63b8', '#137a4b', '#a5610a', '#7b3fa0'];
  const STAGES = 7;                              // the last stage is number 6
  const clamp = v => (v < 0 ? 0 : v > 1 ? 1 : v), smooth = v => { v = clamp(v); return v * v * (3 - 2 * v); };

  // the points of a path as the SVG writes it: on the curve, off it, and the handles between
  function points(d, out) {
    let x = 0, y = 0;
    for (const [, cmd, rest] of d.matchAll(/([MLQCZ])([^MLQCZ]*)/g)) {
      const n = (rest.match(/-?\d*\.?\d+/g) || []).map(Number);
      const size = { M: 2, L: 2, Q: 4, C: 6, Z: 0 }[cmd];
      for (let i = 0; size && i + size <= n.length; i += size) {
        const a = n.slice(i, i + size), ex = a[size - 2], ey = a[size - 1];
        if (cmd === 'C') out.handles.push([x, y, a[0], a[1]], [ex, ey, a[2], a[3]]);
        if (cmd === 'Q') out.handles.push([x, y, a[0], a[1]], [ex, ey, a[0], a[1]]);
        for (let j = 0; j < size - 2; j += 2) out.off.push([a[j], a[j + 1]]);
        out.on.push([ex, ey]); x = ex; y = ey;
      }
    }
  }

  class Pen {
    constructor(host) {
      this.host = host; this.key = ''; this.s = 0; this.turn = 0;
      this.lens = host.appendChild(el('div', 'lens')); this.lens.setAttribute('role', 'img');
      this.canvas = this.lens.appendChild(document.createElement('canvas'));
      this.renderer = new CanvasRenderer(this.canvas);
      this.legend = this.lens.appendChild(el('p', 'key')); this.legend.hidden = true;
      this.keys = ['onCurve', 'handle'].map(k => { const s = this.legend.appendChild(el('span', k)); s.append(el('i'), el('span')); return [k, s.lastChild]; });
      const bar = host.appendChild(el('div', 'meters'));
      this.labels = [el('span'), el('span')];
      this.factor = el('b', '', '×1'); this.size = el('b', '', '—');
      this.range = el('input'); this.range.type = 'range'; this.range.min = 0; this.range.max = 1000; this.range.value = 0; this.range.id = 'penRange';
      const a = el('span'), b = el('span'); a.append(this.labels[0], ' ', this.factor); b.append(this.labels[1], ' ', this.size);
      bar.append(a, b, this.range);
      new ResizeObserver(() => this.fit()).observe(this.lens);
    }
    words() {
      for (const [k, e] of this.keys) e.textContent = t(k);
      this.labels[0].textContent = t('factor'); this.labels[1].textContent = t('fileSize');
      this.range.setAttribute('aria-label', t('zoomLevel')); this.lens.setAttribute('aria-label', t('lensAria'));
    }
    // the word the reader chose on the page
    async show() {
      this.words();
      const k = M.book.picked;
      if (!k || !k.leaf.page) return;
      const m = state.mushaf, n = k.leaf.n, word = k.word;
      const key = `${m}/${n}/${word}/${M.paperOf()}${M.inkOf()}/${JSON.stringify(M.dressSpec(false))}`;
      if (key === this.key) { this.fit(); return; }
      const turn = ++this.turn;
      const p = await loadPage(m, n, { letters: true });
      const spec = M.dressSpec(false), set = spec && await M.ornaments(m, spec);
      if (turn !== this.turn) { p.free(); return; }
      this.page?.free();
      this.views = null;
      this.page = p; this.key = key; this.word = word; this.spec = spec; this.set = set;
      this.size.textContent = `${Math.round(p.fileBytes / 1024)} KB`;
      this.fit();
    }
    fit() {
      const p = this.page, W = this.lens.clientWidth, H = this.lens.clientHeight;
      if (!p || !W || !H) return;
      this.dpr = Math.min(devicePixelRatio || 1, 2);
      this.canvas.width = Math.round(W * this.dpr); this.canvas.height = Math.round(H * this.dpr);
      p.undress(); p.setDefaultColor(M.inkOf());
      p.layout({ viewportW: W, viewportH: H, padTop: 6, padBottom: 6, padLeft: 6, padRight: 6, surahHeaderFrames: true });
      if (this.spec) p.dress(this.set, M.wearable(this.set, this.spec));
      this.lens.style.background = M.paperOf();
      this.read();
      this.draw(this.s);
    }
    // the boxes of the seven stages, in the layout's px, and the outlines of the word
    read() {
      const p = this.page, L = p.currentLayout, w = p.words[this.word];
      const at = (x, y, line) => [x * L.scale + L.offsetX, (y + (L.lineDy?.[line] || 0)) * L.scale + L.offsetY];
      const box = (list, px, py) => {
        const b = list.map(v => [...at(v.x0, v.y0, v.line), ...at(v.x1, v.y1, v.line)]);
        const x0 = Math.min(...b.map(v => v[0])) - px * L.scale, y0 = Math.min(...b.map(v => v[1])) - py * L.scale;
        return [x0, y0, Math.max(...b.map(v => v[2])) + px * L.scale - x0, Math.max(...b.map(v => v[3])) + py * L.scale - y0];
      };
      const line = p.words.filter(v => v.line === w.line), ayah = p.words.filter(v => v.surah === w.surah && v.ayah === w.ayah);
      this.sets = [null, new Set(line.map(v => v.index)), new Set(ayah.map(v => v.index)), new Set([w.index]), new Set([w.index]), new Set([w.index]), new Set([w.index])];
      // the edge: the largest letter of the word, whole, with a little room around it
      const letters = p.letters(this.word);
      const boxes = letters.map((_, i) => p.letter(this.word, i).box), size = b => (b.x1 - b.x0) * (b.y1 - b.y0);
      this.big = boxes.reduce((best, b, i) => (size(b) > size(boxes[best]) ? i : best), 0);
      const first = boxes[this.big] || w, room = Math.max(first.x1 - first.x0, first.y1 - first.y0) * .08;
      const edge = { x0: first.x0 - room, y0: first.y0 - room, x1: first.x1 + room, y1: first.y1 + room, line: w.line };
      const whole = { x: 0, y: 0 };
      this.views = [[whole.x, whole.y, L.contentW, L.contentH], box(line, 4, 8), box(ayah, 4, 6), box([w], 5, 5), box([w], 3, 3), box([{ ...edge, y1: edge.y1 + (edge.y1 - edge.y0) * .18 }], 0, 0), box([w], 9, 9)];
      const key = `${w.surah}:${w.ayah}:${w.word}`, drawn = () => p.cropSvg(key, { pad: 0, keepAyahMarks: false }) || '';
      this.shape = { paths: [], on: [], off: [], handles: [] };
      for (const [, d] of drawn().matchAll(/ d="([^"]+)"/g)) { this.shape.paths.push(new Path2D(d)); points(d, this.shape); }
      // the letter's own shapes, its piece of a joined body among them: a letter given a colour
      // of its own is exported as its own paths
      const handle = p.style(Sel.letter(this.word, this.big, 'all'), '#010203', { layer: window.QVP.LAYER.TOP });
      const own = new Path2D();
      for (const [, attrs] of drawn().matchAll(/<path([^>]*)>/g)) if (attrs.includes('fill="#010203"')) own.addPath(new Path2D(/ d="([^"]+)"/.exec(attrs)[1]));
      p.removeStyle(handle);
      this.own = own;
      // only the points on the letter's own edge: on a joined body they end where it is cut
      const probe = document.createElement('canvas').getContext('2d'); probe.lineWidth = .12;
      const mine = (x, y) => probe.isPointInStroke(own, x, y);
      this.shape.on = this.shape.on.filter(([x, y]) => mine(x, y));
      this.shape.handles = this.shape.handles.filter(([x, y]) => mine(x, y));
      this.shape.off = this.shape.handles.map(h => [h[2], h[3]]);
      this.paths = p.buildPaths();
      this.letters = letters.map((_, i) => p.letterMembers(this.word, i).map(v => v.path));
    }
    // while the view is moving it is drawn with fewer pixels on a dense screen, and drawn
    // again with all of them where it stops
    draw(s, moving = false) {
      this.s = s;
      const p = this.page; if (!p || !this.views || !p.currentLayout || this.host.hidden) return;
      const L = p.currentLayout, W = this.lens.clientWidth, H = this.lens.clientHeight, dpr = moving ? Math.min(1.25, this.dpr) : this.dpr;
      if (this.canvas.width !== Math.round(W * dpr) || this.canvas.height !== Math.round(H * dpr)) { this.canvas.width = Math.round(W * dpr); this.canvas.height = Math.round(H * dpr); }
      const i = Math.min(Math.floor(s), STAGES - 2), u = s - i, f = smooth((u - .08) / .84);
      // zoom by ratio, and move the centre in step with the zoom, so the target stays in view
      const a = this.views[i], b = this.views[i + 1];
      const w = a[2] * Math.pow(b[2] / a[2], u), h = a[3] * Math.pow(b[3] / a[3], u);
      const m = Math.abs(a[2] - b[2]) < .01 ? u : (a[2] - w) / (a[2] - b[2]);
      const cx = a[0] + a[2] / 2 + (b[0] + b[2] / 2 - a[0] - a[2] / 2) * m, cy = a[1] + a[3] / 2 + (b[1] + b[3] / 2 - a[1] - a[3] / 2) * m;
      const k = Math.min(W / w, H / h), view = { scale: k, offsetX: W / 2 - cx * k, offsetY: H / 2 - cy * k };
      this.view = view;
      const mix = l => l[i] + (l[i + 1] - l[i]) * f;
      const dim = mix([0, .86, .9, 1, 1, 1, 1]);
      const ctx = this.canvas.getContext('2d');
      // nothing of the page shows through full paper, so it is not drawn then
      if (dim < .995) { this.renderer.baseKey = ''; this.renderer.draw(p, view, dpr); }
      else { ctx.setTransform(1, 0, 0, 1, 0, 0); ctx.clearRect(0, 0, this.canvas.width, this.canvas.height); }
      this.factor.textContent = `×${(k / Math.min(W / L.contentW, H / L.contentH)).toFixed(k < 10 ? 1 : 0)}`;
      if (dim < .004) { this.legend.hidden = true; return; }
      // the rest of the page steps back behind the paper, and what is looked at is inked again
      ctx.save();
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.globalAlpha = dim; ctx.fillStyle = M.paperOf(); ctx.fillRect(0, 0, this.canvas.width, this.canvas.height);
      const unit = dpr * k * L.scale, ox = dpr * (view.offsetX + k * L.offsetX), oy = dpr * (view.offsetY + k * L.offsetY);
      const word = p.words[this.word];
      const set = line => ctx.setTransform(unit, 0, 0, unit, ox, oy + unit * (L.lineDy?.[line] || 0));
      const fill = (n, colour) => { ctx.fillStyle = colour; ctx.fill(this.paths[n], p.pathEvenOdd(n) ? 'evenodd' : 'nonzero'); };
      const ink = M.inkOf(), has = (j, n) => (this.sets[j] === null || this.sets[j].has(n) ? 1 : 0);
      const coloured = mix([0, 0, 0, 0, 1, 0, 0]), edge = mix([0, 0, 0, 0, 0, 1, 0]);
      for (const v of p.words) {
        let alpha = mix([0, 1, 2, 3, 4, 5, 6].map(j => has(j, v.index)));
        if (v.index === this.word) alpha *= 1 - edge;
        if (alpha < .004) continue;
        set(v.line); ctx.globalAlpha = alpha;
        for (let n = v.firstPath; n < v.firstPath + v.nPaths; n++) fill(n, ink);
      }
      set(word.line);
      if (coloured > .004) {
        ctx.globalAlpha = coloured;
        this.letters.forEach((paths, l) => { for (const n of paths) fill(n, LETTERS[l % LETTERS.length]); });
      }
      this.legend.hidden = edge < .5;
      if (edge > .004) {
        // the letter looked at is tinted within the word's outline
        set(word.line); ctx.globalAlpha = edge * .16;
        for (const n of this.letters[this.big] || []) fill(n, LETTERS[1]);
        ctx.setTransform(unit, 0, 0, unit, ox, oy + unit * (L.lineDy?.[word.line] || 0));
        const px = dpr / unit, { paths, on, off, handles } = this.shape;
        ctx.fillStyle = ink; ctx.strokeStyle = ink; ctx.lineWidth = 1.5 * px;
        for (const d of paths) { ctx.globalAlpha = edge * .06; ctx.fill(d); ctx.globalAlpha = edge * .25; ctx.stroke(d); }
        // the edge in full is the letter's own: the word's outline, seen through the letter
        ctx.save(); ctx.clip(this.own); ctx.globalAlpha = edge; ctx.lineWidth = 3 * px;
        for (const d of paths) ctx.stroke(d);
        ctx.restore(); ctx.globalAlpha = edge;
        ctx.strokeStyle = '#1a63b8'; ctx.lineWidth = px;
        ctx.beginPath(); for (const [x0, y0, x1, y1] of handles) { ctx.moveTo(x0, y0); ctx.lineTo(x1, y1); } ctx.stroke();
        ctx.fillStyle = '#1a63b8';
        ctx.beginPath(); for (const [x, y] of off) { ctx.moveTo(x + 3 * px, y); ctx.arc(x, y, 3 * px, 0, 6.2832); } ctx.fill();
        ctx.fillStyle = '#c62828';
        for (const [x, y] of on) ctx.fillRect(x - 3.5 * px, y - 3.5 * px, 7 * px, 7 * px);
      }
      ctx.restore();
    }
  }
  window.PEN = { Pen, STAGES, points };
})();
