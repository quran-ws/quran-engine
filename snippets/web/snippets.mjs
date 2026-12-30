// The code samples of the web package. Each region `// snippet:<name>` ... `// end` is copied
// into the documents by scripts/snippets.py. web/snippets.test.mjs runs every function here on
// the page data, so a sample that no longer matches the package fails CI.
// snippet:import
import { QvpEngine, CanvasRenderer, wasmUrl, T, Sel, LAYER } from '@quran.ws/engine'
// end

export async function load(bytes, base) {
  // snippet:load
  // `base` is where one mushaf's files are: <base>/042.qvp, <base>/ornaments.qvo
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

export async function dress(engine, page, bytes, base) {
  // snippet:dress
  const ornaments = engine.loadOrnaments(await bytes(`${base}/ornaments.qvo`))
  page.dress(ornaments, { style: 'hafs-kfgqpc-1441', labels: ['surah_name', 'juz', 'page_number'] })
  // end
  return ornaments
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
