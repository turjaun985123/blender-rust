//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_NDOFManagerUnix.hh`.
//!
//! Linux NDOF manager declaration (spacenavd via libspnav). Event
//! capture happens inside the manager, so SystemX11 never polls it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_NDOFManagerUnix.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 22;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// One polled spacenav event, in device coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpnavEvent {
    Motion { x: i32, y: i32, z: i32, rx: i32, ry: i32, rz: i32 },
    Button { number: i32, press: bool },
}

/// `GHOST_NDOFManagerUnix` stand-in state.
#[derive(Clone, Debug, Default)]
pub struct NdofManagerUnix {
    pub system_id: u64,
    available: bool,
    /// Finish-glitch workaround bookkeeping (see `.cc` twin).
    pub motion_test_prev: bool,
    pub motion_test_prev_time: u64,
}
impl NdofManagerUnix {
    pub fn new(system_id: u64) -> Self {
        Self { system_id, ..Self::default() }
    }
    pub fn available(&self) -> bool {
        self.available
    }
    pub fn set_available(&mut self, available: bool) {
        self.available = available;
    }
    /// Convert a device motion sample to Blender view coordinates:
    /// translation `(x, y, -z)`, rotation `(-rx, -ry, rz)`.
    pub fn convert_motion(event: &SpnavEvent) -> Option<([i32; 3], [i32; 3])> {
        match *event {
            SpnavEvent::Motion { x, y, z, rx, ry, rz } => {
                Some(([x, y, -z], [-rx, -ry, rz]))
            }
            SpnavEvent::Button { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conversion() {
        let e = SpnavEvent::Motion { x: 1, y: 2, z: 3, rx: 4, ry: 5, rz: 6 };
        assert_eq!(NdofManagerUnix::convert_motion(&e), Some(([1, 2, -3], [-4, -5, 6])));
        assert_eq!(
            NdofManagerUnix::convert_motion(&SpnavEvent::Button { number: 0, press: true }),
            None
        );
        assert!(!NdofManagerUnix::new(1).available());
    }
}
