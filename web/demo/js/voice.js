// Reciting from memory: the hidden words show as the reader says them. The reader's voice goes
// to TajweedFormer V4 through the SDK of Quran Lab, which loads the model from Quran Lab's own
// servers and runs it on the device. The model hears, and it reports what it heard: the sounds,
// and how probable each one is in each frame. It does not judge. Finding the place, following
// the words and marking a word that did not come are this site's work on that output.
(function () {
  'use strict';
  const { T } = window.QVP;
  const { state, t, el, words, pagesOf, on } = window.SITE;
  words({
    vTitle: ['التسميع بالصوت', 'Recite from memory'], vReady: ['تجهيز التسميع', 'Prepare'], vMic: ['القراءة بالصوت', 'Recite'], vClip: ['تجربة بتلاوة مسجّلة', 'Try a recorded recitation'], vStop: ['إيقاف', 'Stop'],
    vOff: ['التسميع بالصوت غير مفعّل في هذه النسخة.', 'Reciting by voice is not turned on in this copy.'],
    vLoading: ['جارٍ تجهيز النموذج. قد يستغرق التحميل الأول بعض الوقت.', 'Preparing the model. The first download can take a while.'],
    vStart: ['ابدأ القراءة من أي موضع في المصحف.', 'Start reciting from any place in the mushaf.'], vClipRun: ['جارٍ تحليل التلاوة المسجّلة.', 'Reading the recorded recitation.'],
    vSeek: ['جارٍ الاستماع وتحديد الموضع.', 'Listening and finding the place.'], vFail: ['تعذّر تشغيل القراءة بالصوت: {}', 'Reciting by voice did not start: {}'],
    vNoPage: ['السورة {}، الآية {}: الصفحة {} غير متوفرة في هذا البناء.', 'Surah {}, ayah {}: this build does not hold page {}.'],
    vAt: ['السورة {}، الآية {} · الصفحة {} · المقروء {} من {} · الأخطاء: {}', 'Surah {}, ayah {} · page {} · {} of {} words said · mistakes: {}'],
    vFine: ['بنموذج TajweedFormer V4 من Quran Lab على جهازك. نتائج التعرّف الآلي قد تخطئ، ولا تغني عن معلّم متقن.', 'With TajweedFormer V4 of Quran Lab, on your device. Recognition can be wrong and does not replace a qualified teacher.'],
    vShare: ['تسألك مكتبة Quran Lab هل تشارك تسجيل تلاوتك معهم، والقرار لك.', 'Quran Lab’s library asks whether to share a recording of your recitation with them. The choice is yours.'],
  });
  const cfg = () => window.QVP_DEMO || {};
  const RATE = 16000, API = () => cfg().mp3quran || 'https://api.mp3quran.net';
  let model = null, sample = null, busy = false, live = null, expect = [], said = 0;
  let line = null, buttons = () => {};
  let told = '';
  const status = text => { told = text; if (line) line.textContent = text; };

  // the page that is followed: the leaf of the page in the address
  const leaf = () => window.MUSHAF.book.leaves.find(l => l.page && l.n === window.MUSHAF.view.page);
  async function show(n) {
    const M = window.MUSHAF;
    if (M.view.page !== n) await M.book.show(n);
  }
  async function maskPage() {
    const M = window.MUSHAF;
    if (!M.view.hide) await M.set({ hide: 'hide' });
    for (const l of M.book.leaves) { l.open.clear(); if (l.page) { l.page.removeMask(); l.page.mask(T.page(), M.view.hide); l.draw(); } }
    expect = window.WORDS.list(leaf().page); said = 0;
  }
  function reveal(index) { const l = leaf(); if (!l) return; l.open.add(index); l.page.unmaskWord(index); l.draw(); }

    // The whole Quran as one run of sounds, with the word of each sound. The sounds are the
    // model's own reference (`model.reference`): what a correct recitation of each ayah has.
    // The text file gives the first word of each page, ayah and surah.
    const TEXT = cfg().quranText || 'https://text.quran.ws/files/mushaf/hafs.json';
    let quran = null;
    async function wholeQuran() {
      if (quran) return quran;
      const d = await (await fetch(TEXT)).json(), BAR = model.tokens.wordBar, jobs = [];
      // the last start at or before a word: its page, its ayah or its surah, counted from 1
      const at = (starts, w) => { let lo = 0, hi = starts.length - 1; while (lo < hi) { const mid = (lo + hi + 1) >> 1; if (starts[mid] <= w) lo = mid; else hi = mid - 1; } return lo + 1; };
      const surah = w => at(d.surah_starts, w), ayah = w => at(d.ayah_starts, w) - at(d.ayah_starts, d.surah_starts[surah(w) - 1]) + 1;
      d.ayah_starts.forEach(w => jobs.push(model.reference.units(surah(w), ayah(w))));
      const refs = await Promise.all(jobs), sounds = [], wordOf = [];
      refs.forEach((ref, i) => {
        const first = d.ayah_starts[i], words = (i + 1 < d.ayah_starts.length ? d.ayah_starts[i + 1] : d.words.length) - first;
        // The reference counts each letter name of an opening such as alif lam mim as a word,
        // and the mushaf writes them as one. The extra words are at the start of the ayah.
        const extra = ref.wordCount - words;
        for (let k = 0; k < ref.units.length; k++) if (ref.units[k] !== BAR) { sounds.push(ref.units[k]); wordOf.push(first + Math.max(0, ref.words[k] - extra)); }
      });
      const basmalah = []; for (let k = 0; k < sounds.length && wordOf[k] < 4; k++) basmalah.push(sounds[k]);
      // the isti'adhah is in no ayah, so its sounds are named here, as the model names them
      const istiadhah = 'ء a ع uu ذ u ب i ل aa ه i م i ن a ش a ي ط aa ن i ر a ج ii م'.split(' ').map(name => model.tokens.id(name));
      return (quran = { sounds: Uint8Array.from(sounds), wordOf, basmalah, istiadhah, page: w => at(d.page_starts, w), firstOf: pg => d.page_starts[pg - 1], surah, ayah,
        // the words of an ayah as the mushaf has them, for the sounds of one ayah of the reference
        shift: (s, a, ref) => ref.wordCount - ((() => { const i = at(d.ayah_starts, d.surah_starts[s - 1]) - 1 + a - 1; return (i + 1 < d.ayah_starts.length ? d.ayah_starts[i + 1] : d.words.length) - d.ayah_starts[i]; })()) });
    }
    // the edits between two runs of sounds
    function edits(a, b) {
      let row = Array.from({ length: b.length + 1 }, (_, j) => j);
      for (let i = 1; i <= a.length; i++) { const next = [i]; for (let j = 1; j <= b.length; j++) next[j] = Math.min(row[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1), row[j] + 1, next[j - 1] + 1); row = next; }
      return row[b.length];
    }
    // Every place where a run of sounds ends in the Quran with at most `k` edits (Sellers'
    // search). The model can hear one sound as another, or miss one, so an exact search
    // would lose the place. Ends that are close are one place.
    function ends(run, k) {
      const text = quran.sounds, m = run.length, col = new Int16Array(m + 1), out = [];
      for (let i = 0; i <= m; i++) col[i] = i;
      for (let j = 0; j < text.length; j++) {
        let diag = col[0];   // col[0] stays 0: a match can start anywhere
        const c = text[j];
        for (let i = 1; i <= m; i++) { const up = col[i]; let v = diag + (run[i - 1] === c ? 0 : 1); if (up + 1 < v) v = up + 1; if (col[i - 1] + 1 < v) v = col[i - 1] + 1; col[i] = v; diag = up; }
        if (col[m] <= k) { const last = out[out.length - 1]; if (last && j - last.at <= m) { if (col[m] < last.cost) { last.at = j; last.cost = col[m]; } } else out.push({ at: j, cost: col[m] }); }
      }
      return out;
    }
    // The place of what was heard: where it ends, as soon as it is in the Quran in one place
    // only. All that was heard is tried first, so a short phrase that is in one place is found
    // at once. When that is in no place, a later part is tried, because the reader can have
    // said something else first. Eight sounds are the least: fewer are in many places.
    function locate(heard) {
      for (const part of [1, 0.75, 0.5]) {
        const m = Math.min(48, Math.floor(heard.length * part));
        if (m < 8) return null;
        const found = ends(heard.slice(-m), Math.floor(m / 6));
        if (found.length === 1) return { end: found[0].at, m };
        if (found.length > 1) return null;
      }
      return null;
    }
    // The word where the recitation began: the start of the found run in the Quran, by the
    // length that fits best.
    function begin(heard, hit) {
      const run = heard.slice(-hit.m); let start = hit.end - hit.m + 1, best = Infinity;
      for (let len = hit.m - 4; len <= hit.m + 4; len++) { const from = hit.end - len + 1; if (from < 0) continue; const c = edits(run, Array.from(quran.sounds.subarray(from, hit.end + 1))) + Math.abs(len - hit.m) * 0.01; if (c < best) { best = c; start = from; } }
      // a word counts from its first sound
      let w = quran.wordOf[start]; if (start > 0 && quran.wordOf[start - 1] === w) w++;
      return w;
    }
    // The isti'adhah and the basmalah come before a recitation and are not its place: the
    // basmalah is before every surah. They are cut from the start of what was heard. The
    // answer is null while what was heard can still be only the start of one of them.
    function afterOpening(heard) {
      let cut = 0, basmalah = false;
      for (const formula of [quran.istiadhah, quran.basmalah]) {
        const rest = heard.slice(cut), slack = Math.ceil(formula.length / 6);
        if (rest.length < formula.length + slack) { if (rest.length && edits(rest.slice(0, formula.length), formula.slice(0, rest.length)) <= slack) return null; continue; }
        let best = Infinity, len = 0;
        for (let n = formula.length - slack; n <= formula.length + slack; n++) { const c = edits(rest.slice(0, n), formula); if (c < best) { best = c; len = n; } }
        if (best <= slack) { cut += len; if (formula === quran.basmalah) basmalah = true; }
      }
      return { sounds: heard.slice(cut), basmalah };
    }
    // A mistake, as the reader hears and sees it: two short low tones, and a red mark on the
    // place of the word that was expected. The word stays hidden.
    let tones = null;
    function wrong(word) {
      try {
        tones = tones || new AudioContext();
        [[220, 0], [165, 0.16]].forEach(([hz, at]) => { const o = tones.createOscillator(), g = tones.createGain(); o.type = 'square'; o.frequency.value = hz; g.gain.setValueAtTime(0.08, tones.currentTime + at); g.gain.exponentialRampToValueAtTime(0.001, tones.currentTime + at + 0.14); o.connect(g).connect(tones.destination); o.start(tones.currentTime + at); o.stop(tones.currentTime + at + 0.15); });
      } catch { /* no sound on this device: the mark still shows */ }
      const l = leaf(); if (!l) return;
      const p = l.page, h = p.highlight(T.word(word), { mode: 'band', band: window.SITE.theme().mark + '73', radius: 1.5, transitionMs: 120 });
      l.draw(); setTimeout(() => { if (l.page === p) { p.removeHighlight(h); l.draw(); } }, 700);
    }
    // ── following the recitation ──
    // The model gives, 25 times a second, how probable each sound is (`log_probs`), and for
    // each ayah the sounds a correct recitation has (`model.reference`). The follower lines
    // the expected sounds up with the frames as they come: the best path through the sounds,
    // where a frame stays on a sound, moves to the next, or rests between two (CTC).
    // So a word shows in the frame where its last sound is heard, and the page does not wait
    // for the model's text, which comes later and leaves out a sound it was not sure of.
    //   units       the expected sounds, in order
    //   wordOfUnit  for each sound, the index of its word in `expect`
    //   from        the word where the reader starts
    function follower(units, wordOfUnit, from, earliest = from) {
      const BLANK = model.tokens.blank, BAR = model.tokens.wordBar, V = model.tokens.count;
      // A frame outside the expected sounds costs this much more than the best sound of the
      // frame. It lets the path wait, before the first sound, through anything else said.
      const WAIT = 0.3;
      // This many sounds heard with no step forward is a mistake. On correct recitations of
      // two reciters the most was 3, and a wrong continuation passed 6 in 1.5 seconds.
      const STALL = 6;
      const N = units.length, S = 2 * N + 1, first = [], last = [];
      wordOfUnit.forEach((w, i) => { last[w] = i; if (first[w] === undefined) first[w] = i; });
      const sound = s => (s % 2 === 0 ? BLANK : units[(s - 1) >> 1]);
      // The path can start at the first sound of any word from `earliest` to `from`: the place
      // that was found can be some words after the word where the reader began.
      let starts = new Set(); for (let w = earliest; w <= from; w++) if (first[w] !== undefined) starts.add(first[w]);
      let score = new Float32Array(S).fill(-Infinity), wait = 0, reached = -1;
      let done = earliest - 1, started = false, begun = false, stall = 0, before = BLANK, warned = false;
      return {
        // One frame of `log_probs`, at `at` in `lp`. Answers what changed: {said} when words
        // were completed, {mistake} with the word that was expected, or null.
        step(lp, at) {
          let best = -Infinity, top = 0;
          for (let k = 0; k < V; k++) if (lp[at + k] > best) { best = lp[at + k]; top = k; }
          const heard = top !== BLANK && top !== BAR && top !== before; before = top;
          const next = new Float32Array(S); let state = -1, high = -Infinity;
          for (let i = 0; i < S; i++) {
            let m = score[i];
            if (i > 0 && score[i - 1] > m) m = score[i - 1];
            // a sound can follow the sound before it with no rest between, when the two differ
            if (i % 2 === 1 && i >= 3 && units[(i - 1) >> 1] !== units[(i - 3) >> 1] && score[i - 2] > m) m = score[i - 2];
            // states 2u and 2u + 1 are the rest before sound u, and sound u itself
            if (wait > m && starts.has(i >> 1)) m = wait;
            next[i] = m + lp[at + sound(i)];
            if (next[i] > high) { high = next[i]; state = i; }
          }
          wait += best - WAIT; score = next;
          if (!started && wait >= high) return null;
          started = true;
          const unit = state % 2 === 1 ? state >> 1 : (state >> 1) - 1;
          let out = null;
          // the first step tells where the reader began: the words before it stay hidden
          if (!begun && unit >= 0) { begun = true; reached = unit; done = wordOfUnit[unit] - 1; out = { from: wordOfUnit[unit] }; }
          else if (unit > reached) { reached = unit; stall = 0; warned = false; } else if (heard && begun) stall++;
          if (unit >= 0) { const w = wordOfUnit[unit], end = unit >= last[w] ? w : w - 1; if (end > done) { done = end; out = { ...(out || {}), said: done }; } }
          if (stall >= STALL && done < wordOfUnit[N - 1]) {
            // start again at the word that did not come, so the reader can say it again
            const w = done + 1; starts = new Set([first[w]]); reached = first[w] - 1; score = new Float32Array(S).fill(-Infinity); wait = 0; started = false; stall = 0;
            if (!warned) { warned = true; out = { ...(out || {}), mistake: w }; } else out = { ...(out || {}), again: w };
          }
          return out;
        },
      };
    }
    // The expected sounds of the page in hand, from the reference of each of its ayahs. A
    // sound belongs to a word of `expect` by its surah, its ayah and its place in the ayah.
    async function pageSounds() {
      const at = new Map(expect.map((w, i) => [`${w.surah}:${w.ayah}:${w.word}`, i])), units = [], wordOfUnit = [];
      const ayahs = [...new Set(expect.map(w => `${w.surah}:${w.ayah}`))];
      for (const key of ayahs) {
        const [surah, ayah] = key.split(':').map(Number), ref = await model.reference.units(surah, ayah), extra = quran.shift(surah, ayah, ref);
        for (let i = 0; i < ref.units.length; i++) {
          const w = at.get(`${surah}:${ayah}:${Math.max(0, ref.words[i] - extra) + 1}`);
          // the word bar is no sound, and a word of this ayah can be on another page
          if (ref.units[i] !== model.tokens.wordBar && w !== undefined) { units.push(ref.units[i]); wordOfUnit.push(w); }
        }
      }
      return { units, wordOfUnit };
    }
    // `said` is the next word of the page that the reader must say. `frames` keeps every
    // frame since the take began, so the follower can read again from the start once the
    // place is known. `lost` counts mistakes in a row: after three the place is sought again.
    let place = null, mistakes = 0, follow = null, frames = [], lost = 0, skip = 0;
        // `from` is the word where the recitation began, and `sinceMs` the time of its first
    // sound: the follower reads the frames again from that time, and not the words said
    // before it, such as the basmalah.
    async function startFollowing(from, sinceMs) {
      const { units, wordOfUnit } = await pageSounds();
      said = from; follow = units.length ? follower(units, wordOfUnit, from) : null;
      if (sinceMs !== undefined && follow) for (const f of frames) for (let i = 0; i < f.n; i++) if ((f.first + i) * f.ms >= sinceMs) advance(follow.step(f.lp, i * f.classes));
    }
    function advance(change) {
      if (!change) return;
      if (change.from !== undefined) said = change.from;
      if (change.said !== undefined && change.said + 1 > said) { for (let i = said; i <= change.said; i++) reveal(expect[i].index); said = change.said + 1; lost = 0; }
      if (change.mistake !== undefined) { mistakes++; lost++; wrong(expect[change.mistake].index); }
      if (change.again !== undefined) lost++;
    }
    async function hear(chunk) {
      const head = chunk.heads && chunk.heads.get('log_probs');
      if (head) frames.push({ lp: head.values, n: head.frames, classes: head.classes, first: chunk.firstFrame, ms: head.frameMs });
      if (follow) {
        if (head) for (let i = 0; i < head.frames; i++) advance(follow.step(head.values, i * head.classes));
        // every word of this page was said: the recitation goes on to the next page
        if (said >= expect.length && window.MUSHAF.view.page < 604 && held.includes(window.MUSHAF.view.page + 1)) { await show(window.MUSHAF.view.page + 1); await maskPage(); frames = []; await startFollowing(0); }
        // the reader left this place: seek the place again, in what is heard from now on
        if (lost >= 3) { follow = null; place = null; lost = 0; skip = (chunk.decoded.tokens || []).length; frames = []; }
      }
      if (!follow) {
        // the sounds heard so far: every token but the rest, the word bar and a foreign sound
        const tokens = (chunk.decoded.tokens || []).slice(skip).filter(t => t.id !== model.tokens.blank && t.id !== model.tokens.wordBar && t.id < model.tokens.count - 1);
        const all = tokens.map(t => t.id);
        // nothing was heard yet: the invitation to recite stays on the card
        if (!all.length) return;
        const opening = afterOpening(all);
        const hit = opening ? locate(opening.sounds) : null;
        if (!hit) { status(t('vSeek')); return; }
        // The reader can recite from any page, and from any word of it. Nothing shows until
        // what was heard is in one place only.
        let first = begin(opening.sounds, hit);
        // in the first surah the basmalah is the first ayah, so there it is part of the recitation
        if (opening.basmalah && first === 4) first = 0;
        const pg = quran.page(first);
        if (!held.includes(pg)) { status(t('vNoPage', quran.surah(first), quran.ayah(first), pg)); return; }
        await show(pg);
        await maskPage(); place = first;
        // The words before the first word stay hidden. The follower reads again from the first
        // sound of the run that was found.
        const since = tokens[Math.max(0, all.length - hit.m)].firstMs - 240;
        await startFollowing(Math.min(expect.length - 1, first - quran.firstOf(pg)), since);
      }
      const now = expect[Math.min(said, expect.length - 1)];
      status(t('vAt', now.surah, now.ayah, window.MUSHAF.view.page, said, expect.length, mistakes));
    }
    let held = [];
    // One client for the page, made when the reader asks: the model, the Quran's sounds and a
    // recorded recitation are then ready, so a later press has nothing to wait for.
    async function prepare() {
      if (!window.QuranLab) await new Promise((ok, bad) => { const s = document.createElement('script'); s.src = 'https://web.quranlab.ai/4/loader.js'; s.crossOrigin = 'anonymous'; s.onload = ok; s.onerror = () => { s.remove(); bad(new Error('loader')); }; document.head.append(s); });
      const client = await window.QuranLab.TajweedClient.create({ key: cfg().quranlabKey });
      const ready = await client.model();
      model = ready;
      try {
        await wholeQuran();
        // Surah 112 is on the last page, so the reader sees the place being found. Al-Husary's
        // murattal recitation is slow and clear. The model takes mono sound at 16 kHz.
        const info = await (await fetch(`${API()}/v4/recitations/mahmoud-husary/r1/surahs/112`)).json(), files = info.data.files;
        const url = (files.mp3_64 || files.original || Object.values(files)[0]).url;
        const decoded = await new OfflineAudioContext(1, RATE, RATE).decodeAudioData(await (await fetch(url)).arrayBuffer());
        const off = new OfflineAudioContext(1, Math.ceil(decoded.duration * RATE), RATE), src = off.createBufferSource();
        src.buffer = decoded; src.connect(off.destination); src.start();
        sample = { url, samples: (await off.startRendering()).getChannelData(0) };
      } catch (e) { model = null; throw e; }
    }
    // The recorded sample: the model gets the samples that the reader has already heard, and
    // no more, so a word never shows before its sound. The browser can refuse to play sound:
    // then the feed keeps its own clock, and the words still show at the reciter's pace.
    function recorded() {
      const session = model.session(), audio = new Audio(sample.url), played = audio.play().then(() => true, () => false);
      const feed = (async () => {
        const playing = await played, t0 = performance.now(), samples = sample.samples;
        for (let sent = 0; sent < samples.length && busy;) {
          const heardTo = playing ? (audio.ended ? Infinity : audio.currentTime) : (performance.now() - t0) / 1000;
          const upTo = Math.min(samples.length, Math.floor(heardTo * RATE));
          if (upTo > sent) { await session.push(samples.subarray(sent, upTo)); sent = upTo; }
          await new Promise(r => setTimeout(r, 60));
        }
        audio.pause(); await session.finish();
      })();
      feed.catch(e => { console.error(e); status(t('vFail', e.code || e.message)); });
      return { session, feed };
    }
    // A second press, or a page that the reader left, ends the take.
    function stop() { if (!busy) return; busy = false; if (live) live.finish().catch(() => {}); }
    async function take(fromRecording) {
      if (busy) { stop(); return; }
      busy = fromRecording ? 'sample' : 'mic';
      try {
        // The browser gives the microphone, and lets sound play, only in answer to a press. So
        // the take starts as the first thing in the handler, with nothing to wait for before it.
        try { tones = tones || new AudioContext(); } catch { /* the mistake sound is optional */ }
        let feed = null;
        if (fromRecording) ({ session: live, feed } = recorded());
        // The take goes on through the reader's pauses, until the reader stops it.
        else live = await model.listen();
        place = null; mistakes = 0; follow = null; frames = []; lost = 0; skip = 0;
        buttons(); await maskPage(); status(t(fromRecording ? 'vClipRun' : 'vStart'));
        for await (const chunk of live.chunks) if (chunk.decoded) await hear(chunk);
        if (feed) await feed;
      } catch (e) { console.error(e); status(t('vFail', e.code || e.message)); }
      busy = false; live = null; buttons();
    }

    // the part of the hiding tool: prepare once, then recite or try the recording
    function panel(box) {
      const { button } = window.UI;
      box.append(el('h3', '', t('vTitle')));
      if (!cfg().quranlabKey) { box.append(el('p', 'note', t('vOff'))); return; }
      line = el('p', 'fine', told); line.setAttribute('role', 'status');
      const row = el('div', 'row');
      buttons = () => {
        row.textContent = '';
        if (!model) {
          const b = button(t('vReady'), null, async () => {
            b.disabled = true; status(t('vLoading'));
            try { held = await pagesOf(state.mushaf); await prepare(); status(''); buttons(); } catch (e) { console.error(e); status(t('vFail', e.code || e.message)); b.disabled = false; }
          });
          b.dataset.voice = 'ready'; row.append(b); return;
        }
        const mic = button(t(busy === 'mic' ? 'vStop' : 'vMic'), null, () => take(false)), clip = button(t(busy === 'sample' ? 'vStop' : 'vClip'), null, () => take(true));
        mic.disabled = busy === 'sample'; clip.disabled = busy === 'mic'; mic.dataset.voice = 'mic'; clip.dataset.voice = 'clip'; row.append(mic, clip);
      };
      buttons();
      box.append(row, line, el('p', 'fine', t('vFine')), el('p', 'fine', t('vShare')));
    }
    document.addEventListener('visibilitychange', () => { if (document.hidden) stop(); });
    on('mushaf', async () => { stop(); held = await pagesOf(state.mushaf); });
    // showing the words again ends the take
    window.MUSHAF.on(keys => { if (keys.includes('hide') && !window.MUSHAF.view.hide) stop(); });
    window.VOICE = { panel, stop, get busy() { return busy; }, get said() { return said; } };
})();
