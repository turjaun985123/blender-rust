//! Rust port of upstream Blender file `source/blender/gpu/GPU_ray_tracing.hh`.
//! Upstream commit: 7d892b4e. Top/bottom level acceleration structure descriptors and instance bookkeeping.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_ray_tracing.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 107;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend acceleration-structure build/bind omitted";

pub type Mat4 = [[f32; 4]; 4];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct InstanceId(pub i64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IndexBufId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VertBufId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlasId(pub u32);

#[derive(Clone, Debug, PartialEq)]
pub enum RayTracingAction {
    TlasAlloc { name: String },
    BlasAlloc { name: String },
    TlasDiscard,
    BlasDiscard,
    AddInstance { id: InstanceId, blas: BlasId, custom_index: u32, mask: u8 },
    UpdateInstance { id: InstanceId, mask: u8 },
    BuildTlas,
    BindTlas { slot: i32 },
    AddGeometry { index_buffer: IndexBufId, vertex_buffer: VertBufId },
    BuildBlas,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Instance {
    pub id: InstanceId,
    pub blas: BlasId,
    pub transform: Mat4,
    pub custom_index: u32,
    pub mask: u8,
}

/// Top-level structure: instances of bottom-level geometry.
#[derive(Clone, Debug)]
pub struct TopLevelAs {
    pub name: String,
    pub instances: Vec<Instance>,
    pub built: bool,
    pub bound_slot: Option<i32>,
    next_instance: i64,
    pub actions: Vec<RayTracingAction>,
}
impl TopLevelAs {
    pub fn alloc(name: &str) -> Self {
        Self { name: name.to_string(), instances: Vec::new(), built: false,
               bound_slot: None, next_instance: 0,
               actions: vec![RayTracingAction::TlasAlloc { name: name.to_string() }] }
    }
    pub fn name_get(&self) -> &str { &self.name }
    pub fn add_instance(&mut self, blas: BlasId, transform: Mat4,
                        custom_index: u32, mask: u8) -> InstanceId {
        let id = InstanceId(self.next_instance);
        self.next_instance += 1;
        self.instances.push(Instance { id, blas, transform, custom_index, mask });
        self.built = false;
        self.actions.push(RayTracingAction::AddInstance {
            id, blas, custom_index, mask });
        id
    }
    pub fn update_instance(&mut self, id: InstanceId, transform: Mat4, mask: u8) -> bool {
        match self.instances.iter_mut().find(|i| i.id == id) {
            Some(instance) => {
                instance.transform = transform;
                instance.mask = mask;
                self.actions.push(RayTracingAction::UpdateInstance { id, mask });
                true
            }
            None => false,
        }
    }
    pub fn build(&mut self) {
        self.built = true;
        self.actions.push(RayTracingAction::BuildTlas);
    }
    pub fn bind(&mut self, slot: i32) {
        self.bound_slot = Some(slot);
        self.actions.push(RayTracingAction::BindTlas { slot });
    }
    pub fn discard(&mut self) {
        self.instances.clear();
        self.built = false;
        self.bound_slot = None;
        self.actions.push(RayTracingAction::TlasDiscard);
    }
    /// Instances visible under a ray mask.
    pub fn visible_instances(&self, ray_mask: u8) -> usize {
        self.instances.iter().filter(|i| i.mask & ray_mask != 0).count()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeometryRef {
    pub index_buffer: IndexBufId,
    pub vertex_buffer: VertBufId,
}

/// Bottom-level structure: triangle geometry from buffer pairs.
#[derive(Clone, Debug)]
pub struct BottomLevelAs {
    pub name: String,
    pub geometries: Vec<GeometryRef>,
    pub built: bool,
    pub actions: Vec<RayTracingAction>,
}
impl BottomLevelAs {
    pub fn alloc(name: &str) -> Self {
        Self { name: name.to_string(), geometries: Vec::new(), built: false,
               actions: vec![RayTracingAction::BlasAlloc { name: name.to_string() }] }
    }
    pub fn name_get(&self) -> &str { &self.name }
    pub fn add_geometry(&mut self, index_buffer: IndexBufId, vertex_buffer: VertBufId) {
        self.geometries.push(GeometryRef { index_buffer, vertex_buffer });
        self.built = false;
        self.actions.push(RayTracingAction::AddGeometry { index_buffer, vertex_buffer });
    }
    pub fn build(&mut self) {
        self.built = true;
        self.actions.push(RayTracingAction::BuildBlas);
    }
    pub fn discard(&mut self) {
        self.geometries.clear();
        self.built = false;
        self.actions.push(RayTracingAction::BlasDiscard);
    }
}

/// Owning handles mirroring the deleter-based unique pointers.
#[derive(Clone, Debug, Default)]
pub struct TopLevelAsPtr { pub inner: Option<TopLevelAs> }
impl TopLevelAsPtr {
    pub fn new(tlas: TopLevelAs) -> Self { Self { inner: Some(tlas) } }
    pub fn discard(&mut self) {
        if let Some(mut tlas) = self.inner.take() { tlas.discard(); }
    }
}
#[derive(Clone, Debug, Default)]
pub struct BottomLevelAsPtr { pub inner: Option<BottomLevelAs> }
impl BottomLevelAsPtr {
    pub fn new(blas: BottomLevelAs) -> Self { Self { inner: Some(blas) } }
    pub fn discard(&mut self) {
        if let Some(mut blas) = self.inner.take() { blas.discard(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn instances() {
        let identity = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
                        [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        let mut blas = BottomLevelAs::alloc("geo");
        blas.add_geometry(IndexBufId(1), VertBufId(2));
        blas.build();
        assert!(blas.built);
        let mut tlas = TopLevelAs::alloc("scene");
        let a = tlas.add_instance(BlasId(1), identity, 0, 0xFF);
        tlas.add_instance(BlasId(1), identity, 1, 0x01);
        assert_eq!(tlas.visible_instances(0x02), 1);
        assert!(tlas.update_instance(a, identity, 0x02));
        assert_eq!(tlas.visible_instances(0x02), 1);
        tlas.build();
        tlas.bind(3);
        assert_eq!(tlas.bound_slot, Some(3));
    }
}
