//! Writing `config.toml` (M14): making the first one, from the files used up
//! to 0.3.0 if they are there, and saving settings changed in the app.
//!
//! **The first one** ([`start`]) has every setting: those at their default
//! commented out, so an import or a later default still counts, and the rest
//! set. `settings.json` and `keys` are then renamed to `*.bak`; they are not
//! read again.
//!
//! **Saving** ([`save`]) edits only the values that changed, each in the file
//! that sets it (`Config::source`), else in `config.toml`; comments, order
//! and blank lines stay. The result is read back before anything is written,
//! so a file never ends up broken, and a file that is broken already is left
//! for the user to mend.
//!
//! The config last read or saved without trouble is kept merged in
//! `$DATA/config.good.toml`. A `config.toml` that can't be used at start
//! falls back to it, not to the defaults: one typo must not turn a proxy
//! off or history on.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use scene::keys;
use scene::search::{self, Keyword};
use scene::settings::{Key, Settings};
use scene::userkeys::{Entry, Mode};
use toml_edit::{ArrayOfTables, DocumentMut, InlineTable, Item, Table, TableLike, Value};

use crate::config::{self, Config, FIELDS, Field, THEME_COLOURS, Theme, ThemeMode};
use crate::{keyfile, settings, write_atomic};

const GOOD: &str = "config.good.toml";
const KEYWORDS: &str = "search.keywords";

/// The config at start.
pub struct Started {
    pub config: Config,
    /// What to tell the user if the file couldn't be used or made.
    pub error: Option<String>,
}

/// Reads the config, making it if there is none.
pub fn start(data_dir: &Path) -> Started {
    start_at(&config::path(), &keyfile::path(), data_dir)
}

/// The settings [`start`] will give, without writing anything.
pub fn peek(data_dir: &Path) -> Settings {
    match config::load(&config::path()) {
        Ok(Some(c)) => c.settings,
        Ok(None) => settings::load_settings(data_dir),
        Err(_) => last_good(data_dir).unwrap_or_default().settings,
    }
}

/// Reads the config again while the app runs.
pub fn reload(path: &Path, data_dir: &Path) -> Result<Option<Config>, config::Problem> {
    let config = config::load(path)?;
    if let Some(c) = &config {
        keep_good(data_dir, c);
    }
    Ok(config)
}

fn last_good(data_dir: &Path) -> Option<Config> {
    config::load(&data_dir.join(GOOD)).ok().flatten()
}

fn keep_good(data_dir: &Path, c: &Config) {
    let entries: Vec<&Entry> = c.entries.iter().map(|(_, e)| e).collect();
    let text = compose("# The last config.toml that worked, kept by Trailboard. Edits here are lost.\n", &c.settings, &c.theme, &entries, &[]);
    let path = data_dir.join(GOOD);
    if fs::read_to_string(&path).is_ok_and(|now| now == text) {
        return;
    }
    if let Err(e) = write_atomic(&path, text.as_bytes()) {
        log::warn!("{}: {e}", path.display());
    }
}

fn start_at(path: &Path, old_keys: &Path, data_dir: &Path) -> Started {
    match config::load(path) {
        Ok(Some(config)) => {
            keep_good(data_dir, &config);
            Started { config, error: None }
        }
        Ok(None) => first(path, old_keys, data_dir),
        Err(p) => {
            let (config, using) = match last_good(data_dir) {
                Some(c) => (c, "the last good config"),
                None => (Config::default(), "the defaults"),
            };
            Started { config: Config { files: vec![path.into()], ..config }, error: Some(format!("{p} · using {using}")) }
        }
    }
}

