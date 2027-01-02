// The customise tool: every part of the page can be touched on the page or chosen from a list,
// and its settings open beside the page. A ready look is a set of those same settings.
(function () {
  'use strict';
  const { LAYER } = window.QVP;
  const { state, t, el } = window.SITE;
  const M = window.MUSHAF, $ = id => document.getElementById(id);

  const PARTS = ['frame', 'header', 'marker', 'head', 'number', 'margin', 'paper', 'ink', 'highlight', 'word', 'letter', 'dots', 'marks', 'waqf'];
  // the settings of each part, for its reset
  const OWN = {
    frame: ['frame', 'frameScale', 'frameGap', 'opening'], header: ['header', 'bandGap'], marker: ['marker', 'markScale'], head: ['head', 'labelScale'], number: ['number'], margin: ['margin'],
    paper: ['paper'], ink: ['ink'], highlight: ['band', 'bandMode'], word: ['wordFx'], letter: ['letterFx'], dots: ['dots'], marks: ['marks'], waqf: ['waqf'],
  };
  const LOOKS = {
    plain: {}, sepia: { paper: '#faf6ed', ink: '#2b241b' }, night: { paper: '#171b1d', ink: '#e8e4dc' },
    oneInk: { paper: '#ffffff', ink: '#000000', lines: ['frame', 'header', 'marker', 'margin'] },
    tajweed: { tajweed: 'dar-al-maarifa' },
    // the fourth step of the screen the page opens on (mushaf.js)
    large: { zoom: M.zooms()[3], paper: '#fffdf5', ink: '#000000' },
  };
  // the names of the mushafs whose ornaments the set holds
  const NAMES = {
    'hafs-kfgqpc-1405': ['حفص 1405', 'Hafs 1405'], 'hafs-kfgqpc-1414': ['حفص 1414', 'Hafs 1414'], 'hafs-kfgqpc-1440-large': ['حفص الكبير 1440', 'Hafs large 1440'], 'hafs-kfgqpc-1441': ['حفص 1441', 'Hafs 1441'], 'hafs-kfgqpc-1443-premium': ['حفص الممتاز 1443', 'Hafs premium 1443'],
    'hafs-kfgqpc-1440-quarter-yasin': ['حفص، ربع يس 1440', 'Hafs, quarter Ya-Sin 1440'], 'hafs-kfgqpc-1441-juz-28': ['حفص، جزء قد سمع 1441', 'Hafs, juz 28 1441'], 'hafs-kfgqpc-1442-juz-29': ['حفص، جزء تبارك 1442', 'Hafs, juz 29 1442'],
    'hafs-kfgqpc-1405-green': ['حفص الأخضر 1405', 'Hafs green 1405'], 'hafs-kfgqpc-1405-coloured': ['حفص الممتاز 1406', 'Hafs premium 1406'],
    'duri-kfgqpc-1443': ['الدوري 1443', 'Al-Duri 1443'], 'qalun-kfgqpc-1441': ['قالون 1441', 'Qalun 1441'], 'shubah-kfgqpc-1442': ['شعبة 1442', 'Shu‘bah 1442'], 'susi-kfgqpc-1437': ['السوسي 1437', 'Al-Susi 1437'], 'warsh-kfgqpc-1440': ['ورش 1440', 'Warsh 1440'],
  };
  // the other drawings of the 1405 marker, and the weights of a font, in both languages
  const DRAWINGS = {
    'double-line': ['خط مزدوج', 'double line'], 'green-black-lines': ['أخضر بخطوط سوداء', 'green, black lines'], 'green-black-lines-grey-fill': ['أخضر بخطوط سوداء وتعبئة رمادية', 'green, black lines, grey fill'],
    'green-thick-black-lines': ['أخضر بخطوط سوداء سميكة', 'green, thick black lines'], 'hatched-ring': ['حلقة مخططة', 'hatched ring'], 'heavy-lines': ['خطوط سميكة', 'heavy lines'], 'solid-caps': ['أطراف مصمتة', 'solid caps'], 'thin-lines': ['خطوط رفيعة', 'thin lines'],
  };
  const WEIGHTS = {
    thin: ['رفيع جدًا', 'thin'], extralight: ['خفيف جدًا', 'extralight'], light: ['خفيف', 'light'], regular: ['عادي', 'regular'], medium: ['متوسط', 'medium'],
    semibold: ['شبه عريض', 'semibold'], bold: ['عريض', 'bold'], extrabold: ['عريض جدًا', 'extrabold'], black: ['ثقيل', 'black'],
  };
  const lang = () => (state.lang === 'en' ? 1 : 0);
  const name = s => {
    if (NAMES[s]) return NAMES[s][lang()];
    const font = /^font-(\d+)-(.+)$/.exec(s);
    if (font) return t('fontDesign', +font[1], font[2].split('-').map(w => WEIGHTS[w]?.[lang()] || w).join(lang() ? ' ' : '، '));
    const drawing = /^(hafs-kfgqpc-1405)-(.+)$/.exec(s);
    return drawing && DRAWINGS[drawing[2]] ? `${name(drawing[1])}: ${DRAWINGS[drawing[2]][lang()]}` : s;
  };

  let part = 'frame', seen = null;
  const plain = keys => Object.fromEntries(keys.map(k => [k, structuredClone(M.PLAIN[k])]));
  const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
  const changedPart = k => OWN[k].some(x => !same(M.view[x], M.PLAIN[x])) || (k in M.KINDS && (M.view.lines.includes(k) || !!M.view.tint[k]));
  function resetPart(k) {
    const patch = plain(OWN[k]);
    if (k in M.KINDS) { patch.lines = M.view.lines.filter(x => x !== k); patch.tint = Object.fromEntries(Object.entries(M.view.tint).filter(([x]) => x !== k)); }
    M.set(patch);
  }
  const look = k => M.set({ ...structuredClone(M.PLAIN), ...structuredClone(LOOKS[k]) });
  const wears = k => Object.keys(M.PLAIN).every(x => same(M.view[x], x in LOOKS[k] ? LOOKS[k][x] : M.PLAIN[x]));

  // the chosen word: the one whose line, drawing and letters stand beside the page
  const chosen = () => {
    const k = M.book?.picked;
    if (!k || !k.leaf.page || k.page !== k.leaf.n) return null;
    const w = k.leaf.page.words[k.word];
    return w && { page: k.leaf.page, word: w, index: k.word, key: `${w.surah}:${w.ayah}:${w.word}` };
  };

  // ── the code of a part: lines of the tested samples, with the values on the screen ──
  const style = (selector, colour) => window.SNIPPETS.web.style.split('\n')[0].replace("Sel.kind('mark')", () => selector).replace(/'#[0-9a-f]+'/i, `'${colour}'`);
  function lines(k) {
    if (state.platform !== 'web') return null;
    const v = M.view, c = chosen();
    if (k in M.KINDS || ['head', 'number', 'margin'].includes(k)) return window.TOOLS.dressLine(M.dressSpec(false));
    if (k in M.CATEGORIES) return v[k] && v[k] !== 'hide' ? M.CATEGORIES[k].map(n => style(`Sel.category(${n})`, v[k])).join('\n') : null;
    if (k === 'highlight' && c) return window.SNIPPETS.web.style.split('\n')[1].replace('T.ayah(2, 255)', `T.word(${c.index})`).replace("band: '#d6a3264d'", v.bandMode === 'ink' ? `ink: '${v.band || window.SITE.theme().mark}'` : `band: '${v.band ? v.band + '66' : window.SITE.theme().band}'`).replace("'band'", `'${v.bandMode}'`);
    const fx = k === 'word' ? v.wordFx : k === 'letter' ? v.letterFx : null;
    if (!fx || fx.value === 'hide') return null;
    const w = c && M.wordOf(c.page, fx.key);
    if (!w) return null;
    return k === 'word' ? style(`Sel.word(${w.index})`, fx.value)
      : window.SNIPPETS.web.letters.split('\n')[0].replace(/042/g, window.SITE.pad(v.page)) + '\n' + style(`Sel.letter(${w.index}, ${fx.index}, 'all')`, fx.value);
  }

  // ── the panel ──
  const UI = () => window.UI;
  function colour(label, value, change) {
    const i = el('input'); i.type = 'color'; i.value = value; i.onchange = () => change(i.value);
    return UI().field(label, i);
  }
  function steps(label, key, values, names) {
    const row = el('div', 'row'); row.setAttribute('role', 'group'); row.setAttribute('aria-label', label);
    row.append(el('span', 'fine', label));
    values.forEach((v, i) => { const b = UI().button(t(names[i]), M.view[key] === v, () => M.set({ [key]: v })); b.dataset.key = key; b.dataset.value = v; row.append(b); });
    return row;
  }
  // show, hide or colour: for the parts that the engine hides
  function hideOrColour(value, set) {
    const row = el('div', 'row');
    for (const [v, k] of [[null, 'show'], ['hide', 'hideWords']]) row.append(UI().button(t(k), v === 'hide' ? value === 'hide' : value !== 'hide', () => set(v)));
    const out = [row];
    if (value !== 'hide') out.push(colour(t('colour'), value || M.inkOf(), set));
    return out;
  }
  function ornament(box, k) {
    const kind = M.KINDS[k], own = M.id(state.mushaf), file = kind.replace('_', '-').replace('mark', 'marker') + 's';
    const worn = k === 'margin' ? own : M.worn(k);
    let group = null;
    const pick = (value, style, text) => {
      const b = UI().button('', M.view[k] === value, () => M.set({ [k]: value, tint: Object.fromEntries(Object.entries(M.view.tint).filter(([x]) => x !== k)) }), 'pick');
      b.dataset.key = k; b.dataset.value = value; b.append(window.THUMB(kind, style), el('span', '', text)); group.append(b);
    };
    // the print's own and the printed one are offered at once, the other designs when their
    // files are here
    if (k !== 'margin') {
      group = el('fieldset', 'picks ' + kind); group.append(el('legend', '', t('design')));
      pick('own', own, t('ownOf')); pick('', '', t('printed'));
      box.append(group);
    }
    const under = box.appendChild(el('div', 'lazy'));
    window.SITE.lazy(group || under, () => M.ornaments(state.mushaf, null, [file]), (set, at) => {
      at.remove();
      // a style can hold more than one drawing of a kind: it is offered once
      if (group) for (const style of new Set(set.ofKind(kind).map(o => o.style))) if (style !== own) pick(style, style, name(style));
      tints(under, k, kind, worn, set);
    }, () => M.ready(state.mushaf, null, [file]));
  }
  function tints(box, k, kind, worn, set) {
    const o = worn && set.find(kind, worn);
    if (!o) return;
    const lined = M.view.lines.includes(k);
    const b = UI().button(t('linesOnly'), lined, () => M.set({ lines: lined ? M.view.lines.filter(x => x !== k) : [...M.view.lines, k] }));
    b.dataset.lines = k; box.append(b);
    if (lined) return;
    const d = el('details'), row = el('div', 'swatches');
    d.open = seen === 'colours' + k || !!M.view.tint[k];
    d.ontoggle = () => { seen = d.open ? 'colours' + k : null; };
    d.append(el('summary', '', t('ownColours')), row);
    o.parts.slice(1).forEach((p, i) => {
      const value = M.view.tint[k]?.[p.index] || '#' + (p.color >>> 8).toString(16).padStart(6, '0');
      const input = el('input'); input.type = 'color'; input.value = value; input.setAttribute('aria-label', t('colourNo', i + 1));
      input.onchange = () => M.set({ tint: { ...M.view.tint, [k]: { ...M.view.tint[k], [p.index]: input.value } } });
      row.append(input);
    });
    box.append(d);
  }
  // the first two pages of 1405 are published with a second, coloured frame
  function openingPick(box) {
    const row = el('div', 'row'); row.setAttribute('role', 'group'); row.setAttribute('aria-label', t('openingPages'));
    for (const [v, k] of [[null, 'openingPlain'], ['coloured', 'openingColoured']]) {
      const b = UI().button(t(k), M.view.opening === v, () => { M.set({ opening: v }); if (M.view.page > 2) M.book.show(1); });
      b.dataset.opening = v || 'own'; row.append(b);
    }
    box.append(el('p', 'fine', t('openingPages')), row);
  }
  const SETTINGS = {
    async frame(box) {
      ornament(box, 'frame');
      if (state.mushaf === '1405' && M.worn('frame') === M.id('1405')) openingPick(box);
      if (M.worn('frame')) box.append(steps(t('thickness'), 'frameScale', [0.75, 0, 1.25], ['thinner', 'usual', 'thicker']), steps(t('spacing'), 'frameGap', [0, 24, 36], ['usual', 'wider', 'widest']));
    },
    async header(box) {
      await ornament(box, 'header');
      if (M.worn('header')) box.append(steps(t('spacing'), 'bandGap', [0, 4, 8], ['usual', 'wider', 'widest']));
    },
    async marker(box) {
      await ornament(box, 'marker');
      if (M.worn('marker')) box.append(steps(t('size'), 'markScale', [1.2, 0, 1.8], ['smaller', 'usual', 'larger']));
    },
    head: box => labelPart(box, 'head'), number: box => labelPart(box, 'number'),
    async margin(box) { labelPart(box, 'margin'); if (M.view.margin) await ornament(box, 'margin'); },
    paper(box) {
      box.append(colour(t('paper'), M.paperOf(), v => M.set({ paper: v })), el('p', 'fine', t('paperSay')));
      contrast(box);
    },
    ink(box) { box.append(colour(t('ink'), M.inkOf(), v => M.set({ ink: v }))); contrast(box); },
    highlight(box) {
      const row = el('div', 'row');
      for (const [v, k] of [['band', 'bandBehind'], ['ink', 'bandInk']]) row.append(UI().button(t(k), M.view.bandMode === v, () => M.set({ bandMode: v })));
      box.append(row, colour(t('colour'), M.view.band || window.SITE.theme().mark, v => M.set({ band: v })));
    },
    word(box) {
      const c = chosen();
      if (!c) { box.append(UI().note('pickWord')); return; }
      const value = M.view.wordFx?.key === c.key ? M.view.wordFx.value : null;
      box.append(el('p', 'fine', t('word', c.word.surah, c.word.ayah, c.word.word)), ...hideOrColour(value, v => M.set({ wordFx: v && { key: c.key, value: v } })));
    },
    letter(box) {
      const c = chosen();
      if (!c) { box.append(UI().note('pickWord')); return; }
      const letters = c.page.letters(c.index), fx = M.view.letterFx?.key === c.key ? M.view.letterFx : null;
      const at = Math.min(fx ? fx.index : +(seen?.startsWith?.('letter') ? seen.slice(6) : 0), letters.length - 1);
      const pick = UI().select(letters.map((l, i) => [i, `${i + 1}. ${l.text}`]), at, v => {
        seen = 'letter' + v;
        if (fx) M.set({ letterFx: { ...fx, index: +v } }); else window.TOOLS.redraw();
      });
      box.append(el('p', 'fine', t('word', c.word.surah, c.word.ayah, c.word.word)), UI().field(t('letterOf'), pick),
        ...hideOrColour(fx?.value || null, v => M.set({ letterFx: v && { key: c.key, index: +pick.value, value: v } })));
    },
    dots: box => box.append(...hideOrColour(M.view.dots, v => M.set({ dots: v }))),
    marks: box => box.append(...hideOrColour(M.view.marks, v => M.set({ marks: v }))),
    waqf: box => box.append(...hideOrColour(M.view.waqf, v => M.set({ waqf: v }))),
  };
  function labelPart(box, k) {
    const row = el('div', 'row');
    for (const [v, label] of [[true, 'show'], [false, 'hideWords']]) {
      const b = UI().button(t(label), M.view[k] === v, () => M.set({ [k]: v })); b.dataset.key = k; b.dataset.value = v; row.append(b);
    }
    box.append(row);
    if (M.view[k]) box.append(steps(t('size'), 'labelScale', [0.8, 0, 1.2], ['smaller', 'usual', 'larger']), el('p', 'fine', t('labelsTogether')));
  }
  function contrast(box) { if (M.contrast() < 4.5) { const n = UI().note('lowContrast'); n.setAttribute('role', 'alert'); box.append(n); } }

  let before = { part: null, text: null };
  async function panel(box) {
    const looks = el('div', 'row'); looks.setAttribute('role', 'group'); looks.setAttribute('aria-label', t('looks'));
    for (const k of Object.keys(LOOKS)) { const b = UI().button(t('look_' + k), wears(k), () => look(k)); b.dataset.look = k; looks.append(b); }
    const list = el('div', 'parts'); list.setAttribute('role', 'group'); list.setAttribute('aria-label', t('parts'));
    for (const k of PARTS) {
      const b = UI().button(t('part_' + k), part === k, () => choose(k), changedPart(k) ? 'btn changed' : 'btn');
      b.dataset.part = k; b.onfocus = b.onpointerenter = () => outline(k); b.onblur = b.onpointerleave = () => outline(null); list.append(b);
    }
    const one = el('section', 'partset'), head = el('div', 'phead'), h = el('h3', '', t('part_' + part));
    const reset = UI().button(t('resetPart'), null, () => resetPart(part)); reset.disabled = !changedPart(part); reset.dataset.reset = 'part';
    head.append(h, reset); one.append(head);
    await SETTINGS[part](one);
    const text = lines(part);
    if (text) {
      const code = window.TOOLS.mini(text);
      if (before.part === part && before.text !== text) code.classList.add('fresh');
      one.append(code);
    } else if (part !== 'paper' && changedPart(part)) one.append(el('p', 'note', t(state.platform === 'web' ? 'noPartSnippet' : 'noStepSnippet')));
    before = { part, text };
    const book = el('div', 'row'); book.append(UI().button(t('bookLook'), M.view.book, () => M.set({ book: !M.view.book })));
    box.append(el('h3', '', t('looks')), looks, book, el('h3', '', t('parts')), el('p', 'fine', t('partsSay')), list, one);
  }

  // ── the parts on the page ──
  // the boxes of a part on a leaf, in the leaf's CSS px
  function boxes(leaf, k) {
    const p = leaf.page, v = leaf.view, L = leaf.L;
    if (!p || !v) return [];
    const at = b => ({ x: b.x0 * v.scale + v.offsetX, y: b.y0 * v.scale + v.offsetY, w: (b.x1 - b.x0) * v.scale, h: (b.y1 - b.y0) * v.scale });
    const union = list => (list.length ? [at({ x0: Math.min(...list.map(a => a.inkX0)), y0: Math.min(...list.map(a => a.inkY0)), x1: Math.max(...list.map(a => a.inkX1)), y1: Math.max(...list.map(a => a.inkY1)) })] : []);
    const labels = names => p.dressLabels().filter(l => names.includes(l.label)).map(l => at(l.ink || l));
    if (k === 'head') return labels(['surah_name', 'juz', 'hizb']);
    if (k === 'number') return labels(['page_number']);
    if (k === 'margin') return labels(['margin_mark']);
    if (k === 'header') return p.surahHeadersView().map(at);
    if (k === 'marker') return p.ayahMarksView().map(m => at({ x0: m.cx - m.r, y0: m.cy - m.r, x1: m.cx + m.r, y1: m.cy + m.r }));
    if (k === 'frame') {
      const info = leaf.spec?.pageFrame && p.dressInfo();
      if (!info) return [];
      const [x, y, w, h] = info.viewBox;
      return [at({ x0: x * L.scale + L.offsetX, y0: y * L.scale + L.offsetY, x1: (x + w) * L.scale + L.offsetX, y1: (y + h) * L.scale + L.offsetY })];
    }
    if (k === 'paper') return [{ x: 2, y: 2, w: leaf.el.clientWidth - 4, h: leaf.el.clientHeight - 4 }];
    const areas = p.hitAreasView();
    if (k === 'word' || k === 'letter' || k === 'highlight') return union(areas.filter(a => a.word === leaf.word));
    return union(areas);
  }
  function draw(leaf, k) {
    leaf.el.querySelectorAll('.partbox').forEach(x => x.remove());
    if (!k) return;
    boxes(leaf, k).forEach((b, i) => {
      const d = el('div', 'partbox'); d.setAttribute('aria-hidden', 'true');
      Object.assign(d.style, { left: b.x + 'px', top: b.y + 'px', width: b.w + 'px', height: b.h + 'px' });
      if (!i) { const tag = el('span', b.y < 24 ? 'in' : '', t('part_' + k)); d.append(tag); }
      leaf.el.append(d);
    });
  }
  let shown = null;
  function outline(k, only = null) {
    shown = k;
    for (const l of M.book?.leaves || []) draw(l, k && (!only || l === only) ? k : null);
  }
  // which part is under a point of a leaf
  function partAt(leaf, x, y) {
    const p = leaf.page, q = p.viewToLayout(leaf.view, x, y);
    const inside = k => boxes(leaf, k).some(b => x >= b.x - 3 && x <= b.x + b.w + 3 && y >= b.y - 3 && y <= b.y + b.h + 3);
    for (const k of ['head', 'number', 'margin', 'header', 'marker']) if (inside(k)) return k;
    const hit = p.hitTestExactView(q.x, q.y);
    if (hit && hit.path >= 0) {
      const kind = p.pathKind(hit.path), category = p.pathCategory(hit.path);
      if (kind === 1) return Object.keys(M.CATEGORIES).find(k => M.CATEGORIES[k].includes(category)) || 'ink';
      if (kind === 0) return 'word';
    }
    const near = p.hitTestView(q.x, q.y, { maxDistance: 2 });
    if (near && near.word >= 0 && near.word === leaf.word) return 'highlight';
    if (inside('ink')) return near && near.word >= 0 ? 'ink' : 'paper';
    return inside('frame') ? 'frame' : 'paper';
  }
  // the settings of the chosen part come into the panel's view
  const show = () => window.TOOLS.redraw().then(() => $('panel').querySelector('.partset')?.scrollIntoView({ block: 'nearest' }));
  function choose(k) {
    part = k; outline(k);
    return show();
  }
  const on = () => window.TOOLS.tool === 'custom';
  const parts = {
    tap(leaf, x, y) {
      if (!on() || !leaf.page) return false;
      const k = partAt(leaf, x, y);
      part = k; outline(k, leaf);
      // a tap on a word chooses the word too
      const q = leaf.page.viewToLayout(leaf.view, x, y), hit = leaf.page.hitTestView(q.x, q.y, { maxDistance: 2 });
      show();
      return !(hit && hit.word >= 0 && !['head', 'number', 'margin', 'header', 'marker', 'frame', 'paper'].includes(k));
    },
    hover(leaf, x, y) {
      if (!on() || !leaf?.page) { if (shown) outline(null); return; }
      outline(partAt(leaf, x, y), leaf);
    },
  };

  window.CUSTOM = {
    PARTS, LOOKS, panel, lines, parts, outline, look, resetPart, choose, name,
    get part() { return part; }, set part(k) { part = k; },
  };
})();
