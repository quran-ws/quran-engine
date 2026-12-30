# Pan, zoom and view callbacks

## The reader's pan and zoom

```js
let view = {scale: 1, offsetX: 0, offsetY: 0};
view = engine.viewZoomAbout(view, focalX, focalY, factor);   // a pinch, clamped
view = engine.viewPan(view, dx, dy);                          // a drag
view = engine.viewClamp(view, L.contentW, L.contentH, viewportW, viewportH);
view = page.viewAnchor(view, word, nx, ny, toX, toY, viewportW, viewportH);
const {x, y} = page.viewToLayout(view, touchX, touchY);       // a touch → the laid-out page
engine.viewSwipe(dx, dy, vx, vy)                              // +1, -1 or 0
engine.swipePages(dx, dy, vx, vy)                             // pages turned, in reading order
```

A layout places the page's ink; the reader pans and zooms on top of it. That arithmetic is the
engine's, so the platforms cannot drift apart: a host reads the gesture from its own recognizer
and asks for the view it produces. `viewZoomAbout` keeps the point under two fingers under
them, `viewClamp` centres an axis the content does not fill and covers the viewport on one it
overflows.

Every page view follows one rule for a pinch. On each frame the engine zooms about the focal
point the gesture began on, by the factor of the whole gesture. The host then pans the answer
by the drift of the focal point since the gesture began (`viewPan`), so two fingers also drag
the page, and holds the result with `viewClamp`. The view that the engine zooms is different for each control:

- Under `magnify`, `viewZoomAbout` or `zoomPinch` takes the view the gesture began on, because
  the factor already covers the whole gesture.
- Under `stepped` and `continuous`, `zoomPinch` takes the control the gesture began on and the
  view that its previous frame returned, before the drift. A step committed earlier in the
  gesture moved the page, and the engine finds the word under the fingers on the current layout.

`conformance/scenarios/zoom.json` holds the engine's answers for a drifting pinch under each
of the two kinds of control, and every wrapper's test suite replays them.

`viewAnchor` is the one reflow needs. A relayout moves a word to another row, so a host cannot
hold the page still by remembering pixels: it remembers the word under the fingers and the
point inside it (`nx`, `ny` from 0 to 1) and asks for the view that brings that point back to a
place on the screen. A word that moved rows cannot hold both axes on a page of fixed width —
its new row decides its x — so the vertical place is the one this keeps.

`viewSwipe` says which way the finger went: +1 right, −1 left, 0 when the drag is not a swipe.
`swipePages` (`qvp_swipe_pages`) says how many pages that turns, in reading order. The pages run
right to left, so a flick to the right is the page after this one, +1, and a flick to the left
the page before it, −1. Add the result to the page in hand. The engine holds this sign so no
host turns the book backwards.

## The reader's zoom control

```js
let zoom = {};                                           // stepped, on the printed page
const c = page.zoomPinch(spec, zoom, view, factor, x, y); // one frame of a pinch
zoom = c.zoom; view = c.view;                             // c.relaid: the page moved under it
spec = page.zoomSpec(spec, zoom);                         // the spec to lay out and hit-test with
page.zoomToStep(spec, zoom, 2, view);                     // a size button, a double tap, a reset
page.zoomMode(spec, zoom, 'continuous');                  // another policy, same size
zoom = next.zoomCarried(spec, zoom);                      // the same control on the page turned to
next.zoomAtStep(spec, step)                               // the reflow zoom a step means; 0 is the printed page
page.zoomIsZoomed(zoom, view, L.fitScale)                 // true once the reader has zoomed in
page.sidewaysDrag(zoom, view, L.fitScale)                 // 'pan' or 'turnPage'
```

A pinch means two different things on a muṣḥaf page. It can scale the printed page, the way it
scales a photograph, and leave the reader panning across lines that no longer fit. Or it can
ask for bigger ink at the same page width, which is reflow: fewer words to a row, the rest
moved down. Which of those it means, where it lands, when it commits and what holds the
reader's place across the relayout is one policy, and it is the engine's — a host reads the
gesture from its own recognizer and asks what it produced.

`factor` is the distance between the fingers against their distance when they went down: the
whole gesture every time, not the change since the last frame. There is no call when the
fingers lift.

**Three modes.** `stepped` is what a reader gets unless a host says otherwise: the pinch lands
on one of the page's own steps (`zoomSteps`) and the page breaks its rows again at that size,
so a reader never ends up at a zoom that breaks the page badly. `continuous` reflows to
whatever the fingers ask for, between the printed page and `reflowMaxZoom`, quantized to 0.01
so a pinch never asks for a layout that moves no word. `magnify` scales the laid-out page and
never changes a row. A zeroed control is `stepped` on the printed page, so a host that sets
nothing gets the reader's behaviour.

