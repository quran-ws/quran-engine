// Every read of the text of a word is here. The engine's text calls change before 1.0 (wordText,
// wordTextStandard and wordSigns come, and words.json goes); then this file changes alone.
(function () {
  'use strict';
  const NUMBER = /^[٠-٩۝\s]+$/;
  window.WORDS = {
    // the files of a page's text, beside its page file
    async attach(page, url, file) { try { page.attachWords(await file(url + '.words.json')); } catch { /* the page file alone still draws */ } },
    // the words of a page that a reader can choose: not the bare number of an ayah
    list(page) { return page.words.filter(w => !NUMBER.test(page.wordForm(w.index, 'qpc') || w.text || '')); },
    // the words of a page that match what was typed, with or without its marks
    search(page, query) { return query.trim() ? page.search(query.trim()).filter(m => !NUMBER.test(m.text || '')) : []; },
    // the text of the page's selection, in one of the two spellings, with its reference or without
    FORMS: ['rasm_uthmani', 'rasm_imlai'],
    // the nth written letter of a word, as the engine counts its letters: the recitation's
    // timings count the written ones
    letterAt(page, word, nth) {
      let n = 0, at = 0;
      for (const ch of page.wordForm(word, 'qpc')) { if (/\p{L}/u.test(ch) && ch !== '\u0640' && ++n === nth) return page.letterAtOffset(word, at); at++; }
      return -1;
    },
    selected(page, form, cite) { return page.selectionText(form, cite); },
  };
})();
