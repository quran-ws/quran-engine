// Every read of the text of a word is here. A page file holds each word three ways: as the
// engine's offsets count it (wordText, which draws right only with the KFGQPC font), in standard
// Unicode for labels and copying (wordTextStandard), and the signs beside it (wordSigns).
(function () {
  'use strict';
  window.WORDS = {
    // the words of a page that a reader can choose
    list(page) { return page.words; },
    // a word as it is shown in the site's own text
    text(page, word) { return page.wordTextStandard(word); },
    // the words of a page that match what was typed, with or without its marks
    search(page, query) { return query.trim() ? page.search(query.trim()).map(m => ({ ...m, text: page.wordTextStandard(m.word) })) : []; },
    // the text of the page's selection, with or without the waqf and sajdah signs and the reference
    selected(page, signs, citation) { return page.selectionText({ signs, citation }); },
    // the nth written letter of a word, as the engine counts its letters: the recitation's
    // timings count the written ones
    letterAt(page, word, nth) {
      let n = 0, at = 0;
      for (const ch of page.wordText(word)) { if (/\p{L}/u.test(ch) && ch !== '\u0640' && ++n === nth) return page.letterAtOffset(word, at); at++; }
      return -1;
    },
  };
})();
