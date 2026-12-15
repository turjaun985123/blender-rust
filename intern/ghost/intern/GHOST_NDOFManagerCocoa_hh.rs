//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_NDOFManagerCocoa.hh`.
//!
//! macOS NDOF manager declaration. Event capture happens inside the
//! manager (3Dconnexion driver callbacks), so SystemCocoa never polls
//! for NDOF events.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_NDOFManagerCocoa.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 18;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Recorded driver lifecycle actions (implementation in the `.mm` twin).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CocoaNdofAction {
    LoadDriver,
    SetHandlers,
    RegisterClient { client_id: u16 },
    SetButtonMask { client_id: u16, mask: u32 },
    UnregisterClient { client_id: u16 },
    CleanupHandlers,
    UnloadDriver,
}

/// `GHOST_NDOFManagerCocoa` stand-in: owns the driver-loaded flag and
/// client id; `available()` reports whether the driver loaded.
#[derive(Clone, Debug, Default)]
pub struct NdofManagerCocoa {
    pub system_id: u64,
    pub driver_loaded: bool,
    pub client_id: u16,
    pub actions: Vec<CocoaNdofAction>,
}
impl NdofManagerCocoa {
    pub fn new(system_id: u64) -> Self {
        Self { system_id, ..Self::default() }
    }
    pub fn available(&self) -> bool {
        self.driver_loaded
    }
    /// Destructor sequence, only when the driver had loaded.
    pub fn shutdown(&mut self) {
        if self.driver_loaded {
            self.actions.push(CocoaNdofAction::UnregisterClient { client_id: self.client_id });
            self.actions.push(CocoaNdofAction::CleanupHandlers);
            self.actions.push(CocoaNdofAction::UnloadDriver);
            self.driver_loaded = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn availability_and_shutdown() {
        let mut m = NdofManagerCocoa::new(1);
        assert!(!m.available());
        m.shutdown();
        assert!(m.actions.is_empty());
        m.driver_loaded = true;
        m.client_id = 42;
        assert!(m.available());
        m.shutdown();
        assert_eq!(m.actions.len(), 3);
        assert!(!m.available());
    }
}
