//! Gives the memory malloc holds free back to the system once the app
//! settles. CEF's browser side and ours allocate through glibc, which keeps
//! freed pages; after a start or a burst of page loads ~13 MB of them stay
//! resident for good (PLAN.md M16). `malloc_trim` returns them, but it
//! locks each arena while it walks it, so it runs only after a quiet spell,
//! once per spell. The renderer's spare window-sized textures go then too
//! (`Renderer::release_spare`).

use std::time::{Duration, Instant};

/// How long nothing must happen (no paint, no page event) before a trim.
pub const QUIET: Duration = Duration::from_secs(5);

pub struct Trim {
    /// `web::activity()` when last seen.
    seen: u64,
    /// When it last changed.
    since: Instant,
    /// Whether this quiet spell is still owed a trim.
    armed: bool,
}

impl Trim {
    pub fn new(now: Instant) -> Self {
        Self { seen: 0, since: now, armed: true }
    }

    /// Whether to trim now, given the activity counter; the loop calls this
    /// at least once a second.
    pub fn due(&mut self, now: Instant, activity: u64) -> bool {
        if activity != self.seen {
            self.seen = activity;
            self.since = now;
            self.armed = true;
            return false;
        }
        if self.armed && now.saturating_duration_since(self.since) >= QUIET {
            self.armed = false;
            return true;
        }
        false
    }
}

/// Returns malloc's free pages to the system; how long it took. Only glibc
/// keeps them for good, so elsewhere there is nothing to do.
pub fn trim() -> Duration {
    let start = Instant::now();
    #[cfg(target_os = "linux")]
    // SAFETY: malloc_trim only touches glibc's own arenas, under their locks.
    unsafe { libc::malloc_trim(0) };
    start.elapsed()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_once_after_a_quiet_spell() {
        let t0 = Instant::now();
        let mut t = Trim::new(t0);
        assert!(!t.due(t0 + Duration::from_secs(1), 7), "activity starts the spell");
        assert!(!t.due(t0 + Duration::from_secs(5), 7), "not quiet long enough");
        assert!(t.due(t0 + Duration::from_secs(6), 7));
        assert!(!t.due(t0 + Duration::from_secs(20), 7), "once per spell");
        assert!(!t.due(t0 + Duration::from_secs(21), 8), "activity again");
        assert!(t.due(t0 + Duration::from_secs(26), 8), "a new spell, a new trim");
    }

    #[test]
    fn never_trims_while_busy() {
        let t0 = Instant::now();
        let mut t = Trim::new(t0);
        for i in 0..100 {
            assert!(!t.due(t0 + Duration::from_millis(i * 100), i));
        }
    }
}
