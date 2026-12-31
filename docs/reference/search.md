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
