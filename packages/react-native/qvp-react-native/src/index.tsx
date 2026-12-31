/**
 * @quran.ws/qvp-react-native — typed JS API over the native module.
 *
 * Names follow docs/API.md. Nothing here decides anything: targets, selectors and colours are marshalled
 * to the Kotlin library (`ws.quran.qvp`) on Android and to QvpKit on iOS, both over crates/qvp-ffi/include/qvp.h.
 * Declarative props (`highlights`, `styles`, `theme`, `mask`, `reveal`) are reconciled against engine
 * handles on the native side, so JS never sees a handle.
 */
import React, { forwardRef, useImperativeHandle, useMemo, useRef, useState } from 'react';
import {
  findNodeHandle,
  NativeModules,
  requireNativeComponent,
  type HostComponent,
  type NativeSyntheticEvent,
  type ViewProps,
} from 'react-native';
import { SELECTOR, TARGET } from './codes';

// ── constants (mirror qvp.h) ─────────────────────────────────────────────────────────────────
/** The path kinds (QVP_KIND_*): what a path draws. */
export const KIND = { BODY: 0, MARK: 1, AYAH_NUMBER: 2, AYAH_MARK_ORNAMENT: 3, HEADER_INK: 4, ORNAMENT: 5, PAGE_NUMBER: 6, RUNNING_HEAD: 7, OTHER: 255 } as const;
/** The mark families (QVP_FAMILY_*) that a theme colours as one. */
export const FAMILY = { NONE: 0, DIACRITIC: 1, TANWIN: 2, DOTS: 3, WAQF: 4, SIFR: 5, SAJDAH: 6, READING_SIGN: 7 } as const;
/** The mark categories (QVP_CATEGORY_*). */
export const CATEGORY = { NONE: 0, HARAKAH: 1, TANWIN: 2, LETTER_DOT: 3, ORTHOGRAPHIC: 4, DABT: 5, WAQF: 6, READING_SIGN: 7, STANDALONE: 8 } as const;
/** The decoration kinds (QVP_DECORATION_*): the page's ornaments and furniture. */
export const DECORATION = { AYAH_MARK: 0, SURAH_NAME: 1, BASMALAH: 2, DIVISION_MARK: 3, SAJDAH_MARK: 4, PAGE_NUMBER: 5, RUNNING_HEAD: 6, OTHER: 255 } as const;
/** The style layers (QVP_LAYER_*). A rule on a higher layer wins over one below it. */
export const LAYER = { BASE: 0, THEME: 10, HIGHLIGHT: 50, SELECTION: 60, TOP: 100 } as const;
/** The divisions of the mushaf (QVP_DIVISION_*). */
export const DIVISION = { JUZ: 0, HIZB: 1, NISF: 2, RUBU_AL_HIZB: 3 } as const;
/** The kinds of ornament a set holds (QVP_ORNAMENT_*), in engine order. Pass one to `find` or `ofKind`. A `lettering` is what the labels are drawn in. */
export const ORNAMENT_KIND = ['ayah_mark', 'surah_header', 'page_frame', 'margin_frame', 'lettering', 'opening_frame'] as const;
/** The labels a dress can put around the text (QVP_LABELS_*), in engine order. */
export const DRESS_LABEL = ['surah_name', 'surah_number', 'juz', 'page_number', 'margin_mark'] as const;
/** What part of a letter a selector or a letter query takes (QVP_LETTER_PART_*). `BODY_AND_DOTS` is every member at
 * the letter's own offset; `MARKS` is every other member. */
export const LETTER_PART = { ALL: 0, BODY_AND_DOTS: 1, MARKS: 2 } as const;

// ── colours ──────────────────────────────────────────────────────────────────────────────────
import { css, oneOf, checkTarget, DIVISIONS, SEARCH_MODES, MASK_MODES, HIGHLIGHT_MODES, BAND_HEIGHTS, type Color } from './check';
export { css, type Color };
/** Colour with a replaced alpha (0..1). */
export function rgba(c: Color, alpha: number): string {
  const h = css(c)!;
  return h.slice(0, 7) + Math.round((Number.isNaN(alpha) ? 0 : Math.max(0, Math.min(1, alpha))) * 255).toString(16).padStart(2, '0');
}

// ── targets and selectors (same shapes as web/qvp.js T / Sel) ────────────────────────────────
// The codes come from qvp.h through codes.ts, which scripts/gen-rn-enums.py writes; the Android
// and iOS modules read them back with the same table.
/** A target as `T` makes it: a QVP_TARGET_* code and its arguments. */
export interface TargetObj { target: number; a?: number; b?: number; c?: number; words?: number[] }
/** 'page' | '2:255' | '2:255:3' | '2:255-257' | 'line:7' | 'surah:2' | word index | [indices] | T.* */
export type Target = string | number | number[] | TargetObj;
/** Make a target: what resolves to a word list. A word is its index on the page, a line its printed number from 1. */
export const T = {
  page: (): TargetObj => ({ target: TARGET.page }),
  word: (i: number): TargetObj => ({ target: TARGET.word, a: i }),
  words: (ws: number[]): TargetObj => ({ target: TARGET.words, words: ws }),
  ayah: (s: number, a: number): TargetObj => ({ target: TARGET.ayah, a: s, b: a }),
  ayahRange: (s: number, a: number, b: number): TargetObj => ({ target: TARGET.ayahRange, a: s, b: a, c: b }),
  line: (n: number): TargetObj => ({ target: TARGET.line, a: n }),
  surah: (s: number): TargetObj => ({ target: TARGET.surah, a: s }),
  range: (a: number, b: number): TargetObj => ({ target: TARGET.range, a, b }),
};
/** A selector as `Sel` makes it: a QVP_SELECTOR_* code and its arguments. */
export interface Selector { selector: number; a?: number; b?: number; c?: number; mark?: string }
/** Make a selector: what a style rule applies to. A mark, category, family or kind is an id or a name; a line is its printed number from 1. */
export const Sel = {
  page: (): Selector => ({ selector: SELECTOR.page }),
  path: (p: number): Selector => ({ selector: SELECTOR.path, a: p }),
  wordPath: (w: number, nth: number): Selector => ({ selector: SELECTOR.wordPath, a: w, b: nth }),
  /** nth mark of the word (0-based, marks only) */
  wordMark: (w: number, nth: number): Selector => ({ selector: SELECTOR.wordMark, a: w, b: nth }),
  wordMarkNamed: (w: number, mark: string, nth = 0): Selector => ({ selector: SELECTOR.wordMarkNamed, a: w, b: markId(mark), c: nth, mark }),
  wordBody: (w: number): Selector => ({ selector: SELECTOR.wordBody, a: w }),
  wordMarks: (w: number): Selector => ({ selector: SELECTOR.wordMarks, a: w }),
  word: (w: number): Selector => ({ selector: SELECTOR.word, a: w }),
  ayah: (s: number, a: number): Selector => ({ selector: SELECTOR.ayah, a: s, b: a }),
  line: (n: number): Selector => ({ selector: SELECTOR.line, a: n }),
  mark: (m: string | number): Selector => ({ selector: SELECTOR.mark, a: markId(m) }),
  category: (c: string | number): Selector => ({ selector: SELECTOR.category, a: named(c, CATEGORY_NAMES) }),
  family: (f: string | number): Selector => ({ selector: SELECTOR.family, a: named(f, FAMILY_NAMES) }),
  kind: (k: string | number): Selector => ({ selector: SELECTOR.kind, a: named(k, KIND_NAMES) }),
  decoration: (k: string | number): Selector => ({ selector: SELECTOR.decoration, a: named(k, DECORATION_NAMES) }),
  decorationIndex: (d: number): Selector => ({ selector: SELECTOR.decorationIndex, a: d }),
  /** A letter of word `w`, by its index in the word, and which part of it (`LETTER_PART`). The letter selectors read
   * the letter layer (`lettersUri`, `attachLetters`): with no layer they select nothing, and the rule takes the layer when it comes. */
  letter: (w: number, letter: number, part: number = LETTER_PART.ALL): Selector => ({ selector: SELECTOR.letter, a: w, b: letter, c: part }),
  /** The nth mark of a letter in text order, from 0. Dots count; a body never does. `letter.marks[nth]` is the path it takes. */
  letterMark: (w: number, letter: number, nth: number): Selector => ({ selector: SELECTOR.letterMark, a: w, b: letter, c: nth }),
  /** Every member of a letter whose path has this mark, by name or id. A body that the page stores as a mark counts too. */
  letterMarkNamed: (w: number, letter: number, mark: string | number): Selector =>
    typeof mark === 'string' ? { selector: SELECTOR.letterMarkNamed, a: w, b: letter, c: markId(mark), mark } : { selector: SELECTOR.letterMarkNamed, a: w, b: letter, c: mark },
  /** The ink of the characters of its `text` `from` to `to` of word `w`, both included, by code-point offset. `from` after `to` is a bad selector. */
  wordChars: (w: number, from: number, to: number): Selector => ({ selector: SELECTOR.wordChars, a: w, b: from, c: to }),
  /** The paths that draw sign `index` of word `w`, as `wordSigns` counts them. */
  wordSign: (w: number, index: number): Selector => ({ selector: SELECTOR.wordSign, a: w, b: index }),
};

