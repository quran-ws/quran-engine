// The still pictures of the walkthrough, for a reader with no scripts: one line of a page for
// each step, drawn by the engine when the site is built.
//   node web/demo/stills.cjs <page.qvp> <words.json> <page.qvl> <out directory> [<scheme.qtd>]
'use strict';
const { readFileSync, writeFileSync, mkdirSync } = require('node:fs');
const { join } = require('node:path');
const { QvpEngine, Sel } = require('../index.cjs');

const [page, words, letters, out, scheme] = process.argv.slice(2);
(async () => {
  const engine = await QvpEngine.init(readFileSync(join(__dirname, '..', 'qvp_ffi.wasm')));
  const p = engine.loadPage(readFileSync(page));
  p.attachWords(JSON.parse(readFileSync(words, 'utf8')));
  // the letter layer beside the page, for the tajweed colours
  p.attachLetters(readFileSync(letters));
  mkdirSync(out, { recursive: true });
  const INK = '#1b1a17', MARK = '#15654a';
  // a line in the middle of the page
  const word = p.words.find(w => w.line === 8 && w.word > 2) || p.words[0], line = `line:${word.line}`;
  const key = `${word.surah}:${word.ayah}:${word.word}`;
  const save = (name, target, paper) => {
    let svg = p.cropSvg(target, { pad: 2, keepAyahMarks: target !== key });
    const [x, y, w, h] = /viewBox="([^"]+)"/.exec(svg)[1].split(' ');
    svg = svg.replace(/(<svg[^>]*>)/, `$1<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="${paper || '#ffffff'}"/>`);
    writeFileSync(join(out, name + '.svg'), svg);
    p.clearStyles();
  };
  p.setDefaultColor(INK);
  const mark = () => p.style(Sel.word(word.index), MARK);
  mark(); save('word', line);
  save('pen', key);
  save('orn', line);
  p.setDefaultColor('#3b2a14'); save('col', line, '#f3e7cf'); p.setDefaultColor(INK);
  if (scheme) p.styleTajweed(engine.loadTajweed(readFileSync(scheme)));
  save('tj', line);
  save('zoom', key);
  p.words.filter(w => w.line === word.line).slice(2).forEach(w => p.hide(Sel.word(w.index)));
  save('hide', line);
  mark(); save('recite', line);
})();
