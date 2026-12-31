# Memorisation and recitation

## Memorisation

```js
page.mask('2:255', 'hide' | 'block' | 'blur'); page.unmaskNext(1); page.maskBack(1);
page.unmaskWord(i); page.unmaskAll(); page.maskAll(); page.removeMask(); page.maskHidden()
const steps = page.revealStart({lit: 2, byAyah: false, grey: '#c9c4b8', ink: '#231f20', ayahMarks: true, transitionMs: 150});
page.revealGoto(at); page.revealStop();
```

`hide` keeps the page's shape (ink alpha 0). `block`/`blur` keep the ink and hand the
host `maskBoxesView()` to draw over. The boxes of one printed line have the same top and
bottom, those of the tallest ink of the line's words, so a box does not show how tall its
word is. `qvp_mask_transition(transition_ms)` (`page.maskTransition(transitionMs)`; in React Native the `transitionMs` of the
`mask` prop) fades
`hide` words in and out on the engine clock instead of switching at once — the ink keeps
its colour and only its alpha moves; `removeMask()` resets it like the other mask options.
The greyed-page reveal lights a window of `lit` steps
ending at `at`; a medallion lights with the ayah it closes.

## Recitation

`reciteMap(s, a, nSegments)` returns the words to pair with `nSegments` timings, or
`null` when the counts disagree — then follow the ayah whole rather than drift.
Drive the highlight with `moveHighlight(h, T.word(i))`.
