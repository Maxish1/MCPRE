// MCPRE - Android Platform
// Native Android integration foundation.

use std::sync::atomic::{AtomicBool, Ordering};

static RUNNING: AtomicBool = AtomicBool::new(false);

/// Android platform lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    Created,
    Resumed,
    Paused,
    Stopped,
}

/// Android display information.
#[derive(Debug, Clone, Copy)]
pub struct DisplayInfo {
    pub width: u32,
    pub height: u32,
    pub density: f32,
}

/// Android platform state.
#[derive(Debug)]
pub struct AndroidPlatform {
    pub state: AppState,
    pub display: Option<DisplayInfo>,
}

impl AndroidPlatform {
    pub fn new() -> Self {
        Self {
            state: AppState::Created,
            display: None,
        }
    }

    pub fn resume(&mut self) {
        self.state = AppState::Resumed;
        RUNNING.store(true, Ordering::Relaxed);
    }

    pub fn pause(&mut self) {
        self.state = AppState::Paused;
        RUNNING.store(false, Ordering::Relaxed);
    }

    pub fn stop(&mut self) {
        self.state = AppState::Stopped;
        RUNNING.store(false, Ordering::Relaxed);
    }

    pub fn set_display(&mut self, display: DisplayInfo) {
        self.display = Some(display);
    }

    pub fn is_running(&self) -> bool {
        RUNNING.load(Ordering::Relaxed)
    }
}

impl Default for AndroidPlatform {
    fn default() -> Self {
        Self::new()
    }
}

/// Native library initialization entry point.
#[no_mangle]
pub extern "C" fn mcpre_android_initialize() -> i32 {
    RUNNING.store(false, Ordering::Relaxed);
    0
}

/// Native library shutdown entry point.
#[no_mangle]
pub extern "C" fn mcpre_android_shutdown() {
    RUNNING.store(false, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_resumes_and_pauses() {
        let mut platform = AndroidPlatform::new();

        platform.resume();
        assert!(platform.is_running());

        platform.pause();
        assert!(!platform.is_running());
    }

    #[test]
    fn display_information_is_stored() {
        let mut platform = AndroidPlatform::new();

        platform.set_display(DisplayInfo {
            width: 1920,
            height: 1080,
            density: 2.0,
        });

        assert_eq!(platform.display.unwrap().width, 1920);
    }
}
