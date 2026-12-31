// Search in the pages on the screen, and choosing a run of words to copy. Both are the
// engine's own calls; the page they read is the one that is drawn.
(function () {
  'use strict';
  const { t, el } = window.SITE;
  const M = window.MUSHAF, $ = id => document.getElementById(id);
  const key = w => `${w.surah}:${w.ayah}:${w.word}`;
  let form = 'rasm_uthmani', cite = true, extending = false, wait = 0;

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
    for (const l of leaves()) if (M.view.sel && l.page.selection().length) return { page: l.page, text: window.WORDS.selected(l.page, form, cite) };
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
    box.append(el('p', 'fine', t('findScope')), el('h3', '', t('copyTitle')));
    const row = el('div', 'row');
    for (const k of ['word', 'ayah', 'line', 'from']) { const b = window.UI.button(t('run_' + k), k === 'from' ? extending && !!M.view.sel : null, () => run(k)); b.dataset.run = k; row.append(b); }
    box.append(row);
    if (extending && M.view.sel) box.append(el('p', 'fine', t('extendSay')));
    const s = selection();
    if (!s) return;
    const text = el('p', 'selected quran', s.text); text.dir = 'rtl'; text.lang = 'ar'; text.tabIndex = 0;
    const forms = window.UI.select(window.WORDS.FORMS.map(f => [f, t('form_' + f)]), form, v => { form = v; window.TOOLS.redraw(); });
    const check = el('input'); check.type = 'checkbox'; check.checked = cite; check.onchange = () => { cite = check.checked; window.TOOLS.redraw(); };
    const label = el('label', 'check'); label.append(check, ' ', t('withRef'));
    const acts = el('div', 'row');
    const copy = window.UI.button(t('copyText'), null, async () => {
      try { await navigator.clipboard.writeText(s.text); copy.textContent = t('copied'); setTimeout(() => { copy.textContent = t('copyText'); }, 1400); } catch { prompt(t('copyText'), s.text); }
    });
    copy.dataset.copytext = '1';
    acts.append(copy, window.UI.button(t('clearSel'), null, () => { extending = false; M.set({ sel: null }); }));
    box.append(text, window.UI.field(t('spelling'), forms), label, acts);
  }
  window.FIND = { panel, picked, stop: () => { extending = false; } };
})();
