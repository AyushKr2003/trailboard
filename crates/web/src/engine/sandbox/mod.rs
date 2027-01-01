//! Chromium's sandbox. On Linux Chromium confines its renderers either with
//! unprivileged user namespaces (plus seccomp-bpf) or, where a kernel or
//! AppArmor forbids those, with a setuid-root `chrome-sandbox` helper beside
//! the executable. When it can use neither it aborts ("No usable sandbox!"),
//! so we look first and run without the sandbox, loudly, rather than not at all.
//! On Windows it needs CEF's own start-up program, which Trailboard doesn't use
//! yet (PLAN.md M17, step 2), so it is off there.
//! `TRAILBOARD_NO_SANDBOX=1` turns it off on purpose (for debugging).

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

use std::path::PathBuf;

#[cfg(target_os = "linux")]
pub use linux::detect;
#[cfg(windows)]
pub use windows::detect;

/// How Chromium's child processes are confined.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sandbox {
    /// User, PID and network namespaces, the way Chromium prefers.
    Namespaces,
    /// The setuid-root helper at this path.
    Setuid(PathBuf),
    /// No sandbox.
    Off(Why),
}

/// Why the sandbox is off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// `TRAILBOARD_NO_SANDBOX` asked for it.
    OptOut,
    /// No user namespaces, and no setuid helper (missing, or not root-owned 4755).
    Unavailable,
    /// Trailboard can't start it on this system yet (Windows).
    NotYet,
}

impl Sandbox {
    pub fn is_on(&self) -> bool {
        !matches!(self, Sandbox::Off(_))
    }

    /// One line for the log.
    pub fn describe(&self) -> String {
        match self {
            Sandbox::Namespaces => "sandbox: on (user namespaces)".into(),
            Sandbox::Setuid(p) => format!("sandbox: on (setuid helper {})", p.display()),
            Sandbox::Off(Why::OptOut) => "sandbox: off (TRAILBOARD_NO_SANDBOX)".into(),
            Sandbox::Off(Why::Unavailable) => "sandbox: OFF, pages run unconfined: this system allows no \
                 unprivileged user namespaces and there is no root-owned, setuid `chrome-sandbox` \
                 beside the executable"
                .into(),
            Sandbox::Off(Why::NotYet) => "sandbox: OFF, pages run unconfined: Trailboard can't start it on this system yet".into(),
        }
    }

    /// Its value in the settings panel.
    pub fn summary(&self) -> &'static str {
        match self {
            Sandbox::Namespaces => "On · user namespaces",
            Sandbox::Setuid(_) => "On · setuid helper",
            Sandbox::Off(Why::OptOut) => "Off · TRAILBOARD_NO_SANDBOX",
            Sandbox::Off(Why::Unavailable) => "Off · not supported here",
            Sandbox::Off(Why::NotYet) => "Off · not ready on this system",
        }
    }

    /// What it means, shown when its row in the settings panel is picked.
    pub fn explain(&self) -> &'static str {
        match self {
            Sandbox::Namespaces => "Pages run in Chromium's sandbox, confined with user namespaces and seccomp",
            Sandbox::Setuid(_) => "Pages run in Chromium's sandbox, through the setuid chrome-sandbox helper",
            Sandbox::Off(Why::OptOut) => "Sandbox off for this run because TRAILBOARD_NO_SANDBOX is set",
            Sandbox::Off(Why::Unavailable) => {
                "Off: no unprivileged user namespaces here, and chrome-sandbox isn't setuid root · see the README"
            }
            Sandbox::Off(Why::NotYet) => "Off: Trailboard can't start Chromium's sandbox on this system yet",
        }
    }

    /// The sandbox is off because the system can't run it (not by choice):
    /// worth telling the user about once.
    pub fn unsupported(&self) -> bool {
        matches!(self, Sandbox::Off(Why::Unavailable | Why::NotYet))
    }
}

/// What a `chrome-sandbox` file looks like, as far as Chromium cares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Helper {
    pub owner_root: bool,
    pub setuid: bool,
    pub executable: bool,
}

impl Helper {
    fn usable(self) -> bool {
        self.owner_root && self.setuid && self.executable
    }
}

/// Pure choice, in Chromium's own order: namespaces first, then the helper.
pub fn choose(opt_out: bool, namespaces: bool, helper: Option<(PathBuf, Helper)>) -> Sandbox {
    if opt_out {
        return Sandbox::Off(Why::OptOut);
    }
    if namespaces {
        return Sandbox::Namespaces;
    }
    match helper {
        Some((path, h)) if h.usable() => Sandbox::Setuid(path),
        _ => Sandbox::Off(Why::Unavailable),
    }
}

/// `TRAILBOARD_NO_SANDBOX` set to anything but empty or `0`.
pub fn opted_out(value: Option<&str>) -> bool {
    value.is_some_and(|v| !v.is_empty() && v != "0")
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: Helper = Helper { owner_root: true, setuid: true, executable: true };

    fn helper(h: Helper) -> Option<(PathBuf, Helper)> {
        Some((PathBuf::from("/usr/lib/trailboard/chrome-sandbox"), h))
    }

    #[test]
    fn namespaces_preferred_over_helper() {
        assert_eq!(choose(false, true, helper(GOOD)), Sandbox::Namespaces);
        assert_eq!(choose(false, true, None), Sandbox::Namespaces);
    }

    #[test]
    fn helper_when_no_namespaces() {
        assert_eq!(
            choose(false, false, helper(GOOD)),
            Sandbox::Setuid(PathBuf::from("/usr/lib/trailboard/chrome-sandbox"))
        );
    }

    #[test]
    fn unusable_helper_means_off() {
        for h in [
            Helper { owner_root: false, ..GOOD },
            Helper { setuid: false, ..GOOD },
            Helper { executable: false, ..GOOD },
        ] {
            assert_eq!(choose(false, false, helper(h)), Sandbox::Off(Why::Unavailable));
        }
        assert_eq!(choose(false, false, None), Sandbox::Off(Why::Unavailable));
    }

    #[test]
    fn opt_out_wins() {
        assert_eq!(choose(true, true, helper(GOOD)), Sandbox::Off(Why::OptOut));
        assert!(!Sandbox::Off(Why::OptOut).is_on());
        assert!(Sandbox::Namespaces.is_on());
    }

    #[test]
    fn off_without_asking_is_unsupported() {
        assert!(Sandbox::Off(Why::Unavailable).unsupported());
        assert!(Sandbox::Off(Why::NotYet).unsupported());
        assert!(!Sandbox::Off(Why::OptOut).unsupported());
        assert!(!Sandbox::Namespaces.unsupported());
        assert!(!Sandbox::Setuid(PathBuf::from("/x")).unsupported());
        assert!(Sandbox::Off(Why::Unavailable).summary().starts_with("Off"));
        assert!(Sandbox::Setuid(PathBuf::from("/x")).summary().starts_with("On"));
    }

    #[test]
    fn opt_out_values() {
        assert!(!opted_out(None));
        assert!(!opted_out(Some("")));
        assert!(!opted_out(Some("0")));
        assert!(opted_out(Some("1")));
        assert!(opted_out(Some("yes")));
    }
}
