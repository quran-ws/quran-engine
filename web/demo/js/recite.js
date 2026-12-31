// Following a recitation: the mark moves to the word being read, or to its letter, and the
// page turns with it. Sound and timings come from MP3Quran, and nothing is asked of it before
// the reader presses play.
(function () {
  'use strict';
  const { T, Sel, LAYER } = window.QVP;
  const { state, t, el } = window.SITE;
  const M = window.MUSHAF;
  const API = 'https://api.mp3quran.net/v4/recitations';
  const audio = new Audio(); audio.preload = 'none';
  let surah = 0, words = [], letters = null, recitation = null, list = [], byLetter = false;
  let mark = null, letterRule = null, cur = -1, curLetter = -1, turning = false, message = '';
  const views = new Set();

  const json = async url => { const r = await fetch(url); if (!r.ok) throw new Error(String(r.status)); return r.json(); };
  // the last entry that started at or before `ms`: the lists come in the order heard
  const last = (entries, k, ms) => { let lo = 0, hi = entries.length - 1, at = -1; while (lo <= hi) { const mid = (lo + hi) >> 1; if (entries[mid][k] <= ms) { at = mid; lo = mid + 1; } else hi = mid - 1; } return at; };
  const at = (ayah, word) => {
    const key = `${surah}:${ayah}:${word}`;
    for (const leaf of M.book.leaves) { const w = leaf.page && M.wordOf(leaf.page, key); if (w) return { leaf, index: w.index }; }
    return null;
  };
  function clear() {
    if (mark) { if (mark.leaf.page === mark.page) { mark.page.removeHighlight(mark.handle); mark.leaf.draw(); } mark = null; }
    if (letterRule) { if (letterRule.leaf.page === letterRule.page) { letterRule.page.removeStyle(letterRule.handle); letterRule.leaf.draw(); } letterRule = null; }
    cur = -1; curLetter = -1;
  }
  async function show(ms) {
    if (turning || !words.length) return;
    const i = last(words, 2, ms); if (i < 0) return;
    const [ayah, pos] = words[i], found = at(ayah, pos);
    if (!found) {
      // the ayah left the pages on the screen: the atlas says which page holds it
      const page = (await M.atlas(state.mushaf)).pageOf(surah, ayah);
      if (page && page !== M.view.page) { turning = true; try { clear(); await M.book.show(page); } finally { turning = false; } }
      return;
    }
    const { leaf, index } = found, p = leaf.page;
    if (i !== cur || !mark || mark.page !== p) {
      cur = i;
      const style = { mode: 'band', band: M.view.band ? M.view.band + '66' : window.SITE.theme().band, radius: 1.5, transitionMs: window.MOTION.still ? 0 : 150, layer: LAYER.SELECTION };
      if (mark && mark.page === p) p.moveHighlight(mark.handle, T.word(index));
      else { if (mark?.leaf.page === mark?.page && mark) { mark.page.removeHighlight(mark.handle); mark.leaf.draw(); } mark = { leaf, page: p, handle: p.highlight(T.word(index), style) }; }
    }
    if (byLetter && letters) {
      const j = last(letters, 3, ms);
      if (j >= 0 && j !== curLetter && letters[j][0] === ayah && letters[j][1] === pos) {
        curLetter = j;
        if (letterRule?.leaf.page === letterRule?.page && letterRule) letterRule.page.removeStyle(letterRule.handle);
        const l = window.WORDS.letterAt(p, index, letters[j][2]);
        letterRule = l < 0 ? null : { leaf, page: p, handle: p.style(Sel.letter(index, l, 'all'), window.SITE.theme().mark, { transitionMs: 60, layer: LAYER.TOP }) };
      }
    }
    leaf.draw();
  }
  function loop() { show(audio.currentTime * 1000).catch(e => console.error(e)); if (!audio.paused) requestAnimationFrame(loop); }
  const refresh = () => { for (const v of views) { if (v.box.isConnected) v.draw(); else views.delete(v); } };
  audio.onplay = () => { loop(); refresh(); };
  audio.onpause = refresh;

  async function load(id) {
    recitation = list.find(r => String(r.id) === String(id)) || list[0];
    const base = `${API}/${recitation.id}/surahs/${surah}`;
    const [info, timed] = await Promise.all([json(base), json(`${base}/word-timings`)]);
    const files = info.data.files; audio.src = (files.mp3_64 || files.original || Object.values(files)[0]).url;
    words = timed.data.words; letters = null;
    if (info.data.timings.includes('letter')) letters = (await json(`${base}/letter-timings`)).data.letters;
  }
  // play from the word the reader chose
  async function play() {
    const k = M.book.picked, w = k?.leaf.page?.words[k.word];
    if (!w) return;
    try {
      if (w.surah !== surah || !words.length) {
        message = t('reciteLoading'); refresh();
        surah = w.surah;
        list = (await json(`${API}?riwayah=hafs_an_asim&surah=${surah}&limit=40&locale=${state.lang}`)).data.filter(r => r.has_ayah_timings);
        if (!list.length) throw new Error('none');
        await load(recitation?.id);
      }
      clear();
      const from = words.find(v => v[0] === w.ayah && v[1] === w.word);
      if (from) audio.currentTime = from[2] / 1000;
      message = ''; await audio.play();
    } catch (e) { console.warn(e); surah = 0; words = []; message = t('reciteFailed'); }
    refresh();
  }
  const stop = () => { audio.pause(); clear(); };

  function panel(box) {
    const view = { box, draw() {
      const had = box.contains(document.activeElement) ? document.activeElement.dataset.recite : null;
      box.textContent = '';
      const playing = !audio.paused, row = el('div', 'row');
      const b = window.UI.button(t(playing ? 'pause' : 'play'), null, () => (playing ? audio.pause() : play())); b.dataset.recite = 'play'; row.append(b);
      for (const [v, k] of [[false, 'byWord'], [true, 'byLetter']]) {
        const c = window.UI.button(t(k), byLetter === v, () => { byLetter = v; clear(); refresh(); show(audio.currentTime * 1000); });
        c.dataset.recite = k; c.disabled = v && !!words.length && !letters; row.append(c);
      }
      box.append(row);
      if (list.length > 1) box.append(window.UI.field(t('reciter'), window.UI.select(list.map(r => [r.id, r.reciter.name]), recitation.id, id => { stop(); load(id).then(refresh).catch(() => { message = t('reciteFailed'); refresh(); }); })));
      const say = el('p', 'fine', message || t('reciteFrom')); say.setAttribute('role', 'status'); box.append(say);
      if (had) box.querySelector(`[data-recite=${had}]`)?.focus({ preventScroll: true });
    } };
    views.add(view); view.draw();
  }
  window.RECITE = { panel, play, stop, get playing() { return !audio.paused; } };
})();
