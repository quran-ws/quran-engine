// Runs snippets/web/snippets.mjs, the samples the documents print, on the page data. Skipped
// without dist/pages unless QVP_REQUIRE_DATA is set. Needs web/qvp_ffi.wasm.
import assert from 'node:assert/strict'
import { existsSync, readFileSync } from 'node:fs'

const root = new URL('..', import.meta.url)
const base = new URL('dist/pages', root).pathname
if (!existsSync(`${base}/042.qvp`)) {
  if (process.env.QVP_REQUIRE_DATA) throw new Error('dist/pages is missing and QVP_REQUIRE_DATA is set')
  console.log('snippets: skipped (no dist/pages)')
  process.exit(0)
}
const samples = await import('../snippets/web/snippets.mjs')
const bytes = async url => new Uint8Array(readFileSync(url))

const { engine, page } = await samples.load(bytes, base)
if (existsSync(`${base}/ornaments.qvo`)) await samples.dress(engine, page, bytes, base)
samples.colour(page)
page.layout({ viewportW: 390, viewportH: 844 })
samples.hit(page, 195, 422)
samples.hide(page)
samples.reflow(page, 390, 844)
if (existsSync(`${base}/042.qvl`)) await samples.letters(page, bytes, base)
const scheme = new URL('dist/tajweed/dar-al-maarifa.qtd', root)
if (existsSync(scheme)) await samples.tajweed(engine, page, bytes, scheme)
assert.equal(samples.errors(engine, new Uint8Array(16)).page, null)
assert.ok(samples.errors(engine, new Uint8Array(16)).message)
console.log('ok   snippets/web runs against the package')