/// Makes the first `config.toml`, from the old files if there are any.
fn first(path: &Path, old_keys: &Path, data_dir: &Path) -> Started {
    let old_settings = settings::settings_path(data_dir);
    let set = settings::load_settings(data_dir);
    let (read, keys_read) = match keyfile::load(old_keys) {
        Ok(r) => (r, true),
        Err(e) => {
            log::warn!("{}: {e}", old_keys.display());
            (keyfile::Read::default(), false)
        }
    };
    let entries: Vec<&Entry> = read.entries.iter().map(|(_, e)| e).collect();
    let lines = if read.errors.is_empty() { Vec::new() } else { fs::read_to_string(old_keys).unwrap_or_default().lines().map(str::to_string).collect() };
    let wrong: Vec<String> = read.errors.iter().map(|(n, e)| format!("{} ({e})", lines.get(n - 1).map_or("", |l| l.trim()))).collect();
    let text = compose(HEADER, &set, &Theme::default(), &entries, &wrong);
    // Read from the text, so it is the same whether or not it can be written.
    let config = match config::load_with(path, BTreeMap::from([(config::real(path), text.clone())])) {
        Ok(Some(c)) if c.settings == set => c,
        other => {
            log::error!("config: the first {} reads back wrong: {other:?}", path.display());
            return Started { config: Config { settings: set, ..Config::default() }, error: Some("Couldn't make config.toml · see the log".into()) };
        }
    };
    if let Err(e) = write_atomic(path, text.as_bytes()) {
        log::warn!("{}: {e}", path.display());
        return Started { config, error: Some(format!("Couldn't make config.toml: {e}")) };
    }
    log::info!("config: made {}", path.display());
    for (old, done) in [(old_settings.as_path(), true), (old_keys, keys_read)] {
        if done && old.exists() {
            match retire(old) {
                Ok(to) => log::info!("config: moved {} into it; the old file is {}", old.display(), to.display()),
                Err(e) => log::warn!("{}: {e}", old.display()),
            }
        }
    }
    keep_good(data_dir, &config);
    Started { config, error: None }
}

/// Renames a file to `*.bak` (`*.bak2`… if there is one already).
fn retire(old: &Path) -> io::Result<PathBuf> {
    let name = |n: usize| {
        let mut s = old.as_os_str().to_owned();
        s.push(if n == 1 { ".bak".to_string() } else { format!(".bak{n}") });
        PathBuf::from(s)
    };
    let to = (1..).map(name).find(|p| fs::symlink_metadata(p).is_err()).expect("some name is free");
    fs::rename(old, &to)?;
    Ok(to)
}

const HEADER: &str = "\
# Trailboard's config: settings, keys and theme, in TOML (https://toml.io).
# A line starting with # is a note; the settings below that do show their
# default. Saving this file applies it at once; settings changed in the app
# are written here too.
#
# To split it over files, name them here; this file goes over them:
# import = [\"keys.toml\", \"~/dotfiles/theme.toml\"]

";

const KEYS_HELP: &str = "
# Keys, a table for each mode: board, page, insert, hints, command, visual
# ([keys.\"board,page\"] is both). A command is a key's name (scroll-down,
# next-card; F1 lists what keys do), an alias or a : command line, several
# with |. \"\" unbinds. Write <C-d> Ctrl+D, <A-x> Alt+X, <S-Tab>, <Space>,
# <F5>, <lt> for <. {url} and {title} are the current page's, {hint-url} the
# link chosen by :hint.
#
# [keys.page]
# gs = \"open https://web.archive.org/web/{url}\"
# \";v\" = \"hint play\"
# d = \"\"
#
# [aliases]
# play = \"run mpv {hint-url}\"
";

