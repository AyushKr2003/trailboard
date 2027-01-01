//! The desktop's look and settings, followed live where the system says when
//! they change. Each system has its own `Desktop` with the same methods, and
//! its own `reduced_motion`.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

use notify::event::{AccessKind, AccessMode, EventKind};

#[cfg(target_os = "linux")]
pub use linux::{Desktop, reduced_motion};
#[cfg(windows)]
pub use windows::{Desktop, reduced_motion};

/// Whether a watched path's event can change what it holds. Opening and
/// reading don't: reading the theme (`Desktop::read`) opens the files it
/// watches, and counting that as a change re-read them every 80 ms, waking
/// the app for a frame each time.
pub(crate) fn changes_files(kind: &EventKind) -> bool {
    !matches!(kind, EventKind::Access(a) if *a != AccessKind::Close(AccessMode::Write))
}

#[cfg(test)]
mod tests {
    use notify::event::{AccessKind, AccessMode, CreateKind, EventKind, ModifyKind};

    #[test]
    fn reading_the_theme_is_no_change() {
        assert!(!super::changes_files(&EventKind::Access(AccessKind::Open(AccessMode::Any))));
        assert!(!super::changes_files(&EventKind::Access(AccessKind::Close(AccessMode::Read))));
        assert!(!super::changes_files(&EventKind::Access(AccessKind::Read)));
        assert!(super::changes_files(&EventKind::Access(AccessKind::Close(AccessMode::Write))));
        assert!(super::changes_files(&EventKind::Modify(ModifyKind::Any)));
        assert!(super::changes_files(&EventKind::Create(CreateKind::File)));
    }
}
