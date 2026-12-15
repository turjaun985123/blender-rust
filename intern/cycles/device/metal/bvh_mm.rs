//! Rust port of `intern/cycles/device/metal/bvh.mm`: MetalRT
//! acceleration-structure building — build throttling by wired
//! memory, refit support gating, mesh/hair/pointcloud BLAS
//! descriptors, and TLAS instance assembly. Native Metal encoder
//! work is recorded as backend actions over stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/metal/bvh.mm";
pub const ORIGINAL_LINES: u32 = 1395;
pub const STATUS: &str = "written-partial: MTLAccelerationStructure descriptor/encoder creation, scratch/compaction buffers and curve control-point gathering omitted; build throttling, refit gating, BLAS descriptor/usage-flag selection, motion-step handling, component-transform conversion and TLAS instance assembly modelled over stand-ins";

/// Usage flag bits for acceleration structures.
pub mod usage {
    pub const NONE: u32 = 0;
    pub const REFIT: u32 = 1 << 0;
    pub const PREFER_FAST_BUILD: u32 = 1 << 1;
    pub const EXTENDED_LIMITS: u32 = 1 << 2;
    /// Prefer-fast-intersection (macOS 26 flag, defined early for
    /// forward compatibility).
    pub const PREFER_FAST_INTERSECTION: u32 = 1 << 4;
}

/// Limits concurrent BVH builds so wired memory stays within a
/// quarter of the recommended working set. A build always proceeds
/// when nothing else is in flight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BvhMetalBuildThrottler {
    pub wired_memory: usize,
    pub safe_wired_limit: usize,
    pub requests_in_flight: i32,
}

impl BvhMetalBuildThrottler {
    pub fn new(recommended_max_working_set: usize) -> Self {
        Self {
            wired_memory: 0,
            safe_wired_limit: recommended_max_working_set / 4,
            requests_in_flight: 0,
        }
    }
    /// Whether an acquire of `bytes` may proceed now.
    pub fn can_acquire(&self, bytes_to_be_wired: usize) -> bool {
        self.wired_memory == 0 || self.wired_memory + bytes_to_be_wired <= self.safe_wired_limit
    }
    /// Acquire without blocking; false means the caller must wait
    /// and retry (the original sleeps 10 ms between checks).
    pub fn try_acquire(&mut self, bytes_to_be_wired: usize) -> bool {
        if !self.can_acquire(bytes_to_be_wired) {
            return false;
        }
        self.wired_memory += bytes_to_be_wired;
        self.requests_in_flight += 1;
        true
    }
    pub fn release(&mut self, bytes_just_unwired: usize) {
        self.wired_memory = self.wired_memory.saturating_sub(bytes_just_unwired);
        self.requests_in_flight -= 1;
    }
    pub fn wait_for_all_done(&self) -> bool {
        self.wired_memory == 0
    }
}

/// BLAS refit is disabled on macOS 15.2/15.3 (dynamic-refit bug
/// causing missing geometry), fixed in 15.4.
pub fn support_refit_blas(macos_major: u32, macos_minor: u32) -> bool {
    if macos_major > 15 || (macos_major == 15 && macos_minor >= 4) {
        return true;
    }
    if macos_major == 15 && macos_minor >= 2 {
        return false;
    }
    true
}

/// Fast-trace BVH for static scenes or when refit is unsupported;
/// otherwise a refittable fast-build structure.
pub fn use_fast_trace_bvh(is_static_bvh: bool, refit_supported: bool) -> bool {
    is_static_bvh || !refit_supported
}

/// Usage flags for a BLAS build.
pub fn blas_usage_flags(
    fast_trace: bool,
    extended_limits: bool,
    macos_at_least_26: bool,
) -> u32 {
    let mut flags = usage::NONE;
    if extended_limits {
        flags |= usage::EXTENDED_LIMITS;
    }
    if !fast_trace {
        flags |= usage::REFIT | usage::PREFER_FAST_BUILD;
    } else if macos_at_least_26 {
        flags |= usage::PREFER_FAST_INTERSECTION;
    }
    flags
}

