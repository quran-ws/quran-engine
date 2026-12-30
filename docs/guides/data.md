# The page data

The engine ships code only. Page data is published as a release of this repository and
mirrored to a CDN. This page says which mushaf it is, where it comes from, how it is built,
and under what terms an app may use it.

## What is published

| file | what |
|---|---|
| `NNN.qvp` | one printed page in the QVP1 format ([file formats](../internals/format.md)): outlines, words, ayah fragments, lines, decorations |
| `NNN.words.json` | that page's five text forms per word key: `rasm_uthmani`, `rasm_imlai`, `qpc`, `rasm`, `search`. Page data built from the v2.0.0 words archive of `quran-svg-elements` also carries `w`, the word's number in the quran-text release. `w` is not a key, because its numbering has gaps. |
| `atlas.qva` | the cross-page index in the QVA1 format: pages, surahs, the 240 `rubu_al_hizb` boundaries |
| `atlas.json` | the same atlas as JSON, for tooling. A surah's number is `number`. The key `n`, with the same value, is deprecated and stays through 1.x |
| `surah-names/qvp/NNN.qvp` | one compact, title-only engine asset for surah `NNN` |
| `surah-names/svg/NNN.svg` | the same title as a standalone SVG |
| `surah-names/qvp/all.qvp`, `surah-names/svg/all.svg` | all 114 titles on one frame-free sprite sheet |
| `surah-names/surah-names.woff2` | all titles as OpenType/CFF glyphs at private-use code points |
| `surah-names/surah-names.css`, `surah-names/map.json` | browser classes and the code-point and metadata map |
| `VERSION.json` | provenance: data version, source release, engine commit, format version, page and surah-name counts, digests of every generated data file, and, when a set was packaged, an `ornaments` record (source, source commit, redistributable only) |
| `ornaments.qvo` | the ornament set ([file formats](../internals/format.md)): every asset of `quran-ws/quran-assets` whose licence is confirmed. It must match the version of the engine: see [which engine reads which set](ornaments.md#which-engine-reads-which-set) |

The data covers 604 pages, 77,432 words, 6,236 ayahs and 114 surahs. The individual QVPs
add about 0.35 MB, the WOFF2 font about 0.13 MB, and the optional SVG and combined forms
bring the complete surah-name set to about 4.4 MB before transport compression. Each release
manifest records exact sizes and digests.

## Where it comes from

The outlines of `hafs-kfgqpc-1441` are the vector files of the King Fahd Complex. Those of
`hafs-kfgqpc-1405` are traced by Quran.ws from a print scanned for this project (a 1414H print),
based on the 1405H writing. The Complex did not make or review them.
[How the page data is made](../internals/page-data.md) states each step. It also states the credit
that a copy of the letter layers must carry.

## Where to get it

- The GitHub release: `https://github.com/quran-ws/quran-engine/releases`, the
  `quran-engine-pages-<mushaf>.tar.gz` asset of each mushaf and its `.sha256` ("The mushafs"
  in [CDN](cdn.md)).
- The CDN, for apps that load pages over HTTP:
  `https://cdn.quran.ws/qvp/<version>/<mushaf>/NNN.qvp` and
  `https://cdn.quran.ws/qvp/<version>/<mushaf>/surah-names/qvp/NNN.qvp` (or the matching SVG,
  combined asset or font), immutable per version, with a
  `manifest.json` of digests ([CDN](cdn.md)).
- The tajweed schemes are separate from the page data: one `.qtd` file per printed mushaf,
  released by quran-ws/quran-tajweed as the npm package `@quran.ws/tajweed-schemes` and
  mirrored to `https://cdn.quran.ws/tajweed/<version>/` ([CDN](cdn.md)). They key on the
  `qpc` text of the words sidecars, so one scheme serves every page. `scripts/sync-tajweed.sh`
  fetches them into `dist/tajweed/`.
- `scripts/sync-test-data.sh` fetches the release into `dist/pages/` for development and
  tests. `QVP_ORNAMENTS_TAG` names another data release to fetch `ornaments.qvo` from. For
  ornaments that no release has yet, set `QVP_ASSETS_COMMIT` to a commit of
  `quran-ws/quran-assets`: the script then builds the set with `--redistributable`, as for a data
  release. `scripts/sync-example-data.sh` copies the 29-page example set into an example app.

## Terms

Quran.ws publishes its data under CC BY 4.0 with a permanent attribution waiver for use
inside an application; attribution is required when the data is republished as data. The
underlying artwork is the Complex's, published by it for free use in personal, institutional,
digital and software works. `LICENSE` at the repository root carries the full notice,
including the Complex's own terms. Those terms state one restriction: printing muṣḥafs
inside the Kingdom of Saudi Arabia anywhere other than the Complex, and importing them
into the Kingdom for commercial sale, are prohibited. GitHub reports the repository licence as "Other" because that notice is a
composite; this is deliberate.

Errors in the text or the rendering are corrected over time: report one to
corrections@quran.ws. An app that shows Qur'anic text to readers is responsible for
verifying it against an authorised printed mushaf and for following corrections.
