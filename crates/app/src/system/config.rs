//! The config file while the app runs: `config.toml` and its imports are
//! watched through inotify (no polling: nothing runs until a file changes)
//! and read again once an edit settles. Only what differs is applied, so
//! the app's own saves, which come back here too, change nothing.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use scene::settings::{Key, Settings};
use scene::userkeys::Entry;
use storage::config::{self, Config};

use crate::app::{App, now_ms};
use crate::system::desktop::changes_files;
use crate::system::process::open_externally;

/// An edit settles this long after the last change before it is read:
/// editors write in steps.
const DEBOUNCE: Duration = Duration::from_millis(150);

/// Watches the folders of the config's files (a file is often replaced, not
/// written to), passing on changes to those files only.
pub struct ConfigWatch {
    watcher: RecommendedWatcher,
    /// The files that count, shared with the watcher's thread.
    files: Arc<Mutex<BTreeSet<PathBuf>>>,
    dirs: BTreeSet<PathBuf>,
    rx: Receiver<()>,
    pending: Option<Instant>,
}

impl ConfigWatch {
    pub fn new(files: &[PathBuf]) -> Option<ConfigWatch> {
        let (tx, rx) = channel();
        let ours: Arc<Mutex<BTreeSet<PathBuf>>> = Arc::default();
        let seen = ours.clone();
        let watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            let Ok(e) = res else { return };
            if changes_files(&e.kind) && seen.lock().is_ok_and(|f| e.paths.iter().any(|p| f.contains(p))) {
                let _ = tx.send(());
                web::wake();
            }
        })
        .map_err(|e| log::warn!("can't watch the config: {e}"))
        .ok()?;
        let mut w = ConfigWatch { watcher, files: ours, dirs: BTreeSet::new(), rx, pending: None };
        w.follow(files);
        Some(w)
    }

    /// Watches these files from now on, and what they link to.
    pub fn follow(&mut self, files: &[PathBuf]) {
        let mut all = BTreeSet::new();
        for f in files {
            // A folder's events name its files by the path it is watched as.
            all.insert(f.clone());
            all.extend(std::fs::canonicalize(f));
        }
        let dirs: BTreeSet<PathBuf> = all.iter().filter_map(|f| f.parent()).filter(|d| d.is_dir()).map(Path::to_path_buf).collect();
        if let Ok(mut f) = self.files.lock() {
            *f = all;
        }
        for d in self.dirs.difference(&dirs) {
            let _ = self.watcher.unwatch(d);
        }
        for d in dirs.difference(&self.dirs) {
            if let Err(e) = self.watcher.watch(d, RecursiveMode::NonRecursive) {
                log::warn!("can't watch {}: {e}", d.display());
            }
        }
        self.dirs = dirs;
    }

    /// When an edit will have settled, for the event loop to wake.
    pub fn deadline(&self) -> Option<Instant> {
        self.pending.map(|t| t + DEBOUNCE)
    }

    /// Whether the files changed and have settled.
    pub fn poll(&mut self) -> bool {
        if self.rx.try_iter().count() > 0 {
            self.pending = Some(Instant::now());
        }
        let settled = self.pending.is_some_and(|t| t.elapsed() >= DEBOUNCE);
        if settled {
            self.pending = None;
        }
        settled
    }
}

/// The rows of the settings page that differ between `a` and `b`, the values
/// typed under a row counting as the row's.
fn changed_keys(a: &Settings, b: &Settings) -> Vec<Key> {
    let differs = |k: &Key| a.choice(*k) != b.choice(*k) || a.value(*k) != b.value(*k);
    Key::ALL.into_iter().filter(differs).collect()
}

fn entries(c: &Config) -> impl Iterator<Item = &Entry> {
    c.entries.iter().map(|(_, e)| e)
}

/// What is wrong in a config, without the lines: a save moves those.
fn wrongs(c: &Config) -> Vec<String> {
    c.problems.iter().chain(&c.keys().1).map(|p| p.message.clone()).collect()
}

impl App {
    /// Reads the config again if its files changed.
    pub(crate) fn follow_config(&mut self) {
        if self.config_watch.as_mut().is_some_and(ConfigWatch::poll) {
            self.read_config(false);
        }
    }

