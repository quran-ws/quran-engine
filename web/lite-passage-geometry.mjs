// Measure passage ink; Canvas still draws the untouched curves, not these samples.
const prepared_pages = new WeakMap()
const band_height = 0.375
const curve_steps = 8

/** Get the box that holds every box given, skipping null entries, or null when none is left. */
export function bounds(boxes) {
  const result = [Infinity, Infinity, -Infinity, -Infinity]
  for (const box of boxes) {
    if (!box) continue
    result[0] = Math.min(result[0], box[0])
    result[1] = Math.min(result[1], box[1])
    result[2] = Math.max(result[2], box[2])
    result[3] = Math.max(result[3], box[3])
  }
  return Number.isFinite(result[0]) ? result : null
}

/** Get the upper median of the values, or `fallback` when there are none. Sorts `values` in place. */
export function median(values, fallback = 0) {
  if (!values.length) return fallback
  values.sort((a, b) => a - b)
  return values[Math.floor(values.length / 2)]
}

// A shared band height lets words from different printed pages share one row.
function trace(paths, baseline, budget) {
  const bands = new Map()
  const mark = (x, y) => {
    if (--budget.points < 0) throw new RangeError('QVP passage measurement limit exceeded')
    put(Math.floor((y - baseline) / band_height), x)
  }
  const put = (row, x) => {
    const span = bands.get(row)
    if (span) {
      span[0] = Math.min(span[0], x)
      span[1] = Math.max(span[1], x)
    } else {
      if (--budget.bands < 0) throw new RangeError('QVP passage measurement limit exceeded')
      bands.set(row, [x, x])
    }
  }
  // A run's ends, and where it crosses each band boundary, into the bands on both sides: a band
  // reaches as far as the run does inside it, so the air is never measured wider than it is.
  const segment = (a, b) => {
    mark(...a)
    mark(...b)
    const first = Math.floor((Math.min(a[1], b[1]) - baseline) / band_height) + 1
    const last = Math.min(Math.floor((Math.max(a[1], b[1]) - baseline) / band_height), first + 511)
    for (let edge = first; edge <= last; edge++) {
      if (--budget.points < 0) throw new RangeError('QVP passage measurement limit exceeded')
      const t = Math.min(1, Math.max(0, (baseline + edge * band_height - a[1]) / (b[1] - a[1])))
      const x = a[0] + (b[0] - a[0]) * t
      put(edge - 1, x)
      put(edge, x)
    }
  }
  for (const { ops, pts } of paths) {
    let point = 0
    let here = [0, 0]
    let start = here
    const take = () => [pts[point++], pts[point++]]
    for (const op of ops) {
      if (op === 0) {
        here = take()
        start = here
        mark(...here)
      } else if (op === 1 || op === 4) {
        const to = op === 4 ? start : take()
        segment(here, to)
        here = to
      } else {
        const first = take()
        const second = take()
        const to = op === 2 ? second : take()
        let previous = here
        for (let i = 1; i <= curve_steps; i++) {
          const t = i / curve_steps
          const u = 1 - t
          const next = [0, 1].map(axis => op === 2
            ? u * u * here[axis] + 2 * u * t * first[axis] + t * t * to[axis]
            : u ** 3 * here[axis] + 3 * u * u * t * first[axis] + 3 * u * t * t * second[axis] + t ** 3 * to[axis])
          segment(previous, next)
          previous = next
        }
        here = to
      }
    }
  }
  return [...bands].sort((a, b) => a[0] - b[0]).map(([row, [left, right]]) => [row, left, right])
}

/**
 * Get the smallest horizontal air between two words' ink slices, over the slices they share, or
 * null when they share none. `a` is the word to the right, as Arabic reads.
 */
export function clearance(a, b) {
  let air = Infinity
  let i = 0
  let j = 0
  while (i < a.length && j < b.length) {
    if (a[i][0] < b[j][0]) i++
    else if (b[j][0] < a[i][0]) j++
    else {
      air = Math.min(air, a[i][1] - b[j][2])
      i++
      j++
    }
  }
  return Number.isFinite(air) ? air : null
}

// The least air, in page units, a row keeps between the ink of two words that the print does not
// set touching (`WORD_AIR` in the core).
export const WORD_AIR = 0.5

