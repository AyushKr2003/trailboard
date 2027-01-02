//! When the next frame may be drawn. On Wayland winit holds a redraw back
//! until the compositor wants a frame, so the main loop sleeps, and keeps
//! pumping CEF, in between. Windows delivers a redraw at once, and the wait
//! for the display then happens inside the renderer, on the main thread,
//! with CEF and input waiting behind it. There a thread waits for the
//! desktop's next frame instead, and wakes the loop.

#[cfg(windows)]
pub use paced::FrameClock;
#[cfg(not(windows))]
pub use unpaced::FrameClock;

#[cfg(not(windows))]
mod unpaced {
    /// The window system paces redraws itself: always ready.
    pub struct FrameClock;

    impl FrameClock {
        pub fn new(_wake: impl Fn() + Send + 'static) -> Self {
            Self
        }

        /// Whether a frame may be drawn now.
        pub fn ready(&self) -> bool {
            true
        }

        /// A frame is being drawn: the next one waits for the display.
        pub fn start(&self) {}
    }
}

#[cfg(windows)]
mod paced {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{Sender, channel};
    use std::time::Duration;

    use windows_sys::Win32::Graphics::Dwm::DwmFlush;

    /// A frame at 60 Hz, for when the desktop can't be waited for.
    const FALLBACK: Duration = Duration::from_millis(16);

    pub struct FrameClock {
        ask: Sender<()>,
        waiting: Arc<AtomicBool>,
    }

    impl FrameClock {
        /// `wake` wakes the main loop, from the clock's thread.
        pub fn new(wake: impl Fn() + Send + 'static) -> Self {
            let (ask, asked) = channel::<()>();
            let waiting = Arc::new(AtomicBool::new(false));
            let flag = waiting.clone();
            std::thread::spawn(move || {
                // Ends when the clock, and so its sender, is dropped.
                while asked.recv().is_ok() {
                    // SAFETY: takes nothing; blocks until the desktop's next frame.
                    if unsafe { DwmFlush() } < 0 {
                        std::thread::sleep(FALLBACK);
                    }
                    flag.store(false, Ordering::Release);
                    wake();
                }
            });
            Self { ask, waiting }
        }

        /// Whether a frame may be drawn now.
        pub fn ready(&self) -> bool {
            !self.waiting.load(Ordering::Acquire)
        }

        /// A frame is being drawn: the next one waits for the display.
        pub fn start(&self) {
            self.waiting.store(true, Ordering::Release);
            if self.ask.send(()).is_err() {
                // No thread to wait on: unpaced, as before.
                self.waiting.store(false, Ordering::Release);
            }
        }
    }
}
