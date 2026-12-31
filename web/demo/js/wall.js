// 3. The pages of the mushaf: one quiet row of large pages, and all 604 in a view of their own
// for who asks. Only the pages in view have a canvas. A page is read, drawn and freed, a few in
// each frame.
(function () {
  'use strict';
  const { CanvasRenderer } = window.QVP;
  const { state, on, t, el, pad, base, file, engine, pagesOf, theme } = window.SITE;
  const M = window.MUSHAF, $ = id => document.getElementById(id);

  window.SCENES.pages = () => {
    let have = [];
    const drawn = new Set(); let ms = 0, count = 0;
    const meter = () => {
      for (const o of [$('drawnCount'), $('allCount')]) o.textContent = drawn.size;
      $('drawTime').textContent = count ? (ms / count).toFixed(1) + ' ms' : '—';
    };

    // ── drawing: the row and the whole view share one queue ──
    // a slot is a canvas of some size that wants page `n`
    const queue = []; let running = false;
    function want(s) { if (!s.done && !queue.includes(s)) queue.push(s); pump(); }
    function size(s, w, h) {
      const dpr = Math.min(2, devicePixelRatio || 1);
      s.w = w; s.h = h; s.dpr = dpr; s.done = false; s.c.width = Math.round(w * dpr); s.c.height = Math.round(h * dpr); delete s.c.dataset.drawn;
    }
    async function pump() {
      if (running) return;
      running = true;
      const e = await engine();
      while (queue.length) {
        // read a few page files together, then draw them one after another within a frame's time
        const batch = queue.splice(0, 6).map(s => ({ s, n: s.n, mush: state.mushaf }));
        const data = await Promise.all(batch.map(j => file(base(j.mush) + pad(j.n) + '.qvp').catch(() => null)));
        let spent = 0;
        for (let k = 0; k < batch.length; k++) {
          const { s, n, mush } = batch[k];
          // a tile with no size, or released meanwhile, is drawn when it is given one
          if (s.done || s.gone || !s.c.width || !s.c.height || s.n !== n || mush !== state.mushaf || !data[k]) continue;
          const t0 = performance.now();
          const p = e.loadPage(data[k]);
          p.setDefaultColor(theme().ink);
          const L = p.layout({ viewportW: s.w, viewportH: s.h, padTop: 3, padBottom: 3, padLeft: 3, padRight: 3, surahHeaderFrames: true });
          s.r.baseKey = '';
          s.r.draw(p, { scale: L.fitScale, offsetX: L.fitX, offsetY: L.fitY }, s.dpr);
          p.free();
          const took = performance.now() - t0;
          ms += took; count++; spent += took; drawn.add(n); s.done = true; s.c.dataset.drawn = '1';
          // leave the rest of the frame to scrolling
          if (spent > 8) { meter(); await new Promise(requestAnimationFrame); spent = 0; }
        }
        meter();
        await new Promise(requestAnimationFrame);
      }
      running = false;
    }
    function slot() {
      const b = el('button', 'tile'); b.type = 'button';
      const c = b.appendChild(document.createElement('canvas')), label = b.appendChild(el('span'));
      return { b, c, label, r: new CanvasRenderer(c) };
    }

    // ── a page opened ──
    const viewer = $('viewer'); let view = null, pages = null, opener = null;
    async function open(n) {
      opener = document.activeElement;
      $('viewerTitle').textContent = t('pageNo', n);
      viewer.showModal();
      if (!view) {
        view = new window.PAGE.PageView($('viewerPage'), { page: n, onLoad: () => { $('viewerTitle').textContent = t('pageNo', view.n); } });
        pages = window.PAGE.pager($('viewerPager'), view);
      } else { await view.load(n); pages(); }
    }
    $('viewerClose').onclick = () => viewer.close();
    viewer.addEventListener('close', () => opener?.focus({ preventScroll: true }));

    // ── the row ──
    const strip = $('strip');
    let row = [], now = 0, moving = 0;
    const near = new IntersectionObserver(es => {
      for (const e of es) {
        const s = row[+e.target.dataset.i];
        if (!s) continue;
        if (e.isIntersecting) { s.near = true; paint(s); } else { s.near = false; s.done = false; s.c.width = s.c.height = 0; delete s.c.dataset.drawn; }
      }
    }, { root: strip, rootMargin: '0px 60%' });
    function paint(s) {
      const w = s.c.clientWidth, h = s.c.clientHeight;
      if (!s.near || !w) return;
      if (s.w !== w || s.h !== h || !s.c.width) size(s, w, h);
      want(s);
    }
    function build() {
      near.disconnect(); strip.textContent = ''; queue.length = 0;
      row = have.map((n, i) => {
        const s = slot(); s.n = n; s.b.dataset.i = i; s.label.textContent = n; s.b.tabIndex = -1;
        s.b.setAttribute('aria-label', t('openPage', n));
        // a neighbour comes to the middle first; the page in the middle opens
        s.b.onclick = () => (i === now ? open(n) : go(i, false, true));
        s.b.onfocus = () => chosen(i);
        strip.append(s.b); near.observe(s.b);
        return s;
      });
    }
    // the page in the middle of the row: the one the Tab key reaches, and the pickers name it
    async function chosen(i) {
      if (row[now]) { row[now].b.tabIndex = -1; row[now].b.classList.remove('now'); }
      now = i; if (!row[i]) return;
      row[i].b.tabIndex = 0; row[i].b.classList.add('now');
      const n = row[i].n;
      if (document.activeElement !== $('wallGo')) $('wallGo').value = n;
      const atlas = await M.atlas(state.mushaf), r = atlas.pageRange(n);
      if (r && row[now]?.n === n) { $('wallSurah').value = r.first[0]; $('wallJuz').value = atlas.juzOf(r.first[0], r.first[1]); }
    }
    const middle = e => { const r = e.getBoundingClientRect(); return r.left + r.width / 2; };
    function go(i, focus, smooth) {
      i = Math.min(row.length - 1, Math.max(0, i));
      if (!row[i]) return;
      strip.scrollBy({ left: middle(row[i].b) - middle(strip), behavior: smooth && !window.MOTION.still ? 'smooth' : 'instant' });
      chosen(i);
      if (focus) row[i].b.focus({ preventScroll: true });
    }
    const page = n => { const i = have.indexOf(+n); if (i >= 0) go(i); };
    strip.addEventListener('scroll', () => {
      clearTimeout(moving);
      moving = setTimeout(() => {
        const c = middle(strip); let best = 0, far = Infinity;
        row.forEach((s, i) => { const d = Math.abs(middle(s.b) - c); if (d < far) { far = d; best = i; } });
        if (best !== now) chosen(best);
      }, 120);
    }, { passive: true });
    strip.addEventListener('keydown', e => {
      const d = { ArrowLeft: 1, ArrowRight: -1, Home: -604, End: 604 }[e.key];
      if (!d) return;
      e.preventDefault(); go(now + d, true, Math.abs(d) === 1);
    });
    $('stripBack').onclick = () => go(now - 1, false, true);
    $('stripOn').onclick = () => go(now + 1, false, true);
    $('wallGo').addEventListener('change', e => page(e.target.value));
    $('wallSurah').onchange = async e => page((await M.atlas(state.mushaf)).pageOfSurah(+e.target.value));
    $('wallJuz').onchange = async e => { const a = await M.atlas(state.mushaf); page(a.pagesOfJuz(+e.target.value)?.first ?? a.juz(+e.target.value).page); };
    async function names() {
      const atlas = await M.atlas(state.mushaf), surah = $('wallSurah'), juz = $('wallJuz');
      surah.textContent = ''; juz.textContent = '';
      for (let i = 1; i <= 114; i++) { const s = atlas.surah(i), o = el('option', '', `${i}. ${state.lang === 'en' ? s.latin : s.arabic}`); o.value = i; surah.append(o); }
      for (let i = 1; i <= 30; i++) { const o = el('option', '', t('juzNo', i)); o.value = i; juz.append(o); }
      chosen(now);
    }

    // ── all the pages ──
    const all = $('allPages'), wall = $('wall'), space = wall.appendChild(el('div', 'wall-space'));
    let cols = 1, cw = 0, ch = 0, tw = 0, th = 0, gap = 14, focus = 0, raf = 0;
    const live = new Map(), pool = [];
    // the first page is at the right, as in the mushaf, in both languages
    const place = i => ({ x: wall.clientWidth - gap - tw - (i % cols) * (tw + gap), y: gap + Math.floor(i / cols) * (th + gap) });
    function measure() {
      const W = wall.clientWidth; if (!W) return;
      cols = Math.max(3, Math.floor((W - gap) / ((W < 600 ? 90 : 130) + gap)));
      tw = Math.floor((W - gap * (cols + 1)) / cols); cw = tw; ch = Math.round(cw * 550 / 345); th = ch + 20;
      space.style.height = gap + Math.ceil(have.length / cols) * (th + gap) + 'px';
      for (const [i] of live) drop(i);
      update();
    }
    function tile() {
      const s = slot();
      s.b.onclick = () => open(s.n);
      s.b.onfocus = () => { focus = +s.b.dataset.i; roving(); };
      return s;
    }
    function drop(i) { const s = live.get(i); live.delete(i); s.b.remove(); s.gone = true; pool.push(s); }
    function roving() { for (const [i, s] of live) s.b.tabIndex = i === focus || (!live.has(focus) && i === Math.min(...live.keys())) ? 0 : -1; }
    function update() {
      if (!tw) return;
      const top = wall.scrollTop, from = Math.max(0, Math.floor((top - gap) / (th + gap)) - 1) * cols;
      const to = Math.min(have.length, (Math.ceil((top + wall.clientHeight) / (th + gap)) + 1) * cols);
      for (const [i] of live) if (i < from || i >= to) drop(i);
      for (let i = from; i < to; i++) {
        let s = live.get(i);
        if (!s) {
          s = pool.pop() || tile();
          const { x, y } = place(i), n = have[i];
          s.n = n; s.gone = false; s.b.dataset.i = i; s.b.style.left = x + 'px'; s.b.style.top = y + 'px';
          s.b.style.width = cw + 'px'; s.c.style.width = cw + 'px'; s.c.style.height = ch + 'px';
          s.b.setAttribute('aria-label', t('openPage', n)); s.label.textContent = n;
          size(s, cw, ch);
          live.set(i, s); space.append(s.b);
        }
        want(s);
      }
      // the tiles in the DOM follow the pages, so the Tab key and a screen reader do too
      [...live.keys()].sort((a, b) => a - b).forEach((i, k) => { if (space.children[k] !== live.get(i).b) space.append(live.get(i).b); });
      roving();
    }
    function show(i) {
      focus = Math.min(have.length - 1, Math.max(0, i));
      const { y } = place(focus);
      if (y < wall.scrollTop || y + th > wall.scrollTop + wall.clientHeight) wall.scrollTop = y - gap;
      update();
      live.get(focus)?.b.focus({ preventScroll: true });
    }
    wall.addEventListener('keydown', e => {
      const d = { ArrowLeft: 1, ArrowRight: -1, ArrowDown: cols, ArrowUp: -cols, PageDown: cols * 3, PageUp: -cols * 3, Home: -604, End: 604 }[e.key];
      if (!d) return;
      e.preventDefault(); show(focus + d);
    });
    wall.addEventListener('scroll', () => { if (!raf) raf = requestAnimationFrame(() => { raf = 0; update(); }); }, { passive: true });
    // it opens at the page that the row shows
    $('openAll').onclick = () => { all.showModal(); measure(); show(now); };
    // the focus goes back at once on the button, and by the event when Escape closes the view
    const back = () => $('openAll').focus({ preventScroll: true });
    $('allClose').onclick = () => { all.close(); back(); };
    all.addEventListener('close', back);

    const short = () => { $('wallNote').hidden = have.length === 604; $('wallNote').textContent = t('partial', have.length); };
    async function start() {
      have = await pagesOf(state.mushaf);
      drawn.clear(); ms = 0; count = 0; meter(); short();
      // the row opens at the page the reader has, then keeps its own place
      const at = row.length ? now : Math.max(0, have.indexOf(M.view.page));
      build(); measure();
      await names(); go(at);
    }
    let width = 0;
    new ResizeObserver(() => { if (strip.clientWidth !== width) { width = strip.clientWidth; for (const s of row) if (s.near) paint(s); go(now); } }).observe(strip);
    new ResizeObserver(() => { if (wall.clientWidth && wall.clientWidth !== wall._w) { wall._w = wall.clientWidth; measure(); } }).observe(wall);
    on('mushaf', start);
    on('theme', () => { for (const s of [...row, ...live.values()]) s.done = false; for (const s of row) paint(s); update(); });
    on('lang', () => { for (const s of [...row, ...live.values()]) s.b.setAttribute('aria-label', t('openPage', s.n)); short(); names(); });
    start();
    return { get drawn() { return drawn.size; }, get mean() { return count ? ms / count : 0; }, get at() { return row[now]?.n; }, open };
  };
})();
