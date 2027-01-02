// The code samples of the web package. Each region `// snippet:<name>` ... `// end` is copied
// into the documents by scripts/snippets.py. web/snippets.test.mjs runs every function here on
// the page data, so a sample that no longer matches the package fails CI.
// snippet:import
import { QvpEngine, CanvasRenderer, wasmUrl, T, Sel, LAYER } from '@quran.ws/engine'
// end

export async function load(bytes, base) {
  // snippet:load
  // `base` is where one mushaf's files are: <base>/042.qvp
  const engine = await QvpEngine.init(await bytes(wasmUrl))
  const page = engine.loadPage(await bytes(`${base}/042.qvp`))
  // end
  return { engine, page }
}

export function draw(page, canvas) {
  // snippet:draw
  const renderer = new CanvasRenderer(canvas)
  renderer.draw(page) // the whole page, fitted; call it again after a resize

  // your own zoom and scroll: size the canvas yourself and pass the view
  const { fitScale, fitX, fitY } = page.currentLayout
  const view = { scale: fitScale, offsetX: fitX, offsetY: fitY }
  renderer.draw(page, view)
  // end
}

export async function dress(engine, page, bytes, ornaments) {
  // snippet:dress
  // `ornaments` is the release's folder of ornament files, beside the mushaf folders:
  // https://cdn.quran.ws/qvp/v1.2.0/ornaments. Fetch what the page wears, with the first page.
  const file = kind => bytes(`${ornaments}/hafs-kfgqpc-1441/${kind}.qvo`)
  const set = engine.loadOrnaments(await file('page-frames'))
  for (const kind of ['surah-headers', 'ayah-markers', 'labels']) set.add(await file(kind))
  page.dress(set, { style: 'hafs-kfgqpc-1441', labels: ['surah_name', 'juz', 'page_number'] })
  // end
  return set
}

export function colour(page) {
  // snippet:style
  page.style(Sel.kind('mark'), '#1a73e8', { layer: LAYER.THEME })
  const handle = page.highlight(T.ayah(2, 255), { mode: 'band', band: '#d6a3264d' })
  // end
  return handle
}

export function hit(page, view, x, y) {
  // snippet:hit
  // x and y are CSS px from the canvas's top left corner, such as a pointer event's offsetX
  // and offsetY. `view` is the zoom and scroll the page was drawn with: undo it first.
  const at = page.viewToLayout(view, x, y)
  const found = page.hitTestView(at.x, at.y, { maxDistance: 6 })
  if (found) page.select(found.word)
  // end
  return found
}

export function hide(page) {
  // snippet:hide
  page.mask(T.page(), 'hide')
  page.removeMask()
  // end
}

export async function letters(page, bytes, base) {
  // snippet:letters
  page.attachLetters(await bytes(`${base}/042.qvl`))
  const letter = page.letter(0, 0)
  // end
  return letter
}

export function alone(page, canvas, line = 3, word = 0, letter = 0) {
  // snippet:alone
  // Draw one line, one word or one letter with nothing else. A letter needs the letter layer:
  // page.attachLetters(bytes). `scale` is CSS px per page unit.
  const pathsOfWord = w => Array.from({ length: page.words[w].nPaths }, (_, k) => page.words[w].firstPath + k)

  function drawAlone(paths, box, scale = 4) {
    canvas.width = Math.ceil((box.x1 - box.x0) * scale)
    canvas.height = Math.ceil((box.y1 - box.y0) * scale)
    const ctx = canvas.getContext('2d')
    ctx.setTransform(scale, 0, 0, scale, -box.x0 * scale, -box.y0 * scale)
    const all = page.buildPaths()
    for (const i of paths) ctx.fill(all[i], page.pathEvenOdd(i) ? 'evenodd' : 'nonzero')
  }

  const around = words => ({
    x0: Math.min(...words.map(w => page.words[w].x0)), y0: Math.min(...words.map(w => page.words[w].y0)),
    x1: Math.max(...words.map(w => page.words[w].x1)), y1: Math.max(...words.map(w => page.words[w].y1)),
  })

  const onLine = page.targetWords(T.line(line))
  drawAlone(onLine.flatMap(pathsOfWord), around(onLine))       // a line
  drawAlone(pathsOfWord(word), page.words[word])               // a word
  if (page.hasLetters()) {
    drawAlone(page.letterMembers(word, letter).map(m => m.path), page.letter(word, letter).box) // a letter
  }
  // end
}
export async function tajweed(engine, page, bytes, url) {
  // snippet:tajweed
  // `url` is the scheme's file for the mushaf whose pages you show, such as
  // https://cdn.quran.ws/tajweed/<version>/hafs-kfgqpc-1405/dar-al-maarifa.qtd
  const scheme = engine.loadTajweed(await bytes(url))
  page.styleTajweed(scheme)
  // end
  return scheme
}

