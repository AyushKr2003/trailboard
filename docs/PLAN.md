# Trailboard: plan

Trailboard is a canvas browser for Linux. Web pages are live cards on an
infinite board; a clicked link opens as a new card beside its source, joined
by a trail edge. Every algorithm (Tidy, placement, Fold) is our own design.

Status: ✅ done · 🟡 partial · ⬜ not started · ⏸ on hold for the owner

This file is kept short. The full decision logs (every rule, number and
verification note) are in git; read them before changing an older
feature's behaviour:

- M1–M11: `git show 74e0f01:docs/PLAN.md`
- M12–M16b, the old Handoffs and bench notes: `git show 6fd1160:docs/PLAN.md`
- Old changelog, bugs and ideas files: `git show f554118:CHANGELOG.md`,
  `…:docs/FUTURE.md`; M16's performance bugs: `git show 6fd1160:docs/BUGS.md`

---

## 1. Goals and non-goals

- **Goals:** a native Linux app (Wayland first, X11 too), canvas-first; fast
  and memory-aware on ordinary laptops (7.6 GB RAM, Intel iGPU); local-first
  (board, history, search on disk, no account); private by default (ads,
  trackers, cookie banners blocked); fully usable from the keyboard.
- **Non-goals:** another app's look, branding, server or paid features; sync,
  accounts, payments, telemetry; macOS for now. Windows is M17, after
  Linux; Linux stays the first platform.

## 2. Architecture

```
app (trailboard)  winit window · input · omnibox · chrome UI · main loop
  ├─ compositor   wgpu renderer · grid · cards · shadows · edges · text
  ├─ web          CEF off-screen browsers · paint buffers · input · events
  ├─ storage      on-disk formats (atomic, versioned)
  └─ scene        pure model and logic (no GPU/CEF/winit), unit-tested
```

- CEF runs on the main thread (`external_message_pump`), `Rc`/`RefCell`;
  CEF → app only through `web::drain_events()`.
- Each card owns a windowless Chromium; frames are uploaded only when the
  paint serial changes; off-screen cards are hidden, beyond the live cap
  asleep (cards playing media or kept awake sit outside the cap).
- Page scripts talk back through console messages with a private prefix
  (`web::links`, `web::text`, `web::scroll`, `web::focus`…); the app only
  trusts the answer from the card it asked.

## 3. Milestones

### Done

| | Milestone | What it gave |
|---|---|---|
| ✅ | M1 Skeleton | Window, wgpu surface, dot grid, camera pan/zoom/fit |
| ✅ | M2 Live page cards | CEF off-screen pages as cards, input forwarding, IME, popups, context menu, live-browser cap, undo/redo |
| ✅ | M3 Many cards and trails | Links open beside their source, trail edges, placement, screen-shaped cards |
| ✅ | M4 Persistence and spaces | Board JSON with autosave and migrations, profile on disk, several spaces |
| ✅ | M5 Board tools | Solo, Tidy, Fold, trail steps, trail names/colours, notes, sticky notes, Save as Markdown |
| ✅ | M6 Chrome UI | Sidebar, Ctrl+K palette, find, page zoom, keyboard-driven board, link hints, shortcut sheet, Omarchy look, settings, start page, downloads |
| ✅ | M7 History and search | `page-text.db` (FTS5), thumbnails, history view, private spaces, recently closed |
| ✅ | M8 Privacy | Adblock lists, cosmetic filtering, cookie-banner reject, YouTube ads, per-site toggle, browsing settings |
| ✅ | M9 Packaging | Bundle script, `--version`, crash reports, PKGBUILD, Chromium sandbox, first-run welcome, prebuilt releases (`release` branch → GitHub release, `install.sh`) |
| ✅ | M11 Premium look | Corners setting, cards as sheets, board backgrounds, sidebar, command bar, motion, empty board, review pass |
| ✅ | M12 Keyboard first | Vim-like modes, page keys, scroll sections, command line, cards as tabs, search keywords, jumps/marks/saved pages, user key file, caret/visual mode, dialogs and fields, `:messages`, the mode shown by ring and window title |
| ✅ | M13 Full media support | Our own media CEF (release `cef-156.0.26-media`, `install-cef.sh --codecs`): H.264, AAC, HEVC through VA-API; media controls (`,` keys, `:media`); page full screen as Solo; Widevine (software level) |
| ✅ | M15 Custom trails | Join any card to any trail and cut one out: a named, coloured trail is a group of any cards |
| ✅ | M16 Lighter and quieter | Wait-not-poll main loop, partial frames, depth-tested drawing, 1:1 page copies at exact raster scale, wgpu memory in small blocks, Vulkan first, `malloc_trim` when quiet |
| ✅ | M16b Benchmark in CI | Orphan `bench` branch: every push to `master` measures Trailboard against reference browsers; results, a table in each run's summary and a regression check (the Pages chart was dropped 2026-11-29: Pages now serves the website) |

