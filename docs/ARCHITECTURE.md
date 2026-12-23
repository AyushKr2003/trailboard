# Architecture

Trailboard is five Rust crates. Dependencies point one way, so most logic
can be tested without a window, a GPU or Chromium.

```
app (trailboard)  window · input · interface · main loop
  ├─ compositor   wgpu renderer: grid, cards, shadows, trails, text
  ├─ web          Chromium (CEF) off-screen pages, input, events, blocking
  ├─ storage      on-disk formats, atomic and versioned
  └─ scene        board model, layout, trails, keys; pure logic
```

| Crate | Must not depend on |
|---|---|
| `scene` | GPU, CEF, winit |
| `storage` | GPU, CEF, winit |
| `web` | winit, wgpu |
| `compositor` | CEF |

## How a page reaches the screen

1. Each awake card has a windowless Chromium page, owned by `web::Page`.
2. Chromium paints into a buffer. Each paint raises `PaintFrame::serial`.
3. `app` hands the compositor its layers; a page's texture is uploaded only
   when the serial changed.
4. The compositor redraws only the damaged part of the window where it can.

Off-screen cards are hidden. Beyond the live cap, cards sleep and show their
last frame; cards playing media or kept awake sit outside the cap.

## Rules that keep it working

- CEF runs on the main thread through its external message pump, so shared
  state is `Rc`/`RefCell`, not locks. The exception is request blocking
  (`web::shield`), called on Chromium's IO thread: it uses locks and
  atomics and never touches a page's state.
- CEF callbacks never call app code. They queue `WebEvent`s, and the main
  loop takes them with `web::drain_events()`.
- The main loop sleeps until a page paints, input arrives or a timer is due.
- The board model is already at its final state while an animation plays;
  motion exists only in what is drawn.

## Where to look

| To change… | Start in |
|---|---|
| Tidy, placement, trails, key tables | `crates/scene/src/` |
| A saved file | `crates/storage/src/` (one file per format) |
| Ad blocking, cookie banners | `crates/web/src/blocking/` |
| Drawing | `crates/compositor/src/renderer.rs` |
| Cards, camera, spaces | `crates/app/src/board/` |
| Keyboard | `crates/app/src/keyboard/` |
| Colours, icons, menus, palette | `crates/app/src/ui/` |
| Start, settings and welcome pages | `crates/app/src/builtin/` |

See [DESIGN.md](DESIGN.md) for interface rules and
[MAINTAINING.md](MAINTAINING.md) for releases and engine updates.