export function reflow(page, width, height) {
  // snippet:reflow
  page.layout({ viewportW: width, viewportH: height, reflow: { zoom: 1.6 } })
  // end
}

export function errors(engine, data) {
  // snippet:errors
  let page
  try {
    page = engine.loadPage(data)
  } catch (error) {
    // show the message where the page would be: an empty page tells the reader nothing
    return { page: null, message: error.message }
  }
  // end
  return { page, message: null }
}

export function search(page) {
  // snippet:search
  // the words of this page that match, in reading order: {word, wordKey, text, ...}
  const found = page.search('الله')
  const marks = found.map(match => page.highlight(T.word(match.word)))
  // end
  return { found, marks }
}

export async function searchMushaf(engine, atlasBytes, pageBytes, query) {
  // snippet:search-mushaf
  // Search works on one page. For the whole mushaf, load the pages one after another: keep the
  // files with the app or in a cache, because this reads all of them (604 pages). A phrase that
  // goes over a page break is not found. `pageBytes(name)` returns the bytes of one file.
  const atlas = engine.loadAtlas(atlasBytes)
  const found = []
  for (let n = 1; n <= atlas.pageCount(); n++) {
    const page = engine.loadPage(await pageBytes(`${String(n).padStart(3, '0')}.qvp`))
    for (const match of page.search(query)) found.push({ page: n, wordKey: match.wordKey })
    page.free()
  }
  atlas.free()
  // end
  return found
}

export async function copy(page, first, last) {
  // snippet:copy
  // `first` and `last` are word indices, such as the `word` of a hit
  page.select(first, last)
  const text = page.selectionText({ citation: true }) // standard Unicode, with the citation
  await navigator.clipboard.writeText(text)
  // end
  return text
}

export function undress(page, renderer) {
  // snippet:undress
  page.undress() // the printed ayah marks and bands come back, the labels go
  renderer.draw(page)
  // end
}

export function hideSelector(page, renderer) {
  // snippet:hide-selector
  const handle = page.hide(Sel.kind('mark')) // a reading view without vowel marks
  renderer.draw(page)
  // to show them again
  page.removeStyle(handle)
  renderer.draw(page)
  // end
}

export function colours(page, renderer, canvas) {
  // snippet:colours
  canvas.style.background = '#fbf5e6' // the paper: the canvas is transparent where there is no ink
  page.setDefaultColor('#3b2f1e') // the ink
  renderer.draw(page)
  // end
}

export function highlight(page) {
  // snippet:highlight
  const handle = page.highlight(T.ayah(2, 255), { mode: 'band', band: '#d6a3264d', transitionMs: 200 })
  page.moveHighlight(handle, T.ayah(2, 256)) // the band slides to the next ayah
  page.removeHighlight(handle)
  // end
}

export function joinSigns(page, i) {
  // snippet:join-signs
  // a word with its waqf and sajdah signs, as copied text has it
  const signs = page.wordSigns(i).filter(s => s.kind === 'waqf' || s.kind === 'sajdah')
  const word = page.wordTextStandard(i) + signs.map(s => s.sign).join('')
  // end
  return word
}

export function passageCard(engine, page, canvas) {
  // snippet:passage
  // 2:255 as a card: the words of the ayah on rows of the card, with its medallion
  page.style(Sel.word(page.findWord(2, 255, 1)), '#c62828', { layer: LAYER.THEME }) // a colour of your own
  const passage = engine.loadPassage([page], 2, 255)
  const layout = passage.layout({ width: 366, scale: 22 / passage.lineSpacing, keepAyahMark: true })
  canvas.width = layout.width * 2
  canvas.height = layout.height * 2
  CanvasRenderer.drawPassage(canvas.getContext('2d'), layout, { [page.page]: page },
    { dpr: 2, draws: passage.styledDrawList([page]), ink: 'page' })
  passage.free()
  // end
  return layout
}

export async function exportAyah(page, canvas) {
  // snippet:export
  const png = await new Promise(done => canvas.toBlob(done, 'image/png')) // the card or the page on a canvas
  const svg = page.cropSvg(T.ayah(2, 255)) // one ayah, as an SVG document
  // end
  return { png, svg }
}