**Where M16 ended** (closed by the owner, 2026-11-29; CI, Trailboard ÷
Chrome in the same job): idle 0.9 % vs 0.6 %, still 0.2 % vs 0.3 %;
video 3.0–3.4× on software rendering (~1.6× on a real iGPU); pan
332 % → 150–176 % at 63 fps; idle memory 555 MB vs 465. Ideas not
taken: dmabuf paint (`cef`'s `accelerated_osr`), upload inside
`on_paint`, no canvas for full frames in motion, a 30 fps cap on a CPU
adapter, swapchain latency 2 → 1.

**How to bench:** push to a branch (not `master`, which starts the full
~1 h run), then `gh workflow run bench.yml --ref bench -f ref=<branch>
-f cases=<cases> -f only=trailboard,chrome -f runs=3 -f save=false`. One
run at a time (a second cancels the first). Jobs land on different CPUs:
compare Trailboard with Chrome in the same job, never across jobs.
`TRAILBOARD_PERF` logs frame and `mem:` lines.

### Not done

| | Milestone | What it gives |
|---|---|---|
| ⬜ | M10 Optional extras | See §8; most items on hold |
| ✅ | **M14 Config file** | One hand-editable `~/.config/trailboard/config.toml`, which can import others, for settings, key bindings and theme; the UI writes it without losing comments |
| 🟡 | **M17 Windows** | Windows 10 and 11 (x64): Linux-only parts behind platform seams, CEF for Windows, a Windows CI build, a portable zip; Linux unchanged |

### Owner decisions that still bind

- Cards have no title bar; a card is its page, with a quiet label above it
  ([DESIGN.md](DESIGN.md)). New cards are screen-shaped.
- Corners: Rounded (default), Follow Hyprland or Custom. Board background:
  Colour mood, Photo or Plain.
- No AppImage, Flatpak or AUR work; no UI translations; licence Apache-2.0 only.
- ⏸ On hold (2026-11-15): all AI/ML features, imports from other browsers,
  password managers and passkeys. Don't design or prototype them.
- CEF extensions only when the owner picks them (§8).
- "Read Mode" is **Solo** in everything the user sees; code keeps
  `scene::read`, `App::read`, `Command::Read`. "Focus" stays out of
  interface text.
- Page inspector: in its page's own card, docked right (bottom on
  request), or undocked as a card beside it; never a separate window,
  never a remote debugging port. The card loads the bundled inspector
  pages and `web::inspector` carries their messages in-process.
- No outside video player as a feature; video plays in the card. `:run`
  stays for anyone who binds a player in the key file.
- NVIDIA's Vulkan driver on hybrid laptops stays loaded (2026-11-29).

### M14: Config file ✅

One file a user can edit by hand for everything they can change. Today:
`config.toml` for settings and keys (to 0.3.0: `$DATA/settings.json` and
`$XDG_CONFIG_HOME/trailboard/keys`) and the Omarchy palette.

**Decisions** (2026-11-21):
- **TOML** at `$XDG_CONFIG_HOME/trailboard/config.toml`; board and other
  state stay in `$DATA`.
