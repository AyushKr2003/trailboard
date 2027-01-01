//! Looks at what this Linux allows: user namespaces, or the setuid helper.

use std::os::unix::fs::MetadataExt;
use std::path::Path;

use super::{choose, Helper, opted_out, Sandbox};

/// Looks at this system and picks. `exe_dir` is where Chromium looks for
/// `chrome-sandbox` (the browser executable's directory).
pub fn detect(exe_dir: &Path) -> Sandbox {
    let opt_out = opted_out(std::env::var("TRAILBOARD_NO_SANDBOX").ok().as_deref());
    if opt_out {
        return choose(true, false, None);
    }
    let path = exe_dir.join("chrome-sandbox");
    let helper = std::fs::metadata(&path).ok().map(|m| {
        let mode = m.mode();
        (path, Helper { owner_root: m.uid() == 0, setuid: mode & 0o4000 != 0, executable: mode & 0o111 != 0 })
    });
    choose(false, namespaces_work(), helper)
}

/// Chromium's own test: can a child make new user, PID and network namespaces?
/// The PID and network ones need capabilities inside the new user namespace,
/// so this also fails where AppArmor (Ubuntu 24.04+) strips them.
fn namespaces_work() -> bool {
    // SAFETY: the child only calls the async-signal-safe `unshare` and `_exit`.
    unsafe {
        match libc::fork() {
            -1 => false,
            0 => {
                let ok = libc::unshare(libc::CLONE_NEWUSER | libc::CLONE_NEWPID | libc::CLONE_NEWNET) == 0;
                libc::_exit(if ok { 0 } else { 1 })
            }
            pid => {
                let mut status = 0;
                loop {
                    let r = libc::waitpid(pid, &mut status, 0);
                    if r == pid {
                        break;
                    }
                    if r == -1 && *libc::__errno_location() != libc::EINTR {
                        return false;
                    }
                }
                libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn probe_runs() {
        // Whatever this machine allows, probing must return and not hang.
        let _ = super::namespaces_work();
    }
}
