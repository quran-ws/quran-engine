// The small motions: each shows where something changed, lasts under a third of a second and
// stops. None runs when the reader asks for reduced motion. No letter is bent: a drawing fades,
// or a whole word moves and grows evenly to its new place.
(function () {
  'use strict';
  const { css } = window.QVP;
  const still = matchMedia('(prefers-reduced-motion: reduce)').matches;

  // the old drawing stays over the new one and fades away
  function fade(host, canvas, ms = 220) {
    if (still || !canvas.width || !host.animate) return () => {};
    host.querySelector(':scope>.ghost')?.remove();
    const ghost = document.createElement('canvas'); ghost.width = canvas.width; ghost.height = canvas.height; ghost.className = 'ghost';
    ghost.getContext('2d').drawImage(canvas, 0, 0);
    return () => {
      host.append(ghost);
      ghost.animate([{ opacity: 1 }, { opacity: 0 }], { duration: ms, easing: 'ease-out' }).onfinish = () => ghost.remove();
    };
  }

  // where each word of the given leaves stands on the screen
  function places(leaves) {
    const out = new Map();
    for (const leaf of leaves) {
      const p = leaf.page, v = leaf.view;
      if (!p || !v || leaf.el.hidden) continue;
      const r = leaf.el.getBoundingClientRect();
      for (const a of p.hitAreasView()) {
        const w = p.words[a.word], k = (a.inkX1 - a.inkX0) * v.scale / (w.x1 - w.x0);
        const y = r.top + v.offsetY + a.inkY0 * v.scale, x = r.left + v.offsetX + a.inkX0 * v.scale;
        if (y > -100 && y < innerHeight + 100) out.set(`${leaf.n}/${a.word}`, { leaf, w, k, x, y });
      }
    }
    return out;
  }
  // words move to the places the new layout gives them
  function slide(before, leaves, ms = 260) {
    if (still) return;
    const after = places(leaves), moving = [...after].filter(([key]) => before.has(key)).map(([key, to]) => [before.get(key), to]);
    if (!moving.length) return;
    document.querySelector('.glide')?.remove();
    const canvas = document.createElement('canvas'), dpr = Math.min(devicePixelRatio || 1, 2);
    canvas.className = 'glide'; canvas.width = Math.round(innerWidth * dpr); canvas.height = Math.round(innerHeight * dpr);
    document.body.append(canvas);
    const ctx = canvas.getContext('2d'), paths = new Map();
    // what each path looks like is read now: the page may be gone before the last frame
    for (const l of leaves) if (l.page) { const p = l.page; paths.set(l, p.buildPaths().map((d, i) => [d, css(p.colorOf(i)), p.pathEvenOdd(i) ? 'evenodd' : 'nonzero'])); l.canvas.style.visibility = 'hidden'; }
    const clip = leaves[0].el.parentElement.getBoundingClientRect(), t0 = performance.now();
    const done = () => { canvas.remove(); for (const l of leaves) l.canvas.style.visibility = ''; };
    function frame(now) {
      if (!canvas.isConnected) return done();
      const t = Math.min(1, (now - t0) / ms), e = 1 - (1 - t) ** 3;
      ctx.setTransform(1, 0, 0, 1, 0, 0); ctx.clearRect(0, 0, canvas.width, canvas.height);
      ctx.save(); ctx.beginPath(); ctx.rect(clip.left * dpr, clip.top * dpr, clip.width * dpr, clip.height * dpr); ctx.clip();
      for (const [a, b] of moving) {
        const k = a.k + (b.k - a.k) * e, x = a.x + (b.x - a.x) * e, y = a.y + (b.y - a.y) * e, { w, leaf } = b, all = paths.get(leaf);
        ctx.setTransform(dpr * k, 0, 0, dpr * k, dpr * (x - w.x0 * k), dpr * (y - w.y0 * k));
        for (let i = w.firstPath; i < w.firstPath + w.nPaths; i++) {
          const [d, colour, rule] = all[i];
          ctx.fillStyle = colour; ctx.fill(d, rule);
        }
      }
      ctx.restore();
      if (t < 1) requestAnimationFrame(frame); else done();
    }
    frame(t0);
    // a tab in the background runs no frames: the drawing comes back by the clock too
    setTimeout(done, ms + 200);
  }

  // The page writes itself: the engine hides its words and shows them again in order, in at
  // most a second and a half. Any touch, key or scroll ends it with the whole page there.
  let stop = null;
  function write(leaves, ms = 1400) {
    stop?.();
    if (still) return Promise.resolve();
    // the right page is read first
    const pages = leaves.filter(l => l.page && !l.el.hidden).sort((a, b) => a.n - b.n);
    if (!pages.length) return Promise.resolve();
    const { T } = window.QVP, total = pages.reduce((n, l) => n + l.page.words.length, 0);
    for (const l of pages) {
      l.writing = true; l.page.clearHighlights(); l.hl = 0; l.dim();
      l.page.maskTransition(160); l.page.mask(T.page(), 'hide'); l.draw();
    }
    return new Promise(resolve => {
      let shown = 0, raf = 0, t0 = 0;
      const events = ['pointerdown', 'keydown', 'wheel', 'touchstart', 'scroll'];
      const end = () => {
        if (stop !== end) return;
        stop = null; cancelAnimationFrame(raf); clearTimeout(limit);
        for (const e of events) removeEventListener(e, end, true);
        for (const l of pages) { l.writing = false; if (l.page) { l.page.removeMask(); l.choose(l.word); l.draw(); } }
        resolve();
      };
      stop = end;
      const limit = setTimeout(end, ms + 100);
      for (const e of events) addEventListener(e, end, { capture: true, passive: true });
      const step = now => {
        t0 = t0 || now;
        const want = Math.min(total, Math.ceil(total * (now - t0) / (ms - 180)));
        let at = 0;
        for (const l of pages) {
          const n = l.page?.words.length ?? 0, k = Math.min(n, want - at) - Math.max(0, Math.min(n, shown - at));
          if (k > 0) { l.page.unmaskNext(k); l.draw(); }
          at += n;
        }
        shown = want;
        if (now - t0 < ms) raf = requestAnimationFrame(step); else end();
      };
      raf = requestAnimationFrame(step);
    });
  }

  // a short line that slides under the chosen button of a row, from where it was
  const spots = new Map();
  function glide(box, key) {
    if (!box) return;
    const on = box.querySelector('[aria-pressed=true], [aria-expanded=true]');
    let mark = box.querySelector(':scope>.marker');
    if (!mark) { mark = document.createElement('i'); mark.className = 'marker'; mark.setAttribute('aria-hidden', 'true'); box.append(mark); box.classList.add('marked'); }
    if (!on || !on.offsetWidth) { mark.hidden = true; spots.delete(key); return; }
    const b = box.getBoundingClientRect(), r = on.getBoundingClientRect(), to = { x: r.left - b.left, y: r.bottom - b.top + 1, w: r.width };
    const put = v => { mark.style.transform = `translate(${v.x}px,${v.y}px)`; mark.style.width = v.w + 'px'; };
    mark.hidden = false; mark.style.transition = 'none'; put(spots.get(key) || to);
    void mark.offsetWidth;
    mark.style.transition = ''; put(to); spots.set(key, to);
  }

  window.MOTION = { still, fade, places, slide, write, glide };
})();
