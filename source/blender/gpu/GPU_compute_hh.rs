//! Rust port of upstream Blender file `source/blender/gpu/GPU_compute.hh`.
//! Upstream commit: 7d892b4e. Compute dispatch entry points (direct group counts and indirect).
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_compute.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 56;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend dispatch, barriers and indirect-buffer reads omitted";

/// Opaque shader handle (index into a caller-owned table).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderId(pub u32);
/// Opaque storage-buffer handle used for indirect dispatch arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StorageBufId(pub u32);

/// Specialization values snapshot carried with a dispatch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConstantState(pub Vec<u32>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComputeAction {
    Dispatch {
        shader: ShaderId,
        groups: [u32; 3],
        constants: Option<ConstantState>,
    },
    DispatchIndirect {
        shader: ShaderId,
        indirect_buf: StorageBufId,
        constants: Option<ConstantState>,
    },
}

/// Records compute dispatches; validates the same preconditions a
/// backend would rely on (non-zero group counts on every axis).
#[derive(Clone, Debug, Default)]
pub struct ComputeDispatcher {
    pub actions: Vec<ComputeAction>,
    /// Optional per-axis group limits from device capabilities; zero
    /// means unlimited/unknown.
    pub max_groups: [u32; 3],
}
impl ComputeDispatcher {
    pub fn new(max_groups: [u32; 3]) -> Self {
        Self { actions: Vec::new(), max_groups }
    }
    pub fn dispatch(&mut self, shader: ShaderId, groups: [u32; 3],
                    constants: Option<ConstantState>) -> bool {
        if groups.contains(&0) { return false; }
        for axis in 0..3 {
            if self.max_groups[axis] != 0 && groups[axis] > self.max_groups[axis] {
                return false;
            }
        }
        self.actions.push(ComputeAction::Dispatch { shader, groups, constants });
        true
    }
    pub fn dispatch_indirect(&mut self, shader: ShaderId, indirect_buf: StorageBufId,
                             constants: Option<ConstantState>) {
        self.actions.push(ComputeAction::DispatchIndirect { shader, indirect_buf, constants });
    }
    /// Total work-groups across recorded direct dispatches.
    pub fn total_groups(&self) -> u64 {
        self.actions.iter().map(|a| match a {
            ComputeAction::Dispatch { groups, .. } =>
                u64::from(groups[0]) * u64::from(groups[1]) * u64::from(groups[2]),
            ComputeAction::DispatchIndirect { .. } => 0,
        }).sum()
    }
    /// Byte size of the indirect argument block (three u32 counts).
    pub const INDIRECT_ARGS_BYTES: usize = 12;
    pub fn indirect_args_valid(bytes: &[u8]) -> bool {
        bytes.len() >= Self::INDIRECT_ARGS_BYTES
    }
    pub fn read_indirect_groups(bytes: &[u8]) -> Option<[u32; 3]> {
        if !Self::indirect_args_valid(bytes) { return None; }
        let mut groups = [0u32; 3];
        for (i, g) in groups.iter_mut().enumerate() {
            *g = u32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().ok()?);
        }
        Some(groups)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dispatch_validation() {
        let mut d = ComputeDispatcher::new([65535, 65535, 65535]);
        assert!(d.dispatch(ShaderId(1), [4, 2, 1], None));
        assert!(!d.dispatch(ShaderId(1), [0, 1, 1], None));
        assert!(!d.dispatch(ShaderId(1), [70000, 1, 1], None));
        assert_eq!(d.total_groups(), 8);
        let bytes = [3u32, 1, 2].iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>();
        assert_eq!(ComputeDispatcher::read_indirect_groups(&bytes), Some([3, 1, 2]));
    }
}
