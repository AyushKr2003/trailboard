//! The user's folders, on each system. Everything that needs the home, the
//! config or the data folder asks here.
//!
//! Linux: `$HOME` and the XDG folders. Windows: the profile folder,
//! `%APPDATA%\Trailboard` (config) and `%LOCALAPPDATA%\Trailboard` (data);
//! `XDG_CONFIG_HOME` and `XDG_DATA_HOME` still win, so tests can point a run
//! elsewhere the same way.

use std::path::PathBuf;

/// The app's folder inside the system's config and data folders.
#[cfg(not(windows))]
const APP: &str = "trailboard";
#[cfg(windows)]
const APP: &str = "Trailboard";

/// An environment variable as a path, if it is set.
fn var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from)
}

/// The home folder: `$HOME`, or `%USERPROFILE%` on Windows.
pub fn home() -> Option<PathBuf> {
    var(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
}

/// The app's config folder: `$XDG_CONFIG_HOME/trailboard`.
pub fn config_dir() -> PathBuf {
    var("XDG_CONFIG_HOME").filter(|p| p.is_absolute()).unwrap_or_else(config_base).join(APP)
}

/// The app's data folder: `$XDG_DATA_HOME/trailboard`.
pub fn data_dir() -> PathBuf {
    var("XDG_DATA_HOME").unwrap_or_else(data_base).join(APP)
}

#[cfg(not(windows))]
fn config_base() -> PathBuf {
    home().unwrap_or_else(|| PathBuf::from("/")).join(".config")
}

#[cfg(not(windows))]
fn data_base() -> PathBuf {
    home().unwrap_or_else(|| PathBuf::from("/tmp")).join(".local/share")
}

#[cfg(windows)]
fn config_base() -> PathBuf {
    var("APPDATA").unwrap_or_else(|| home().unwrap_or_else(std::env::temp_dir).join("AppData").join("Roaming"))
}

#[cfg(windows)]
fn data_base() -> PathBuf {
    var("LOCALAPPDATA").unwrap_or_else(|| home().unwrap_or_else(std::env::temp_dir).join("AppData").join("Local"))
}

/// Folders Windows keeps track of: they can be moved (OneDrive does), so
/// they are asked for rather than put together from the profile's path.
#[cfg(windows)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Known {
    Desktop,
    Documents,
    Downloads,
    Pictures,
}

#[cfg(windows)]
impl Known {
    /// Where the folder is now, else its usual place in the profile.
    pub fn path(self) -> PathBuf {
        self.ask().unwrap_or_else(|| home().unwrap_or_else(std::env::temp_dir).join(format!("{self:?}")))
    }

    fn ask(self) -> Option<PathBuf> {
        use std::os::windows::ffi::OsStringExt;
        use windows_sys::Win32::System::Com::CoTaskMemFree;
        use windows_sys::Win32::UI::Shell::{
            FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Pictures, SHGetKnownFolderPath,
        };
        let id = match self {
            Known::Desktop => FOLDERID_Desktop,
            Known::Documents => FOLDERID_Documents,
            Known::Downloads => FOLDERID_Downloads,
            Known::Pictures => FOLDERID_Pictures,
        };
        let mut wide = std::ptr::null_mut();
        // SAFETY: `wide` gets a NUL-terminated string that is ours to free
        // with CoTaskMemFree, whether or not the call succeeded.
        unsafe {
            let ok = SHGetKnownFolderPath(&id, 0, std::ptr::null_mut(), &mut wide) == 0;
            let path = (ok && !wide.is_null()).then(|| {
                let len = (0..).take_while(|&i| *wide.add(i) != 0).count();
                PathBuf::from(std::ffi::OsString::from_wide(std::slice::from_raw_parts(wide, len)))
            });
            CoTaskMemFree(wide.cast());
            path
        }
    }
}
