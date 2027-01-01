//! The user's config file, `$XDG_CONFIG_HOME/trailboard/config.toml` (M14):
//! settings, theme overrides, keys and aliases, in one file or split over
//! several with `import`.
//!
//! ```toml
//! version = 1
//! import = ["keys.toml", "~/dotfiles/theme.toml"]
//!
//! [search]
//! engine = "duckduckgo"
//! [[search.keywords]]
//! keyword = "gh"
//! name = "GitHub"
//! url = "https://github.com/search?q={}"
//!
//! [privacy]
//! history = true
//!
//! [theme]
//! mode = "follow"
//! accent = "#7aa2f7"
//!
//! [keys.page]             # or [keys."board,page"]
//! gs = "open https://web.archive.org/web/{url}"
//! d = ""                  # unbinds
//!
//! [aliases]
//! play = "run mpv {hint-url}"
//! ```
//!
//! **Imports** are read in the order listed, each over the one before, and
//! the importing file goes over them all. Tables merge key by key. A path is
//! relative to the file that names it; `~/` is the home folder. Imports may
//! import; a loop is reported and not followed.
//!
//! **Reads are forgiving.** A wrong value or unknown name is a [`Problem`]
//! with its file and line, and leaves what was there before it (an import's
//! value, else the default). An import that is missing or isn't TOML is a
//! problem too, and the rest still loads. Only a `config.toml` that can't be
//! used at all is an error, so the caller can keep the last good config.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use scene::keys;
use scene::search::{self, Keyword};
use scene::settings::{Key, MAX_CORNER_RADIUS, Settings};
use scene::userkeys::{self, Entry, Keys};
use toml_edit::{Document, Item, TableLike};

pub const FILE: &str = "config.toml";
pub const CONFIG_VERSION: i64 = 1;

/// The most files one config reads, imports of imports included.
const MAX_FILES: usize = 64;

/// The palette colours `[theme]` can set.
pub const THEME_COLOURS: [&str; 12] =
    ["accent", "background", "foreground", "selection", "muted", "red", "green", "yellow", "orange", "blue", "magenta", "cyan"];

/// A setting with one value. Its name is the one `settings.json` had.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Key(Key),
    ProxyServer,
    CornerRadius,
}

/// Where each setting goes: table, name, setting.
pub(crate) const FIELDS: [(&str, &str, Field); 26] = [
    ("search", "engine", Field::Key(Key::Search)),
    ("general", "new_card", Field::Key(Key::NewCard)),
    ("general", "default_zoom", Field::Key(Key::DefaultZoom)),
    ("general", "language", Field::Key(Key::Language)),
    ("general", "spellcheck", Field::Key(Key::Spellcheck)),
    ("general", "live_pages", Field::Key(Key::LivePages)),
    ("general", "scroll_speed", Field::Key(Key::ScrollSpeed)),
    ("look", "page_colours", Field::Key(Key::PageColours)),
    ("look", "corners", Field::Key(Key::Corners)),
    ("look", "corner_radius", Field::CornerRadius),
    ("look", "board_background", Field::Key(Key::Backdrop)),
    ("look", "space_panel", Field::Key(Key::SpacePanel)),
    ("look", "mode_label", Field::Key(Key::ModeLabel)),
    ("privacy", "history", Field::Key(Key::History)),
    ("privacy", "block_ads", Field::Key(Key::BlockAds)),
    ("privacy", "block_third_party_cookies", Field::Key(Key::ThirdPartyCookies)),
    ("privacy", "do_not_track", Field::Key(Key::DoNotTrack)),
    ("permissions", "javascript", Field::Key(Key::JavaScript)),
    ("permissions", "images", Field::Key(Key::Images)),
    ("permissions", "camera", Field::Key(Key::Camera)),
    ("permissions", "microphone", Field::Key(Key::Microphone)),
    ("permissions", "location", Field::Key(Key::Location)),
    ("permissions", "notifications", Field::Key(Key::Notifications)),
    ("network", "proxy", Field::Key(Key::Proxy)),
    ("network", "proxy_server", Field::ProxyServer),
    ("downloads", "download_to", Field::Key(Key::DownloadTo)),
];

/// A place in a config file (lines from 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub file: PathBuf,
    pub line: usize,
}

/// Something wrong in a config file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub at: Source,
    pub message: String,
}

impl fmt::Display for Problem {
    /// `keys.toml, line 4: …`
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = self.at.file.file_name().unwrap_or(self.at.file.as_os_str());
        write!(f, "{}, line {}: {}", name.to_string_lossy(), self.at.line, self.message)
    }
}

