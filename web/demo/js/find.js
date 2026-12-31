// Search in the pages on the screen, and choosing a run of words to copy. Both are the
// engine's own calls; the page they read is the one that is drawn.
(function () {
  'use strict';
  const { state, t, el, pad, base } = window.SITE;
  const M = window.MUSHAF, $ = id => document.getElementById(id);
  const key = w => `${w.surah}:${w.ayah}:${w.word}`;
  let signs = true, cite = true, extending = false, wait = 0;
  // a search of every page file: started only by its button
  let whole = null;
  async function search() {
    const m = state.mushaf, run = whole = { m, q: M.view.q, page: 0, found: [], done: false, failed: false };
    const redraw = () => { if (whole === run) window.TOOLS.redraw(); };
    try {
      const e = await window.SITE.engine();
      for (let n = 1; n <= 604; n++) {
        const page = e.loadPage(await window.SITE.bytes(base(m) + pad(n) + '.qvp'));
        for (const x of window.WORDS.search(page, run.q)) run.found.push({ n, key: x.wordKey, text: x.text });
        page.free();
        if (whole !== run || state.mushaf !== m || M.view.q !== run.q) return;
        run.page = n;
        if (n % 20 === 0) redraw();
      }
      run.done = true;
    } catch (err) { console.warn(err); run.failed = true; }
    redraw();
  }
  async function goTo(n, key) {
    await M.book.show(n);
    const leaf = M.book.leaves.find(l => l.n === n), w = leaf?.page && M.wordOf(leaf.page, key);
    if (w) M.book.pick(leaf, w.index);
  }
  function wholeBox(box) {
    if (whole && (whole.m !== state.mushaf || whole.q !== M.view.q)) whole = null;
    if (!whole || whole.failed) {
      const say = el('p', 'fine');
      window.SITE.info().then(i => { say.textContent = t('wholeSize', Math.round(i.mushafs['hafs-kfgqpc-' + state.mushaf].bytes / 1e6)); });
      const b = window.UI.button(t('wholeFind'), null, () => { search(); window.TOOLS.redraw(); }); b.dataset.whole = '1';
      box.append(b, say);
      if (whole?.failed) box.append(el('p', 'fine', t('wholeFailed')));
      return;
    }
    const say = el('p', 'fine', whole.done ? t('wholeFound', whole.found.length) : t('wholeAt', whole.page)); say.setAttribute('role', 'status'); box.append(say);
    if (!whole.done) box.append(window.UI.button(t('wholeStop'), null, () => { whole = null; window.TOOLS.redraw(); }));
    const list = el('div', 'row finds whole');
    for (const f of whole.found.slice(0, 200)) {
      const b = window.UI.button('', null, () => goTo(f.n, f.key)); b.append(el('bdi', 'quran', f.text), ' ' + t('pageNo', f.n)); list.append(b);
    }
    box.append(list);
  }

  // the input lives through the redraws of the panel, so no letter is lost while typing
  const input = el('input'); input.type = 'search'; input.maxLength = 60; input.dir = 'rtl'; input.id = 'findText';
  input.oninput = () => { clearTimeout(wait); wait = setTimeout(() => M.set({ q: input.value }), 250); };

  const leaves = () => M.book.leaves.filter(l => l.page).sort((a, b) => a.n - b.n);
  // the chosen word, and the runs that start from it
  const chosen = () => { const k = M.book.picked; return k && k.leaf.page && k.page === k.leaf.n ? { page: k.leaf.page, word: k.leaf.page.words[k.word] } : null; };
  function run(kind) {
    const c = chosen(); if (!c) return;
    const w = c.word, list = window.WORDS.list(c.page);
    const same = kind === 'ayah' ? list.filter(x => x.surah === w.surah && x.ayah === w.ayah) : kind === 'line' ? list.filter(x => x.line === w.line) : [w];
    extending = kind === 'from';
    M.set({ sel: [key(same[0]), key(same[same.length - 1])] });
    window.TOOLS.redraw();
  }
  // a tap while a run is being chosen ends it there
  function picked(leaf, word) {
    if (!extending || word < 0 || !M.view.sel) return;
    M.set({ sel: [M.view.sel[0], key(leaf.page.words[word])] });
  }

  function selection() {
    for (const l of leaves()) if (M.view.sel && l.page.selection().length) return { page: l.page, text: window.WORDS.selected(l.page, signs, cite) };
    return null;
  }
  function panel(box) {
    if (document.activeElement !== input) input.value = M.view.q;
    box.append(window.UI.field(t('findLabel'), input));
    const found = leaves().flatMap(l => (l.matches || []).map(m => ({ leaf: l, m })));
    if (M.view.q.trim()) {
      const count = el('p', 'fine', found.length ? t('found', found.length) : t('notFound')); count.setAttribute('role', 'status'); box.append(count);
      const list = el('div', 'row finds');
      for (const { leaf, m } of found.slice(0, 40)) {
        const w = leaf.page.words[m.word];
        const b = window.UI.button('', null, () => M.book.pick(leaf, m.word)); b.append(el('bdi', 'quran', m.text), ` ${w.surah}:${w.ayah}`); list.append(b);
      }
      box.append(list);
    }
    if (M.view.q.trim()) wholeBox(box); else whole = null;
    box.append(el('p', 'fine', t('findScope')), el('h3', '', t('copyTitle')));
    const row = el('div', 'row');
    for (const k of ['word', 'ayah', 'line', 'from']) { const b = window.UI.button(t('run_' + k), k === 'from' ? extending && !!M.view.sel : null, () => run(k)); b.dataset.run = k; row.append(b); }
    box.append(row);
    if (extending && M.view.sel) box.append(el('p', 'fine', t('extendSay')));
    const s = selection();
    if (!s) return;
    const text = el('p', 'selected quran', s.text); text.dir = 'rtl'; text.lang = 'ar'; text.tabIndex = 0;
    const check = el('input'); check.type = 'checkbox'; check.checked = cite; check.onchange = () => { cite = check.checked; window.TOOLS.redraw(); };
    const label = el('label', 'check'); label.append(check, ' ', t('withRef'));
    const marks = el('input'); marks.type = 'checkbox'; marks.checked = signs; marks.onchange = () => { signs = marks.checked; window.TOOLS.redraw(); };
    const withMarks = el('label', 'check'); withMarks.append(marks, ' ', t('withSigns'));
    const acts = el('div', 'row');
    const copy = window.UI.button(t('copyText'), null, async () => {
      try { await navigator.clipboard.writeText(s.text); copy.textContent = t('copied'); setTimeout(() => { copy.textContent = t('copyText'); }, 1400); } catch { prompt(t('copyText'), s.text); }
    });
    copy.dataset.copytext = '1';
    acts.append(copy, window.UI.button(t('clearSel'), null, () => { extending = false; M.set({ sel: null }); }));
    box.append(text, withMarks, label, acts);
  }
  window.FIND = { panel, picked, stop: () => { extending = false; } };
})();
