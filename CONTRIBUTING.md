# Contributing to Trailboard

Bug reports, ideas, docs and code are all welcome. For anything larger than
a small fix, open an issue first so we can agree on the approach.

## Start without Chromium

Three of the five crates don't need the browser engine:

| Crate | What you can work on |
|---|---|
| `scene` | Tidy, Fold, card placement, trails, key bindings, search ranking |
| `storage` | On-disk formats, migrations, history search |
| `compositor` | wgpu drawing and text |

```sh
cargo test -p scene -p storage -p compositor
cargo clippy -p scene -p storage -p compositor --all-targets
```

The same checks run on every pull request.

## Run the whole app

You need Linux on x86_64, Rust, CMake, Ninja, curl and a Vulkan driver.

```sh
./scripts/install-cef.sh --codecs     # the Chromium engine
cargo run -p trailboard -- https://en.wikipedia.org/wiki/Turbofan
```

Set `XDG_DATA_HOME` and `XDG_CONFIG_HOME` to empty folders while testing, so your own board
stays untouched. `TRAILBOARD_SCRIPT=file` replays clicks and keys through
the real input handlers; the commands are listed at the top of
[`crates/app/src/dev/script.rs`](crates/app/src/dev/script.rs).

## Before you open a pull request

- `cargo test` passes and `cargo clippy` has no warnings. If you couldn't
  build the full app, say so in the pull request.
- Pure logic goes in `scene` or `storage`, with unit tests.
- Saved files carry a `version`. Add a migration; don't break old files.
- Interface changes follow [docs/DESIGN.md](docs/DESIGN.md) and include a
  screenshot.
- User-visible changes get a line under *Unreleased* in
  [CHANGELOG.md](CHANGELOG.md).
- Commit subjects follow [Conventional Commits](https://www.conventionalcommits.org/),
  such as `fix(keys): …`.

**Clean-room rule:** Trailboard is its own design and code. Don't copy code,
art, icons or text from another browser or app.

## Scope

[docs/PLAN.md](docs/PLAN.md) lists the milestones, what is on hold and what
is out of scope. AI features, sync, accounts and telemetry are not planned.

Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for a tour of the code.
Contributions are licensed under [Apache-2.0](LICENSE-APACHE), and everyone
follows the [code of conduct](CODE_OF_CONDUCT.md).
