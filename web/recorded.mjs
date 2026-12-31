// The recorded engine answers that fit the pages in dist/pages. The answers depend on the mushaf:
// conformance/ holds those of hafs-kfgqpc-1441, conformance/hafs-kfgqpc-1405/ those of 1405.
// The mushaf is QVP_MUSHAF, or else the one dist/pages/VERSION.json names (a data release has it),
// or else 1441. Answers of the wrong mushaf fail the test; nothing is skipped.
import { existsSync, readFileSync } from 'node:fs'

const version = new URL('../dist/pages/VERSION.json', import.meta.url)
export const mushaf = process.env.QVP_MUSHAF
  || (existsSync(version) && JSON.parse(readFileSync(version, 'utf8')).mushaf)
  || 'hafs-kfgqpc-1441'
if (!['hafs-kfgqpc-1441', 'hafs-kfgqpc-1405'].includes(mushaf)) throw new Error(`no recorded answers for ${mushaf}`)

/** A recorded file, by its path under conformance/ for 1441. */
export const recorded = name => JSON.parse(readFileSync(new URL(
  mushaf === 'hafs-kfgqpc-1441' ? `../conformance/${name}` : `../conformance/${mushaf}/${name.replace('scenarios/', '')}`,
  import.meta.url), 'utf8'))
