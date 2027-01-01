//! Windows' look: the light or dark app mode and the accent colour, from the
//! registry. Read once for now; following them live comes with the window
//! work (PLAN.md M17, step 3).

use std::path::PathBuf;
use std::time::Instant;

use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};

use crate::ui::theme::{self, Theme};

pub struct Desktop;

impl Desktop {
    /// The arguments are Omarchy's folders and Hyprland, which Linux follows.
    pub fn new(_state: PathBuf, _user_shell: PathBuf, _start_hyprland: bool) -> Self {
        Desktop
    }

    /// The look as Windows has it now (the corners stay as `now` has them).
    pub fn read(&self, now: &Theme) -> Theme {
        let light = dword(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "AppsUseLightTheme") == Some(1);
        // 0xAABBGGRR.
        let accent = dword(r"Software\Microsoft\Windows\DWM", "AccentColor").map(|c| [c as u8, (c >> 8) as u8, (c >> 16) as u8]);
        Theme { palette: theme::system_palette(light, accent), ..now.clone() }
    }

    /// The size a full window gets; Windows doesn't tile, so there is none.
    pub fn full_window(&self) -> Option<(f32, f32)> {
        None
    }

    /// When [`Desktop::poll`] has something to look at.
    pub fn deadline(&self) -> Option<Instant> {
        None
    }

    /// A new look since the last call.
    pub fn poll(&mut self, _current: &Theme) -> Option<Theme> {
        None
    }
}

/// The desktop asks for less motion: `TRAILBOARD_REDUCED_MOTION=1`, else
/// Windows' *Animation effects* off. Asked once at start.
pub fn reduced_motion() -> bool {
    if let Some(v) = std::env::var_os("TRAILBOARD_REDUCED_MOTION") {
        return v != "0";
    }
    let mut on: i32 = 1;
    // SAFETY: this query writes one BOOL to the pointer given.
    let asked = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
    asked != 0 && on == 0
}

/// A number in the current user's registry.
fn dword(key: &str, name: &str) -> Option<u32> {
    let (key, name) = (crate::system::process::wide(key), crate::system::process::wide(name));
    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: both names end in NUL, and `size` is the size of `value`,
    // which the DWORD-only flag keeps to four bytes.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&raw mut value).cast(),
            &mut size,
        )
    };
    (status == 0).then_some(value)
}