/// A whole config file.
fn compose(header: &str, s: &Settings, theme: &Theme, entries: &[&Entry], wrong: &[String]) -> String {
    let mut out = format!("{header}version = {}\n", config::CONFIG_VERSION);
    let default = Settings::default();
    for section in ["general", "look", "privacy", "permissions", "network", "downloads", "search"] {
        let _ = writeln!(out, "\n[{section}]");
        for (_, name, field) in FIELDS.iter().filter(|(t, ..)| *t == section) {
            let value = value_of(s, *field);
            let off = if value.to_string() == value_of(&default, *field).to_string() { "# " } else { "" };
            let _ = writeln!(out, "{off}{name} = {value}{}", choices(s, *field));
        }
    }
    if s.keywords == search::defaults() {
        out.push_str("# Your own keywords, in place of the built-in ones (gh, w, yt…):\n# [[search.keywords]]\n# keyword = \"gh\"\n# name = \"GitHub\"\n# url = \"https://github.com/search?q={}\"\n");
    } else if s.keywords.is_empty() {
        out.push_str("keywords = []\n");
    }
    if s.keywords != search::defaults() {
        for k in &s.keywords {
            let _ = writeln!(out, "\n[[search.keywords]]\nkeyword = {}\nname = {}\nurl = {}", text(&k.key), text(&k.name), text(&k.url));
        }
    }

    out.push_str("\n# Colours over the desktop theme's.\n[theme]\n");
    match theme.mode {
        ThemeMode::Follow => out.push_str("# mode = \"follow\" # or dark, light\n"),
        ThemeMode::Dark => out.push_str("mode = \"dark\"\n"),
        ThemeMode::Light => out.push_str("mode = \"light\"\n"),
    }
    if theme.colours.is_empty() {
        let _ = writeln!(out, "# accent = \"#7aa2f7\" # also {}", THEME_COLOURS[1..].join(", "));
    }
    for (name, [r, g, b]) in &theme.colours {
        let _ = writeln!(out, "{name} = \"#{r:02x}{g:02x}{b:02x}\"");
    }

    out.push_str(KEYS_HELP);
    if !wrong.is_empty() {
        out.push('\n');
    }
    for w in wrong {
        let line: String = w.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
        let _ = writeln!(out, "# Wrong in the old keys file: {line}");
    }
    for mode in Mode::ALL {
        let rows = mode_rows(mode, entries);
        if !rows.is_empty() {
            let _ = writeln!(out, "\n[keys.{}]", mode.name());
            for (seq, target) in rows {
                let _ = writeln!(out, "{} = {}", name(&seq), text(&target));
            }
        }
    }
    let mut aliases: Vec<(String, &str)> = Vec::new();
    for e in entries {
        if let Entry::Alias { name, target } = e {
            aliases.retain(|(n, _)| *n != name.to_lowercase());
            aliases.push((name.to_lowercase(), target));
        }
    }
    if !aliases.is_empty() {
        out.push_str("\n[aliases]\n");
        for (n, target) in aliases {
            let _ = writeln!(out, "{} = {}", name(&n), text(target));
        }
    }
    out
}

/// What `entries` come to in one mode, as its table's rows. In a table each
/// name is there once and unbinding comes first, so what a later line undoes
/// is left out.
fn mode_rows(mode: Mode, entries: &[&Entry]) -> Vec<(String, String)> {
    let mut rows: Vec<(Vec<keys::Chord>, &str)> = Vec::new();
    for e in entries {
        match e {
            Entry::Bind { modes, keys, target } if modes.contains(&mode) => {
                // Over an unbinding, the binding alone would leave what was
                // under it (`;v` under `;`); `Bind` takes the same keys only.
                rows.retain(|(k, _)| k != keys);
                rows.push((keys.clone(), target));
            }
            Entry::Unbind { modes, keys } if modes.contains(&mode) => {
                rows.retain(|(k, _)| !k.starts_with(keys));
                rows.push((keys.clone(), ""));
            }
            _ => {}
        }
    }
    rows.into_iter().map(|(k, t)| (keys::display(&k), t.to_string())).collect()
}

/// A string as TOML writes it.
fn text(s: &str) -> String {
    Value::from(s).to_string()
}

/// A name as TOML writes it: bare if it can be.
fn name(s: &str) -> String {
    let bare = !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if bare { s.into() } else { text(s) }
}

fn value_of(s: &Settings, field: Field) -> Value {
    match field {
        Field::ProxyServer => s.proxy_server.as_str().into(),
        Field::CornerRadius => i64::from(s.corner_radius).into(),
        Field::Key(k) if k.is_switch() => (s.choice(k) == "on").into(),
        Field::Key(Key::DefaultZoom) => i64::from(s.default_zoom).into(),
        Field::Key(Key::LivePages) => (s.live_pages as i64).into(),
        Field::Key(k) => s.choice(k).into(),
    }
}

/// A note of the other values, for a short list of choices.
fn choices(s: &Settings, field: Field) -> String {
    let Field::Key(k) = field else { return String::new() };
    if k.is_switch() || matches!(k, Key::DefaultZoom | Key::LivePages) {
        return String::new();
    }
    let now = s.choice(k);
    let others: Vec<String> = s.choices(k).into_iter().map(|(id, _)| id).filter(|id| *id != now).collect();
    if others.len() > 5 { String::new() } else { format!(" # or {}", others.join(", ")) }
}

