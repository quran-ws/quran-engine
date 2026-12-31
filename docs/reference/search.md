# Text, search and names

## Text and search

```js
page.text('2:255')                                   // with the mushaf's own line breaks
page.text('page', {standard: false, wordSep: ' '})  // for the KFGQPC font, with every sign
page.text('2:255', {signs: false})                   // the words alone
page.search('الرحمان', {mode: 'includes'})            // [{word, wordKey, text, index, isLooseMatch}]
page.citation([12, 13, 14])                           // "2:255" / "2:255-257" / "2:286, 3:1"
engine.strip(s); engine.fold(s); engine.normalize(s); engine.looseKey(s)
```

Search normalises both sides (strip marks + fold) and, when the strict pass finds
nothing, retries with the loose key so a typed `الرحمان` finds the printed `الرحمن`.
Modes: `includes`, `exact`, `prefix`. The page carries the form of each word that is searched.

`text` and `selectionText` take two choices, both true when left out:

| | `signs: true` | `signs: false` |
|---|---|---|
| `standard: true` | the words in standard Unicode, with their waqf and sajdah signs | the words alone |
| `standard: false` | the words in the KFGQPC encoding, with every sign in printed order | the words alone |

With `standard`, the division sign (U+06DE) and the sajdah line (U+06E4) are left out, so that
copied text reads as running text; `wordSigns` gives them.

`search` works on one page: the engine has no search over a whole mushaf. An app that has the
page files can search them one after another. It reads all 604 pages, so keep the files with the
app or in a cache. A phrase that goes over a page break is not found.

<!-- snippet: web/snippets.mjs#search-mushaf -->
```js
// Search works on one page. For the whole mushaf, load the pages one after another: keep the
// files with the app or in a cache, because this reads all of them (604 pages). A phrase that
// goes over a page break is not found. `pageBytes(name)` returns the bytes of one file.
const atlas = engine.loadAtlas(atlasBytes)
const found = []
for (let n = 1; n <= atlas.pageCount(); n++) {
  const page = engine.loadPage(await pageBytes(`${String(n).padStart(3, '0')}.qvp`))
  for (const match of page.search(query)) found.push({ page: n, wordKey: match.wordKey })
  page.free()
}
atlas.free()
```
<!-- /snippet -->

## Names

```js
engine.names('mark')            // every name of a table, index = id: 'mark' | 'kind' | 'family' |
                                //   'category' | 'decoration' | 'division' | 'place'
engine.name('decoration', 0)    // 'ayah-mark'
engine.nameId('mark', 'shaddah')  // 7; 255 when the table has no such name
engine.nameCount('mark')        // 37
```

The engine holds every name table. A wrapper reads them from the engine when it starts
(`Sel.mark('shaddah')`, `Sel.decoration('ayah-mark')` and the rest resolve through them) and
carries no table of its own; a name the engine does not have resolves to 255, never to 0.
