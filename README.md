<div align="center">

<img src="share/trailboard.svg" width="88" alt="Trailboard icon">

# Trailboard

### Browse on a board, not in tabs.

Pages are live cards on an infinite canvas. Click a link and it opens **beside** the page it came from,<br>
so every rabbit hole leaves a trail you can see, follow back, and pick up tomorrow.

![Linux](https://img.shields.io/badge/Linux-Wayland%20%26%20X11-1a1b26?style=flat-square&logo=linux&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-wgpu%20%2B%20Chromium-1a1b26?style=flat-square&logo=rust&logoColor=white)
![License](https://img.shields.io/badge/license-Apache--2.0-1a1b26?style=flat-square)

**[Website and live demo](https://ayushkr2003.github.io/trailboard/)**

[Install](#install) · [How it works](#how-it-works) · [Keys](#keys-you-need) · [Guide](docs/GUIDE.md) · [Contribute](#contributing)

<br>

<img src="docs/images/demo.webp" alt="Demo: pages open beside each other on a board, fold into a stack, and are found again by search">

<sub>Open pages side by side, fold the trail, find a page, fill the window.</sub>

<br><br>

<img src="docs/images/board.png" alt="A Trailboard board: Linux opens Rust, which branches to Web browser and Browser engine, all joined by trail lines">

<sub>One trail, four pages: Linux → Rust → Web browser, with a branch to Browser engine.</sub>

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

<img src="docs/images/palette.png" alt="The Ctrl+K palette searching for 'browser'">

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

Both are pinned and checked by SHA-256. DRM video (Widevine) plays only in
the media build, at the software level Linux gets, so some services limit it
to below HD or refuse it.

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

Settings, colours and your own keys can also be edited by hand, in
`~/.config/trailboard/config.toml`: `:config` opens it, and saving applies
it. Every key is in the [guide](docs/GUIDE.md#the-config-file).

## Your data

Boards, history and the browser profile live in `~/.local/share/trailboard/`.
No account, no sync, no telemetry.

## Contributing

Bug reports, ideas and pull requests are welcome. The board model, storage
and rendering crates build and test **without Chromium**, so you can start with:

```sh
cargo test -p scene -p storage -p compositor
```

[CONTRIBUTING.md](CONTRIBUTING.md) explains the setup, and
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) shows where things live. Look for
[good first issues](https://github.com/AyushKr2003/trailboard/labels/good%20first%20issue),
or ask in [Discussions](https://github.com/AyushKr2003/trailboard/discussions).

## More

[Guide](docs/GUIDE.md) · [Roadmap](docs/PLAN.md) · [Ideas](docs/PLAN.md#8-future-ideas) · [Design rules](docs/DESIGN.md) · [Architecture](docs/ARCHITECTURE.md) · [Maintaining](docs/MAINTAINING.md) · [Changelog](CHANGELOG.md)

<br>

<div align="center">
<sub>Apache-2.0 · Inspired by <a href="https://marble.surf">Marble</a>.</sub>
</div>