/// Motion steps for a geometry: more than one only with motion blur
/// enabled and motion data present.
pub fn motion_steps(motion_blur: bool, geometry_uses_motion: bool, steps: usize) -> usize {
    if motion_blur && geometry_uses_motion {
        steps.max(1)
    } else {
        1
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlasDescriptor {
    pub kind: &'static str,
    pub primitive_count: usize,
    pub motion_keyframes: usize,
    pub vertex_stride: usize,
    pub index_type: &'static str,
    pub opaque: bool,
    pub usage_flags: u32,
    pub status: String,
}

/// Mesh BLAS descriptor; empty meshes build nothing. Motion meshes
/// use the motion-triangle descriptor with clamped border mode.
pub fn build_blas_mesh_descriptor(
    num_triangles: usize,
    num_verts: usize,
    steps: usize,
    fast_trace: bool,
    extended_limits: bool,
    macos_at_least_26: bool,
    geometry_name: &str,
) -> Option<BlasDescriptor> {
    if num_triangles == 0 {
        return None;
    }
    let _ = num_verts;
    let kind = if steps > 1 { "motion_triangle" } else { "triangle" };
    let status = if steps > 1 {
        format!("Building motion mesh BLAS | {num_triangles} tris | {geometry_name} | {steps} motion keyframes")
    } else {
        format!("Building mesh BLAS | {num_triangles} tris | {geometry_name}")
    };
    Some(BlasDescriptor {
        kind,
        primitive_count: num_triangles,
        motion_keyframes: steps,
        vertex_stride: 12,
        index_type: "uint32",
        opaque: true,
        usage_flags: blas_usage_flags(fast_trace, extended_limits, macos_at_least_26),
        status,
    })
}

/// Hair BLAS descriptor; curve geometry needs macOS 14.
pub fn build_blas_hair_descriptor(
    num_curves: usize,
    num_segments: usize,
    steps: usize,
    fast_trace: bool,
    extended_limits: bool,
    macos_at_least_14: bool,
    macos_at_least_26: bool,
) -> Option<BlasDescriptor> {
    if num_curves == 0 || !macos_at_least_14 {
        return None;
    }
    Some(BlasDescriptor {
        kind: if steps > 1 { "motion_curve" } else { "curve" },
        primitive_count: num_segments,
        motion_keyframes: steps,
        vertex_stride: 12,
        index_type: "none",
        opaque: false,
        usage_flags: blas_usage_flags(fast_trace, extended_limits, macos_at_least_26),
        status: format!("Building hair BLAS | {num_curves} curves | {num_segments} segments"),
    })
}

/// Point-cloud BLAS descriptor (bounding-box primitives).
pub fn build_blas_pointcloud_descriptor(
    num_points: usize,
    steps: usize,
    fast_trace: bool,
    extended_limits: bool,
    macos_at_least_26: bool,
) -> Option<BlasDescriptor> {
    if num_points == 0 {
        return None;
    }
    Some(BlasDescriptor {
        kind: if steps > 1 { "motion_bounding_box" } else { "bounding_box" },
        primitive_count: num_points,
        motion_keyframes: steps,
        vertex_stride: 0,
        index_type: "none",
        opaque: false,
        usage_flags: blas_usage_flags(fast_trace, extended_limits, macos_at_least_26),
        status: format!("Building pointcloud BLAS | {num_points} points"),
    })
}

/// Radius samples gathered per curve: thick-linear curves keep every
/// key; other shapes duplicate the end keys so segments interpolate
/// correctly.
pub fn curve_radius_sample_count(num_keys: usize, thick_linear: bool) -> usize {
    if thick_linear {
        num_keys
    } else {
        num_keys + 2
    }
}

/// Decomposed transform (translation, rotation quaternion, scale,
/// shear) in component form for TLAS instances.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComponentTransform {
    pub translation: [f32; 3],
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
    pub shear: [f32; 3],
}

pub fn decomposed_to_component_transform(
    translation: [f32; 3],
    rotation: [f32; 4],
    scale: [f32; 3],
    shear: [f32; 3],
) -> ComponentTransform {
    ComponentTransform { translation, rotation, scale, shear }
}

pub fn component_transform_make_unit() -> ComponentTransform {
    ComponentTransform {
        translation: [0.0; 3],
        rotation: [0.0, 0.0, 0.0, 1.0],
        scale: [1.0; 3],
        shear: [0.0; 3],
    }
}

/// One TLAS instance as assembly sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TlasInstance {
    pub object_id: i32,
    pub blas_index: Option<usize>,
    pub visibility_mask: u32,
    pub motion_keyframes: usize,
}

