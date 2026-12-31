// The wasm timings and sizes of docs/MEASURED.md, on one page file, through web/qvp.js:
//   node web/measure.mjs PAGE.qvp [ENGINE.wasm ...]
// For each engine file (web/qvp_ffi.wasm when none is named) it prints the size, raw, gzip -9 and
// brotli 11, and the timings: the median of seven runs, best of three rounds.
import { readFileSync } from 'node:fs'
import { performance } from 'node:perf_hooks'
import { brotliCompressSync, constants, gzipSync } from 'node:zlib'
import { QvpEngine, T, wasmUrl } from './index.mjs'

const [pageFile, ...engines] = process.argv.slice(2)
if (!pageFile) throw new Error('usage: node web/measure.mjs PAGE.qvp [ENGINE.wasm ...]')
const bytes = new Uint8Array(readFileSync(pageFile))
const median = a => [...a].sort((x, y) => x - y)[a.length >> 1]
const time = work => Math.min(...[0, 1, 2].map(() => median(Array.from({ length: 7 }, () => {
  const t = performance.now()
  work()
  return performance.now() - t
}))))
const sizes = data => [data.length, gzipSync(data, { level: 9 }).length,
  brotliCompressSync(data, { params: { [constants.BROTLI_PARAM_QUALITY]: 11 } }).length]

for (const file of engines.length ? engines : [wasmUrl]) {
  const wasm = readFileSync(file)
  const engine = await QvpEngine.init(new Uint8Array(wasm))
  const load = time(() => { const p = engine.loadPage(bytes); p.buildPaths?.length; p.free() })
  const page = engine.loadPage(bytes)
  const words = page.words
  const hits = time(() => {
    for (let i = 0; i < 10000; i++) {
      const w = words[i % words.length]
      page.hitTest((w.x0 + w.x1) / 2, (w.y0 + w.y1) / 2)
    }
  })
  page.layout({ viewportW: 390, viewportH: 844 })
  const draws = time(() => { for (let i = 0; i < 1000; i++) page.layoutDrawList() })
  // the ayah of the page that takes the most lines
  const lines = a => page.ayahs.filter(f => f.surah === a.surah && f.ayah === a.ayah).length
  const ayah = [...page.ayahs].sort((a, b) => lines(b) - lines(a))[0]
  const highlight = time(() => {
    const handle = page.highlight(T.ayah(ayah.surah, ayah.ayah), { mode: 'band' })
    page.tick(0)
    if (!page.highlightBoxesView().length) throw new Error('the highlight drew no box')
    page.removeHighlight(handle)
  })
  const [raw, gzip, brotli] = sizes(wasm)
  console.log(JSON.stringify({ ayah: `${ayah.surah}:${ayah.ayah} (${lines(ayah)} lines)`, engine: String(file).split('/').pop(), raw, gzip, brotli, loadMs: +load.toFixed(2), hits10kMs: +hits.toFixed(1), drawLists1kMs: +draws.toFixed(1), highlightMs: +highlight.toFixed(3) }))
  page.free()
  engine.free?.()
}
const js = readFileSync(new URL('./qvp.js', import.meta.url))
console.log('qvp.js raw, gzip -9, brotli 11:', sizes(js).join(' '))