/// Whether the app is dark or light.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ThemeMode {
    /// As the desktop's theme is.
    #[default]
    Follow,
    Dark,
    Light,
}

/// `[theme]`: what to change in the desktop's palette.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Theme {
    pub mode: ThemeMode,
    /// By name, from [`THEME_COLOURS`].
    pub colours: BTreeMap<String, [u8; 3]>,
}

/// Everything the config files say, over the defaults.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    pub settings: Settings,
    pub theme: Theme,
    /// Keys and aliases, in the order they apply.
    pub entries: Vec<(Source, Entry)>,
    pub problems: Vec<Problem>,
    /// Every file named, missing ones too: what to watch for changes.
    pub files: Vec<PathBuf>,
    pub(crate) sources: BTreeMap<String, Source>,
}

impl Config {
    /// Where the value in use was set, by its full name (`privacy.history`,
    /// `theme.accent`, `search.keywords.gh`); `None` for a default.
    pub fn source(&self, name: &str) -> Option<&Source> {
        self.sources.get(name)
    }

    /// The default keys with the config's over them, and what is wrong in
    /// them beyond what reading found (a command that doesn't exist, …).
    pub fn keys(&self) -> (Keys, Vec<Problem>) {
        let numbered: Vec<(usize, Entry)> = self.entries.iter().enumerate().map(|(i, (_, e))| (i, e.clone())).collect();
        let (keys, errors) = Keys::build(&numbered);
        let problems = errors.into_iter().map(|(i, message)| Problem { at: self.entries[i].0.clone(), message }).collect();
        (keys, problems)
    }
}

/// `$XDG_CONFIG_HOME/trailboard/config.toml`.
pub fn path() -> PathBuf {
    crate::keyfile::path().with_file_name(FILE)
}

/// Reads the config at `path` and its imports. `None` if there is no such
/// file; an error if it can't be read, isn't TOML or is from a newer build.
pub fn load(path: &Path) -> Result<Option<Config>, Problem> {
    load_with(path, BTreeMap::new())
}

/// [`load`] with some files' text given (by canonical path, or the path as
/// it is for a file not there yet): how a change would read once written.
pub(crate) fn load_with(path: &Path, given: BTreeMap<PathBuf, String>) -> Result<Option<Config>, Problem> {
    let text = match read(path, &given) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(Problem { at: Source { file: path.into(), line: 1 }, message: format!("can't be read: {e}") }),
    };
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut loader = Loader { out: Config { files: vec![path.into()], ..Config::default() }, open: Vec::new(), read: 1, home, given };
    loader.file(path, &text)?;
    Ok(Some(loader.out))
}

/// A regular file's text (reading a pipe or a device could never end).
fn read(path: &Path, given: &BTreeMap<PathBuf, String>) -> io::Result<String> {
    if let Some(text) = given.get(&real(path)) {
        return Ok(text.clone());
    }
    if !fs::metadata(path)?.is_file() {
        return Err(io::Error::other("not a file"));
    }
    fs::read_to_string(path)
}

/// `path` with links followed, or as it is if it isn't there.
pub(crate) fn real(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.into())
}

/// The file an import names.
fn resolve(import: &str, from: &Path, home: Option<&Path>) -> PathBuf {
    match (import.strip_prefix("~/"), home) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => from.parent().unwrap_or(Path::new("")).join(import),
    }
}

/// One file's path and text, to say where things are in it.
#[derive(Clone, Copy)]
struct Doc<'a> {
    path: &'a Path,
    text: &'a str,
}

impl Doc<'_> {
    fn at(&self, span: Option<std::ops::Range<usize>>) -> Source {
        let start = span.map_or(0, |s| s.start).min(self.text.len());
        let line = self.text.as_bytes()[..start].iter().filter(|b| **b == b'\n').count() + 1;
        Source { file: self.path.into(), line }
    }

    /// Where `name` is written in `table`.
    fn key(&self, table: &dyn TableLike, name: &str) -> Source {
        self.at(table.get_key_value(name).and_then(|(k, item)| k.span().or_else(|| item.span())))
    }
}

struct Loader {
    out: Config,
    /// The files being read, each importing the next (canonical paths).
    open: Vec<PathBuf>,
    read: usize,
    home: Option<PathBuf>,
    given: BTreeMap<PathBuf, String>,
}

impl Loader {
    fn problem(&mut self, at: Source, message: impl Into<String>) {
        let p = Problem { at, message: message.into() };
        // A file imported twice says what is wrong in it once.
        if !self.out.problems.contains(&p) {
            self.out.problems.push(p);
        }
    }