/// Assembled TLAS: one slot per object, null BLAS where a geometry
/// has none, unique BLAS list for residency.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TlasAssembly {
    pub blas_slots: Vec<Option<usize>>,
    pub unique_blas: Vec<usize>,
    pub instance_count: usize,
    pub usage_flags: u32,
}

pub fn build_tlas_assembly(
    instances: &[TlasInstance],
    extended_limits: bool,
    refit: bool,
) -> TlasAssembly {
    let mut assembly = TlasAssembly {
        instance_count: instances.len(),
        usage_flags: if extended_limits { usage::EXTENDED_LIMITS } else { usage::NONE }
            | if refit { usage::REFIT } else { usage::NONE },
        ..TlasAssembly::default()
    };
    for instance in instances {
        assembly.blas_slots.push(instance.blas_index);
        if let Some(index) = instance.blas_index {
            if !assembly.unique_blas.contains(&index) {
                assembly.unique_blas.push(index);
            }
        }
    }
    assembly
}

/// BVH build state over stand-in acceleration-structure handles.
#[derive(Clone, Debug, Default)]
pub struct BvhMetal {
    pub accel_struct: u64,
    pub null_blas: u64,
    pub blas_array: Vec<u64>,
    pub unique_blas_array: Vec<u64>,
    pub motion_blur: bool,
    pub use_pcmi: bool,
    pub extended_limits: bool,
    pub actions: Vec<String>,
    next_handle: u64,
}

impl BvhMetal {
    pub fn new(motion_blur: bool, use_pcmi: bool, extended_limits: bool) -> Self {
        Self { motion_blur, use_pcmi, extended_limits, next_handle: 1, ..Self::default() }
    }

    /// Replace the acceleration structure, releasing the old one.
    pub fn set_accel_struct(&mut self, new_accel_struct: u64) {
        if self.accel_struct != 0 {
            self.actions.push(format!("release accel_struct {}", self.accel_struct));
        }
        self.accel_struct = new_accel_struct;
    }

    fn fresh_handle(&mut self) -> u64 {
        let handle = self.next_handle;
        self.next_handle += 1;
        handle
    }

    /// Build (or refit) one BLAS from its descriptor. Refit reuses
    /// the existing structure; a fresh build compacts when the
    /// fast-trace path is in use.
    pub fn build_blas(
        &mut self,
        descriptor: Option<BlasDescriptor>,
        refit: bool,
        throttler: &mut BvhMetalBuildThrottler,
        wired_size: usize,
    ) -> bool {
        let Some(descriptor) = descriptor else {
            return false;
        };
        self.actions.push(descriptor.status.clone());
        if refit && self.accel_struct != 0 {
            self.actions.push(format!("refitAccelerationStructure({})", descriptor.kind));
            return true;
        }
        if !throttler.try_acquire(wired_size) {
            self.actions.push("throttled: waiting for wired memory".into());
            return false;
        }
        self.actions.push(format!("buildAccelerationStructure({})", descriptor.kind));
        let handle = self.fresh_handle();
        self.set_accel_struct(handle);
        throttler.release(wired_size);
        true
    }

    /// Build the TLAS over all objects, creating the null BLAS on
    /// first need.
    pub fn build_tlas(&mut self, instances: &[TlasInstance], refit: bool) -> TlasAssembly {
        let assembly = build_tlas_assembly(instances, self.extended_limits, refit);
        if assembly.blas_slots.iter().any(|slot| slot.is_none()) && self.null_blas == 0 {
            self.null_blas = self.fresh_handle();
            self.actions.push("create null BLAS".into());
        }
        self.blas_array = assembly
            .blas_slots
            .iter()
            .map(|slot| slot.map(|i| i as u64 + 1).unwrap_or(self.null_blas))
            .collect();
        self.unique_blas_array =
            assembly.unique_blas.iter().map(|i| *i as u64 + 1).collect();
        let handle = self.fresh_handle();
        self.set_accel_struct(handle);
        self.actions.push(format!(
            "build TLAS | {} instances | {} unique BLAS",
            assembly.instance_count,
            assembly.unique_blas.len()
        ));
        assembly
    }

