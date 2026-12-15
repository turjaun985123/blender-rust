//! Rust mirror of Blender's `GPU_batch_presets.hh`: the registry of
//! ready-made batches (sphere, wire sphere, procedural quad) that the
//! interface and draw code share instead of rebuilding geometry, plus the
//! exit-time bookkeeping that owns them. Geometry construction itself
//! lives in the implementation file; this header-level mirror keeps the
//! registry, caching and lifetime rules as state over stand-in handles,
//! with backend destruction recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_batch_presets.hh";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";

/// Stand-in handle for a `gpu::Batch` owned by the preset registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BatchHandle(pub u64);

/// Stand-in handle for a `gpu::StorageBuf` registered for exit cleanup.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StorageBufHandle(pub u64);

/// Which preset a cached batch provides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PresetKind {
    /// Solid sphere (the `gluSphere` replacement), keyed by detail level.
    Sphere { lod: i32 },
    /// Wireframe sphere, keyed by detail level.
    SphereWire { lod: i32 },
    /// Unit quad meant to be placed procedurally inside the shader.
    Quad,
}

/// Backend effects the registry requests, in order. Destruction of real
/// batches/buffers is a backend call; here it is recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresetAction {
    CreateBatch { handle: BatchHandle, kind: PresetKind },
    DestroyBatch { handle: BatchHandle },
    DestroyStorageBuf { handle: StorageBufHandle },
}

/// The preset registry: lazily created cached presets plus everything
/// registered for destruction at exit.
#[derive(Debug, Default)]
pub struct BatchPresets {
    initialised: bool,
    next_handle: u64,
    cached: Vec<(PresetKind, BatchHandle)>,
    registered_batches: Vec<BatchHandle>,
    registered_buffers: Vec<StorageBufHandle>,
    pub actions: Vec<PresetAction>,
}

impl BatchPresets {
    pub fn new() -> Self {
        Self::default()
    }

    /// `gpu_batch_presets_init`: prepare the (empty) registry.
    pub fn init(&mut self) {
        self.initialised = true;
    }

    pub fn is_initialised(&self) -> bool {
        self.initialised
    }

    fn fresh_handle(&mut self) -> BatchHandle {
        self.next_handle += 1;
        BatchHandle(self.next_handle)
    }

    fn preset(&mut self, kind: PresetKind) -> BatchHandle {
        if let Some((_, handle)) = self.cached.iter().find(|(k, _)| *k == kind) {
            return *handle;
        }
        let handle = self.fresh_handle();
        self.cached.push((kind, handle));
        self.registered_batches.push(handle);
        self.actions.push(PresetAction::CreateBatch { handle, kind });
        handle
    }

    /// `GPU_batch_preset_sphere`: solid sphere at the given detail level.
    /// Repeated requests for the same level return the cached batch.
    pub fn preset_sphere(&mut self, lod: i32) -> BatchHandle {
        self.preset(PresetKind::Sphere { lod })
    }

    /// `GPU_batch_preset_sphere_wire`: wireframe sphere at a detail level.
    pub fn preset_sphere_wire(&mut self, lod: i32) -> BatchHandle {
        self.preset(PresetKind::SphereWire { lod })
    }

    /// `GPU_batch_preset_quad`: the shared procedural-placement quad.
    pub fn preset_quad(&mut self) -> BatchHandle {
        self.preset(PresetKind::Quad)
    }

    /// `gpu_batch_presets_register`: hand a batch to the registry so it is
    /// destroyed at exit. Registering twice is a no-op.
    pub fn register_batch(&mut self, batch: BatchHandle) {
        if !self.registered_batches.contains(&batch) {
            self.registered_batches.push(batch);
        }
    }

    /// `gpu_batch_storage_buffer_register`: same, for a storage buffer.
    pub fn register_storage_buffer(&mut self, buffer: StorageBufHandle) {
        if !self.registered_buffers.contains(&buffer) {
            self.registered_buffers.push(buffer);
        }
    }

    pub fn cached_count(&self) -> usize {
        self.cached.len()
    }

    /// `gpu_batch_presets_exit`: destroy everything registered and reset
    /// the registry so a later init starts clean.
    pub fn exit(&mut self) {
        for handle in self.registered_batches.drain(..) {
            self.actions.push(PresetAction::DestroyBatch { handle });
        }
        for handle in self.registered_buffers.drain(..) {
            self.actions
                .push(PresetAction::DestroyStorageBuf { handle });
        }
        self.cached.clear();
        self.initialised = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sphere_is_cached_per_lod() {
        let mut presets = BatchPresets::new();
        presets.init();
        let a = presets.preset_sphere(2);
        let b = presets.preset_sphere(2);
        let c = presets.preset_sphere(3);
        let wire = presets.preset_sphere_wire(2);
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_ne!(a, wire);
        assert_eq!(presets.cached_count(), 3);
    }

    #[test]
    fn exit_destroys_registered_batches_and_buffers() {
        let mut presets = BatchPresets::new();
        presets.init();
        let quad = presets.preset_quad();
        presets.register_batch(BatchHandle(99));
        presets.register_batch(BatchHandle(99));
        presets.register_storage_buffer(StorageBufHandle(7));
        presets.exit();
        let destroys: Vec<_> = presets
            .actions
            .iter()
            .filter(|a| !matches!(a, PresetAction::CreateBatch { .. }))
            .collect();
        assert_eq!(
            destroys,
            vec![
                &PresetAction::DestroyBatch { handle: quad },
                &PresetAction::DestroyBatch {
                    handle: BatchHandle(99)
                },
                &PresetAction::DestroyStorageBuf {
                    handle: StorageBufHandle(7)
                },
            ]
        );
        assert!(!presets.is_initialised());
        assert_eq!(presets.cached_count(), 0);
    }
}
