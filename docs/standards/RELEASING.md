# Releasing

## A code release (`vX.Y.Z`)

Before step 1, after the last change to any page data, run
`scripts/zoom-tables.sh <1441 pages> <1405 pages>` and commit the two tables it writes.

The `device` job of `android.yml` covers `QvpPageView` on an emulator, in
`QvpPageViewCheckTest`: the page label that the view gives to accessibility services, in English
and Arabic, with an app's own `contentDescription` kept; the selection band under a long press,
moved by `page.select` and removed by `clearSelection`; and a decorated opening frame added after
another page wore its border. Look at the three frames that the job keeps in its artifact
(`page-042-dressed.png`, `page-042-band.png`, `page-001-opening.png`).

The tests do not hear TalkBack. To hear it read the page label on a device is an extra manual
check.

1. On a release branch, run `scripts/set-version.sh X.Y.Z`, move the `Unreleased` section of
   `CHANGELOG.md` under the new version, and copy per-package entries into each package's
   changelog. Push the branch and open one PR.
2. When the code is final, run `scripts/prepare-ios-release.sh X.Y.Z` on the release branch.
   It starts `prepare-ios-release.yml` and waits for it. On a macOS runner, the workflow
   builds the XCFramework with the commands `ios.yml` runs and runs the Swift tests. Then it
   pushes one commit to the release branch. That commit sets the URL, the checksum and the
   build commit in the root `Package.swift`. Then it attaches the zip and its checksum to
   the draft release `vX.Y.Z`. Last, it starts `ci.yml` for the new commit. The script
   then pulls that commit, also after a failed run. No release artifact is built on a
   developer's machine.
3. Review the PR, merge it, then `git tag vX.Y.Z && git push --tags` on the merged commit.
   If the engine sources change after step 2, run step 2 again. `release.yml` refuses a
   tag whose engine sources differ from the build commit.
4. `release.yml` runs `scripts/check.sh` in full, verifies the prepared Apple binary, builds
   the other release artifacts, and publishes:
   - npm: `@quran.ws/engine`, `@quran.ws/qvp-react-native`
   - crates.io: `qvp-format`, `qvp-core`, `qvp-convert`, `qvp-ffi`
   - Maven Central: `ws.quran:qvp-android`
   - pub.dev: `qvp_flutter`
   - the Android AAR, XCFramework zip, and their checksums as release assets. `Package.swift`
     points at the prepared XCFramework URL and checksum
   The release notes are the changelog section.

   The `react-native` job publishes `@quran.ws/qvp-react-native` alone, after the `maven`
   job. Its iOS pod downloads the XCFramework from the GitHub release, so the job also waits
   until the `publish` job has made the release public. Its `prepack` script copies QvpKit's sources and the
   XCFramework URL and checksum from `Package.swift` into the package. The package takes `ws.quran:qvp-android` from Maven Central at its own version, so
   npm must not hold the package before Maven Central serves the library. The job asks
   Maven Central for the version's POM every 60 seconds, for up to 60 minutes, because the
   sync after the `maven` job often takes 10 to 30 minutes. Then it compiles the Android
   module against that library with `-PqvpFromMaven`, and only then publishes to npm. The
   other registries do not wait for it. A Maven failure stops only this job.
5. Nobody publishes by hand. If a step fails, fix and re-run the workflow for the same
   tag. The workflow skips and reports any registry that refuses the same version twice.
6. When every registry serves the version, update the `quran-engine` skill in
   `quran-ws/qurantech-skill`: the version numbers, the page data version and the new calls.
   Run each code example that changed. Coding agents copy these examples.

SwiftPM reads the XCFramework URL and checksum from the commit that the tag points at. For
this reason the XCFramework is built before the tag, and the commit that sets the checksum
is part of the release PR. `scripts/package-ios.sh` writes the zip with sorted entries, one
fixed date and fixed file modes. The same XCFramework files then give the same checksum.
To repeat step 2, run the script again. The new run builds the current branch head, pushes a
new commit and replaces the assets of the draft release. The workflow refuses a run whose
commit is no longer the branch head. "Re-run jobs" therefore fails after the run pushed its
commit or after any other push. A push made with the workflow token does not start other
workflows, so `prepare-ios-release.yml` starts `ci.yml` for its commit. The required checks
of the PR then report on that commit.

crates.io, npm and pub.dev use GitHub trusted publishing with short-lived OpenID Connect
tokens. Each crate and each npm package trusts `.github/workflows/release.yml` of this
repository. The pub.dev package trusts this repository and the `v{{version}}` tag pattern.
None of the three needs a repository secret. The crates.io, npm and pub.dev steps are safe
to rerun for the same tag. If Maven Central does not serve the library within 60 minutes,
rerun the `react-native` job when it does.

A registry failure keeps the workflow red, but does not block verified Wasm, Apple and Android
artifacts from reaching the CDN. CDN publishing verifies and skips an identical artifact family
on a retry.

Maven Central requires the `ws.quran` namespace to be verified in the Central Portal and four
repository secrets: a Central Portal user token (a username and a password), and a signing
key with its password. The signing key is an ASCII-armored private PGP key whose public key is available from a key server.
The release key fingerprint is `5215 4C15 0932 3295 218D C5A3 C51E AFC2 1281 52F4`; it expires
on 2029-09-13 and must be replaced in GitHub before then.

## A data release (`data-vX.Y.Z`)

1. `scripts/sync-test-data.sh` fetches the `quran-svg-elements` bundle (`pages/`, `index/`); note its tag.
2. `QVP_TEST_ALL=1 cargo test -p qvp-convert --release --test identity`: all 604 pages
   must pass the pixel gate.
