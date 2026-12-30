// The shortest complete page. web/snippets.test.mjs runs it with a canvas that draws nothing.
// snippet:page
import { QvpEngine, CanvasRenderer, wasmUrl } from '@quran.ws/engine'

export async function showPage(canvas, base = 'https://cdn.quran.ws/qvp/v1.0.0/hafs-kfgqpc-1441') {
  const bytes = async url => {
    const response = await fetch(url)
    if (!response.ok) throw new Error(`${url}: ${response.status}`)
    return new Uint8Array(await response.arrayBuffer())
  }
  const engine = await QvpEngine.init(await bytes(wasmUrl))
  const page = engine.loadPage(await bytes(`${base}/042.qvp`))

  const { width, height } = canvas.getBoundingClientRect()
  const dpr = window.devicePixelRatio || 1
  canvas.width = Math.round(width * dpr)
  canvas.height = Math.round(height * dpr)
  const layout = page.layout({ viewportW: width, viewportH: height })
  const view = { scale: layout.fitScale, offsetX: layout.fitX, offsetY: layout.fitY }
  new CanvasRenderer(canvas).draw(page, view, dpr)
  return page
}
// end