    /// Applies a file: its imports, then what it says itself.
    fn file(&mut self, path: &Path, text: &str) -> Result<(), Problem> {
        let doc = Doc { path, text };
        let parsed = Document::parse(text).map_err(|e| Problem {
            at: doc.at(e.span()),
            message: format!("isn't valid TOML: {}", e.message().lines().collect::<Vec<_>>().join(", ")),
        })?;
        let root: &dyn TableLike = parsed.as_table();
        if let Some(v) = root.get("version") {
            let at = doc.key(root, "version");
            match v.as_integer() {
                Some(n) if n > CONFIG_VERSION => {
                    return Err(Problem { at, message: format!("version {n} is newer than this build reads ({CONFIG_VERSION})") });
                }
                Some(n) if n >= 1 => {}
                _ => self.problem(at, format!("version is a number, {CONFIG_VERSION} now")),
            }
        }
        self.open.push(real(path));
        if let Some(item) = root.get("import") {
            self.imports(doc, doc.key(root, "import"), item);
        }
        self.open.pop();

        for (name, item) in root.iter() {
            let at = doc.key(root, name);
            match name {
                "version" | "import" => {}
                "theme" | "keys" | "aliases" | "search" | "general" | "look" | "privacy" | "permissions" | "network" | "downloads" => {
                    let Some(table) = item.as_table_like() else {
                        self.problem(at, format!("{name} is a table: [{name}]"));
                        continue;
                    };
                    match name {
                        "theme" => self.theme(doc, table),
                        "keys" => self.key_tables(doc, table),
                        "aliases" => self.aliases(doc, table),
                        _ => self.settings(doc, name, table),
                    }
                }
                _ => self.problem(at, unknown(None, name)),
            }
        }
        Ok(())
    }

    fn imports(&mut self, doc: Doc, at: Source, item: &Item) {
        let Some(list) = item.as_array() else {
            return self.problem(at, "import is a list of files: [\"keys.toml\"]");
        };
        for v in list.iter() {
            let at = doc.at(v.span());
            let Some(name) = v.as_str().filter(|n| !n.is_empty()) else {
                self.problem(at, "an import is a file name in quotes");
                continue;
            };
            let path = resolve(name, doc.path, self.home.as_deref());
            if fs::canonicalize(&path).is_ok_and(|p| self.open.contains(&p)) {
                self.problem(at, format!("{name} imports itself, directly or through another file"));
                continue;
            }
            if self.read >= MAX_FILES {
                self.problem(at, format!("{name} isn't read: more than {MAX_FILES} files"));
                continue;
            }
            self.read += 1;
            if !self.out.files.contains(&path) {
                self.out.files.push(path.clone());
            }
            match read(&path, &self.given) {
                Ok(text) => {
                    if let Err(p) = self.file(&path, &text) {
                        self.problem(p.at, p.message);
                    }
                }
                Err(e) => self.problem(at, format!("can't read {name}: {e}")),
            }
        }
    }

    fn settings(&mut self, doc: Doc, section: &str, table: &dyn TableLike) {
        for (name, item) in table.iter() {
            let at = doc.key(table, name);
            if (section, name) == ("search", "keywords") {
                self.keywords(doc, at, item);
                continue;
            }
            let Some((_, _, field)) = FIELDS.iter().find(|(s, n, _)| (*s, *n) == (section, name)) else {
                self.problem(at, unknown(Some(section), name));
                continue;
            };
            match set(&mut self.out.settings, *field, item) {
                Ok(()) => {
                    self.out.sources.insert(format!("{section}.{name}"), at);
                }
                Err(wants) => self.problem(at, format!("{name} {wants}")),
            }
        }
    }

    /// The first list takes the default keywords' place; later files add to
    /// it or replace a keyword, and an empty list (`[]`) removes them all.
    fn keywords(&mut self, doc: Doc, at: Source, item: &Item) {
        const PREFIX: &str = "search.keywords";
        let rows: Vec<(Source, Option<&dyn TableLike>)> = if let Some(tables) = item.as_array_of_tables() {
            tables.iter().map(|t| (doc.at(t.span()), Some(t as &dyn TableLike))).collect()
        } else if let Some(list) = item.as_array() {
            list.iter().map(|v| (doc.at(v.span()), v.as_inline_table().map(|t| t as &dyn TableLike))).collect()
        } else {
            return self.problem(at, "keywords are tables: [[search.keywords]]");
        };
        if rows.is_empty() || !self.out.sources.contains_key(PREFIX) {
            self.out.settings.keywords.clear();
            self.out.sources.retain(|name, _| !name.starts_with(PREFIX));
        }
        self.out.sources.insert(PREFIX.into(), at);
        let mut here: Vec<String> = Vec::new();
        for (at, row) in rows {
            let Some(row) = row else {
                self.problem(at, "a keyword is a table: { keyword = \"gh\", name = \"GitHub\", url = \"https://…{}\" }");
                continue;
            };
            for (name, item) in row.iter() {
                if !matches!(name, "keyword" | "name" | "url") {
                    self.problem(doc.key(row, name), format!("a keyword has no “{name}” (keyword, name, url)"));
                } else if item.as_str().is_none() {
                    self.problem(doc.key(row, name), format!("{name} is text in quotes"));
                }
            }
            let text = |name: &str| row.get(name).and_then(Item::as_str).unwrap_or_default();
            match search::check(text("keyword"), text("name"), text("url")) {
                Ok(Keyword { key, .. }) if here.contains(&key) => self.problem(at, format!("keyword {key} is in this file twice; the first is used")),
                Ok(k) => {
                    here.push(k.key.clone());
                    self.out.sources.insert(format!("{PREFIX}.{}", k.key), at);
                    search::put(&mut self.out.settings.keywords, k);
                }
                Err(e) => self.problem(at, e),
            }
        }
    }

