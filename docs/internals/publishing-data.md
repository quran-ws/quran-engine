# Publishing to the CDN

The GitHub release is the canonical artefact. The CDN is a mirror of it, built from the
signed tarball, never from a working tree:

```
scripts/publish-cdn.sh v1.0.0 --from-release --mushaf hafs-kfgqpc-1441   # verify sha256, extract, stage, upload
scripts/publish-cdn.sh v1.0.0 --from-release --mushaf hafs-kfgqpc-1405
scripts/publish-cdn.sh v1.0.0 --from-release --stage-only             # stage, upload nothing
scripts/publish-cdn.sh v1.1.0 --from-release --ornaments              # the small ornament files
```

`.github/workflows/publish-cdn.yml` runs the first form, and the last one when the release has
`quran-engine-ornaments.tar.gz`, when a release is published, then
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