    /// Top-level build dispatch: single geometry builds a BLAS,
    /// otherwise the TLAS.
    pub fn build(&mut self, is_tlas: bool, refit: bool) -> &'static str {
        let _ = refit;
        if is_tlas {
            "build_TLAS"
        } else {
            "build_BLAS"
        }
    }

    pub fn destroy(&mut self) {
        self.set_accel_struct(0);
        if self.null_blas != 0 {
            self.actions.push("release null BLAS".into());
            self.null_blas = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn throttler() {
        let mut throttler = BvhMetalBuildThrottler::new(4000);
        assert_eq!(throttler.safe_wired_limit, 1000);
        // First build always proceeds, even oversized.
        assert!(throttler.try_acquire(5000));
        assert!(!throttler.try_acquire(1));
        throttler.release(5000);
        assert!(throttler.wait_for_all_done());
        assert!(throttler.try_acquire(600));
        assert!(throttler.try_acquire(400));
        assert!(!throttler.try_acquire(1));
    }
    #[test]
    fn refit_and_usage() {
        assert!(support_refit_blas(15, 1));
        assert!(!support_refit_blas(15, 2));
        assert!(!support_refit_blas(15, 3));
        assert!(support_refit_blas(15, 4));
        assert!(support_refit_blas(26, 0));
        assert!(use_fast_trace_bvh(true, true));
        assert!(use_fast_trace_bvh(false, false));
        assert!(!use_fast_trace_bvh(false, true));
        assert_eq!(
            blas_usage_flags(false, true, false),
            usage::EXTENDED_LIMITS | usage::REFIT | usage::PREFER_FAST_BUILD
        );
        assert_eq!(blas_usage_flags(true, false, true), usage::PREFER_FAST_INTERSECTION);
        assert_eq!(motion_steps(true, true, 3), 3);
        assert_eq!(motion_steps(true, false, 3), 1);
    }
    #[test]
    fn descriptors_and_tlas() {
        assert!(build_blas_mesh_descriptor(0, 0, 1, true, false, false, "m").is_none());
        let mesh = build_blas_mesh_descriptor(100, 60, 3, false, false, false, "cube").unwrap();
        assert_eq!(mesh.kind, "motion_triangle");
        assert!(mesh.status.contains("3 motion keyframes"));
        assert!(build_blas_hair_descriptor(10, 90, 1, true, false, false, false).is_none());
        let hair = build_blas_hair_descriptor(10, 90, 1, true, false, true, false).unwrap();
        assert_eq!(hair.primitive_count, 90);
        assert_eq!(curve_radius_sample_count(5, true), 5);
        assert_eq!(curve_radius_sample_count(5, false), 7);
        let unit = component_transform_make_unit();
        assert_eq!(unit.scale, [1.0; 3]);
        assert_eq!(unit.rotation, [0.0, 0.0, 0.0, 1.0]);

        let mut bvh = BvhMetal::new(false, false, false);
        let mut throttler = BvhMetalBuildThrottler::new(1 << 30);
        assert!(bvh.build_blas(Some(mesh), false, &mut throttler, 1024));
        assert_ne!(bvh.accel_struct, 0);
        let instances = [
            TlasInstance { object_id: 0, blas_index: Some(0), visibility_mask: 1, motion_keyframes: 1 },
            TlasInstance { object_id: 1, blas_index: None, visibility_mask: 1, motion_keyframes: 1 },
            TlasInstance { object_id: 2, blas_index: Some(0), visibility_mask: 1, motion_keyframes: 1 },
        ];
        let assembly = bvh.build_tlas(&instances, false);
        assert_eq!(assembly.unique_blas, [0]);
        assert_eq!(bvh.blas_array.len(), 3);
        assert_ne!(bvh.null_blas, 0);
        assert_eq!(bvh.build(true, false), "build_TLAS");
        bvh.destroy();
        assert_eq!(bvh.accel_struct, 0);
    }
}
