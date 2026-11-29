# Performance bugs

What the CI bench says Trailboard does worse than other browsers, with the
evidence, what is already known, and what to try next. Ranked: the
first is the biggest gap. Move an entry into its milestone in
[PLAN.md](PLAN.md) when it is taken up, and delete it here when it is fixed.

**Research:** 2026-11-27, against the code at `3053e6f`; each PB's
"Next to try" is in the order to take it up. Suggested order across
them: PB1 (1–2), PB2 (1–3), PB4 (1–3), then dmabuf. (PB4's breakdown
and four cuts done 2026-11-29 on `perf-memory`.) (PB2 (1–3) and
the exact-scale raster done 2026-11-29 on `perf-pan`; see PB1 and PB2.) (PB3, idle, was
fixed on `perf-idle`: idle 0.9 % vs Chrome's 0.6 %, still 0.2 % vs 0.3 %,
run 46026446381; the story is in PLAN.md's Handoff.)

**Source:** bench run [46010069445](https://github.com/AyushKr2003/trailboard/actions/runs/46010069445)
(2026-11-27, Trailboard `5aa154c`, all six cases, 3 runs each, medians).
Raw rows: `results/20261127-1348-5aa154c-46010069445.jsonl` on the `bench`
branch. How to run and read a bench: PLAN.md M16, "How to measure".

## The numbers

CPU is % of one core (4 cores = 400 %), memory is PSS in MB. The CI runner
has **no GPU**: Trailboard draws with wgpu on lavapipe/llvmpipe (software
Vulkan), so its drawing runs on the CPU, inside the `trailboard`
process.

| Case | Trailboard | Chrome | Brave | Firefox | GNOME Web | Falkon |
|---|---|---|---|---|---|---|
| idle, CPU | 2.4 | 0.6 | 1.1 | 3.7 | 0.0 | 9.3 |
| still, CPU | 0.8 | 0.3 | 0.2 | 3.4 | 0.1 | 0.3 |
| video-vp9, CPU | **352** | 49 | 46 | 55 | — | 254 |
| video-av1, CPU | **259** | 34 | 33 | 50 | — | 179 |
| video-h264, CPU | **257** | 32 | 31 | 47 | — | 181 |
| pan, CPU | 348 | — | — | — | — | — |
| idle, memory | 591 | 438 | 471 | 744 | 440 | 412 |
| still, memory | 690 | 529 | 559 | 820 | 993 | 430 |
| video-vp9, memory | 631 | 496 | 515 | 820 | — | 480 |
| startup | 0.22 s | 0.33 s | 0.32 s | 1.04 s | 0.42 s | 0.21 s |

GNOME Web's video crashes on the runner, so it is measured in idle and still
only. Pan is Trailboard-only (nobody else has a board).

Fine already: startup (as fast as anyone), still-page CPU (under 1 %),
memory below Firefox and GNOME Web.

---

## PB1. Video: the main process burns 5–8× Chrome's CPU 🟡 (now 3.0–3.4×)

**Seen.** Video with the card filling the 1920×1080 window:

| Case (runner CPU) | Trailboard | main / renderer / gpu | Chrome | ÷ Chrome | perf |
|---|---|---|---|---|---|
| video-vp9 (EPYC 7763) | 352 % | 323 / 25 / 4 % | 48.5 % | 7.3× | 30 fps, 30.3 ms/frame, 91 % |
| video-av1 (Xeon 6975P-C) | 259 % | 237 / 18 / 4 % | 34.1 % | 7.6× | 30 fps, 21.1 ms/frame, 63 % |
| video-h264 (Xeon 6975P-C) | 257 % | 235 / 19 / 4 % | 31.6 % | 8.1× | 30 fps, 20.8 ms/frame, 62 % |

**Not the cause.**
- *Decoding:* our renderer process (where the video is decoded) uses
  18–25 %, the same as Chrome's renderer (15–25 %).
- *Copies and uploads:* `copied` / `uploaded` are **MB/s**; 248 MB/s is 30
  frames × 1920×1080×4 bytes (8.3 MB), so each frame is copied once and
  uploaded once, as it should be. At memory speed that is a few % of a
  core, not 230 %. (M16 6d made the copies dirty-rect only; no CPU change.)
- *Chromium's compositing:* `--disable-gpu-compositing` changed nothing
  (M16 6b, run 45983554997).
- *Frame rate:* CEF already paints at the video's 30/s (M16 6c skipped).

**Cause (known, M16 6f).** Our own drawing, per pixel. Every video frame is
a full frame (`partial 0`): the card is more than `PARTIAL_MAX` (0.9,
`crates/compositor/src/renderer.rs:113`) of the window, so the whole window
is redrawn, and the page is drawn as a filtered, rounded, shadowed quad
through the general shader (`Shape::Page`, `renderer.rs:566`). On llvmpipe
that is ~21–30 ms a frame, 2 M pixels, spread over all cores.

**On a real GPU** (the owner's iGPU) the drawing is cheap; what's left is
the two 8 MB copies per frame (out of CEF's buffer, into a texture).

**Also found (2026-11-27 research).** During video every frame is drawn
into the canvas and then copied to the screen: `use_canvas` stays on while
the layout is unchanged (`shown_layout == Some(layout)`, `renderer.rs`
`render`). That is a third 8 MB copy a frame. A partial frame above
`PARTIAL_MAX` would save almost nothing here: under the page, `cover()`
already starts drawing at the page, so the page's rect *is* the work.

**Written (branch `perf-copy`, to measure).** (1) and (2) below:
`damage::page_copy_from` (unit-tested) says when a cover page shows its
texels 1:1 (white, whole pixels, one texel a pixel, the hole inside the
texture); `render` then copies it into the hole before the pass, loads
instead of clearing, and draws the hole from the quad above the page.
Page-only frames too big to draw partly skip the canvas (`big`). The
perf line ends with `pages copied in N Mpx a second` (a unit `run.py`'s
parser skips): ~60 in the video case if the copy runs there. If it reads
0, the bench's card isn't 1:1 (page scale steps of 0.25, or a
fractional position) and that is the next thing to look at.

**Measured** (run 46031642472): no change, video-h264 328.7 % vs Chrome's
43.7 % (7.5×), vp9 349.4 % vs 47.9 % (7.3×); `pages copied in 0.0 Mpx`
throughout. The bench's video card is on the board, fitted to the window,
not in Solo: its page rasters at the 0.25-step scale (`page_scale_for`,
~1.5) while it shows at ~1.48, so its texture is ~1.6 % larger than its
rect and it is shaded, scaled. The copy only engages for a card shown at
its raster scale (Solo, full screen). Two ways on:
- **Raster settled cards at their exact on-screen scale**, on whole
  pixels: the copy engages on the board too, and pages are sharper (now
  they are resampled by up to 1/8). Owner's call: the raster scale is
  Chromium's page zoom, shared per site, and was stepped on purpose.
- **An opaque-page pipeline** (PB2 (3)): no blending, no SDF, for the
  inside of any page, scaled or not. No product change; helps panning
  too; the gain is to measure.

**Taken (owner: "2"): the opaque-page pipeline** (written, to measure).
`fs_page` samples the texel and nothing else; `page_pipeline` draws it
unblended. `render` uses it for `cover()`'s hole when the page wasn't
copied and `damage::page_plain` holds (white, extent ≤ 1); the hole is
clear of corners and edge, so for an opaque page it gives `fs_quad`'s
pixels. The perf line adds `drawn plainly N Mpx a second`. A naga test
now checks `shader.wgsl` in `cargo test` (wgpu checks it only at start).
Only the largest covering page per frame gets it, as `cover()` picks one;
panning several cards would want every page's inside (PB2 (2)).

**Measured** (run 46034126404, both on a Xeon 6975P-C): video-h264
211.0 % vs Chrome's 31.6 % (**6.7×**, was 257 % and 8.1× on the same CPU
model), render 16.7 ms a frame (was 20.8); video-vp9 224.0 % vs 39.5 %
(5.7×), drawn plainly 59.5 Mpx a second (the whole page). Screenshots
of video and pan look as before. About a fifth off our drawing; the
≤ 2× goal needs the page not shaded at all, so the exact-scale question
(above) is the next lever, then dmabuf on a GPU.

**Then PB2's overdraw cuts** (branch `perf-pan`, 2026-11-29): the
card's outline was shaded over the whole window every video frame, and
the board under the page rasterized; video-h264 **136 % vs Chrome's
37 % (3.7×)** in run 46245875400 (EPYC 9V74), render 10.4 ms a frame
(was 17–18.6).

**Then the exact-scale raster** (branch `perf-pan`, owner: "go with B,
exact scale first"): `page_scale_for` is the zoom itself (0.25–2, 0.25
being Chromium's smallest page zoom), not quarter steps, and each card is
drawn moved by under half a pixel so its page is on whole pixels
(`drawing.rs`); `page_copy_from` accepts a texture up to 1.5 px off its
rect (a card's CSS height is rounded). The bench's video card is now
copied (59.5 Mpx a second): **video-h264 112 % vs Chrome's 33 % (3.4×),
vp9 122 % vs 40 % (3.0×)**, render 7.2–7.5 ms a frame, run 46256431149
(Xeon 6975P-C). Cost: each new resting zoom re-rasters the live pages
once, and a card resized off the default width is still scaled (one
raster scale for all cards: Chromium shares page zoom per site).

**Next to try.**
1. ✅ *Done (above).* **Copy a page shown at 1:1 instead of shading it.** When a page quad's
   colour is white, its rect equals its texture size × `extent`, and its
   position is on whole pixels (snap within 0.01 px), copy the texture
   into `cover()`'s hole with `copy_texture_to_texture` (same
   `Bgra8Unorm` format), before the render pass. The pass then loads
   (`LoadOp::Load`, no clear: every other piece gets the opaque
   background anyway), draws the pieces round the hole as now (corners,
   border, shadow stay exact in the general shader), and in the hole
   draws only what comes after the page. The canvas needs `COPY_DST`.
   On llvmpipe a copy is a memcpy, ~1 ms for 8 MB, against 21–30 ms of
   shading. This is the lever for the CI numbers.
2. **No canvas for full frames in motion.** A full frame drawn while
   frames come quickly goes straight to the screen; the canvas is
   refreshed at the pause, as for panning. Saves one 8 MB copy a frame.
3. **Upload from CEF's buffer inside `on_paint`** (owner's call: it
   breaks "CEF → app only through `drain_events`"). Drops the copy into
   `pixels` and 8 MB a card (helps PB4); thumbnails would read back.
4. **dmabuf paint (M16 6f), closer than thought.** Our `cef` crate
   (156.4.0) has an `accelerated_osr` feature with Linux DMA-BUF import
   into wgpu 30 (`cef::osr_texture_import`): it imports the planes as a
   Vulkan image, copies into an app-owned texture and waits before CEF
   reuses the buffer (our `cef_render_handler.h` says it must be copied
   inside the callback). wgpu 30 has
   `Features::VULKAN_EXTERNAL_MEMORY_DMA_BUF`. To check: it seems to make
   a new texture each frame (we want a copy into the page's texture);
   fall back to `on_paint` with no GPU or on import failure; Chromium
   notes linear buffers fail on some NVIDIA drivers. CI has no GPU, so
   only a laptop run shows the gain.

**Goal.** M16's: video ≤ 2× Chrome in CI. Measure each change with the
short run in PLAN M16 ("How to measure"), `cases=video-vp9,video-h264
only=trailboard,chrome`, and compare Trailboard ÷ Chrome in the same job.

**On a real GPU** (2026-11-27, the owner's laptop, Intel ADL GT2 iGPU,
owner: "test it in real gpu in this pc … in half"; the 1080p H.264 page
in a 957×1050 window, 2 runs each, CPU over 30 s from `/proc` by
executable): Trailboard 15.3 % (main 7.7 %, renderer + GPU process
7.6 %) vs Chromium 9.6 % in all: **1.6×**. Our render is 0.5–0.7 ms a
frame (2 % of the time), so 1:1 copy and the plain pipeline change
nothing here (`master` 17.4 %, `perf-copy` 16.4 %, within noise). What
is left on a GPU: Chromium's GPU process reading each frame back for
`on_paint`, our copy out of CEF's buffer and the upload (58.6 MB/s, the
video's dirty rects), and **~17 frames a second built and skipped as
unchanged while the video plays**: something bumps `web::activity()`
without new pixels. Next: find that (cheap, main thread); then dmabuf,
which removes the readback and both copies.

**Found and fixed (branch `perf-skips`):** not the video at all. The
desktop watcher (`system/desktop.rs`) counted inotify's *open* and *read*
events on the Omarchy theme files as changes, and reading the theme
opens them: a loop re-reading the theme every 80 ms (its debounce) for as
long as Trailboard ran, each time with `web::wake()`, a frame built and
skipped. It ran at idle too, on any Omarchy desktop; CI has no theme to
watch, so the bench never saw it. Now only events that can change a file
count (`changes_files`, unit-tested; `blocking` already did this).
Measured locally (iGPU, half screen, 2 runs each): video skipped 16/s →
0, main process 8.8 → 8.1 %; idle skipped 20/s → 0, main 0.75 → 0.3 %,
total 1.15 → 0.85 %. The CI ratio (6.7×) is
software rendering; users with a GPU see ~1.6×.

## PB2. Panning the board costs 3.5 cores 🟢 (now 1.5–1.8)

**Seen.** `pan`: 348 % CPU, 345 % of it in the main process; 46 fps
presented, 19.5 ms a frame, 90 % of the time in the renderer, 0 partial
frames (Xeon 6975P-C). Page paints are 1/s, so this is all our drawing.

**Cause (likely, same as PB1).** Every pan frame redraws the whole window:
background, every card's page quad, shadows, labels, trail lines, all
through the general shader on llvmpipe. A pan moves everything, so partial
frames can't help.

**Also found (2026-11-27 research).** Overdraw: each card's pixels are
shaded four or five times: the background, two shadow quads (each covers
the whole card plus its blur), the card's frame fill, then the page.
`cover()` cuts the background out under the single largest opaque page
only.

**Measured per group (2026-11-29, branch `perf-pan`).** Instead of
timestamp queries, a throwaway commit left one group out every 4 s of
the pan, its perf line saying which (`skip N`); the change in ms a frame
is that group's cost. On `master` (run 46242460335, 15.1 ms a frame):
background 0.9, shadows 2.6, card fills and outlines **5.1**, pages
**5.5**, text ~0. The outlines were the surprise: a card's hairline was
one quad over the whole card, shaded everywhere to give nothing inside,
and drawn after the page, so nothing could hide it.

**Done (branch `perf-pan`).**
1. **A depth buffer for what opaque pages hide.** Every opaque page's
   inside (`damage::occluders`, all of them, not only `cover()`'s
   largest) is marked in a `Depth32Float` buffer before the frame is
   drawn; every draw has a depth, nearer as it comes
   (`damage::depths`), tested `Less`. A plain page's inside is drawn
   by `fs_page` as it is marked (the old opaque-page pipeline, now for
   every plain page), a 1:1 one is copied in first; any other is marked
   just behind its own quad, which shades it. Text takes its layer's
   depth (glyphon's `prepare_with_depth`).
2. **Outlines along their edges.** Each instance has a clip rect the
   vertex shader clamps the quad to; a `Ring` is drawn as four bands
   (`damage::ring_bands`), as deep as its corner.
3. **What lies under a page is drawn round it.** A second breakdown
   (run 46245235176) showed the depth test alone left shadows at 4.4 ms
   and the background at 2.2: llvmpipe skips shading there but still
   rasterizes and tests every pixel. So a quad under a later opaque page
   (a shadow, the card's fill, a page beneath) is drawn as the strips
   round that page's inside (`damage::cut_quad`), a plain page's own
   quad only round its corners and edge, and the background round the
   largest page (as `cover()` did).

Screenshots of overlapping cards, a focused card, a pan and Solo (a
headless sway, against `master`): the same to within 2 levels on a few
hundred pixels along outlines.

**Measured** (same CPU model, Xeon 6975P-C): pan **332 % → 209 %**
(master run 46246794247 vs 46247632148), **17.1 → 8.8 ms a frame**,
while presenting 63 frames a second instead of 50 (all the pan gives).
Memory +17 MB (the depth buffer is 8 MB at 1920×1080). Video-h264 went
to 136 % vs Chrome's 37 % in the same job (**3.7×**, was 6.7×; run
46245875400, see PB1).

**Then the exact-scale raster** (owner chose it over the 30 fps cap; see
PB1): every page on screen is copied during the pan (119 Mpx a second,
none shaded). Pan **150 %** (EPYC 9V74, run 46256431149, 7.0 ms a
frame) and **176 %** (EPYC 7763, run 46257355086, 8.1 ms), at 63 frames
a second; no run landed on `master`'s Xeon. Against 332 % there: the
goal (≤ 175 %) is met or within a point, depending on the runner.

**Next to try.**
1. **Cap motion at 30 fps on a CPU adapter** (owner's call,
   `DeviceType::Cpu`), only if the goal needs a margin: it would about
   halve what is left, at the cost of smoothness without a GPU.
2. **Not now:** scrolling the last frame and drawing only the strips a
   pan exposes. It needs the board drawn apart from the overlays, and the
   window-fixed gradient and grain changed.

**Goal.** No reference browser has a board, so compare with ourselves:
halve it (≤ 175 %), keeping the motion smooth in the screenshots.

## PB4. About 150 MB more memory than Chrome 🟡 (now ~90 on CI, and 170 MB of GPU memory less on an iGPU)

**Seen.**

| Case | Trailboard | Chrome | Trailboard main | Chrome browser + gpu |
|---|---|---|---|---|
| idle | 591 | 438 | 309 | 144 + 78 = 222 |
| still | 690 | 529 | 293–304 | 144 + 74 = 218 |

Our renderers are no heavier than Chrome's (idle: 2 renderers, 112 MB;
Chrome: 3, 105 MB). The gap is the `trailboard` process, ~300 MB, about
80 MB more than Chrome's browser and GPU processes together.

**How it is measured now.** `TRAILBOARD_PERF` logs a `mem:` line every
10 s (`dev::memstat::breakdown`): the main process's `smaps` summed by
what each mapping holds (cef, gpu drivers, heap, anon, shared memory,
our binary, the rest with its largest names), glibc's `mallinfo2`, and
the renderer's spare textures. CI keeps it in the `shots-*` logs.
Locally (owner's iGPU, a headless sway at 1920×1080) GPU memory is
not in Pss: read it from `/proc/PID/fdinfo` (`drm-total-system0`).

**Where it was** (2026-11-29, branch `perf-memory`). Idle, main process:

| Part | Local iGPU | CI llvmpipe | What |
|---|---|---|---|
| libcef.so | 83 | 84 | its pages (Chrome's browser maps its binary for 73) |
| malloc heap | 41–45 | 64–74 | CEF's browser side and ours; ~20 MB freed but kept; on CI also llvmpipe's state (~38 MB more in use) |
| other anonymous | 37 | 15–20 | thread arenas, the shown card's `PaintFrame` (7.6) |
| shared memory | 1 | **64–69** | llvmpipe's device memory (`memfd:allocation`): wgpu's blocks |
| GPU driver code | 37 | 45 | here Intel 10 + **NVIDIA 26** (hybrid laptop); before Vulkan-first also GL, LLVM, NVIDIA EGL (11) |
| trailboard | 15 | 11 | our binary |
| the rest | 18 | 17 | GTK, NSS, SQLite, mapped fonts, stacks |

And outside Pss, on the iGPU: **263 MB of GPU memory** (system RAM on
an integrated GPU) in our process with two cards, against 122 MB in
Chromium's whole GPU process; CEF's own GPU process holds 91 more.
wgpu's default memory hint (`Performance`) sub-allocates from 128–256
MB blocks and keeps them; with llvmpipe the touched part of a block is
the `memfd:allocation` above. Only the shown card keeps a `PaintFrame`
copy (`script mem`: 1 frame of 6 live cards).

**Done (branch `perf-memory`).**
1. **wgpu memory in 4–16 MB blocks** (`renderer::MEMORY`, a
   `MemoryHints::Manual`); a 1080p page texture (8 MB) gets memory of its
   own and frees it with the texture. iGPU, two cards: GPU memory
   **263 → 94 MB** (`MemoryUsage`, 8–64 MB blocks: 123; 4–8 MB: 83).
   CI: llvmpipe's memory 68 → 37 MB. Pan unchanged (local 61 fps,
   0.7–0.9 ms a frame vs 0.8–1.1; CI 144 %, 63 fps, 6.8 ms).
2. **Vulkan first, GL only as a fallback** (`Renderer::new`): an
   instance with both loaded every GL driver too, unused once Vulkan is
   picked. −11 MB locally; `WGPU_BACKEND` still overrides.
3. **`malloc_trim` once the app settles** (`system::trim`): after 5 s
   with no activity (`web::activity()`), once per quiet spell, never
   while a video plays or a page paints (checked: none in 40 s of
   video). 0–1 ms; −13 MB locally, −23 to −27 MB on CI.
   `MALLOC_ARENA_MAX=2` saved 1–3 MB: not kept.
4. **The canvas and depth buffer dropped at the same moment**
   (`Renderer::release_spare`, 16 MB at 1080p; the next frame makes them
   and is drawn whole). Alone it freed nothing on CI (wgpu kept the
   block); with (1) the memory goes back.

**Measured** (CI run 46283906496, cut short by a push to `master`, so 1–2
runs a case): idle **555 MB vs Chrome's 465** (main 265, was 308–319 on
`master`, run 46279615577), still **648 vs 553** (main 254, was
297–310); video-h264 644 vs 543, CPU 125 % vs 35 % (as before). The
gap is ~90 MB, was ~135.

**What is left, and why.** On CI, most of the remaining gap is the
software GPU driver in our process: its code (45 MB), its state in our
heap (~38 MB) and what our frames use (37 MB); Chrome keeps its own in
its GPU process, which is also in its total, so only part of this is
extra. Locally (a real GPU) our main process is ~200 MB against Chrome's
browser 108–132, the difference being a second GPU client (driver code
37 MB, 26 of it NVIDIA's) and our binary.

**Next to try.**
1. **A full CI run** of `perf-memory` against `master` (all six cases,
   three runs) once no push to `master` is running: the bench's
   concurrency group cancels one with the other.
2. **NVIDIA's Vulkan driver on hybrid laptops** (26 MB): the Vulkan
   loader loads every installed driver; only `VK_LOADER_DRIVERS_SELECT`
   before the instance avoids it, which would hide the NVIDIA GPU.
   Owner (2026-11-29): leave it.
3. **The `PaintFrame` copy** of the shown card (8 MB at 1080p): goes
   with PB1 (3) or (4).
4. **Swapchain images**: 32 MB of the iGPU's 94 (4 × 1080p);
   `desired_maximum_frame_latency` 2 → 1 would drop one or two, at a
   cost in latency to measure.

**Goal.** Within 50 MB of Chrome's idle, or know which part we can't cut.

---

## Measurement gaps

- **No GPU in CI.** PB1 and PB2 are mostly software-rendering costs; on a
  real GPU they shrink and PB1's copies matter more. The owner allows
  local GPU runs in a half-screen window (2026-11-27); the harness used
  is described under PB1 ("On a real GPU"). `scripts/bench.py` moves the
  window to its own workspace and takes the screen, so it wasn't used.
  Chromium moves its browser process into a systemd scope of its own:
  count processes by executable, not by the launch scope.
- **Different CPUs per job.** Each case lands on its own runner (EPYC 7763,
  9V74, Xeon 6975P-C…). Compare Trailboard with Chrome *in the same job*,
  never across jobs.
- **Pan has no reference.** Only Trailboard is measured there.
