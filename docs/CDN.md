# cdn.quran.ws

The engine ships code; an app loads page data. For the web that data has to come over HTTP
with CORS, so each release is mirrored to a CDN under versioned, immutable URLs.

## The mushafs

A mushaf is named by its riwayah, its publisher and its year. These have page data:

| mushaf | print of the King Fahd Complex | riwayah | page data |
|---|---|---|---|
| `hafs-kfgqpc-1441` | the Madinah mushaf of 1441 AH | Hafs from Asim | `qvp/<version>/hafs-kfgqpc-1441/` |
| `hafs-kfgqpc-1405` | the Madinah mushaf of 1405 AH | Hafs from Asim | `qvp/<version>/hafs-kfgqpc-1405/` |

Each has a folder of its own in the version folder, with the same files, its own manifest and
its own bundle:

```
https://cdn.quran.ws/qvp/<version>/<mushaf>/manifest.json
https://cdn.quran.ws/qvp/<version>/<mushaf>/001.qvp
https://cdn.quran.ws/qvp/<version>/<mushaf>/001.words.json
https://cdn.quran.ws/qvp/<version>/<mushaf>/001.qvl
https://cdn.quran.ws/qvp/<version>/<mushaf>/atlas.qva
https://cdn.quran.ws/qvp/<version>/<mushaf>/ornaments.qvo
https://cdn.quran.ws/qvp/<version>/<mushaf>/opening/opening-<style>.qvo
https://cdn.quran.ws/qvp/<version>/<mushaf>/surah-names/qvp/001.qvp
https://cdn.quran.ws/qvp/<version>/<mushaf>/surah-names/qvp/all.qvp
https://cdn.quran.ws/qvp/<version>/<mushaf>/surah-names/svg/001.svg
https://cdn.quran.ws/qvp/<version>/<mushaf>/surah-names/svg/all.svg
https://cdn.quran.ws/qvp/<version>/<mushaf>/surah-names/surah-names.woff2
https://cdn.quran.ws/qvp/<version>/<mushaf>/surah-names/map.json
https://cdn.quran.ws/qvp/<version>/<mushaf>/<mushaf>.tar.br
```

Each mushaf names its newest version in a file of its own,
`https://cdn.quran.ws/qvp/<mushaf>/latest.json`. Each manifest states its mushaf under
`mushaf`. Do not mix files of two mushafs: an atlas, a words file and a letter layer belong to
their own pages. The ornament set and the decorated frames of pages 1 and 2 (`docs/API.md`,
"The two opening pages") serve both, and each folder holds a copy. The bundle does not have the
frames. `scripts/mushafs.sh` states the ids for the scripts, which also accept the names used
before 1.0.

A reader fetches the pages near its position and caches them. A surah list can choose
individual QVP or SVG titles, either combined sheet, or the WOFF2 font without loading a
full page. The atlas supplies aggregate lookup and search metadata. A service worker can
prefetch a juz from the manifest. Nothing needs the whole data set up front.

The tajweed schemes (`docs/API.md`, "Tajweed") are served the same way, one file per printed
mushaf. An app fetches only the scheme it offers:

```
https://cdn.quran.ws/tajweed/<version>/manifest.json
https://cdn.quran.ws/tajweed/<version>/hafs-kfgqpc-1441/dar-al-maarifa.qtd
https://cdn.quran.ws/tajweed/<version>/hafs-kfgqpc-1405/dar-al-maarifa.qtd
https://cdn.quran.ws/tajweed/latest.json
```

A scheme's draws address the words of one mushaf, so take the file in the folder of the mushaf
whose pages you show. The folders start with schemes 0.6.0. The file directly in the version
folder, `tajweed/<version>/dar-al-maarifa.qtd`, is the one of `hafs-kfgqpc-1441`, as before.

A data release serves letter layers (`NNN.qvl`, `docs/DATA.md`) only when its `VERSION.json`
and its manifest list them. `data-v0.6.0` is the first that does: `qvp/v0.6.0/042.qvl` is the
layer of `qvp/v0.6.0/042.qvp`. The layers are single objects and are not in the bundle.

## The layout

One host carries every published artefact of the stack. Each family has its own folder and
its own version line, so a page-data release and an SVG release never collide:

```
cdn.quran.ws/
├── qvp/                    page data, from quran-engine
│   ├── v1.0.0/
│   │   ├── hafs-kfgqpc-1441/
│   │   └── hafs-kfgqpc-1405/
│   ├── hafs-kfgqpc-1441/latest.json
│   └── hafs-kfgqpc-1405/latest.json
├── svg/
│   ├── pages/              full-page mushaf SVG, from quran-svg
│   │   ├── v1.2.0/
│   │   └── latest.json
│   └── elements/           element SVG and index, from quran-svg-elements
│       ├── v0.4.0/
│       └── latest.json
├── tajweed/                tajweed schemes (.qtd), from quran-tajweed's npm releases
│   ├── v0.3.0/
│   └── latest.json
└── engine/
    ├── wasm/v0.2.1/        qvp_ffi.wasm
    ├── apple/v0.2.1/       QvpEngine.xcframework.zip and its checksum
    └── android/v0.2.1/     the AAR
```

`latest.json` sits beside the version folders, not inside one: one for each mushaf of the page
data, one for each other family. It names the current version and the URL of its manifest, and
it only moves forward, so republishing an older release does not send consumers back to it:

