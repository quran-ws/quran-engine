# Versioning

## One version

The engine and every SDK share one version, `X.Y.Z`, whose source of truth is
`[workspace.package] version` in `Cargo.toml`. `scripts/set-version.sh X.Y.Z` stamps it into:

- the root `package.json` (`@quran.ws/engine`)
- `packages/react-native/qvp-react-native/package.json`
- `packages/flutter/qvp_flutter/pubspec.yaml`, its `android/build.gradle` and its two
  podspecs (`ios/qvp_flutter.podspec`, `macos/qvp_flutter.podspec`)
- the XCFramework release URL in `Package.swift`
- the default `qvpVersion` in `packages/android/build.gradle.kts`, which `-PqvpVersion`
  overrides at publish time
- `CFBundleShortVersionString` in `packages/ios/example/project.yml`, from which xcodegen
  writes the example's `Info.plist`

`scripts/check-versions.sh` fails when any of them differ. A wrapper with no changes still
takes the new number: its version means "binds header version X.Y.Z".

## What bumps what

| change | bump |
|---|---|
| a symbol added to the header | minor |
| a symbol renamed or removed | major (pre-1.0: minor, no alias) |
| behaviour change with no header change | minor |
| a fix | patch |

## Two things, two tag families

- `vX.Y.Z` releases the code: every package at once.
- `data-vX.Y.Z` releases the page data. The data has its own cadence and its own
  provenance (`VERSION.json` in the tarball). The first data release used the tag `v0.1.0`
  before the two families existed. It is the only exception.

A wrapper declares the page format version it reads (`qvp_format_version()`), so an app
with old data keeps working after an engine update.

The ornament set is the exception. The first four bytes of `ornaments.qvo` name its format
(`QVO2`), and an engine reads one format only, so an app must update the engine and the set
together. When that format changes:

1. Publish the data release with the new set before the engine release that reads it.
2. Add a row to the table in `docs/DATA.md`, "Which engine reads which set".
3. Start the changelog section of the engine release with the file that an app must take.

## Changelogs

`CHANGELOG.md` at the root follows Keep a Changelog, one section per `vX.Y.Z`, with a
per-package subsection when a package has something of its own to say. Each SDK package
also carries a `CHANGELOG.md` because its registry requires one. Copy those entries
from the root file. Do not write them separately.

## How it is checked

`scripts/check-versions.sh` in the `standards` CI job; `release.yml` refuses a tag whose
version does not match `Cargo.toml`.