- **One source of truth:** once it exists, only it is read. The settings
  page, `:set`, `:toggle` and `t` keys write it back with `toml_edit`,
  keeping comments, order and blank lines.
- **Forgiving reads:** a bad or unknown value keeps its default and is
  reported with its line in `:messages`; a file that doesn't parse keeps
  the last good config. Top-level `version = 1`, migrated later.
- **Keys keep their command syntax:** one table per mode list,
  `key = "command"`, `""` unbinds; aliases in their own table.
- **Theme overrides, not replaces:** `[theme]` sets palette keys
  (`"#rrggbb"`) and `mode = "follow" | "dark" | "light"`; unset keys
  follow Omarchy; derived colours are computed from the result.
- **Imports** (2027-01-01): a top-level `import = ["keys.toml", …]` splits
  the config over files. They are read in order, each over the one before,
  and the importing file over them all; tables merge key by key. Paths are
  relative to the file naming them, or `~/…` or absolute. Imports may
  import; loops are reported. A missing or broken import is reported and
  the rest loads. No auto-loaded `config.d/`.
- **Writes go where the value is set:** the UI edits the file that sets
  the value in use (`Config::source`), else `config.toml`.
- **Names** are `settings.json`'s, except the engine (`[search] engine`).
  Values are exact ids, `true`/`false` or numbers. A `config.toml` from a
  newer build isn't read (last good config), like the other formats.
- **Search keywords:** the first list replaces the defaults, later files
  add or replace by keyword, `keywords = []` removes them all.

```toml
version = 1
import = ["keys.toml", "theme.toml"]   # optional
[general]  [look]  [privacy]  [permissions]  [network]  [downloads]
[search]              # engine
[[search.keywords]]   # keyword, name, url
[theme]               # mode, accent = "#7aa2f7", …
[keys.page]           # gs = "open https://…{url}"; d = "" unbinds
[aliases]             # play = "run mpv {hint-url}"
```

**Steps:**
- ✅ 1. **Reader** (2027-01-01): `storage::config` parses field by field,
  follows imports, and keeps each value's file and line; unit tests for
  every section, bad values, unknown keys, a newer `version`, merging,
  broken imports and loops. The app doesn't use it until step 2.
- ✅ 2. **Migration** (2027-01-01): `storage::configwrite::start` makes
  `config.toml` from `settings.json` and `keys`, which become `*.bak`;
  settings at their default are commented out, so imports and later
  defaults count. The app reads only `config.toml`. The last config that
  worked is kept in `$DATA/config.good.toml`, for a start with a broken one
  (a typo must not turn a proxy off or history on).
- ✅ 3. **Writing back** (done with 2, or the settings page would have
  lost changes): `configwrite::save` edits only what changed, in the file
  that sets it, and reads the result back before writing. Nothing in the app
  changes `[theme]` or keys, so those are never written.
- ✅ 4. **Live reload** (2027-01-01): `system/config.rs` watches the
  config's files by inotify (nothing runs until one changes) and applies
  what differs 150 ms after an edit; a file that can't be read changes
  nothing. `:config` opens the editor, `:config-reload` reads it again
  (`:keys-file` and `:reload-keys` are aliases). The F1 sheet follows.
- ✅ 5. **Theme** (2027-01-01): `theme::with_config` puts `[theme]` over the
  desktop's palette. A `background` alone decides light or dark when
  following; where the mode isn't the desktop theme's own, unset colours
  are made to fit it (background and text from its hue, the rest to 3:1).
- ✅ 6. **Docs** (2027-01-01): *The config file* in `docs/GUIDE.md` (a test
  checks it lists every setting with its default), README, CHANGELOG.

**Open:** per-site settings stay out (lean).

### M17: Windows 🟡

Linux stays first: every step keeps the Linux build and behaviour as is.
Still Linux-only: the install/bundle scripts and the media CEF.

**Decisions** (defaults; the owner can change them): Windows 10/11 x64;
the standard CEF first (no H.264/AAC/HEVC; no Widevine promise); a
portable zip first; the fallback theme following Windows' light/dark and
accent, corners *Rounded*; data in `%LOCALAPPDATA%\Trailboard`
(`XDG_DATA_HOME` still wins).

