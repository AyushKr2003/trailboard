//! User keys.

use scene::keys::{self, Action as KeyAction};
use scene::userkeys::{self, Mode as KeyMode};

use crate::app::App;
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

    /// Puts the config's keys over the default ones; `:bind`s of this run go.
    pub(crate) fn use_keys(&mut self) {
        self.keys = self.config.keys().0;
        self.pending.clear();
        log::info!("keys: {} entries from the config", self.config.entries.len());
    }

    /// `:run`: starts `words[0]` with the rest as its arguments, never
    /// through a shell, in its own process group, with nothing to read and
    /// its output dropped. A thread waits for it so it leaves no zombie.
    pub(crate) fn run_program(&mut self, words: &[String]) {
        let Some((program, args)) = words.split_first() else {
            return self.toast("run needs a program");
        };
        let mut command = std::process::Command::new(program);
        command
            .args(args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        let started = crate::system::process::own_group(&mut command).spawn();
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
