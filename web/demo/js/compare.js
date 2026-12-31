// The same pages shown five ways, measured on the reader's device when asked: bytes read from
// the server, time to open and draw, and memory where a page can know it.
(function () {
  'use strict';
  const { CanvasRenderer, QvpEngine } = window.QVP;
  const { state, on, t, el, pad, base, bytes, info, pagesOf, words } = window.SITE;
  const $ = id => document.getElementById(id);
  words({
    navCompare: ['المقارنة', 'Comparison'], cmpTitle: ['طرق عرض صفحة المصحف', 'Ways to show a mushaf page'],
    cmpLead: ['خمس طرق: ما تتيحه كل واحدة، وحجم ملفاتها وزمن فتحها على جهازك.', 'Five ways: what each one allows, and the size of its files and the time to open them on your device.'],
    cmpRun: ['بدء القياس', 'Measure'], cmpRunning: ['جارٍ القياس', 'Measuring'], cmpCount: ['عدد الصفحات', 'Number of pages'],
    cmp1: ['صفحة واحدة', '1 page'], cmp10: ['10 صفحات', '10 pages'], cmp50: ['50 صفحة', '50 pages'],
    cmpDone: ['هذه نتائج جهازك، وتختلف من جهاز إلى آخر ومن قياس إلى آخر.', 'These are the results of your device. They differ from one device and one run to another.'],
    cmpFail: ['تعذّر القياس.', 'The measure did not finish.'], cmpNone: ['غير متوفر في هذا البناء', 'Not in this build'],
    cmpWhole: ['ملفات صفحات المصحف كاملًا في Quran Engine، طبعة {}: {}.', 'The page files of the whole mushaf in Quran Engine, print of {}: {}.'],
    cmpHow: ['طريقة القياس', 'How it is measured'],
    how1: ['يقرأ كل قياس ملفاته من الخادم دون ذاكرة مؤقتة، ولا يستعمل نتائج قياس سابق. الصفحات من مصحف المدينة، بدءًا من الصفحة 3.', 'Each run reads its files from the server with no cache and reuses no earlier result. The pages are of the Madinah mushaf, from page 3.'],
    how2: ['يشمل زمن المحرّك فك ملف الصفحة وبناء مساراتها ورسمها بعرض 1080 بكسل، ثم ترتيب المتصفح للإطار ورسمه، ويشمل أول تشغيل. ولـ SVG القراءة والإضافة إلى الصفحة، وللصور فك الضغط والرسم، وللخطوط فك الخط وعرض نص الصفحة به. لا يشمل التحميل من الشبكة.', 'The engine’s time holds decoding the page file, building its paths and drawing it 1080 pixels wide, then the browser’s layout and paint of that frame, first run included. For SVG it holds parsing and adding to the page; for images decoding and drawing; for fonts decoding the font and setting the page’s text. It leaves out the network.'],
    how6: ['رقم «متوسط زمن رسم الصفحة» في قسم 604 صفحات أصغر لأنه يقيس غير ذلك: صفحة مصغّرة، وفك الملف والرسم وحدهما، دون انتظار المتصفح لرسم الإطار.', 'The mean time in the section of 604 pages is smaller because it measures something else: a small page, decoding and drawing only, without waiting for the browser to paint the frame.'],
    how3: ['الصور ملفات PNG يصنعها متصفحك من رسم المحرّك بعرض 1080 بكسل.', 'The images are PNG files that your browser makes from the engine’s drawing, 1080 pixels wide.'],
    how4: ['خط الصفحة (QPC، نسخة التجويد الملوّنة) وخط حفص يعرضان كلمات الصفحة في سطور تختلف عن سطور المصحف.', 'A page font (QPC, the coloured tajweed version) and the Hafs font set the words on lines that differ from the mushaf’s.'],
    how5: ['الذاكرة: للمحرّك مقدار الزيادة في ذاكرته والصفحات مفتوحة، وللصور حجمها بعد فك ضغطها. لا يتيح المتصفح قياس ذاكرة SVG والخطوط.', 'Memory: for the engine, how much its memory grew with the pages open; for images, their size once decoded. A browser gives no measure for SVG or fonts.'],
    wSvg: ['SVG', 'SVG'], wImg: ['صور PNG', 'PNG images'], wQpc: ['خطوط الصفحات (QPC)', 'Page fonts (QPC)'], wHafs: ['خط حفص مع النص', 'Hafs font and text'],
    rLines: ['سطور الطبعة في الملف', 'The lines of the print are in the file'], rZoom: ['الوضوح عند التكبير', 'Sharp when zoomed'],
    rWord: ['الكلمة عنصر مستقل', 'A word is a part of its own'], rPart: ['الحرف أو العلامة عنصر مستقل', 'A letter or a mark is a part of its own'],
    rTap: ['تحديد الكلمة عند الضغط', 'Finding the tapped word'], rReflow: ['إعادة توزيع الكلمات عند التكبير', 'Reflow at a larger size'],
    rSize: ['حجم الملفات المقاسة', 'Size of the files measured'], rTime: ['متوسط زمن فتح الصفحة ورسمها', 'Mean time to open and draw a page'], rMemory: ['الذاكرة', 'Memory'],
    yes: ['نعم', 'Yes'], no: ['لا', 'No'],
    noData: ['لا، تأتي مع بيانات أخرى', 'No, they come with other data'], noBlur: ['لا بعد حدّ دقة الصورة', 'Not past the image’s resolution'],
    wGlyph: ['نعم، كل كلمة محرف', 'Yes, a word is a glyph'], wText: ['نعم، في النص', 'Yes, in the text'], wPixels: ['لا، الصورة نقاط', 'No, an image is pixels'],
    pLayer: ['نعم، مع طبقة الحروف', 'Yes, with the letter layer'], pSvg: ['العلامات نعم، والحروف في نسخة الحروف من الملفات', 'Marks yes; letters in the letters edition of the files'],
    pGlyph: ['لا، الكلمة محرف واحد', 'No, a word is one glyph'], pChar: ['محرف في النص', 'A character in the text'],
    tapIn: ['في المحرّك، حتى بين الكلمات', 'In the engine, between words too'], tapDev: ['ممكن، يبنيه المطوّر', 'Possible, the developer builds it'], tapBox: ['يحتاج إلى إحداثيات معدّة', 'Needs prepared boxes'],
    flowIn: ['في المحرّك', 'In the engine'], flowBox: ['ممكن، بقص الصور بإحداثيات معدّة', 'Possible, by cutting at prepared boxes'], flowText: ['يوزّعه المتصفح بخط حفص', 'The browser does it, in the Hafs font'],
  });
  const WAYS = ['qvp', 'svg', 'img', 'qpc', 'hafs'];
  const title = w => ({ qvp: 'Quran Engine', svg: t('wSvg'), img: t('wImg'), qpc: t('wQpc'), hafs: t('wHafs') }[w]);
  // [row, then each way: its words and whether it is yes, in part or no]
  const CAN = [
    ['rLines', 'yes y', 'yes y', 'yes y', 'noData n', 'noData n'],
    ['rZoom', 'yes y', 'yes y', 'noBlur n', 'yes y', 'yes y'],
    ['rWord', 'yes y', 'yes y', 'wPixels n', 'wGlyph y', 'wText y'],
    ['rPart', 'pLayer y', 'pSvg h', 'wPixels n', 'pGlyph n', 'pChar h'],
    ['rTap', 'tapIn y', 'tapDev h', 'tapBox h', 'tapDev h', 'tapDev h'],
    ['rReflow', 'flowIn y', 'tapDev h', 'flowBox h', 'tapDev h', 'flowText y'],
  ];
  let found = null;                                  // what the last run measured, by way

  // a number with its unit reads left to right, also inside Arabic
  const ltr = s => '\u2066' + s + '\u2069';
  const mb = b => ltr((b / 1048576).toFixed(b < 10485760 ? 2 : 1) + ' MB');
  const ms = v => ltr(v.toFixed(v < 100 ? 1 : 0) + ' ms');

  function table() {
    const box = $('cmpTable'); box.textContent = '';
    const head = box.createTHead().insertRow(); head.append(el('td'));
    for (const w of WAYS) { const th = el('th', '', title(w)); th.scope = 'col'; head.append(th); }
    const body = box.createTBody();
    const row = (name, cell) => { const tr = body.insertRow(), th = el('th', '', t(name)); th.scope = 'row'; tr.append(th); WAYS.forEach((w, i) => cell(tr.insertCell(), w, i)); };
    for (const [name, ...cells] of CAN) row(name, (td, w, i) => { const [key, c] = cells[i].split(' '); td.textContent = t(key); td.className = c; });
    const measured = (name, value) => row(name, (td, w) => { const r = found?.[w]; td.textContent = !found ? '—' : r ? value(r) : t('cmpNone'); });
    measured('rSize', r => mb(r.bytes));
    measured('rTime', r => ms(r.time / r.count));
    measured('rMemory', r => (r.memory ? mb(r.memory) : '—'));
  }

  // One timer for every way. The work runs at the start of a frame; a message that it posts
  // arrives after the browser has laid out and painted that frame.
  const timed = work => new Promise((resolve, reject) => requestAnimationFrame(() => {
    const t0 = performance.now();
    try { work(); } catch (e) { reject(e); return; }
    const ch = new MessageChannel();
    ch.port1.onmessage = () => { resolve(performance.now() - t0); ch.port1.close(); };
    ch.port2.postMessage(0);
  }));

  async function run(count) {
    const have = (await info()).measure || {}, mushaf = (await pagesOf('1441')).length ? '1441' : '1405';
    const held = (await pagesOf(mushaf)).filter(n => n >= 3), numbers = held.slice(0, count), stamp = Date.now(), W = 1080;
    const fresh = async url => new Uint8Array(await (await fetch(`${url}?run=${stamp}`, { cache: 'no-store' }).then(r => { if (!r.ok) throw new Error(`${url} ${r.status}`); return r; })).arrayBuffer());
    const sum = list => list.reduce((a, x) => a + (x.length ?? x.size), 0);
    // a box the browser lays out and paints: almost clear, so the paint still happens
    const stages = [];
    const stage = () => { const h = document.body.appendChild(el('div')); h.className = 'bench-stage'; h.setAttribute('aria-hidden', 'true'); stages.push(h); return h; };
    let last = null;
    const painted = async work => { const time = await timed(work); if (last) last.style.visibility = 'hidden'; return time; };
    const sheet = (host, tag) => { const e = host.appendChild(el(tag)); e.className = 'bench-sheet'; return (last = e); };
    const out = { qvp: null, svg: null, img: null, qpc: null, hafs: null }, faces = [];
    let own = null;
    try {
      // the engine: decode each page file and draw it; every page stays open, as in a reader
      const files = [];
      for (const n of numbers) files.push(await fresh(base(mushaf) + pad(n) + '.qvp'));
      own = await QvpEngine.init(await bytes('qvp_ffi.wasm'));
      const before = own.mem.buffer.byteLength, open = [], canvases = [], host = stage();
      let time = 0;
      for (const f of files) time += await painted(() => {
        const p = own.loadPage(f), c = sheet(host, 'canvas'); c.style.height = `${W * 550 / 345}px`;
        new CanvasRenderer(c).draw(p, undefined, 1);
        open.push(p); canvases.push(c);
      });
      out.qvp = { count, time, bytes: sum(files), memory: own.mem.buffer.byteLength - before };
      const texts = open.map(p => p.words.map(w => p.wordText(w.index)).join(' '));

      // images: the same drawing as PNG files, then decode and draw each one
      const blobs = [];
      for (const c of canvases) blobs.push(await new Promise(r => c.toBlob(r, 'image/png')));
      const wall = stage(); let decoded = 0; time = 0;
      for (const blob of blobs) {
        const t0 = performance.now(), bmp = await createImageBitmap(blob); time += performance.now() - t0;
        time += await painted(() => { const c = sheet(wall, 'canvas'); c.width = bmp.width; c.height = bmp.height; c.getContext('2d').drawImage(bmp, 0, 0); });
        decoded += bmp.width * bmp.height * 4; bmp.close();
      }
      out.img = { count, time, bytes: sum(blobs), memory: decoded };

      // SVG: read each file and put it in the page, as an app must to reach its words
      if (mushaf === '1441' && have.svg >= count) {
        const list = [], into = stage(); time = 0;
        for (const n of numbers) list.push(await fresh(`measure/${pad(n)}.svg`));
        for (const f of list) {
          const t0 = performance.now();
          const doc = new DOMParser().parseFromString(new TextDecoder().decode(f), 'image/svg+xml');
          const parse = performance.now() - t0;
          // the file is data: nothing in it may run
          for (const bad of doc.querySelectorAll('script, foreignObject, iframe, object, embed')) bad.remove();
          for (const node of doc.querySelectorAll('*')) for (const a of [...node.attributes]) if (/^on/i.test(a.name) || /^\s*javascript:/i.test(a.value)) node.removeAttribute(a.name);
          time += parse + await painted(() => sheet(into, 'div').append(document.importNode(doc.documentElement, true)));
        }
        out.svg = { count, time, bytes: sum(list) };
      }

      // fonts: decode a font, set the page's text in it, and let the browser paint it
      const fonts = async (way, urlOf, textOf) => {
        const into = stage(), seen = new Map(); let time = 0, size = 0;
        for (let i = 0; i < count; i++) {
          const url = urlOf(i), text = await textOf(i); size += new TextEncoder().encode(text).length;
          let family = seen.get(url), data = null;
          if (!family) { data = await fresh(url); size += data.length; }
          const t0 = performance.now();
          if (!family) { family = `bench-${way}-${stamp}-${i}`; const face = new FontFace(family, data); await face.load(); document.fonts.add(face); faces.push(face); seen.set(url, family); }
          time += performance.now() - t0;
          time += await painted(() => { const line = sheet(into, 'div'); line.style.fontFamily = family; line.textContent = text; });
        }
        out[way] = { count, time, bytes: size };
      };
      if (mushaf === '1441' && have.qpc >= count) await fonts('qpc', i => `measure/qpc-${pad(numbers[i])}.woff2`,
        async i => JSON.parse(new TextDecoder().decode(await fresh(`measure/qpc-${pad(numbers[i])}.json`))).map(c => String.fromCodePoint(c)).join(' '));
      if (have.hafs) await fonts('hafs', () => 'measure/hafs.woff2', i => texts[i]);
    } finally {
      for (const s of stages) s.remove();
      for (const f of faces) document.fonts.delete(f);
      if (own) own.free();
    }
    return out;
  }

  window.SCENES.compare = () => {
    const say = async () => {
      table();
      const now = $('cmpPages').value || '10';
      $('cmpPages').textContent = '';
      for (const n of [1, 10, 50]) { const o = el('option', '', t('cmp' + n)); o.value = n; $('cmpPages').append(o); }
      $('cmpPages').value = now;
      $('cmpHowList').textContent = '';
      for (let i = 1; i <= 6; i++) $('cmpHowList').append(el('li', '', t('how' + i)));
      const whole = (await info()).mushafs['hafs-kfgqpc-' + state.mushaf];
      $('cmpWhole').textContent = whole && whole.pages === 604 ? t('cmpWhole', t('y' + state.mushaf), mb(whole.bytes)) : '';
    };
    say(); on('lang', say); on('mushaf', say);
    $('cmpRun').onclick = async () => {
      const button = $('cmpRun'); button.disabled = true; found = null; table();
      $('cmpNote').textContent = t('cmpRunning');
      try {
        const count = Math.min(+$('cmpPages').value, (await pagesOf('1441')).filter(n => n >= 3).length || Infinity);
        found = await run(count); $('cmpNote').textContent = t('cmpDone');
      } catch (e) { console.error(e); $('cmpNote').textContent = t('cmpFail'); }
      table(); button.disabled = false;
    };
    return true;
  };
})();
