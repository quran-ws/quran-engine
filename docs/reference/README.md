# API reference

The C ABI in [`qvp.h`](../../crates/qvp-ffi/include/qvp.h) is the source of truth. Every wrapper has the
same names in the casing of its platform. The examples are JavaScript.

| page | what it covers |
|---|---|
| [Conventions](conventions.md) | colours, units, errors, targets and selectors |
| [Pages, words and metadata](pages.md) | Loading, Words, ayahs, lines, decorations, Metadata (no database needed) |
| [Text, search and names](search.md) | Text and search, Names |
| [Hit testing](hit-testing.md) | Hit testing |
| [Layout](layout.md) | Layout |
| [Reflow](reflow.md) | Reflow |
| [Pan, zoom and view callbacks](zoom.md) | The reader's pan and zoom, The reader's zoom control, Page view callbacks, Where geometry is answered |
| [Styles, highlights and selection](styles.md) | Styles, Clock and display list, Highlights, Selection |
| [Memorisation and recitation](memorisation.md) | Memorisation, Recitation |
| [Letters](letters.md) | Letters |
| [Dress (another mushaf's ornaments and labels)](ornaments.md) | Dress (another mushaf's ornaments and labels) |
| [Passages](passages.md) | Passages |
| [Atlas and export](atlas-export.md) | Atlas (cross-page), Crop and export |
| [C ABI notes](c-abi.md) | C ABI notes |
| [Every symbol](symbols.md) | Every symbol |
| [Tajweed](../guides/tajweed.md) | tajweed schemes |
| [Web](../guides/web.md) | the lite decoder |
| [API parity](../internals/api-parity.md) | which wrapper binds which call |

## Sections

### Loading

See [Loading](pages.md#loading).

### Words, ayahs, lines, decorations

See [Words, ayahs, lines, decorations](pages.md#words-ayahs-lines-decorations).

### Metadata (no database needed)

See [Metadata (no database needed)](pages.md#metadata-no-database-needed).

### Text and search

See [Text and search](search.md#text-and-search).

### Hit testing

See [Hit testing](hit-testing.md).

### Layout

See [Layout](layout.md).

### Reflow

See [Reflow](reflow.md).

### The reader's pan and zoom

See [The reader's pan and zoom](zoom.md#the-readers-pan-and-zoom).

### The reader's zoom control

See [The reader's zoom control](zoom.md#the-readers-zoom-control).

### Page view callbacks

See [Page view callbacks](zoom.md#page-view-callbacks).

### Where geometry is answered

See [Where geometry is answered](zoom.md#where-geometry-is-answered).

### Styles

See [Styles](styles.md#styles).

### Clock and display list

See [Clock and display list](styles.md#clock-and-display-list).

### Letters

See [Letters](letters.md).

#### Attaching a layer

See [Attaching a layer](letters.md#attaching-a-layer).

#### Reading letters

See [Reading letters](letters.md#reading-letters).

#### Addressing letters

See [Addressing letters](letters.md#addressing-letters).

#### What is drawn

See [What is drawn](letters.md#what-is-drawn).

#### The letter under a point

See [The letter under a point](letters.md#the-letter-under-a-point).

#### Limits and threads

See [Limits and threads](letters.md#limits-and-threads).

#### Example in C

See [Example in C](letters.md#example-in-c).

### Highlights

See [Highlights](styles.md#highlights).

### Selection

See [Selection](styles.md#selection).

### Memorisation

See [Memorisation](memorisation.md#memorisation).

### Recitation

See [Recitation](memorisation.md#recitation).

### Crop and export

See [Crop and export](atlas-export.md#crop-and-export).

### Dress (another mushaf's ornaments and labels)

See [Dress (another mushaf's ornaments and labels)](ornaments.md).

#### The two opening pages

See [The two opening pages](ornaments.md#the-two-opening-pages).

### Tajweed (a printed mushaf's colours)

See [Tajweed (a printed mushaf's colours)](../guides/tajweed.md).

### Atlas (cross-page)

See [Atlas (cross-page)](atlas-export.md#atlas-cross-page).

### Passages

See [Passages](passages.md).

### Names

See [Names](search.md#names).

### Every symbol

See [Every symbol](symbols.md).

### C ABI notes

See [C ABI notes](c-abi.md).

### The lite decoder on the web

See [The lite decoder on the web](../guides/web.md#the-lite-decoder-on-the-web).

#### Canvas resolution

See [Canvas resolution](../guides/web.md#canvas-resolution).
