// A live page: the paper is the host element and the engine draws the ink on it. It answers
// taps and the keyboard, zooms with two fingers or Ctrl and the wheel, and pages through the
// pages of the build.
(function () {
  'use strict';
  const { CanvasRenderer, T, LAYER } = window.QVP;
  const { state, on, t, el, loadPage, pagesOf, engine, theme, reduced } = window.SITE;
  const isNumber = s => !!s && /^[٠-٩۝\s]+$/.test(s);

  class PageView {
    constructor(host, { page = 42, onWord = null, onLoad = null, zoom = true, letters = true, mushaf = null, tap = true } = {}) {
      Object.assign(this, { host, n: page, onWord, onLoad, letters, mushaf, canZoom: zoom });
      this.page = null; this.word = -1; this.hl = 0; this.raf = 0; this.timer = 0; this.fitScale = 1;
      host.classList.add('mpage');
      this.canvas = host.appendChild(document.createElement('canvas'));
      this.renderer = new CanvasRenderer(this.canvas);
      new ResizeObserver(() => this.fit()).observe(host);
      if (tap) { host.tabIndex = 0; host.setAttribute('role', 'application'); this.keys(); }
      this.pointers(tap);
      on('lang', () => this.describe());
      on('theme', () => { if (this.page) { this.page.setDefaultColor(theme().ink); this.renderer.baseKey = ''; this.draw(); } });
      this.ready = this.load(page);
      if (!mushaf) on('mushaf', () => this.load(this.n));
    }
    get print() { return this.mushaf || state.mushaf; }
    describe() { if (this.host.tabIndex === 0) this.host.setAttribute('aria-label', t('pageAria', this.n, this.print)); }
    async load(n) {
      const turn = (this.turn = (this.turn || 0) + 1);
      let p;
      try {
        const have = await pagesOf(this.print);
        // a page that this print's build lacks: the nearest one it holds
        if (!have.includes(n) && have.length) n = have.reduce((a, b) => (Math.abs(b - n) < Math.abs(a - n) ? b : a));
        p = await loadPage(this.print, n, { words: true, letters: this.letters });
      } catch (e) {
        console.error(e);
        this.host.querySelector('.mpage-error')?.remove();
        this.host.append(el('p', 'mpage-error', t('failed', n)));
        return;
      }
      if (turn !== this.turn) { p.free(); return; }
      this.host.querySelector('.mpage-error')?.remove();
      this.stopWriting();
      if (this.page) this.page.free();
      this.page = p; this.n = n; this.word = -1; this.hl = 0;
      this.fit();
      if (this.onLoad) await this.onLoad(p);
      this.describe(); this.draw();
      this.host.dataset.ready = '1'; this.host.dataset.page = n;
    }
    fit() {
      if (!this.page) return;
      const W = this.host.clientWidth, H = this.host.clientHeight; if (!W || !H) return;
      this.dpr = Math.min(Math.max(2, devicePixelRatio || 1), 3);
      this.canvas.width = Math.round(W * this.dpr); this.canvas.height = Math.round(H * this.dpr);
      const m = Math.round(W * 0.035);
      const L = this.page.layout({ viewportW: W, viewportH: H, padTop: m, padBottom: m, padLeft: m, padRight: m, surahHeaderFrames: true });
      this.view = { scale: L.fitScale, offsetX: L.fitX, offsetY: L.fitY }; this.fitScale = L.fitScale;
      this.host.classList.remove('zoomed');
      this.renderer.baseKey = ''; this.draw();
    }
    draw() {
      if (!this.raf && this.page && this.view) this.raf = requestAnimationFrame(now => {
        this.raf = 0; if (!this.page) return;
        const moving = this.page.tick(now);
        this.renderer.draw(this.page, this.view, this.dpr);
        if (moving) this.draw();
      });
    }
    // the reader's own request: the engine hides the page, then shows two more words at a step
    write() {
      const p = this.page; if (!p || reduced) return;
      this.stopWriting(); p.mask(T.page(), 'hide'); this.host.dataset.writing = '1'; this.draw();
      this.timer = setInterval(() => { if (p.unmaskNext(2)) this.draw(); else this.stopWriting(); }, 40);
    }
    stopWriting() {
      if (!this.host.dataset.writing) return;
      clearInterval(this.timer); delete this.host.dataset.writing;
      if (this.page) { this.page.removeMask(); this.draw(); }
    }
    // the band sits behind the ink: nothing covers the text
    choose(word, at = null) {
      const p = this.page; this.stopWriting(); this.word = word;
      if (word < 0) { if (this.hl) { p.removeHighlight(this.hl); this.hl = 0; } }
      else if (this.hl) p.moveHighlight(this.hl, T.word(word));
      else this.hl = p.highlight(T.word(word), { mode: 'band', band: theme().band, radius: 1.5, transitionMs: reduced ? 0 : 180, layer: LAYER.SELECTION });
      this.draw();
      if (this.onWord) this.onWord(word, at);
    }
    // a zoom about a point of the host; the engine holds the page against its edges
    zoomAbout(factor, x, y, from = this.view) {
      const scale = Math.min(this.fitScale * 8, Math.max(this.fitScale, from.scale * factor));
      if (scale === this.fitScale) { this.fit(); return; }
      const k = scale / from.scale, L = this.page.currentLayout;
      this.clamp({ scale, offsetX: x - (x - from.offsetX) * k, offsetY: y - (y - from.offsetY) * k }, L);
    }
    async clamp(v) {
      const L = this.page.currentLayout, e = await engine();
      this.view = e.viewClamp(v, L.contentW, L.contentH, this.host.clientWidth, this.host.clientHeight);
      this.host.classList.toggle('zoomed', v.scale > this.fitScale * 1.01); this.draw();
    }
    pointers(tap) {
      const h = this.host, pts = new Map(); let start = null, moved = false;
      const local = e => { const r = h.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
      const two = () => { const [a, b] = [...pts.values()]; return { d: Math.hypot(a[0] - b[0], a[1] - b[1]), x: (a[0] + b[0]) / 2, y: (a[1] + b[1]) / 2 }; };
      h.addEventListener('pointerdown', e => {
        if (!this.page) return;
        pts.set(e.pointerId, local(e)); moved = false;
        if (pts.size === 1) start = { at: local(e), view: this.view };
        if (pts.size === 2 && this.canZoom) { start = { ...two(), view: this.view, pinch: true }; h.style.touchAction = 'none'; }
      });
      h.addEventListener('pointermove', e => {
        if (!pts.has(e.pointerId) || !start) return;
        pts.set(e.pointerId, local(e));
        if (start.pinch) { if (pts.size === 2) { moved = true; const n = two(); this.zoomAbout(n.d / start.d, start.x, start.y, start.view); } return; }
        const [x, y] = local(e), dx = x - start.at[0], dy = y - start.at[1];
        if (Math.hypot(dx, dy) < 6) return;
        moved = true;
        if (h.classList.contains('zoomed')) { try { h.setPointerCapture(e.pointerId); } catch { /* drag still works */ } this.clamp({ scale: start.view.scale, offsetX: start.view.offsetX + dx, offsetY: start.view.offsetY + dy }); }
      });
      const up = e => {
        const had = pts.delete(e.pointerId);
        if (pts.size) return;
        h.style.touchAction = '';
        if (had && tap && start && !start.pinch && !moved && e.type === 'pointerup' && this.page) {
          const [x, y] = local(e), q = this.page.viewToLayout(this.view, x, y);
          const letter = this.page.hitTestLetterView(q.x, q.y, { maxDistance: 6 });
          const hit = letter || this.page.hitTestView(q.x, q.y, { maxDistance: 6 });
          this.choose(hit && hit.word >= 0 ? hit.word : -1, letter && letter.at >= 0 ? letter.at : null);
        }
        start = null;
      };
      h.addEventListener('pointerup', up); h.addEventListener('pointercancel', up);
      if (this.canZoom) h.addEventListener('wheel', e => {
        if (!this.page || !(e.ctrlKey || e.metaKey)) return;
        e.preventDefault(); this.zoomAbout(Math.exp(-e.deltaY * 0.01), ...local(e));
      }, { passive: false });
    }
    keys() {
      this.host.addEventListener('keydown', e => {
        if (!this.page) return;
        if (this.canZoom && ['+', '=', '-', '0'].includes(e.key) && !e.ctrlKey && !e.metaKey) {
          e.preventDefault();
          if (e.key === '0') this.fit(); else this.zoomAbout(e.key === '-' ? 1 / 1.3 : 1.3, this.host.clientWidth / 2, this.host.clientHeight / 2);
          return;
        }
        if (!['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Escape'].includes(e.key)) return;
        e.preventDefault();
        if (e.key === 'Escape') { this.choose(-1); return; }
        const list = this.page.words.filter(w => !isNumber(this.page.wordForm(w.index, 'qpc') || w.text));
        let i = list.findIndex(w => w.index === this.word);
        if (i < 0) i = 0;
        else if (e.key === 'ArrowLeft') i = Math.min(list.length - 1, i + 1);   // the next word is to the left
        else if (e.key === 'ArrowRight') i = Math.max(0, i - 1);
        else {
          const cur = list[i], row = list.filter(w => w.line === cur.line + (e.key === 'ArrowDown' ? 1 : -1));
          const near = row.sort((a, b) => Math.abs(a.x0 + a.x1 - cur.x0 - cur.x1) - Math.abs(b.x0 + b.x1 - cur.x0 - cur.x1))[0];
          if (near) i = list.indexOf(near);
        }
        this.choose(list[i].index);
      });
    }
    wordInfo() { return this.word < 0 ? null : this.page.words[this.word]; }
    // the engine's own drawing of a part of the page, as SVG: no font and no typed text
    crop(target, opts = {}) {
      const svg = this.page.cropSvg(target, { pad: 1.5, keepAyahMarks: false, ...opts });
      const box = el('span', 'crop'); if (svg) box.innerHTML = svg;
      const s = box.firstElementChild; if (s) { s.removeAttribute('width'); s.removeAttribute('height'); s.setAttribute('aria-hidden', 'true'); }
      return box;
    }
  }

  // previous and next, over the pages that the build holds
  function pager(box, view, after = () => {}) {
    const draw = async () => {
      const have = await pagesOf(view.print), i = have.indexOf(view.n);
      const had = box.contains(document.activeElement) ? [...box.children].indexOf(document.activeElement) : -1;
      box.textContent = '';
      const b = (label, k) => { const x = el('button', 'btn', t(label)); x.type = 'button'; x.disabled = k < 0 || k >= have.length; x.onclick = async () => { await view.load(have[k]); await draw(); after(); }; return x; };
      box.append(b('prev', i - 1), el('span', 'pno', t('pageNo', view.n)), b('next', i + 1));
      if (had >= 0) box.children[had].focus();
    };
    view.ready.then(draw); on('lang', draw); on('mushaf', draw);
    return draw;
  }

  window.PAGE = { PageView, pager, isNumber };
})();