/// Files being edited, by the path the config names them with.
struct Edits(BTreeMap<PathBuf, DocumentMut>);

impl Edits {
    fn doc(&mut self, file: &Path) -> Result<&mut DocumentMut, String> {
        if !self.0.contains_key(file) {
            let said = |e: &dyn std::fmt::Display| format!("{}: {e}", file.display());
            let doc = fs::read_to_string(file).map_err(|e| said(&e))?.parse::<DocumentMut>().map_err(|e| said(&e.message()))?;
            self.0.insert(file.into(), doc);
        }
        Ok(self.0.get_mut(file).expect("just put there"))
    }
}

/// Writes what differs between `old` (as last read or saved) and `new` to
/// the config at `path`. Nothing is written if it can't all be.
pub fn save(path: &Path, data_dir: &Path, old: &Settings, new: &Settings) -> Result<(), String> {
    if old == new {
        return Ok(());
    }
    // As it is now: the user may have edited it since.
    let Some(now) = config::load(path).map_err(|p| p.to_string())? else {
        let text = compose(HEADER, new, &Theme::default(), &[], &[]);
        write_atomic(path, text.as_bytes()).map_err(|e| e.to_string())?;
        if let Ok(Some(c)) = config::load(path) {
            keep_good(data_dir, &c);
        }
        return Ok(());
    };
    let mut edits = Edits(BTreeMap::new());
    let differs = |a: &Settings, b: &Settings, f: Field| value_of(a, f).to_string() != value_of(b, f).to_string();
    let changed: Vec<Field> = FIELDS.iter().map(|(.., f)| *f).filter(|f| differs(old, new, *f)).collect();
    for (section, name, field) in FIELDS.iter().filter(|(.., f)| changed.contains(f) && differs(&now.settings, new, *f)) {
        let file = now.source(&format!("{section}.{name}")).map_or(path, |s| &s.file);
        put(table(edits.doc(file)?, section)?, name, value_of(new, *field));
    }
    let keywords = old.keywords != new.keywords;
    if keywords {
        save_keywords(&mut edits, path, &now, &old.keywords, &new.keywords)?;
    }

    let texts: Vec<(PathBuf, String)> = edits.0.iter().map(|(file, doc)| (config::real(file), doc.to_string())).collect();
    let after = config::load_with(path, texts.iter().cloned().collect()).map_err(|p| p.to_string())?.unwrap_or_default();
    let missed = changed.iter().any(|f| differs(&after.settings, new, *f));
    let rows_missed = keywords
        && (new.keywords.iter().any(|k| !old.keywords.contains(k) && !after.settings.keywords.contains(k))
            || old.keywords.iter().any(|k| !has(&new.keywords, &k.key) && has(&after.settings.keywords, &k.key)));
    if missed || rows_missed {
        return Err("config.toml doesn't take the change; edit it by hand".into());
    }
    for (file, text) in &texts {
        write_same(file, text).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    keep_good(data_dir, &after);
    Ok(())
}

/// Replaces a file's text, keeping its permissions.
fn write_same(file: &Path, text: &str) -> io::Result<()> {
    let mode = fs::metadata(file)?.permissions();
    write_atomic(file, text.as_bytes())?;
    fs::set_permissions(file, mode)
}

/// The table `[section]`, added at the end if the file has none.
fn table<'a>(doc: &'a mut DocumentMut, section: &str) -> Result<&'a mut dyn TableLike, String> {
    if !doc.contains_key(section) {
        // Notes at the file's end stay above the new table.
        let end = doc.trailing().as_str().unwrap_or_default().to_string();
        let gap = if doc.is_empty() && end.is_empty() { "" } else { "\n" };
        let mut t = Table::new();
        t.decor_mut().set_prefix(format!("{end}{gap}"));
        doc.set_trailing("");
        doc.insert(section, Item::Table(t));
    }
    doc.get_mut(section).and_then(Item::as_table_like_mut).ok_or_else(|| format!("{section} isn't a table in the config"))
}

/// Sets `name`, keeping the note beside a value already there.
fn put(t: &mut dyn TableLike, name: &str, mut value: Value) {
    match t.get_mut(name) {
        Some(Item::Value(v)) => {
            *value.decor_mut() = v.decor().clone();
            *v = value;
        }
        Some(item) => *item = Item::Value(value),
        None => {
            t.insert(name, Item::Value(value));
        }
    }
}

