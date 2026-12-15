//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_ray_tracing.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_ray_tracing.hh";
pub const ORIGINAL_LINES: u32 = 92;
pub const STATUS: &str = "written";

//! Ray-tracing acceleration structures: bottom level holds geometry,
//! top level holds transformed instances of bottom levels.
pub type InstanceId = u32;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Float4x4(pub [[f32; 4]; 4]);
impl Float4x4 {
    pub fn identity() -> Self { Self([[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
        [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]) }
    pub fn translation(&self) -> [f32; 3] { [self.0[3][0], self.0[3][1], self.0[3][2]] }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeometryDesc { pub index_buffer: u64, pub vertex_buffer: u64,
    pub index_count: u32, pub vertex_count: u32, pub vertex_stride: u32 }

#[derive(Clone, Debug)]
pub struct MtlBottomLevelAs {
    pub name: String, pub acceleration_structure: u64,
    pub geometry: Vec<GeometryDesc>, pub built: bool,
}
impl MtlBottomLevelAs {
    pub fn new(name: &str) -> Self { Self { name: name.into(),
        acceleration_structure: 0, geometry: Vec::new(), built: false } }
    pub fn acceleration_structure(&self) -> u64 { self.acceleration_structure }
    pub fn triangle_count(&self) -> u32 {
        self.geometry.iter().map(|g| g.index_count / 3).sum() }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Instance { pub transform: Float4x4, pub blas: u64,
    pub custom_index: u32, pub mask: u8 }

#[derive(Clone, Debug)]
pub struct MtlTopLevelAs {
    pub name: String, pub acceleration_structure: u64,
    pub instances: Vec<Instance>, pub is_dirty: bool, pub needs_rebuild: bool,
    pub bound_slot: Option<i32>,
}
impl MtlTopLevelAs {
    pub fn new(name: &str) -> Self { Self { name: name.into(),
        acceleration_structure: 0, instances: Vec::new(),
        is_dirty: true, needs_rebuild: true, bound_slot: None } }
    pub fn acceleration_structure(&self) -> u64 { self.acceleration_structure }
    /// Handles a native encoder would mark resident: TLAS then each BLAS.
    pub fn resident_resources(&self) -> Vec<u64> {
        let mut out = Vec::new();
        if self.acceleration_structure != 0 { out.push(self.acceleration_structure); }
        for inst in &self.instances { if inst.blas != 0 { out.push(inst.blas); } }
        out
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn resident_list() {
        let mut t = MtlTopLevelAs::new("t"); t.acceleration_structure = 5;
        t.instances.push(Instance { transform: Float4x4::identity(), blas: 6,
            custom_index: 0, mask: 0xFF });
        t.instances.push(Instance { transform: Float4x4::identity(), blas: 0,
            custom_index: 1, mask: 1 });
        assert_eq!(t.resident_resources(), vec![5, 6]);
        assert_eq!(Float4x4::identity().translation(), [0.0; 3]);
    }
}
