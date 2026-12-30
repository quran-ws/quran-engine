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
  const { width, height } = canvas.getBoundingClientRect()
  const dpr = window.devicePixelRatio || 1
  canvas.width = Math.round(width * dpr)
  canvas.height = Math.round(height * dpr)

  const layout = page.layout({ viewportW: width, viewportH: height })
  const view = { scale: layout.fitScale, offsetX: layout.fitX, offsetY: layout.fitY }
  new CanvasRenderer(canvas).draw(page, view, dpr)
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