// ── records ──────────────────────────────────────────────────────────────────────────────────
/** What a sign written beside a word is. */
export type SignKind = 'division' | 'waqf' | 'sajdah' | 'sajdahLine';
/** A sign written beside a word: its kind, the side of the word it stands on, and its character. */
export interface Sign { kind: SignKind; side: 'before' | 'after'; sign: string }
/** The sign a path draws: `index` as `wordSigns` counts them. */
export interface PathSign { word: number; index: number }
/** What a highlight paints: the words' ink, a band behind them, or both. */
export type HighlightMode = 'ink' | 'band' | 'both';
/** How a mask covers a word: it hides the ink, or draws a block or a blur over it. */
export type MaskMode = 'hide' | 'block' | 'blur';
/** A division of the mushaf by name. */
export type DivisionKind = 'juz' | 'hizb' | 'nisf' | 'rubuAlHizb';
/** One path of a word: its kind, its mark, and the mark's category and family, by id and by name. */
export interface WordPath { index: number; kind: number; kindName: string; mark: number; markName: string; nthMark: number; nthInWord: number; category: number; categoryName: string; family: number; familyName: string; line: number }
/** One word of the page. The box is in page units. `text` is the word alone as quran-text writes it, in the encoding of
 * the KFGQPC font, and draws right only with that font; `textStandard` is the word in standard Unicode, for labels and
 * copying. Neither holds the signs written beside the word: `signs` does, in printed order. */
export interface Word {
  index: number; surah: number; ayah: number; word: number; line: number; lineIndex: number; ayahIndex: number;
  x0: number; y0: number; x1: number; y1: number; text: string; firstPath: number; nPaths: number;
  wordKey: string; ayahKey: string; textStandard: string; signs: Sign[]; label: string; paths: WordPath[];
}
/** One decoration of the page: an ayah mark, a surah name, a basmalah or other furniture. The box is in page units. */
export interface Deco { index: number; decoration: number; decorationName: string; surah: number; ayah: number; line: number; x0: number; y0: number; x1: number; y1: number; text: string; firstPath: number; nPaths: number }
/** The one hit shape for every hit test; the exact variants report distance 0. `isExact` is true only when the point is inside an outline. */
export interface Hit { word: number; path: number; decoration: number; line: number; sign: number; distance: number; isExact: boolean; wordKey: string | null; ayahKey: string | null }
/** One path of a letter: a page path, or a piece cut from a joined outline (`isCut`) at an index past the page's own
 * paths. `at` is its code-point offset in the word's `text`, -1 when it has none. `mark` is the path's mark id and
 * `markName` its name, as the engine names it; body ink has 0. */
export interface LetterMember { path: number; at: number; mark: number; markName: string; isBody: boolean; isCut: boolean }
/**
 * One letter of a word, from the letter layer. `index` is the letter's index in its word, `at` its code-point offset in
 * the word's `qpc` text, `text` its character and `codePoint` the same as a number. `moreAt` is the first other offset
 * its body draws (a tatweel), -1 when none, and `nMoreAt` counts them. The box is in page units: the union of its
 * members' boxes. `hasInk` is false when no member has an outline. `members` holds the bodies first, then the marks in
 * text order, as the engine gives them; `marks` holds the marks alone, so `marks[n]` is the path `Sel.letterMark(word, index, n)` takes.
 */
export interface Letter {
  word: number; index: number; at: number; codePoint: number; text: string; moreAt: number; nMoreAt: number; nMembers: number; nMarks: number;
  x0: number; y0: number; x1: number; y1: number; hasInk: boolean; members: LetterMember[]; marks: LetterMember[];
}
/** The letter role of a path: the letter's index in the path's word (-1 for a word-level mark) and the path's offset (-1 when none). */
export interface PathLetter { letter: number; at: number }
/**
 * The letter under a point. `letter` is its index in `word`, -1 for a word-level mark. `isExact` is true when the point
 * is on ink; then `distance` is 0. A near hit names the letter's first body member as `path`, and `distance` is the
 * distance to the letter's box in page units. `at` is the offset of the path hit or of the letter, -1 when none. `mark`
 * is the mark id of the path hit and `markName` its name. `isBody` is true when the path is a body member of its letter.
 */
export interface LetterHit { word: number; letter: number; path: number; at: number; line: number; sign: number; distance: number; mark: number; markName: string; isExact: boolean; isBody: boolean }
/**
 * Letters by what they are (`findLetters`, a style rule's `letters`). `scope` is the words to look in (the page when
 * left out). `text` is the letter's character, one Unicode scalar, or its code point as a number; left out or `''` is
 * any letter, and a string of more than one character rejects the call (a style rule with one adds no rule). `mark` is a mark name or id that one of the letter's members must carry; none is any. `part` (`LETTER_PART`) is what of
 * each letter a rule takes; it does not filter `findLetters`.
 */
export interface LetterQuery { scope?: Target; text?: string | number; mark?: string | number; part?: number }
/** The part of one ayah that is on this page: `fragment` of `fragments`, with its words and its box in page units. */
export interface Ayah { index: number; surah: number; ayah: number; fragment: number; fragments: number; flags: number; rubuAlHizb: number; firstWord: number; nWords: number; ayahMarkDecoration: number; bbox: number[] }
/** One printed line: its words, its box, and its band, in page units. */
export interface Line { index: number; lineNumber: number; isHeader: boolean; firstWord: number; nWords: number; bbox: number[]; bandY0: number; bandY1: number; center: number }
/** The selected words, their text, and the citation of the selection. */
export interface SelectionInfo { words: number[]; text: string; citation: string; textWithCitation: string }
/** What a loaded page is: its number, its size in page units, its record counts, and its size. */
export interface PageInfo { page: number; width: number; height: number; nLines: number; nAyahs: number; nWords: number; nPaths: number; nDecorations: number; lineSpacing: number; loadMs: number; bytes: number; uri?: string }
/** One search match. `isLooseMatch` is true when only the loose pass found it, and a UI should say so. */
export interface Match { word: number; index: number; isLooseMatch: boolean; wordKey: string; text: string }
/** One surah with text on the page: its ayah count, its banner and basmalah flags, its place and its names. */
export interface Surah { number: number; ayahCount: number; hasSurahHeader: boolean; hasBasmalah: boolean; place: string; surahHeaderDecoration: number; arabic: string; latin: string; english: string }
/** A division that starts on this page, and the ayah and line it starts at. */
export interface Division { division: DivisionKind; number: number; surah: number; ayah: number; line: number; ayahIndex: number }
/** One ayah-mark medallion: its centre and radius, and its ornament and numeral paths. */
export interface Marker { decoration: number; surah: number; ayah: number; line: number; cx: number; cy: number; r: number; ornamentPath: number; ayahNumberPath: number }
/** A surah heading: the box a frame fills, and the title ink inside it. */
export interface SurahHeader { decoration: number; surah: number; line: number; x0: number; y0: number; x1: number; y1: number; titleX0: number; titleY0: number; titleX1: number; titleY1: number }
/** One drawn hizb rosette, with the division numbers it marks. */
export interface Rosette { decoration: number; surah: number; ayah: number; juz: number; hizb: number; nisf: number; rubuAlHizb: number; rubuAlHizbInHizb: number }
/** One sajdah sign on the page, and the ayah it belongs to. */
export interface Sajdah { decoration: number; surah: number; ayah: number; signPath: number }
/** The crop rectangle of a target, and how many words it holds. */
export interface CropBox { x0: number; y0: number; x1: number; y1: number; nWords: number; ayahMarkDecoration: number }
/** A zoom and pan of the page: the scale and the offset of its origin. */
export interface ViewState { scale: number; offsetX: number; offsetY: number }
/** One group's place in a layout. */
export interface Placement { dx: number; dy: number; kx: number; ky: number }
/**
 * Page to viewport. On a printed page, viewX = offsetX + x · scale and viewY = offsetY + (y + lineDy[line]) · scale, except on an
 * opening page in a page frame, whose lines are bigger too: ask `wordBoundsView` there.
 * A reflowed page, which the default stepped zoom gives once the reader zooms in, moves words, not lines, so `lineDy`
 * places nothing there and `lineDy` and `slots` hold the rows: ask `wordBoundsView` where a word is, and `hitTestView`
 * what is under a point. Draw at fitX + fitScale · viewX, fitY + fitScale · viewY, and put the pan and zoom on top.
 * The content holds the border and the labels of a dressed page. On a printed page `fitScale` shrinks it to fit both the
 * viewport width and height (never above 1), and it is centred. On a reflowed page `fitScale` is 1 and the content
 * scrolls: it is centred across the viewport, and its top is at the top of the viewport.
 */
export interface Layout { scale: number; offsetX: number; offsetY: number; contentW: number; contentH: number; lineSpacing: number; fitScale: number; fitX: number; fitY: number; lineDy: number[]; slots: number[][] }
/** Timings and counts of the last frame and the page load, for a debug overlay. */
export interface Stats { loadMs: number; bytes: number; baseMs: number; overlayMs: number; basePaths: number; overlayPaths: number; bands: number; hitUs: number; animating: boolean; styleHandles: number; highlightHandles: number; engineVersion: string; viewScale: number; layout: Layout | null }
/** One surah of the atlas: the page it starts on, its ayah count, its place and its names. */
export interface AtlasSurah { number: number; page: number; ayahCount: number; place: string; arabic: string; latin: string; english: string }
/** Where a division starts: the ayah and the page. */
export interface AtlasRubuAlHizb { rubuAlHizb: number; surah: number; ayah: number; page: number; ayahKey: string }

/** How a highlight looks. The paddings and the radius are page units, and `transitionMs` is the transition time. */
export interface HighlightStyle { mode?: HighlightMode; ink?: Color; band?: Color; height?: 'lineSpacing' | 'ink'; padX?: number; padY?: number; radius?: number; seam?: number; transitionMs?: number; layer?: number }
/** One declarative highlight; the native side keeps id → handle and calls highlight / moveHighlight / restyleHighlight / removeHighlight on diff. */
export interface Highlight { id: string; target: Target; style?: HighlightStyle }
/**
 * One declarative style rule: `selector` (→ page.style), `letters` (→ page.styleLetters), `target` (→ page.styleTarget)
 * or `tajweed` (→ page.styleTajweed); `hide` → page.hide(selector). A `tajweed` rule colours the page as a scheme does:
 * `classIndex` is one class of the scheme, left out for every class, and `color` replaces the scheme's colours, left
 * out for each class's own. Its `layer` defaults to `LAYER.THEME`; the other rules' to `LAYER.BASE`. Its colours take
 * letters, so it selects nothing until the page has its letter layer (`lettersUri`). A rule that names a freed scheme adds nothing.
 *
 * A change of paint runs at the longer of the old and the new `transitionMs`, so a rule with none fades in over one
 * that has one (docs/reference/styles.md).
 */
