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

## What version 1.0 covers

From 1.0, an app can take any later 1.x version with no change to its code. The promise
covers:

- the C header, `qvp.h`: symbols, struct layouts and constants. An option struct, one that
  starts with `struct_size`, can gain a field at its end (`API-DESIGN.md`)
- the documented API of the five wrappers
- page data: a 1.x engine reads each page, atlas, ornament set, letter layer and tajweed
  scheme that a 1.0 engine reads
- the documented API of the lite decoder and of its passage module

It does not cover:

- the other direction of page data. A data release that is newer than the engine can fail to
  load. Its release notes name the engine that it needs
- the Rust API of the `qvp-*` crates. An enum or a struct there can gain a member in a minor
  version. An app that uses a crate directly pins its minor version, for example `~1.2`. The
  crates name each other with an exact version (`=X.Y.Z`), so one release is never built
  with a newer one of another
- the exact pixels, and the exact position of a word after a layout. A fix can move them
- the examples, the showcase and the scripts

A name that changes in 1.x keeps its old form as a deprecated alias. The alias stays for at
least one minor version, and only a major version removes it.

### Before 1.0.0

1.0.0 has no release candidate. Release it when each condition is true, on any date:

1. Each breaking change that is planned for 1.0 is merged: the C ABI and the public names.
2. A review of each public name against `NAMING.md` is complete. Each name that the review
   marks is renamed, or kept by a decision of the owner.
3. Each build and test job of `.github/workflows` is green on the release commit, for Rust,
   the web, Android, iOS, Flutter and React Native.
4. The example app of each platform draws, lays out and hit-tests the released page data, on
   a device or a simulator.
5. No open issue describes a difference between two wrappers.

## Two things, two tag families

- `vX.Y.Z` releases the code: every package at once.
- `data-vX.Y.Z` releases the page data. The data has its own cadence and its own
  provenance (`VERSION.json` in the tarball). The first data release used the tag `v0.1.0`
  before the two families existed. It is the only exception.

A wrapper declares the page format version it reads (`qvp_format_version()`), so an app
with old data keeps working after an engine update.

The ornament set has its own rule. The first four bytes of `ornaments.qvo` name its format.
The engine now reads `QVO2` alone and refuses `QVO1`, so an app that comes from 0.12.0 or
older updates the engine and the set together.

From 1.0, each 1.x engine reads `QVO2`. A new format is a minor version only when the engine
reads the new one and `QVO2`. An engine that stops reading `QVO2` is a major version. An
older 1.x engine does not have to read a newer set. It refuses a new format, and also a
`QVO2` set that holds a kind of ornament that it does not know.

When the format or the kinds change:

1. Publish the data release with the new set before the engine release that reads it.
2. Add a row to the table in `docs/guides/ornaments.md`, "Which engine reads which set".
3. Start the changelog section of the engine release with the file that an app must take.

## Changelogs

`CHANGELOG.md` at the root follows Keep a Changelog, one section per `vX.Y.Z`, with a
per-package subsection when a package has something of its own to say. Each SDK package
also carries a `CHANGELOG.md` because its registry requires one. Copy those entries
from the root file. Do not write them separately.

## How it is checked

`scripts/check-versions.sh` in the `standards` CI job; `release.yml` refuses a tag whose
version does not match `Cargo.toml`.