3. `cargo run -p qvp-convert --release -- batch pages dist/pages`; this also writes the
   individual and combined QVP and SVG surah names, WOFF2 font, CSS and metadata map.
   The pages of `hafs-kfgqpc-1405` also take `--mark-hands` and their list
   ([how the page data is made](../internals/page-data.md#the-steps)).
   For a release with letter layers, fetch with `QVP_SYNC=letters`, run
   `cargo run -p qvp-convert --release -- letters pages-letters pages dist/letters`, and run
   the `letters` and `letters_engine` tests with `QVP_TEST_ALL=1`. The packaging script then
   adds the 604 layers.
4. `scripts/package-data.sh X.Y.Z`: writes `VERSION.json` (data version, source bundle
   version, engine commit, format version, page and surah-name counts, and SHA-256 digests
   of every generated page, atlas and surah-name asset), the upstream rights notice,
   and `dist/quran-engine-pages-hafs-kfgqpc-1441.tar.gz` with its `.sha256`. For a release with an
   ornament set, build the set first, from a checkout of quran-assets:
   `cargo run -p qvp-convert --release -- ornaments <checkout> dist/pages/ornaments.qvo --redistributable`.
   Then set `QVP_ASSETS_COMMIT` to the commit of the checkout. With that variable set,
   `scripts/sync-test-data.sh` builds the same set too. The packaging script refuses a set that
   has an ornament whose licence is not confirmed. In step 6, upload the same file as a separate
   asset beside the tarball, for users who fetch the set on its own.
   The decorated frames of pages 1 and 2 are one file a style, built from the same checkout:
   `cargo run -p qvp-convert --release -- ornaments <checkout> dist/opening/opening-<style>.qvo --opening --style <style>`,
   for each style under `assets/opening-frames/`. Add `--redistributable`; the packaging script
   refuses a drawing whose licence is not confirmed. It puts the files in `opening/` of the
   tarball.
   To test them, put `ornaments.qvo` and the opening files in one directory and run
   `QVP_OPENING_DIR=<directory> cargo test -p qvp-core --release --test opening`.
   The mushaf of 1405 AH is a second tarball of the same release. Build its pages and letter
   layers with the same two commands into `dist/hafs-kfgqpc-1405/pages` and `dist/hafs-kfgqpc-1405/letters`,
   write the quran-svg-elements release of its archives to `dist/hafs-kfgqpc-1405/source.tag`, and run
   `scripts/package-data.sh X.Y.Z hafs-kfgqpc-1405`. Attach both tarballs and both checksums in step 6.
5. With an ornament set, package the small ornament files too:
   `QVP_ASSETS_COMMIT=<commit> scripts/package-ornaments.sh X.Y.Z <checkout>`. It writes
   `dist/ornaments/` and `dist/quran-engine-ornaments.tar.gz` with its `.sha256`. Check that they
   draw what the whole set draws:
   `QVP_ORNAMENT_FILES=$PWD/dist/ornaments cargo test -p qvp-core --release --test small_files`.
6. `gh release create data-vX.Y.Z` with the tarballs, the checksums, a sample page and, when
   there is one, `dist/pages/ornaments.qvo`.
   `publish-cdn.yml` mirrors each mushaf to `cdn.quran.ws/qvp/<version>/<mushaf>/`, immutable. If its last
   step fails, read `docs/internals/publishing-data.md` first: the files can all be in place.

### The full-total run

Run this before every data release, on the committed code and on the data that the release is
built from. A pull request reads 8 pages only, so it does not replace this run.

```bash
scripts/check-data-release.sh <1441 data dir> <1405 data dir>
```

Each data dir holds `pages/`, `index/` and `pages-letters/`. The script runs `identity`,
`letters` and `letters_engine` with `QVP_TEST_ALL=1` for both mushafs, in at most 6 GB. It takes
about 10 minutes plus the build. When a total differs, find the cause before you change the
constant. A new total goes in its own commit, with the reason.

When the SVG outlines changed, add `--spurs`. It takes about an hour more and lists the spurs
that the letter cut made, in `target/data-release/spurs-<mushaf>.tsv`. Read the list and compare
it with the one of the release before.

A published data version is never rewritten. Cut a new one.

## The demo site (engine.quran.ws)

A release does not update the demo site by itself, and a push does not either: `showcase.yml`
runs by hand only (`workflow_dispatch`), until the owner approves the new site. It reads the data
release `data-v1.1.0`, so run it after that release is public. It builds the image of the site:
the demo and the pages under `/docs/`. The site changes when its `image:` line changes in the
infrastructure repository (`INFRA_REPO` in the workflow).

- With the repository secret `INFRA_REPO_PAT`, the workflow opens the pull request for that line.
- Without the secret, the run is green all the same. It prints a notice with the name of the new
  image, and the site keeps the old one. Open the pull request for that line by hand.

After the deployment, open the site and look at the page. A green run does not show that the site
changed.

## Before either

`scripts/check.sh` green locally, `CHANGELOG.md` has the section, no open issue carries the
`release-blocker` label.

## How it is checked

`release.yml` is the only publisher and refuses a tag that does not match `Cargo.toml`.
`publish-cdn.yml` refuses an existing prefix.

`prepare-ios-release.yml` refuses `main`, a version that does not match `Cargo.toml`, an
existing tag and a published release. Before it publishes the XCFramework, the
`xcframework` job of `release.yml` checks these conditions:

- the checksum in `Package.swift`, the checksum asset and the SHA-256 of the zip are equal
- the URL in `Package.swift` names the tag
- the zip is a valid archive
- `crates/`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `scripts/build-engine-ios.sh`
  and `scripts/package-ios.sh` at the tag are equal to those at the build commit that
  `Package.swift` records