export interface StyleRule {
  id: string; selector?: Selector; letters?: LetterQuery; target?: Target; tajweed?: QvpTajweed | number; classIndex?: number;
  color?: Color; transitionMs?: number; layer?: number; hide?: boolean;
}
/** Colours by mark family, and by mark name in `marks`. A colour left out keeps what the page has. */
export interface Theme { ink?: Color; diacritics?: Color; dots?: Color; waqf?: Color; sifr?: Color; ayahMark?: Color; ayahNumber?: Color; surahHeader?: Color; marks?: Record<string, Color>; transitionMs?: number }
/** `from` masks every word from that index to the end of the page instead of `target`. */
export interface Mask { target?: Target; from?: number; mode?: MaskMode; blockColor?: Color; padX?: number; padY?: number; radius?: number; reverse?: boolean; /** fade `hide` words in and out over this many milliseconds; 0 = instant */ transitionMs?: number }
/** Greyed-page reveal: `revealStart(lit, byAyah, grey, ink, ayahMarks, transitionMs)` then `revealGoto(at)` whenever `at` changes; null → revealStop. */
export interface Reveal { lit?: number; byAyah?: boolean; grey?: Color; ink?: Color; ayahMarks?: boolean; transitionMs?: number; at?: number }

// ── dress: another mushaf's ornaments, and labels around the text ──
/** The kind of an ornament, as `docs/API.md` names it. */
export type OrnamentKind = (typeof ORNAMENT_KIND)[number];
/** A label a dress can put around the text. */
export type DressLabel = (typeof DRESS_LABEL)[number];
/** Where an ornament comes from: a scanned mushaf, a font, or the drawing the print was made from. */
export type Lineage = 'scan' | 'font' | 'vector';
/** One printed colour of an ornament. `color` is 0xRRGGBBAA; alpha 0 is the design's slot. */
export interface OrnamentPart { index: number; color: number; stroke: boolean; name: string }
/** What an ornament may be redistributed under. Read it before you publish a dressed page. */
export interface Licence { id: string; status: string; redistributable: boolean; attribution: string }
/** One ornament of a set: a medallion, a band, a border, a margin frame or a lettering, from a mushaf or a font.
 * `hasPlaques` is true for a border that holds the running heads and the page number in plaques of its own. */
export interface Ornament { index: number; kind: OrnamentKind; lineage: Lineage; style: string; riwayah: string; hasPlaques: boolean; licence: Licence; parts: OrnamentPart[] }
/** One mushaf or font of a set, with the ornament it has of each kind or null. */
export interface OrnamentStyle { style: string; riwayah: string; lineage: Lineage; ayahMark: Ornament | null; surahHeader: Ornament | null; pageFrame: Ornament | null; marginFrame: Ornament | null }
/** An ornament of the set, its index, or a style name (the ornament of that kind in that style). */
export type OrnamentRef = Ornament | number | string | null;
/**
 * What to put on a page: up to one ornament of each kind, and labels around its text. A border and labels are part of
 * the page: its layout holds them inside the padding, and fits, fills and scrolls with them as it does without.
 *
 * `style` names a mushaf and takes its medallion, band, border and margin frame together. `ayahMark`, `surahHeader`,
 * `pageFrame` and `marginFrame` each override it for that kind, and null is none.
 *
 * `labels` is what stands around the text: `true` for everything, or a list of `DRESS_LABEL`. They work with a border
 * and without one, and pages 1 and 2 show none, as in print. A margin mark stands in the `marginFrame`, and without one
 * in the plain medallion of the lettering. `lettering` is what the labels are drawn in; left out, it is the one printed
 * with the border. `labelScale` sizes the labels outside a border and the margin frame against the print's (0 is 1).
 *
 * `atBinding` says the page is one of an open mushaf: it stands at the binding, on the left of an odd page and on the
 * right of an even one. The room for the margin marks, and what a border leaves blank beside itself, are then on the
 * outer side of every page, with a mark or without one, so the text keeps its place as the reader turns the pages.
 * Without it a page stands in the middle of its room.
 *
 * `gap` is the air beside the text (`DEFAULTS.BORDER_GAP`), `gapY` the air above and below it (0, the default, takes the mushaf's own), and `bandGap`
 * how far a surah band stays inside the text column (0), both in page units. `ayahMarkScale` sizes the medallion
 * against the printed ring, and 0 takes the design's own size. `pageFrameScale` sizes the border against the printed
 * proportion. The pattern scales as a whole, so a bigger border has fewer flowers along each side, and nothing is
 * stretched. 0 is the printed proportion, but no more than a narrow screen has room for.
 *
 * `lineArt` draws kinds as their pen lines alone, in the page's ink: `true` for every kind, or a list of kinds. `dark`
 * says the page is dark: every colour of a design keeps its hue, its pen lines turn light and its pale tints dark.
 * `colors` repaints parts, `[ornament, part, colour]`, and each colour is used as it is. A lettering has two parts: 0
 * is the labels, and 1 the plain medallion of a margin mark.
 */
export interface DressSpec {
  style?: string | null;
  ayahMark?: OrnamentRef; surahHeader?: OrnamentRef; pageFrame?: OrnamentRef; marginFrame?: OrnamentRef;
  labels?: boolean | DressLabel[]; lettering?: OrnamentRef;
  gap?: number; gapY?: number; bandGap?: number; ayahMarkScale?: number; pageFrameScale?: number; labelScale?: number; atBinding?: boolean;
  lineArt?: boolean | OrnamentKind[]; dark?: boolean;
  colors?: [Ornament | number, number, Color][];
}
/** The engine's readout of a dressed page: the index of each ornament it wears, and how many of each it shows.
 * `frameRepeats` is the flowers of the border, all four sides together. `viewBox` is [x, y, w, h] in page units, the
 * page with its border and labels. */
export interface DressInfo {
  ayahMark: number | null; surahHeader: number | null; pageFrame: number | null; marginFrame: number | null; lettering: number | null;
  ayahMarks: number; surahHeaders: number; frameRepeats: number; labels: number;
  draws: number; revision: number; viewBox: [number, number, number, number];
}
/** What a mark in the margin says. */
export type MarginMark = 'rubu_al_hizb' | 'nisf_al_hizb' | 'thalathat_arba_al_hizb' | 'hizb' | 'juz' | 'sajdah' | 'saktah';
/**
 * One label around the text, in view dp, as `wordBoundsView` gives a word: the pan and the zoom are in it. `number` is
 * the surah, juz, hizb or page it names, or for a margin mark what it says. `x0`…`y1` is the free place the label stands
 * in and `side` the side of it the label is set at, for an app that writes the label in a font of its own. The labels
 * on one side of the running head share a place, and a margin mark has the place inside its frame, or its plain
 * medallion. `ink` is the box of the words. `isDrawn` is false and `ink` null when the set has no drawing for the label.
 * `baseline` is the label's baseline, or for a margin mark the middle of the line it is level with.
 */
export interface PageLabel {
  label: 'surah_name' | 'surah_number' | 'juz' | 'hizb' | 'page_number' | 'margin_mark'; number: number | MarginMark;
  side: 'left' | 'center' | 'right'; isDrawn: boolean; x0: number; y0: number; x1: number; y1: number;
  ink: { x0: number; y0: number; x1: number; y1: number } | null; baseline: number;
}
/** The `dress` prop: a spec plus the ornament set it names. */
export interface Dress extends DressSpec { ornaments: QvpOrnaments | number }

// ── tajweed: a printed mushaf's colour scheme ──
/** A label in each language the scheme has, by language code ('ar', 'en', ...). */
export type TajweedLabel = Record<string, string>;
/** One class of a scheme, as the engine reads it: `color` is 0xRRGGBBAA. */
export interface TajweedClass { index: number; id: string; label: TajweedLabel; color: number; priority: number }
/** One entry of the printed legend: one colour (0xRRGGBBAA), and the indexes of the classes it stands for. */
export interface TajweedLegendEntry { label: TajweedLabel; color: number; classes: number[] }
/** The header of a scheme file, as the file has it: its colours are CSS strings. `QvpTajweed.classes` and `QvpTajweed.legend` are what the engine reads. */
export interface TajweedHeader {
  format: string; scheme: string; name: TajweedLabel; /** For a button or a list; absent before schemes 0.3. */ shortName?: TajweedLabel; riwayah: string; corpusVersion: string; printed: unknown;
  edition: { id: string; sha256: string } | null;
  classes: { id: string; label: TajweedLabel; color: string; priority: number }[];
  legend: { label: TajweedLabel; color: string; classes: number[] }[]; missing: unknown;
}

// ── the view ─────────────────────────────────────────────────────────────────────────────────
/** How the words are broken onto rows. */
export type Breaks = 'greedy' | 'even' | 'fitted' | 'printed';
/** What a pinch does to the page: the engine owns the policy, this names which one. */
export type ZoomMode = 'stepped' | 'continuous' | 'magnify';
/** Where the reader's zoom control stands: the mode, the step, and the size in force. */
export interface Zoom { mode: ZoomMode; step: number; zoom: number }

