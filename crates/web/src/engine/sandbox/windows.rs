//! Windows: off until Trailboard starts through CEF's sandbox bootstrap.

use std::path::Path;

use super::{opted_out, Sandbox, Why};

/// Always off; says whether that was asked for.
pub fn detect(_exe_dir: &Path) -> Sandbox {
    let opt_out = opted_out(std::env::var("TRAILBOARD_NO_SANDBOX").ok().as_deref());
    Sandbox::Off(if opt_out { Why::OptOut } else { Why::NotYet })
}
