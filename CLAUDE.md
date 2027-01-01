# Trailboard: agent instructions

A Linux canvas browser (Rust + winit + wgpu + CEF). Pages are live cards on an
infinite board; links open beside their source. Read [README.md](README.md) and [docs/GUIDE.md](docs/GUIDE.md) for
use, [docs/PLAN.md](docs/PLAN.md) for milestones and status, and
its §7 (known bugs) and §8 (later ideas).
Interface rules (colour levels, text strengths, type scale, icons) are in
[docs/DESIGN.md](docs/DESIGN.md): use `ui/theme.rs` tokens and `ui/chrome.rs`
helpers, never ad-hoc colours or sizes.

## Clean-room rule

Trailboard is our own design and code. Never copy another app's code, art,
icons, names, prompts or server APIs into this repo, and don't name other
browsers in the docs.

## Layout and boundaries

| Crate | Owns | Must not depend on |
|---|---|---|
| `scene` | board model, camera, placement | GPU, CEF, winit |
| `storage` | on-disk formats (atomic writes) | GPU, CEF, winit |
| `web` | CEF lifecycle, pages, input forwarding, `WebEvent`s | winit, wgpu |
| `compositor` | wgpu rendering, text | CEF |
| `app` | window, input mapping, UI state, main loop | — |

Inside the crates, code is grouped by feature; put new code beside its
neighbours, and keep each folder to one area.

- `app/src/`: `app/` is the core (`mod.rs` holds `App`; setup, persistence,
  window and page events, input routing, typing, drawing). Each feature
  folder holds that area's `impl App` methods, its state types and its
  widgets: `board/` (cards, camera, arrange, background, spaces),
  `trails/` (joins, sidebar, panel), `keyboard/` (keymap, user keys, link
  hints, jumps, scroll sections, page nav, key sheet), `page/` (editing and
  clipboard, find/zoom, dialogs, file chooser, permissions, cookies,
  inspector, downloads), `ui/` (chrome, theme, icons, HUD, menus, omnibox,
  palette, messages), `builtin/` (the app's own HTML pages), `system/`
  (desktop, config file watching, launch, crash, filter lists), `dev/` (script runner, perf).
  `App`'s fields and methods are `pub(crate)`; imports are explicit, no
  `use super::*` outside tests.
- `scene/src/`: `board/`, `trails/`, `input/`, `pages/`, `prefs/`; `lib.rs`
  re-exports every module, so paths stay `scene::keys`, `scene::tidy`….
- `web/src/`: `engine/` (CEF start, pump, handlers, shared state, frames,
  popups, keys, sandbox), `page/` (`Page` and per-page features),
  `blocking/` (filter, cosmetic, consent, stand-ins), `events.rs`,
  `prefs.rs`; `lib.rs` re-exports, so paths stay `web::Page`, `web::caret`….
- `compositor/src/`: `layer.rs` (what the app hands over), `damage.rs`
  (partial-frame maths), `renderer.rs`.
- `storage/src/`: flat, one file per on-disk format.

- CEF runs on the main thread with `external_message_pump`; use `Rc`/`RefCell`, not locks.
  The exception is request blocking (`web::shield`), called on Chromium's IO
  thread: it uses locks and atomics, and must never touch a page's `Rc` state.
- CEF → app communication goes through `web::drain_events()`; don't call app code from CEF callbacks.
- Upload page textures only when `PaintFrame::serial` changes.
- Where systems differ, split by module (`sandbox/`, `system/desktop/`) or by
  a pair of `cfg` functions with one signature, not by `cfg` inside callers.
  Folders come from `storage::dirs`, never `$HOME` or `XDG_*` directly.
- Persisted formats carry a `version`; add migrations instead of breaking old files.
- Put pure logic (layout, placement, Tidy, search ranking) in `scene`/`storage` with unit tests.

## Build, run, test

Prereqs: CEF at `~/.local/share/cef` (`scripts/install-cef.sh`) and a local,
uncommitted `.cargo/config.toml` that sets `CEF_PATH` and an rpath (see README).

```sh
cargo build                     # debug
cargo run -p trailboard -- URL  # run
cargo test                      # unit tests
cargo clippy                    # must be warning-free
```

End-to-end: `TRAILBOARD_SCRIPT=file XDG_DATA_HOME=/tmp/x/data XDG_CONFIG_HOME=/tmp/x/config cargo run -p trailboard -- URL`.
The script commands live in `crates/app/src/dev/script.rs`. Isolate both `XDG_DATA_HOME` and
`XDG_CONFIG_HOME` (`config.toml`, which the app writes)
so tests never touch the user's real board or settings.

On this Hyprland 0.57 machine, `ydotool` doesn't reach windows and `wtype` remaps
keycodes. Prefer the script runner. Move the pointer with
`hyprctl dispatch 'hl.dsp.cursor.move({x=…, y=…})'`; screenshot a window with
`grim -g "X,Y WxH"` using geometry from `hyprctl clients -j`.

Kill the app with `pkill -x trailboard`, never `pkill -f`, which matches your own shell.

## Branches and GitHub Pages

- `master`: the app. `release`: pushing to it publishes a release.
- `windows`: the app with the Windows port under way (PLAN.md M17), from
  `master`; pushing to it builds the Windows zip and runs it.
- `cef-build`, `bench`, `website`: orphan branches with their own tools and CI
  (the media engine build, the benchmark, the website).
- GitHub Pages (<https://ayushkr2003.github.io/trailboard/>) serves only the
  website, from the `website` branch (`site/`, deployed by its
  `.github/workflows/pages.yml`). No other branch or workflow may deploy to
  Pages or upload a Pages artifact; the github-pages environment allows only
  `website`. Benchmark results go to the run summary and the `bench` branch.

## Machine constraints

- 7.6 GB RAM, Intel iGPU, and `/tmp` is a RAM-backed tmpfs. Keep large files
  (builds, CEF, analysis data) on disk under `~/.cache` or the repo's `target/`.
- Each card is a full Chromium renderer; keep test boards small.
- Use `pkexec` for root, never `sudo`.

## Starting a session

1. Read `docs/PLAN.md` (section 6 "Handoff" and the status marks) and the
   Unreleased part of `CHANGELOG.md`; run `git status`, `cargo build`, `cargo test`.
   If something is broken, fixing it is the task.
2. Take the Handoff's "Next up", else the first ⬜/🟡 item in milestone order.
   Do one coherent item per session; decide open questions sensibly and record
   them in `docs/PLAN.md`. Ask only when it's genuinely the owner's call.
3. When done, rewrite the Handoff (date, done, next up, notes) and end with a
   short summary: what changed, how it was verified, what wasn't, what's next.

## Workflow

- Done means: `cargo test` green, `cargo clippy` clean, a scripted e2e run for
  behaviour changes, and a screenshot check for visual changes.
- Update `CHANGELOG.md` (Unreleased) and the status marks in `docs/PLAN.md` with every change.
- Conventional Commit subjects. Commit or push only when the user asks.
- Never add Claude as co-author or any "Generated with" line to commits or PRs.
