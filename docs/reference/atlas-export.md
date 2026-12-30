# Atlas and export

## Atlas (cross-page)

`atlas.pageOf(s,a)`, `pageRange(page)`, `surah(n)`, `surahs()`, `pageOfSurah(n)`,
`juz(n)/hizb(n)/rubuAlHizb(n)` → `{surah, ayah, page}`, `juzOf(s,a)`, `divisionOf(division, s, a)`,
`pagesOfJuz(n)`, `searchSurahs('cow' | 'البقرة' | '2')`.

## Crop and export

`cropBounds(target, {pad, keepAyahMarks})`; `cropSvg(target, {pad, keepAyahMarks, background})`
returns a standalone SVG string with the current colours (masks, themes and highlights'
ink applied). The medallion is kept only when the whole ayah is inside the crop.
