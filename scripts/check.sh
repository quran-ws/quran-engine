#!/usr/bin/env bash
# Run the checks CI runs, with the same commands. No argument runs all of them.
#
# Usage: scripts/check.sh [fmt|lint|test|gates|parity|versions|terminology|docs|docblocks|structure|shell|web|example]...
#
# Inputs: the repository; `gates` and `example` need the data from scripts/sync-test-data.sh,
# and `example` needs Playwright in web/example (npm ci, then npx playwright install chromium).
# `docblocks` needs eslint in scripts/lint (npm ci --prefix scripts/lint); CI installs it.
# Output: exit 0 when every selected check passes; the first failing check's output otherwise.
set -euo pipefail
cd "$(dirname "$0")/.."

ALL=(fmt lint test gates parity versions terminology docs docblocks structure shell web example)
[ $# -eq 0 ] && set -- "${ALL[@]}"

step() { printf '\n== %s\n' "$1"; }

# Build the wasm engine and copy it to web/ once per run. `gates` and `web` both need it.
wasm_built=""
wasm() {
  [ -n "$wasm_built" ] && return 0
  cargo build -p qvp-ffi --profile dist --target wasm32-unknown-unknown
  cp target/wasm32-unknown-unknown/dist/qvp_ffi.wasm web/qvp_ffi.wasm
  wasm_built=1
}

# True when this run also runs `gates`, which runs the mixed web tests with their data.
runs_gates() { case " $* " in *" gates "*) return 0 ;; *) return 1 ;; esac; }

