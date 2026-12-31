// The state of the site, its strings, the engine and the page data. Nothing here draws.
(function () {
  'use strict';
  const { QvpEngine } = window.QVP;
  const query = new URLSearchParams(location.search);
  const kept = k => { try { return localStorage.getItem('qvp.site.' + k) || (k === 'lang' ? localStorage.getItem('qvp.demo.lang') : null); } catch { return null; } };
  const keep = (k, v) => { try { localStorage.setItem('qvp.site.' + k, v); } catch { /* no storage */ } };
  const pick = (k, q, allowed, fallback) => [query.get(q), kept(k)].find(v => allowed.includes(v)) || fallback;

  const state = {
    lang: pick('lang', 'lang', ['ar', 'en'], 'ar'),
    theme: pick('theme', 'theme', ['light', 'dark'], matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'),
    mushaf: pick('mushaf', 'm', ['1405', '1441'], '1441'),
    platform: pick('platform', 'p', ['web', 'rn', 'flutter', 'android', 'ios'], 'web'),
  };
  const QUERY = { lang: 'lang', theme: 'theme', mushaf: 'm', platform: 'p' };
  const listeners = {};
  const on = (k, fn) => (listeners[k] || (listeners[k] = [])).push(fn);
  function set(k, v) {
    if (state[k] === v) return;
    state[k] = v; keep(k, v);
    // an address that names the setting follows the reader's choice, so a reload keeps it
    const u = new URL(location.href);
    if (u.searchParams.has(QUERY[k])) { u.searchParams.set(QUERY[k], v); history.replaceState(null, '', u); }
    apply();
    for (const fn of listeners[k] || []) fn(v);
  }

  // a step back in the history can bring an address written before the mushaf was changed
  addEventListener('popstate', () => {
    const u = new URL(location.href);
    if (u.searchParams.has('m') && u.searchParams.get('m') !== state.mushaf) { u.searchParams.set('m', state.mushaf); history.replaceState(null, '', u); }
  });

  // strings: [Arabic, English]
  const S = {
    sides: ['يسار الخط طبعة 1405، ويمينه طبعة 1441.', 'Left of the line: the print of 1405. Right of it: the print of 1441.'],
    looks: ['مظاهر جاهزة', 'Ready looks'], look_plain: ['الطبعة كما هي', 'Plain print'], look_sepia: ['ورق عاجي', 'Sepia'], look_night: ['ليلي', 'Night'], look_oneInk: ['حبر واحد', 'One ink'], look_large: ['خط كبير لضعاف البصر', 'Large text for weak sight'], look_tajweed: ['ألوان التجويد', 'Tajweed colours'],
    parts: ['أجزاء الصفحة', 'Parts of the page'], partsSay: ['اختر جزءًا من القائمة، أو اضغط عليه في الصفحة.', 'Choose a part from the list, or tap it on the page.'],
    part_frame: ['إطار الصفحة', 'Page frame'], part_header: ['رأس السورة', 'Surah header'], part_marker: ['علامة الآية', 'Ayah marker'], part_head: ['رأس الصفحة', 'Page head'], part_number: ['رقم الصفحة', 'Page number'], part_margin: ['علامة الهامش', 'Margin mark'],
    part_paper: ['الورق', 'Paper'], part_ink: ['الحبر', 'Ink'], part_highlight: ['التظليل', 'Highlight'], part_word: ['الكلمة', 'Word'], part_letter: ['الحرف', 'Letter'], part_dots: ['نقط الحروف', 'Letter dots'], part_marks: ['الحركات والضبط', 'Vowel and reading marks'], part_waqf: ['علامات الوقف', 'Pause marks'],
    design: ['الزخرفة', 'Design'], linesOnly: ['خطوط دون ألوان', 'Lines without colours'], ownColours: ['ألوان من اختيارك', 'Your own colours'], colourNo: ['اللون {}', 'Colour {}'], colour: ['اللون', 'Colour'], show: ['إظهار', 'Show'],
    size: ['الحجم', 'Size'], thickness: ['السُّمك', 'Thickness'], spacing: ['التباعد', 'Spacing'], usual: ['المعتاد', 'Usual'], smaller: ['أصغر', 'Smaller'], larger: ['أكبر', 'Larger'], thinner: ['أرفع', 'Thinner'], thicker: ['أعرض', 'Thicker'], wider: ['أوسع', 'Wider'], widest: ['الأوسع', 'Widest'],
    resetPart: ['إعادة هذا الجزء', 'Reset this part'], bookLook: ['شكل الكتاب', 'Book look'], paperSay: ['لون الورق خلفية يرسمها التطبيق تحت الصفحة.', 'The paper colour is a background the app draws under the page.'],
    bandBehind: ['خلف الكلمة', 'Behind the word'], bandInk: ['تلوين الكلمة', 'Colour the word'], pickWord: ['اضغط على كلمة في الصفحة.', 'Tap a word on the page.'], letterOf: ['الحرف', 'Letter'], labelsTogether: ['الحجم واحد لرأس الصفحة ورقمها وعلامات الهامش.', 'One size serves the page head, the number and the margin marks.'],
    noPartSnippet: ['لم يُضف بعد مثال لهذا الإعداد.', 'There is no example of this setting yet.'], hidePart: ['إخفاء جزء من الرسم', 'hiding a part of the drawing'],
    tool_find: ['البحث والنسخ', 'Search and copy'], findLabel: ['البحث', 'Search'], found: ['عدد النتائج: {}', 'Results: {}'], notFound: ['لا توجد نتائج في الصفحات المعروضة.', 'No results on the pages shown.'], findScope: ['يجري البحث في الصفحات المعروضة.', 'The search reads the pages shown.'],
    copyTitle: ['النسخ', 'Copying'], run_word: ['تحديد الكلمة', 'Select the word'], run_ayah: ['تحديد الآية', 'Select the ayah'], run_line: ['تحديد السطر', 'Select the line'], run_from: ['التحديد من الكلمة', 'Select from the word'], extendSay: ['اضغط على آخر كلمة في المدى.', 'Tap the last word of the run.'],
    withSigns: ['مع علامات الوقف والسجدة', 'With the waqf and sajdah signs'], wholeFind: ['البحث في المصحف كله', 'Search the whole mushaf'], wholeSize: ['يحمّل صفحات المصحف كلها، وعددها 604 وحجمها {} ميغابايت.', 'Loads all 604 page files, {} MB.'], wholeAt: ['الصفحة {} من 604', 'Page {} of 604'], wholeStop: ['إيقاف', 'Stop'], wholeFailed: ['تعذّر تحميل الصفحات.', 'The pages did not load.'], wholeFound: ['في المصحف كله: {}', 'In the whole mushaf: {}'], pageNo: ['ص {}', 'p. {}'], withRef: ['مع رقم الآية', 'With the reference'], copyText: ['نسخ النص', 'Copy the text'], clearSel: ['إلغاء التحديد', 'Clear the selection'], search: ['البحث', 'search'], selection: ['التحديد والنسخ', 'selection'],
    tourStart: ['بدء الجولة', 'Start the tour'], rewrite: ['كتابة الصفحة من جديد', 'Write the page again'], nextStep: ['التالي', 'Next'], yoursTitle: ['صفحتك الآن', 'Your page'],
    yoursSay: ['كل الأدوات على الصفحة نفسها، بما اخترته في الجولة، وبسطور الطبعة. العنوان في المتصفح يحمل هذه الحالة.', 'Every tool on the same page, with what you chose on the way. The address carries this state.'],
    st_word: ['كل كلمة لها موضعها', 'Every word has its place'], say_word: ['يعرف المحرّك سطر كل كلمة ورقمها وحروفها.', 'The engine knows the line, the number and the letters of every word.'], do_word: ['اضغط على كلمة في الصفحة.', 'Tap a word on the page.'],
    st_pen: ['من الصفحة إلى القلم', 'From the page to the pen'], say_pen: ['يرسم المحرّك الصفحة من ملفها في كل خطوة، فتبقى حادّة حتى حافة الحرف.', 'The engine draws the page from its file at every step, so it stays sharp down to the edge of a letter.'], do_pen: ['مرّر لتقريب الكلمة التي اخترتها.', 'Scroll to come closer to the word you chose.'],
    st_orn: ['الزخارف', 'Ornaments'], say_orn: ['الإطار ورأس السورة وعلامة الآية تُختار وحدها، ونص الصفحة كما هو.', 'The frame, the surah header and the ayah marker are chosen on their own, and the text stays as it is.'], do_orn: ['اختر إطارًا.', 'Choose a frame.'],
    st_col: ['الورق والحبر', 'Paper and ink'], say_col: ['لون الحبر ولون الورق يختارهما التطبيق.', 'The app chooses the colour of the ink and of the paper.'], do_col: ['اختر لونًا.', 'Choose a colour.'],
    st_tj: ['التجويد', 'Tajweed'], say_tj: ['تُلوّن الحروف كما في مصحف تجويد مطبوع.', 'Letters are coloured as in a printed tajweed mushaf.'], do_tj: ['اختر مصحف تجويد.', 'Choose a tajweed mushaf.'], tj_maarifa: ['دار المعرفة', 'Dar al-Maʿrifa'], tj_noor: ['لفظ نور', 'Lafz-e-Noor'],
    st_zoom: ['تكبير النص', 'Larger text'], say_zoom: ['تنتقل الكلمات إلى سطور جديدة، وتبقى كل كلمة برسمها.', 'The words move to new lines, and each keeps its drawing.'], do_zoom: ['اختر حجمًا.', 'Choose a size.'],
    st_hide: ['الإخفاء للحفظ', 'Hiding for memorising'], say_hide: ['تُخفى الكلمات وتبقى مواضعها.', 'The words are hidden and keep their places.'], do_hide: ['اكشف كلمة، أو اضغط عليها في الصفحة.', 'Uncover a word, or tap it on the page.'],
    st_recite: ['متابعة التلاوة', 'Following a recitation'], say_recite: ['تتحرك العلامة على الكلمة المقروءة، وتنقلب الصفحة معها.', 'The mark moves to the word being read, and the page turns with it.'], do_recite: ['شغّل التلاوة.', 'Play the recitation.'],
    tool_recite: ['التلاوة', 'Recitation'], play: ['تشغيل', 'Play'], pause: ['إيقاف مؤقت', 'Pause'], byWord: ['بالكلمة', 'By word'], byLetter: ['بالحرف', 'By letter'], reciter: ['القارئ', 'Reciter'],
    reciteFrom: ['تبدأ التلاوة من الكلمة المختارة. الصوت والتوقيت من MP3Quran.', 'The recitation starts at the chosen word. Sound and timings come from MP3Quran.'], reciteLoading: ['جارٍ تحميل التلاوة.', 'Loading the recitation.'], reciteFailed: ['تعذّر تحميل التلاوة.', 'The recitation did not load.'],
    moreDown: ['بقية الصفحة', 'The rest of the page'], moreUp: ['أول الصفحة', 'Back to the top of the page'], onCurve: ['نقطة على المنحنى', 'Point on the curve'], handle: ['مقبض', 'Handle'],
    what: ['مكتبة مفتوحة المصدر لعرض صفحات المصحف في التطبيقات.', 'An open-source library that shows mushaf pages in apps.'],
    openCode: ['عرض الكود', 'Show the code'], noTwin: ['لا توجد صفحة في هذا البناء تتطابق سطورها في الطبعتين.', 'No page of this build has the same lines in both prints.'],
    twinCount: ['المعروض هنا {} صفحة من الصفحات التي تتطابق كلمات سطورها في الطبعتين.', '{} of the pages that have the same words on every line in both prints are offered here.'],
    noStepSnippet: ['لا يوجد بعد مثال مختبر لهذه الخطوة على هذه المنصة.', 'There is no tested example of this step for this platform yet.'],
    aloneCode: ['رسم السطر أو الكلمة أو الحرف وحده', 'Drawing a line, a word or a letter alone'],
    noMushaf: ['طبعة {} غير متوفرة في هذا البناء.', 'This build does not hold the print of {}.'],
    navPage: ['المصحف', 'Mushaf'],
    tools: ['أدوات الصفحة', 'Page tools'], tool_custom: ['التخصيص', 'Customise'], tool_tajweed: ['التجويد', 'Tajweed'], tool_zoom: ['تكبير النص', 'Text size'], tool_hide: ['إخفاء الكلمات', 'Hide words'], tool_code: ['الكود', 'Code'],
    plainAll: ['العودة إلى الطبعة', 'Back to the print'], 
    goSurah: ['السورة', 'Surah'], goAyah: ['الآية', 'Ayah'], goJuz: ['الجزء', 'Juz'], goPageShort: ['الصفحة', 'Page'], juzNo: ['الجزء {}', 'Juz {}'], wordPanel: ['الكلمة المختارة', 'The chosen word'],
    ownOf: ['زخارف هذه الطبعة', 'Of this print'], printed: ['الأصلية في ملف الصفحة', 'As in the page file'], frame: ['إطار الصفحة', 'Page frame'], header: ['رأس السورة', 'Surah header'], marker: ['علامة الآية', 'Ayah marker'],
    fontDesign: ['تصميم خط {} ({})', 'Font design {} ({})'],
    paper: ['لون الورق', 'Paper'], ink: ['لون الحبر', 'Ink'], marks: ['لون الحركات والعلامات', 'Colour of the marks'], lowContrast: ['التباين بين الحبر والورق ضعيف، وقد تصعب القراءة.', 'The contrast of ink and paper is low and may be hard to read.'],
    scheme: ['مصحف التجويد', 'Tajweed mushaf'], noTajweed: ['دون ألوان', 'No colours'], noScheme: ['ألوان التجويد غير متوفرة لهذه الطبعة في هذا البناء.', 'This build has no tajweed colours for this print.'], noDress: ['تعذّر تطبيق هذه الزخارف على هذه الصفحة.', 'These ornaments cannot be worn by this page.'],
    tjFrom: ['الأحكام والألوان من مشروع quran-tajweed.', 'Rulings and colours from the quran-tajweed project.'], navTajweed: ['التجويد', 'Tajweed'], ornaments: ['الزخارف', 'ornaments'], colours: ['الألوان', 'colours'], zoom: ['تكبير النص', 'text size'], hide: ['الإخفاء', 'hiding'],
    printedSize: ['حجم الطبعة', 'Printed size'], zoomSay: ['عند التكبير يعيد المحرّك توزيع الكلمات على السطور، وتبقى كل كلمة برسمها. اسحب الصفحة للتنقل.', 'A larger size moves the words to new lines, and each word keeps its drawing. Drag the page to move.'], zoomOpening: ['عند تكبير النص تلبس الصفحتان الأوليان الإطار العادي بدل المزخرف.', 'With a larger text, pages 1 and 2 wear the ordinary frame in place of the decorated one.'],
    showAll: ['إظهار الكل', 'Show all'], hideWords: ['إخفاء', 'Hide'], blockWords: ['تغطية', 'Cover'], uncover: ['كشف كلمة', 'Uncover a word'], hideSay: ['اضغط على كلمة لكشفها.', 'Tap a word to uncover it.'], hideTajweed: ['الكلمة المخفية تُخفى بألوان تجويدها أيضًا.', 'A hidden word hides its tajweed colours too.'],
    noSnippetFor: ['لم يُضف بعد مثال «{}» على هذه المنصة.', 'The example of {} is not yet added for this platform.'], shareLink: ['نسخ رابط هذه الحالة', 'Copy a link to this state'], copyCode: ['نسخ الكود', 'Copy the code'],
    back: ['السابق', 'Back'], walk: ['الجولة', 'Walkthrough'],
    
    
    skipMain: ['الانتقال إلى المحتوى', 'Skip to content'], sections: ['أقسام الصفحة', 'Sections'],
    title: ['محرّك عرض صفحات المصحف', 'A rendering engine for mushaf pages'],
    lead: ['مكتبة مفتوحة المصدر ترسم صفحة المصحف كما طُبعت، وتتيح للتطبيق التعامل مع كل كلمة وحرف وعلامة فيها.',
      'An open-source library that draws a mushaf page as printed, and lets an app act on every word, letter and mark.'],
    msLabel: ['المصحف', 'Mushaf'], mushaf: ['مصحف المدينة', 'Madinah mushaf'], y1405: ['1405 هـ', '1405 AH'], y1441: ['1441 هـ', '1441 AH'],
    m1405: ['طبعة 1405 هـ', 'Print of 1405 AH'], m1441: ['طبعة 1441 هـ', 'Print of 1441 AH'],
    dark: ['داكن', 'Dark'], light: ['فاتح', 'Light'],
    navIntro: ['من الصفحة إلى الحرف', 'Page to letter'], navWall: ['604 صفحات', '604 pages'], navTwin: ['الطبعتان', 'Two prints'],
    levelsLead: ['اضغط على كلمة لعرض سطرها، ثم الكلمة وحدها، ثم حروفها.', 'Tap a word to see its line, the word alone, then its letters.'],
    line: ['السطر', 'Line'], wordLabel: ['الكلمة', 'Word'], letters: ['الحروف', 'Letters'],
    word: ['السورة {}، الآية {}، الكلمة {}', 'Surah {}, ayah {}, word {}'],
    redraw: ['إعادة رسم الصفحة', 'Redraw the page'], prev: ['الصفحة السابقة', 'Previous page'], next: ['الصفحة التالية', 'Next page'], pageNo: ['صفحة {}', 'Page {}'],
    pageAria: ['الصفحة {} من مصحف المدينة، طبعة {}. الأسهم للتنقل بين الكلمات.', 'Page {} of the Madinah mushaf, print of {}. Arrow keys move between words.'],
    failed: ['تعذّر تحميل الصفحة {}.', 'Page {} did not load.'],
    
    
    factor: ['مقدار التكبير', 'Zoom factor'], fileSize: ['حجم ملف الصفحة', 'Size of the page file'], zoomLevel: ['مستوى التكبير', 'Zoom level'],
    
    
    lensAria: ['صفحة من المصحف تُكبَّر حتى نقطة حرف', 'A mushaf page that zooms down to the dot of a letter'],
    wallTitle: ['صفحات المصحف', 'The pages of the mushaf'],
    wallLead: ['تُرسم كل صفحة من ملفها على جهازك.', 'Each page is drawn from its file on your device.'],
    openAll: ['عرض كل الصفحات', 'Show all pages'], stripAria: ['صفحات المصحف. الأسهم للتنقل، و Enter للفتح.', 'Pages of the mushaf. Arrow keys move, Enter opens.'],
    drawn: ['الصفحات المرسومة:', 'Pages drawn:'], of604: ['من 604', 'of 604'], drawTime: ['متوسط زمن فك الصفحة ورسمها مصغّرة على جهازك:', 'Mean time to decode and draw a small page on your device:'],
    wallAria: ['صفحات المصحف. الأسهم للتنقل، و Enter للفتح.', 'Pages of the mushaf. Arrow keys move, Enter opens.'],
    openPage: ['فتح الصفحة {}', 'Open page {}'], close: ['إغلاق', 'Close'],
    partial: ['هذا البناء يضم {} صفحة من هذه الطبعة.', 'This build holds {} pages of this print.'],
    twinTitle: ['الصفحة نفسها في الطبعتين', 'The same page in both prints'],
    twinMoved: ['نُقلت سطور طبعة 1405 هـ لتقابل سطور طبعة 1441 هـ.', 'The lines of the print of 1405 AH are moved to face the lines of the print of 1441 AH.'],
    twinLead: ['يرسم المحرّك الصفحة من طبعتي مجمع الملك فهد إحداهما فوق الأخرى. حرّك المنزلق للمقارنة.', 'The engine draws the page from two prints of the King Fahd Complex, one over the other. Move the slider to compare.'],
    slider: ['موضع الحد بين الطبعتين', 'Where one print ends and the other begins'],
    oneOnly: ['هذه الصفحة غير متوفرة في طبعة {} في هذا البناء.', 'This build does not hold this page of the print of {}.'],
    eachPart: ['تخصيص كل جزء', 'Customise each part'],
    zoomWay: ['طريقة التكبير', 'Way of zooming'], waySteps: ['درجات ثابتة', 'Fixed steps'], wayFree: ['حر', 'Free'], wayLens: ['عدسة (دون نقل الكلمات)', 'Lens (words stay on their lines)'],
    fill: ['محاذاة السطور', 'Line alignment'], fillCentre: ['في الوسط', 'Centred'], fillStart: ['من اليمين', 'From the right'], fillBoth: ['ضبط الطرفين', 'Justified'],
    gapsKind: ['المسافات بين الكلمات', 'Gaps between words'], gapsEven: ['متساوية', 'Even'], gapsPrinted: ['كما في الطبعة', 'As printed'],
    breaks: ['توزيع الكلمات على السطور', 'How words fill the lines'], breaksFitted: ['متوازن', 'Fitted'], breaksEven: ['سطور متقاربة', 'Even lines'], breaksGreedy: ['ملء كل سطر', 'Fill each line'],
    wordGap: ['اتساع المسافة', 'Width of the gap'], relax: ['توسيع السطر القصير', 'Opening short lines'], stretch: ['أقصى اتساع للمسافة', 'Widest gap'], lead: ['تباعد السطور', 'Line spacing'], markSize: ['حجم علامة الآية', 'Size of the ayah mark'],
    zframe: ['الإطار مع النص المكبّر', 'Frame with the larger text'],
    fillHeight: ['توزيع السطور على ارتفاع الصفحة', 'Spread the lines over the height'], padding: ['هوامش الصفحة', 'Page padding'], padTop: ['أعلى الصفحة', 'Top'], padBottom: ['أسفل الصفحة', 'Bottom'],
    loading: ['جارٍ التحميل…', 'Loading…'], loadFail: ['تعذّر التحميل.', 'It did not load.'], retry: ['إعادة المحاولة', 'Try again'],
    openingPages: ['إطارا الصفحتين 1 و2', 'Frames of pages 1 and 2'], openingPlain: ['إطار الطبعة', 'The print’s own'], openingColoured: ['الملوّن', 'Coloured'],
    ornFiles: ['ملفات الزخارف', 'Ornament files'], ornOf: ['طبعة {} هـ:', 'Print of {} AH:'], ornList: ['فهرس ملفات زخارف كل المصاحف', 'The list of ornament files of every mushaf'], orn_all: ['الكل', 'All'], 'orn_page-frames': ['الإطارات', 'Page frames'], 'orn_surah-headers': ['رؤوس السور', 'Surah headers'], 'orn_ayah-markers': ['علامات الآيات', 'Ayah marks'], 'orn_margin-frames': ['إطارات الهامش', 'Margin frames'], 'orn_opening-frames': ['إطارا الصفحتين الأوليين', 'Frames of the first two pages'], orn_labels: ['كتابة أسماء السور والأجزاء', 'Lettering of the labels'], zoomReset: ['إعادة الضبط', 'Reset'],
    install: ['التثبيت', 'Install'], platform: ['المنصة', 'Platform'], copy: ['نسخ', 'Copy'], copied: ['تم النسخ', 'Copied'], copyCode: ['نسخ الكود', 'Copy the code'],
    full: ['المثال الكامل', 'Complete example'], tapCode: ['تحديد الكلمة عند الضغط', 'Finding the tapped word'], letterCode: ['طبقة الحروف', 'The letter layer'],
    drawCode: ['رسم الصفحة بتكبير وإزاحة', 'Drawing with a zoom and an offset'], loadCode: ['تحميل المحرّك والصفحة', 'Loading the engine and a page'],
    noSnippet: ['مثال هذا القسم على هذه المنصة لم يُضف بعد. هذا مثال رسم الصفحة.', 'The example of this section is not yet added for this platform. This one draws a page.'],
    noCrop: ['مثال رسم السطر والكلمة والحرف وحدها لم يُضف بعد.', 'The example that draws a line, a word or a letter alone is not yet added.'],
    foot: ['Quran Engine مكتبة مفتوحة المصدر، ورخصة الكود MIT. صفحات المصحف من طبعتين لمجمع الملك فهد لطباعة المصحف الشريف.',
      'Quran Engine is open source; the code is MIT licensed. The pages are from two prints of the King Fahd Glorious Quran Printing Complex.'],
    docs: ['التوثيق', 'Documentation'], api: ['مرجع الواجهة البرمجية', 'API reference'],
  };
  const t = (k, ...v) => { let i = 0; return (S[k] ? S[k][state.lang === 'en' ? 1 : 0] : k).replace(/\{\}/g, () => v[i++]); };

  // The colours of theme.css, with the same values here: a stylesheet that fails or comes late
  // must never leave a page without ink.
  const COLOURS = { paper: '#ffffff', ink: '#231f20', mark: '#b0232c', band: '#c9a44c52', select: '#2a6fdb3d' };
  const THEME = () => { const c = getComputedStyle(document.documentElement); return Object.fromEntries(Object.entries(COLOURS).map(([k, v]) => [k, c.getPropertyValue('--' + k).trim() || v])); };
  function apply() {
    const d = document.documentElement;
    d.lang = state.lang; d.dir = state.lang === 'en' ? 'ltr' : 'rtl'; d.dataset.theme = state.theme;
    document.title = 'Quran Engine: ' + t('title');
    for (const e of document.querySelectorAll('[data-t]')) e.textContent = t(e.dataset.t);
    for (const e of document.querySelectorAll('[data-t-label]')) e.setAttribute('aria-label', t(e.dataset.tLabel));
    for (const e of document.querySelectorAll('[data-set]')) { const [k, v] = e.dataset.set.split(':'); e.setAttribute('aria-pressed', String(state[k] === v)); }
    for (const e of document.querySelectorAll('[data-toggle=lang]')) { e.textContent = state.lang === 'en' ? 'العربية' : 'English'; e.lang = state.lang === 'en' ? 'ar' : 'en'; }
    // one of the two mushafs is always chosen, and the tab key stops at that one
    for (const e of document.querySelectorAll('[data-mushaf]')) { const is = e.dataset.mushaf === state.mushaf; e.setAttribute('aria-checked', String(is)); e.tabIndex = is ? 0 : -1; }
    for (const e of document.querySelectorAll('[data-toggle=theme]')) e.textContent = t(state.theme === 'dark' ? 'light' : 'dark');
  }
  document.addEventListener('click', e => {
    const s = e.target.closest('[data-set]'), g = e.target.closest('[data-toggle]');
    if (s) set(...s.dataset.set.split(':'));
    if (g) set(g.dataset.toggle, g.dataset.toggle === 'lang' ? (state.lang === 'en' ? 'ar' : 'en') : (state.theme === 'dark' ? 'light' : 'dark'));
  });

  const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text !== undefined) e.textContent = text; return e; };
  const pad = n => String(n).padStart(3, '0');

  // ── engine and data, laid out as on the CDN: qvp/<version>/<mushaf>/NNN.qvp ──
  const DATA = 'v1.1.0';
  // A request that brings nothing for STALL ms is given up: without that its promise can wait
  // for ever. What is given up or fails is asked for once more.
  const STALL = 20000;
  const read = async (url, more) => {
    const stop = new AbortController();
    let timer;
    const wait = () => { clearTimeout(timer); timer = setTimeout(() => stop.abort(), STALL); };
    try {
      wait();
      const r = await fetch(url, { signal: stop.signal, ...more });
      if (!r.ok) throw new Error(url + ' ' + r.status);
      if (!r.body) return new Uint8Array(await r.arrayBuffer());
      const parts = [], from = r.body.getReader();
      for (let got = await from.read(); !got.done; got = await from.read()) { parts.push(got.value); wait(); }
      return new Uint8Array(await new Blob(parts).arrayBuffer());
    } finally { clearTimeout(timer); }
  };
  // the second request goes past the browser's cache, so it never waits behind the first
  const bytes = url => read(url).catch(() => read(url, { cache: 'reload' }));
  const base = mushaf => `${window.QVP_DATA || `qvp/${DATA}/`}hafs-kfgqpc-${mushaf}/`;
  // site.json, written by build.py: the pages that this build holds of each mushaf
  let manifest = null;
  const info = () => manifest || (manifest = bytes('site.json').then(b => JSON.parse(new TextDecoder().decode(b)))
    .catch(e => { manifest = null; throw e; }));
  async function pagesOf(mushaf) {
    const m = (await info()).mushafs['hafs-kfgqpc-' + mushaf];
    return !m ? [] : m.pages === 604 ? Array.from({ length: 604 }, (_, i) => i + 1) : m.pages;
  }
  let engineReady = null;
  const engine = () => engineReady || (engineReady = bytes('qvp_ffi.wasm').then(b => QvpEngine.init(b)).catch(e => { window.FAILED?.(e, true); throw e; }));
  // What is read on demand: a plain line while it comes, and when it does not come, a line that
  // says so with a button that asks again. `ready` gives what is already here, with no wait.
  const waitLine = () => { const p = el('p', 'note loading', t('loading')); p.setAttribute('role', 'status'); return p; };
  function failLine(text, again) {
    const p = el('p', 'note loadfail'), b = el('button', 'btn', t('retry')); p.setAttribute('role', 'alert'); b.type = 'button'; b.onclick = again;
    p.append(el('span', '', text), b); return p;
  }
  function lazy(host, load, render, ready) {
    const box = host.appendChild(el('div', 'lazy'));
    const ask = () => {
      const now = ready?.();
      box.textContent = '';
      if (now != null) { render(now, box); return; }
      box.append(waitLine());
      load().then(v => { box.textContent = ''; render(v, box); }, e => { console.error(e); box.replaceChildren(failLine(t('loadFail'), ask)); });
    };
    ask();
  }
  // the page files of the last screens, so that going back reads nothing again
  const files = new Map();
  function file(url) {
    let f = files.get(url);
    if (f) files.delete(url); else f = bytes(url).catch(e => { files.delete(url); throw e; });
    files.set(url, f);
    if (files.size > 260) files.delete(files.keys().next().value);
    return f;
  }
  // Each view owns its page, so a style in one scene never shows in another.
  async function loadPage(mushaf, n, { letters = false } = {}) {
    const e = await engine(), at = base(mushaf) + pad(n);
    const [pb, lb] = await Promise.all([file(at + '.qvp'), letters ? file(at + '.qvl').catch(() => null) : null]);
    const p = e.loadPage(pb);
    // the layer adds its pieces to the path table, so it goes on before the paths are built
    if (lb) p.attachLetters(lb);
    p.buildPaths(); p.setDefaultColor(THEME().ink);
    p.fileBytes = pb.length;
    return p;
  }

  window.SITE = {
    // a module adds its own words
    words: more => Object.assign(S, more),
    state, set, on, t, apply, el, pad, lazy, waitLine, failLine, bytes, file, base, engine, info, loadPage, pagesOf, theme: THEME, query,
    reduced: matchMedia('(prefers-reduced-motion: reduce)').matches,
  };
})();
