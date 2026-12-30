# Contributing

This page describes how the repository is organised, how to build and test it, and what
a change must include. The rules live in `docs/standards/`. This
page links them and gives the short version.

## The architecture

One Rust core computes everything: hit testing, layout, styles, highlights, selection,
masks, search, crop, atlas. The C header `crates/qvp-ffi/include/qvp.h` is the only
contract. The five wrappers (web, Android, Flutter, React Native, iOS) marshal calls and
render results, and compute nothing themselves. The optional JavaScript lite passage layout is a narrow exception for apps that must not load Wasm: a port of the core's passage layout, checked against the core's scenarios. `docs/guides/web.md` states its scope and checks. Read `docs/internals/how-it-works.md` first if the engine is new to you.

## First ten minutes

```sh
git clone https://github.com/quran-ws/quran-engine.git && cd quran-engine
scripts/check.sh test          # unit tests, no data needed
scripts/sync-test-data.sh      # the quran-svg-elements bundle + the page data release
QVP_SYNC=pages scripts/sync-test-data.sh   # the page data release only, for wrapper work
scripts/check.sh gates         # identity gate, ABI test, conformance
```

`scripts/check.sh` with no argument runs everything CI runs. If it is green locally, it is
green in CI. Platform builds need more tools. See `docs/internals/macos.md` and each package's
`AGENTS.md` for the exact versions.

Two cargo profiles exist. Tests, clippy and host builds use `--release`, which has no LTO
and rebuilds in seconds after one edit. Shipped binaries use `--profile dist`, which adds
LTO, one codegen unit and `strip`, and takes minutes. The build scripts pass it:

```sh
cargo build -p qvp-ffi --profile dist --target wasm32-unknown-unknown   # the wasm engine
scripts/build-engine-android.sh                                          # Android and Flutter libs
scripts/build-engine-ios.sh                                              # QvpEngine.xcframework
powershell scripts/build-engine-windows.ps1                              # qvp_ffi.dll
```

The output is under `target/<triple>/dist/`.

## Where things live

`docs/standards/STRUCTURE.md` has the full map. In short:

| path | what |
|---|---|
| `crates/qvp-format` | the page and atlas formats and their codec |
| `crates/qvp-core` | the engine |
| `crates/qvp-convert` | SVG to QVP converter and the pixel-identity gate |
| `crates/qvp-ffi` | the C ABI and `include/qvp.h` |
| `web/` | the reference wrapper `qvp.js`, the lite decoder, the web example |
| `packages/<platform>/` | one SDK and one example per platform |
| `conformance/` | fixtures and scenarios every wrapper must match |
| `docs/` | reference, standards, design history |
| `scripts/` | build, package, publish, sync and check scripts |

## The standards

| document | covers |
|---|---|
| `docs/standards/NAMING.md` | every name, in every language |
| `docs/standards/API-DESIGN.md` | the shape of the public surface, the three tiers, no formulas in wrappers |
| `docs/standards/CODE-STYLE.md` | comments, doc blocks, file order |
| `docs/standards/STRUCTURE.md` | where each thing lives |
| `docs/standards/TESTING.md` | what a change ships with |
| `docs/standards/VERSIONING.md`, `RELEASING.md` | one version, two tag families, how a release happens |

Quranic terms follow the Quran.ws terminology standard. `.terminology.json` records what
this repository has adopted. Run the terminology audit before you add a word.

## Adding an engine function

Bind every engine function in every wrapper, in this order, in one pull request:

1. `crates/qvp-core`: the logic and a unit test on a synthesised page.
2. `crates/qvp-ffi/src/<section>.rs` and `include/qvp.h`: the symbol, with a doc block above
   it. The module is named for the header section the symbol sits in.
3. `crates/qvp-ffi/tests/abi.rs`: a call on a real page.
4. `web/qvp.js`: the reference binding. Its name is the name.
5. Kotlin: `packages/android/qvp/src/main/cpp/qvp_jni.c`, `QvpNative.kt`, `QvpPage.kt`.
6. Dart: regenerate `packages/flutter/qvp_flutter/lib/src/bindings.dart` with
   `dart run tool/ffigen.dart` in the package, then call it from the backends in
   `lib/src/backend/` and expose it in `engine.dart`.
7. Swift: `packages/ios/QvpKit/Sources/QvpKit/QvpPage.swift`, then
   `scripts/build-engine-ios.sh`.
8. React Native: the Kotlin bridge and `src/index.tsx`.
9. `docs/reference/` and a line in `CHANGELOG.md` under Unreleased.

If a platform must lag, add the symbol to `docs/internals/api-parity.md` as a declared gap with an
issue number. CI fails on an undeclared gap.

## Three tiers of change

State the tier in the pull request:

- **Core behaviour**: changed in Rust once. Every platform receives it with the next
  native build.
- **Engine API**: a C symbol. Bound everywhere or declared as a gap.
- **Lite passage layout**: the no-Wasm port of the core's passage layout in `web/lite-passage.mjs`. A change to the passage layout starts in `crates/qvp-core/src/passage.rs`; the port follows it and replays `conformance/scenarios/passage.json`. Keep it separately importable and test it against the codec fixtures, Rust measurements and complete page data. Do not duplicate unrelated engine systems.
- **Platform convenience**: one platform's idiom. Documented in that package's README.
  Must not compute anything the engine can compute. A fit scale, a clamp or a table of
  names is such a computation.

## Lossless, always

The converter and the format never simplify a curve or drop a point. Every page passes a
pixel-diff gate against the source SVG. A source problem goes in
`docs/internals/upstream-data-issues.md`. The converter does not patch data.

## Data is not code

Packages ship code only. Apps load page data (`NNN.qvp`, `atlas.qva`,
`NNN.words.json`, the generated `surah-names/` tree, and the optional letter layer
`NNN.qvl`).
The built data is published as a GitHub release with a CDN mirror and is not committed.
Examples bundle a sample as gitignored assets.

## Releases

CI builds every release artifact. Nobody builds or uploads one from a local machine. A
release PR gets one commit from `prepare-ios-release.yml` that sets the XCFramework URL and
checksum in the root `Package.swift`. Start that workflow with
`scripts/prepare-ios-release.sh X.Y.Z`. `docs/standards/RELEASING.md` has the steps.

## Pull requests

- One topic per PR. Mechanical moves and renames in their own commits.
- `scripts/check.sh` green.
- The PR template asks for the tier, the tests, and the changelog line.
- Commit messages say what changed and why, in plain sentences. No tool attribution
  footers.
- Changes to the header, the FFI crate or the standards need a maintainer review
  (`CODEOWNERS`).

## Writing

Docs, comments, changelog entries and PR text use short sentences, active voice, one
meaning per word, and define a project or domain term at first use. Read the counts for a
file with `python3 scripts/ste_lint.py <file>`, and for every document with
`scripts/check.sh docs`. The counts guide a writer. The rules above are the requirement.

## Reporting

Bugs and API proposals: GitHub issues, using the templates. Security: `SECURITY.md`.
Conduct: `CODE_OF_CONDUCT.md`.