/** The props of `QvpPageView`. Lengths are dp; the declarative props are reconciled on the native side. */
export interface QvpPageViewProps extends ViewProps {
  /** 'asset://pages/042.qvp' | 'file:///…' | '/abs/path' | 'base64:…' — the package ships no page data. */
  pageUri?: string;
  pageBase64?: string;
  /** optional NNN.qvl letter layer, same URI schemes. It is attached after the page loads, and a new value attaches
   * that layer to the page in view, in place of the one before. The engine has no detach: with the prop left out
   * again, the layer stays until the next page loads. A layer the engine refuses is logged; `hasLetters` says. */
  lettersUri?: string;
  padTop?: number; padBottom?: number; padSide?: number;
  /** spacing only opens up: lineSpacing < 1 is clamped by the engine */
  lineSpacing?: number; fillHeight?: boolean;
  /** Draw source-native frames around surah names on the printed page. */
  surahHeaderFrames?: boolean;
  /** Keep the border and the labels when the reader enlarges the page. By default an enlarged page
   * leaves them out, fading as the text grows, and the text takes the whole width. */
  keepSurround?: boolean;
  /** Keep the printed rows or break them again as the reader zooms in. */
  reflowBreaks?: Breaks;
  paperColor?: Color; defaultInk?: Color; selectionBand?: Color;
  /** The language of the label a screen reader reads for the page; English by default. */
  labelLanguage?: 'en' | 'ar';
  /** The atlas that names the surahs in that label; with it the label says the surahs and the
   * juz as well as the page. */
  labelAtlas?: QvpAtlas;
  selectionEnabled?: boolean; zoomEnabled?: boolean; hitMaxDistance?: number;
  /** What a pinch does to the page. `stepped` reflows onto the page's own zoom steps and is
   * the default a reader gets; `continuous` reflows to the zoom the fingers ask for; `magnify`
   * scales the printed page and leaves the rows alone. */
  zoomMode?: ZoomMode;
  /** The step to sit on: 0 is the printed page, 1 upwards the page's own steps. Leave it out
   * to let the reader's pinch drive it. */
  zoomStep?: number;
  theme?: Theme | null;
  styles?: StyleRule[];
  highlights?: Highlight[];
  mask?: Mask | null;
  reveal?: Reveal | null;
  /** Another mushaf's ornaments and the labels around the text, painted behind the ink. Native compares the spec by
   * value: an equal spec is a no-op and a changed one dresses the page again. `null` undresses it. It is applied again to
   * every page the view loads. The reader's pan and zoom stay, unless the new dress moves the text. */
  dress?: Dress | null;
  onWordTap?: (e: { word: Word; hit: Hit }) => void;
  onDecorationTap?: (e: { decoration: Deco; hit: Hit }) => void;
  onEmptyTap?: () => void;
  onSelectionChanged?: (e: SelectionInfo) => void;
  onPageLoad?: (e: PageInfo) => void;
  onRevealChanged?: (e: { steps: number; at: number | null }) => void;
  /** A sideways flick the engine read as a page turn, in pages, in reading order: a mushaf is
   * read right to left, so a flick to the right gives +1. Which page that is belongs to the
   * app, so the view turns nothing by itself. */
  onSwipe?: (e: { pages: number }) => void;
  /** The size the reader is at changed: a pinch committed, or a step was asked for. */
  onZoomChanged?: (e: Zoom) => void;
  /** The `dress` prop was applied: the engine's readout, or null when it refused the spec or the page is undressed. */
  onDressChanged?: (e: { info: DressInfo | null }) => void;
  /** A prop could not be applied: a page that did not load, a set the engine refused. A page that
   * did not load is read again at the next change of a prop, and by `retryLoad`. */
  onError?: (e: { message: string }) => void;
}
type NativeProps = ViewProps & Omit<QvpPageViewProps, 'labelAtlas' | 'dress' | 'onWordTap' | 'onDecorationTap' | 'onEmptyTap' | 'onSelectionChanged' | 'onPageLoad' | 'onRevealChanged' | 'onSwipe' | 'onZoomChanged' | 'onDressChanged' | 'onError'> & {
  dress?: object | null;
  labelAtlas?: number;
  onDressChanged?: (e: NativeSyntheticEvent<{ info: DressInfo | null }>) => void;
  onWordTap?: (e: NativeSyntheticEvent<{ word: Word; hit: Hit }>) => void;
  onDecorationTap?: (e: NativeSyntheticEvent<{ decoration: Deco; hit: Hit }>) => void;
  onEmptyTap?: (e: NativeSyntheticEvent<{}>) => void;
  onSelectionChanged?: (e: NativeSyntheticEvent<SelectionInfo>) => void;
  onPageLoad?: (e: NativeSyntheticEvent<PageInfo>) => void;
  onRevealChanged?: (e: NativeSyntheticEvent<{ steps: number; at: number | null }>) => void;
  onSwipe?: (e: NativeSyntheticEvent<{ pages: number }>) => void;
  onZoomChanged?: (e: NativeSyntheticEvent<Zoom>) => void;
  onError?: (e: NativeSyntheticEvent<{ message: string }>) => void;
};
const NativeQvpPageView = requireNativeComponent<NativeProps>('QvpPageView') as HostComponent<NativeProps>;

function checkLetters(q: LetterQuery): void {
  checkTarget(q.scope);
  if (typeof q.mark === 'string' && q.mark !== '') markId(q.mark);
}
function checkStyle(r: StyleRule): void {
  if (r.selector?.mark != null) markId(r.selector.mark);
  if (r.letters) checkLetters(r.letters);
  checkTarget(r.target);
}
function checkHighlight(h: Highlight): void {
  checkTarget(h.target);
  oneOf('highlight mode', h.style?.mode, HIGHLIGHT_MODES);
  oneOf('band height', h.style?.height, BAND_HEIGHTS);
}
const colorKeys = ['ink', 'band', 'diacritics', 'dots', 'waqf', 'sifr', 'ayahMark', 'ayahNumber', 'surahHeader', 'color', 'blockColor', 'grey'];
function normColors<X>(o: X): X {
  if (o == null || typeof o !== 'object') return o;
  if (Array.isArray(o)) return o.map(normColors) as X;
  const out: any = {};
  for (const [k, v] of Object.entries(o as any)) {
    if (colorKeys.includes(k) && (typeof v === 'string' || typeof v === 'number')) out[k] = css(v);
    else if (k === 'marks' && v && typeof v === 'object') out[k] = Object.fromEntries(Object.entries(v as any).map(([m, c]) => [m, css(c as Color)]));
    else if (k === 'style' || k === 'target' || k === 'selector') out[k] = k === 'style' ? normColors(v) : v;
    else out[k] = v;
  }
  return out;
}

/** Imperative handle: the page-bound module API plus the react tag. */
export type QvpPageViewHandle = PageApi & { tag: () => number };

/** One mushaf page, drawn natively. Give it a ref to call the page-bound API, or use `useQvp`. */
export const QvpPageView = forwardRef<QvpPageViewHandle, QvpPageViewProps>(function QvpPageView(props, ref) {
  const native = useRef<any>(null);
  const { labelAtlas, theme, styles, highlights, mask, reveal, dress, paperColor, defaultInk, selectionBand, onWordTap, onDecorationTap, onEmptyTap, onSelectionChanged, onPageLoad, onRevealChanged, onSwipe, onZoomChanged, onDressChanged, onError, ...rest } = props;
  const tag = () => findNodeHandle(native.current) ?? -1;
  useImperativeHandle(ref, () => ({ tag, ...bindPage(tag) }), []);
  const nTheme = useMemo(() => {
    Object.keys(theme?.marks ?? {}).forEach(markId);
    return theme ? normColors(theme) : null;
  }, [theme]);
  // a tajweed rule names its scheme by the native id
  const nStyles = useMemo(() => (styles?.forEach(checkStyle), styles ? normColors(styles.map(r => (r.tajweed == null ? r : { ...r, tajweed: tajweedId(r.tajweed) }))) : []), [styles]);
  const nHighlights = useMemo(() => (highlights?.forEach(checkHighlight), highlights ? normColors(highlights) : []), [highlights]);
  const nMask = useMemo(() => {
    checkTarget(mask?.target);
    oneOf('mask mode', mask?.mode, MASK_MODES);
    return mask ? normColors(mask) : null;
  }, [mask]);
  oneOf('label language', props.labelLanguage, ['en', 'ar']);
  oneOf('zoom mode', props.zoomMode, ['stepped', 'continuous', 'magnify']);
  oneOf('reflow breaks', props.reflowBreaks, ['greedy', 'even', 'fitted', 'printed']);
  const nReveal = useMemo(() => (reveal ? normColors(reveal) : null), [reveal]);
  const nDress = useMemo(() => (dress ? { ...dressSpec(dress), ornaments: ornamentsId(dress.ornaments) } : null), [dress]);
  return (
    <NativeQvpPageView
      ref={native}
      {...rest}
      paperColor={css(paperColor)}
      defaultInk={css(defaultInk)}
      selectionBand={css(selectionBand)}
      labelAtlas={labelAtlas?.id ?? 0}
      theme={nTheme}
      styles={nStyles}
      highlights={nHighlights}
      mask={nMask}
      reveal={nReveal}
      dress={nDress}
      onWordTap={onWordTap ? (e: NativeSyntheticEvent<{ word: Word; hit: Hit }>) => onWordTap(e.nativeEvent) : undefined}
      onDecorationTap={onDecorationTap ? (e: NativeSyntheticEvent<{ decoration: Deco; hit: Hit }>) => onDecorationTap(e.nativeEvent) : undefined}
      onEmptyTap={onEmptyTap ? () => onEmptyTap() : undefined}
      onSelectionChanged={onSelectionChanged ? (e: NativeSyntheticEvent<SelectionInfo>) => onSelectionChanged(e.nativeEvent) : undefined}
      onPageLoad={onPageLoad ? (e: NativeSyntheticEvent<PageInfo>) => onPageLoad(e.nativeEvent) : undefined}
      onRevealChanged={onRevealChanged ? (e: NativeSyntheticEvent<{ steps: number; at: number | null }>) => onRevealChanged(e.nativeEvent) : undefined}
      onSwipe={onSwipe ? (e: NativeSyntheticEvent<{ pages: number }>) => onSwipe(e.nativeEvent) : undefined}
      onZoomChanged={onZoomChanged ? (e: NativeSyntheticEvent<Zoom>) => onZoomChanged(e.nativeEvent) : undefined}
      onDressChanged={onDressChanged ? (e: NativeSyntheticEvent<{ info: DressInfo | null }>) => onDressChanged(e.nativeEvent) : undefined}
      onError={onError ? (e: NativeSyntheticEvent<{ message: string }>) => onError(e.nativeEvent) : undefined}
    />
  );
});

