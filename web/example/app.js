(async function () {
  'use strict';
  const { QvpEngine, CanvasRenderer, Sel, T, KIND, FAMILY, CATEGORY, DECORATION, LAYER, css, rgba } = window.QVP;
  const $ = id => document.getElementById(id);

  // ── data source: embedded (single-file build) or fetch (dev server) — the SDK ships no data ──
  const EMB = window.QVP_EMBED || null;
  const b64 = s => Uint8Array.from(atob(s), c => c.charCodeAt(0));
  const pad = n => String(n).padStart(3, '0');
  // ── where the files are (docs/EXAMPLE-APP.md, "Data"). The one setting: an address whose folders
  // are those of the CDN, or '' for the folder of this page. A release sets https://cdn.quran.ws.
  const QVP_BASE = '';
  const DATA_VERSION = 'v1.0.0', TAJWEED_VERSION = 'v0.6.0';
  const MUSHAFS = ['hafs-kfgqpc-1441', 'hafs-kfgqpc-1405'];
  const params = new URLSearchParams(location.search);
  const base = (params.get('base') ?? QVP_BASE).replace(/\/?$/, x => x || '/').replace(/^\/$/, '');
  let mushaf = !EMB && MUSHAFS.includes(params.get('mushaf')) ? params.get('mushaf') : MUSHAFS[0];
  const dataUrl = name => `${base}qvp/${DATA_VERSION}/${mushaf}/${name}`;
  const tajweedUrl = id => `${base}tajweed/${TAJWEED_VERSION}/${mushaf}/${id}.qtd`;
  // the bytes of a file, or an error that says which file and why
  async function read(url) {
    let r;
    try { r = await fetch(url); } catch (e) { throw new Error(`${url}: ${e.message}`); }
    if (!r.ok) throw new Error(`${url}: ${r.status} ${r.statusText}`);
    return new Uint8Array(await r.arrayBuffer());
  }
  const optional = url => read(url).catch(() => null);
  const src = {
    wasm: async () => EMB ? b64(EMB.wasm) : read('qvp_ffi.wasm'),
    ornaments: async () => EMB ? (EMB.ornaments ? b64(EMB.ornaments) : null) : optional(dataUrl('ornaments.qvo')),
    // not optional: a frame that does not load is said on the page
    opening: async style => EMB ? null : read(dataUrl(`opening/opening-${style}.qvo`)),
    atlas: async () => EMB ? (EMB.atlas ? b64(EMB.atlas) : null) : optional(dataUrl('atlas.qva')),
    pages: EMB ? Object.keys(EMB.pages).map(Number).sort((a, b) => a - b) : Array.from({ length: 604 }, (_, i) => i + 1),
    page: async n => EMB ? b64(EMB.pages[pad(n)]) : read(dataUrl(`${pad(n)}.qvp`)),
    // a tajweed scheme (.qtd) and the letter layer of a page (.qvl) are optional
    tajweed: async id => EMB ? (EMB.tajweed && EMB.tajweed[id] ? b64(EMB.tajweed[id]) : null) : optional(tajweedUrl(id)),
    letters: async n => EMB ? (EMB.letters && EMB.letters[pad(n)] ? b64(EMB.letters[pad(n)]) : null) : optional(dataUrl(`${pad(n)}.qvl`)),
  };

  // the place of the page says why it has no page: a reader never sees an empty one
  function showError(message, retry) {
    $('pageErrorText').textContent = message;
    $('pageErrorRetry').onclick = () => { hideError(); retry(); };
    $('pageError').hidden = false;
  }
  function hideError() { $('pageError').hidden = true; }
  const t0 = performance.now();
  let engine, wasmBytes;
  try { wasmBytes = await src.wasm(); engine = await QvpEngine.init(wasmBytes); }
  catch (e) { showError(`The engine did not start. ${e.message}`, () => location.reload()); return; }
  const wasmMs = performance.now() - t0;
  // the files of the mushaf in view: its atlas and its ornament set
  let atlas = null, ornaments = null, ornamentsMissing = '', openingNote = '';
  const openings = new Map();   // style -> the promise of its decorated frame
  async function loadMushafFiles() {
    const [ab, ob] = await Promise.all([src.atlas(), src.ornaments()]);
    atlas?.free(); atlas = null; ornaments?.free(); ornaments = null; openings.clear(); openingNote = '';
    ornamentsMissing = EMB ? 'no ornament set in this build' : `no ornament set (${dataUrl('ornaments.qvo')})`;
    try { if (ab) atlas = engine.loadAtlas(ab); } catch (e) { console.warn('no atlas', e); }
    try { if (ob) ornaments = engine.loadOrnaments(ob); } catch (e) { ornamentsMissing = `ornament set refused: ${e.message}`; }
  }
  await loadMushafFiles();

  const canvas = $('cv'), stage = $('stage'), paper = $('paper');
  const renderer = new CanvasRenderer(canvas);
  // Keep at least two backing pixels per CSS pixel for smooth unhinted paths. Above that,
  // match the display instead of supersampling again; the browser would only downsample it.
  const dpr = Math.min(Math.max(2, window.devicePixelRatio || 1), 3);

  const S = {
    page: null, bytes: 0, loadMs: 0, n: src.pages[0],
    view: { scale: 1, offsetX: 0, offsetY: 0 },
    selWord: -1, selAyah: null, hlSel: 0, hlAyah: 0, hlSearch: 0, hlPlay: 0, pathHandles: new Map(),
    hover: -1, theme: 'light', themeHandle: 0, tajweedHandle: 0, hideHandle: 0, ayahMarksHandle: 0,
    playing: false, playIdx: 0, lastHitUs: 0, animating: false,
    dress: { ayahMark: null, surahHeader: null, pageFrame: null, marginFrame: null, lettering: null, labels: [], gap: QVP.DEFAULTS.BORDER_GAP, bandGap: 0, ayahMarkScale: 0, pageFrameScale: 0, labelScale: 1, lineArt: [], colors: [] },
    layout: { lineSpacing: 1, fillHeight: false, padTop: 24, padBottom: 24, padSide: 16, surahHeaderFrames: true },
    reflow: { on: false, zoom: 1.6, fill: 'centered', breaks: 'fitted', gaps: 'uniform', wordGap: 1, relax: QVP.DEFAULTS.REFLOW_RELAX, maxStretch: QVP.DEFAULTS.REFLOW_MAX_STRETCH },
    hlMode: 'both', hlMs: 250, revealOn: false, level: 1, levels: null,
    // the reader's zoom control, which the engine owns: mode, step and the size in force
    zoom: { mode: 'stepped', step: 0, zoom: 1 },
    // letters (docs/EXAMPLE-APP.md, feature 12): the page has a layer, what a tap selects, and the letter rules
    letters: false, tap: 'word', letterColor: '#c62828', letterEvery: false, letterHandles: [], letterHit: null,
  };
  const LETTER_COLORS = ['#c62828', '#1a73e8', '#0a7d32', '#ef6c00'];

  // ── the call tape: each action prints the wrapper call it made, so a developer can copy it ──
  const tape = $('tapeLines');
  // an argument as source text: single quotes, bare keys
  const lit = v => JSON.stringify(v).replace(/"([A-Za-z_]\w*)":/g, '$1: ').replace(/"/g, "'").replace(/,/g, ', ').replace(/^\{(.+)\}$/, '{ $1 }');
  function say(code) {
    if (tape.lastChild && tape.lastChild.textContent === code) return;
    const el = document.createElement('div'); el.textContent = code; el.title = 'Copy';
    el.onclick = async () => { try { await navigator.clipboard.writeText(code); el.textContent = 'copied'; setTimeout(() => { el.textContent = code; }, 700); } catch { /* the line stays readable */ } };
    tape.appendChild(el);
    while (tape.childElementCount > 40) tape.firstChild.remove();
    tape.scrollTop = tape.scrollHeight;
  }
  const INK = { light: '#231f20', sepia: '#3b2a14', dark: '#e8e4dc' };
  const PALETTE = { [CATEGORY.HARAKAH]: '#1a73e8', [CATEGORY.TANWIN]: '#8e24aa', [CATEGORY.LETTER_DOT]: '#c62828', [CATEGORY.WAQF]: '#0a7d32', [CATEGORY.DABT]: '#ef6c00', [CATEGORY.ORTHOGRAPHIC]: '#00838f', [CATEGORY.STANDALONE]: '#6d4c41' };

  // ── rendering loop: draw on demand, keep drawing while the engine animates ──
  let raf = 0;
  function draw() { if (!raf) raf = requestAnimationFrame(frame); }
  function frame(now) {
    raf = 0;
    const p = S.page; if (!p) return;
    S.animating = p.tick(now);
    const v = S.view, L = p.currentLayout;
    paper.style.left = v.offsetX + 'px'; paper.style.top = v.offsetY + 'px';
    paper.style.width = (L ? L.contentW : p.width) * v.scale + 'px'; paper.style.height = (L ? L.contentH : p.height) * v.scale + 'px';
    renderer.draw(p, v, dpr);
    // the host's own surah frame, drawn where the engine says the heading sits
    if (!S.layout.surahHeaderFrames) {
      const c = renderer.ctx;
      c.setTransform(dpr * v.scale, 0, 0, dpr * v.scale, dpr * v.offsetX, dpr * v.offsetY);
      c.strokeStyle = INK[S.theme]; c.lineWidth = 0.6; c.beginPath();
      for (const h of p.surahHeadersView()) {
        c.roundRect(h.x0, h.y0, h.x1 - h.x0, h.y1 - h.y0, 3);
        c.roundRect(h.x0 + 2, h.y0 + 2, h.x1 - h.x0 - 4, h.y1 - h.y0 - 4, 2);
      }
      c.stroke();
    }
    // hover: a cheap UI overlay, not engine state
    if (S.hover >= 0 && S.hover !== S.selWord) {
      // the engine places the band; the view adds only the reader's pan and zoom
      const c = renderer.ctx;
      c.setTransform(dpr * v.scale, 0, 0, dpr * v.scale, dpr * v.offsetX, dpr * v.offsetY);
      c.globalCompositeOperation = 'destination-over';
      c.fillStyle = getComputedStyle(document.body).getPropertyValue('--hover'); c.beginPath();
      for (const b of p.wordBandsView([S.hover], { height: 'ink', padX: 1.2, padY: 1.2 })) c.roundRect(b.x0, b.y0, b.x1 - b.x0, b.y1 - b.y0, 1.5);
      c.fill();
      c.globalCompositeOperation = 'source-over';
    }
    hud();
    if (S.animating) draw();
  }

  // ── view: engine layout + pan/zoom on top ──
  function layoutSpec() {
    const r = stage.getBoundingClientRect(), ls = S.layout;
    return { viewportW: r.width, viewportH: r.height, padTop: ls.padTop, padBottom: ls.padBottom, padLeft: ls.padSide, padRight: ls.padSide, lineSpacing: ls.lineSpacing, fillHeight: ls.fillHeight, surahHeaderFrames: ls.surahHeaderFrames, maxAspectSlack: QVP.DEFAULTS.ASPECT_SLACK,
      reflow: S.reflow.on
        ? { zoom: S.reflow.zoom, fill: S.reflow.fill, breaks: S.reflow.breaks, gaps: S.reflow.gaps, wordGap: S.reflow.wordGap, relax: S.reflow.relax, maxStretch: S.reflow.maxStretch }
        : null };
  }
  function relayout() {
    const p = S.page; if (!p) return null;
    return p.layout(layoutSpec());
  }
  function fit(redraw = true) {
    const L = relayout(); if (!L) return;
    // the engine's fit: a border and the labels are part of the page it fits
    S.view = { scale: L.fitScale, offsetX: L.fitX, offsetY: L.fitY };
    renderer.baseKey = '';
    if (redraw) draw();
  }
  // the view the engine holds against the stage, so the page cannot leave it
  function held(view) {
    const L = S.page.currentLayout;
    return L ? engine.viewClamp(view, L.contentW, L.contentH, stage.clientWidth, stage.clientHeight) : view;
  }
  function resize() {
    const r = stage.getBoundingClientRect();
    canvas.width = Math.round(r.width * dpr); canvas.height = Math.round(r.height * dpr);
    canvas.style.width = r.width + 'px'; canvas.style.height = r.height + 'px';
    fit();
  }
  // a touch on the stage as a point of the laid-out page: the engine inverts the view
  const toView = (cx, cy) => { const q = S.page.viewToLayout(S.view, cx, cy); return [q.x, q.y]; };
  // the control has left the printed page: the engine's spec for it carries a reflow zoom. Not
  // `zoomIsZoomed`, which asks whether the reader has zoomed and so ignores a zoom of 1.02
  const reflowing = () => (S.page.zoomSpec(layoutSpec(), S.zoom).reflow?.zoom ?? 0) > 0;

  // ── page loading ──
  // A page turn keeps the size the reader chose: the engine carries the control onto the page
  // they turned to, since every page's steps are its own.
  function carryZoom() {
    if (!S.page) return;
    S.zoom = S.page.zoomCarried(layoutSpec(), S.zoom);
    S.levels = null;
    S.level = S.zoom.step + 1;
    S.reflow.on = reflowing();
    if (S.reflow.on) { S.reflow.zoom = S.zoom.zoom; $('rZoom').value = S.zoom.zoom; }
  }
  async function loadPage(n) {
    if (!src.pages.includes(n)) n = src.pages.reduce((a, b) => Math.abs(b - n) < Math.abs(a - n) ? b : a);
    let bytes, layer, page, t;
    try {
      [bytes, layer] = await Promise.all([src.page(n), src.letters(n)]);
      t = performance.now();
      page = engine.loadPage(bytes);
    } catch (e) {
      const at = EMB ? '' : dataUrl(`${pad(n)}.qvp`);
      showError(e.message.includes(at) ? `Page ${n} did not open. ${e.message}` : `Page ${n} did not open. ${at}: ${e.message}`, () => loadPage(n));
      return;
    }
    hideError();
    // the layer adds its pieces to the path table, so it goes on before the paths are built
    const attached = !!layer && page.attachLetters(layer);
    page.buildPaths();
    // whatever the page wears is here before it takes the place of the page in view, so it is
    // never drawn without it
    await addOpening(n);
    S.loadMs = performance.now() - t;
    say(`const page = engine.loadPage(bytes)   // ${pad(n)}.qvp`);
    if (layer) say(`page.attachLetters(layer)   // ${pad(n)}.qvl → ${attached}`);
    S.letters = attached; S.letterHandles = []; S.letterHit = null;
    if (S.page) S.page.free();
    S.page = page; S.n = n; S.bytes = bytes.length; S.levels = null;
    S.selWord = -1; S.selAyah = null; S.hover = -1; S.playIdx = 0; S.hlSel = S.hlAyah = S.hlSearch = S.hlPlay = 0; S.pathHandles.clear(); S.revealOn = false;
    S.themeHandle = S.tajweedHandle = S.hideHandle = S.ayahMarksHandle = 0;
    $('pageNo').value = n;
    TJ.handles = [];
    applyTheme(); applyToggles(); applyTajweed(); showTajweed();
    carryZoom();
    renderer.baseKey = '';
    applyDress(false);
    fit(false);
    showSelection(); showMeta(); runSearch(); showLetters();
    draw();
  }
  function showMeta() {
    const p = S.page, su = p.surahs(), dv = p.divisions();
    const parts = [];
    for (const s of su) parts.push(`${s.number}${s.latin ? ' ' + s.latin : ''}${s.hasSurahHeader ? ' (banner)' : ''}`);
    let t = `surahs: ${parts.join(', ')}`;
    if (dv.length) t += `\nstarts here: ${dv.map(d => `${d.division} ${d.number} at ${d.surah}:${d.ayah}`).join(', ')}`;
    if (atlas) { const j = atlas.juzOf(p.words[0].surah, p.words[0].ayah); if (j) t += `\njuz ${j} · pages ${atlas.pagesOfJuz(j).join('–')}`; }
    t += `\nayahs: ${p.ayahKeys().map(([s, a]) => `${s}:${a}`).join(' ')}`;
    $('meta').textContent = t;
  }

  // ── selection panel ──
  function showSelection() {
    const p = S.page, w = S.selWord >= 0 ? p.words[S.selWord] : null;
    const info = $('selInfo'), chips = $('selPaths'); info.innerHTML = ''; chips.innerHTML = ''; $('cropPreview').hidden = true;
    const sel = p.selection();
    if (sel.length > 1) {
      $('selWord').textContent = p.text(T.words(sel));
      info.innerHTML = `<b>selection</b><span>${sel.length} words · ${p.citation(sel)}</span><b>text</b><span class="v">${p.text(T.words(sel))}</span>`;
      return;
    }
    if (!w) {
      if (S.selAyah) {
        const [s, a] = S.selAyah, ws = p.targetWords(T.ayah(s, a)), { count, isComplete } = p.ayahWordCount(s, a);
        $('selWord').textContent = p.text(T.ayah(s, a));
        info.innerHTML = `<b>ayah</b><span>${s}:${a} · ${count} words${isComplete ? '' : ' (continues on another page)'}</span><b>label</b><span>${p.ayahLabel(p.words[ws[0]].ayahIndex)}</span>`;
      } else { $('selWord').textContent = '—'; }
      return;
    }
    $('selWord').textContent = p.text(T.word(w.index));
    const rows = [['word_key', p.wordKey(w.index)], ['line', w.line], ['text', w.text], ['text_standard', p.wordTextStandard(w.index)], ['signs', p.wordSigns(w.index).map(g => `${g.sign} ${g.kind}`).join('، ')], ['label', p.wordLabel(w.index)], ['paths', w.nPaths]];
    for (const [k, v] of rows) if (v !== undefined && v !== '') info.insertAdjacentHTML('beforeend', `<b>${k}</b><span class="${/text|signs/.test(k) ? 'v' : ''}">${v}</span>`);
    for (let i = w.firstPath; i < w.firstPath + w.nPaths; i++) {
      const kind = p.pathKind(i), mark = p.pathMark(i), nth = p.pathNthMark(i);
      const label = kind === KIND.MARK ? `${engine.markName(mark)} #${nth}` : engine.kindName(kind);
      const el = document.createElement('span');
      el.className = 'chip' + (S.pathHandles.has(i) ? ' on' : '');
      el.textContent = label; el.title = `engine path ${i} · ${engine.categoryName(p.pathCategory(i)) || 'body'}`;
      el.onclick = () => {
        if (S.pathHandles.has(i)) { p.removeStyle(S.pathHandles.get(i)); S.pathHandles.delete(i); }
        else S.pathHandles.set(i, kind === KIND.MARK && nth >= 0 ? p.style(Sel.wordMark(w.index, nth), '#ef6c00', { transitionMs: 200, layer: LAYER.TOP }) : p.style(Sel.path(i), '#ef6c00', { transitionMs: 200, layer: LAYER.TOP }));
        el.classList.toggle('on'); draw();
        if (S.pathHandles.has(i)) say(kind === KIND.MARK && nth >= 0 ? `page.style(Sel.wordMark(${w.index}, ${nth}), '#ef6c00', { transitionMs: 200 })` : `page.style(Sel.path(${i}), '#ef6c00', { transitionMs: 200 })`);
        else say('page.removeStyle(handle)');
      };
      chips.appendChild(el);
    }
  }
  function selectWord(i) {
    const p = S.page;
    S.selAyah = null; p.clearSelection();
    if (S.hlAyah) { p.removeHighlight(S.hlAyah); S.hlAyah = 0; }
    for (const h of S.pathHandles.values()) p.removeStyle(h); S.pathHandles.clear();
    if (i < 0 || i === S.selWord) { S.selWord = -1; if (S.hlSel) { p.removeHighlight(S.hlSel); S.hlSel = 0; } }
    else {
      S.selWord = i;
      const st = { mode: S.hlMode, ink: '#1a73e8', band: rgba('#1a73e8', 0.18), radius: 1.5, transitionMs: S.hlMs, layer: LAYER.SELECTION };
      if (S.hlSel) { p.moveHighlight(S.hlSel, T.word(i)); say(`page.moveHighlight(handle, T.word(${i}))   // ${p.wordKey(i)}`); }
      else { S.hlSel = p.highlight(T.word(i), st); say(`page.highlight(T.word(${i}), ${lit({ mode: st.mode, ink: st.ink, transitionMs: st.transitionMs })})   // ${p.wordKey(i)}`); }
    }
    showSelection(); draw();
  }
  function selectAyah(s, a) {
    const p = S.page;
    if (S.hlSel) { p.removeHighlight(S.hlSel); S.hlSel = 0; } S.selWord = -1; p.clearSelection();
    S.selAyah = [s, a];
    const st = { mode: S.hlMode, ink: '#0a7d32', band: rgba('#0a7d32', 0.14), radius: 1.5, transitionMs: S.hlMs, layer: LAYER.SELECTION };
    if (S.hlAyah) p.moveHighlight(S.hlAyah, T.ayah(s, a)); else S.hlAyah = p.highlight(T.ayah(s, a), st);
    say(`page.highlight(T.ayah(${s}, ${a}), ${lit({ mode: st.mode, ink: st.ink, transitionMs: st.transitionMs })})`);
    showSelection(); draw();
  }

  // ── search ──
  function runSearch() {
    const p = S.page, q = $('q').value.trim(), box = $('results'); box.innerHTML = '';
    if (S.hlSearch) { p.removeHighlight(S.hlSearch); S.hlSearch = 0; }
    if (!q) { draw(); return; }
    const m = p.search(q, { mode: $('qmode').value });
    say(`page.search('${q}', { mode: '${$('qmode').value}' })   // ${m.length} match${m.length === 1 ? '' : 'es'}`);
    if (m.length) S.hlSearch = p.highlight(T.words(m.map(x => x.word)), { mode: 'both', ink: '#c62828', band: rgba('#c62828', 0.12), height: 'ink', padY: 1, radius: 1, transitionMs: S.hlMs });
    box.innerHTML = m.length ? m.map(x => `<div data-w="${x.word}">${p.wordTextStandard(x.word)} <span class="hint">${x.wordKey}${x.isLooseMatch ? ' ~' : ''}</span></div>`).join('') : `<div class="hint">no match on this page${atlas ? ' — try the goto box for surah names' : ''}</div>`;
    box.querySelectorAll('[data-w]').forEach(el => el.onclick = () => selectWord(+el.dataset.w));
    draw();
  }
  $('q').oninput = runSearch; $('qmode').onchange = runSearch;

  // ── goto: ayah key / surah name / juz ──
  $('goto').onchange = async e => {
    const v = e.target.value.trim(); if (!v || !atlas) return;
    let m;
    if ((m = /^(\d+):(\d+)/.exec(v))) { const pg = atlas.pageOf(+m[1], +m[2]); if (pg) { await loadPage(pg); const ws = S.page.targetWords(T.ayah(+m[1], +m[2])); if (ws.length) selectAyah(+m[1], +m[2]); } return; }
    if ((m = /^juz\s*(\d+)/i.exec(v))) { const j = atlas.juz(+m[1]); if (j) await loadPage(j.page); return; }
    const su = atlas.searchSurahs(v); if (su.length) await loadPage(su[0].page);
  };

  // ── pointer: tap, drag-select, pan, pinch ──
  let drag = null, pinch = null, moved = false, selecting = null;
  const pts = new Map();
  stage.addEventListener('pointerdown', e => {
    try { stage.setPointerCapture(e.pointerId); } catch (_) {}
    pts.set(e.pointerId, [e.clientX, e.clientY]); moved = false;
    const r = stage.getBoundingClientRect(), [x, y] = toView(e.clientX - r.left, e.clientY - r.top);
    const h = S.page.hitTestView(x, y, { maxDistance: 6 });
    if (pts.size === 1) {
      drag = { x: e.clientX, y: e.clientY, offsetX: S.view.offsetX, offsetY: S.view.offsetY };
      const words = !(S.letters && S.tap !== 'word');
      selecting = words && h && h.word >= 0 && (e.shiftKey || e.pointerType !== 'touch') ? { anchor: h.word, active: false } : null;
    }
    // The pinch is measured from where it began: the control, the view and the focal point then,
    // and the fingers' distance. `base` is the view the engine works from under the reflowing
    // controls: the view the last frame returned, before the drift.
    if (pts.size === 2) {
      const [a, b] = [...pts.values()];
      pinch = { zoom: S.zoom, d: Math.hypot(a[0] - b[0], a[1] - b[1]), view: S.view, base: S.view, fx: (a[0] + b[0]) / 2 - r.left, fy: (a[1] + b[1]) / 2 - r.top };
      drag = null; selecting = null;
    }
  });
  stage.addEventListener('pointermove', e => {
    const r = stage.getBoundingClientRect();
    if (pts.has(e.pointerId)) pts.set(e.pointerId, [e.clientX, e.clientY]);
    if (pinch && pts.size === 2) {
      // the engine owns the whole pinch: which step it lands on, when it commits, and what
      // holds the reader's place when the page reflows under the fingers
      const [a, b] = [...pts.values()]; const d = Math.hypot(a[0] - b[0], a[1] - b[1]);
      // `pinch.zoom` and the focal point stay where the gesture began, and the factor is the
      // whole gesture's: a slow pinch walks the steps one at a time instead of running away.
      // The magnifying glass zooms the view the pinch began on. The reflowing controls take the
      // view the last frame returned, since a step committed earlier in this gesture moved the
      // page and the engine finds the word under the fingers on the layout it has now.
      const from = pinch.zoom.mode === 'magnify' ? pinch.view : pinch.base;
      const c = S.page.zoomPinch(layoutSpec(), pinch.zoom, from, d / pinch.d, pinch.fx, pinch.fy);
      pinch.base = c.view;
      // the fingers' drift since the pinch began pans the page, and the engine holds it
      // against the viewport
      const v = engine.viewPan(c.view, (a[0] + b[0]) / 2 - r.left - pinch.fx, (a[1] + b[1]) / 2 - r.top - pinch.fy);
      S.view = held(v);
      if (c.relaid) { S.zoom = c.zoom; syncZoomUI(); }
      moved = true; draw(); return;
    }
    const [x, y] = toView(e.clientX - r.left, e.clientY - r.top);
    if (drag && selecting) {
      const dx = e.clientX - drag.x, dy = e.clientY - drag.y;
      if (!selecting.active && Math.hypot(dx, dy) > 4) { selecting.active = true; stage.classList.add('selecting'); if (S.hlSel) { S.page.removeHighlight(S.hlSel); S.hlSel = 0; } S.selWord = -1; S.selAyah = null; if (S.hlAyah) { S.page.removeHighlight(S.hlAyah); S.hlAyah = 0; } }
      if (selecting.active) {
        const h = S.page.hitTestView(x, y, {});
        if (h && h.word >= 0) {
          S.page.select(selecting.anchor, h.word);
          const ws = S.page.selection();
          if (S.hlSel) S.page.moveHighlight(S.hlSel, T.words(ws)); else S.hlSel = S.page.highlight(T.words(ws), { mode: 'band', band: QVP.DEFAULTS.SELECTION_BAND, padX: QVP.DEFAULTS.SELECTION_PAD_X, transitionMs: 0, layer: LAYER.SELECTION });
          moved = true; draw();
        }
        return;
      }
    }
    if (drag) {
      const dx = e.clientX - drag.x, dy = e.clientY - drag.y;
      if (Math.hypot(dx, dy) > 3) {
        moved = true; stage.classList.add('dragging');
        // the engine says whether this page has sideways travel to spend, or whether the drag
        // belongs to a page turn
        const L = S.page.currentLayout;
        const turns = S.page.sidewaysDrag(S.zoom, S.view, L ? L.fitScale : 0) === 'turnPage';
        const v = engine.viewPan({ ...S.view, offsetX: drag.offsetX, offsetY: drag.offsetY }, turns ? 0 : dx, dy);
        // the engine holds the page against the viewport, so no drag opens a blank strip beside it
        S.view = held(v);
        draw();
      }
      return;
    }
    const t = performance.now(); const h = S.page.hitTestView(x, y, { maxDistance: 4 }); S.lastHitUs = (performance.now() - t) * 1000;
    const hw = h ? h.word : -1;
    if (hw !== S.hover) { S.hover = hw; stage.style.cursor = hw >= 0 || (h && h.decoration >= 0) ? 'pointer' : 'grab'; draw(); }
  });
  const up = e => {
    pts.delete(e.pointerId);
    if (pts.size < 2) pinch = null;
    if (pts.size === 0) {
      stage.classList.remove('dragging'); stage.classList.remove('selecting');
      if (selecting && selecting.active) { showSelection(); selecting = null; drag = null; return; }
      if (drag && moved) {
        const L = S.page.currentLayout;
        if (S.page.sidewaysDrag(S.zoom, S.view, L ? L.fitScale : 0) === 'turnPage') {
          const dx = e.clientX - drag.x, dy = e.clientY - drag.y;
          const pages = engine.swipePages(dx, dy);
          if (pages) { const i = src.pages.indexOf(S.n); loadPage(src.pages[Math.min(src.pages.length - 1, Math.max(0, i + pages))]); drag = null; return; }
        }
      }
      if (drag && !moved) {
        const r = stage.getBoundingClientRect(); const [x, y] = toView(e.clientX - r.left, e.clientY - r.top);
        if (S.letters && S.tap !== 'word') { letterTap(x, y); drag = null; selecting = null; return; }
        const t = performance.now(); const h = S.page.hitTestView(x, y, { maxDistance: 6 }); S.lastHitUs = (performance.now() - t) * 1000;
        if (h && h.word >= 0) selectWord(h.word);
        else if (h && h.decoration >= 0) { const d = S.page.decorations[h.decoration]; if (d.ayah) selectAyah(d.surah, d.ayah); }
        else selectWord(-1);
      }
      drag = null; selecting = null;
    }
  };
  stage.addEventListener('pointerup', up); stage.addEventListener('pointercancel', up);
  stage.addEventListener('lostpointercapture', e => pts.delete(e.pointerId));
  stage.addEventListener('wheel', e => {
    e.preventDefault(); const r = stage.getBoundingClientRect();
    const k = Math.exp(-e.deltaY * 0.0015);
    const c = S.page.zoomPinch(layoutSpec(), S.zoom, S.view, k, e.clientX - r.left, e.clientY - r.top);
    S.view = c.view;
    if (c.relaid) { S.zoom = c.zoom; syncZoomUI(); }
    draw();
  }, { passive: false });
  stage.addEventListener('dblclick', () => fit());

  // ── copy / crop ──
  $('copy').onclick = async () => {
    const p = S.page; let text;
    if (p.selection().length) text = p.selectionText({ citation: true });
    else if (S.selAyah) text = `${p.text(T.ayah(...S.selAyah))} (${S.selAyah[0]}:${S.selAyah[1]})`;
    else if (S.selWord >= 0) text = `${p.text(T.word(S.selWord))} (${p.citation([S.selWord])})`;
    else return;
    try { await navigator.clipboard.writeText(text); $('copied').textContent = 'copied'; } catch { $('copied').textContent = text; }
    setTimeout(() => $('copied').textContent = '', 1500);
  };
  $('cropBtn').onclick = () => {
    const p = S.page, sel = p.selection();
    const target = sel.length ? T.words(sel) : S.selAyah ? T.ayah(...S.selAyah) : S.selWord >= 0 ? T.word(S.selWord) : null;
    if (!target) return;
    const svg = p.cropSvg(target, { pad: 3, keepAyahMarks: true, background: getComputedStyle(document.body).getPropertyValue('--paper').trim() });
    say(`const svg = page.cropSvg(${lit(target).replace(/^\{ (.+) \}$/, '{ $1 }')}, { pad: 3, keepAyahMarks: true })   // ${svg.length} bytes`);
    const img = $('cropPreview'); img.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg); img.hidden = false;
  };

  // ── highlights options / follow words ──
  $('hlMode').onchange = e => { S.hlMode = e.target.value; if (S.selWord >= 0) { const i = S.selWord; S.selWord = -1; selectWord(i); } };
  $('hlMs').oninput = e => { S.hlMs = +e.target.value; $('hlMsVal').textContent = S.hlMs + ' ms'; };
  let timer = 0;
  function stopPlay() { S.playing = false; clearInterval(timer); timer = 0; $('play').classList.remove('on'); $('play').textContent = '▶ Follow words'; if (S.hlPlay) { S.page.removeHighlight(S.hlPlay); S.hlPlay = 0; } draw(); }
  $('play').onclick = () => {
    if (S.playing) { stopPlay(); return; }
    S.playing = true; $('play').classList.add('on'); $('play').textContent = '■ Stop';
    S.playIdx = S.selWord >= 0 ? S.selWord : 0;
    const st = { mode: S.hlMode, ink: '#d81b60', band: rgba('#d81b60', 0.14), radius: 1.5, transitionMs: S.hlMs };
    S.hlPlay = S.page.highlight(T.word(S.playIdx), st);
    timer = setInterval(async () => {
      S.playIdx++;
      if (S.playIdx >= S.page.nWords) { const next = src.pages[src.pages.indexOf(S.n) + 1]; if (next) { await loadPage(next); S.playing = true; $('play').classList.add('on'); $('play').textContent = '■ Stop'; S.playIdx = 0; S.hlPlay = S.page.highlight(T.word(0), st); } else stopPlay(); return; }
      S.page.moveHighlight(S.hlPlay, T.word(S.playIdx)); draw();
    }, 320);
    draw();
  };

  // ── styling toggles (each is one engine handle) ──
  // ── tajweed: the colours of a printed mushaf, one scheme at a time; the letter layer is needed ──
  const TAJWEED_SCHEMES = ['dar-al-maarifa', 'dar-al-maarifa-tahfeez', 'lafz-e-noor', 'tajweed-quran-16-line', 'qurancom'];
  const TJ = { scheme: null, id: '', off: new Set(), handles: [] };
  async function useTajweed(id) {
    const bytes = await src.tajweed(id);
    if (TJ.scheme) { for (const h of TJ.handles) S.page?.removeStyle(h); TJ.handles = []; TJ.scheme.free(); TJ.scheme = null; }
    TJ.id = id; TJ.off.clear();
    if (bytes) { TJ.scheme = engine.loadTajweed(bytes); say(`const tajweed = engine.loadTajweed(bytes)   // ${id}.qtd, ${TJ.scheme.classCount} classes`); }
    showTajweed(); applyTajweed();
  }
  function applyTajweed() {
    const p = S.page; if (!p) return;
    for (const h of TJ.handles) p.removeStyle(h);
    TJ.handles = [];
    if (!TJ.scheme || !S.letters || !$('tajweedOn').classList.contains('on')) { draw(); return; }
    if (!TJ.off.size) { const h = p.styleTajweed(TJ.scheme, { transitionMs: 200 }); if (h) TJ.handles.push(h); }
    else TJ.scheme.header.legend.forEach((e, i) => { if (!TJ.off.has(i)) for (const c of e.classes) { const h = p.styleTajweed(TJ.scheme, { classIndex: c, transitionMs: 200 }); if (h) TJ.handles.push(h); } });
    draw();
  }
  function showTajweed() {
    const lg = $('tajweedLegend'); lg.textContent = '';
    const s = TJ.scheme;
    $('tajweedOn').disabled = !s;
    $('tajweedNote').textContent = !s ? (EMB ? `no ${TJ.id}.qtd in this build` : `no scheme file (${tajweedUrl(TJ.id)})`) : !S.letters ? 'no letter layer for this page' : `${s.header.name.en} · ${s.classCount} classes · tap a letter to see its ruling`;
    if (!s) return;
    s.header.legend.forEach((e, i) => {
      const b = document.createElement('button'); b.className = TJ.off.has(i) ? '' : 'on';
      b.innerHTML = `<i class="sw" style="background:${e.color}"></i>`; b.append(e.label.en || e.label.ar);
      b.onclick = () => { TJ.off.has(i) ? TJ.off.delete(i) : TJ.off.add(i); b.classList.toggle('on'); applyTajweed(); say(TJ.off.size ? `page.styleTajweed(tajweed, { classIndex: ${e.classes.join(' | ')} })   // one call for each class shown` : 'page.styleTajweed(tajweed)'); };
      lg.append(b);
    });
  }
  for (const id of TAJWEED_SCHEMES) { const o = document.createElement('option'); o.value = o.textContent = id; $('tajweedScheme').append(o); }
  $('tajweedScheme').onchange = e => useTajweed(e.target.value);
  $('tajweedOn').onclick = () => { const on = $('tajweedOn').classList.toggle('on'); applyTajweed(); say(on ? 'page.styleTajweed(tajweed, { transitionMs: 200 })' : 'page.removeStyle(handle)'); };

  function applyToggles() {
    const p = S.page;
    if (S.tajweedHandle) { p.removeStyle(S.tajweedHandle); S.tajweedHandle = 0; }
    if ($('tajweed').classList.contains('on')) S.tajweedHandle = p.theme({ marks: {}, transitionMs: 200, diacritics: PALETTE[CATEGORY.HARAKAH], dots: PALETTE[CATEGORY.LETTER_DOT], waqf: PALETTE[CATEGORY.WAQF], sifr: PALETTE[CATEGORY.DABT] });
    if (S.hideHandle) { p.removeStyle(S.hideHandle); S.hideHandle = 0; }
    if ($('hideMarks').classList.contains('on')) S.hideHandle = p.hide(Sel.kind(KIND.MARK));
    if (S.ayahMarksHandle) { p.removeStyle(S.ayahMarksHandle); S.ayahMarksHandle = 0; }
    if ($('ayahMarks').classList.contains('on')) S.ayahMarksHandle = p.style(Sel.decoration(DECORATION.AYAH_MARK), '#b8860b', { transitionMs: 300, layer: LAYER.THEME + 1 });
    draw();
  }
  const TOGGLE_CALLS = {
    tajweed: `page.theme({ diacritics: '${PALETTE[CATEGORY.HARAKAH]}', dots: '${PALETTE[CATEGORY.LETTER_DOT]}', waqf: '${PALETTE[CATEGORY.WAQF]}', sifr: '${PALETTE[CATEGORY.DABT]}', transitionMs: 200 })`,
    hideMarks: 'page.hide(Sel.kind(KIND.MARK))',
    ayahMarks: "page.style(Sel.decoration(DECORATION.AYAH_MARK), '#b8860b', { transitionMs: 300 })",
  };
  for (const id of ['tajweed', 'hideMarks', 'ayahMarks']) $(id).onclick = () => { const on = $(id).classList.toggle('on'); applyToggles(); say(on ? TOGGLE_CALLS[id] : 'page.removeStyle(handle)'); };
  $('clear').onclick = () => { for (const id of ['tajweed', 'hideMarks', 'ayahMarks']) $(id).classList.remove('on'); S.page.clearStyles(); S.page.clearHighlights(); S.page.removeMask(); S.page.revealStop(); S.page.clearSelection(); S.hlSel = S.hlAyah = S.hlSearch = S.hlPlay = 0; S.themeHandle = S.tajweedHandle = S.hideHandle = S.ayahMarksHandle = 0; S.pathHandles.clear(); S.selWord = -1; S.selAyah = null; S.revealOn = false; $('revealMode').classList.remove('on'); $('revealPos').disabled = true; $('q').value = ''; $('results').innerHTML = ''; S.letterHandles = []; S.letterHit = null; TJ.handles = []; $('tajweedOn').classList.remove('on'); stopPlay(); applyTheme(); showSelection(); showLetters(); draw(); say('page.clearStyles(); page.clearHighlights(); page.removeMask(); page.revealStop(); page.clearSelection()'); };
  function applyTheme() {
    const p = S.page; if (!p) return;
    document.body.setAttribute('data-qvp-theme', S.theme);
    p.setDefaultColor($('ink').value);
    renderer.baseKey = '';
    // the designs have colours for a dark page and for a light one
    if (p.dressInfo()) applyDress(); else draw();
  }
  $('ink').oninput = applyTheme;
  $('theme').onchange = e => { S.theme = e.target.value; $('ink').value = INK[S.theme]; applyTheme(); themeToggleLabel(); };
  // one click between dark and light; the select keeps sepia
  function themeToggleLabel() { $('themeToggle').textContent = S.theme === 'dark' ? 'light' : 'dark'; }
  $('themeToggle').onclick = () => { S.theme = S.theme === 'dark' ? 'light' : 'dark'; $('theme').value = S.theme; $('ink').value = INK[S.theme]; applyTheme(); themeToggleLabel(); };
  $('legend').innerHTML = Object.entries(PALETTE).slice(0, 5).map(([c, col]) => `<span class="hint"><i class="sw" style="background:${col}"></i>${engine.categoryName(+c)}</span>`).join('');

  // ── memorisation ──
  $('maskAyah').onclick = () => { const p = S.page; const t = S.selAyah ? T.ayah(...S.selAyah) : S.selWord >= 0 ? T.ayah(p.words[S.selWord].surah, p.words[S.selWord].ayah) : T.page(); p.maskOptions({ blockColor: getComputedStyle(document.body).getPropertyValue('--line').trim() }); p.mask(t, $('maskMode').value); draw(); say(`page.mask(${lit(t)}, '${$('maskMode').value}')`); };
  $('unmaskNext').onclick = () => { S.page.unmaskNext(1); draw(); say('page.unmaskNext(1)'); };
  $('maskBack').onclick = () => { S.page.maskBack(1); draw(); say('page.maskBack(1)'); };
  $('removeMask').onclick = () => { S.page.removeMask(); draw(); say('page.removeMask()'); };
  $('revealMode').onclick = () => {
    const p = S.page; S.revealOn = !S.revealOn; $('revealMode').classList.toggle('on', S.revealOn);
    if (S.revealOn) { const steps = p.revealStart({ lit: 2, grey: S.theme === 'dark' ? '#4a4f57' : '#c9c4b8', ink: $('ink').value, transitionMs: 150 }); const r = $('revealPos'); r.max = steps - 1; r.value = -1; r.disabled = steps < 2; $('revealVal').textContent = `−/${steps}`; say(`page.revealStart({ lit: 2, transitionMs: 150 })   // ${steps} steps`); }
    else { p.revealStop(); $('revealPos').disabled = true; $('revealVal').textContent = ''; say('page.revealStop()'); }
    draw();
  };
  $('revealPos').oninput = e => { S.page.revealGoto(+e.target.value); say(`page.revealGoto(${+e.target.value})`); $('revealVal').textContent = `${+e.target.value + 1}/${S.page.revealStepCount()}`; draw(); };

  // ── layout ──
  // the layout call as source: only what the reader changed from the defaults
  const sayLayout = () => {
    const ls = S.layout, r = S.reflow, spec = { viewportW: Math.round(stage.clientWidth), viewportH: Math.round(stage.clientHeight), padTop: ls.padTop, padBottom: ls.padBottom };
    if (ls.fillHeight) spec.fillHeight = true; else if (ls.lineSpacing !== 1) spec.lineSpacing = +ls.lineSpacing.toFixed(2);
    if (!ls.surahHeaderFrames) spec.surahHeaderFrames = false;
    if (r.on) spec.reflow = { zoom: +r.zoom.toFixed(2), fill: r.fill, breaks: r.breaks, gaps: r.gaps, wordGap: r.wordGap, relax: r.relax, maxStretch: r.maxStretch };
    const L = S.page && S.page.currentLayout;
    say(`page.layout(${lit(spec)})${L && L.reflowed ? `   // ${L.rows} rows` : ''}`);
  };
  const relayoutUI = () => { $('spacingVal').textContent = '×' + S.layout.lineSpacing.toFixed(2); fit(); sayLayout(); };
  $('spacing').oninput = e => { S.layout.lineSpacing = +e.target.value; S.layout.fillHeight = false; $('fillH').classList.remove('on'); relayoutUI(); };
  $('fillH').onclick = () => { S.layout.fillHeight = !S.layout.fillHeight; $('fillH').classList.toggle('on', S.layout.fillHeight); relayoutUI(); };
  $('surahHeaderFrames').onclick = () => { S.layout.surahHeaderFrames = !S.layout.surahHeaderFrames; $('surahHeaderFrames').classList.toggle('on', S.layout.surahHeaderFrames); relayoutUI(); };
  $('fitGap').onclick = () => { const p = S.page, r = stage.getBoundingClientRect(); S.layout.fillHeight = false; $('fillH').classList.remove('on'); S.layout.lineSpacing = p.layoutLineSpacingToFill(layoutSpec()); $('spacing').value = S.layout.lineSpacing; relayoutUI(); };
  $('padTop').oninput = e => { S.layout.padTop = +e.target.value; $('padTopVal').textContent = e.target.value; relayoutUI(); };
  $('padBottom').oninput = e => { S.layout.padBottom = +e.target.value; $('padBottomVal').textContent = e.target.value; relayoutUI(); };

  // ── reflow ──
  // the labels only: what a pinch needs, because the engine has already placed the view and a
  // refit would throw that away
  const reflowReadout = (relaid = true) => {
    clampReflowZoom();
    $('reflow').classList.toggle('on', S.reflow.on);
    $('rZoomVal').textContent = '×' + S.reflow.zoom.toFixed(2);
    $('rGapVal').textContent = '×' + S.reflow.wordGap.toFixed(2);
    $('rRelaxVal').textContent = (100 * S.reflow.relax).toFixed(0) + '%';
    $('rStretchVal').textContent = '×' + S.reflow.maxStretch.toFixed(1);
    if (relaid) fit(); else relayout();
    const L = S.page && S.page.currentLayout;
    $('reflowRows').textContent = L && L.reflowed ? `${L.rows} rows · ${Math.round(L.contentH)} px tall · max zoom ×${(+$('rZoom').max).toFixed(2)}` : 'off · as printed';
    for (let n = 1; n <= 4; n++) $('lv' + n).classList.toggle('on', (S.level || (S.reflow.on ? 0 : 1)) === n);
    const lv = levels();
    $('lvlVal').textContent = lv.length ? lv.map(z => '×' + z.toFixed(2)).join(' · ') : '';
    $('zoomVal').textContent = `${$('zMode').value === 'stepped' ? 'step ' + S.zoom.step : ''} ×${S.zoom.zoom.toFixed(2)}`;
  };
  const reflowUI = () => { reflowReadout(true); sayLayout(); };
  $('reflow').onclick = () => { S.reflow.on = !S.reflow.on; reflowUI(); };
  // the engine says how far this page can zoom before a word outgrows its row
  const clampReflowZoom = () => {
    const max = S.page ? S.page.reflowMaxZoom(layoutSpec()) : 4;
    $('rZoom').max = Math.min(4, Math.max(1, max)).toFixed(2);
    if (S.reflow.zoom > +$('rZoom').max) { S.reflow.zoom = +$('rZoom').max; $('rZoom').value = S.reflow.zoom; }
  };
  $('rZoom').oninput = e => { S.reflow.zoom = +e.target.value; S.level = 0; S.reflow.on = true; S.zoom = { ...S.zoom, zoom: +e.target.value }; reflowUI(); };
  $('zMode').onchange = e => { S.zoom = S.page.zoomMode(layoutSpec(), S.zoom, e.target.value); syncZoomUI(); };
  // The zoom steps this page offers, from the engine: level 1 is the printed page, the rest
  // are the zooms whose rows come out best near each nominal size.
  const levels = () => (S.levels = S.levels || (S.page ? S.page.zoomSteps(layoutSpec()) : []));
  const setLevel = n => {
    S.level = n;
    const c = S.page.zoomToStep(layoutSpec(), S.zoom, n - 1, S.view);
    S.zoom = c.zoom; S.view = c.view;
    syncZoomUI();
    say(`page.zoomToStep(spec, zoom, ${n - 1}, view)   // ×${c.zoom.zoom.toFixed(2)}`);
  };
  // The control owns the zoom; the sliders own everything else about a reflowed row. This
  // keeps the two in step, so the readout and the zoom slider follow a pinch.
  function syncZoomUI() {
    S.level = S.zoom.step + 1;
    S.reflow.on = reflowing();
    if (S.reflow.on) { S.reflow.zoom = S.zoom.zoom; $('rZoom').value = S.zoom.zoom; }
    reflowReadout(false);
    draw();
  }
  for (let n = 1; n <= 4; n++) $('lv' + n).onclick = () => setLevel(n);
  $('rGap').oninput = e => { S.reflow.wordGap = +e.target.value; S.reflow.on = true; reflowUI(); };
  $('rFill').onchange = e => { S.reflow.fill = e.target.value; S.reflow.on = true; reflowUI(); };
  $('rGaps').onchange = e => { S.reflow.gaps = e.target.value; S.reflow.on = true; reflowUI(); };
  $('rBreaks').onchange = e => { S.reflow.breaks = e.target.value; S.reflow.on = true; reflowUI(); };
  // the sliders start at the engine's defaults, from the state, so no number lives in the HTML
  $('rRelax').value = S.reflow.relax; $('rStretch').value = S.reflow.maxStretch;
  $('rRelax').oninput = e => { S.reflow.relax = +e.target.value; S.reflow.on = true; reflowUI(); };
  $('rStretch').oninput = e => { S.reflow.maxStretch = +e.target.value; S.reflow.on = true; reflowUI(); };

  // ── navigation ──
  $('prev').onclick = () => loadPage(src.pages[Math.max(0, src.pages.indexOf(S.n) - 1)]);
  $('next').onclick = () => loadPage(src.pages[Math.min(src.pages.length - 1, src.pages.indexOf(S.n) + 1)]);
  $('pageNo').onchange = e => loadPage(+e.target.value);
  $('fit').onclick = () => fit();
  $('pageMax').textContent = src.pages[src.pages.length - 1];
  window.addEventListener('keydown', e => { if (e.target.tagName === 'INPUT') return; if (e.key === 'ArrowLeft') $('next').click(); if (e.key === 'ArrowRight') $('prev').click(); });

  function hud() {
    const p = S.page, s = renderer.stats, L = p.currentLayout;
    $('hud').textContent =
      `wasm engine   ${(wasmBytes.length / 1024).toFixed(0)} KB, init ${wasmMs.toFixed(1)} ms${atlas ? ' · atlas loaded' : ''}\n` +
      `page ${pad(S.n)}      ${(S.bytes / 1024).toFixed(0)} KB, load+decode ${S.loadMs.toFixed(2)} ms\n` +
      `content       ${p.nWords} words · ${p.nPaths} paths · ${p.nAyahs} ayah parts · ${p.nLines} lines\n` +
      `base layer    ${s.basePaths} paths in ${s.baseMs.toFixed(2)} ms (cached)\n` +
      `overlay       ${s.overlayPaths} styled paths + ${s.bands} band boxes in ${s.overlayMs.toFixed(2)} ms\n` +
      `hit-test      ${S.lastHitUs.toFixed(1)} µs (gap-aware, wasm)\n` +
      `styles        ${p.styleHandles().length} handles · ${p.highlightHandles().length} highlights${S.animating ? ' · animating' : ''}\n` +
      `reflow        ${S.reflow.on ? `on · zoom ×${S.reflow.zoom.toFixed(2)} · ${S.reflow.fill} · ${S.reflow.breaks} breaks · ${S.reflow.gaps} gaps ×${S.reflow.wordGap.toFixed(2)} · relax ${(100 * S.reflow.relax).toFixed(0)}% · gap cap ×${S.reflow.maxStretch.toFixed(1)} · ${L ? L.rows : 0} rows` : 'off (as printed)'}\n` +
      `layout        ${S.layout.fillHeight ? 'fill height' : 'spacing ×' + S.layout.lineSpacing.toFixed(2)} · lineSpacing ${(L ? L.lineSpacing : 0).toFixed(1)} u · pad ${S.layout.padTop}/${S.layout.padBottom}\n` +
      `zoom          ${(S.view.scale * (L ? L.scale : 1) * dpr).toFixed(2)}× device px per unit`;
  }

  // ── dress: another mushaf's ornaments. The engine places everything; this panel only
  // says which ornaments, and the readout is the engine's. ──
  // pages 1 and 2 wear the decorated frame of the worn style, a large file of its own that is
  // read the first time one of them shows. It joins the set, and the page takes it when dressed.
  async function addOpening(n = S.n) {
    openingNote = '';
    if (!ornaments || n > 2 || S.dress.pageFrame === null) return;
    const style = ornaments.list[S.dress.pageFrame].style;
    if (!openings.has(style)) {
      openings.set(style, (async () => {
        const set = ornaments, bytes = await src.opening(style);
        if (!bytes) return `no decorated frame for pages 1 and 2 in this build (opening-${style}.qvo)`;
        set.add(bytes);
        return '';
      })());
    }
    try { openingNote = await openings.get(style); }
    catch (e) {
      openings.delete(style);   // asked again the next time one of the two pages shows
      openingNote = `The decorated frame of pages 1 and 2 did not load, so the page wears the ordinary border. ${e.message}`;
      console.error(openingNote);
    }
  }
  function sayDressNotice() {
    const failed = openingNote.startsWith('The decorated') && S.n <= 2 && S.dress.pageFrame !== null;
    $('dressNotice').textContent = failed ? openingNote : '';
    $('dressNotice').hidden = !failed;
  }
  async function applyDressNow() { await addOpening(); applyDress(); }
  function applyDress(redraw = true) {
    const p = S.page; if (!p) return;
    const d = S.dress;
    const kinds = [d.ayahMark, d.surahHeader, d.pageFrame];
    if (!ornaments || (kinds.every(i => i === null) && !d.labels.length)) {
      p.undress();
      $('dressInfo').textContent = ornaments ? 'as printed' : ornamentsMissing;
    } else {
      const info = p.dress(ornaments, { ...d, dark: S.theme === 'dark' });
      const shown = { ayahMark: d.ayahMark, surahHeader: d.surahHeader, pageFrame: d.pageFrame, marginFrame: d.marginFrame, labels: d.labels, gap: d.gap };
      if (S.theme === 'dark') shown.dark = true;
      say(`page.dress(ornaments, ${lit(shown)})`);
      const chosen = [...kinds, d.marginFrame, info && info.lettering].filter(i => i !== null).map(i => ornaments.list[i]);
      $('dressInfo').textContent = info
        ? `${info.ayahMarks} medallions · ${info.surahHeaders} bands · ` +
          (info.pageFrame === null ? 'no border' : `${info.frameRepeats} border repeats`) +
          ` · ${info.labels} labels\nviewBox ${info.viewBox.map(v => v.toFixed(1)).join(' ')}` +
          chosen.map(o => `\n${o.style} ${o.kind}: ${o.licence.id || 'licence unstated'}, ${o.licence.status}, redistributable: ${o.licence.redistributable}`).join('')
        : 'the engine refused that dress';
      if (openingNote && S.n <= 2) $('dressInfo').textContent += '\n' + openingNote;
    }
    sayDressNotice();
    renderer.baseKey = '';   // the dress hid or restored printed ink
    fit(redraw);
  }
  function dressSwatches() {
    const host = $('dressParts');
    host.innerHTML = '';
    if (!ornaments) return;
    // the colours of a margin frame show when the page has the labels it goes around
    const marginFrame = S.dress.labels.includes('margin_mark') ? S.dress.marginFrame : null;
    for (const i of [S.dress.ayahMark, S.dress.surahHeader, S.dress.pageFrame, marginFrame]) {
      if (i === null) continue;
      const o = ornaments.list[i];
      // a kind drawn as line art has one ink, so it gets one swatch: the page's ink, until the
      // reader gives the pen another colour
      const parts = S.dress.lineArt.includes(o.kind) ? o.parts.filter(x => x.name === 'line') : o.parts.filter(x => (x.color & 255) !== 0);
      for (const part of parts) {
        const wrap = document.createElement('label');
        wrap.className = 'hint';
        const set = S.dress.colors.find(c => c[0] === i && c[1] === part.index);
        const own = '#' + (part.color >>> 8).toString(16).padStart(6, '0');
        const input = document.createElement('input');
        input.type = 'color';
        input.value = set ? set[2] : own;
        wrap.append(input, ` ${o.kind.replace('_', ' ')} ${part.name}`);
        input.onchange = e => { S.dress.colors = S.dress.colors.filter(c => !(c[0] === i && c[1] === part.index)); S.dress.colors.push([i, part.index, e.target.value]); applyDress(); };
        host.append(wrap);
      }
    }
  }
  // an <option> built from data, which is text and never markup
  function option(value, text) {
    const el = document.createElement('option');
    el.value = value;
    el.textContent = text;
    return el;
  }
  const KIND_PICKERS = [['dressMark', 'ayah_mark', 'ayahMark'], ['dressHeader', 'surah_header', 'surahHeader'], ['dressFrame', 'page_frame', 'pageFrame'], ['dressMarginFrame', 'margin_frame', 'marginFrame']];
  // the mushaf picker shows the style the four kinds agree on, or "mixed"
  function showDressStyle() {
    const sel = $('dressStyle');
    const chosen = KIND_PICKERS.map(([, , key]) => S.dress[key] === null ? null : ornaments.list[S.dress[key]].style);
    const same = chosen.every(s => s === chosen[0]);
    if (same) { sel.value = chosen[0] || ''; sel.querySelector('[value="mixed"]')?.remove(); }
    else { if (!sel.querySelector('[value="mixed"]')) sel.append(option('mixed', 'mixed')); sel.value = 'mixed'; }
  }
  // what the labels are drawn in: the lettering printed with the border, or the reader's choice
  const LABEL_BOXES = [['labelSurahName', 'surah_name'], ['labelSurahNumber', 'surah_number'], ['labelJuz', 'juz'], ['labelPageNumber', 'page_number'], ['labelMarginMark', 'margin_mark']];
  // the medallion slider shows the design's own size until the reader moves it
  function showMarkScale() {
    if (S.dress.ayahMarkScale > 0) return;
    const o = S.dress.ayahMark === null ? null : ornaments.list[S.dress.ayahMark];
    const own = o && o.lineage === 'scan' ? QVP.DEFAULTS.AYAH_MARK_SCALE_SCAN : 1;
    $('dressMarkScale').value = own; $('dressMarkScaleVal').textContent = '×' + own.toFixed(2) + ' (design)';
  }
  // the style of the chosen mushaf is what the page wears until the reader says otherwise
  function chooseStyle(style) {
    const s = style && ornaments ? ornaments.styles().find(x => x.style === style) : null;
    for (const [id, , key] of KIND_PICKERS) { const o = s ? s[key] : null; S.dress[key] = o ? o.index : null; $(id).value = o ? String(o.index) : ''; }
    S.dress.lettering = null; S.dress.colors = []; S.dress.ayahMarkScale = 0;
    if (ornaments) { showDressStyle(); showMarkScale(); }
    dressSwatches();
  }
  function wornByDefault() {
    chooseStyle(ornaments?.find('page_frame', mushaf)?.style ?? '');
  }
  function fillDressPickers() {
    const all = ['dressStyle', 'dressLettering', ...KIND_PICKERS.map(k => k[0])];
    for (const id of all) while ($(id).options.length > 1) $(id).remove(1);
    for (const id of [...all, ...LABEL_BOXES.map(b => b[0])]) $(id).disabled = !ornaments;
    if (!ornaments) return;
    // presets: every mushaf that has a page border, with what else the set has of it
    const sel = $('dressStyle');
    for (const s of ornaments.styles().filter(s => s.pageFrame)) sel.append(option(s.style, s.style + (s.riwayah ? ', ' + s.riwayah : '')));
    sel.onchange = e => { if (e.target.value !== 'mixed') { chooseStyle(e.target.value); applyDressNow(); } };
    const letterSel = $('dressLettering');
    for (const o of ornaments.ofKind('lettering')) letterSel.append(option(String(o.index), o.style + (o.riwayah ? ', ' + o.riwayah : '')));
    letterSel.onchange = e => { S.dress.lettering = e.target.value === '' ? null : +e.target.value; applyDress(); };
    for (const [id, name] of LABEL_BOXES) $(id).onchange = () => { S.dress.labels = LABEL_BOXES.filter(([box]) => $(box).checked).map(b => b[1]); dressSwatches(); applyDress(); };
    for (const [id, kind, key] of KIND_PICKERS) {
      const kindSel = $(id);
      for (const o of ornaments.ofKind(kind)) kindSel.append(option(String(o.index), o.style + (o.riwayah ? ', ' + o.riwayah : '')));
      kindSel.onchange = e => { S.dress[key] = e.target.value === '' ? null : +e.target.value; S.dress.colors = []; if (key === 'ayahMark') { S.dress.ayahMarkScale = 0; showMarkScale(); } showDressStyle(); dressSwatches(); applyDressNow(); };
    }
  }
  fillDressPickers();
  wornByDefault();
  $('undress').onclick = () => { S.dress = { ...S.dress, ayahMark: null, surahHeader: null, pageFrame: null, marginFrame: null, labels: [], colors: [] }; for (const id of ['dressStyle', ...KIND_PICKERS.map(k => k[0])]) $(id).value = ''; for (const [id] of LABEL_BOXES) $(id).checked = false; if (ornaments) showDressStyle(); dressSwatches(); applyDress(); };
  $('dressGap').oninput = e => { S.dress.gap = +e.target.value; $('dressGapVal').textContent = e.target.value; applyDress(); };
  $('dressBandGap').oninput = e => { S.dress.bandGap = +e.target.value; $('dressBandGapVal').textContent = e.target.value; applyDress(); };
  $('dressMarkScale').oninput = e => { S.dress.ayahMarkScale = +e.target.value; $('dressMarkScaleVal').textContent = '×' + (+e.target.value).toFixed(2); applyDress(); };
  // the lowest stop of the slider leaves the border's size to the engine
  $('dressFrameScale').oninput = e => { const v = +e.target.value; S.dress.pageFrameScale = v > +e.target.min ? v : 0; $('dressFrameScaleVal').textContent = S.dress.pageFrameScale ? '×' + v.toFixed(2) : 'auto'; applyDress(); };
  $('dressLabelScale').oninput = e => { S.dress.labelScale = +e.target.value; $('dressLabelScaleVal').textContent = '×' + (+e.target.value).toFixed(2); applyDress(); };
  for (const [id, kind] of [['dressLineMark', 'ayah_mark'], ['dressLineHeader', 'surah_header'], ['dressLineFrame', 'page_frame'], ['dressLineMarginFrame', 'margin_frame']]) {
    $(id).onchange = e => { S.dress.lineArt = S.dress.lineArt.filter(k => k !== kind); if (e.target.checked) S.dress.lineArt.push(kind); S.dress.colors = []; dressSwatches(); applyDress(); };
  }
  // ── letters (docs/EXAMPLE-APP.md, feature 12) ──
  // The engine finds the letter and colours it. The app only chooses the selector.
  function letterTap(x, y) {
    const p = S.page, opt = { transitionMs: 200, layer: LAYER.TOP }, c = S.letterColor;
    const t = performance.now(); const h = p.hitTestLetterView(x, y, { maxDistance: 6 }); S.lastHitUs = (performance.now() - t) * 1000;
    S.letterHit = h;
    say(`const hit = page.hitTestLetterView(${x.toFixed(1)}, ${y.toFixed(1)}, { maxDistance: 6 })`);
    if (h && h.letter >= 0) {
      const w = h.word, l = h.letter, o = "{ transitionMs: 200 }";
      // a tap on the ink of a mark; any other hit with a letter counts as a tap on the body
      const onMark = h.isExact && !h.isBody && h.mark !== 0;
      let handle = 0;
      if (S.tap === 'letter') {
        const text = p.letter(w, l).text;
        if (S.letterEvery) { handle = p.styleLetters({ scope: 'page', text, part: 'bodyAndDots' }, c, opt); say(`page.styleLetters({ scope: 'page', text: '${text}', part: 'bodyAndDots' }, '${c}', ${o})`); }
        else { handle = p.style(Sel.letter(w, l, 'bodyAndDots'), c, opt); say(`page.style(Sel.letter(${w}, ${l}, 'bodyAndDots'), '${c}', ${o})`); }
      } else if (onMark) {
        if (S.letterEvery) { handle = p.styleLetters({ scope: 'page', mark: h.mark, part: 'marks' }, c, opt); say(`page.styleLetters({ scope: 'page', mark: '${h.markName}', part: 'marks' }, '${c}', ${o})`); }
        else { handle = p.style(Sel.letterMarkNamed(w, l, h.mark), c, opt); say(`page.style(Sel.letterMarkNamed(${w}, ${l}, '${h.markName}'), '${c}', ${o})`); }
      } else if (!S.letterEvery) { handle = p.style(Sel.letter(w, l, 'marks'), c, opt); say(`page.style(Sel.letter(${w}, ${l}, 'marks'), '${c}', ${o})`); }
      if (handle) S.letterHandles.push(handle);
    }
    showLetters(); draw();
  }
  function showLetters() {
    const p = S.page, on = S.letters, h = S.letterHit;
    for (const b of $('tapTarget').querySelectorAll('button')) {
      b.classList.toggle('on', b.dataset.tap === (on ? S.tap : 'word'));
      if (b.dataset.tap !== 'word') { b.disabled = !on; b.title = on ? '' : 'no letter layer for this page'; }
    }
    for (const b of $('letterColors').children) { b.disabled = !on; b.classList.toggle('on', b.dataset.color === S.letterColor); }
    $('letterEvery').disabled = !on; $('letterClear').disabled = !on || !S.letterHandles.length;
    $('letterNote').textContent = !on ? 'no letter layer for this page'
      : S.tap === 'word' ? 'Set "tap selects" on the page to letter or mark, then tap the page.'
      : S.tap === 'letter' ? 'Tap a letter to colour its body and dots.' : 'Tap a mark to colour it. Tap a body to colour all the marks of that letter.';
    const info = $('letterInfo'); info.textContent = '';
    if (!on) { info.textContent = 'no letter layer for this page'; return; }
    if (!h) { info.textContent = S.tap === 'word' ? '—' : 'no letter there'; return; }
    if (h.letter < 0) { info.textContent = `${h.wordKey || ''} · a mark of the word, not of a letter${h.markName ? ' · ' + h.markName : ''}`; return; }
    const L = p.letter(h.word, h.letter), cp = 'U+' + L.codePoint.toString(16).toUpperCase().padStart(4, '0');
    const ar = document.createElement('span'); ar.className = 'ar'; ar.textContent = L.text;
    const mark = h.isExact && !h.isBody && h.mark !== 0 ? ` · ${h.markName}` : '';
    info.append(ar, `${cp} · ${h.wordKey} · letter ${L.index} · offset ${L.at} · ${L.nMarks} mark${L.nMarks === 1 ? '' : 's'}${mark} · ${h.isExact ? 'exact' : 'near'}`);
    // the ruling the tajweed scheme colours this character with, if any
    const tc = TJ.scheme && h.at >= 0 ? p.tajweedClassAt(TJ.scheme, h.word, h.at) : null;
    if (tc !== null) { const k = TJ.scheme.classes[tc]; info.append(` · tajweed: ${k.label.en || k.label.ar}`); }
  }
  for (const c of LETTER_COLORS) {
    const b = document.createElement('button'); b.dataset.color = c; b.style.background = c; b.title = c.toUpperCase();
    b.onclick = () => { S.letterColor = c; showLetters(); };
    $('letterColors').append(b);
  }
  // the switch sits on the page: its own clicks are not taps, drags or zooms of the page
  for (const type of ['pointerdown', 'pointerup', 'dblclick', 'wheel']) $('tapbar').addEventListener(type, e => e.stopPropagation());
  for (const b of $('tapTarget').querySelectorAll('button')) b.onclick = () => {
    S.tap = b.dataset.tap; S.letterHit = null;
    if (S.tap !== 'word') { if (S.selWord >= 0) selectWord(-1); showTab('letters'); }
    showLetters();
  };
  $('letterEvery').onchange = e => { S.letterEvery = e.target.checked; };
  $('letterClear').onclick = () => {
    for (const h of S.letterHandles) S.page.removeStyle(h);
    if (S.letterHandles.length) say('for (const handle of letterHandles) page.removeStyle(handle)');
    S.letterHandles = []; S.letterHit = null; showLetters(); draw();
  };

  // ── the mushaf: every file of the old one goes before a page of the new one opens ──
  async function useMushaf(id) {
    mushaf = id;
    S.page?.free(); S.page = null;
    await loadMushafFiles();
    fillDressPickers(); wornByDefault();
    await useTajweed(TJ.id);
    await loadPage(S.n);
    say(`// ${id}`);
  }
  $('mushaf').value = mushaf;
  $('mushaf').disabled = !!EMB;
  $('mushaf').onchange = e => useMushaf(e.target.value);
  // ── the side panel shows one topic at a time ──
  function showTab(name) {
    $('panel').dataset.tab = name;
    for (const b of $('tabs').children) b.classList.toggle('on', b.dataset.tab === name);
    try { localStorage.setItem('qvp.tab', name); } catch { /* the tab is a convenience */ }
  }
  for (const b of $('tabs').children) b.onclick = () => showTab(b.dataset.tab);
  try { const t = localStorage.getItem('qvp.tab'); if (t && $('tabs').querySelector(`[data-tab="${t}"]`)) showTab(t); } catch { /* start on the first tab */ }
  // the tape and the page share the column, so the page is laid out again when the tape folds
  $('tapeToggle').onclick = () => { const shut = $('tape').classList.toggle('shut'); $('tapeToggle').textContent = shut ? 'Show' : 'Hide'; resize(); };

  window.__qvp = { S, engine, get atlas() { return atlas; }, renderer, useMushaf, loadPage, fit, selectWord, selectAyah, letterTap, showTab, draw };
  const prefersDark = document.documentElement.dataset.theme === 'dark' || (document.documentElement.dataset.theme !== 'light' && matchMedia('(prefers-color-scheme: dark)').matches);
  if (prefersDark) { S.theme = 'dark'; $('theme').value = 'dark'; $('ink').value = INK.dark; }
  themeToggleLabel();
  window.addEventListener('resize', resize);
  await useTajweed(TAJWEED_SCHEMES[0]);
  await loadPage(src.pages[0]);
  resize();
  const q = new URLSearchParams(location.search).get('p'); if (q) loadPage(+q);
})();
