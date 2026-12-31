// The larger text: one slider over the engine's zoom steps, and in the reader's page the finer
// choices the engine offers. The same controls serve the walkthrough and the tool.
(function () {
  'use strict';
  const { state, on, t, el } = window.SITE;
  const M = window.MUSHAF;
  const MAX = 4;
  const live = new Set();
  let dragging = false;

  const steps = () => M.zooms();
  const nearest = z => steps().reduce((best, s, i, all) => (Math.abs(s - z) < Math.abs(all[best] - z) ? i : best), 0);
  const stepped = () => M.view.zmode === 'steps';
  const put = z => M.set({ zoom: Math.round(Math.min(MAX, Math.max(1, z)) * 100) / 100 });
  function move(by) {
    if (!stepped()) return put(M.view.zoom + by * 0.2);
    const all = steps(), z = M.view.zoom;
    put(by > 0 ? all.find(s => s > z + 0.005) ?? all.at(-1) : [...all].reverse().find(s => s < z - 0.005) ?? 1);
  }
  // Two fingers or Ctrl and the wheel: the factor is of the whole gesture, from where it began.
  // With steps the picture only grows and shrinks under the fingers; the lines are set once,
  // when the gesture ends, on the step nearest to it.
  let held = null;
  function pinch(from, factor, leaf) {
    if (!stepped()) return put(from * factor);
    const to = Math.min(steps().at(-1), Math.max(1, from * factor));
    if (!held) {
      const c = leaf.canvas, [x, y] = leaf.pin || [c.clientWidth / 2, c.clientHeight / 3];
      held = { canvas: c };
      c.style.transformOrigin = `${x}px ${y}px`;
    }
    held.to = to;
    held.canvas.style.transform = `scale(${to / M.view.zoom})`;
  }
  async function release() {
    if (!held) return;
    const { canvas, to } = held, z = steps()[nearest(to)];
    held = null;
    // back to the step it was on: the picture returns by itself
    if (z === M.view.zoom) {
      const from = canvas.style.transform;
      canvas.style.transform = '';
      if (!window.MOTION.still) canvas.animate([{ transform: from }, { transform: 'none' }], { duration: window.MOTION.ms('fast'), easing: 'ease-out' });
      return;
    }
    // the words go from where the fingers left them to their new lines (motion.js)
    await M.set({ zoom: z });
    canvas.style.transform = '';
  }

  const button = (text, label, fn, cls = 'btn') => { const b = el('button', cls, text); b.type = 'button'; if (label) b.setAttribute('aria-label', label); b.onclick = fn; return b; };
  function range(min, max, step, label, change) {
    const r = el('input'); r.type = 'range'; r.min = min; r.max = max; r.step = step; r.setAttribute('aria-label', label);
    r.oninput = () => { dragging = !stepped(); change(+r.value); };
    r.onchange = () => { dragging = false; };
    return r;
  }
  let drawn = 0;
  function size() {
    const box = el('div', 'zoomer'), row = el('div', 'slide'), out = el('output'), foot = el('div', 'foot');
    const input = range(0, 1, 1, t('zoomLevel'), v => put(stepped() ? steps()[v] : v));
    const less = button('−', t('smaller'), () => move(-1)), more = button('+', t('larger'), () => move(1));
    const print = button(t('printedSize'), null, () => M.set({ zoom: 1 }));
    print.dataset.zoom = 1;
    const marks = el('datalist'); marks.id = `zoom-marks-${++drawn}`;
    row.append(less, input, more, marks); foot.append(out, print); box.append(row, foot);
    // paper above and below the text, folded under one line
    const room = el('details', 'room'), amounts = [];
    const pair = el('div', 'pair');
    room.append(el('summary', '', t('padding')), pair);
    for (const [key, name] of [['padTop', 'padTop'], ['padBottom', 'padBottom']]) {
      const l = el('label', 'field'), head = el('span', '', t(name)), read = el('output'), r = range(0, 120, 4, t(name), v => M.set({ [key]: v }));
      r.dataset.key = key; head.append(' ', read); l.append(head, r); pair.append(l);
      amounts.push(() => { r.value = M.view[key]; read.textContent = M.view[key]; });
    }
    box.append(room);
    box.sync = () => {
      const z = M.view.zoom;
      if (stepped()) {
        input.min = 0; input.max = steps().length - 1; input.step = 1; input.value = nearest(z);
        if (marks.children.length !== steps().length) marks.replaceChildren(...steps().map((s, i) => Object.assign(el('option'), { value: i })));
        input.setAttribute('list', marks.id);
      } else { input.min = 1; input.max = MAX; input.step = 0.05; input.value = z; input.removeAttribute('list'); }
      out.textContent = Math.round(z * 100) + '%'; input.setAttribute('aria-valuetext', out.textContent);
      less.disabled = z <= 1; more.disabled = z >= (stepped() ? steps().at(-1) : MAX);
      print.disabled = z === 1;
      amounts.forEach(f => f());
    };
    return box;
  }

  // ── the finer choices of the tool ──
  const CHOICES = [
    ['zmode', 'zoomWay', [['steps', 'waySteps'], ['free', 'wayFree'], ['lens', 'wayLens']]],
    ['fill', 'fill', [['centered', 'fillCentre'], ['ragged', 'fillStart'], ['justified', 'fillBoth']]],
    ['gaps', 'gapsKind', [['uniform', 'gapsEven'], ['printed', 'gapsPrinted']]],
    ['breaks', 'breaks', [['fitted', 'breaksFitted'], ['even', 'breaksEven'], ['greedy', 'breaksGreedy']]],
  ];
  // name, label, from, to, step, how the value reads
  const AMOUNTS = [
    ['wgap', 'wordGap', 0.5, 3, 0.05, v => '×' + v],
    ['relax', 'relax', 0, 1, 0.05, v => Math.round(v * 100) + '%'],
    ['stretch', 'stretch', 1, 3.5, 0.1, v => '×' + v],
    ['lead', 'lead', 1, 2.2, 0.05, v => '×' + v],
    ['markScale', 'markSize', 0.5, 2, 0.05, v => '×' + v],
  ];
  const KEYS = ['zoom', ...CHOICES.map(c => c[0]), ...AMOUNTS.map(a => a[0]), 'fillH', 'padTop', 'padBottom'];
  function fine() {
    const box = el('div', 'fine-zoom'), syncs = [];
    const field = (name, control, out) => { const l = el('label', 'field'), head = el('span', '', t(name)); if (out) head.append(' ', out); l.append(head, control); box.append(l); };
    for (const [key, name, options] of CHOICES) {
      const s = window.UI.select(options.map(([v, k]) => [v, t(k)]), M.view[key], v => M.set({ [key]: v }));
      s.dataset.key = key; field(name, s); syncs.push(() => { s.value = M.view[key]; });
    }
    for (const [key, name, min, max, step, read] of AMOUNTS) {
      const out = el('output'), r = range(min, max, step, t(name), v => M.set({ [key]: v }));
      r.dataset.key = key; field(name, r, out);
      // 0 is the engine's own value
      syncs.push(() => { const v = M.view[key] || (key === 'relax' ? 0 : 1); r.value = v; out.textContent = read(v); });
    }
    const kept = button(t('zframe'), null, () => M.set({ zframe: !M.view.zframe }));
    kept.dataset.key = 'zframe'; syncs.push(() => kept.setAttribute('aria-pressed', String(M.view.zframe)));
    const fill = button(t('fillHeight'), null, () => M.set({ fillH: !M.view.fillH }));
    fill.dataset.key = 'fillH'; syncs.push(() => fill.setAttribute('aria-pressed', String(M.view.fillH)));
    const reset = button(t('zoomReset'), null, () => M.set(Object.fromEntries([...KEYS, 'zframe'].map(k => [k, M.PLAIN[k]]))));
    reset.dataset.key = 'reset';
    const row = el('div', 'row'); row.append(fill, kept, reset); box.append(row);
    box.sync = () => syncs.forEach(f => f());
    return box;
  }

  // the controls are built once for each place and language: a slider in hand is never rebuilt
  const made = new Map();
  function control(place) {
    const key = place + state.lang;
    if (!made.has(key)) {
      const box = el('div', 'zoom-controls'), parts = [size()];
      if (place === 'tool') parts.push(fine());
      box.append(...parts); box.sync = () => parts.forEach(p => p.sync());
      made.set(key, box); live.add(box);
    }
    const box = made.get(key); box.sync(); return box;
  }
  const sync = () => { for (const b of live) if (b.isConnected) b.sync(); };
  M.on(sync);
  window.ZOOM = { control, pinch, release, sync, KEYS, get dragging() { return dragging; } };
  addEventListener('pointerup', () => { dragging = false; });
})();
