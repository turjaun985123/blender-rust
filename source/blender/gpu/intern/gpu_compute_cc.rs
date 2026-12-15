//! Compute dispatch entry points: bind the shader (with specialization
//! constants), validate image bindings in debug builds, then dispatch
//! directly or through an indirect argument buffer.
//!
//! Native dispatch is recorded as actions over stand-in handles.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_compute.cc";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written-partial: backend compute dispatch is recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StorageBufHandle(pub u32);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpecializationConstants { pub values: Vec<(String, i64)> }
impl SpecializationConstants {
    pub fn set(&mut self, name: &str, value: i64) {
        if let Some(slot) = self.values.iter_mut().find(|(n, _)| n == name) {
            slot.1 = value;
        } else { self.values.push((name.into(), value)); }
    }
    pub fn descriptor(&self) -> String {
        self.values.iter().map(|(n, v)| format!("{n}={v}")).collect::<Vec<_>>().join(",")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    BindShader { shader: ShaderHandle, constants: String },
    ValidateImageFormats,
    Dispatch { groups: [u32; 3] },
    DispatchIndirect { buffer: StorageBufHandle },
}

#[derive(Debug, Default)]
pub struct ComputeBackend {
    pub bound: Option<ShaderHandle>,
    pub actions: Vec<Action>,
    pub debug_validation: bool,
}
impl ComputeBackend {
    pub fn new(debug_validation: bool) -> Self {
        Self { bound: None, actions: Vec::new(), debug_validation }
    }
    fn bind(&mut self, shader: ShaderHandle, constants: Option<&SpecializationConstants>) {
        self.bound = Some(shader);
        self.actions.push(Action::BindShader { shader,
            constants: constants.map(|c| c.descriptor()).unwrap_or_default() });
        if self.debug_validation { self.actions.push(Action::ValidateImageFormats); }
    }
    pub fn dispatch(&mut self, shader: ShaderHandle, groups: [u32; 3],
                    constants: Option<&SpecializationConstants>) -> bool {
        if groups.contains(&0) { return false; }
        self.bind(shader, constants);
        self.actions.push(Action::Dispatch { groups });
        true
    }
    pub fn dispatch_indirect(&mut self, shader: ShaderHandle, buffer: StorageBufHandle,
                             constants: Option<&SpecializationConstants>) {
        self.bind(shader, constants);
        self.actions.push(Action::DispatchIndirect { buffer });
    }
    pub fn total_groups(groups: [u32; 3]) -> u64 {
        groups.iter().map(|g| *g as u64).product()
    }
    pub fn groups_for(items: [u32; 3], local: [u32; 3]) -> [u32; 3] {
        let mut out = [1u32; 3];
        for i in 0..3 {
            out[i] = items[i].div_ceil(local[i].max(1)).max(1);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dispatch_records_bind_then_launch() {
        let mut be = ComputeBackend::new(true);
        assert!(be.dispatch(ShaderHandle(1), [2, 3, 1], None));
        assert_eq!(be.actions.len(), 3);
        assert!(!be.dispatch(ShaderHandle(1), [0, 1, 1], None));
        assert_eq!(ComputeBackend::groups_for([65, 1, 1], [64, 1, 1]), [2, 1, 1]);
    }
    #[test]
    fn indirect_uses_buffer() {
        let mut be = ComputeBackend::default();
        be.dispatch_indirect(ShaderHandle(2), StorageBufHandle(9), None);
        assert!(matches!(be.actions.last(), Some(Action::DispatchIndirect { .. })));
    }
}