**Open for the owner:** a Windows machine or VM to test on; signing; an
installer or the zip only.

**Steps:**
- ✅ 1. **Platform seams:** each Linux-only part behind a module with a
  Linux and a Windows side; Linux code moves, doesn't change.
  `storage::dirs` (config in `%APPDATA%\Trailboard`; Downloads, Documents,
  Desktop and Pictures asked of Windows, as OneDrive moves them),
  `web::sandbox`, the profile lock, `system/desktop` (light/dark and accent
  from the registry, read at start), `system/process` (opening files),
  the editor (Notepad, or `$EDITOR` in a console), file URLs, file names
  Windows refuses, locale, primary selection (none).
- 🟡 2. **CEF on Windows:** fetch the pinned `windows64` build, DLLs
  beside the exe, same exe as sub-process; CEF's sandbox before release
  (off until then, and the app says so).
- ⬜ 3. **Window, GPU, input:** D3D12 (Vulkan fallback), per-monitor
  DPI, IME; Ctrl+Alt is AltGr on many layouts, so linking needs
  another modifier there. Follow light/dark and accent live.
- ✅ 4. **CI** (`.github/workflows/windows.yml`, on the `windows` branch): a `windows-latest` job: build, test, clippy, CEF cached.
- ⬜ 5. **Run it for real** on Windows: the main flows, a board copied
  from Linux, the script runner.
- ⬜ 6. **Media CEF for Windows** in `cef-build`; D3D11 decode.
- ⬜ 7. **Package and docs:** zip (installer and signing if wanted);
  README and GUIDE sections.

---

## 4. Testing

| Layer | How |
|---|---|
| `scene`, `storage`, omnibox | `cargo test` |
| End-to-end | `TRAILBOARD_SCRIPT=file` with an isolated `XDG_DATA_HOME` and `XDG_CONFIG_HOME` under `~/.cache` |
| Visual | `grim -g` with geometry from `hyprctl clients -j`, or a headless sway |
| Performance | CI bench (§3, "How to bench") |

Every step ends with tests green, clippy clean, a scripted e2e run, and a
screenshot check for visual changes.

## 5. Risks

| Risk | Mitigation |
|---|---|
| RAM: one renderer per card | Live cap, hidden off-screen pages, snapshots for sleeping cards |
| CPU: software OSR copies | Upload on new paint serial only; 1:1 copies; dmabuf later |
| CEF version drift | Pin `cef` crate and CEF build; `scripts/install-cef.sh` |
| Wayland quirks | Logical-key shortcuts; script runner for tests |
| Legal | Clean-room only |

---

## 6. Handoff (updated at the end of every session)

**Last session:** 2027-01-02, on the `windows` branch, from the owner's first
run on a real Windows PC (Intel UHD on D3D12, 1920 wide; no errors in the
log). They saw lag, and blurry notes. Blur: notes lay out at their card's
size but were rastered at web pages' scale; they now have their own
(`App::set_page_scales`), on Linux too; checked in a headless sway. Lag:
winit doesn't pace redraws on Windows, so each frame waited for vsync in
D3D12's acquire on the main thread, holding up CEF; `system::frame_clock`
waits on a thread (`DwmFlush`) instead. That is from reading the code: it
type-checks for Windows but hasn't run there, and the log had no timings.
`run-with-log.bat` now sets `TRAILBOARD_PERF`. Not seen yet: high DPI,
sound and video, IME and AltGr.

**Release:** v0.3.0 is out (run 46285383702; the Debian and Ubuntu checks
needed libxfixes3 and libcairo2). `curl … | bash` from the live release
installs the media build. Not done: arm64 (owner: x86_64 only for now);
the actions still use Node 20 versions (warnings only).

**Next up:** the owner tries the new zip and says whether the lag is gone;
if not, the `perf:` lines in `trailboard-logs` say where the time goes (M17
steps 3 and 5). Then CEF's sandbox on Windows, before any release there. A Linux
release first if the owner wants one (the config file, the memory work and
the crash fix are unreleased).

