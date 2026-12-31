// 3. Every page of the mushaf. Only the tiles in view have a canvas; a canvas that leaves the
// view is used again. A page is read, drawn and freed, a few in each frame.
(function () {
  'use strict';
  const { CanvasRenderer } = window.QVP;
  const { state, on, t, el, pad, base, file, engine, pagesOf, theme, loadPage } = window.SITE;
  const $ = id => document.getElementById(id);

  window.SCENES.pages = () => {
    const wall = $('wall'), space = wall.appendChild(el('div', 'wall-space'));
    let have = [], cols = 1, cw = 0, ch = 0, tw = 0, th = 0, gap = 12, focus = 0, mush = state.mushaf, running = false, raf = 0;
    const live = new Map(), pool = [], queue = [];
    const drawn = new Set(); let ms = 0, count = 0;

    function meter() {
      $('drawnCount').textContent = drawn.size;
      $('drawTime').textContent = count ? (ms / count).toFixed(1) + ' ms' : '—';
    }
    // the first page is at the right, as in the mushaf, in both languages
    const place = i => ({ x: wall.clientWidth - gap - tw - (i % cols) * (tw + gap), y: gap + Math.floor(i / cols) * (th + gap) });
    function measure() {
      const W = wall.clientWidth; if (!W) return;
      cols = Math.max(3, Math.floor((W - gap) / ((W < 600 ? 84 : 118) + gap)));
      tw = Math.floor((W - gap * (cols + 1)) / cols); cw = tw; ch = Math.round(cw * 550 / 345); th = ch + 20;
      space.style.height = gap + Math.ceil(have.length / cols) * (th + gap) + 'px';
      for (const [i] of live) drop(i);
      update();
    }
    function tile() {
      const b = el('button', 'tile'); b.type = 'button';
      const c = b.appendChild(document.createElement('canvas')), label = b.appendChild(el('span'));
      b.onclick = () => open(have[+b.dataset.i]);
      b.onfocus = () => { focus = +b.dataset.i; roving(); };
      return { b, c, label, r: new CanvasRenderer(c) };
    }
    function drop(i) { const s = live.get(i); live.delete(i); s.b.remove(); s.b.dataset.i = ''; pool.push(s); }
    function roving() { for (const [i, s] of live) s.b.tabIndex = i === focus || (!live.has(focus) && i === Math.min(...live.keys())) ? 0 : -1; }
    function update() {
      if (!tw) return;
      const top = wall.scrollTop, from = Math.max(0, Math.floor((top - gap) / (th + gap)) - 1) * cols;
      const to = Math.min(have.length, (Math.ceil((top + wall.clientHeight) / (th + gap)) + 1) * cols);
      for (const [i] of live) if (i < from || i >= to) drop(i);
      queue.length = 0;
      for (let i = from; i < to; i++) {
        let s = live.get(i);
        if (!s) {
          s = pool.pop() || tile();
          const { x, y } = place(i), n = have[i];
          s.b.dataset.i = i; s.b.style.left = x + 'px'; s.b.style.top = y + 'px';
          s.b.style.width = cw + 'px'; s.c.style.width = cw + 'px'; s.c.style.height = ch + 'px';
          s.b.setAttribute('aria-label', t('openPage', n)); s.label.textContent = n;
          const dpr = Math.min(2, devicePixelRatio || 1);
          s.c.width = Math.round(cw * dpr); s.c.height = Math.round(ch * dpr); s.dpr = dpr; s.done = false; delete s.c.dataset.drawn;
          live.set(i, s); space.append(s.b);
        }
        if (!s.done) queue.push(i);
      }
      // the tiles in the DOM follow the pages, so the Tab key and a screen reader do too
      for (const i of [...live.keys()].sort((a, b) => a - b)) if (space.children[[...live.keys()].sort((a, b) => a - b).indexOf(i)] !== live.get(i).b) space.append(live.get(i).b);
      roving(); pump();
    }
    async function pump() {
      if (running) return;
      running = true;
      const e = await engine();
      while (queue.length) {
        // read a few page files together, then draw them one after another within a frame's time
        const batch = queue.splice(0, 6).map(i => ({ i, n: have[i], mush }));
        const data = await Promise.all(batch.map(j => file(base(j.mush) + pad(j.n) + '.qvp').catch(() => null)));
        let spent = 0;
        for (let k = 0; k < batch.length; k++) {
          const j = batch[k], s = live.get(j.i);
          if (!s || s.done || j.mush !== mush || have[j.i] !== j.n || !data[k]) continue;
          const t0 = performance.now();
          const p = e.loadPage(data[k]);
          p.setDefaultColor(theme().ink);
          const L = p.layout({ viewportW: cw, viewportH: ch, padTop: 3, padBottom: 3, padLeft: 3, padRight: 3, surahHeaderFrames: true });
          s.r.baseKey = '';
          s.r.draw(p, { scale: L.fitScale, offsetX: L.fitX, offsetY: L.fitY }, s.dpr);
          p.free();
          const took = performance.now() - t0;
          ms += took; count++; spent += took; drawn.add(j.n); s.done = true; s.c.dataset.drawn = '1';
          // leave the rest of the frame to scrolling
          if (spent > 8) { meter(); await new Promise(requestAnimationFrame); spent = 0; }
        }
        meter();
        await new Promise(requestAnimationFrame);
      }
      running = false;
    }
    function show(i, andFocus = true) {
      focus = Math.min(have.length - 1, Math.max(0, i));
      const { y } = place(focus);
      if (y < wall.scrollTop || y + th > wall.scrollTop + wall.clientHeight) wall.scrollTop = y - gap;
      update();
      if (andFocus) live.get(focus)?.b.focus({ preventScroll: true });
    }
    wall.addEventListener('keydown', e => {
      const d = { ArrowLeft: 1, ArrowRight: -1, ArrowDown: cols, ArrowUp: -cols, PageDown: cols * 3, PageUp: -cols * 3, Home: -604, End: 604 }[e.key];
      if (!d) return;
      e.preventDefault(); show(focus + d);
    });
    wall.addEventListener('scroll', () => { if (!raf) raf = requestAnimationFrame(() => { raf = 0; update(); }); }, { passive: true });
    $('wallGo').addEventListener('change', e => { const i = have.indexOf(+e.target.value); if (i >= 0) show(i, false); });
    $('wallGo').addEventListener('keydown', e => { if (e.key === 'Enter') { const i = have.indexOf(+e.target.value); if (i >= 0) show(i); } });

    // ── a page opened ──
    const dialog = $('viewer'); let view = null, pages = null;
    async function open(n) {
      $('viewerTitle').textContent = t('pageNo', n);
      dialog.showModal();
      if (!view) {
        view = new window.PAGE.PageView($('viewerPage'), { page: n, onLoad: () => { $('viewerTitle').textContent = t('pageNo', view.n); } });
        pages = window.PAGE.pager($('viewerPager'), view);
      } else { await view.load(n); pages(); }
    }
    $('viewerClose').onclick = () => dialog.close();
    dialog.addEventListener('close', () => live.get(focus)?.b.focus({ preventScroll: true }));

    async function start() {
      mush = state.mushaf;
      have = await pagesOf(mush);
      $('wallNote').hidden = have.length === 604;
      $('wallNote').textContent = t('partial', have.length);
      drawn.clear(); ms = 0; count = 0; meter();
      measure();
    }
    new ResizeObserver(() => { if (wall.clientWidth !== wall._w) { wall._w = wall.clientWidth; measure(); } }).observe(wall);
    on('mushaf', start);
    on('theme', () => { for (const [, s] of live) s.done = false; update(); });
    on('lang', () => { for (const [i, s] of live) s.b.setAttribute('aria-label', t('openPage', have[i])); $('wallNote').textContent = t('partial', have.length); });
    window.CODE.panel($('wallCode'), { main: 'draw', more: [['load', 'loadCode']] });
    start();
    return { get drawn() { return drawn.size; }, get mean() { return count ? ms / count : 0; }, open };
  };
})();
