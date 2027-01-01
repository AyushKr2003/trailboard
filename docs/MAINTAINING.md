# Maintaining Trailboard

How the media engine is built, how releases are made and how CEF is updated.
Run the commands from the repository root. To work on the code, see
[CONTRIBUTING.md](../CONTRIBUTING.md).

## Building the media engine

The media engine is built on GitHub Actions from the orphan branch
[`cef-build`](https://github.com/AyushKr2003/trailboard/tree/cef-build):
`cef.conf` pins the CEF version and build flags, `scripts/build-cef.sh` does
the work. A hosted runner stops a job after 6 hours, so the compile runs as
a chain of up to eight jobs, each resuming from the last one's checkpoint.

- **Start a build:** push a change to `cef.conf`, `scripts/` or the
  workflows on `cef-build`, or run it by hand:
  `gh workflow run build.yml --ref cef-build`.
- **How long:** about 9–10 hours, in two jobs (the 156.0.26 build took
  5 h 10 min + 4 h 10 min). A stopped run can resume from its last
  checkpoint (kept 2 days): see the top of `.github/workflows/build.yml`.
- **The result:** a release tagged `cef-<version>-media` with the minimal
  distribution, its `.sha256` and `.sha1`, and `BUILD-INFO.txt` (flags,
  commit, run). Fetch it with `gh release download cef-<version>-media`.
- **Install it:** `scripts/install-cef.sh --codecs` for the pinned release,
  or `scripts/install-cef.sh --from cef_binary_…_linux64_minimal.tar.bz2`
  for one you built (checked against the `.sha256` beside it). For a new
  CEF version, update the pins in `scripts/install-cef.sh` and
  `packaging/arch/PKGBUILD` with the `cef` crate.

## Making a release

`.github/workflows/release.yml` builds and publishes releases; pushing to
the `release` branch starts it.

1. On `master`: bump `version` in `Cargo.toml` and `pkgver` in
   `packaging/arch/PKGBUILD`, and turn `CHANGELOG.md`'s `[Unreleased]`
   into `## [VERSION] - DATE` (with a new empty `[Unreleased]` above). The
   release notes are that section.
2. `git push origin master:release`.

The workflow builds on Ubuntu 22.04 (so the binary needs only glibc 2.35)
with the standard engine, runs clippy and the tests, packs the archive,
installs it with `install.sh` and loads a page under Xvfb, checks that it
starts on Debian, Ubuntu, Fedora, Arch and openSUSE, and then publishes
release `vVERSION` with `trailboard-VERSION-x86_64.tar.xz`, a fixed-name
copy (`trailboard-x86_64.tar.xz`, for `releases/latest/download/`),
`install.sh` and SHA-256 files. A version that is already released is
refused. *Actions → Release → Run workflow* is a dry run (the archive stays
a run artifact) unless *publish* is ticked.

## Updating CEF

Chromium ships security fixes every few weeks; an engine left behind
misses them. For each new CEF release that the `cef` crate supports:

1. **Bump the crate** in `crates/web/Cargo.toml`.
2. **Standard pins.** In `scripts/install-cef.sh` set `CEF_VERSION`,
   `STD_SHA1` and `STD_SHA256` (from CEF's build index), and in
   `packaging/arch/PKGBUILD` `_cef`, the top `_cefsha1` and the standard
   `_cefsha256`. In `scripts/install-cef.ps1`, the same version with the
   `windows64` checksums.
3. **Media build.** On `cef-build`, set `CEF_BRANCH`, `CEF_COMMIT` and
   `CEF_SHORT` in `cef.conf` and push; wait for the release
   `cef-<version>-media` (about 10 hours). Put its tag, `.sha1` and
   `.sha256` in `install-cef.sh` (`COD_TAG`, `COD_SHA1`, `COD_SHA256`) and
   the PKGBUILD's media branch.
4. **`cargo test`.** `engine_pins_agree` fails if the crate, the script
   and the PKGBUILD disagree on the version, the release tag or a checksum.
5. **Install** with `scripts/install-cef.sh --codecs --force` (and
   `--standard` into `~/.local/share/cef-standard` for bundles), then
   `cargo build`.
6. **Check it starts right.** `trailboard --version` names the new CEF and
   `media build`; the start log has no "installed CEF is older/newer"
   warning.
7. **Media check.** Serve the page from localhost (Widevine needs a real
   origin, not `file://`) and open it in a card:
   `python3 -m http.server -d scripts 8000` and
   `trailboard http://localhost:8000/media-check.html`. The card's title
   should end `media check: pass`: H.264, AAC, HEVC, VP9, AV1, Opus and MP3
   supported, a clear stream and a Widevine stream play. Widevine fails on
   a new profile's first start (Chromium fetches the module a few minutes
   in; it loads from the next start).
8. **Smoke test** a real site: a YouTube video with sound, `,,` to pause,
   `,f` full window.
9. Note the new engine in `CHANGELOG.md`, and make a release (above) so
   installed copies get it.