    /// Reads the config and applies what differs. `asked`
    /// (`:config-reload`): also if nothing does, and says so; the `:bind`s
    /// of this run go.
    pub(crate) fn read_config(&mut self, asked: bool) {
        let new = match storage::configwrite::reload(&config::path(), &self.data_dir) {
            Ok(Some(c)) => c,
            // Gone, or an editor is between removing and writing it.
            Ok(None) => {
                log::info!("config: no file; keeping the config as it was");
                if asked {
                    self.toast("No config.toml · it is made at the next start");
                }
                return;
            }
            Err(e) => {
                let e = e.to_string();
                if asked || self.config_error.as_ref() != Some(&e) {
                    log::warn!("config: {e}");
                    self.toast(format!("{e} · nothing changed"));
                }
                self.config_error = Some(e);
                return;
            }
        };
        if let Some(w) = self.config_watch.as_mut() {
            w.follow(&new.files);
        }
        let mended = self.config_error.take().is_some();
        let old = std::mem::replace(&mut self.config, new);
        let before = std::mem::replace(&mut self.settings, self.config.settings.clone());
        self.saved_settings = self.settings.clone();
        let settings_differ = before != self.settings;
        let keys_differ = !entries(&old).eq(entries(&self.config));
        let theme_differs = old.theme != self.config.theme;
        if settings_differ || keys_differ || theme_differs || mended || asked {
            log::info!("config: read again (changed: settings {settings_differ}, keys {keys_differ}, theme {theme_differs})");
            self.toast("Config applied");
        }
        if theme_differs {
            self.set_theme(self.desktop_theme.clone());
        }
        if settings_differ {
            self.apply_settings(&changed_keys(&before, &self.settings), &before);
            self.settings_changed();
        }
        if keys_differ || asked {
            self.use_keys();
        }
        if asked || wrongs(&old) != wrongs(&self.config) {
            self.say_config_problems();
        }
    }

    /// Whatever is wrong in the config goes to the log and `:messages`, the
    /// first also in a toast.
    pub(crate) fn say_config_problems(&mut self) {
        let problems: Vec<String> = self.config.problems.iter().chain(&self.config.keys().1).map(ToString::to_string).collect();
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
    }

    /// `:config`: the file in the desktop's text editor (Chromium would
    /// download a `.toml`, not show it).
    pub(crate) fn open_config(&mut self) {
        let path = config::path();
        open_externally(&path.to_string_lossy());
        self.toast(format!("{} · applied when you save it", path.display()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::fs;

    #[cfg(unix)]
    fn settles(w: &mut ConfigWatch, within: Duration) -> bool {
        let until = Instant::now() + within;
        while Instant::now() < until {
            if w.poll() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    }

    #[cfg(unix)]
    #[test]
    fn edits_replacements_and_links_are_seen_and_other_files_are_not() {
        const SOON: Duration = Duration::from_secs(5);
        const QUIET: Duration = Duration::from_millis(400);
        let dir = tempfile::tempdir().unwrap();
        let at = |n: &str| dir.path().join(n);
        fs::create_dir(at("dots")).unwrap();
        fs::write(at("config.toml"), "").unwrap();
        fs::write(at("dots/keys.toml"), "").unwrap();
        std::os::unix::fs::symlink(at("dots/keys.toml"), at("keys.toml")).unwrap();
        let mut w = ConfigWatch::new(&[at("config.toml"), at("keys.toml"), at("later.toml")]).unwrap();

        fs::write(at("other.toml"), "x").unwrap();
        let _ = fs::read(at("config.toml"));
        assert!(!settles(&mut w, QUIET), "another file, or reading ours");
        fs::write(at("config.toml"), "a = 1").unwrap();
        assert!(settles(&mut w, SOON), "written");
        fs::write(at("tmp"), "a = 2").unwrap();
        fs::rename(at("tmp"), at("config.toml")).unwrap();
        assert!(settles(&mut w, SOON), "replaced");
        fs::write(at("dots/keys.toml"), "a = 3").unwrap();
        assert!(settles(&mut w, SOON), "through a link");
        fs::write(at("later.toml"), "").unwrap();
        assert!(settles(&mut w, SOON), "a missing import made");

        w.follow(&[at("config.toml")]);
        fs::write(at("dots/keys.toml"), "a = 4").unwrap();
        assert!(!settles(&mut w, QUIET), "no longer imported");
    }

    #[test]
    fn what_changed_includes_values_typed_under_a_row() {
        let a = Settings::default();
        assert!(changed_keys(&a, &a.clone()).is_empty());
        let b = Settings { history: false, ..a.clone() };
        assert_eq!(changed_keys(&a, &b), vec![Key::History]);
        use scene::settings::{Corners, Proxy};
        let a = Settings { corners: Corners::Custom, proxy: Proxy::Custom, ..a };
        let b = Settings { corner_radius: 2, proxy_server: "h:1".into(), ..a.clone() };
        assert_eq!(changed_keys(&a, &b), vec![Key::Proxy, Key::Corners]);
    }
}