```json
{ "version": "v1.0.0",
  "manifest": "https://cdn.quran.ws/qvp/v1.0.0/hafs-kfgqpc-1441/manifest.json",
  "updated": "2026-09-15T00:00:00Z" }
```

Write a version into the app, and read `latest.json` only to learn that a newer one exists. A new
release can hold a file that an older engine does not read. For example, `ornaments.qvo` of
`v0.9.0` needs engine 0.13.0 or newer, and engine 0.12.0 needs the one of `v0.8.0`
(`docs/DATA.md`, "Which engine reads which set").

Data releases before 1.0 have one mushaf, of 1441 AH, directly in `qvp/vX.Y.Z/`. Their
versions are named in `qvp/latest.json`, which the publish script no longer writes.

A data release is tagged `data-vX.Y.Z` and publishes to `qvp/vX.Y.Z/`: the tag says which of
this repository's two release lines produced it, and the URL says the version alone. The engine
line is tagged `vX.Y.Z` and publishes to `engine/<family>/vX.Y.Z/`. The first data release,
`v0.1.0`, predates the prefix.

Before this layout the page data was served from `qvp.quran.ws/<version>/`. That hostname
now returns a 301 to `cdn.quran.ws/qvp/<version>/`, so URLs published before the move still
resolve.

## The contract

- **A version is written once.** `vX.Y.Z/` is never rewritten — a new build is a new version.
  That is what lets everything be served `Cache-Control: public, max-age=31536000, immutable`,
  and why `cdn-put.sh` refuses a folder that already exists. Rewriting a published object
  needs a manual cache purge to take effect.
- **Pages and surah-name assets are stored raw and compressed at the edge**, negotiating
  zstd, brotli or gzip per client. The bytes a client verifies are the bytes the release
  signed.
- **`manifest.json`** lists every file with its size and sha256, the bundle, and the data
  release's own `VERSION.json`. It is how a client prefetches a page range and verifies what
  it got without 604 HEAD requests. It is the one object **not** cached as immutable — five
  minutes, because an index cached for a year cannot be corrected without a purge.
- **Two shapes of the same data.** The individual objects are what a reader fetches. The
  bundle carries all 604 pages, 604 word sidecars, both atlas files, release metadata and
  114 surah-title assets in one request. One brotli stream finds repetition across files;
  gzip's 32 KB window cannot exploit repetition across distant archive members.
- **The bundle is an opaque brotli file.** No `Content-Encoding`: every client receives the
  same bytes and decodes them. iOS uses `COMPRESSION_BROTLI` (iOS 15+), which takes 0.31 s for
  the whole mushaf. Browsers have no brotli decoder in JavaScript — `DecompressionStream`
  supports only gzip, deflate and deflate-raw — so a web app should fetch pages individually
  instead; 20 pages arrive in 36 ms.
- **Digests cover both ends of the decode.** `bundle.sha256` is the bytes as downloaded;
  `bundle.decoded` is the size and digest of the `ustar` archive inside.

## Publishing

The GitHub release is the canonical artefact. The CDN is a mirror of it, built from the
signed tarball, never from a working tree:

```
scripts/publish-cdn.sh v1.0.0 --from-release --mushaf hafs-kfgqpc-1441   # verify sha256, extract, stage, upload
scripts/publish-cdn.sh v1.0.0 --from-release --mushaf hafs-kfgqpc-1405
scripts/publish-cdn.sh v1.0.0 --from-release --stage-only             # stage, upload nothing
```

`.github/workflows/publish-cdn.yml` runs the first form when a release is published, then
checks a page against its manifest digest before the run is allowed to pass.

That check can fail with every file in place. It reads the public address, and the CDN keeps a
"not found" answer for about three minutes. A request for `manifest.json` before its upload is
enough to cause this, so do not open the address of a version before it is published. When the
step "Check it is live" fails with a 404:

1. Get `https://cdn.quran.ws/qvp/<version>/<mushaf>/manifest.json?check=1`. The query makes the CDN look
   for the file again. If the answer is 200, the file is there.
2. Wait three minutes, then run the commands of that step by hand.
3. Do not start the workflow again. It refuses a version that is already published, so the run
   stays red.

The run of `data-v0.9.0` is red for this reason. Its files are complete.

`scripts/cdn-put.sh` holds what every publisher needs: the upload, the content types,
the cache headers, the already-published guard and the `latest.json` update. It is sourced,
not run.

The tajweed schemes are released in quran-ws/quran-tajweed as the npm package
`@quran.ws/tajweed-schemes`. `scripts/publish-cdn-tajweed.sh <version>` takes one release from
npm, checks its integrity, and publishes its schemes to `tajweed/v<version>/` with a manifest
that gives each file's size, sha256, scheme id, title, short name and riwayah: the top files
under `files`, the files of each mushaf under `editions`. The folder takes the package's
version. From 0.6.0 the script uploads nothing when a mushaf of `scripts/mushafs.sh` or one
of its schemes is missing. `.github/workflows/publish-cdn-tajweed.yml` looks for a new release once a
day and can be run by hand.

The other repositories of the stack publish their own folders the same way, each from its
own release.

The upstream rights notice travels with the data: `README.md` and `VERSION.json` are
published alongside the pages at every version prefix.
