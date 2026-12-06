<div align="center">

<img src="share/trailboard.svg" width="88" alt="Trailboard icon">

# Trailboard

### Browse on a board, not in tabs.

Pages are live cards on an infinite canvas. Click a link and it opens **beside** the page it came from,<br>
so every rabbit hole leaves a trail you can see, follow back, and pick up tomorrow.

![Linux](https://img.shields.io/badge/Linux-Wayland%20%26%20X11-1a1b26?style=flat-square&logo=linux&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-wgpu%20%2B%20Chromium-1a1b26?style=flat-square&logo=rust&logoColor=white)
![License](https://img.shields.io/badge/license-Apache--2.0-1a1b26?style=flat-square)

[Install](#install) · [How it works](#how-it-works) · [Keys](#keys-you-need) · [Guide](docs/GUIDE.md)

<br>

<img src="docs/images/board.png" alt="A Trailboard board: Turbofan opens Jet engine, which branches to Brayton cycle and Frank Whittle, all joined by trail lines">

<sub>One trail, four pages: Turbofan → Jet engine → Brayton cycle, with a branch to Frank Whittle.</sub>

</div>

<br>

## How it works

<table>
<tr>
<td width="33%" valign="top">

**1 · Open a page**

It lands on the board as a card: a real, live web page you can scroll, type in and click.

</td>
<td width="33%" valign="top">

**2 · Follow a link**

The new page opens next to its source, joined by a line. Your path stays on screen.

</td>
<td width="33%" valign="top">

**3 · Find your way back**

Zoom out to see the whole trail, or jump to any card from the palette or sidebar.

</td>
</tr>
</table>

## What's on the board

| | |
|---|---|
| **Trails** | Every link remembers where it came from. Name a trail, colour it, fold it into a stack, or join any card to it to make it a group. |
| **Live cards** | Each card is a full Chromium page. Pan, zoom, drag, resize. Off-screen cards sleep to save memory. |
| **Keyboard first** | `h j k l` between cards, `f` to follow links, `Ctrl+K` for everything else. |
| **Tidy & Fold** | One key lays a messy board out without overlaps; another folds a trail into a stack. |
| **Notes** | Markdown and sticky notes live beside your pages. Quote a selection into a note, save the board as Markdown. |
| **Spaces** | A separate board per topic, each with its own tint. Private spaces keep no history. |
| **Private by default** | Ads, trackers and cookie banners blocked with uBlock Origin's lists. Everything stays on your disk. |
| **Fits your desktop** | Follows your Omarchy theme and Hyprland's rounding live. |

<table>
<tr>
<td width="50%" valign="top">

**Find anything** · `Ctrl+K`

<img src="docs/images/palette.png" alt="The Ctrl+K palette searching for 'whittle'">

Cards, closed cards, history (by any word on the page), commands, other spaces.

</td>
<td width="50%" valign="top">

**See every trail** · `Ctrl+B`

<img src="docs/images/sidebar.png" alt="The trails sidebar listing a trail as a tree">

Each trail as a tree. Walk it with `j`/`k`, pin it, rename it.

</td>
</tr>
</table>

## Install

**Any Linux distro** (x86_64, glibc 2.35 or newer: Ubuntu 22.04+, Debian 12+, Fedora, Arch, openSUSE…). Prebuilt, no root, nothing to compile:

```sh
curl -fsSL https://github.com/AyushKr2003/trailboard/releases/latest/download/install.sh | bash
```

It installs the [latest release](https://github.com/AyushKr2003/trailboard/releases/latest) to `~/.local/opt/trailboard`, with a `trailboard` command in `~/.local/bin` and a launcher entry, and fetches the media engine (H.264, AAC and HEVC video, see below). Run it again to update. Options go after `bash -s --`: `--standard` keeps the standard engine, `--version 0.3.0` picks a release, `--uninstall` removes the app (your boards stay). Or download `trailboard-VERSION-x86_64.tar.xz` from the release, unpack it and run `./install.sh`, or `./trailboard` in that folder without installing.

**Arch / Omarchy, as a package**: builds from source, fetches the same media engine, installs to `/usr`.

```sh
git clone https://github.com/AyushKr2003/trailboard && cd trailboard/packaging/arch
makepkg -si                         # TRAILBOARD_CODECS=0 makepkg -si for the standard engine
```

**Your own archive**: `./scripts/install-cef.sh && ./scripts/bundle.sh` builds `target/bundle/trailboard-VERSION-x86_64.tar.xz` from the checkout.

<details>
<summary><b>Run from source</b> (for development)</summary>

Needs Rust, CMake, Ninja, curl and a Vulkan driver.

```sh
./scripts/install-cef.sh --codecs       # Chromium engine (CEF) into ~/.local/share/cef
cargo run --release -p trailboard -- https://en.wikipedia.org/wiki/Turbofan
```

`install-cef.sh` also writes the local `.cargo/config.toml` (CEF's path and
rpath) if you don't have one. Run it again with `--standard` or `--codecs`
to switch engines; `--help` lists the options. `trailboard --version` says
which one is installed (`standard build` or `media build`).

`cargo test` and `cargo clippy` must pass before a change goes in.

</details>

<details>
<summary><b>Sandbox says "off"?</b></summary>

On kernels without unprivileged user namespaces (e.g. linux-hardened), Chromium needs its
setuid `chrome-sandbox` helper. The Arch package installs it; for the archive, see the
[guide](docs/GUIDE.md#running-it).

</details>

<details>
<summary><b>Videos stuck at 0:00?</b> (H.264 and AAC)</summary>

CEF's standard download can't play H.264 or AAC, the formats most video outside
YouTube uses (Twitch, X, Reddit, plain `.mp4` links), because they are
patent-licensed. Two engines are on offer:

| | Standard | Media (`--codecs`; the installer's and Arch package's default) |
|---|---|---|
| Source | CEF's own download | The same CEF version built by this repo with the codecs on ([release](https://github.com/AyushKr2003/trailboard/releases/tag/cef-156.0.26-media)) |
| Plays | VP9, AV1, Opus, MP3 | Those, plus H.264, AAC and HEVC (HEVC through the GPU, VA-API) |
| Use | Anything, including redistribution (the release archive carries it) | Your own machine: fetched there by `install.sh` or the package, never shipped inside an archive |

Both are pinned and checked by SHA-256. DRM video (Widevine: Netflix-style
sites) plays in neither yet.

</details>

<details>
<summary><b>Building the media engine</b></summary>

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

</details>

<details>
<summary><b>Making a release</b></summary>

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

</details>

<details>
<summary><b>Updating CEF</b></summary>

Chromium ships security fixes every few weeks; an engine left behind
misses them. For each new CEF release that the `cef` crate supports:

1. **Bump the crate** in `crates/web/Cargo.toml`.
2. **Standard pins.** In `scripts/install-cef.sh` set `CEF_VERSION`,
   `STD_SHA1` and `STD_SHA256` (from CEF's build index), and in
   `packaging/arch/PKGBUILD` `_cef`, the top `_cefsha1` and the standard
   `_cefsha256`.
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

</details>

## Keys you need

| Key | Does |
|---|---|
| `Ctrl+K` | Find a card, a page, a command |
| `Ctrl+L` · `Ctrl+T` | Address bar · new card |
| `Shift+Enter` | Open what you typed **beside** the current card |
| `h` `j` `k` `l` | Move between cards |
| `Enter` · `Esc` | Type in the page · back to the board |
| `f` | Follow a link by keyboard |
| `Shift+Z` | Solo: the page fills the window |
| `Ctrl+B` · `T` · `S` | Trails sidebar · Tidy · Fold a trail |
| `A` · `Shift+A` | Join a card to a trail (by its letters) · cut it out |
| `gl` | Link a card to a card of another trail, keeping both trails |
| `b` · `:save-page` | Open a saved page · save this one |
| `td` · `tj` · `:set` | Dark pages · JavaScript for this site · any setting by name |
| `]]` · `gu` · `Ctrl+A` | Next page · up the address · the address's last number up |
| `N` | New note |
| `F1` · `:keys` | Every shortcut |

The rest (settings, downloads, history, blocking, where your data lives) is in the **[guide](docs/GUIDE.md)**.

## Your data

Boards, history and the browser profile live in `~/.local/share/trailboard/`.
No account, no sync, no telemetry.

## More

[Guide](docs/GUIDE.md) · [Roadmap](docs/PLAN.md) · [Ideas](docs/PLAN.md#8-future-ideas) · [Design rules](docs/DESIGN.md) · [Changelog](CHANGELOG.md)

<br>

<div align="center">
<sub>Apache-2.0 · Inspired by <a href="https://marble.surf">Marble</a>.</sub>
</div>
