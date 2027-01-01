//! User keys.

use scene::keys::{self, Action as KeyAction};
use scene::userkeys::{self, Mode as KeyMode};

use crate::app::{App, now_ms, open_externally};
use crate::keyboard::keymap::KeyIn;

impl App {
    /// The user's binding of this key in `m` (Insert, hints, the command
    /// line), if it has one: a single chord there.
    pub(crate) fn user_key(&self, m: KeyMode, ev: &KeyIn) -> Option<KeyAction> {
        let chord = ev.chord(self.mods)?;
        match self.keys.table(m).lookup(&[chord]) {
            keys::Lookup::Exact(a) | keys::Lookup::ExactAndPrefix(a) => Some(a),
            _ => None,
        }
    }

    /// Runs a key action from a line or a binding outside the board and
    /// page tables: in a page if a page has the keys and it is a page key,
    /// else on the board.
    pub(crate) fn run_key_action(&mut self, a: KeyAction, count: Option<u32>) {
        if keys::insert().has(a) {
            self.insert_action(a);
        } else if self.visual_mode().is_some() && keys::visual().has(a) {
            self.visual_action(a, count);
        } else if self.entered() && keys::page().has(a) {
            self.page_action(a, count);
        } else {
            self.board_action(a, count);
        }
    }

    /// A user binding's chain; a count runs it that many times.
    pub(crate) fn run_user_line(&mut self, n: u16, count: Option<u32>) {
        const MAX_REPEAT: u32 = 100;
        let Some((steps, text)) = self.keys.lines.get(n as usize).cloned() else { return };
        log::info!("keys: line {n}: {text}");
        for _ in 0..count.unwrap_or(1).clamp(1, MAX_REPEAT) {
            self.run_steps(&steps, None);
        }
    }

    /// A `:hint` line on the link chosen.
    pub(crate) fn run_hint_line(&mut self, line: &str, url: &str) {
        match userkeys::steps(line, &self.keys.aliases) {
            Ok(steps) => self.run_steps(&steps, Some(url)),
            Err(e) => self.toast(format!("hint: {e}")),
        }
    }

    /// Puts the config's keys over the default ones; `:bind`s of this run
    /// go. Whatever is wrong in the config goes to the log and `:messages`,
    /// the first also in a toast. Returns how many things were wrong.
    pub(crate) fn use_keys(&mut self, config: &storage::config::Config) -> usize {
        let (keys, wrong) = config.keys();
        self.keys = keys;
        self.pending.clear();
        log::info!("keys: {} entries from the config", config.entries.len());
        let problems: Vec<String> = config.problems.iter().chain(&wrong).map(ToString::to_string).collect();
        for p in &problems {
            log::warn!("config: {p}");
        }
        for p in problems.iter().skip(1) {
            self.messages.push(p, now_ms());
        }
        match problems.as_slice() {
            [] => {}
            [p] => self.toast(p.clone()),
            [p, rest @ ..] => self.toast(format!("{p} · {} more in :messages", rest.len())),
        }
        problems.len()
    }

    /// `:reload-keys`: the keys and aliases in the config, read again.
    pub(crate) fn reload_keys(&mut self) {
        match storage::config::load(&storage::config::path()) {
            Ok(config) => {
                let config = config.unwrap_or_default();
                if self.use_keys(&config) == 0 {
                    let n = config.entries.len();
                    self.toast(format!("Keys read · {n} {}", if n == 1 { "entry" } else { "entries" }));
                }
            }
            Err(e) => {
                log::warn!("config: {e}");
                self.toast(format!("Keys unchanged: {e}"));
            }
        }
    }

    /// `:keys-file`: the config, which has the keys, in the desktop's text
    /// editor (Chromium would download a `.toml`, not show it).
    pub(crate) fn open_keys_file(&mut self) {
        let path = storage::config::path();
        open_externally(&path.to_string_lossy());
        self.toast(format!("{} · edit its [keys], then :reload-keys", path.display()));
    }

    /// `:run`: starts `words[0]` with the rest as its arguments, never
    /// through a shell, in its own process group, with nothing to read and
    /// its output dropped. A thread waits for it so it leaves no zombie.
    pub(crate) fn run_program(&mut self, words: &[String]) {
        use std::os::unix::process::CommandExt;
        let Some((program, args)) = words.split_first() else {
            return self.toast("run needs a program");
        };
        let started = std::process::Command::new(program)
            .args(args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .process_group(0)
            .spawn();
        match started {
            Ok(mut child) => {
                log::info!("run: started {program:?} {args:?} (pid {})", child.id());
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                self.toast(format!("Started {program}"));
            }
            Err(e) => {
                log::warn!("run: {program:?}: {e}");
                self.toast(format!("Can't start {program}: {e}"));
            }
        }
    }
}
