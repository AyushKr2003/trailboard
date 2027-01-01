//! The user's key file, `$XDG_CONFIG_HOME/trailboard/keys` (M12 step 10):
//! plain text, one entry a line, our own format. `scene::userkeys` gives
//! the entries meaning; this reads them and says which lines are wrong.
//!
//! ```text
//! # A comment (a whole line).
//! bind page gs open https://web.archive.org/web/{url}
//! bind board,page <C-p> run mpv {url}
//! unbind page d
//! alias play run mpv {hint-url}
//! bind page ;v hint play
//! ```
//!
//! Up to 0.3.0 this was the user's key file. Now keys live in `config.toml`
//! and the file is read once, to move them there (`configwrite`); `:bind`,
//! `:unbind` and `:alias` still read their line here.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use scene::keys;
use scene::userkeys::{self, Entry};

pub const FILE: &str = "keys";

/// `$XDG_CONFIG_HOME/trailboard/keys` (`~/.config/trailboard/keys`).
pub fn path() -> PathBuf {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/")).join(".config"));
    config.join("trailboard").join(FILE)
}

/// What the file holds: its entries and its bad lines, each with its
/// number (from 1).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Read {
    pub entries: Vec<(usize, Entry)>,
    pub errors: Vec<(usize, String)>,
}

/// Reads `text`: every good line is an entry, every bad one an error.
pub fn parse(text: &str) -> Read {
    let mut out = Read::default();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(Some(e)) => out.entries.push((i + 1, e)),
            Ok(None) => {}
            Err(msg) => out.errors.push((i + 1, msg)),
        }
    }
    out
}

/// One line: `None` for a blank line or a comment.
pub fn parse_line(line: &str) -> Result<Option<Entry>, String> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return Ok(None);
    }
    let (word, rest) = split(line);
    let entry = match word {
        "bind" => {
            let (modes, keys, target) = mode_keys(rest, "bind")?;
            if target.is_empty() {
                return Err(format!("bind {} needs a command after the keys", keys::display(&keys)));
            }
            Entry::Bind { modes, keys, target: target.to_string() }
        }
        "unbind" => {
            let (modes, keys, extra) = mode_keys(rest, "unbind")?;
            if !extra.is_empty() {
                return Err(format!("unbind takes modes and keys only, not “{extra}”"));
            }
            Entry::Unbind { modes, keys }
        }
        "alias" => {
            let (name, target) = split(rest);
            if name.is_empty() || target.is_empty() {
                return Err("alias needs a name and a command".into());
            }
            Entry::Alias { name: name.to_string(), target: target.to_string() }
        }
        other => return Err(format!("“{other}” isn't bind, unbind or alias")),
    };
    Ok(Some(entry))
}

fn split(s: &str) -> (&str, &str) {
    let s = s.trim();
    s.split_once(char::is_whitespace).map_or((s, ""), |(a, b)| (a, b.trim()))
}

fn mode_keys<'a>(rest: &'a str, word: &str) -> Result<(Vec<userkeys::Mode>, Vec<keys::Chord>, &'a str), String> {
    let (modes, rest) = split(rest);
    let (seq, rest) = split(rest);
    if modes.is_empty() || seq.is_empty() {
        return Err(format!("{word} needs modes and keys ({word} page gs …)"));
    }
    Ok((userkeys::modes(modes)?, keys::parse(seq)?, rest))
}

/// Reads the file at `path`; a missing file is no entries.
pub fn load(path: &Path) -> io::Result<Read> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(parse(&text)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Read::default()),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scene::userkeys::Mode;

    #[test]
    fn lines_read_into_entries() {
        let r = parse(
            "# note\n\
             \n\
             bind board,page gs  open https://e.com/{url} | tidy\n\
             unbind page d\n\
             alias Play run mpv {hint-url}\n\
             bind page <C-p>\n\
             bind nowhere x close\n\
             unbind page d extra\n\
             frobnicate\n\
             bind page <Nope> close\n\
             alias lonely\n",
        );
        assert_eq!(
            r.entries,
            vec![
                (3, Entry::Bind { modes: vec![Mode::Board, Mode::Page], keys: keys::parse("gs").unwrap(), target: "open https://e.com/{url} | tidy".into() }),
                (4, Entry::Unbind { modes: vec![Mode::Page], keys: keys::parse("d").unwrap() }),
                (5, Entry::Alias { name: "Play".into(), target: "run mpv {hint-url}".into() }),
            ]
        );
        assert_eq!(r.errors.iter().map(|(n, _)| *n).collect::<Vec<_>>(), vec![6, 7, 8, 9, 10, 11]);
        assert!(r.errors[1].1.contains("nowhere"));
        assert!(r.errors[4].1.contains("Nope"));
    }

    #[test]
    fn a_missing_file_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join(FILE);
        assert_eq!(load(&p).unwrap(), Read::default());
        fs::write(&p, "bind page x close\n").unwrap();
        assert_eq!(load(&p).unwrap().entries.len(), 1);
    }
}