    fn theme(&mut self, doc: Doc, table: &dyn TableLike) {
        for (name, item) in table.iter() {
            let at = doc.key(table, name);
            if name == "mode" {
                self.out.theme.mode = match item.as_str() {
                    Some("follow") => ThemeMode::Follow,
                    Some("dark") => ThemeMode::Dark,
                    Some("light") => ThemeMode::Light,
                    _ => {
                        self.problem(at, "mode is one of \"follow\", \"dark\", \"light\"");
                        continue;
                    }
                };
            } else if THEME_COLOURS.contains(&name) {
                let Some(rgb) = item.as_str().and_then(hex) else {
                    self.problem(at, format!("{name} is a colour: \"#rrggbb\""));
                    continue;
                };
                self.out.theme.colours.insert(name.into(), rgb);
            } else {
                self.problem(at, format!("no theme colour “{name}” (mode, {})", THEME_COLOURS.join(", ")));
                continue;
            }
            self.out.sources.insert(format!("theme.{name}"), at);
        }
    }

    fn key_tables(&mut self, doc: Doc, tables: &dyn TableLike) {
        for (list, item) in tables.iter() {
            let at = doc.key(tables, list);
            let modes = match userkeys::modes(list) {
                Ok(m) => m,
                Err(e) => {
                    self.problem(at, e);
                    continue;
                }
            };
            let Some(table) = item.as_table_like() else {
                self.problem(at, format!("keys go in a table for their mode: [keys.{list}]"));
                continue;
            };
            let (mut binds, mut unbinds) = (Vec::new(), Vec::new());
            for (seq, item) in table.iter() {
                let at = doc.key(table, seq);
                let Some(target) = item.as_str() else {
                    self.problem(at, format!("{seq} needs a command in quotes (\"\" unbinds it)"));
                    continue;
                };
                match keys::parse(seq) {
                    Err(e) => self.problem(at, e),
                    Ok(keys) if target.trim().is_empty() => unbinds.push((at, Entry::Unbind { modes: modes.clone(), keys })),
                    Ok(keys) => binds.push((at, Entry::Bind { modes: modes.clone(), keys, target: target.into() })),
                }
            }
            // Unbinding a start (`;`) drops all under it: that comes first,
            // so a table's own bindings stay wherever they are written.
            for (at, e) in unbinds {
                // Unbound already by an import: nothing left to unbind.
                let Entry::Unbind { modes: m, keys: k } = &e else { continue };
                let last = self.out.entries.iter().rev().find(|(_, o)| match o {
                    Entry::Bind { modes, keys, .. } | Entry::Unbind { modes, keys } => keys.starts_with(k) && modes.iter().any(|x| m.contains(x)),
                    Entry::Alias { .. } => false,
                });
                if last.is_none_or(|(_, o)| *o != e) {
                    self.out.entries.push((at, e));
                }
            }
            self.out.entries.extend(binds);
        }
    }

    /// `""` removes an alias an import made.
    fn aliases(&mut self, doc: Doc, table: &dyn TableLike) {
        for (name, item) in table.iter() {
            let at = doc.key(table, name);
            let Some(target) = item.as_str() else {
                self.problem(at, format!("alias {name} needs a command in quotes"));
                continue;
            };
            self.out.entries.retain(|(_, e)| !matches!(e, Entry::Alias { name: n, .. } if n.to_lowercase() == name.to_lowercase()));
            if !target.trim().is_empty() {
                self.out.entries.push((at, Entry::Alias { name: name.into(), target: target.into() }));
            }
        }
    }
}