fn has(list: &[Keyword], key: &str) -> bool {
    list.iter().any(|k| k.key == key)
}

fn save_keywords(edits: &mut Edits, main: &Path, now: &Config, old: &[Keyword], new: &[Keyword]) -> Result<(), String> {
    if now.source(KEYWORDS).is_none() {
        // The built-in ones were in use: the file gets the whole list.
        let t = table(edits.doc(main)?, "search")?;
        if new.is_empty() {
            put(t, "keywords", Value::Array(Default::default()));
        }
        new.iter().for_each(|k| add_row(t, k));
        return Ok(());
    }
    let gone: Vec<&str> = old.iter().filter(|k| !has(new, &k.key)).map(|k| k.key.as_str()).collect();
    if !gone.is_empty() {
        for file in &now.files {
            // One under it would show again: it goes from every file.
            if let Ok(doc) = edits.doc(file)
                && let Some(t) = doc.get_mut("search").and_then(Item::as_table_like_mut)
            {
                remove_rows(t, &gone);
            }
        }
    }
    for k in new.iter().filter(|k| !old.contains(k)) {
        let file = now.source(&format!("{KEYWORDS}.{}", k.key)).map_or(main, |s| &s.file);
        let t = table(edits.doc(file)?, "search")?;
        if !edit_row(t, k) {
            add_row(t, k);
        }
    }
    if new.is_empty() {
        let t = table(edits.doc(main)?, "search")?;
        t.remove("keywords");
        put(t, "keywords", Value::Array(Default::default()));
    }
    Ok(())
}

fn is_key(row: &dyn TableLike, key: &str) -> bool {
    row.get("keyword").and_then(Item::as_str).is_some_and(|k| k.trim().to_lowercase() == key)
}

/// Removes the rows for `gone`, and a list left with none: an empty one
/// would remove the imports' too.
fn remove_rows(t: &mut dyn TableLike, gone: &[&str]) {
    let stays = |row: &dyn TableLike| !gone.iter().any(|k| is_key(row, k));
    let emptied = match t.get_mut("keywords") {
        Some(Item::ArrayOfTables(rows)) => {
            rows.retain(|r| stays(r));
            rows.is_empty()
        }
        Some(Item::Value(Value::Array(rows))) if !rows.is_empty() => {
            rows.retain(|v| v.as_inline_table().is_none_or(|r| stays(r)));
            rows.is_empty()
        }
        _ => false,
    };
    if emptied {
        t.remove("keywords");
    }
}

/// Changes the row for `k`, if there is one.
fn edit_row(t: &mut dyn TableLike, k: &Keyword) -> bool {
    let row: Option<&mut dyn TableLike> = match t.get_mut("keywords") {
        Some(Item::ArrayOfTables(rows)) => rows.iter_mut().map(|r| r as &mut dyn TableLike).find(|r| is_key(*r, &k.key)),
        Some(Item::Value(Value::Array(rows))) => {
            rows.iter_mut().filter_map(Value::as_inline_table_mut).map(|r| r as &mut dyn TableLike).find(|r| is_key(*r, &k.key))
        }
        _ => None,
    };
    let Some(row) = row else { return false };
    for (name, value) in [("name", &k.name), ("url", &k.url)] {
        if row.get(name).and_then(Item::as_str) != Some(value) {
            put(row, name, value.as_str().into());
        }
    }
    true
}

