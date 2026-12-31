// The tools of the one view: the panel of each, the word panel, the code of the present
// state, the walkthrough and the controls that move through the mushaf.
(function () {
  'use strict';
  const { Sel } = window.QVP;
  const { state, set: siteSet, on, t, el, pad, theme } = window.SITE;
  const M = window.MUSHAF, $ = id => document.getElementById(id);

  const TOOLS = ['ornaments', 'colours', 'tajweed', 'zoom', 'hide', 'code'];
  // the look-up of the names of the mushafs whose ornaments the set holds
  const NAMES = {
    'hafs-kfgqpc-1405': ['حفص 1405', 'Hafs 1405'], 'hafs-kfgqpc-1414': ['حفص 1414', 'Hafs 1414'], 'hafs-kfgqpc-1440-large': ['حفص الكبير 1440', 'Hafs large 1440'], 'hafs-kfgqpc-1441': ['حفص 1441', 'Hafs 1441'], 'hafs-kfgqpc-1443-premium': ['حفص الممتاز 1443', 'Hafs premium 1443'],
    'duri-kfgqpc-1443': ['الدوري 1443', 'Al-Duri 1443'], 'qalun-kfgqpc-1441': ['قالون 1441', 'Qalun 1441'], 'shubah-kfgqpc-1442': ['شعبة 1442', 'Shu‘bah 1442'], 'susi-kfgqpc-1437': ['السوسي 1437', 'Al-Susi 1437'], 'warsh-kfgqpc-1440': ['ورش 1440', 'Warsh 1440'],
  };
  const name = s => {
    if (NAMES[s]) return NAMES[s][state.lang === 'en' ? 1 : 0];
    const font = /^font-(\d+)-(.+)$/.exec(s);
    if (font) return t('fontDesign', +font[1], font[2]);
    const variant = /^(hafs-kfgqpc-1405)-(.+)$/.exec(s);
    const COLOURS = { green: ['أخضر', 'green'], coloured: ['ملوّن', 'coloured'], blue: ['أزرق', 'blue'], red: ['أحمر', 'red'] };
    return variant ? `${name(variant[1])}: ${COLOURS[variant[2]]?.[state.lang === 'en' ? 1 : 0] || variant[2].replace(/-/g, ' ')}` : s;
  };

  let tool = null;
  const flashed = new Set();

  function button(label, pressed, fn, cls = 'btn') {
    const b = el('button', cls, label); b.type = 'button';
    if (pressed !== null) b.setAttribute('aria-pressed', String(pressed));
    b.onclick = fn; return b;
  }
  function field(label, control) { const l = el('label', 'field'); l.append(el('span', '', label), control); return l; }
  function select(options, value, change) {
    const s = el('select');
    for (const [v, text] of options) { const o = el('option', '', text); o.value = v; s.append(o); }
    s.value = value; s.onchange = () => change(s.value); return s;
  }
  const note = k => el('p', 'note', t(k));

  // ── the panels ──
  const panels = {
    async ornaments(box) {
      const set = await M.ornaments(state.mushaf);
      for (const [key, kind, label] of [['frame', 'page_frame', 'frame'], ['header', 'surah_header', 'header'], ['marker', 'ayah_mark', 'marker']]) {
        const own = M.id(state.mushaf);
        const options = [['own', own, t('ownOf')], ['', '', t('printed')], ...set.ofKind(kind).filter(o => o.style !== own).map(o => [o.style, o.style, name(o.style)])];
        const group = el('fieldset', 'picks ' + kind), legend = el('legend', '', t(label));
        group.append(legend);
        for (const [value, style, text] of options) {
          const b = button('', M.view[key] === value, () => M.set({ [key]: value }), 'pick');
          b.dataset.key = key; b.dataset.value = value; b.append(window.THUMB(kind, style), el('span', '', text)); group.append(b);
        }
        box.append(group);
      }
      const can = M.labelsFor(state.mushaf).length > 0;
      const b = button(t('labels'), can && M.view.labels, () => M.set({ labels: !M.view.labels }));
      b.disabled = !can; box.append(b);
      if (!can) box.append(note('noLabels1405'));
    },
    colours(box) {
      const row = el('div', 'row');
      for (const [k, paper, ink] of [['plain', null, null], ['sepia', '#f3e7cf', '#3b2a14'], ['night', '#171b1d', '#e8e4dc'], ['oneInk', '#ffffff', '#000000']]) {
        const b = button(t(k), M.view.paper === paper && M.view.ink === ink, () => M.set({ paper, ink }));
        b.dataset.look = k; row.append(b);
      }
      box.append(row);
      for (const [key, label, now] of [['paper', 'paper', M.paperOf()], ['ink', 'ink', M.inkOf()], ['marks', 'marks', M.view.marks || M.inkOf()]]) {
        const i = el('input'); i.type = 'color'; i.value = now; i.onchange = () => M.set({ [key]: i.value });
        box.append(field(t(label), i));
      }
      if (M.view.marks) box.append(button(t('marksAsInk'), null, () => M.set({ marks: null })));
      if (M.contrast() < 4.5) { const n = note('lowContrast'); n.setAttribute('role', 'alert'); box.append(n); }
    },
    async tajweed(box) {
      const names = { 'dar-al-maarifa': ['دار المعرفة', 'Dar al-Maʿrifa'], 'dar-al-maarifa-tahfeez': ['دار المعرفة: التجويد والتحفيظ', 'Dar al-Maʿrifa: tahfeez'], 'lafz-e-noor': ['لفظ نور', 'Lafz-e-Noor'], 'tajweed-quran-16-line': ['مصحف 16 سطرًا', '16-line mushaf'], qurancom: ['Quran.com', 'Quran.com'] };
      box.append(field(t('scheme'), select([['', t('noTajweed')], ...M.SCHEMES.map(s => [s, names[s][state.lang === 'en' ? 1 : 0]])], M.view.tajweed || '', v => M.set({ tajweed: v || null, off: [] }))));
      if (!M.view.tajweed) return;
      let s;
      try { s = await M.scheme(state.mushaf, M.view.tajweed); } catch { box.append(note('noScheme')); return; }
      const list = el('div', 'legend');
      s.header.legend.forEach((entry, i) => {
        const on = !M.view.off.includes(i), label = ((state.lang === 'en' && entry.label.en) || entry.label.ar).replace(/[٠-٩]/g, d => '٠١٢٣٤٥٦٧٨٩'.indexOf(d));
        const b = button('', on, () => M.set({ off: on ? [...M.view.off, i] : M.view.off.filter(x => x !== i) }));
        const dot = el('i'); dot.style.background = entry.color; b.append(dot, label); b.dataset.rule = i; list.append(b);
      });
      box.append(list, el('p', 'fine', t('tjFrom')));
    },
    zoom(box) {
      const row = el('div', 'row');
      for (const z of [1, 1.3, 1.6, 2, 2.5]) { const b = button(z === 1 ? t('printedSize') : '×' + z, M.view.zoom === z, () => M.set({ zoom: z })); b.dataset.zoom = z; row.append(b); }
      box.append(row, el('p', 'fine', t('zoomSay')));
      if (M.view.zoom > 1 && M.view.page <= 2 && M.view.frame) box.append(note('zoomOpening'));
    },
    hide(box) {
      const row = el('div', 'row');
      for (const [v, k] of [[null, 'showAll'], ['hide', 'hideWords'], ['block', 'blockWords']]) { const b = button(t(k), M.view.hide === v, () => M.set({ hide: v })); b.dataset.hide = v || ''; row.append(b); }
      box.append(row, el('p', 'fine', t('hideSay')));
      if (M.view.hide) box.append(button(t('uncover'), null, () => {
        for (const l of M.book.leaves) { if (!l.page) continue; const w = l.words().find(x => !l.open.has(x.index)); if (w) { l.open.add(w.index); l.page.unmaskWord(w.index); l.draw(); break; } }
        M.book.did('hide');
      }));
      if (M.view.hide && M.view.tajweed) box.append(note('hideTajweed'));
    },
    code(box) { codePanel(box); },
  };

  // ── the code of the present state ──
  let last = [];
  function codeText() {
    const p = state.platform, S = window.SNIPPETS, page = M.book?.leaves.find(l => l.n === M.view.page)?.n || M.view.page;
    const fit = c => c.replace(/hafs-kfgqpc-14(05|41)/g, M.id(state.mushaf)).replace(/042/g, pad(page));
    const missing = [];
    const v = M.view;
    if (p !== 'web') {
      const spec = M.dressSpec(false);
      if (spec) missing.push('ornaments'); if (v.paper || v.ink || v.marks) missing.push('colours'); if (v.zoom > 1) missing.push('zoom'); if (v.hide) missing.push('hide');
      return { text: fit(v.tajweed ? S[p].readme + '\n\n' + S[p].tajweed.replace(/dar-al-maarifa/g, v.tajweed) : S[p].readme), missing };
    }
    const w = S.web, parts = [fit(w.readme)], spec = M.dressSpec(false);
    const needsBase = spec || v.tajweed;
    if (needsBase) parts.push(`const base = 'https://cdn.quran.ws/qvp/v1.0.0/${M.id(state.mushaf)}'`);
    if (spec) parts.push(dressLine(spec));
    if (v.marks) parts.push(w.style.split('\n')[0].replace(/'#[0-9a-f]+'/i, `'${v.marks}'`));
    if (v.paper || v.ink) missing.push('colours');
    if (v.tajweed) parts.push(fit(w.letters), `const url = 'https://cdn.quran.ws/tajweed/v0.6.0/${M.id(state.mushaf)}/${v.tajweed}.qtd'`, w.tajweed);
    if (v.zoom > 1) parts.push(w.reflow.replace(/zoom: [\d.]+/, `zoom: ${v.zoom}`));
    if (v.hide) parts.push(w.hide.split('\n')[0].replace("'hide'", `'${v.hide}'`));
    if (parts.length > 1) parts.push(fit(w.readme).split('\n').pop());
    return { text: parts.join('\n'), missing };
  }
  // the lines of one step of the walkthrough, and no others
  function stepLines(key) {
    const p = state.platform, S = window.SNIPPETS[p], v = M.view;
    const fit = c => c.replace(/hafs-kfgqpc-14(05|41)/g, M.id(state.mushaf)).replace(/042/g, pad(v.page));
    if (key === 'word') return S.hit ? S.hit.split('\n').filter(l => !l.trim().startsWith('//')).join('\n') : null;
    if (key === 'orn') return p === 'web' ? dressLine(M.dressSpec(false)) : null;
    if (key === 'col') return p === 'web' && v.marks ? S.style.split('\n')[0].replace(/'#[0-9a-f]+'/i, `'${v.marks}'`) : null;
    if (key === 'tj') return S.tajweed ? fit(S.tajweed.replace(/dar-al-maarifa/g, v.tajweed || 'dar-al-maarifa')) : null;
    if (key === 'zoom') return p === 'web' ? S.reflow.replace(/zoom: [\d.]+/, `zoom: ${v.zoom > 1 ? v.zoom : 1.6}`) : null;
    if (key === 'hide') return p === 'web' ? S.hide.split('\n')[0].replace("'hide'", `'${v.hide || 'hide'}'`) : null;
    return null;
  }
  const literal = spec => JSON.stringify(spec).replace(/"(\w+)":/g, '$1: ').replace(/"/g, "'").replace(/,/g, ', ');
  const dressLine = spec => (spec ? window.SNIPPETS.web.dress.replace(/\{ style:.*\}/, () => literal(spec)) : null);
  function codeBlock(box) {
    const { text, missing } = codeText(), lines = text.split('\n');
    const pre = el('pre'), code = el('code'); pre.dir = 'ltr'; pre.tabIndex = 0;
    for (const l of lines) { const line = el('span', last.length && !last.includes(l) ? 'ln fresh' : 'ln'); window.CODE.paint(line, l || ' '); code.append(line); }
    pre.append(code);
    const wrap = el('div', 'codebox'); wrap.append(window.CODE.copyButton(() => text), pre); box.append(wrap);
    for (const m of missing) box.append(el('p', 'note', t('noSnippetFor', t(m))));
  }
  function platformSelect() { const s = select(window.CODE.PLATFORMS.map(p => [p.id, p.name]), state.platform, v => siteSet('platform', v)); s.dir = 'ltr'; s.dataset.platform = '1'; return s; }
  function share() {
    const row = el('div', 'row');
    const copy = (k, text) => { const b = button(t(k), null, async () => { try { await navigator.clipboard.writeText(text()); b.textContent = t('copied'); setTimeout(() => { b.textContent = t(k); }, 1400); } catch { prompt(t(k), text()); } }); return b; };
    row.append(copy('shareLink', () => location.href), copy('copyCode', () => codeText().text));
    return row;
  }
  function codePanel(box) {
    box.append(field(t('platform'), platformSelect())); codeBlock(box); box.append(share());
    // the line, the word and the letter of the word panel, drawn alone
    const d = el('details'), c = el('pre'), inner = el('code'); c.dir = 'ltr'; c.tabIndex = 0;
    const text = window.SNIPPETS[state.platform].alone; window.CODE.paint(inner, text); c.append(inner);
    const wrap = el('div', 'codebox'); wrap.append(window.CODE.copyButton(() => text), c);
    d.append(el('summary', '', t('aloneCode')), wrap); box.append(d);
  }

  // ── the word panel: the line, the word alone and each letter, drawn by the engine ──
  function words(leaf, word) {
    if (word < 0) return;
    const p = leaf.page, w = p.words[word], key = `${w.surah}:${w.ayah}:${w.word}`;
    const crop = (target, opts) => {
      const svg = p.cropSvg(target, { pad: 1.5, keepAyahMarks: false, ...opts }), box = el('span', 'crop'); box.style.background = M.paperOf();
      if (svg) { box.innerHTML = svg; const s = box.firstElementChild; s.removeAttribute('width'); s.removeAttribute('height'); s.setAttribute('aria-hidden', 'true'); }
      return box;
    };
    for (const x of ['lvline', 'lvword', 'lvletters']) $(x).textContent = '';
    // hidden words stay hidden in the panel too
    $('lvline').append(crop(`line:${w.line}`, { keepAyahMarks: true }));
    $('lvword').append(crop(key));
    $('ref').textContent = t('word', w.surah, w.ayah, w.word);
    for (let i = 0; i < p.letters(word).length; i++) {
      const h = p.style(Sel.letter(word, i, 'all'), theme().mark, { layer: window.QVP.LAYER.TOP });
      const c = crop(key); c.setAttribute('role', 'img'); c.setAttribute('aria-label', p.letters(word)[i].text);
      $('lvletters').append(c);
      p.removeStyle(h);
    }
    leaf.draw();
  }

  // ── opening and closing a tool ──
  async function open(next, focus = false) {
    tool = next;
    for (const b of $('toolbar').querySelectorAll('[data-tool]')) b.setAttribute('aria-expanded', String(b.dataset.tool === tool));
    await draw();
    // on a phone the page moves up, clear of the sheet
    if (tool && matchMedia('(max-width: 640px)').matches) $('book').scrollIntoView({ block: 'start', behavior: 'instant' });
    if (focus) (tool ? $('panel').querySelector('h2') : null)?.focus({ preventScroll: true });
  }
  let turn = 0;
  async function draw() {
    const mine = ++turn, panel = $('panel');
    $('main1').classList.toggle('open', !!tool);
    if (!tool) { panel.hidden = true; panel.textContent = ''; return; }
    const had = panel.contains(document.activeElement) ? [...panel.querySelectorAll('button,select,input,pre')].indexOf(document.activeElement) : -1;
    const box = el('div', 'body');
    await panels[tool](box);
    if (mine !== turn) return;
    const head = el('div', 'phead'), h = el('h2', '', t('tool_' + tool)); h.tabIndex = -1;
    head.append(h, button(t('close'), null, () => { const was = tool; open(null); $('toolbar').querySelector(`[data-tool=${was}]`).focus(); }));
    panel.textContent = ''; panel.append(head, box); panel.hidden = false;
    if (had >= 0) panel.querySelectorAll('button,select,input,pre')[had]?.focus({ preventScroll: true });
  }

  // ── the walkthrough: seven steps, each one sentence and one action ──
  const STEPS = [['word', null], ['orn', 'ornaments'], ['col', 'colours'], ['tj', 'tajweed'], ['zoom', 'zoom'], ['hide', 'hide'], ['code', 'code']];
  const KEYS = { frame: 'orn', header: 'orn', marker: 'orn', labels: 'orn', paper: 'col', ink: 'col', marks: 'col', tajweed: 'tj', off: 'tj', zoom: 'zoom', hide: 'hide' };
  const store = v => { try { if (v === undefined) return localStorage.getItem('qvp.site.tour'); localStorage.setItem('qvp.site.tour', v); } catch { return null; } };
  let step = store() === 'closed' ? -1 : 0;
  const done = new Set();
  function did(k) { if (!done.has(k)) { done.add(k); tour(); } }
  function mini(text) {
    const c = el('div', 'codebox mini'), pre = el('pre'), code = el('code'); pre.dir = 'ltr'; pre.tabIndex = 0;
    window.CODE.paint(code, text); pre.append(code); c.append(pre, window.CODE.copyButton(() => text));
    return c;
  }
  // the code panel, from anywhere on the page
  function showCode() { open('code', true).then(() => $('toolbar').scrollIntoView({ block: 'start' })); }
  function go(i) {
    step = i;
    if (i < 0 || i >= STEPS.length) { step = -1; store('closed'); tour(); return; }
    open(STEPS[i][1]);
    tour();
  }
  function tour() {
    const box = $('tour');
    const had = box.contains(document.activeElement) && document.activeElement.dataset.go;
    box.textContent = '';
    $('tourStart').hidden = step >= 0;
    if (step < 0) { box.hidden = true; return; }
    box.hidden = false;
    const [key] = STEPS[step];
    const say = el('p', 'say'); say.setAttribute('aria-live', 'polite');
    say.append(el('b', '', t('stepNo', step + 1, STEPS.length)), ' ', t('step_' + key));
    if (done.has(key)) say.append(' ', el('span', 'ok', '✓ ' + t('done')));
    const row = el('div', 'row');
    const nav = (k, to, id) => { const b = button(t(k), null, () => go(to)); b.dataset.go = id; return b; };
    if (step > 0) row.append(nav('back', step - 1, 'back'));
    row.append(nav(step === STEPS.length - 1 ? 'finish' : 'nextStep', step + 1, 'next'), nav('skip', -1, 'skip'));
    box.append(say, row);
    if (key === 'code') {
      const p = window.CODE.PLATFORMS.find(x => x.id === state.platform);
      box.append(mini(p.install), el('p', 'fine', t('later')));
    } else if (M.book) {
      const text = stepLines(key);
      box.append(text ? mini(text) : el('p', 'note', t('noStepSnippet')));
    }
    if (had) (box.querySelector(`[data-go=${had}]`) || box.querySelector('[data-go=next]'))?.focus({ preventScroll: true });
    if (step < 0) $('tourStart').focus();
  }

  // ── moving through the mushaf ──
  async function places() {
    const atlas = await M.atlas(state.mushaf);
    const surah = $('goSurah'), juz = $('goJuz');
    surah.textContent = ''; juz.textContent = '';
    for (let i = 1; i <= 114; i++) { const s = atlas.surah(i), o = el('option', '', `${i}. ${state.lang === 'en' ? s.latin : s.arabic}`); o.value = i; surah.append(o); }
    for (let i = 1; i <= 30; i++) { const o = el('option', '', t('juzNo', i)); o.value = i; juz.append(o); }
    here(atlas);
  }
  async function here(atlas) {
    atlas = atlas || await M.atlas(state.mushaf);
    const r = atlas.pageRange(M.view.page); if (!r) return;
    $('goSurah').value = r.first[0]; $('goJuz').value = atlas.juzOf(r.first[0], r.first[1]);
    $('goPage').value = M.view.page; $('goAyah').max = atlas.surah(r.first[0]).ayahCount; $('goAyah').value = r.first[1];
  }

  function start() {
    const book = M.start($('book'));
    book.pickers.push((leaf, word, quiet) => { words(leaf, word); if (!quiet && word >= 0) did('word'); });
    book.didFns.push(did);
    let again = 0;
    book.readyFns.push(leaf => {
      // what the panel shows follows what the page wears now
      const k = book.picked;
      if (k && k.leaf === leaf && k.page === leaf.n && k.m === leaf.m) words(leaf, k.word);
      clearTimeout(again);
      again = setTimeout(async () => {
        await draw(); tour();
        const refused = book.leaves.flatMap(l => (l.page ? l.refused || [] : []));
        $('say').textContent = refused.includes('tajweed') ? t('noScheme') : refused.length ? t('noDress') : '';
        last = codeText().text.split('\n');
      }, 60);
    });
    M.on(keys => {
      for (const k of keys) if (KEYS[k]) did(KEYS[k]);
      if (keys.includes('page') || keys.includes('mushaf')) here();
    });
    for (const k of TOOLS) {
      const b = $('toolbar').querySelector(`[data-tool=${k}]`);
      b.onclick = () => open(tool === k ? null : k, true);
    }
    for (const b of document.querySelectorAll('[data-code]')) b.onclick = showCode;
    $('plainAll').onclick = () => M.reset();
    $('tourStart').onclick = () => { done.clear(); go(0); };
    $('main1').addEventListener('keydown', e => { if (e.key === 'Escape' && $('panel').contains(e.target)) { const was = tool; open(null); $('toolbar').querySelector(`[data-tool=${was}]`).focus(); } });
    $('prevPage').onclick = () => book.turnBy(-1); $('nextPage').onclick = () => book.turnBy(1);
    $('goSurah').onchange = async e => book.show((await M.atlas(state.mushaf)).pageOfSurah(+e.target.value));
    $('goJuz').onchange = async e => book.show((await M.atlas(state.mushaf)).pagesOfJuz(+e.target.value)?.first ?? (await M.atlas(state.mushaf)).juz(+e.target.value).page);
    $('goAyah').onchange = async e => { const p = (await M.atlas(state.mushaf)).pageOf(+$('goSurah').value, +e.target.value); if (p) book.show(p); };
    $('goPage').onchange = e => { if (+e.target.value >= 1 && +e.target.value <= 604) book.show(+e.target.value); };
    on('lang', () => { places(); draw(); tour(); const k = book.picked; if (k && k.page === k.leaf.n && k.m === k.leaf.m) words(k.leaf, k.word); });
    on('platform', () => { last = []; draw(); tour(); });
    on('mushaf', () => places());
    places().catch(e => console.error(e));
    if (step >= 0) tour(); else tour();
  }
  window.TOOLS = { start, open, go, codeText, get tool() { return tool; }, get step() { return step; } };
})();