for check in "$@"; do
  case "$check" in
    fmt)
      step "rustfmt"
      cargo fmt --all -- --check
      ;;
    lint)
      step "clippy, warnings are errors"
      cargo clippy --workspace --release --all-targets -- -D warnings
      ;;
    test)
      step "workspace tests (data tests skip without data)"
      cargo test --workspace --release
      ;;
    gates)
      step "data gates: identity (8 pages), letter layer, ink and engine (8 pages, with pages-letters/), line shift, zoom control, passages, dressed passages, dress fit, ABI, conformance, zoom steps, web replays"
      QVP_REQUIRE_DATA=1 cargo test -p qvp-convert --release --test identity
      # The letter gates need pages-letters/, which only QVP_SYNC=letters fetches. When it
      # is there, a gate that cannot read it fails. QVP_LETTERS_DIR names another copy.
      letters_dir="${QVP_LETTERS_DIR:-pages-letters}"
      if [ -f "$letters_dir/001.svg" ]; then
        QVP_REQUIRE_LETTERS=1 QVP_LETTERS_DIR="$letters_dir" cargo test -p qvp-convert --release --test letters
        QVP_REQUIRE_LETTERS=1 QVP_LETTERS_DIR="$letters_dir" cargo test -p qvp-convert --release --test letters_engine
      else
        echo "skipped  letter gates and letter engine test (no $letters_dir/; QVP_SYNC=letters scripts/sync-test-data.sh fetches it)"
      fi
      # the C sample of the documents: compiled, linked and run on a page
      cargo build -p qvp-ffi --release
      target="${CARGO_TARGET_DIR:-target}"
      cc -Wall -Werror snippets/c/page.c -Icrates/qvp-ffi/include -L"$target/release" -lqvp_ffi -o "$target/release/snippet-page"
      LD_LIBRARY_PATH="$target/release" DYLD_LIBRARY_PATH="$target/release" "$target/release/snippet-page" dist/pages/042.qvp
      QVP_REQUIRE_DATA=1 cargo test -p qvp-core --release --test line_shift
      QVP_REQUIRE_DATA=1 cargo test -p qvp-core --release --test zoom_control
      QVP_REQUIRE_DATA=1 cargo test -p qvp-core --release --test passage
      QVP_REQUIRE_DATA=1 cargo test -p qvp-core --release --test passage_dress
      QVP_REQUIRE_DATA=1 cargo test -p qvp-core --release --test malformed
      QVP_REQUIRE_DATA=1 cargo test -p qvp-core --release --test dress_fit
      QVP_REQUIRE_DATA=1 cargo test -p qvp-core --release --test dress_sweep
      QVP_REQUIRE_DATA=1 cargo test -p qvp-core --release --lib frame_air
      QVP_REQUIRE_DATA=1 cargo test -p qvp-ffi --release --test abi
      scripts/gen-conformance.sh --check
      cargo run -p qvp-convert --release -- zoom-levels dist/pages crates/qvp-core/src/zoom_table.rs --check
      if [ -n "${QVP_1405_PAGES:-}" ]; then
        cargo run -p qvp-convert --release -- zoom-levels "$QVP_1405_PAGES" crates/qvp-core/src/zoom_table_1405.rs --check
        QVP_FRAME_PAGES="$QVP_1405_PAGES" cargo test -p qvp-core --release --test line_shift
        QVP_FRAME_PAGES="$QVP_1405_PAGES" cargo test -p qvp-core --release --lib frame_air
        QVP_FRAME_PAGES="$QVP_1405_PAGES" cargo test -p qvp-core --release --test dress_sweep
      else
        echo "skipped  1405 zoom steps (QVP_1405_PAGES names its pages)"
      fi
      # The web tests that read pages. Each one fails here when its data is missing.
      wasm
      QVP_REQUIRE_DATA=1 node web/smoke.mjs
      QVP_REQUIRE_DATA=1 node web/lite-passage.test.mjs
      QVP_REQUIRE_DATA=1 node web/scenarios.test.mjs
      QVP_REQUIRE_DATA=1 node web/passage.test.mjs
      QVP_REQUIRE_DATA=1 node web/parsing.test.mjs
      node web/core.test.mjs
      node web/grouping.test.mjs
      ;;
    parity)
      step "header vs Rust vs every wrapper"
      # --check compares docs/API-PARITY.md with the sources and writes nothing. After an
      # API change, regenerate the table with `python3 scripts/check-parity.py`.
      python3 scripts/test_check_parity.py
      python3 scripts/test_pack.py
      python3 scripts/test_example_data.py
      python3 scripts/test_cut_crumbs.py
      python3 scripts/test_check_ornament_writing.py
      python3 scripts/test_check_page_records.py
      python3 scripts/gen-defaults.py --check
      python3 scripts/check-parity.py --check
      python3 scripts/snippets.py --check
      # conformance/abilities.json says what each platform does and which test does it.
      python3 scripts/abilities.py --check
      # The Flutter bindings are generated from the header. Generating them needs Flutter
      # and libclang, which the standards job does not install; the Flutter workflow runs
      # this check on every change to the header or the package. macOS has libclang with
      # Xcode or the Command Line Tools; Linux has it with libclang-dev, which installs the
      # unversioned libclang.so that ffigen loads.
      libs="$( (ldconfig -p 2>/dev/null || true) | grep 'libclang\.so ' || true)"
      if ! command -v flutter >/dev/null; then
        echo "skip Flutter bindings: Flutter not installed; the Flutter workflow runs it"
      elif [ "$(uname)" != Darwin ] && [ -z "$libs" ] &&
        ! ls /usr/lib/llvm-*/lib/libclang.so >/dev/null 2>&1; then
        echo "skip Flutter bindings: libclang not found (install libclang-dev); the Flutter workflow runs it"
      else
        scripts/check-flutter-bindings.sh
      fi
      step "React Native reads conformance/parsing.tsv as the engine does"
      # The check imports src/check.ts, which needs a Node that reads TypeScript (22.18 or later).
      if node -e 'process.exit(process.features.typescript ? 0 : 1)' 2>/dev/null; then
        node packages/react-native/qvp-react-native/check.test.mjs
      elif [ -n "${CI:-}" ]; then
        echo "error: no Node that reads TypeScript for check.test.mjs" >&2; exit 1
      else
        echo "skip check.test.mjs: it needs Node 22.18 or later"
      fi
      ;;
    versions)
      step "one version everywhere"
      scripts/check-versions.sh
      ;;
    terminology)
      step "Quran.ws terminology audit"
      scripts/check-terminology.sh
      ;;
    docs)
      step "rustdoc with missing docs as errors, then the prose report"
      RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --release
      # The prose report, for a writer to read. The counts are a guide, so this check
      # fails only when rustdoc or the linter's own tests fail. CONTRIBUTING.md holds
      # the rules.
      python3 scripts/test_ste_lint.py
      documents="$(git ls-files '*.md' | grep -v node_modules || true)"
      if [ -n "$documents" ]; then
        printf '%s\n' "$documents" | tr '\n' '\0' |
          xargs -0 python3 scripts/ste_lint.py
      fi
      ;;
    docblocks)
      step "doc blocks on the public API: eslint for web/ and React Native, swiftlint for QvpKit"
      # The linter's own package, which is private and pinned by its lockfile. The root
      # package.json is the published one and gets no linter in its dependencies. Installing
      # it is a download, so a local run without it skips with a hint. CI, or a run with
      # QVP_REQUIRE_DATA set, installs it, and fails when it cannot.
      eslint=scripts/lint/node_modules/.bin/eslint
      if [ ! -x "$eslint" ] && { [ -n "${CI:-}" ] || [ -n "${QVP_REQUIRE_DATA:-}" ]; }; then
        npm ci --prefix scripts/lint --no-audit --no-fund
      fi
      if [ ! -x "$eslint" ]; then
        echo "skip eslint: not installed; run npm ci --prefix scripts/lint"
      else
      # The suppressions file counts the items per file that had no doc block when the check
      # went in. A new item without one fails; after documenting items, prune the count:
      #   scripts/lint/node_modules/.bin/eslint -c scripts/lint/eslint.config.mjs \
      #     --suppressions-location scripts/lint/eslint-suppressions.json --prune-suppressions <files>
        "$eslint" --config scripts/lint/eslint.config.mjs \
          --suppressions-location scripts/lint/eslint-suppressions.json \
          web/qvp.js 'web/lite*.mjs' packages/react-native/qvp-react-native/src
        echo "ok   eslint jsdoc/require-jsdoc"
      fi
      # Kotlin has detekt in the Android workflow, which has the Android SDK that Gradle needs.
      if ! command -v swiftlint >/dev/null; then
        echo "skip swiftlint: not installed (brew install swiftlint); the iOS workflow runs it"
      else
        (cd packages/ios/QvpKit && swiftlint lint --quiet)
        echo "ok   swiftlint missing_docs"
      fi
      ;;
    structure)
      step "repository structure"
      scripts/check-structure.sh
      ;;
    shell)
      step "the CDN publish script, against a CDN that only writes down its requests"
      scripts/test-publish-cdn.sh
      scripts/test-publish-cdn-tajweed.sh
      step "shellcheck over every shell script"
      if ! command -v shellcheck >/dev/null; then
        echo "skip shellcheck: not installed (brew install shellcheck); CI runs it"
      else
        # Every tracked *.sh file, and every tracked file without an extension whose
        # first line is a bash shebang.
        scripts=()
        while IFS= read -r f; do scripts+=("$f"); done < <(git ls-files '*.sh')
        while IFS= read -r f; do
          if [ -f "$f" ] && head -n 1 "$f" | grep -q '^#!.*bash'; then scripts+=("$f"); fi
        done < <(git ls-files | grep -v '\.[^/]*$')
        # bash 3.2 treats an empty array as unbound under set -u, so test the length first.
        if [ "${#scripts[@]}" -eq 0 ]; then
          echo "ok   shellcheck: 0 scripts"
        else
          shellcheck "${scripts[@]}"
          echo "ok   shellcheck: ${#scripts[@]} scripts, no findings"
        fi
      fi
      ;;
    web)
      step "wasm engine and the web tests without data"
      wasm
      if runs_gates "$@"; then
        echo "skip smoke.mjs and lite-passage.test.mjs here: gates runs them with data in this run"
      else
        node web/smoke.mjs
        node web/lite-passage.test.mjs
      fi
      node web/lite.test.mjs
      # The letter layer replay reads the synthetic fixtures in conformance/, so it needs no data.
      node web/letters.test.mjs
      # Colour and target strings (conformance/parsing.tsv) and the errors every wrapper shares.
      node web/parsing.test.mjs
      node web/core.test.mjs
      node web/grouping.test.mjs
      # The tajweed test colours the letter fixture with a scheme it writes itself, so it needs no
      # data; with dist/tajweed and dist/pages it also runs every published scheme on page 2.
      node web/tajweed.test.mjs
      node web/snippets.test.mjs
      node web/renderer.test.mjs
      # The example is plain JavaScript that no test loads, so parse it here. This is a
      # syntax check, not a typecheck; it catches the file being left unrunnable.
      node --check web/example/app.js
      echo "ok  web/example/app.js parses"
      ;;
    example)
      step "web example UI smoke test: open a page, click a word, highlight"
      wasm
      python3 web/example/build.py dev
      # Playwright and its browser are a download of about 150 MB, so a local run without
      # them skips with a hint. CI installs them and sets QVP_REQUIRE_DATA, so there it fails.
      if [ ! -d web/example/node_modules/playwright ]; then
        hint="Playwright is not installed; run (cd web/example && npm ci && npx playwright install chromium)"
        if [ -n "${QVP_REQUIRE_DATA:-}" ]; then echo "error: $hint" >&2; exit 1; fi
        echo "skip web example: $hint"
      else
        (cd web/example && node smoke.test.mjs)
      fi
      ;;
    *)
      echo "unknown check: $check (one of: ${ALL[*]})" >&2
      exit 2
      ;;
  esac
done

printf '\nall selected checks passed: %s\n' "$*"
