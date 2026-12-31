// Downloading: each platform with its install command, its package, its files, its docs and the
// short sample the README prints (from snippets/), then the page data. Below, what the tests ran
// on each platform (abilities.js, written by build.py).
(function () {
  'use strict';
  const { on, t, el, words } = window.SITE;
  const $ = id => document.getElementById(id);
  words({
    navPlatforms: ['التحميل', 'Download'], platTitle: ['التحميل', 'Download'],
    platLead: ['المحرّك مكتوب بلغة Rust، وله حزمة لكل منصة.', 'The engine is written in Rust, with a package for each platform.'],
    docsLink: ['التوثيق', 'Documentation'], exampleLink: ['ملف المثال', 'The example file'], exampleCode: ['كود المثال', 'Example code'],
    releaseFiles: ['{} في أحدث إصدار على GitHub', '{} in the latest GitHub release'], packageUrl: ['عنوان الحزمة', 'The package address'],
    dataTitle: ['بيانات الصفحات', 'Page data'], dataRelease: ['الإصدار data-v1.1.0 على GitHub', 'The data-v1.1.0 release on GitHub'],
    dataManifest: ['فهرس ملفات طبعة {} على CDN', 'The file list of the {} print on the CDN'],
    dataSize: ['الملف المجمّع {}', 'The bundle is {}'], dataTar: ['{} لطبعة {}', '{} for the {} print'],
    abTitle: ['ما شُغّل بالاختبارات على كل منصة', 'What the tests ran on each platform'], ability: ['الإمكانية', 'Ability'],
    abRan: ['شُغّل بالاختبار', 'Ran in a test'], abAbsent: ['غير متوفر', 'Not there'],
    'ab_draw page': ['رسم الصفحة', 'Drawing a page'], 'ab_tap a word': ['تحديد الكلمة عند الضغط', 'Finding the tapped word'], ab_search: ['البحث', 'Search'],
    ab_copy: ['النسخ', 'Copying'], 'ab_colour a letter': ['تلوين الحرف', 'Colouring a letter'], ab_hide: ['الإخفاء', 'Hiding'], ab_highlight: ['التظليل', 'Highlighting'],
    'ab_undress and dress': ['تغيير الزخارف', 'Changing the ornaments'], ab_tajweed: ['التجويد', 'Tajweed'], ab_reflow: ['إعادة توزيع السطور', 'Reflow'], 'ab_crop and export': ['القص والتصدير', 'Cropping and export'],
    'ab_recite follow': ['متابعة التلاوة', 'Following a recitation'], ab_ornaments: ['ملفات الزخارف', 'Ornament files'],
    ab_passage: ['المقاطع', 'Passages'], ab_letters: ['الحروف', 'Letters'],
  });
  const REPO = 'https://github.com/quran-ws/quran-engine', RELEASE = REPO + '/releases/latest', EXAMPLE = REPO + '/blob/main/snippets/';
  const { PLATFORMS, paint, copyButton } = window.CODE;
  // [id, name, command, [store, label], a file of the release, docs, example]
  const of = id => PLATFORMS.find(p => p.id === id);
  const ROWS = [
    ['web', 'Web', of('web').install, ['https://www.npmjs.com/package/@quran.ws/engine', 'npm'], null, '/docs/quickstart/', 'web/page.mjs'],
    ['rn', 'React Native', of('rn').install, ['https://www.npmjs.com/package/@quran.ws/qvp-react-native', 'npm'], null, '/docs/react-native/', 'react-native/Page.tsx'],
    ['flutter', 'Flutter', of('flutter').install, ['https://pub.dev/packages/qvp_flutter', 'pub.dev'], null, '/docs/flutter/', 'flutter/page.dart'],
    ['android', 'Android', of('android').install, ['https://central.sonatype.com/artifact/ws.quran/qvp-android', 'Maven Central'], '.aar', '/docs/android/', 'android/PageActivity.kt'],
    ['ios', 'iOS · macOS', of('ios').install, [REPO, 'Swift Package'], 'QvpEngine.xcframework.zip', '/docs/ios/', 'ios/PageViewController.swift'],
    ['rust', 'Rust', 'cargo add qvp-core', ['https://crates.io/crates/qvp-core', 'crates.io'], null, 'https://docs.rs/qvp-core', null],
  ];
  // the sizes the CDN manifests and the release state for data 1.0.0, in MB
  const DATA = [['1441', '28.3', '54.0'], ['1405', '69.0', '91.5']];
  // a Latin name or a size inside Arabic words keeps its own direction
  const ltr = text => '\u2066' + text + '\u2069';
  const link = (href, text) => { const a = el('a', '', text); a.href = href; return a; };
  const command = text => {
    const line = el('div', 'platline'), code = el('code', '', text); code.dir = 'ltr'; code.tabIndex = 0;
    line.append(code, copyButton(() => text)); return line;
  };
  const opened = new Set();
  function sample(id, name) {
    const d = el('details', 'how'), pre = el('pre', 'sample'); pre.dir = 'ltr'; pre.tabIndex = 0; pre.setAttribute('aria-label', name);
    const fill = () => { if (!pre.textContent) paint(pre, window.SNIPPETS[id].readme); };
    d.append(el('summary', '', t('exampleCode')), pre, copyButton(() => window.SNIPPETS[id].readme));
    if (opened.has(id)) { d.open = true; fill(); }
    d.ontoggle = () => { if (d.open) { opened.add(id); fill(); } else opened.delete(id); };
    return d;
  }

  function show() {
    const list = $('dlList'); list.textContent = '';
    for (const [id, name, text, [store, label], file, docs, example] of ROWS) {
      const row = el('li'), links = el('p', 'links');
      row.dataset.platform = id;
      links.append(link(store, label));
      if (id === 'ios') links.lastChild.textContent = `${t('packageUrl')} (${ltr('Swift Package')})`;
      if (file) links.append(link(RELEASE, t('releaseFiles', ltr(file))));
      links.append(link(docs, t('docsLink')));
      if (example) links.append(link(EXAMPLE + example, t('exampleLink')));
      row.append(el('h3', '', name), command(text), links);
      if (example) row.append(sample(id, name));
      list.append(row);
    }
    const data = $('dlData'); data.textContent = '';
    const release = el('p', 'links');
    release.append(link(REPO + '/releases/tag/data-v1.1.0', t('dataRelease')), el('span', '', DATA.map(([y, , tar]) => t('dataTar', ltr(tar + ' MB'), y)).join(' · ')));
    data.append(el('h3', '', t('dataTitle')), release);
    for (const [y, bundle] of DATA) {
      const p = el('p', 'links');
      p.append(link(`https://cdn.quran.ws/qvp/v1.1.0/hafs-kfgqpc-${y}/manifest.json`, t('dataManifest', y)), el('span', '', t('dataSize', ltr(bundle + ' MB'))));
      data.append(p);
    }
    ornamentList(data);
  }
  // the ornament files of the two mushafs of this page, with their sizes from the release's list
  function ornamentList(data) {
    const box = el('div', 'ornfiles');
    data.append(box);
    window.SITE.lazy(box, window.MUSHAF.ornamentFiles, (have, box) => {
      box.append(el('h4', '', t('ornFiles')));
      for (const [y] of DATA) {
        const p = el('p', 'links');
        p.append(el('span', '', t('ornOf', y)));
        for (const kind of ['all', 'page-frames', 'surah-headers', 'ayah-markers', 'margin-frames', 'opening-frames', 'labels']) {
          const bytes = have.get(`hafs-kfgqpc-${y}/${kind}`);
          if (bytes) p.append(link(`${window.QVP_ORN}hafs-kfgqpc-${y}/${kind}.qvo`, `${t('orn_' + kind)} ${ltr(Math.max(1, Math.round(bytes / 1000)) + ' KB')}`));
        }
        box.append(p);
      }
      const all = el('p', 'links'); all.append(link(window.QVP_ORN + 'manifest.json', t('ornList'))); box.append(all);
    }, window.MUSHAF.have);
  }
  function table() {
    const rows = window.ABILITIES || [], box = $('abTable');
    $('abilities').hidden = !rows.length; box.textContent = '';
    if (!rows.length) return;
    const head = box.createTHead().insertRow();
    for (const name of [t('ability'), ...PLATFORMS.map(p => p.name)]) { const th = el('th', '', name); th.scope = 'col'; head.append(th); }
    const body = box.createTBody();
    // reflow is the last ability wherever abilities are listed in order
    for (const [ability, by] of [...rows].sort((a, b) => (a[0] === 'reflow') - (b[0] === 'reflow'))) {
      const tr = body.insertRow(), name = t('ab_' + ability), th = el('th', '', name === 'ab_' + ability ? ability : name); th.scope = 'row'; tr.append(th);
      for (const p of PLATFORMS) {
        const [result, test] = by[p.id], ran = result === 'ran', td = tr.insertCell();
        td.className = ran ? 'y' : 'n';
        const mark = el('span', '', ran ? '✓' : '—'); mark.setAttribute('aria-hidden', 'true');
        td.append(mark, el('span', 'sr', t(ran ? 'abRan' : 'abAbsent')));
        if (test) td.title = test;
      }
    }
  }
  window.SCENES.platforms = () => { show(); table(); on('lang', () => { show(); table(); }); return true; };
})();
