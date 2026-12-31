# The site

The page at https://engine.quran.ws/, in Arabic and English. It shows what the engine does on
live mushaf pages:

- the opening: the page writes itself, and each word answers a tap;
- a walkthrough that changes one page step by step;
- the reader's own page, with every tool on it: customise, search and copy, tajweed, text size,
  hidden words, recitation, passages and export, and the code of the present state;
- the 604 pages, five ways to show a page measured on the reader's device, and the two prints;
- the platforms, with an install line and a sample for each.

## Run it

```sh
cargo build -p qvp-ffi --profile dist --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/dist/qvp_ffi.wasm web/
python3 web/demo/build.py && (cd dist/demo && python3 -m http.server 8771)
```

Open http://localhost:8771/.

## What the build takes

The repository holds no data, no font and no key. `build.py` reads these variables. A mushaf
with no pages is left out, and the page says so.

| variable | what it names | without it |
|---|---|---|
| `QVP_PAGES_DIR`, `QVP_LETTERS_DIR` | pages and letter layers of the 1441 print, from one build | `dist/pages`, `dist/letters` |
| `QVP_PAGES_DIR_1405`, `QVP_LETTERS_DIR_1405` | the same for the 1405 print | `dist/hafs-kfgqpc-1405/` |
| `QVP_ORNAMENTS_DIR` | `ornaments.qvo` and the opening frames (`opening/`) | the files beside the pages |
| `QVP_TAJWEED_DIR` | the tajweed schemes (`<scheme>.qtd`), a folder for each mushaf | `dist/tajweed` (`scripts/sync-tajweed.sh`) |
| `QVP_SVG_DIR`, `QVP_FONT_QPC`, `QVP_FONT_QURAN` | page SVGs, QPC page fonts and the Hafs font, for the comparison | those columns say they are not in the build |
| `QVP_ABILITIES` | the test results of each platform | `conformance/abilities.json` |
| `QVP_DEMO_COPY=1`, `QVP_DEMO_OUT` | copies in place of links, and the output directory | links, `dist/demo` |

The table of abilities shows only when every ability has a result on every platform and each
result is `ran` or `absent`.

The build also writes the documentation pages (`/docs/`), `llms.txt`, `llms-full.txt`,
`robots.txt` and `sitemap.xml`. `docs.py` makes them from the repository's own documents, so
edit those. It needs `markdown-it-py`. The pictures for a reader with no scripts come from
`stills.cjs`, which needs Node.

## The code on the page

Each sample comes from `snippets/`, which the tests of each platform compile or run. Do not
write a sample in the page. A step or a tool with no sample says so.

## The files

| file | what it does |
|---|---|
| `css/theme.css` | every colour, face and measure: change the look here |
| `js/core.js` | the state in the address, the words of the interface, loading |
| `js/mushaf.js` | the one mushaf view that every tool acts on |
| `js/walk.js`, `js/tools.js` | the walkthrough and the tools |
| `js/words.js` | every read of the text of a word |

The interface words are pairs of Arabic and English, in `js/core.js` or in the module that
shows them.

## Test it

```sh
node web/demo/smoke.test.mjs dist/demo
```

It drives a headless Chrome through the page: both languages, both mushafs, a desktop and a
phone, the keyboard, the dark theme and reduced motion.

## Recitation

The recitation tool plays MP3Quran's recitations, after the reader presses play, and follows
them with MP3Quran's timings.

With the words hidden, the reader can recite from memory, and each word shows as it is said.
TajweedFormer V4 of Quran Lab hears it through Quran Lab's SDK, which loads the model from
Quran Lab's own servers and runs it on the reader's device. The site asks for nothing of it
before the reader presses the button. The model does not judge a recitation: `js/voice.js`
finds the place, follows the words and marks one that did not come. It can be wrong.

To turn it on, make a web key at https://sdk.quranlab.ai, put it in a copy of
`config.example.js` named `config.local.js`, and build again, or name the file in
`QVP_DEMO_CONFIG`. A web key works only on the origins listed for it, so give each address its
own key. Git ignores `config.local.js`. Do not commit a key or any file of the model. The SDK
asks each reader whether to share a recording with Quran Lab, so the site's privacy policy
must say so. The model's licence (NPL-1.2) lets nobody charge for a feature that it powers.

## The site's image

`.github/workflows/showcase.yml` builds the page as an nginx image from `site/`.
`docs/standards/RELEASING.md`, "The demo site", has the steps to release it.
