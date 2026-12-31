// A small picture of each ornament, drawn by the engine on a real page: the whole page for a
// frame, its first surah band, and its first ayah mark. One picture in each frame of the screen.
(function () {
  'use strict';
  const { CanvasRenderer, T } = window.QVP;
  const { state, loadPage, pagesOf } = window.SITE;
  const M = window.MUSHAF;
  const PAGE = { page_frame: 3, surah_header: 604, ayah_mark: 604 }, KEY = { page_frame: 'pageFrame', surah_header: 'surahHeader', ayah_mark: 'ayahMark' };
  const done = new Map(), pages = new Map(), queue = [];
  let running = false, renderer = null;

  async function picture({ canvas, kind, style }) {
    const m = state.mushaf, id = `${m}/${kind}/${style}/${M.paperOf()}${M.inkOf()}`, ctx = canvas.getContext('2d');
    if (!done.has(id)) {
      const set = await M.ornaments(m, style ? { [KEY[kind]]: style } : null), have = await pagesOf(m);
      const n = have.includes(PAGE[kind]) ? PAGE[kind] : have[0];
      if (!pages.has(m + n)) pages.set(m + n, loadPage(m, n));
      const p = await pages.get(m + n);
      const W = 700, H = 1120;
      const big = document.createElement('canvas'); big.width = W; big.height = H;
      renderer = new CanvasRenderer(big);
      p.removeMask(); p.undress(); p.setDefaultColor(M.inkOf());
      p.layout({ viewportW: W, viewportH: H, surahHeaderFrames: true });
      if (style) p.dress(set, { [KEY[kind]]: style });
      // a picture of a frame shows the frame alone: no cut words
      if (kind === 'page_frame' && style) p.mask(T.page(), 'hide');
      const L = p.currentLayout, view = { scale: L.fitScale, offsetX: L.fitX, offsetY: L.fitY };
      renderer.draw(p, view, 1);
      // a point of the page, in the pixels of the drawing
      const at = (x, y, line) => [view.offsetX + view.scale * ((x + 0) * L.scale + L.offsetX), view.offsetY + view.scale * ((y + (L.lineDy?.[line] || 0)) * L.scale + L.offsetY)];
      let box = [0, 0, W, H];
      // the frames of the editions differ in their corners, so a corner is what is shown
      if (kind === 'page_frame' && style) { const side = L.contentW * L.fitScale * 0.2; box = [view.offsetX, view.offsetY, side, side]; }
      if (kind === 'surah_header') { const h = p.surahHeaders()[0]; if (h) { const a = at(h.x0, h.y0, h.line), b = at(h.x1, h.y1, h.line); box = [a[0], a[1], b[0] - a[0], b[1] - a[1]]; } }
      if (kind === 'ayah_mark') { const k = p.ayahMarks()[0]; if (k) { const a = at(k.cx - k.r * 1.8, k.cy - k.r * 1.8, k.line), b = at(k.cx + k.r * 1.8, k.cy + k.r * 1.8, k.line); box = [a[0], a[1], b[0] - a[0], b[1] - a[1]]; } }
      const out = document.createElement('canvas'); out.width = canvas.width; out.height = canvas.height;
      const o = out.getContext('2d'); o.fillStyle = M.paperOf(); o.fillRect(0, 0, out.width, out.height);
      const k = Math.min(out.width / box[2], out.height / box[3]);
      o.drawImage(big, ...box, (out.width - box[2] * k) / 2, (out.height - box[3] * k) / 2, box[2] * k, box[3] * k);
      done.set(id, out);
    }
    ctx.drawImage(done.get(id), 0, 0);
    canvas.dataset.drawn = '1';
  }
  async function pump() {
    if (running) return;
    running = true;
    while (queue.length) {
      const job = queue.shift();
      if (!job.canvas.isConnected) continue;
      try { await picture(job); } catch (e) { console.error(e); }
      await new Promise(requestAnimationFrame);
    }
    running = false;
  }
  // a canvas for one ornament; it is drawn when its turn comes
  window.THUMB = (kind, style) => {
    const canvas = document.createElement('canvas'), size = { page_frame: [128, 128], surah_header: [240, 44], ayah_mark: [72, 72] }[kind];
    [canvas.width, canvas.height] = size; canvas.className = 'thumb ' + kind; canvas.setAttribute('aria-hidden', 'true');
    queue.push({ canvas, kind, style }); setTimeout(pump);
    return canvas;
  };
})();