**Backlog:** `:later` lines aren't saved across quits; the messages log
is this session's only; after Esc clears a find, n starts again from the
view; closing a card doesn't ask a page's "leave this page?" first; the
inspector's extras (device toolbar, screencast, open in Sources); the
primary selection set from our window on Hyprland; cookies on/off in the
page menu; an entered card that navigates to a Passthrough site stays in
Page mode; glide on undo/redo of moves; follow the desktop's animation
switch live; verify the setuid sandbox without user namespaces; more
consent platforms (TCF frames, Ketch, Termly, Borlabs, Axeptio);
scriptlets / `$redirect` resources; procedural cosmetic rules;
auto-scroll the sidebar while dragging; a downloads folder setting;
download progress on the board, ask before quitting with downloads
running, pause/resume; more settings (empty-board start page, custom
search URL, card size); thumbnails off the main thread and on history
rows; keep closed cards across restarts; a private space looking
different; undo for forgetting a page; site icons on history rows; prune
unused icons; letter tiles; a zoom badge on zoomed cards; Ctrl+scroll to
zoom a page; keyboard selection of several cards; a portal file chooser
for Save as Markdown; open `crash.log` from the crash toast; undoing the
close of a stack member puts it back; gi on the settings page misses its
`input type=search`.

**Notes:**
- Windows type check from Linux: a separate Rust toolchain with the
  `x86_64-pc-windows-msvc` target, `CC`/`AR` for it set to a script that
  only makes the output file, and `target.….cef_dll_wrapper.rustc-link-lib`
  set through `--config` to skip CEF's build. On the owner's machine:
  `~/.cache/trailboard-win/bin/wincheck target clippy --workspace --all-targets`.
- grim hangs while the display is off and catches the lock screen while
  locked. CEF needs `XDG_SESSION_TYPE=x11` (no `WAYLAND_DISPLAY`) under
  XWayland.
- Put a `wait` after each `log shot …` script line; the first shot needs ~5 s.
- Script `open` with a data: URL needs percent-encoding; a `file://` page
  is easier. While a script runs, the window's IME stays off.
- New key actions need a name and text in `keys::NAMED`; app shortcuts
  outside the tables go in `hints::FIXED`.
- Rough edges: a note's last keystroke can be lost if its card closes or
  sleeps that frame; a stale full-window frame can flash after leaving
  Solo; zooming can churn the live cap.
- Cookie tests need a real host (`python3 -m http.server` on
  `localhost:8765`, typed with `http://`); `file://` pages have no cookies.
- Ctrl+S saves to the real `~/Documents/Trailboard/`; keep it out of e2e
  scripts. Downloads follow `user-dirs.dirs` in `XDG_CONFIG_HOME`.
- Bundle with `CEF_PATH=~/.local/share/cef-standard`.

---

## 7. Known bugs

Open problems waiting for a decision or a session. Move an entry into its
milestone when it is taken up, and delete it here when it is fixed.

None open.

## 8. Future ideas

Beyond the milestones, roughly in priority order; each needs a short design
note before work starts.

- ⏸ **On hold for the owner:** semantic search (local embeddings next to
  FTS5), Explain (a side panel using the user's own LLM key), import from
  other browsers, password managers and passkeys.
- **Medium term:** CEF extensions for a curated set; PDF cards with
  quote-to-note; board sharing as a self-contained HTML/Markdown snapshot;
  multiple windows on different spaces; accelerated OSR (dmabuf from CEF to
  wgpu, no CPU copies); touchpad gestures; themes (light mode, accents,
  wallpapers per space); accessibility (screen-reader names for cards).
- **Long term:** end-to-end encrypted, self-hostable sync between your own
  devices; collaborative boards (CRDT scene model); macOS builds; a plugin
  API for custom card types.
- **Out of scope:** copying another app's branding, art, server API,
  prompts or paid features; telemetry without opt-in.
