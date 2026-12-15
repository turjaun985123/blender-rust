//! Rust port of `intern/cycles/bvh/hiprt.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/hiprt.cpp";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

/// Recorded backend action for HIPRT BVH lifetime events.
#[derive(Clone, Debug, PartialEq)]
pub enum HiprtAction {
    AllocateBuffer { name: &'static str, read_only: bool },
    FreeBuffer { name: &'static str },
    ReleaseBvh { device: u32 },
}

/// Construction/destruction bookkeeping: three read-only device buffers
/// are created with the BVH; destruction frees them and hands the BVH
/// back to the device for delayed release.
#[derive(Clone, Debug, PartialEq)]
pub struct BvhHiprtLifetime {
    pub top_level: bool,
    pub device: u32,
    pub buffers_alive: bool,
    pub actions: Vec<HiprtAction>,
}

pub const BUFFER_NAMES: [&str; 3] =
    ["Custom Primitive Bound", "HIPRT Triangle Index", "vertex_data"];

impl BvhHiprtLifetime {
    pub fn new(top_level: bool, device: u32) -> Self {
        let actions = BUFFER_NAMES
            .iter()
            .map(|name| HiprtAction::AllocateBuffer { name, read_only: true })
            .collect();
        Self { top_level, device, buffers_alive: true, actions }
    }
    pub fn destroy(&mut self) {
        if !self.buffers_alive {
            return;
        }
        for name in BUFFER_NAMES {
            self.actions.push(HiprtAction::FreeBuffer { name });
        }
        self.actions.push(HiprtAction::ReleaseBvh { device: self.device });
        self.buffers_alive = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifetime_records_alloc_then_free() {
        let mut b = BvhHiprtLifetime::new(false, 1);
        assert_eq!(b.actions.len(), 3);
        b.destroy();
        b.destroy();
        assert_eq!(b.actions.len(), 7);
        assert!(matches!(b.actions[6], HiprtAction::ReleaseBvh { device: 1 }));
    }
}
