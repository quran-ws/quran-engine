# Agent notes for quran-engine

Read `CONTRIBUTING.md` first for the rules. This file holds only what an agent needs
beyond them: exact commands, invariants that are easy to break, and where to look.

## Commands

```sh
scripts/check.sh                      # everything CI runs
scripts/check.sh test                 # unit tests, no data
scripts/sync-test-data.sh             # pages/, index/ (quran-svg-elements) and dist/pages/ (data release)
QVP_SYNC=pages scripts/sync-test-data.sh   # dist/pages/ only: enough for every wrapper build and test
QVP_SYNC=letters scripts/sync-test-data.sh # also pages-letters/, the letters archive the letter gates read
scripts/check.sh gates                # identity gate (8 pages), letter gates (with pages-letters/), line-shift gate, ABI test, conformance
QVP_TEST_ALL=1 cargo test -p qvp-convert --release --test identity   # all 604 pages
cargo run -p qvp-convert --release -- batch pages dist/pages          # rebuild page data
cargo run -p qvp-convert --release -- letters pages-letters pages dist/letters   # the letter layers (NNN.qvl)
cargo build -p qvp-ffi --profile dist --target wasm32-unknown-unknown # the wasm engine
scripts/build-engine-android.sh       # native libs for Android and Flutter
scripts/build-engine-ios.sh           # QvpEngine.xcframework
scripts/check-parity.py               # header vs Rust vs every wrapper
```

## Invariants that are easy to break

- The engine computes; wrappers marshal calls and render results. No formula in a wrapper
  (`docs/standards/API-DESIGN.md`). Its documented exception is the optional pure-JavaScript lite passage layout, a port of `crates/qvp-core/src/passage.rs` that replays its scenarios; keep it out of the default lite import.
- `crates/qvp-ffi/include/qvp.h` is hand-written and must match the `#[no_mangle]` set in
  `crates/qvp-ffi/src/` exactly (one module per header section).
  `scripts/build-engine-android.sh` generates the Android copy at
  `packages/android/qvp/src/main/cpp/qvp.h`.
- The codec (`crates/qvp-format/src/codec.rs`) derives boxes and offsets at load and needs
  ops in canonical order (`PageData::canonicalize_ops`). Two boxes are stored, not derived:
  a glyph instance's and a glyph outline's. Changing the encoding means rerunning the full
  identity gate and cutting a new data release.
- Lossless only. Never simplify a curve.
- Never commit page data. Regenerating it would add about 92 MB to history each time.
- The engine is URL-agnostic: every wrapper takes bytes or a path, never a base URL. The
  CDN (`docs/guides/cdn.md`) mirrors the signed releases of this repo, quran-svg and
  quran-svg-elements, each under its own folder on `cdn.quran.ws`.
- Naming: `docs/standards/NAMING.md`. Quranic words: the Quran.ws terminology standard and
  `.terminology.json`. Run the audit before adding a word.
- Writing: docs, comments and PR text follow the plain-writing rules in
  `CONTRIBUTING.md`. Lint with the `ste-plain-writing` linter.
- Build profiles: every shipped binary (wasm, Android, iOS, Windows) builds with
  `--profile dist`, which adds LTO, one codegen unit and `strip` to `release`. The build
  scripts pass it and read `target/<triple>/dist/`. Tests, clippy and host builds use
  `--release`, which has none of those settings so one edit rebuilds in seconds. Do not
  put LTO back in `release`, and do not set `panic = "abort"`: the FFI panic guard needs
  unwinding on iOS and Android.
- Git: no tool attribution or session footers in commits or PRs.

## Where to look

| for | see |
|---|---|
| how the engine works | `docs/internals/how-it-works.md` |
| the API | `docs/reference/`, `crates/qvp-ffi/include/qvp.h` |
| the letter layer | `docs/reference/letters.md` "Letters", `docs/internals/format.md` "QVL1", `docs/guides/data.md` |
| which wrapper binds what | `docs/internals/api-parity.md` |
| source data problems | `docs/internals/upstream-data-issues.md` |
| platform toolchains | `docs/internals/macos.md`, `packages/ios/AGENTS.md`, `packages/android/AGENTS.md` |