// ── the passage view ─────────────────────────────────────────────────────────────────────────
/** Where the rows of a passage start: at the right edge, in the middle, or across the width. */
export type PassageAlign = 'right' | 'center' | 'justified';
/** One row of a laid-out passage, in dp: the box of its ink, and `baseline`, the y its words sit on. */
export interface PassageRow { x0: number; y0: number; x1: number; y1: number; baseline: number }
/** One word of a laid-out passage with its signs, in dp: its key, the page it is printed on and its row.
 * `x0`…`y1` is the word and its signs; `wordX0`…`wordY1` is the word alone, which leaves out the signs:
 * the word that closes an ayah leaves its medallion out. */
export interface PassageWord { surah: number; ayah: number; word: number; wordKey: string; page: number; row: number; x0: number; y0: number; x1: number; y1: number;
  wordX0: number; wordY0: number; wordX1: number; wordY1: number }
/** The box of the shown words of one ayah of a laid-out passage, in dp. */
export interface PassageAyah { surah: number; ayah: number; x0: number; y0: number; x1: number; y1: number }
/** One ayah of a passage, with its text from the page's own word records. */
export interface PassageText { surah: number; ayah: number; text: string }
/** A laid-out passage, in dp. `printedLineSpacing` is the passage's printed line, in page units: what
 * `lineHeight` divides by. `ellipsis` is where the view drew the ellipsis after a cut. */
export interface PassageLayout {
  width: number; height: number; scale: number; lineSpacing: number; printedLineSpacing: number;
  isTruncated: boolean; ellipsis: number[] | null;
  rows: PassageRow[]; words: PassageWord[]; ayahs: PassageAyah[]; texts: PassageText[];
}
/** The props of `QvpPassageView`. Lengths are dp. */
export interface QvpPassageViewProps extends ViewProps {
  /** The pages that print the range, in any order; the same URI schemes as `pageUri`. */
  pageUris: string[];
  surah: number;
  /** The first and last ayah; `to` defaults to `from`. Left out for a basmalah. */
  from?: number; to?: number;
  /** The basmalah printed above `surah`, one row and no words. Surahs 1 and 9 have none. */
  basmalah?: boolean;
  /** The medallion that closes ayah `from` of `surah`, alone on one row, with no words: show an
   * ayah's number apart from its words. It is the page's printed medallion, or the `dress` design. */
  ayahMark?: boolean;
  /** dp per page unit (1), or `lineHeight`: dp per printed line, which wins when both are given. */
  scale?: number; lineHeight?: number;
  /** Leading as a multiple of the printed line (1), and the padding around the rows in dp (2). */
  lineSpacing?: number; padding?: number;
  align?: PassageAlign;
  /** Cut the passage after this many rows (0 = no cut), with room for an ellipsis this wide in dp.
   * `keepAyahMark` puts the medallion of the last ayah after the ellipsis. */
  maxRows?: number; ellipsisWidth?: number; keepAyahMark?: boolean;
  /** Lay the words out with no ayah medallions and no room kept for them; `ayahMark` draws one alone. */
  omitAyahMarks?: boolean;
  /** How far a justified row's gaps may open, as a multiple of the usual air (0 = the engine's default). */
  maxStretch?: number;
  /** The ayah medallion of another mushaf: the page view's `dress` prop, of which the passage takes the
   * medallion (`ayahMark` or the style's, `ayahMarkScale`, line art and colours). Each design sits on
   * its printed ring, the layout makes room for it, and the view paints it behind the ink. A spec with
   * no medallion, or null, shows the printed medallions. */
  dress?: Dress | null;
  ink?: Color; paperColor?: Color;
  /** The layout the engine made for this width. The view takes its height from it unless the style gives one. */
  onPassageLayout?: (e: PassageLayout) => void;
  onError?: (e: { message: string }) => void;
}
type NativePassageProps = ViewProps & Omit<QvpPassageViewProps, 'onPassageLayout' | 'onError' | 'ink' | 'paperColor' | 'dress'> & {
  ink?: string; paperColor?: string; dress?: object | null;
  onPassageLayout?: (e: NativeSyntheticEvent<PassageLayout>) => void;
  onError?: (e: NativeSyntheticEvent<{ message: string }>) => void;
};
const NativeQvpPassageView = requireNativeComponent<NativePassageProps>('QvpPassageView') as HostComponent<NativePassageProps>;

/** A range of complete ayahs, or a surah's basmalah, laid out on rows of this view's width and drawn
 * natively. The engine lays it out; JS sees the layout through `onPassageLayout`. */
export function QvpPassageView(props: QvpPassageViewProps) {
  const { ink, paperColor, dress, onPassageLayout, onError, style, ...rest } = props;
  // The height is the engine's answer for the width, so it arrives with the first layout.
  const [height, setHeight] = useState<number | undefined>(undefined);
  const nDress = useMemo(() => (dress ? { ...dressSpec(dress), ornaments: ornamentsId(dress.ornaments) } : null), [dress]);
  return (
    <NativeQvpPassageView
      {...rest}
      dress={nDress}
      style={[{ height }, style]}
      ink={css(ink)}
      paperColor={css(paperColor)}
      onPassageLayout={(e: NativeSyntheticEvent<PassageLayout>) => { setHeight(e.nativeEvent.height); onPassageLayout?.(e.nativeEvent); }}
      onError={onError ? (e: NativeSyntheticEvent<{ message: string }>) => onError(e.nativeEvent) : undefined}
    />
  );
}

// ── the module ───────────────────────────────────────────────────────────────────────────────
const M = NativeModules.QvpModule as any;
// Before the first use: reading the constants of a missing module is a TypeError, and this
// message says what to do instead.
if (!M) throw new Error('@quran.ws/qvp-react-native: native module QvpModule not linked; rebuild the app (on iOS, run pod install first; see README)');

/** The native module's constants: the engine's name tables, and its defaults by camelCase name
 * (`QVP_DEFAULT_*` in qvp.h; colours as unsigned 0xRRGGBBAA). */
interface NativeConstants { version?: string; formatVersion?: number; marks?: string[]; kinds?: string[]; families?: string[]; categories?: string[]; decorations?: string[]; divisions?: string[]; places?: string[]; defaults?: Record<string, number> }
// The engine's name tables, read through the native module's constants; no table lives here.
const NAMES = (M.getConstants?.() ?? {}) as NativeConstants;
const KIND_NAMES: string[] = NAMES.kinds ?? [];
const FAMILY_NAMES: string[] = NAMES.families ?? [];
const CATEGORY_NAMES: string[] = NAMES.categories ?? [];
const DECORATION_NAMES: string[] = NAMES.decorations ?? [];
/** Every mark name, from the engine; the index is the mark's id. */
export const MARKS: string[] = NAMES.marks ?? [];
/** One default from the native module. No fallback: a missing key means the native module
 * predates this package, and the error says so. */
const nativeDefault = (key: string): number => {
  const v = NAMES.defaults?.[key];
  if (typeof v !== 'number') throw new Error(`@quran.ws/qvp-react-native: native module QvpModule is older than this package (no default ${key}); rebuild the app`);
  return v;
};
const SNAKE = (camel: string) => camel.replace(/([A-Z])/g, '_$1').toUpperCase();
/** The engine's defaults (QVP_DEFAULT_* in qvp.h), read from the native module: every one under
 * its header name, and the ones a host reads most with their own doc comments. */
export const DEFAULTS: Readonly<Record<string, number>> & {
  /** The size a scanned medallion takes when `ayahMarkScale` is 0, in rings. */
  readonly AYAH_MARK_SCALE_SCAN: number;
  /** The air between the text and a border when `gap` is left out, page units. */
  readonly BORDER_GAP: number;
  readonly BORDER_GAP_Y: number;
  /** How far a reflowed row much shorter than its neighbours opens towards them. */
  readonly REFLOW_RELAX: number;
  /** How far a reflowed row's gaps may open, in word gaps. */
  readonly REFLOW_MAX_STRETCH: number;
  /** Side padding of the selection band, page units. */
  readonly SELECTION_PAD_X: number;
  /** How long a view takes to fade the surround of an enlarged page out, and back, in ms. */
  readonly SURROUND_FADE_MS: number;
  /** The ink the text has at the start of that fade, 0 to 1. */
  readonly SURROUND_FADE_INK: number;
} = Object.freeze({
  ...Object.fromEntries(Object.entries(NAMES.defaults ?? {}).map(([k, v]) => [SNAKE(k), v])),
  AYAH_MARK_SCALE_SCAN: nativeDefault('ayahMarkScaleScan'),
  BORDER_GAP: nativeDefault('borderGap'),
  BORDER_GAP_Y: nativeDefault('borderGapY'),
  REFLOW_RELAX: nativeDefault('reflowRelax'),
  REFLOW_MAX_STRETCH: nativeDefault('reflowMaxStretch'),
  SELECTION_PAD_X: nativeDefault('selectionPadX'),
  SURROUND_FADE_MS: nativeDefault('surroundFadeMs'),
  SURROUND_FADE_INK: nativeDefault('surroundFadeInk'),
});
/** A name table of the engine (QVP_NAMES_*). */
export type NameTable = 'marks' | 'kinds' | 'families' | 'categories' | 'decorations' | 'divisions' | 'places';
const idOf = (v: string | number, names: string[]) => { if (typeof v === 'number') return v; const i = names.indexOf(v); return i < 0 ? 255 : i; };
// an id, or a name the table holds; 'unknown' is id 255 everywhere
const named = (v: string | number, names: string[]) => {
  const id = idOf(v, names);
  if (id === 255 && typeof v === 'string' && v !== 'unknown') throw new TypeError(`the engine has no name '${v}'`);
  return id;
};
/** Get a mark's id by its name. A number passes through; a name the engine does not have throws. */
export function markId(name: string | number): number { return named(name, MARKS); }

