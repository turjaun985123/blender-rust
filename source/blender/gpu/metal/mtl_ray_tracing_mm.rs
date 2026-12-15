//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_ray_tracing.mm` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_ray_tracing.mm";
pub const ORIGINAL_LINES: u32 = 295;
pub const STATUS: &str = "written-partial: native acceleration-structure creation/encoder build recorded as actions; descriptor packing and instance logic are CPU mirrors";

//! Acceleration-structure build: geometry descriptors from index/vertex
//! buffers, instance descriptors with packed 4x3 transforms, rebuild
//! only when dirty.
pub type InstanceId = u32;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Float4x4(pub [[f32; 4]; 4]);
impl Float4x4 {
    pub fn identity() -> Self { Self([[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
        [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]) }
}
/// Metal packed transform: three columns of basis + translation column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PackedFloat4x3(pub [[f32; 3]; 4]);
pub fn pack_transform(m: &Float4x4) -> PackedFloat4x3 {
    // Source matrices are column-major float4x4; drop the w row.
    PackedFloat4x3([ [m.0[0][0], m.0[0][1], m.0[0][2]],
                     [m.0[1][0], m.0[1][1], m.0[1][2]],
                     [m.0[2][0], m.0[2][1], m.0[2][2]],
                     [m.0[3][0], m.0[3][1], m.0[3][2]] ])
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeometryDesc { pub index_buffer: u64, pub vertex_buffer: u64,
    pub index_count: u32, pub vertex_count: u32, pub vertex_stride: u32,
    pub index_type_bytes: u32 }
#[derive(Clone, Debug, PartialEq)]
pub enum MtlRayAction {
    CreateAccelerationStructure { handle: u64, size: u64 },
    BuildAccelerationStructure { handle: u64, geometry_count: usize },
    BuildInstanceStructure { handle: u64, instance_count: usize },
    ReleaseAccelerationStructure { handle: u64 },
    BindAccelerationStructure { slot: i32, handle: u64 },
    UseResource { handle: u64 },
}
/// Rough size estimate standing in for the device size query.
pub fn estimate_blas_size(geometry: &[GeometryDesc]) -> u64 {
    geometry.iter().map(|g| 1024 + (g.index_count / 3) as u64 * 64
        + g.vertex_count as u64 * 16).sum()
}

#[derive(Clone, Debug)]
pub struct MtlBottomLevelAs {
    pub name: String, pub acceleration_structure: u64,
    pub geometry: Vec<GeometryDesc>, pub built: bool,
    next_handle: u64, pub actions: Vec<MtlRayAction>,
}
impl MtlBottomLevelAs {
    pub fn new(name: &str) -> Self { Self { name: name.into(),
        acceleration_structure: 0, geometry: Vec::new(), built: false,
        next_handle: 1, actions: Vec::new() } }
    pub fn add_geometry(&mut self, index_buffer: u64, vertex_buffer: u64,
                        index_count: u32, vertex_count: u32, vertex_stride: u32) {
        self.geometry.push(GeometryDesc { index_buffer, vertex_buffer, index_count,
            vertex_count, vertex_stride, index_type_bytes: 4 });
        self.built = false;
    }
    pub fn build(&mut self) {
        if self.built && self.acceleration_structure != 0 { return; }
        if self.acceleration_structure == 0 {
            self.acceleration_structure = self.next_handle; self.next_handle += 1;
            self.actions.push(MtlRayAction::CreateAccelerationStructure {
                handle: self.acceleration_structure,
                size: estimate_blas_size(&self.geometry) });
        }
        self.actions.push(MtlRayAction::BuildAccelerationStructure {
            handle: self.acceleration_structure, geometry_count: self.geometry.len() });
        self.built = true;
    }
    pub fn acceleration_structure(&self) -> u64 { self.acceleration_structure }
    pub fn triangle_count(&self) -> u32 {
        self.geometry.iter().map(|g| g.index_count / 3).sum() }
    pub fn free(&mut self) {
        if self.acceleration_structure != 0 {
            self.actions.push(MtlRayAction::ReleaseAccelerationStructure {
                handle: self.acceleration_structure });
            self.acceleration_structure = 0; self.built = false;
        }
    }
}
impl Drop for MtlBottomLevelAs { fn drop(&mut self) { /* stand-in handles */ } }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Instance { pub transform: Float4x4, pub blas: u64,
    pub custom_index: u32, pub mask: u8 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InstanceDescriptor { pub transform: PackedFloat4x3, pub mask: u32,
    pub custom_index: u32, pub blas_index: u32 }

#[derive(Clone, Debug)]
pub struct MtlTopLevelAs {
    pub name: String, pub acceleration_structure: u64,
    pub instances: Vec<Instance>, pub is_dirty: bool, pub needs_rebuild: bool,
    pub bound_slot: Option<i32>, next_handle: u64, pub actions: Vec<MtlRayAction>,
}
impl MtlTopLevelAs {
    pub fn new(name: &str) -> Self { Self { name: name.into(),
        acceleration_structure: 0, instances: Vec::new(), is_dirty: true,
        needs_rebuild: true, bound_slot: None, next_handle: 100, actions: Vec::new() } }
    pub fn add_instance(&mut self, blas: u64, mat: Float4x4, custom_index: u32,
                        mask: u8) -> InstanceId {
        let id = self.instances.len() as InstanceId;
        self.instances.push(Instance { transform: mat, blas, custom_index, mask });
        self.is_dirty = true; self.needs_rebuild = true;
        id
    }
    pub fn update_instance(&mut self, id: InstanceId, mat: Float4x4, mask: u8) {
        if let Some(inst) = self.instances.get_mut(id as usize) {
            inst.transform = mat; inst.mask = mask; self.is_dirty = true;
        }
    }
    /// Descriptor array as uploaded to the instance buffer.
    pub fn instance_descriptors(&self) -> Vec<InstanceDescriptor> {
        // BLAS handles map to compact indices in first-seen order.
        let mut order: Vec<u64> = Vec::new();
        self.instances.iter().map(|inst| {
            let idx = match order.iter().position(|b| *b == inst.blas) {
                Some(i) => i, None => { order.push(inst.blas); order.len() - 1 } };
            InstanceDescriptor { transform: pack_transform(&inst.transform),
                mask: inst.mask as u32, custom_index: inst.custom_index,
                blas_index: idx as u32 }
        }).collect()
    }
    pub fn build(&mut self) {
        if !self.is_dirty && !self.needs_rebuild
            && self.acceleration_structure != 0 { return; }
        if self.acceleration_structure == 0 || self.needs_rebuild {
            if self.acceleration_structure != 0 {
                self.actions.push(MtlRayAction::ReleaseAccelerationStructure {
                    handle: self.acceleration_structure });
            }
            self.acceleration_structure = self.next_handle; self.next_handle += 1;
            self.actions.push(MtlRayAction::CreateAccelerationStructure {
                handle: self.acceleration_structure,
                size: 1024 + self.instances.len() as u64 * 64 });
        }
        self.actions.push(MtlRayAction::BuildInstanceStructure {
            handle: self.acceleration_structure,
            instance_count: self.instances.len() });
        self.is_dirty = false; self.needs_rebuild = false;
    }
    pub fn bind(&mut self, slot: i32) {
        self.build();
        self.bound_slot = Some(slot);
        self.actions.push(MtlRayAction::BindAccelerationStructure {
            slot, handle: self.acceleration_structure });
        for handle in self.resident_resources() {
            self.actions.push(MtlRayAction::UseResource { handle });
        }
    }
    pub fn resident_resources(&self) -> Vec<u64> {
        let mut out = Vec::new();
        if self.acceleration_structure != 0 { out.push(self.acceleration_structure); }
        for inst in &self.instances {
            if inst.blas != 0 && !out.contains(&inst.blas) { out.push(inst.blas); }
        }
        out
    }
    pub fn acceleration_structure(&self) -> u64 { self.acceleration_structure }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn pack_drops_w_row() {
        let mut m = Float4x4::identity(); m.0[3] = [1.0, 2.0, 3.0, 1.0];
        assert_eq!(pack_transform(&m).0[3], [1.0, 2.0, 3.0]);
    }
    #[test] fn blas_tlas_flow() {
        let mut blas = MtlBottomLevelAs::new("b");
        blas.add_geometry(1, 2, 36, 24, 32); blas.build(); blas.build();
        assert_eq!(blas.triangle_count(), 12);
        assert_eq!(blas.actions.len(), 2); // second build is a no-op
        let mut tlas = MtlTopLevelAs::new("t");
        let id = tlas.add_instance(blas.acceleration_structure(),
            Float4x4::identity(), 7, 0xFF);
        tlas.add_instance(blas.acceleration_structure(), Float4x4::identity(), 8, 1);
        assert_eq!(tlas.instance_descriptors()[1].blas_index, 0);
        tlas.update_instance(id, Float4x4::identity(), 3);
        assert_eq!(tlas.instance_descriptors()[0].mask, 3);
        tlas.bind(4); assert_eq!(tlas.bound_slot, Some(4));
        assert!(!tlas.is_dirty);
    }
}
