// A passage: ayahs taken from their pages and laid out on their own, then saved as a picture,
// as SVG or as text. It wears the look of the page: its colours, its ayah mark, its tajweed.
(function () {
  'use strict';
  const { CanvasRenderer } = window.QVP;
  const { state, t, el, pad, words, loadPage, engine } = window.SITE;
  words({
    tool_passage: ['المقطع والتصدير', 'Passage and export'], psSurah: ['السورة', 'Surah'], psFrom: ['من الآية', 'From ayah'], psTo: ['إلى الآية', 'To ayah'],
    psSize: ['حجم الخط', 'Size'], psPng: ['تنزيل PNG', 'Download PNG'], psSvg: ['تنزيل SVG', 'Download SVG'], psText: ['نسخ النص', 'Copy the text'],
    psOne: ['ملف SVG للآية الواحدة.', 'SVG is for a single ayah.'], psMost: ['يعرض المقطع هنا {} آيات على الأكثر.', 'A passage here holds {} ayahs at most.'],
    psFail: ['تعذّر تحميل المقطع.', 'The passage did not load.'], psAria: ['السورة {}، الآيات من {} إلى {}', 'Surah {}, ayahs {} to {}'],
  });
  const MOST = 10;
  let size = 1, held = null, turn = 0;              // held: the passage on the screen and its pages
  function drop() { if (!held) return; held.passage.free(); for (const p of held.pages) p.free(); held = null; }

  // the range in the address, or the first ayah of the page and the one after it
  async function range(M) {
    const atlas = await M.atlas(state.mushaf);
    const m = M.view.passage?.match(/^(\d+):(\d+)-(\d+)$/);
    let [surah, from, to] = m ? m.slice(1).map(Number) : [...atlas.pageRange(M.view.page).first, 0];
    surah = Math.min(Math.max(surah, 1), 114);
    const count = atlas.surah(surah).ayahCount;
    from = Math.min(Math.max(from, 1), count);
    to = Math.min(Math.max(to || from + 1, from), count, from + MOST - 1);
    return { atlas, surah, from, to, count };
  }

  async function load(M, r) {
    const numbers = [...new Set(Array.from({ length: r.to - r.from + 1 }, (_, i) => r.atlas.pageOf(r.surah, r.from + i)))];
    const pages = [];
    try {
      for (const n of numbers) pages.push(await loadPage(state.mushaf, n, { letters: true }));
      const passage = (await engine()).loadPassage(pages, r.surah, r.from, r.to);
      // the page's look, on the pages the passage draws from
      const tj = M.view.tajweed ? await M.scheme(state.mushaf, M.view.tajweed) : null;
      for (const p of pages) {
        p.setDefaultColor(M.inkOf());
        if (tj) tj.header.legend.forEach((entry, i) => { if (!M.view.off.includes(i)) for (const c of entry.classes) p.styleTajweed(tj, { classIndex: c }); });
        p.tick(performance.now() + 5000);
      }
      const spec = M.dressSpec(false);
      if (spec?.ayahMark) passage.dress(await M.ornaments(state.mushaf, spec), spec);
      return { passage, pages, numbers };
    } catch (e) { for (const p of pages) p.free(); throw e; }
  }

  function paint(M, canvas, width, dpr) {
    const layout = held.passage.layout({ width, scale: width / 345 * size, align: 'justified', padding: 6 });
    canvas.width = Math.round(layout.width * dpr); canvas.height = Math.round(layout.height * dpr);
    canvas.style.width = layout.width + 'px';
    const c = canvas.getContext('2d');
    c.fillStyle = M.paperOf(); c.fillRect(0, 0, canvas.width, canvas.height);
    const by = new Map(held.pages.map((p, i) => [held.numbers[i], p]));
    CanvasRenderer.drawPassage(c, layout, by, { dpr, draws: held.passage.styledDrawList(held.pages), ink: 'page' });
    return layout;
  }

  function save(blob, name) {
    const a = el('a'); a.href = URL.createObjectURL(blob); a.download = name; a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  }
  // the text of the ayahs as each page gives a selection of them
  function textOf(r) {
    const parts = held.pages.map(p => {
      const list = p.words.filter(w => w.surah === r.surah && w.ayah >= r.from && w.ayah <= r.to);
      p.select(list[0].index, list[list.length - 1].index);
      const text = window.WORDS.selected(p, true, held.pages.length === 1);
      p.clearSelection();
      return text;
    });
    return held.pages.length === 1 ? parts[0] : `${parts.join(' ')} (${r.surah}:${r.from}-${r.to})`;
  }

  async function panel(box) {
    const M = window.MUSHAF, { button, field, select, note } = window.UI, mine = ++turn;
    const r = await range(M);
    const keep = (surah, from, to) => M.set({ passage: `${surah}:${from}-${to}` });
    const number = (value, change) => { const i = el('input'); i.type = 'number'; i.min = 1; i.max = r.count; i.value = value; i.inputMode = 'numeric'; i.onchange = () => change(Math.round(+i.value) || 1); return i; };
    const names = Array.from({ length: 114 }, (_, i) => { const s = r.atlas.surah(i + 1); return [i + 1, `${i + 1}. ${state.lang === 'en' ? s.latin : s.arabic}`]; });
    const bar = el('div', 'row');
    bar.append(field(t('psSurah'), select(names, r.surah, v => keep(+v, 1, 2))),
      field(t('psFrom'), number(r.from, v => keep(r.surah, v, Math.max(v, r.to)))),
      field(t('psTo'), number(r.to, v => keep(r.surah, Math.min(r.from, v), v))));
    const slider = el('input'); slider.type = 'range'; slider.min = .7; slider.max = 1.8; slider.step = .1; slider.value = size;
    const frame = el('div', 'passage'), canvas = el('canvas'); canvas.setAttribute('role', 'img'); canvas.setAttribute('aria-label', t('psAria', r.surah, r.from, r.to)); frame.append(canvas);
    box.append(bar, field(t('psSize'), slider), frame);
    let got;
    try { got = await load(M, r); } catch (e) { console.error(e); box.append(window.SITE.failLine(window.SITE.t('psFail'), () => window.TOOLS.redraw())); return; }
    if (mine !== turn) { got.passage.free(); for (const p of got.pages) p.free(); return; }
    drop(); held = got;
    const redraw = () => { if (held === got) paint(M, canvas, Math.max(240, frame.clientWidth), Math.min(3, devicePixelRatio || 1)); };
    slider.oninput = () => { size = +slider.value; redraw(); };
    // the box is measured once it is on the page
    new ResizeObserver(redraw).observe(frame);
    const file = `${state.mushaf}-${pad(r.surah)}-${r.from}-${r.to}`;
    const actions = el('div', 'row');
    actions.append(button(t('psPng'), null, () => canvas.toBlob(b => save(b, file + '.png'))));
    const svg = button(t('psSvg'), null, () => save(new Blob([held.pages[0].cropSvg(`${r.surah}:${r.from}`, { background: M.paperOf() })], { type: 'image/svg+xml' }), file + '.svg'));
    svg.disabled = r.from !== r.to; actions.append(svg);
    const copy = button(t('psText'), null, async () => { try { await navigator.clipboard.writeText(textOf(r)); copy.textContent = t('copied'); setTimeout(() => { copy.textContent = t('psText'); }, 1400); } catch { prompt(t('psText'), textOf(r)); } });
    actions.append(copy);
    box.append(actions);
    if (r.from !== r.to) box.append(note('psOne'));
    box.append(el('p', 'fine', t('psMost', MOST)));
  }
  window.PASSAGE = { panel, get held() { return held; }, text: textOf };
})();