/** How `search` matches: the mode, whether it normalises, whether it tries the loose pass, and the most matches (0 for all). */
export interface SearchOptions { mode?: 'includes' | 'exact' | 'prefix'; normalize?: boolean; looseMatch?: boolean; limit?: number }
/** What a text takes. `standard` (true when left out) takes the words in standard Unicode, false their `text`, which
 * needs the KFGQPC font. `signs` (true when left out) adds the signs: with `standard`, the waqf and sajdah signs;
 * without it, every sign. */
export interface TextForm { standard?: boolean; signs?: boolean }
/** How `text` joins the words: what it takes, and the separators between words and between lines. */
export interface TextOptions extends TextForm { wordSep?: string; lineSep?: string }
/** How a crop is cut: the padding in page units, whether the ayah marks stay, and the background. */
export interface CropOptions { pad?: number; keepAyahMarks?: boolean; background?: Color }
/** How a gap-aware hit test resolves a point: the farthest distance (0 for no bound), the gap bias, and whether an exact hit wins. */
export interface HitOptions { maxDistance?: number; gapBias?: number; preferExact?: boolean }

/** Page-bound queries; `tag` is the react tag of a mounted `<QvpPageView />` (`findNodeHandle`). */
export const Qvp = {
  info: (tag: number): Promise<PageInfo> => M.info(tag),
  words: (tag: number): Promise<Word[]> => M.words(tag),
  word: (tag: number, index: number): Promise<Word | null> => M.word(tag, index),
  ayahs: (tag: number): Promise<Ayah[]> => M.ayahs(tag),
  lines: (tag: number): Promise<Line[]> => M.lines(tag),
  decorations: (tag: number): Promise<Deco[]> => M.decorations(tag),
  findWord: (tag: number, s: number, a: number, w: number): Promise<number> => M.findWord(tag, s, a, w),
  targetWords: async (tag: number, target: Target): Promise<number[]> => { checkTarget(target); return M.targetWords(tag, target); },
  /** The word alone as quran-text writes it (`Word.text`); '' for no such word. */
  wordText: (tag: number, i: number): Promise<string> => M.wordText(tag, i),
  /** The word in standard Unicode, without signs; '' for no such word. */
  wordTextStandard: (tag: number, i: number): Promise<string> => M.wordTextStandard(tag, i),
  /** The signs written beside a word, in printed order. */
  wordSigns: (tag: number, i: number): Promise<Sign[]> => M.wordSigns(tag, i),
  /** The sign a path draws, or null. */
  pathSign: (tag: number, path: number): Promise<PathSign | null> => M.pathSign(tag, path),
  surahs: (tag: number): Promise<Surah[]> => M.surahs(tag),
  divisions: (tag: number): Promise<Division[]> => M.divisions(tag),
  surahHeaders: (tag: number): Promise<SurahHeader[]> => M.surahHeaders(tag),
  surahHeadersView: (tag: number): Promise<SurahHeader[]> => M.surahHeadersView(tag),
  ayahMarks: (tag: number): Promise<Marker[]> => M.ayahMarks(tag),
  ayahMarksView: (tag: number): Promise<Marker[]> => M.ayahMarksView(tag),
  rosettes: (tag: number): Promise<Rosette[]> => M.rosettes(tag),
  sajdahs: (tag: number): Promise<Sajdah[]> => M.sajdahs(tag),
  ayahKeys: (tag: number): Promise<{ surah: number; ayah: number; ayahKey: string }[]> => M.ayahKeys(tag),
  ayahWordCount: (tag: number, s: number, a: number): Promise<{ count: number; isComplete: boolean }> => M.ayahWordCount(tag, s, a),
  reciteMap: (tag: number, s: number, a: number, nSegments: number): Promise<number[] | null> => M.reciteMap(tag, s, a, nSegments),
  wordLabel: (tag: number, i: number): Promise<string> => M.wordLabel(tag, i),
  ayahLabel: (tag: number, i: number): Promise<string> => M.ayahLabel(tag, i),
  /** What the page view says of itself to a screen reader. */
  pageLabel: async (tag: number, language: 'en' | 'ar' = 'en', atlas?: QvpAtlas): Promise<string> => { oneOf('language', language, ['en', 'ar']); return M.pageLabel(tag, language, atlas?.id ?? 0); },
  /** Where the current layout put decoration `i`, or null. */
  decorationPlacement: (tag: number, i: number): Promise<Placement | null> => M.decorationPlacement(tag, i),
  text: async (tag: number, target: Target = 'page', opts?: TextOptions): Promise<string> => { checkTarget(target); return M.text(tag, target, opts ?? null); },
  search: async (tag: number, query: string, opts?: SearchOptions): Promise<Match[]> => { oneOf('search mode', opts?.mode, SEARCH_MODES); return M.search(tag, query, opts ?? null); },
  citation: (tag: number, words: number[]): Promise<string> => M.citation(tag, words),
  hitTestExact: (tag: number, x: number, y: number): Promise<Hit | null> => M.hitTestExact(tag, x, y),
  hitTest: (tag: number, x: number, y: number, opts?: HitOptions): Promise<Hit | null> => M.hitTest(tag, x, y, opts ?? null),
  hitTestExactView: (tag: number, x: number, y: number): Promise<Hit | null> => M.hitTestExactView(tag, x, y),
  hitTestView: (tag: number, x: number, y: number, opts?: HitOptions): Promise<Hit | null> => M.hitTestView(tag, x, y, opts ?? null),
  layoutLineSpacingToFill: (tag: number, max = 0): Promise<number> => M.layoutLineSpacingToFill(tag, max),
  layoutWastedFraction: (tag: number): Promise<number> => M.layoutWastedFraction(tag),
  layoutPrintedHeight: (tag: number): Promise<number> => M.layoutPrintedHeight(tag),
  grid: (tag: number): Promise<{ nLines: number; lineSpacing: number }> => M.grid(tag),
  wordBoundsView: (tag: number, i: number): Promise<{ x0: number; y0: number; x1: number; y1: number } | null> => M.wordBoundsView(tag, i),
  currentLayout: (tag: number): Promise<Layout | null> => M.currentLayout(tag),
  relayout: (tag: number): Promise<void> => M.relayout(tag),
  resetView: (tag: number): Promise<void> => M.resetView(tag),
  /** Read the view's page again after a load that failed (`onError`); true when the view has its
   * page. With the page in, it does nothing. */
  retryLoad: (tag: number): Promise<boolean> => M.retryLoad(tag),
  stats: (tag: number): Promise<Stats | null> => M.stats(tag),
  select: (tag: number, anchor: number, focus: number = anchor): Promise<SelectionInfo> => M.select(tag, anchor, focus),
  clearSelection: (tag: number): Promise<void> => M.clearSelection(tag),
  selection: (tag: number): Promise<SelectionInfo> => M.selection(tag),
  selectionText: (tag: number, opts: TextForm & { citation?: boolean } = {}): Promise<string> => M.selectionText(tag, opts),
  unmaskNext: (tag: number, n = 1): Promise<number> => M.unmaskNext(tag, n),
  maskBack: (tag: number, n = 1): Promise<number> => M.maskBack(tag, n),
  unmaskWord: (tag: number, i: number): Promise<boolean> => M.unmaskWord(tag, i),
  maskWord: (tag: number, i: number): Promise<boolean> => M.maskWord(tag, i),
  unmaskAll: (tag: number): Promise<void> => M.unmaskAll(tag),
  maskAll: (tag: number): Promise<void> => M.maskAll(tag),
  maskHidden: (tag: number): Promise<number[]> => M.maskHidden(tag),
  maskWords: (tag: number): Promise<number[]> => M.maskWords(tag),
  revealStepCount: (tag: number): Promise<number> => M.revealStepCount(tag),
  revealPosition: (tag: number): Promise<number | null> => M.revealPosition(tag),
  revealStepOf: (tag: number, i: number): Promise<number> => M.revealStepOf(tag, i),
  cropBounds: async (tag: number, target: Target, opts?: CropOptions): Promise<CropBox | null> => { checkTarget(target); return M.cropBounds(tag, target, opts ?? null); },
  cropSvg: async (tag: number, target: Target, opts?: CropOptions): Promise<string | null> => { checkTarget(target); return M.cropSvg(tag, target, opts ? { ...opts, background: css(opts.background) } : null); },
  /** Put a set's ornaments on the page and labels around its text; the readout, or null when the engine refused the spec. Replaces any previous dress. */
  dress: (tag: number, set: QvpOrnaments | number, spec: DressSpec = {}): Promise<DressInfo | null> => M.dress(tag, ornamentsId(set), dressSpec(spec)),
  /** Take the ornaments and the labels off: the printed rings and bands come back. */
  undress: (tag: number): Promise<void> => M.undress(tag),
  /** The readout, or null when the page is not dressed. */
  dressInfo: (tag: number): Promise<DressInfo | null> => M.dressInfo(tag),
  /** Counts up when what the ornament layer shows changes: a new dress, a layout that differs from the one before it, a new page ink. 0 when undressed. */
  dressRevision: (tag: number): Promise<number> => M.dressRevision(tag),
  /** The labels around the text, from the top down. Empty when the page shows none. */
  dressLabels: (tag: number): Promise<PageLabel[]> => M.dressLabels(tag),

  // letters: the optional letter layer (NNN.qvl)
  /** Attach the page's letter layer from a URI (the same schemes as `pageUri`). True when the engine took it; false
   * when it refused it, and then nothing changed. The pieces cut from joined outlines become paths after the page's own. */
  attachLetters: (tag: number, uri: string): Promise<boolean> => M.attachLetters(tag, uri),
  /** True when the page in view has a letter layer: the `lettersUri` prop or `attachLetters` attached one the engine took. */
  hasLetters: (tag: number): Promise<boolean> => M.hasLetters(tag),
  /** Every letter of a word, in the word's order, with its members and marks. Empty with no layer. */
  letters: (tag: number, word: number): Promise<Letter[]> => M.letters(tag, word),
  /** The letter role of a path, or null for a cut path, a path with no letter role, or no layer. */
  pathLetter: (tag: number, path: number): Promise<PathLetter | null> => M.pathLetter(tag, path),
  /** The letter of a word that draws the character at code-point offset `at`, or holds a mark there; null when none does. */
  letterAtOffset: (tag: number, word: number, at: number): Promise<number | null> => M.letterAtOffset(tag, word, at),
  /** The letters the query finds, in word order and then letter order. */
  findLetters: async (tag: number, query: LetterQuery): Promise<{ word: number; letter: number }[]> => { checkLetters(query); return M.findLetters(tag, query); },
  /** The letter or mark under a point in page units; null with no layer, or when the point finds no word. A
   * `maxDistance` left out is `DEFAULTS.TAP_DISTANCE`, as in `hitTest`; 0 has no bound. */
  hitTestLetter: (tag: number, x: number, y: number, opts?: HitOptions): Promise<LetterHit | null> => M.hitTestLetter(tag, x, y, opts ?? null),
  /** The same for a point in view dp (points on iOS), as `hitTestView` takes it. */
  hitTestLetterView: (tag: number, x: number, y: number, opts?: HitOptions): Promise<LetterHit | null> => M.hitTestLetterView(tag, x, y, opts ?? null),
  /** The class of a tajweed scheme that colours character `at` of the `text` of word `word`, as an index of `classes`, or null.
   * With `hitTestLetterView`: the class of the letter under a finger (`hit.word`, `hit.at`). */
  tajweedClassAt: (tag: number, tajweed: QvpTajweed | number, word: number, at: number): Promise<number | null> => M.tajweedClassAt(tag, tajweedId(tajweed), word, at),

  // engine-wide
  strip: (s: string): Promise<string> => M.arabic('strip', s),
  fold: (s: string): Promise<string> => M.arabic('fold', s),
  normalize: (s: string): Promise<string> => M.arabic('normalize', s),
  looseKey: (s: string): Promise<string> => M.arabic('loose', s),
  arabic: (op: 'strip' | 'fold' | 'normalize' | 'loose', s: string): Promise<string> => M.arabic(op, s),
  markCategory: (m: number): Promise<number> => M.markCategory(m),
  engineName: (): Promise<string> => M.engineName(),
  /** How many ids a name table has, and a name's id in it (255 when absent); the tables come from the engine at start. */
  nameCount: (table: NameTable): number => (NAMES[table] ?? []).length,
  nameId: (table: NameTable, name: string): number => idOf(name, NAMES[table] ?? []),
  markName: (m: number): string => MARKS[m] ?? 'unknown',
  kindName: (k: number): string => KIND_NAMES[k] ?? 'other',
  categoryName: (c: number): string => CATEGORY_NAMES[c] ?? '',
  familyName: (f: number): string => FAMILY_NAMES[f] ?? '',
  /** The engine version, e.g. '0.2.0', and the page format version it reads. */
  version: (M.getConstants?.().version ?? '') as string,
  formatVersion: (M.getConstants?.().formatVersion ?? 0) as number,

  // atlas
  loadAtlas: (uri: string): Promise<number> => M.loadAtlas(uri),
  freeAtlas: (id: number): Promise<void> => M.freeAtlas(id),
  atlasPageOf: (id: number, s: number, a: number): Promise<number | null> => M.atlasPageOf(id, s, a),
  atlasPageRange: (id: number, page: number): Promise<{ first: { surah: number; ayah: number }; last: { surah: number; ayah: number } } | null> => M.atlasPageRange(id, page),
  atlasPageCount: (id: number): Promise<number> => M.atlasPageCount(id),
  atlasSurah: (id: number, n: number): Promise<AtlasSurah | null> => M.atlasSurah(id, n),
  atlasSurahs: (id: number): Promise<AtlasSurah[]> => M.atlasSurahs(id),
  atlasPageOfSurah: (id: number, n: number): Promise<number | null> => M.atlasPageOfSurah(id, n),
  atlasDivision: async (id: number, division: DivisionKind, n: number): Promise<AtlasRubuAlHizb | null> => { oneOf('division', division, DIVISIONS); return M.atlasDivision(id, division, n); },
  atlasDivisionOf: async (id: number, division: DivisionKind, s: number, a: number): Promise<number | null> => { oneOf('division', division, DIVISIONS); return M.atlasDivisionOf(id, division, s, a); },
  atlasJuzOf: (id: number, s: number, a: number): Promise<number | null> => M.atlasJuzOf(id, s, a),
  atlasPagesOfJuz: (id: number, n: number): Promise<[number, number] | null> => M.atlasPagesOfJuz(id, n),
  atlasSearchSurahs: (id: number, text: string): Promise<AtlasSurah[]> => M.atlasSearchSurahs(id, text),

  // ornament sets (ornaments.qvo)
  loadOrnaments: (uri: string): Promise<number> => M.loadOrnaments(uri),
  freeOrnaments: (id: number): Promise<void> => M.freeOrnaments(id),
  /** Add the ornaments of another file to set `id`. */
  addOrnaments: (id: number, uri: string): Promise<null> => M.addOrnaments(id, uri),
  ornamentCount: (id: number): Promise<number> => M.ornamentCount(id),
  ornamentInfo: (id: number, index: number): Promise<Ornament | null> => M.ornamentInfo(id, index),
  ornamentPart: (id: number, index: number, part: number): Promise<OrnamentPart | null> => M.ornamentPart(id, index, part),
  ornamentList: (id: number): Promise<Ornament[]> => M.ornamentList(id),
  /** The styles of the set: the ornaments drawn to go together. */
  ornamentStyles: (id: number): Promise<any[]> => M.ornamentStyles(id),
  /** The index of the ornament of `kind` in `style`, or -1. */
  ornamentFind: async (id: number, kind: OrnamentKind, style: string): Promise<number> => { oneOf('ornament kind', kind, ORNAMENT_KIND); return M.ornamentFind(id, kind, style); },

  // tajweed schemes (draws/<scheme>.qtd of @quran.ws/tajweed-schemes)
  /** Load a scheme (.qtd) from `uri`; resolves to its handle. `QvpTajweed.load` wraps it. */
  loadTajweed: (uri: string): Promise<number> => M.loadTajweed(uri),
  /** Free the scheme behind handle `id`. */
  freeTajweed: (id: number): Promise<void> => M.freeTajweed(id),
  /** The scheme's header as the JSON the engine gives; `QvpTajweed.load` parses it. */
  tajweedHeader: (id: number): Promise<string> => M.tajweedHeader(id),
  /** How many colour classes the scheme has. */
  tajweedClassCount: (id: number): Promise<number> => M.tajweedClassCount(id),
  /** The colour classes and the legend of the scheme. */
  tajweedInfo: (id: number): Promise<{ classes: TajweedClass[]; legend: TajweedLegendEntry[] }> => M.tajweedInfo(id),
  /** The colour of class `index`, 0xRRGGBBAA; 0 when the scheme has no such class. */
  tajweedClassColor: (id: number, index: number): Promise<number> => M.tajweedClassColor(id, index),
};

