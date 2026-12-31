// The platforms: each with its install line and the short sample the README prints (from
// snippets/), and what the tests ran on each of them (abilities.js, written by build.py).
(function () {
  'use strict';
  const { state, set, on, t, el, words } = window.SITE;
  const $ = id => document.getElementById(id);
  words({
    navPlatforms: ['المنصات', 'Platforms'], platTitle: ['المنصات', 'Platforms'],
    platLead: ['المحرّك مكتوب بلغة Rust، وله حزمة لكل منصة.', 'The engine is written in Rust, with a package for each platform.'],
    package: ['صفحة الحزمة', 'The package'], repo: ['المستودع على GitHub', 'The repository on GitHub'], allDocs: ['التوثيق', 'Documentation'],
    abTitle: ['ما شُغّل بالاختبارات على كل منصة', 'What the tests ran on each platform'], ability: ['الإمكانية', 'Ability'],
    abRan: ['شُغّل بالاختبار', 'Ran in a test'], abAbsent: ['غير متوفر', 'Not there'],
    ab_page: ['رسم الصفحة', 'Drawing a page'], ab_tap: ['تحديد الكلمة عند الضغط', 'Finding the tapped word'], ab_search: ['البحث', 'Search'],
    ab_copy: ['النسخ', 'Copying'], ab_colour: ['التلوين', 'Colouring'], ab_hide: ['الإخفاء', 'Hiding'], ab_highlight: ['التظليل', 'Highlighting'],
    ab_dress: ['الزخرفة', 'Ornaments'], ab_tajweed: ['التجويد', 'Tajweed'], ab_reflow: ['إعادة توزيع السطور', 'Reflow'], ab_export: ['التصدير', 'Export'],
    ab_passage: ['المقاطع', 'Passages'], ab_letters: ['الحروف', 'Letters'],
  });
  const PACKAGE = {
    web: 'https://www.npmjs.com/package/@quran.ws/engine', rn: 'https://www.npmjs.com/package/@quran.ws/qvp-react-native',
    flutter: 'https://pub.dev/packages/qvp_flutter', android: 'https://central.sonatype.com/artifact/ws.quran/qvp-android',
    ios: 'https://github.com/quran-ws/quran-engine/tree/main/packages/ios/QvpKit',
  };
  const { PLATFORMS, paint, copyButton } = window.CODE;
  const link = (href, key) => { const a = el('a', 'btn', t(key)); a.href = href; return a; };

  function show() {
    const p = PLATFORMS.find(x => x.id === state.platform);
    for (const b of $('platTabs').children) b.setAttribute('aria-pressed', String(b.value === p.id));
    const install = $('platInstall'), code = el('code', '', p.install); code.dir = 'ltr'; code.tabIndex = 0;
    install.textContent = ''; install.append(code, copyButton(() => p.install));
    const sample = window.SNIPPETS[p.id].readme;
    paint($('platSample'), sample);
    $('platSample').setAttribute('aria-label', p.name);
    $('platLinks').textContent = '';
    $('platLinks').append(copyButton(() => sample), link(PACKAGE[p.id], 'package'), link('/docs/', 'allDocs'), link('/docs/api/', 'api'), link('https://github.com/quran-ws/quran-engine', 'repo'));
  }
  function table() {
    const rows = window.ABILITIES || [], box = $('abTable');
    $('abilities').hidden = !rows.length; box.textContent = '';
    if (!rows.length) return;
    const head = box.createTHead().insertRow();
    for (const name of [t('ability'), ...PLATFORMS.map(p => p.name)]) { const th = el('th', '', name); th.scope = 'col'; head.append(th); }
    const body = box.createTBody();
    for (const [ability, by] of rows) {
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
  for (const p of PLATFORMS) { const b = el('button', '', p.name); b.type = 'button'; b.value = p.id; b.onclick = () => set('platform', p.id); $('platTabs').append(b); }
  window.SCENES.platforms = () => { show(); table(); on('platform', show); on('lang', () => { show(); table(); }); return true; };
})();
