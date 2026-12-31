# Styles, highlights and selection

## Styles

```js
const h = page.style(Sel.wordMark(w, 1), '#1a73e8', {transitionMs: 200});     // the 2nd diacritic only
page.styleTarget('2:255', '#0a7d32', {layer: LAYER.HIGHLIGHT});
page.hide(Sel.kind('mark'));                                          // reading view without tashkil
page.theme({ink: '#e8e4dc', diacritics: '#7fb0e8', dots: '#ff8a80', ayahMark: '#b8860b', transitionMs: 300});
page.recolorStyle(h, '#ff0000', 100); page.removeStyle(h); page.setDefaultColor('#231f20');
```

Rules live in **layers** (`LAYER.BASE 0`, `THEME 10`, `HIGHLIGHT 50`, `SELECTION 60`,
`TOP 100`, or any integer). Resolution per path: highest layer wins, then the most
specific selector, then the newest rule. Every rule carries a `transitionMs` transition; colours
fade on the engine clock. Precedence around rules: masked words are hidden above
everything; the greyed-page reveal sits below rules and above the default ink.

## Transitions

A change of paint runs at the longer of the old and the new duration. This is deliberate: a rule
with a transition fades back when you remove it, and a reveal fades back too. So a new rule with
no `transitionMs`, added over a rule that has one, fades in over the old rule's duration. It does
this even when the old fade is over.

To change at once, first give the old rule no duration, call `tick`, then add the new rule:

```js
page.recolorStyle(oldRule, oldColour, 0);   // the same colour, no duration
page.tick(now);                             // apply it before the next change
page.style(Sel.letter(w, 0), '#00ff00', {layer: LAYER.TOP});
page.tick(now);
```

The tick between the two changes is needed. A tick past the end of the old fade is not enough.
`cropSvg`, `colors()` and the other reads apply a pending change at the time of the last tick, so
call `tick` with the time now before you read.

## Clock and display list

```js
function frame(now) {
  const moving = page.tick(now);          // advance fades and band slides
  renderer.draw(page, view, dpr);         // bands → base ink → styled ink → mask boxes
  if (moving) requestAnimationFrame(frame);
}
```

`Renderer.draw()` calls `page.buildPaths()` for you, and `buildPaths()` memoises, so a
consumer using the supplied renderer never calls it directly. Call it yourself only when
you write your own renderer on top of `colors()`/`styledPaths()`: it turns the page's op/point
arrays into the path objects those lists index, and drawing without it has nothing to
fill.

`buildPaths()` constructs `Path2D`, and so does `drawBoxes()` — `Path2D` is a DOM
interface, so **everything from `buildPaths()` down is browser-only**. In Node or in a
worker without a DOM the call fails at its first path:

```console
$ node -e 'new Path2D()'
ReferenceError: Path2D is not defined
```

Everything above drawing is pure wasm and runs anywhere: loading, `words`/`ayahs`/`lines`,
hit-testing, `layout()`, styles, `colors()` and `styledPaths()` themselves. So a server-side or
worker consumer can use the engine for everything except the final fill, and should stop
at the display list. The native bindings build paths against their own platform types
(`CGPath`, `android.graphics.Path`, `ui.Path`) and have no such restriction.

`colors()` is the full display list (a colour per path); `styledPaths()` lists only the
paths that differ from the default ink, which is what the cached-base-layer renderer
repaints. `highlightBoxesView()` and `maskBoxesView()` are viewport-px rectangles.

A renderer draws what `layoutDrawList` holds, and nothing else. With a letter layer the list
can change while the layout and the band stay the same, so key a kept list on
`layoutDrawRevision()` too. [Letters](letters.md) gives the order of calls in a frame.

## Highlights

```js
const h = page.highlight('2:255', {mode: 'both', ink: '#0a7d32', band: '#0a7d3224',
                                   height: 'lineSpacing', padX: 1.2, radius: 1.5, seam: 0.25, transitionMs: 250});
page.moveHighlight(h, '2:256');      // the band slides to the new words, ink cross-fades
page.restyleHighlight(h, {...});   // recolour in place
page.removeHighlight(h);               // fades out, then disappears
```

`mode` is `ink`, `band` or `both`. A band is **one path per highlight** covering every
printed line the words occupy. Height is the line spacing or the words' ink. A line-spacing
band fills its line's laid-out slot, so the bands of neighbouring lines meet at any line
spacing, and a `seam` overlap hides the hairline between them. A six-line ayah fills as one
shape. Use one handle
and `moveHighlight` for word-by-word following.

## Selection

`select(anchor, focus)` snaps to whole words; `selection()`, `selectionText({standard, signs, citation})`.
`selectionBand(style)` gives the page a band that follows the selection: the engine draws it
when words are selected, moves it with them and removes it when the selection is cleared, by
whatever call. `selectionBand(null)` turns it off. Use `LAYER.SELECTION` for its layer; see
`web/example/app.js` for drag-to-select. The views of Android, iOS and Flutter set their own
band, with their `selectionBand` colour, when the reader first selects on a page.