/** `clearance` with each slice also measured against the ones just above and below it. */
export function near(a, b) {
  let air = Infinity
  let from = 0
  for (const [row, left] of a) {
    while (from < b.length && b[from][0] < row - 1) from++
    for (let j = from; j < b.length && b[j][0] <= row + 1; j++) air = Math.min(air, left - b[j][2])
  }
  return Number.isFinite(air) ? air : null
}

/**
 * Resize slices by k from the baseline and the page's left edge. A resized slice goes into every
 * slice of the shared height that it reaches, so ink is never measured narrower than it is.
 */
export function resizedSlices(slices, k) {
  const spans = []
  for (const [row, left, right] of slices) {
    const first = Math.floor(row * k)
    const last = Math.max(first, Math.ceil((row + 1) * k) - 1)
    for (let r = first; r <= last; r++) spans.push([r, left * k, right * k])
  }
  return merged_slices([spans])
}

function merged_slices(groups) {
  const rows = new Map()
  for (const slices of groups) for (const [row, left, right] of slices) {
    const previous = rows.get(row)
    rows.set(row, previous ? [Math.min(left, previous[0]), Math.max(right, previous[1])] : [left, right])
  }
  return [...rows].sort((a, b) => a[0] - b[0]).map(([row, [left, right]]) => [row, left, right])
}

/**
 * Measure a decoded page once for passage layout: each word with the decorations that go with it,
 * its ink slices and baseline, the sajdah strokes, the line pitch and the usual air between two
 * words. The result is kept per page. Throws when the page needs more samples than the budget.
 */