/** Cross-page lookup (atlas.qva). `const atlas = await QvpAtlas.load('asset://pages/atlas.qva')`. */
export class QvpAtlas {
  private constructor(public readonly id: number) {}
  private freed = false;
  /** The native id. Throws once the atlas is freed, so every call after `free()` rejects. */
  private get h(): number { if (this.freed) throw new Error('QvpAtlas was freed'); return this.id; }
  /** Load the atlas from a URI (the same schemes as `pageUri`). */
  static async load(uri: string): Promise<QvpAtlas> { return new QvpAtlas(await Qvp.loadAtlas(uri)); }
  /** Free the native atlas. A second call does nothing. */
  async free(): Promise<void> { if (this.freed) return; this.freed = true; await Qvp.freeAtlas(this.id); }
  /** Get the page an ayah is on, or null. */
  async pageOf(s: number, a: number) { return Qvp.atlasPageOf(this.h, s, a); }
  /** Get the first and last ayah of a page, or null. */
  async pageRange(page: number) { return Qvp.atlasPageRange(this.h, page); }
  /** Get how many pages the atlas covers. */
  async pageCount() { return Qvp.atlasPageCount(this.h); }
  /** Get a surah by number, or null. */
  async surah(n: number) { return Qvp.atlasSurah(this.h, n); }
  /** Get every surah, in order. */
  async surahs() { return Qvp.atlasSurahs(this.h); }
  /** Get the page a surah starts on, or null. */
  async pageOfSurah(n: number) { return Qvp.atlasPageOfSurah(this.h, n); }
  /** Get where a division starts, or null. */
  async division(division: DivisionKind, n: number) { return Qvp.atlasDivision(this.h, division, n); }
  /** Get where a juz starts, or null. */
  async juz(n: number) { return Qvp.atlasDivision(this.h, 'juz', n); }
  /** Get where a hizb starts, or null. */
  async hizb(n: number) { return Qvp.atlasDivision(this.h, 'hizb', n); }
  /** Get where a rubu_al_hizb starts, or null. */
  async rubuAlHizb(n: number) { return Qvp.atlasDivision(this.h, 'rubuAlHizb', n); }
  /** Get the number of the division that holds an ayah, or null. */
  async divisionOf(division: DivisionKind, s: number, a: number) { return Qvp.atlasDivisionOf(this.h, division, s, a); }
  /** Get the number of the juz that holds an ayah, or null. */
  async juzOf(s: number, a: number) { return Qvp.atlasJuzOf(this.h, s, a); }
  /** Get the first and last page of a juz, or null. */
  async pagesOfJuz(n: number) { return Qvp.atlasPagesOfJuz(this.h, n); }
  /** Search the surah names in Arabic, Latin or English, or by number. */
  async searchSurahs(text: string) { return Qvp.atlasSearchSurahs(this.h, text); }
}