fn add_row(t: &mut dyn TableLike, k: &Keyword) {
    let cells = [("keyword", &k.key), ("name", &k.name), ("url", &k.url)];
    if let Some(Item::Value(Value::Array(rows))) = t.get_mut("keywords")
        && !rows.is_empty()
    {
        rows.push(Value::InlineTable(cells.into_iter().map(|(n, v)| (n, Value::from(v.as_str()))).collect::<InlineTable>()));
        return;
    }
    if !matches!(t.get("keywords"), Some(Item::ArrayOfTables(_))) {
        t.remove("keywords");
        t.insert("keywords", Item::ArrayOfTables(ArrayOfTables::new()));
    }
    if let Some(Item::ArrayOfTables(rows)) = t.get_mut("keywords") {
        let mut row = Table::new();
        for (n, v) in cells {
            row.insert(n, Item::Value(v.as_str().into()));
        }
        rows.push(row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::FILE;
    use scene::settings::*;
    use scene::userkeys::Keys;

    struct Place {
        dir: tempfile::TempDir,
    }

    impl Place {
        fn new(files: &[(&str, &str)]) -> Place {
            let p = Place { dir: tempfile::tempdir().unwrap() };
            fs::create_dir_all(p.at("data")).unwrap();
            for (name, text) in files {
                fs::write(p.at(name), text).unwrap();
            }
            p
        }
        fn at(&self, name: &str) -> PathBuf {
            self.dir.path().join(name)
        }
        fn read(&self, name: &str) -> String {
            fs::read_to_string(self.at(name)).unwrap()
        }
        fn start(&self) -> Started {
            start_at(&self.at(FILE), &self.at("keys"), &self.at("data"))
        }
        fn load(&self) -> Config {
            config::load(&self.at(FILE)).unwrap().unwrap()
        }
        /// Changes the settings as the app would.
        fn change(&self, f: impl FnOnce(&mut Settings)) -> Result<(), String> {
            let old = self.start().config.settings;
            let mut new = old.clone();
            f(&mut new);
            save(&self.at(FILE), &self.at("data"), &old, &new)
        }
    }

    fn entries(c: &Config) -> Vec<&Entry> {
        c.entries.iter().map(|(_, e)| e).collect()
    }

    #[test]
    fn a_first_start_writes_the_defaults_commented() {
        let p = Place::new(&[]);
        let s = p.start();
        assert!(s.error.is_none());
        assert_eq!((&s.config.settings, s.config.problems.len()), (&Settings::default(), 0));
        let text = p.read(FILE);
        for (_, name, _) in FIELDS {
            assert!(text.contains(&format!("\n# {name} = ")), "{name}\n{text}");
        }
        assert!(text.contains("# corners = \"rounded\" # or hyprland, custom\n"), "{text}");
        // Every example in it works once its # goes.
        let on: String = text
            .lines()
            .map(|l| l.strip_prefix("# ").filter(|r| (r.contains(" = ") || r.starts_with('[')) && !r.starts_with("import")).unwrap_or(l))
            .map(|l| if l.starts_with("([keys") { format!("# {l}\n") } else { format!("{l}\n") })
            .collect();
        fs::write(p.at(FILE), &on).unwrap();
        let c = p.load();
        assert_eq!(c.problems, vec![], "{on}");
        assert_eq!(c.keys().1, vec![]);
        assert_eq!(c.settings.keywords.len(), 1);
    }

    #[test]
    fn old_files_move_in() {
        let keys = "bind board,page gs open https://e.com/{url} | tidy\n\
            bind page x close\nunbind page x\nbind page x reload\n\
            bind page ;v hint play\nunbind page ;\nbind page ;w close\n\
            unbind page d\nfrobnicate \u{1b}me\nalias Play run mpv \"{hint-url}\" '\\d'\nbind insert <F9> run foot\nbind page <lt> close\n";
        let p = Place::new(&[
            ("data/settings.json", r#"{"version":2,"history":false,"default_zoom":110,"proxy":"custom","proxy_server":"h:1","keywords":[{"keyword":"x","name":"a \"b\"","url":"https://x/?q={}"}]}"#),
            ("keys", keys),
        ]);
        let want = settings::load_settings(&p.at("data"));
        let (want_keys, _) = Keys::build(&keyfile::parse(keys).entries);
        let s = p.start();
        assert!(s.error.is_none(), "{:?}", s.error);
        assert_eq!(s.config.settings, want);
        assert_eq!(s.config.problems, vec![]);
        let (got, wrong) = s.config.keys();
        assert_eq!(wrong, vec![]);
        for m in Mode::ALL {
            for seq in ["gs", "x", ";v", ";w", "d", "<F9>", "<lt>", "j"] {
                let chain = |k: &Keys| match k.table(m).lookup(&keys::parse(seq).unwrap()) {
                    keys::Lookup::Exact(keys::Action::Line(n)) => k.lines[n as usize].1.clone(),
                    other => format!("{other:?}"),
                };
                assert_eq!(chain(&got), chain(&want_keys), "{} {seq}", m.name());
            }
        }
        assert_eq!(got.aliases, want_keys.aliases);
        let text = p.read(FILE);
        assert!(text.contains("history = false\n") && text.contains("# block_ads = true\n"), "{text}");
        assert!(text.contains("# Wrong in the old keys file: frobnicate  me"), "{text}");
        // The old files are backups now, and a second start reads the new one.
        assert!(!p.at("keys").exists() && !p.at("data/settings.json").exists());
        assert_eq!(p.read("keys.bak"), keys);
        assert!(p.at("data/settings.json.bak").exists());
        let again = p.start().config;
        assert_eq!((again.settings, p.read(FILE)), (want, text));
    }

    #[test]
    fn a_backup_is_never_written_over() {
        let p = Place::new(&[("keys", "alias b close\n"), ("keys.bak", "mine")]);
        p.start();
        assert_eq!((p.read("keys.bak"), p.read("keys.bak2")), ("mine".into(), "alias b close\n".into()));
    }

    #[test]
    fn a_broken_file_falls_back_to_the_last_good_one() {
        let good = "import = [\"k.toml\"]\n[privacy]\nhistory = false\n[theme]\nmode = \"dark\"\nred = \"#0a0b0c\"\n";
        let p = Place::new(&[(FILE, good), ("k.toml", "[keys.page]\n\";\" = \"\"\n\";v\" = \"close\"\n[aliases]\nq = \"close\"\n")]);
        let first = p.start().config;
        fs::write(p.at(FILE), "[privacy\nhistory = false\n").unwrap();
        let s = p.start();
        assert!(s.error.as_ref().unwrap().ends_with("using the last good config"), "{:?}", s.error);
        assert_eq!((&s.config.settings, &s.config.theme), (&first.settings, &first.theme));
        assert_eq!(entries(&s.config), entries(&first));
        assert_eq!(first.entries.len(), 3);
        // Saving leaves the broken file for the user.
        let e = save(&p.at(FILE), &p.at("data"), &Settings::default(), &first.settings).unwrap_err();
        assert!(e.contains("line 1"), "{e}");
        assert_eq!(p.read(FILE), "[privacy\nhistory = false\n");
    }

    #[test]
    fn a_change_edits_one_value() {
        let before = "# mine\nversion = 1\n\n[privacy] # quiet\nblock_ads = true   # no ads\nhistory   = false # never\n\n# zoom\n[general]\ndefault_zoom = 110\n# the end\n";
        let p = Place::new(&[(FILE, before)]);
        p.change(|s| s.history = true).unwrap();
        assert_eq!(p.read(FILE), before.replace("history   = false # never", "history   = true # never"));
        // One not there yet goes in its table, and a table not there at the end.
        p.change(|s| {
            s.do_not_track = true;
            s.corners = Corners::Custom;
            s.corner_radius = 4;
        })
        .unwrap();
        let text = p.read(FILE);
        assert!(text.contains("# never\ndo_not_track = true\n\n# zoom\n[general]"), "{text}");
        assert!(text.ends_with("default_zoom = 110\n# the end\n\n[look]\ncorners = \"custom\"\ncorner_radius = 4\n"), "{text}");
        // A bad value is replaced; nothing changed writes nothing.
        fs::write(p.at(FILE), "privacy.history = 3\n").unwrap();
        p.change(|s| s.history = false).unwrap();
        assert_eq!(p.read(FILE), "privacy.history = false\n");
        p.change(|_| {}).unwrap();
    }

    #[test]
    fn changes_to_the_first_file() {
        let p = Place::new(&[]);
        p.start();
        for k in Key::ALL {
            p.change(|s| assert!(s.step(k, 1) || s.step(k, -1), "{k:?}")).unwrap();
        }
        let c = p.load();
        assert_eq!(c.problems, vec![]);
        assert!(!c.settings.history && c.settings.search != SearchEngine::DuckDuckGo);
        // A config removed while running is made again.
        fs::remove_file(p.at(FILE)).unwrap();
        save(&p.at(FILE), &p.at("data"), &Settings::default(), &c.settings).unwrap();
        assert_eq!(p.load().settings, c.settings);
    }

    #[cfg(unix)]
    #[test]
    fn a_change_goes_to_the_file_that_sets_it() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let main = "import = [\"a.toml\"]\n[look]\ncorner_radius = 3\n";
        let p = Place::new(&[(FILE, main), ("real.toml", "[privacy]\nhistory = true # shared\n")]);
        symlink(p.at("real.toml"), p.at("a.toml")).unwrap();
        fs::set_permissions(p.at("real.toml"), fs::Permissions::from_mode(0o600)).unwrap();
        p.change(|s| s.history = false).unwrap();
        assert_eq!(p.read("real.toml"), "[privacy]\nhistory = false # shared\n");
        assert!(fs::symlink_metadata(p.at("a.toml")).unwrap().is_symlink(), "a linked dotfile stays a link");
        assert_eq!(fs::metadata(p.at("real.toml")).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(p.read(FILE), main);
        // Edited by hand since the app read it: only the app's change goes in.
        let old = p.load().settings;
        fs::write(p.at(FILE), main.replace('3', "7")).unwrap();
        save(&p.at(FILE), &p.at("data"), &old, &Settings { block_ads: false, ..old.clone() }).unwrap();
        let now = p.load().settings;
        assert_eq!((now.corner_radius, now.block_ads), (7, false));
    }

    #[test]
    fn keywords_save_by_row() {
        let k = |key: &str, url: &str| Keyword::new(key, key, url);
        // From the built-in list: all of it is written.
        let p = Place::new(&[]);
        p.start();
        p.change(|s| search::put(&mut s.keywords, k("zz", "https://z/?q={}"))).unwrap();
        assert_eq!(p.load().settings.keywords.len(), search::defaults().len() + 1);
        p.change(|s| s.keywords.clear()).unwrap();
        assert!(p.load().settings.keywords.is_empty());
        p.change(|s| s.keywords.push(k("one", "https://1/?q={}"))).unwrap();
        assert_eq!(p.load().settings.keywords, vec![k("one", "https://1/?q={}")]);
        p.change(|s| s.keywords = search::defaults()).unwrap();
        assert_eq!(p.load().settings.keywords, search::defaults());

        // Over two files, notes kept.
        let p = Place::new(&[
            (FILE, "import = [\"a.toml\"]\n[[search.keywords]]\nkeyword = \"two\" # b\nname = \"two\"\nurl = \"https://main/?q={}\"\n"),
            (
                "a.toml",
                "[search]\nkeywords = [\n  # first\n  { keyword = \"one\", name = \"one\", url = \"https://a/?q={}\" },\n  { keyword = \"two\", url = \"https://a/?q={}\" },\n]\n",
            ),
        ]);
        p.change(|s| search::put(&mut s.keywords, k("one", "https://new/?q={}"))).unwrap();
        assert!(p.read("a.toml").contains("  # first\n  { keyword = \"one\", name = \"one\", url = \"https://new/?q={}\" },\n"), "{}", p.read("a.toml"));
        p.change(|s| search::put(&mut s.keywords, k("three", "https://3/?q={}"))).unwrap();
        assert!(p.read(FILE).contains("two\" # b\n") && p.read(FILE).contains("three"));
        // Removed from both, or the import's would show again.
        p.change(|s| s.keywords.retain(|k| k.key != "two")).unwrap();
        assert_eq!(p.load().settings.keywords, vec![k("one", "https://new/?q={}"), k("three", "https://3/?q={}")]);
        p.change(|s| s.keywords.retain(|k| k.key != "three")).unwrap();
        assert_eq!(p.load().settings.keywords, vec![k("one", "https://new/?q={}")]);
        p.change(|s| s.keywords.clear()).unwrap();
        assert!(p.load().settings.keywords.is_empty());
        // An engine set beside rows with no [search] of their own.
        fs::write(p.at(FILE), "[[search.keywords]]\nkeyword = \"a\"\nurl = \"https://a/?q={}\"\n").unwrap();
        p.change(|s| s.search = SearchEngine::Bing).unwrap();
        let s = p.load().settings;
        assert_eq!((s.search, s.keywords.len()), (SearchEngine::Bing, 1), "{}", p.read(FILE));
    }
}
