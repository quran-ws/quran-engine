/**
 * What the engine does not have is an error here, before it crosses to the native side: a colour
 * that is not one, a name no table holds, a string that names no target. This file imports
 * nothing, so `conformance/parsing.tsv` runs against it outside React Native.
 */

/** A colour: '#rgb', '#rgba', '#rrggbb', '#rrggbbaa', or a 0xRRGGBBAA number. */
export type Color = string | number;

/** Any accepted colour → '#rrggbbaa'. null and undefined stay undefined; anything else that is
 * no colour throws a TypeError. */
export function css(c: Color | null | undefined): string | undefined {
  if (c == null) return undefined;
  if (typeof c === 'number') return '#' + (c >>> 0).toString(16).padStart(8, '0');
  if (typeof c !== 'string' || !/^#([0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$/.test(c)) {
    throw new TypeError(`bad colour '${c}': '#rgb', '#rgba', '#rrggbb', '#rrggbbaa' or a 0xRRGGBBAA number`);
  }
  let h = c.slice(1);
  if (h.length < 6) h = h.split('').map(x => x + x).join('');
  if (h.length === 6) h += 'ff';
  return '#' + h.toLowerCase();
}

/** `v` is one of `list`, or left out. */
export function oneOf(what: string, v: unknown, list: readonly string[]): void {
  if (v != null && !(typeof v === 'string' && list.includes(v))) throw new TypeError(`${what}: '${v}' is not one of ${list.join(', ')}`);
}

/** The divisions a call takes by name; `rubu_al_hizb` is the engine's spelling of `rubuAlHizb`. */
export const DIVISIONS = ['juz', 'hizb', 'nisf', 'rubuAlHizb', 'rubu_al_hizb'] as const;
/** How a search query matches. */
export const SEARCH_MODES = ['includes', 'exact', 'prefix'] as const;
/** What a mask does to the ink it covers. */
export const MASK_MODES = ['hide', 'block', 'blur'] as const;
/** What a highlight paints. */
export const HIGHLIGHT_MODES = ['ink', 'band', 'both'] as const;
/** How tall a highlight band is. */
export const BAND_HEIGHTS = ['lineSpacing', 'ink'] as const;

/** A target string: page, 2:255, 2:255:3, 2:255-257, line:7 or surah:2, each number one its
 * field holds. Anything that is not a string passes. */
export function checkTarget(t: unknown): void {
  if (typeof t !== 'string') return;
  const m = /^(?:page|line:([0-9]+)|surah:([0-9]+)|([0-9]+):([0-9]+)(?:-([0-9]+)|:([0-9]+))?)$/.exec(t);
  const fits = m !== null && Number(m[1] ?? 0) <= 0xff && m.slice(2).every(n => Number(n ?? 0) <= 0xffff);
  if (!fits) throw new TypeError(`bad target '${t}'`);
}