/// Sets one setting, or says what it wants.
fn set(s: &mut Settings, field: Field, item: &Item) -> Result<(), String> {
    let key = match field {
        Field::ProxyServer => {
            s.proxy_server = item.as_str().ok_or("is text in quotes")?.trim().into();
            return Ok(());
        }
        Field::CornerRadius => {
            let px = item.as_integer().and_then(|n| u8::try_from(n).ok()).filter(|n| *n <= MAX_CORNER_RADIUS);
            s.corner_radius = px.ok_or_else(|| format!("is a number from 0 to {MAX_CORNER_RADIUS}"))?;
            return Ok(());
        }
        Field::Key(k) => k,
    };
    let (id, wants) = if key.is_switch() {
        (item.as_bool().map(|b| if b { "on" } else { "off" }.to_string()), "is true or false".to_string())
    } else if matches!(key, Key::DefaultZoom | Key::LivePages) {
        let range = if key == Key::DefaultZoom { "25 to 500 (percent)" } else { "1 to 64" };
        (item.as_integer().map(|n| n.to_string()), format!("is a number from {range}"))
    } else {
        let ids: Vec<String> = s.choices(key).into_iter().map(|(id, _)| format!("\"{id}\"")).collect();
        (item.as_str().map(str::to_string), format!("is one of {}", ids.join(", ")))
    };
    let id = id.ok_or_else(|| wants.clone())?;
    // `choose` leaves a value it doesn't know alone.
    s.choose(key, &id);
    if s.choice(key) == id { Ok(()) } else { Err(wants) }
}

/// What to say of a name that isn't known, with where it belongs if it is
/// one from elsewhere or is written with dashes.
fn unknown(section: Option<&str>, name: &str) -> String {
    let plain = name.replace('-', "_").to_lowercase();
    if section.is_some() && matches!(plain.as_str(), "import" | "version") {
        return format!("{plain} goes at the top of the file, above the first [table]");
    }
    match FIELDS.iter().find(|(_, n, _)| *n == plain) {
        Some((s, n, _)) if Some(*s) == section => format!("no setting “{name}”; it is {n}"),
        Some((s, n, _)) => format!("{n} goes in [{s}]"),
        None => match section {
            Some(s) => format!("no setting “{name}” in [{s}]"),
            None => format!("nothing is called “{name}”"),
        },
    }
}

