// 2. One continuous zoom from the whole page down to the dot of a letter. The engine draws
// the page's paths again at every step, with a view of its own; nothing is scaled as an image.
(function () {
  'use strict';
  const { CanvasRenderer } = window.QVP;
  const { state, on, t, el, loadPage, pagesOf, theme, reduced } = window.SITE;
  const $ = id => document.getElementById(id);

  window.SCENES.depth = () => {
    const lens = $('lens'), canvas = lens.appendChild(document.createElement('canvas')), renderer = new CanvasRenderer(canvas);
    const range = $('zoomRange');
    let page = null, dot = null, fit = null, max = 1, z = 0, raf = 0, anim = 0, turn = 0;
    // the frame time decides how many device pixels a moving frame has
    let dpr = 2, slow = 0, last = 0, settle = 0;
    const full = () => Math.min(Math.max(1, devicePixelRatio || 1), 3);

    // The box of one dot of a word. The letter layer names the path of each dot, and the
    // engine's exact hit test says which points are on it.
    function dotOf(p, word) {
      for (let i = 0; i < p.letters(word).length; i++) {
        const m = p.letterMembers(word, i).find(x => x.markName === 'dot' && !x.isCut);
        if (!m) continue;
        const b = p.letter(word, i).box, pts = [];
        for (let y = b.y0 - 6; y <= b.y1 + 6; y += 0.3) for (let x = b.x0 - 3; x <= b.x1 + 3; x += 0.3) {
          const h = p.hitTestExact(x, y);
          if (h && h.path === m.path) pts.push([x, y]);
        }
        if (!pts.length) continue;
        const xs = pts.map(q => q[0]), ys = pts.map(q => q[1]);
        return { x: (Math.min(...xs) + Math.max(...xs)) / 2, y: (Math.min(...ys) + Math.max(...ys)) / 2, line: p.pathLine(m.path), size: Math.max(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys), 0.6) };
      }
      return null;
    }
    // the view at a depth of 0 (the page fits) to 1 (the dot fills a third of the window):
    // the dot stays on a straight way from its place on the page to the middle
    function viewAt(k) {
      const W = lens.clientWidth, H = lens.clientHeight, s = fit.scale * Math.pow(max, k);
      // the dot is in page units: the layout puts the page where it is in the window
      const L = page.currentLayout, dx = dot.x * L.scale + L.offsetX, dy = (dot.y + (L.lineDy && dot.line >= 0 ? L.lineDy[dot.line] || 0 : 0)) * L.scale + L.offsetY;
      const sx = fit.offsetX + dx * fit.scale, sy = fit.offsetY + dy * fit.scale;
      const q = max > 1 ? (s / fit.scale - 1) / (max - 1) : 0, a = 1 - Math.pow(1 - q, 8);
      const px = sx + (W / 2 - sx) * a, py = sy + (H / 2 - sy) * a;
      return { scale: s, offsetX: px - dx * s, offsetY: py - dy * s };
    }
    function draw() {
      if (!raf && page && fit) raf = requestAnimationFrame(now => {
        raf = 0;
        if (last && now - last < 120) slow = slow * 0.8 + (now - last) * 0.2; else slow = 16;
        last = now;
        if (slow > 22 && dpr > 1) { dpr = Math.max(1, dpr - 0.5); slow = 16; size(); }
        page.tick(now);
        renderer.draw(page, viewAt(z), dpr);
        lens.dataset.ready = '1';
        clearTimeout(settle);
        // a still frame gets the full sharpness back
        settle = setTimeout(() => { if (dpr < full()) { dpr = full(); size(); renderer.draw(page, viewAt(z), dpr); } }, 180);
      });
    }
    function size() { canvas.width = Math.round(lens.clientWidth * dpr); canvas.height = Math.round(lens.clientHeight * dpr); renderer.baseKey = ''; }
    function set(k) {
      z = Math.min(1, Math.max(0, k)); range.value = Math.round(z * 1000);
      const f = Math.pow(max, z);
      $('factor').textContent = '×' + (f < 10 ? f.toFixed(1) : Math.round(f));
      range.setAttribute('aria-valuetext', $('factor').textContent);
      draw();
    }
    function layout() {
      if (!page || !lens.clientWidth) return;
      const L = page.layout({ viewportW: lens.clientWidth, viewportH: lens.clientHeight, padTop: 10, padBottom: 10, padLeft: 10, padRight: 10, surahHeaderFrames: true });
      fit = { scale: L.fitScale, offsetX: L.fitX, offsetY: L.fitY };
      max = Math.max(8, Math.min(lens.clientWidth, lens.clientHeight) / 3 / (dot.size * L.scale * fit.scale));
      dpr = full(); size(); set(z);
    }
    async function load() {
      const mine = ++turn, have = await pagesOf(state.mushaf), n = have.includes(42) ? 42 : have[0];
      const p = await loadPage(state.mushaf, n, { words: true, letters: true });
      if (mine !== turn) { p.free(); return; }
      if (page) page.free();
      page = p;
      for (const w of p.words) if (w.line >= 6 && (dot = dotOf(p, w.index))) break;
      // a build with no letter layer: the zoom goes to the middle of the page
      dot = dot || { x: p.width / 2, y: p.height / 2, line: -1, size: 1.5 };
      $('fileSize').textContent = (p.fileBytes / 1024).toFixed(0) + ' KB';
      layout();
    }
    // the way down, started by the reader; with reduced motion it is one step
    function run(to) {
      cancelAnimationFrame(anim);
      if (reduced) { set(to); return; }
      const from = z, t0 = performance.now(), ms = 5000 * Math.abs(to - from) + 200;
      const step = now => { const k = Math.min(1, (now - t0) / ms), e = k < 0.5 ? 2 * k * k : 1 - Math.pow(-2 * k + 2, 2) / 2; set(from + (to - from) * e); if (k < 1) anim = requestAnimationFrame(step); };
      anim = requestAnimationFrame(step);
    }
    const stop = () => cancelAnimationFrame(anim);
    range.oninput = () => { stop(); set(range.value / 1000); };
    $('zoomRun').onclick = () => run(1);
    $('zoomBack').onclick = () => run(0);
    const by = f => { stop(); set(z + Math.log(f) / Math.log(max)); };
    lens.addEventListener('wheel', e => { if (!(e.ctrlKey || e.metaKey)) return; e.preventDefault(); by(Math.exp(-e.deltaY * 0.01)); }, { passive: false });
    lens.addEventListener('keydown', e => { if (e.key === '+' || e.key === '=') by(1.4); else if (e.key === '-') by(1 / 1.4); else return; e.preventDefault(); });
    const pts = new Map(); let gap = 0, down = null;
    const spread = () => { const [a, b] = [...pts.values()]; return Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY); };
    lens.addEventListener('pointerdown', e => { pts.set(e.pointerId, e); down = pts.size === 1 ? [e.clientX, e.clientY] : null; if (pts.size === 2) gap = spread(); });
    lens.addEventListener('pointermove', e => { if (!pts.has(e.pointerId)) return; pts.set(e.pointerId, e); if (pts.size === 2) { const d = spread(); if (gap) by(d / gap); gap = d; } });
    const up = e => {
      pts.delete(e.pointerId); gap = 0;
      if (e.type !== 'pointerup' || !down || !page || Math.hypot(e.clientX - down[0], e.clientY - down[1]) > 8) return;
      const r = canvas.getBoundingClientRect(), q = page.viewToLayout(viewAt(z), e.clientX - r.left, e.clientY - r.top);
      const hit = page.hitTestView(q.x, q.y, { maxDistance: 6 }), d = hit && hit.word >= 0 && dotOf(page, hit.word);
      if (d) { stop(); dot = d; z = 0; layout(); run(1); }
    };
    lens.addEventListener('pointerup', up); lens.addEventListener('pointercancel', up);
    new ResizeObserver(layout).observe(lens);
    on('mushaf', () => { stop(); z = 0; load(); });
    on('theme', () => { if (page) { page.setDefaultColor(theme().ink); renderer.baseKey = ''; draw(); } });
    window.CODE.panel($('depthCode'), { main: 'draw', more: [['load', 'loadCode']] });
    load().catch(e => { console.error(e); lens.append(el('p', 'mpage-error', t('failed', 42))); });
    return { set, get factor() { return Math.pow(max, z); }, get dot() { return dot; } };
  };
})();