**Where a step commits.** Two neighbouring steps meet at their geometric mean, because a zoom
is a ratio and not a distance, and the commit is held off by 3% either way so a finger resting
on the boundary does not flicker between two layouts. The steps are at least 1.08 apart
(`zoomLevels`), and `1.03² < 1.08`, which is what keeps the two thresholds of one step clear of
each other. The commit happens mid-gesture, one step per crossing: the reflow is the loud
event, and a pinch that does nothing until release reads as broken.

**Holding the reader's place.** On every commit the engine hit-tests the point between the
fingers against the layout in hand, lays the page out at the new size, and anchors that point
back under them with `viewAnchor`. The word is found again on each commit rather than
remembered from the start of the gesture: `viewAnchor` can only promise the vertical place, so
a remembered word slides sideways out from under the fingers while the word found now is the
one they are on. The host never sees the word.

The control owns one field of the spec and leaves the reader's spacing knobs alone, so
`zoomSpec` is what a host lays out, draws and hit-tests with. `zoomPinch` and `zoomToStep` lay
the page out themselves when they commit, and the wrapper reads that layout back — a host does
not lay out again after `relaid`.

**Across a page turn.** `zoomCarried(spec, zoom)` (`qvp_zoom_carried`) is the same control on
the page the reader turned to. A step carries as a step, because every page has its own steps.
Rounding a size onto them would lose a step whenever the new page's step sits a little higher,
and a reader turning pages would walk back to the printed size. A `continuous` zoom carries as a
size, held between 1 and the new page's `reflowMaxZoom`. A `magnify` control carries unchanged.

`zoomAtStep(spec, step)` (`qvp_zoom_at_step`) is the reflow zoom one step of this page's control
means. Step 0 is the printed page.

**What a drag means.** `zoomIsZoomed(zoom, view, fitScale)` (`qvp_zoom_is_zoomed`) is true once
the reader has zoomed in by either road. One road is the view, scaled more than 2% past the
scale the page is fitted at. The other is reflow, the page laid out more than 2% above the
printed size. `fitScale` is `L.fitScale`. 0 means the view is in fitted units already, so a
`scale` of 1 is the fitted page.

`sidewaysDrag(zoom, view, fitScale)` (`qvp_sideways_drag`) turns that into a decision. A
reflowed page is the screen's own width and an unzoomed page is fitted to it, so neither has
sideways travel and the drag means `'turnPage'`. Only a magnified page answers `'pan'`. A host
reads this and does not decide for itself, so every platform answers the same gesture the
same way.

## Page view callbacks

The page views (Android, Flutter, UIKit and SwiftUI, and React Native through them) call these
at the same moments. Each view keeps its platform's gestures and timings.

| callback | when it is called |
|---|---|
| `onWordTap`, `onDecorationTap` | A single tap lands on a word or a decoration. A tap on a word is a word tap. |
| `onEmptyTap` | A single tap lands on neither. |
| `onSelectionChanged` | The selected words change: when a long press starts a selection, at each word the finger reaches, and on clearing, with an empty list. The same words again call nothing. |
| `onZoomChanged` | The reader's zoom control changes: its mode, step or size, by a pinch or by a call. A pinch calls it as it commits each step. Setting the mode calls it. A zoom carried to another page is not a change and calls nothing. |
| `onSwipe` | A released drag turns the page, by the engine's swipe rule, on a page that is not magnified. The value is the number of pages to move. |
| `onDoubleTap` | UIKit and SwiftUI: a double tap, with what it hit. The other views reset the view on a double tap and call nothing. |
| `onLongPress`, `onLongPressAt` | UIKit and SwiftUI: a long press while selection is off. |

## Where geometry is answered

Every call named `…View` answers in viewport pixels through the current layout:
`wordBoundsView`, `wordBandsView`, `hitAreasView`, `ayahMarksView`, `highlightBoxesView`,
`maskBoxesView`, `hitTestView`, `hitTestExactView`, and `L.slots`. A host drawing its own
overlay uses these and never places ink itself.

The calls without `View` answer in page units, as the print has them: `wordBands`, `hitAreas`,
`lineBands`, `ayahMarks`, `hitTest`, `hitTestExact`, `cropBounds` and `cropSvg`. They describe
the printed page, which is what a crop exports and what a reflowed page no longer looks like.
`hitAreasView` is not `hitAreas` transformed: a row's words have other neighbours than a
printed line's, so the partition is computed again.
