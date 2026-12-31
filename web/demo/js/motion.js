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
      ghost.animate([{ opacity: 1 }, { opacity: 0 }], { duration: ms, delay: 50, fill: 'backwards', easing: 'ease-out' }).onfinish = () => ghost.remove();
    };
  }

  // a drawing that lies over a leaf and fades away, or fades in and then makes way
  function veil(host, canvas, out, ms = 260) {
    if (still || !canvas || !host.animate) return;
    host.querySelector(':scope>.ghost')?.remove(); host.append(canvas);
    canvas.animate([{ opacity: out ? 1 : 0 }, { opacity: out ? 0 : 1 }], { duration: ms, easing: 'ease-out', fill: 'forwards' }).onfinish = () => canvas.remove();
  }

  // the durations and curves of css/motion.css, for the motions made here
  const of = (name, or) => getComputedStyle(document.documentElement).getPropertyValue('--m-' + name).trim() || or;
  const ms = name => { const v = of(name, '280ms'); return parseFloat(v) * (v.endsWith('ms') ? 1 : 1000); };

  // A page turns as two whole drawings: the old one goes on the way the finger took it and the
  // new one follows it in. `to` is 1 towards the right, the way of the next page in this book.
  // The return value is called once the new page is drawn. A turn during a turn takes over.
  function turn(leaves, to) {
    if (still) return () => {};
    const going = leaves.filter(l => l.page && !l.el.hidden && l.canvas.width && l.el.animate).map(l => {
      l.el.querySelector(':scope>.ghost')?.remove();
      const ghost = document.createElement('canvas'); ghost.width = l.canvas.width; ghost.height = l.canvas.height; ghost.className = 'ghost';
      ghost.getContext('2d').drawImage(l.canvas, 0, 0);
      const from = l.canvas.style.transform || 'none';
      return { l, ghost, from };
    });
    return () => {
      for (const { l, ghost, from } of going) {
        const how = { duration: ms('base'), easing: of('ease', 'ease-out') };
        l.canvas.style.transform = '';
        l.el.append(ghost);
        ghost.animate([{ transform: from, opacity: 1 }, { transform: `translateX(${to * 40}%)`, opacity: 0 }], { ...how, fill: 'forwards' }).onfinish = () => ghost.remove();
        l.canvas.animate([{ transform: `translateX(${-to * 25}%)`, opacity: 0 }, { transform: 'none', opacity: 1 }], how);
      }
    };
  }
  // the page follows the finger, and goes back when it is let go too soon
  function drag(leaf, dx) { if (!still) leaf.canvas.style.transform = `translateX(${dx * 0.6}px)`; }
  function settle(leaf) {
    const from = leaf.canvas.style.transform; if (!from) return;
    leaf.canvas.style.transform = '';
    leaf.canvas.animate([{ transform: from }, { transform: 'none' }], { duration: ms('fast'), easing: of('ease', 'ease-out') });
  }

  // parts of the page below the screen come once, as they are reached
  function enter(parts) {
    if (still) return;
    const io = new IntersectionObserver(es => es.forEach(e => {
      if (!e.isIntersecting) return;
      io.unobserve(e.target); e.target.classList.add('m-in'); e.target.classList.remove('m-wait');
      setTimeout(() => e.target.classList.remove('m-in'), ms('base') + 50);
    }), { rootMargin: '0px 0px -40px' });
    for (const p of parts) if (p.getBoundingClientRect().top > innerHeight) { p.classList.add('m-wait'); io.observe(p); }
  }

  // where each word of the given leaves stands on the screen
  function places(leaves) {
    const out = new Map();
    for (const leaf of leaves) {
      const p = leaf.page, v = leaf.view;
      if (!p || !v || leaf.el.hidden) continue;
      // the picture may be held larger or smaller by two fingers (zoom.js)
      const r = leaf.canvas.getBoundingClientRect(), s = r.width / (leaf.canvas.offsetWidth || r.width || 1);
      for (const a of p.hitAreasView()) {
        const w = p.words[a.word], k = (a.inkX1 - a.inkX0) * v.scale * s / (w.x1 - w.x0);
        const y = r.top + (v.offsetY + a.inkY0 * v.scale) * s, x = r.left + (v.offsetX + a.inkX0 * v.scale) * s;
        if (y > -100 && y < innerHeight + 100) out.set(`${leaf.n}/${a.word}`, { leaf, w, k, x, y });
      }
    }
    return out;
  }
  // words move to the places the new layout gives them
  function slide(before, leaves, ms = 260) {
    for (const l of leaves) l.canvas.style.transform = '';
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

  window.MOTION = { still, ms, turn, drag, settle, enter, fade, veil, places, slide, write };
})();