export function preparePage(page) {
  if (prepared_pages.has(page)) return prepared_pages.get(page)
  // Shared across the page: large coordinates must not amplify bounded QVP input
  // into unbounded maps or work. Current pages use <447k samples and <13k bands.
  const budget = { points: 2000000, bands: 32768 }
  const paths_of = record => page.paths.slice(record.firstPath, record.firstPath + record.nPaths)
  const line_words = page.lines.map(line => page.words.slice(line.firstWord, line.firstWord + line.nWords))
  const centres = page.lines.map((line, i) => {
    let box = bounds(line_words[i].flatMap(word => paths_of(word).filter(path => path.kind === 0).map(path => path.box)))
    if (!box) box = bounds(page.decorations.filter(d => d.lineIndex === i && [1, 2].includes(d.decoration)).map(d => d.box))
    return box ? (box[1] + box[3]) / 2 : 0
  })
  const pitch = median(centres.slice(1).map((y, i) => Math.abs(y - centres[i])).filter(gap => gap > 1), page.height / 15)
  const baselines = line_words.map((words, i) => median(words.map(word => word.box[3]), centres[i]))
  const word_slices = page.words.map(word => trace(paths_of(word), baselines[word.lineIndex], budget))
  const gaps = []
  for (const words of line_words) for (let i = 1; i < words.length; i++) {
    const a = words[i - 1]
    const b = words[i]
    if (a.surah !== b.surah || a.ayah !== b.ayah) continue
    const air = clearance(word_slices[a.index], word_slices[b.index])
    if (air > 0) gaps.push(air)
  }
  const gap = median(gaps, pitch / 4)
  const attached = page.words.map(() => [])
  const strokes = []
  for (const decoration of page.decorations) {
    if (![0, 3, 4].includes(decoration.decoration)) continue
    const path_indices = Array.from({ length: decoration.nPaths }, (_, i) => decoration.firstPath + i)
    for (const index of path_indices.filter(index => page.paths[index].mark === 31)) {
      const box = page.paths[index].box
      const under = page.words.filter(word => word.box[0] < box[2] && word.box[2] > box[0] && word.box[1] >= box[1] - 2)
        .sort((a, b) => a.box[1] - b.box[1])[0]
      if (!under) throw new Error('Sajdah line has no words')
      const words = line_words[under.lineIndex].filter(word => word.box[0] < box[2] && word.box[2] > box[0])
      // where an end word has ink standing in the stroke's way at the stroke's own height, that
      // end keeps its printed place beside the word; the other covers its word
      const baseline = baselines[under.lineIndex]
      const stroke = trace([page.paths[index]], baseline, budget)
      const ends = [0, 1].map(end => {
        const side = end ? 2 : 0
        const word = [...words].sort((a, b) => end ? b.box[2] - a.box[2] : a.box[0] - b.box[0])[0]
        if (!word || !stroke.length) return null
        const [top, bottom] = [stroke[0][0], stroke.at(-1)[0]]
        const blocked = word_slices[word.index].some(([row, left, right]) => row >= top - 1 && row <= bottom + 1 &&
          (end ? right > box[2] - WORD_AIR : left < box[0] + WORD_AIR))
        return blocked ? { word: word.index, past: box[side] - word.box[side] } : null
      })
      strokes.push({ path: index, words: words.map(word => word.index), box, ends, baseline })
    }
    const indices = path_indices.filter(index => page.paths[index].mark !== 31)
    if (!indices.length) continue
    const box = bounds(indices.map(index => page.paths[index].box))
    let word
    if (decoration.decoration === 0 || decoration.decoration === 4) {
      word = page.words.filter(word => word.surah === decoration.surah && word.ayah === decoration.ayah).pop()
    } else {
      const line = decoration.lineIndex >= 0 ? decoration.lineIndex : centres.reduce((best, y, i) =>
        Math.abs(y - (box[1] + box[3]) / 2) < Math.abs(centres[best] - (box[1] + box[3]) / 2) ? i : best, 0)
      const candidates = line_words[line]
      word = candidates.filter(word => word.box[2] <= box[0] + gap).sort((a, b) => b.box[2] - a.box[2])[0]
      word ||= [...candidates].sort((a, b) => Math.min(Math.abs(a.box[0] - box[0]), Math.abs(a.box[2] - box[2])) -
        Math.min(Math.abs(b.box[0] - box[0]), Math.abs(b.box[2] - box[2])))[0]
    }
    if (!word) throw new Error('QVP passage decoration has no word')
    attached[word.index].push({ indices, box, decoration: decoration.index, kind: decoration.decoration })
  }
  // A medallion or a sajdah sign that the print draws on another line than its word goes after
  // the word again, as the engine sets it; the two keep their distance.
  const moves = page.words.map(() => null)
  attached.forEach((decorations, i) => {
    if (!decorations.length) return
    const word = page.words[i]
    const home = centres[word.lineIndex]
    const centre = box => (box[1] + box[3]) / 2
    const wrapped = decorations.filter(d => (d.kind === 0 || d.kind === 4) && Math.abs(centre(d.box) - home) > pitch / 2)
    let dx = 0
    let dy = 0
    if (wrapped.length) {
      const y = centre(wrapped.at(-1).box)
      dy = home - centres.reduce((best, c) => Math.abs(c - y) < Math.abs(best - y) ? c : best, centres[0])
      // a sign that comes back goes after the word, and after a sign that stayed beside it
      const stayed = decorations.filter(d => (d.kind === 0 || d.kind === 4) && !wrapped.includes(d))
      dx = Math.min(word.box[0], ...stayed.map(d => d.box[0])) - gap - Math.max(...wrapped.map(d => d.box[2]))
    }
    for (const d of decorations) {
      const moved = wrapped.includes(d)
      const slices = trace(d.indices.map(index => page.paths[index]), baselines[word.lineIndex] - (moved ? dy : 0), budget)
      d.slices = moved ? slices.map(([row, left, right]) => [row, left + dx, right + dx]) : slices
      if (!moved) continue
      d.box = [d.box[0] + dx, d.box[1] + dy, d.box[2] + dx, d.box[3] + dy]
      moves[i] ||= new Map()
      for (const index of d.indices) moves[i].set(index, [dx, dy])
    }
  })
  const atoms = page.words.map(word => {
    const decorations = attached[word.index]
    const indices = Array.from({ length: word.nPaths }, (_, i) => word.firstPath + i)
    for (const decoration of decorations) indices.push(...decoration.indices)
    return { page, word, indices, decorations, pitch, gap, moves: moves[word.index],
      baseline: baselines[word.lineIndex],
      box: bounds([word.box, ...decorations.map(d => d.box)]),
      slices: merged_slices([word_slices[word.index], ...decorations.map(d => d.slices)]),
      wordSlices: word_slices[word.index] }
  })
  const result = { atoms, strokes, pitch, gap, baselines }
  prepared_pages.set(page, result)
  return result
}