fn hex(s: &str) -> Option<[u8; 3]> {
    let h = s.strip_prefix('#').filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))?;
    let n = u32::from_str_radix(h, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

#[cfg(test)]
mod tests {
    use super::*;
    use scene::keys::{Action, Lookup};
    use scene::settings::*;
    use scene::userkeys::{Aliases, Mode};

    /// Writes `files` in a folder and loads its `config.toml`.
    fn load_all(files: &[(&str, &str)]) -> (tempfile::TempDir, Result<Option<Config>, Problem>) {
        let dir = tempfile::tempdir().unwrap();
        for (name, text) in files {
            let p = dir.path().join(name);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }
        let c = load(&dir.path().join(FILE));
        (dir, c)
    }

    fn good(files: &[(&str, &str)]) -> Config {
        load_all(files).1.unwrap().unwrap()
    }

    fn one(text: &str) -> Config {
        good(&[(FILE, text)])
    }

    /// (file name, line) of each problem.
    fn places(problems: &[Problem]) -> Vec<(String, usize)> {
        problems.iter().map(|p| (p.at.file.file_name().unwrap().to_string_lossy().into_owned(), p.at.line)).collect()
    }

    fn lines(c: &Config) -> Vec<usize> {
        c.problems.iter().map(|p| p.at.line).collect()
    }

    fn bound(k: &Keys, m: Mode, seq: &str) -> bool {
        matches!(k.table(m).lookup(&keys::parse(seq).unwrap()), Lookup::Exact(_) | Lookup::ExactAndPrefix(_))
    }

    /// The chain a user binding runs.
    fn chain(k: &Keys, m: Mode, seq: &str) -> String {
        match k.table(m).lookup(&keys::parse(seq).unwrap()) {
            Lookup::Exact(Action::Line(n)) | Lookup::ExactAndPrefix(Action::Line(n)) => k.lines[n as usize].1.clone(),
            _ => panic!("{seq} runs no line"),
        }
    }

    #[test]
    fn missing_and_empty_files() {
        assert_eq!(load_all(&[]).1, Ok(None));
        let c = one("");
        assert_eq!((&c.settings, &c.theme), (&Settings::default(), &Theme::default()));
        assert!(c.entries.is_empty() && c.problems.is_empty());
        assert_eq!(c.files.len(), 1);
    }

    #[test]
    fn every_setting_reads() {
        let c = one(r##"
version = 1
[general]
new_card = "start_page"
default_zoom = 125
language = "hi-IN"
spellcheck = false
live_pages = 3
scroll_speed = "faster"
[look]
page_colours = "dark"
corners = "custom"
corner_radius = 6
board_background = "photo"
space_panel = false
mode_label = "chip"
[privacy]
history = false
block_ads = false
block_third_party_cookies = true
do_not_track = true
[permissions]
javascript = false
images = false
camera = "allow"
microphone = "block"
location = "block"
notifications = "allow"
[network]
proxy = "custom"
proxy_server = "socks5://127.0.0.1:9050"
[downloads]
download_to = "ask"
[search]
engine = "kagi"
[[search.keywords]]
keyword = "x"
name = "X"
url = "https://x.example/?q={}"
"##);
        assert_eq!(c.problems, vec![]);
        let want = Settings {
            search: SearchEngine::Kagi,
            live_pages: 3,
            history: false,
            page_colours: PageColours::Dark,
            scroll_speed: ScrollSpeed::Faster,
            block_ads: false,
            new_card: NewCard::StartPage,
            default_zoom: 125,
            language: "hi-IN",
            spellcheck: false,
            block_third_party_cookies: true,
            do_not_track: true,
            javascript: false,
            images: false,
            camera: Permission::Allow,
            microphone: Permission::Block,
            location: Permission::Block,
            notifications: Permission::Allow,
            download_to: DownloadTo::Ask,
            proxy: Proxy::Custom,
            proxy_server: "socks5://127.0.0.1:9050".into(),
            space_panel: false,
            mode_label: ModeLabel::Chip,
            corners: Corners::Custom,
            corner_radius: 6,
            backdrop: Backdrop::Photo,
            keywords: vec![Keyword::new("x", "X", "https://x.example/?q={}")],
        };
        assert_eq!(c.settings, want);
        assert_eq!(c.source("privacy.history").unwrap().line, 18);
        assert_eq!(c.source("search.keywords.x").unwrap().line, 36);
        assert_eq!(c.source("theme.mode"), None);
        // No setting of the panel is left out.
        for k in Key::ALL {
            assert!(FIELDS.iter().any(|(_, _, f)| *f == Field::Key(k)), "{k:?}");
        }
    }

    #[test]
    fn the_guide_lists_every_setting_and_its_default() {
        let guide = include_str!("../../../docs/GUIDE.md");
        let mut section = "";
        let mut listed = Vec::new();
        for line in guide.lines().skip_while(|l| !l.starts_with("| Table | Key |")).skip(2).take_while(|l| l.starts_with('|')) {
            let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
            if !cells[0].is_empty() {
                section = cells[0].trim_matches(['`', '[', ']']);
            }
            let (name, default) = (cells[1].trim_matches('`'), cells[3].trim_matches('`'));
            let c = one(&format!("[{section}]\n{name} = {default}\n"));
            assert_eq!((c.problems, c.settings), (vec![], Settings::default()), "{line}");
            listed.push((section, name));
        }
        let mut all: Vec<(&str, &str)> = FIELDS.iter().map(|(s, n, _)| (*s, *n)).collect();
        listed.sort();
        all.sort();
        assert_eq!(listed, all);
        for c in THEME_COLOURS {
            assert!(guide.contains(&format!("`{c}`")), "{c}");
        }
    }

    #[test]
    fn bad_values_keep_their_defaults_and_say_their_line() {
        let c = one(r#"version = "one"
[general]
default_zoom = 9000
live_pages = 0
language = "xx"
spellcheck = "no"
scroll_speed = "fast"
[look]
corner_radius = 25
corners = 3
[privacy]
history = 0
block_ads = false
[network]
proxy_server = 9050
"#);
        assert_eq!(lines(&c), vec![1, 3, 4, 5, 6, 9, 10, 12, 15]);
        assert_eq!(c.settings, Settings { scroll_speed: ScrollSpeed::Fast, block_ads: false, ..Settings::default() });
        assert_eq!(c.problems[1].to_string(), "config.toml, line 3: default_zoom is a number from 25 to 500 (percent)");
        assert!(c.problems[6].message.contains("\"hyprland\""), "{}", c.problems[6]);
    }

    #[test]
    fn unknown_names_say_where_they_belong() {
        let c = one(r#"history = false
colour = 1
look = 3
[general]
import = ["keys.toml"]
default-zoom = 110
corners = "custom"
wobble = true
[wobble]
x = 1
"#);
        let said: Vec<&str> = c.problems.iter().map(|p| p.message.as_str()).collect();
        assert_eq!(
            said,
            vec![
                "history goes in [privacy]",
                "nothing is called “colour”",
                "look is a table: [look]",
                "import goes at the top of the file, above the first [table]",
                "no setting “default-zoom”; it is default_zoom",
                "corners goes in [look]",
                "no setting “wobble” in [general]",
                "nothing is called “wobble”",
            ]
        );
        assert_eq!(lines(&c), vec![1, 2, 3, 5, 6, 7, 8, 9]);
        assert_eq!(c.settings, Settings::default());
    }

    #[test]
    fn a_main_file_that_cannot_be_used_is_an_error() {
        let e = load_all(&[(FILE, "[privacy]\nhistory = false\nblock_ads = = 1\n")]).1.unwrap_err();
        assert_eq!(e.at.line, 3);
        assert!(e.message.starts_with("isn't valid TOML"), "{e}");
        // A name given twice isn't TOML either.
        assert_eq!(load_all(&[(FILE, "[look]\ncorner_radius = 1\ncorner_radius = 2\n")]).1.unwrap_err().at.line, 3);
        let e = load_all(&[(FILE, "# mine\nversion = 2\n")]).1.unwrap_err();
        assert_eq!((e.at.line, e.message.contains("newer")), (2, true));
        let dir = tempfile::tempdir().unwrap();
        assert!(load(dir.path()).unwrap_err().message.contains("not a file"));
    }

    #[test]
    fn theme_overrides() {
        let c = one("[theme]\nmode = \"dark\"\naccent = \"#7aA2f7\"\nred = \"red\"\nblue = \"#12345\"\npink = \"#ffffff\"\n");
        assert_eq!(c.theme, Theme { mode: ThemeMode::Dark, colours: BTreeMap::from([("accent".into(), [0x7a, 0xa2, 0xf7])]) });
        assert_eq!(lines(&c), vec![4, 5, 6]);
        let c = one("theme = { mode = \"dim\", cyan = \"#000001\" }\n");
        assert_eq!((c.theme.mode, c.theme.colours["cyan"]), (ThemeMode::Follow, [0, 0, 1]));
        assert_eq!(lines(&c), vec![1]);
    }

    #[test]
    fn keys_and_aliases() {
        let c = one(r#"[keys.page]
";v" = "hint play"
";" = ""
"<C-p>" = "run mpv {url}"
"<Nope>" = "close"
x = 4
gz = "frobnicate"
[keys."board,page"]
gs = "open https://e.com/{url} | tidy"
[keys.nowhere]
x = "close"
[aliases]
play = "run mpv {hint-url}"
"#);
        assert_eq!(lines(&c), vec![5, 6, 10]);
        let (k, problems) = c.keys();
        assert_eq!(places(&problems), vec![(FILE.to_string(), 7)], "{problems:?}");
        assert_eq!(chain(&k, Mode::Page, ";v"), "hint play", "kept though ; is unbound below it");
        assert!(bound(&k, Mode::Board, "gs") && bound(&k, Mode::Page, "gs") && bound(&k, Mode::Page, "<C-p>"));
        assert_eq!(k.aliases.get("play"), Some("run mpv {hint-url}"));
    }

    #[test]
    fn keywords() {
        // None given: the defaults. An empty list: none.
        assert_eq!(one("[search]\nengine = \"bing\"\n").settings.keywords, search::defaults());
        assert!(one("[search]\nkeywords = []\n").settings.keywords.is_empty());
        let c = one(r#"[search]
keywords = [
  { keyword = "GH", url = "https://github.com/search?q={}" },
  { keyword = "a b", url = "https://x/?q={}" },
  { keyword = "gh", url = "https://y/?q={}" },
  7,
  { keyword = "z", url = "https://z/?q={}", colour = "red" },
]
"#);
        assert_eq!(c.settings.keywords, vec![Keyword::new("gh", "github.com", "https://github.com/search?q={}"), Keyword::new("z", "z", "https://z/?q={}")]);
        assert_eq!(lines(&c), vec![4, 5, 6, 7]);
    }

    #[test]
    fn imports_merge_in_order_under_the_main_file() {
        let c = good(&[
            (
                FILE,
                r##"import = ["a.toml", "sub/b.toml"]
[privacy]
history = false
[look]
corners = "wavy"
[theme]
accent = "#000003"
[keys.page]
gs = "close"
d = ""
[[search.keywords]]
keyword = "two"
url = "https://main/?q={}"
"##,
            ),
            (
                "a.toml",
                r##"[privacy]
history = true
block_ads = false
[general]
live_pages = 2
[theme]
accent = "#000001"
red = "#000001"
[keys.page]
gs = "reload"
d = ""
[aliases]
play = "run mpv {url}"
[[search.keywords]]
keyword = "one"
url = "https://a/?q={}"
[[search.keywords]]
keyword = "two"
url = "https://a/?q={}"
"##,
            ),
            // Relative to its own folder.
            ("sub/b.toml", "import = [\"c.toml\"]\n[general]\nlive_pages = 4\n[theme]\nred = \"#000002\"\n[aliases]\nPlay = \"\"\n"),
            ("sub/c.toml", "[general]\nlive_pages = 8\ndefault_zoom = 150\n[look]\ncorners = \"hyprland\"\n"),
        ]);
        // The main file's bad value leaves the import's.
        assert_eq!(places(&c.problems), vec![(FILE.to_string(), 5)]);
        let s = &c.settings;
        assert_eq!((s.history, s.block_ads, s.live_pages, s.default_zoom, s.corners), (false, false, 4, 150, Corners::Hyprland));
        assert_eq!((c.theme.colours["accent"], c.theme.colours["red"]), ([0, 0, 3], [0, 0, 2]));
        assert_eq!(s.keywords, vec![Keyword::new("one", "a", "https://a/?q={}"), Keyword::new("two", "main", "https://main/?q={}")]);
        let (k, problems) = c.keys();
        assert_eq!(problems, vec![], "d unbound twice is no problem");
        assert!(!bound(&k, Mode::Page, "d"));
        assert_eq!(k.aliases, Aliases::default());
        let (only, _) = one("[keys.page]\ngs = \"close\"\n").keys();
        assert_eq!(k.page.lookup(&keys::parse("gs").unwrap()), only.page.lookup(&keys::parse("gs").unwrap()));

        let from = |name: &str| {
            let s = c.source(name).unwrap();
            (s.file.file_name().unwrap().to_string_lossy().into_owned(), s.line)
        };
        assert_eq!(from("privacy.history"), (FILE.into(), 3));
        assert_eq!(from("privacy.block_ads"), ("a.toml".into(), 3));
        assert_eq!(from("general.live_pages"), ("b.toml".into(), 3));
        assert_eq!(from("look.corners"), ("c.toml".into(), 5));
        assert_eq!(from("search.keywords.one"), ("a.toml".into(), 14));
        assert_eq!(from("search.keywords.two"), (FILE.into(), 11));
        assert_eq!(c.files.len(), 4);
    }

    #[test]
    fn broken_imports_are_reported_and_the_rest_loads() {
        let c = good(&[
            (FILE, "import = [\n  \"gone.toml\",\n  \"bad.toml\",\n  \"new.toml\",\n  7,\n  \"loop.toml\",\n  \"fine.toml\",\n]\n[general]\nlive_pages = 3\n"),
            ("bad.toml", "[general]\ndefault_zoom = \n"),
            ("new.toml", "version = 9\n"),
            ("loop.toml", "import = [\"config.toml\", \"loop.toml\"]\n[privacy]\nhistory = false\n"),
            ("fine.toml", "[general]\ndefault_zoom = 150\n"),
        ]);
        let mut at = places(&c.problems);
        at.sort();
        let want = [("bad.toml", 2), (FILE, 2), (FILE, 5), ("loop.toml", 1), ("loop.toml", 1), ("new.toml", 1)];
        assert_eq!(at, want.map(|(f, l)| (f.to_string(), l)));
        assert_eq!((c.settings.live_pages, c.settings.default_zoom, c.settings.history), (3, 150, false));
        assert!(c.files.iter().any(|f| f.ends_with("gone.toml")), "watched, so making it is seen");
        assert_eq!(lines(&one("import = \"keys.toml\"\n")), vec![1]);
    }

    #[test]
    fn many_imports_stop() {
        // Each file imports the next twice: 2^20 reads if nothing stopped it.
        let files: Vec<(String, String)> =
            (0..20).map(|i| (if i == 0 { FILE.into() } else { format!("{i}.toml") }, format!("import = [\"{0}.toml\", \"{0}.toml\"]\n", i + 1))).collect();
        let files: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), b.as_str())).chain([("20.toml", "")]).collect();
        let c = good(&files);
        assert!(c.problems.iter().any(|p| p.message.contains("more than 64 files")));
    }

    #[test]
    fn import_paths() {
        let (from, home) = (Path::new("/c/trailboard/config.toml"), Some(Path::new("/home/me")));
        assert_eq!(resolve("keys.toml", from, home), Path::new("/c/trailboard/keys.toml"));
        assert_eq!(resolve("~/dots/t.toml", from, home), Path::new("/home/me/dots/t.toml"));
        assert_eq!(resolve("/etc/t.toml", from, home), Path::new("/etc/t.toml"));
    }
}
