//! Starting other programs: the desktop's app for a file, and programs that
//! outlive a keypress in our window.

use std::process::Command;

/// Keeps what is sent to our own process group (Ctrl+C in the terminal
/// Trailboard was started from) away from `command`.
#[cfg(unix)]
pub(crate) fn own_group(command: &mut Command) -> &mut Command {
    use std::os::unix::process::CommandExt;
    command.process_group(0)
}

/// Keeps what is sent to our own process group (Ctrl+C in the console
/// Trailboard was started from) away from `command`.
#[cfg(windows)]
pub(crate) fn own_group(command: &mut Command) -> &mut Command {
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::System::Threading::CREATE_NEW_PROCESS_GROUP;
    command.creation_flags(CREATE_NEW_PROCESS_GROUP)
}

/// Opens a file or folder in the desktop's app for it (`xdg-open`, or what
/// Windows has for it; `TRAILBOARD_OPENER` for tests), without waiting.
pub(crate) fn open_externally(path: &str) {
    let opener = std::env::var("TRAILBOARD_OPENER").ok().filter(|o| !o.is_empty());
    let path = path.to_string();
    std::thread::spawn(move || {
        let Some(opener) = opener.or_else(system_opener) else { return shell_open(&path) };
        let run = Command::new(&opener)
            .arg(&path)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .status();
        match run {
            Ok(s) if s.success() => {}
            Ok(s) => log::warn!("{opener} {path:?}: {s}"),
            Err(e) => log::warn!("{opener} {path:?}: {e}"),
        }
    });
}

/// The program that opens files here; `None` where the system does it itself.
fn system_opener() -> Option<String> {
    (!cfg!(windows)).then(|| "xdg-open".into())
}

#[cfg(not(windows))]
fn shell_open(_path: &str) {}

#[cfg(windows)]
fn shell_open(path: &str) {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let file = wide(path);
    let null = std::ptr::null();
    // SAFETY: `file` ends in NUL; everything else may be null.
    let code = unsafe { ShellExecuteW(std::ptr::null_mut(), null, file.as_ptr(), null, null, SW_SHOWNORMAL) };
    // 32 and below are errors.
    if code as usize <= 32 {
        log::warn!("can't open {path:?} (error {})", code as usize);
    }
}

/// `s` as Windows' functions take text: UTF-16 ending in NUL.
#[cfg(windows)]
pub(crate) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