/**
 * An ornament set (ornaments.qvo): the medallions, bands, borders and margin frames of other mushafs and fonts, and the
 * letterings of the labels.
 * None of these outlines is part of a page, and each one carries its own licence.
 * `const set = await QvpOrnaments.load('asset://pages/ornaments.qvo')`.
 */
export class QvpOrnaments {
  /** How many ornaments the set holds. */
  count: number;
  private constructor(public readonly id: number, public list: Ornament[], private allStyles: OrnamentStyle[]) { this.count = list.length; }
  /** Add the ornaments of another file, at any time: the small files of a mushaf, one kind each, or a style's
   * `opening-<style>.qvo`, the decorated frame of its pages 1 and 2. `uri` takes the same schemes as `load`: a file
   * of the app or of its storage, not `https:`. An ornament the set has already is left as it is, and no index
   * changes. A page that wears the set keeps its look until it is dressed again. The native module runs the call on
   * the UI thread, so no drawing sees a set half added. Rejects when the file is refused; the set stays as it was. */
  async add(uri: string): Promise<void> {
    if (this.freed) throw new Error('QvpOrnaments was freed');
    await Qvp.addOrnaments(this.id, uri);
    [this.list, this.allStyles] = await Promise.all([Qvp.ornamentList(this.id), Qvp.ornamentStyles(this.id)]);
    this.count = this.list.length;
  }
  private freed = false;
  /** Load a set from a URI (the same schemes as `pageUri`; `base64:…` for bytes in hand). */
  static async load(uri: string): Promise<QvpOrnaments> {
    const id = await Qvp.loadOrnaments(uri);
    const [list, styles] = await Promise.all([Qvp.ornamentList(id), Qvp.ornamentStyles(id)]);
    // the engine answers each ornament of a style by its index
    const of = (i: number | null | undefined) => (i == null ? null : list[i] ?? null);
    return new QvpOrnaments(id, list, styles.map((s: any) => ({ ...s, ayahMark: of(s.ayahMark), surahHeader: of(s.surahHeader), pageFrame: of(s.pageFrame), marginFrame: of(s.marginFrame) })));
  }
  /** Free the native set. A second call does nothing. `list`, `ofKind` and `styles` stay readable. */
  async free(): Promise<void> { if (this.freed) return; this.freed = true; await Qvp.freeOrnaments(this.id); }
  /** The ornament of `kind` in `style`, or null; the engine looks it up. Rejects once the set is freed. */
  async find(kind: OrnamentKind, style: string): Promise<Ornament | null> {
    if (this.freed) throw new Error('QvpOrnaments was freed');
    const i = await Qvp.ornamentFind(this.id, kind, style);
    return i < 0 ? null : this.list[i] ?? null;
  }
  /** The ornaments of one kind. */
  ofKind(kind: OrnamentKind): Ornament[] { return this.list.filter(o => o && o.kind === kind); }
  /** Every style in the set with the ornament it has of each kind or null, in the set's order. A lettering is not part of a style: `ofKind('lettering')` lists them. */
  styles(): OrnamentStyle[] { return this.allStyles.map(s => ({ ...s })); }
}
const ornamentsId = (set: QvpOrnaments | number) => (typeof set === 'number' ? set : set.id);

/**
 * A tajweed colour scheme: the classes of one printed tajweed mushaf, with their labels and colours. It holds no
 * Quranic text, and one scheme serves every page. Optional: load one only to colour tajweed.
 * `const tajweed = await QvpTajweed.load('asset://pages/dar-al-maarifa.qtd')`, then a `styles` rule `{ id, tajweed }`.
 */
export class QvpTajweed {
  private constructor(public readonly id: number, public readonly headerJson: string, public readonly header: TajweedHeader,
                      public readonly classCount: number, public readonly classes: TajweedClass[],
                      /** The printed legend: one entry a colour, with the classes it stands for. */
                      public readonly legend: TajweedLegendEntry[]) {}
  private freed = false;
  /** Load a scheme from a URI (the same schemes as `pageUri`; `base64:…` for bytes in hand). */
  static async load(uri: string): Promise<QvpTajweed> {
    const id = await Qvp.loadTajweed(uri);
    try {
      const [json, info] = await Promise.all([Qvp.tajweedHeader(id), Qvp.tajweedInfo(id)]);
      const header = JSON.parse(json) as TajweedHeader;
      return new QvpTajweed(id, json, header, info.classes.length, info.classes, info.legend);
    } catch (e) {
      // nobody holds the id yet, so nobody else could free it
      await Qvp.freeTajweed(id).catch(() => {});
      throw e;
    }
  }
  /** The scheme's id, such as 'dar-al-maarifa'. */
  get scheme(): string { return this.header.scheme; }
  /** The colour of class `index` as the engine reads it, 0xRRGGBBAA; 0 when the scheme has no such class. Rejects once freed. */
  async classColor(index: number): Promise<number> {
    if (this.freed) throw new Error('QvpTajweed was freed');
    return Qvp.tajweedClassColor(this.id, index);
  }
  /** Free the native scheme. A second call does nothing. A page keeps the colours it has; `header` and `classes` stay readable. */
  async free(): Promise<void> { if (this.freed) return; this.freed = true; await Qvp.freeTajweed(this.id); }
}
const tajweedId = (t: QvpTajweed | number) => (typeof t === 'number' ? t : t.id);
/** A spec as the native side reads it: ornaments as indices or style names, colours as '#rrggbbaa'. */
function dressSpec(spec: DressSpec): object {
  const ref = (v: OrnamentRef | undefined) => (v == null ? null : typeof v === 'object' ? v.index : v);
  return {
    // A kind key that is left out takes the style; a kind key set to null is none. A style name
    // stays a name: the native side asks the engine for the ornament of that kind.
    ayahMark: ref(spec.ayahMark === undefined ? spec.style : spec.ayahMark),
    surahHeader: ref(spec.surahHeader === undefined ? spec.style : spec.surahHeader),
    pageFrame: ref(spec.pageFrame === undefined ? spec.style : spec.pageFrame),
    marginFrame: ref(spec.marginFrame === undefined ? spec.style : spec.marginFrame),
    // a lettering is not part of a style: left out, the engine takes the one printed with the border
    lettering: ref(spec.lettering),
    labels: spec.labels === true ? [...DRESS_LABEL] : Array.isArray(spec.labels) ? spec.labels.map(l => (oneOf('dress label', l, DRESS_LABEL), l)) : [],
    gap: spec.gap, gapY: spec.gapY, bandGap: spec.bandGap, ayahMarkScale: spec.ayahMarkScale, pageFrameScale: spec.pageFrameScale, labelScale: spec.labelScale,
    lineArt: spec.lineArt === true ? ORNAMENT_KIND.filter(k => k !== 'lettering') : Array.isArray(spec.lineArt) ? spec.lineArt.map(k => (oneOf('ornament kind', k, ORNAMENT_KIND), k)) : [],
    dark: spec.dark === true, atBinding: spec.atBinding === true,
    // a repaint with no colour is left out
    colors: (spec.colors ?? []).flatMap(([o, part, colour]) => {
      const c = css(colour);
      return c === undefined ? [] : [[typeof o === 'object' ? o.index : o, part, c]];
    }),
  };
}

type Tail<F> = F extends (tag: number, ...rest: infer R) => infer Ret ? (...rest: R) => Ret : never;
const pageMethods = ['info', 'words', 'word', 'ayahs', 'lines', 'decorations', 'findWord', 'targetWords', 'wordText', 'wordTextStandard', 'wordSigns', 'pathSign', 'surahs', 'divisions', 'surahHeaders', 'surahHeadersView', 'ayahMarks', 'ayahMarksView', 'rosettes', 'sajdahs', 'ayahKeys', 'ayahWordCount', 'reciteMap', 'wordLabel', 'ayahLabel', 'pageLabel', 'decorationPlacement', 'text', 'search', 'citation', 'hitTestExact', 'hitTest', 'hitTestExactView', 'hitTestView', 'layoutLineSpacingToFill', 'layoutWastedFraction', 'layoutPrintedHeight', 'grid', 'wordBoundsView', 'currentLayout', 'relayout', 'resetView', 'retryLoad', 'stats', 'select', 'clearSelection', 'selection', 'selectionText', 'unmaskNext', 'maskBack', 'unmaskWord', 'maskWord', 'unmaskAll', 'maskAll', 'maskHidden', 'maskWords', 'revealStepCount', 'revealPosition', 'revealStepOf', 'cropBounds', 'cropSvg', 'dress', 'undress', 'dressInfo', 'dressRevision', 'dressLabels', 'attachLetters', 'hasLetters', 'letters', 'pathLetter', 'letterAtOffset', 'findLetters', 'hitTestLetter', 'hitTestLetterView', 'tajweedClassAt'] as const;
type PageMethod = (typeof pageMethods)[number];
/** The page-bound part of `Qvp`, with the tag already bound. */
export type PageApi = { [K in PageMethod]: Tail<(typeof Qvp)[K]> };
function bindPage(tag: () => number): PageApi {
  const out: any = {};
  for (const k of pageMethods) out[k] = (...args: any[]) => (Qvp[k] as any)(tag(), ...args);
  return out;
}

/**
 * `const qvp = useQvp(); <QvpPageView ref={qvp.ref} … />; await qvp.search('الله')`
 * The page-bound API without passing a tag around.
 */
export function useQvp(): PageApi & { ref: React.RefObject<QvpPageViewHandle | null>; tag: () => number } {
  const ref = useRef<QvpPageViewHandle | null>(null);
  return useMemo(() => {
    const tag = () => ref.current?.tag() ?? -1;
    return { ref, tag, ...bindPage(tag) };
  }, []);
}

export default QvpPageView;
