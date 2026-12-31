// Downloading: the package of each platform, a link to its page in its store. Below, what the tests
// ran on each platform (abilities.js, written by build.py).
(function () {
  'use strict';
  const { on, t, el, words } = window.SITE;
  const $ = id => document.getElementById(id);
  words({
    navPlatforms: ['التحميل', 'Download'], platTitle: ['التحميل', 'Download'],
    platLead: ['المحرّك مكتوب بلغة Rust، وله حزمة لكل منصة.', 'The engine is written in Rust, with a package for each platform.'],
    abTitle: ['ما شُغّل بالاختبارات على كل منصة', 'What the tests ran on each platform'], ability: ['الإمكانية', 'Ability'],
    abRan: ['شُغّل بالاختبار', 'Ran in a test'], abAbsent: ['غير متوفر', 'Not there'],
    'ab_draw page': ['رسم الصفحة', 'Drawing a page'], 'ab_tap a word': ['تحديد الكلمة عند الضغط', 'Finding the tapped word'], ab_search: ['البحث', 'Search'],
    ab_copy: ['النسخ', 'Copying'], 'ab_colour a letter': ['تلوين الحرف', 'Colouring a letter'], ab_hide: ['الإخفاء', 'Hiding'], ab_highlight: ['التظليل', 'Highlighting'],
    'ab_undress and dress': ['تغيير الزخارف', 'Changing the ornaments'], ab_tajweed: ['التجويد', 'Tajweed'], ab_reflow: ['إعادة توزيع السطور', 'Reflow'], 'ab_crop and export': ['القص والتصدير', 'Cropping and export'],
    'ab_recite follow': ['متابعة التلاوة', 'Following a recitation'], ab_ornaments: ['ملفات الزخارف', 'Ornament files'],
    ab_passage: ['المقاطع', 'Passages'], ab_letters: ['الحروف', 'Letters'],
  });
  const REPO = 'https://github.com/quran-ws/quran-engine';
  const { PLATFORMS } = window.CODE;
  // [id, platform, package, the store it is in, its page there]
  const PACKAGES = [
    ['web', 'Web', '@quran.ws/engine', 'npm', 'https://www.npmjs.com/package/@quran.ws/engine'],
    ['rn', 'React Native', '@quran.ws/qvp-react-native', 'npm', 'https://www.npmjs.com/package/@quran.ws/qvp-react-native'],
    ['flutter', 'Flutter', 'qvp_flutter', 'pub.dev', 'https://pub.dev/packages/qvp_flutter'],
    ['android', 'Android', 'ws.quran:qvp-android', 'Maven Central', 'https://central.sonatype.com/artifact/ws.quran/qvp-android'],
    ['ios', 'iOS · macOS', 'QvpKit', 'Swift Package', REPO],
    ['rust', 'Rust', 'qvp-core', 'crates.io', 'https://crates.io/crates/qvp-core'],
  ];
  function show() {
    const list = $('dlList'); list.textContent = '';
    for (const [id, name, pack, store, href] of PACKAGES) {
      const item = el('li'), a = el('a'), code = el('code', '', pack);
      item.dataset.platform = id; a.href = href; code.dir = 'ltr';
      a.append(el('span', 'store', store), el('strong', '', name), code);
      item.append(a); list.append(item);
    }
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
