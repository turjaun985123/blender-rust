//! Rust port of `intern/cycles/device/hiprt/device_impl.cpp`: the
//! HIP-RT device — support probing, kernel compilation/loading,
//! BLAS preparation for triangles/curves/points, TLAS instance
//! mapping, and delayed BVH release. Native HIP-RT calls are
//! recorded as backend actions over stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hiprt/device_impl.cpp";
pub const ORIGINAL_LINES: u32 = 933;
pub const STATUS: &str = "written-partial: HIP-RT context/function-table/scene/geometry native calls, hipcc subprocess compilation and device buffer uploads omitted; support probing, transform conversion, BLAS input preparation and build-option choice, TLAS instance-id mapping, scratch-buffer growth and delayed-release logic modelled over stand-ins";

pub const BVH_LAYOUT_HIPRT: u32 = 1 << 3;

/// Library paths probed on Linux, where some distributions split the
/// unversioned `libamdhip64.so` HIP-RT needs into another package.
pub const HIP_LIBRARY_PATHS: [&str; 3] = [
    "libamdhip64.so",
    "/opt/rocm/lib/libamdhip64.so",
    "/opt/rocm/hip/lib/libamdhip64.so",
];

/// Support probe: on Linux, supported when any candidate library
/// loads; elsewhere always supported. The result is cached by the
/// caller after the first probe.
pub fn is_supported(is_linux: bool, loadable: &[bool]) -> bool {
    if !is_linux {
        return true;
    }
    loadable.iter().any(|ok| *ok)
}

pub fn get_bvh_layout_mask(_kernel_features: u64) -> u32 {
    BVH_LAYOUT_HIPRT
}

/// Cycles transform (three rows of xyzw) to the HIP-RT frame matrix
/// layout (same rows, plain 3x4).
pub fn get_hiprt_transform(tfm: [[f32; 4]; 3]) -> [[f32; 4]; 3] {
    tfm
}

/// Extra common flags HIP-RT adds on top of the HIP device flags.
pub fn compile_kernel_get_common_cflags(hip_cflags: &str, hiprt_include: &str) -> String {
    format!("{hip_cflags} -I\"{hiprt_include}\" -DWITH_HIPRT")
}

pub fn precompiled_fatbin_path(name: &str, arch: &str) -> String {
    format!("lib/{name}_{arch}.fatbin.zst")
}

/// Load decision mirroring the HIP device: keep an already-loaded
/// module, fail without context/support/fatbin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadDecision {
    AlreadyLoaded,
    NoContext,
    Unsupported,
    NoFatbin,
    Load,
}

pub fn load_kernels_decision(
    module_loaded: bool,
    has_context: bool,
    supported: bool,
    fatbin_empty: bool,
) -> LoadDecision {
    if module_loaded {
        LoadDecision::AlreadyLoaded
    } else if !has_context {
        LoadDecision::NoContext
    } else if !supported {
        LoadDecision::Unsupported
    } else if fatbin_empty {
        LoadDecision::NoFatbin
    } else {
        LoadDecision::Load
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryKind {
    Mesh,
    Volume,
    Hair,
    PointCloud,
    AreaLight,
    BackgroundLight,
    PointLight,
    SpotLight,
    SunLight,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildQuality {
    PreferHighQuality,
    PreferBalanced,
}

/// BLAS build plan for one geometry: which preparation runs and with
/// which build-quality flag. Empty geometry and lights build nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlasPlan {
    Triangle { quality: BuildQuality },
    Curve { quality: BuildQuality },
    Point { quality: BuildQuality },
    Skip,
}

pub fn build_blas_plan(kind: GeometryKind, primitive_count: usize) -> BlasPlan {
    match kind {
        GeometryKind::Mesh | GeometryKind::Volume => {
            if primitive_count == 0 {
                BlasPlan::Skip
            } else {
                BlasPlan::Triangle { quality: BuildQuality::PreferHighQuality }
            }
        }
        GeometryKind::Hair => {
            if primitive_count == 0 {
                BlasPlan::Skip
            } else {
                BlasPlan::Curve { quality: BuildQuality::PreferBalanced }
            }
        }
        GeometryKind::PointCloud => {
            if primitive_count == 0 {
                BlasPlan::Skip
            } else {
                BlasPlan::Point { quality: BuildQuality::PreferBalanced }
            }
        }
        _ => BlasPlan::Skip,
    }
}

/// Prepared BLAS input descriptor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlasInput {
    /// "triangle_mesh" or "aabb_list".
    pub primitive_kind: &'static str,
    pub geom_type: &'static str,
    pub primitive_count: usize,
    pub triangle_stride: usize,
    pub vertex_stride: usize,
    pub error: Option<String>,
}

/// Triangle BLAS: a native triangle mesh normally; with motion blur
/// it becomes a custom-primitive AABB list (one bound per triangle,
/// grown over all motion steps).
pub fn prepare_triangle_blas(
    num_triangles: usize,
    num_verts: usize,
    motion_blur: bool,
    bounds_allocated: bool,
    data_allocated: bool,
) -> BlasInput {
    if motion_blur {
        BlasInput {
            primitive_kind: "aabb_list",
            geom_type: "motion_triangle",
            primitive_count: num_triangles,
            triangle_stride: 0,
            vertex_stride: 0,
            error: (!bounds_allocated)
                .then(|| "Failed to allocate triangle custom_primitive_bound for BLAS".to_string()),
        }
    } else {
        let _ = num_verts;
        BlasInput {
            primitive_kind: "triangle_mesh",
            geom_type: "triangle",
            primitive_count: num_triangles,
            triangle_stride: 3 * 4,
            vertex_stride: 12,
            error: (!data_allocated)
                .then(|| "Failed to allocate triangle data for BLAS".to_string()),
        }
    }
}

/// Curve BLAS: one AABB per segment, bounds grown from keys and
/// radius (over motion steps when present).
pub fn prepare_curve_blas(num_segments: usize, bounds_allocated: bool) -> BlasInput {
    BlasInput {
        primitive_kind: "aabb_list",
        geom_type: "curve",
        primitive_count: num_segments,
        triangle_stride: 0,
        vertex_stride: 0,
        error: (!bounds_allocated)
            .then(|| "Failed to allocate curve custom_primitive_bound for BLAS".to_string()),
    }
}

/// Point-cloud BLAS: one AABB per point.
pub fn prepare_point_blas(num_points: usize, bounds_allocated: bool) -> BlasInput {
    BlasInput {
        primitive_kind: "aabb_list",
        geom_type: "point",
        primitive_count: num_points,
        triangle_stride: 0,
        vertex_stride: 0,
        error: (!bounds_allocated)
            .then(|| "Failed to allocate point custom_primitive_bound for BLAS".to_string()),
    }
}

/// One TLAS instance as the mapping logic sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TlasInstance {
    pub object_id: i32,
    pub has_blas: bool,
    pub transform_frames: usize,
    pub visibility: u32,
}

/// TLAS mapping results: HIP-RT only receives instances with a BLAS,
/// so user instance ids map back to Cycles object ids; transform
/// headers locate each instance's frame matrices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TlasMapping {
    pub user_instance_id: Vec<i32>,
    pub blas_ptr_present: Vec<bool>,
    pub prim_visibility: Vec<u32>,
    pub transform_headers: Vec<(usize, usize)>,
    pub total_transform_frames: usize,
}

pub fn build_tlas_mapping(instances: &[TlasInstance]) -> TlasMapping {
    let mut mapping = TlasMapping::default();
    for instance in instances {
        mapping.blas_ptr_present.push(instance.has_blas);
        if !instance.has_blas {
            continue;
        }
        mapping.user_instance_id.push(instance.object_id);
        mapping.prim_visibility.push(instance.visibility);
        mapping
            .transform_headers
            .push((mapping.total_transform_frames, instance.transform_frames.max(1)));
        mapping.total_transform_frames += instance.transform_frames.max(1);
    }
    mapping
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildOperation {
    Build,
    Update,
}

pub fn tlas_build_operation(refit: bool) -> BuildOperation {
    if refit {
        BuildOperation::Update
    } else {
        BuildOperation::Build
    }
}

/// Device state: context/scene handles, scratch buffer growth,
/// stale-BVH delayed release, and recorded backend actions.
#[derive(Clone, Debug, Default)]
pub struct HiprtDevice {
    pub hiprt_context: u64,
    pub hiprt_module: u64,
    pub scene: u64,
    pub functions_table: u64,
    pub scratch_buffer_size: usize,
    pub stale_bvh: Vec<u64>,
    pub use_motion_blur: bool,
    pub error: Option<String>,
    pub actions: Vec<String>,
}

impl HiprtDevice {
    pub fn new() -> Self {
        Self::default()
    }

    /// Create context and function table (4 primitive types by 4
    /// filter functions); failures are named errors.
    pub fn init(&mut self, context_ok: bool, table_ok: bool, trace_logging: bool) -> bool {
        if !context_ok {
            self.error = Some("Failed to create HIPRT context".into());
            return false;
        }
        self.hiprt_context = 1;
        if !table_ok {
            self.error = Some("Failed to create HIPRT Function Table".into());
            return false;
        }
        self.functions_table = 1;
        self.actions.push(if trace_logging {
            "hiprtSetLogLevel(info|warn|error)".into()
        } else {
            "hiprtSetLogLevel(none)".into()
        });
        true
    }

    pub fn const_copy_to(&mut self, name: &str, size: usize) {
        self.actions.push(format!(
            "hipModuleGetGlobal(kernel_params); hipMemcpyHtoD(+offsetof({name}), {size})"
        ));
    }

    /// Grow the shared scratch buffer when a build needs more than
    /// the current size; returns whether it (re)allocated.
    pub fn ensure_scratch_buffer(&mut self, needed: usize, alloc_ok: bool) -> bool {
        if needed <= self.scratch_buffer_size {
            return true;
        }
        self.actions.push(format!("scratch_buffer.alloc({needed}); zero_to_device"));
        if !alloc_ok {
            self.error = Some("Failed to allocate scratch buffer for BLAS".into());
            return false;
        }
        self.scratch_buffer_size = needed;
        true
    }

    /// Build one BLAS from its plan; scratch-size/create/build
    /// failures map to the original's error strings.
    pub fn build_blas(
        &mut self,
        plan: BlasPlan,
        scratch_needed: Option<usize>,
        create_ok: bool,
        build_ok: bool,
    ) -> bool {
        if plan == BlasPlan::Skip || self.error.is_some() {
            return plan == BlasPlan::Skip;
        }
        let Some(scratch) = scratch_needed else {
            self.error = Some("Failed to get scratch buffer size for BLAS".into());
            return false;
        };
        if !create_ok {
            self.error = Some("Failed to create BLAS".into());
            return false;
        }
        self.actions.push("hiprtCreateGeometry".into());
        if !self.ensure_scratch_buffer(scratch, true) {
            self.actions.push("hiprtDestroyGeometry".into());
            return false;
        }
        self.actions.push("hiprtBuildGeometry(build)".into());
        if !build_ok {
            self.error = Some("Failed to build BLAS".into());
            return false;
        }
        true
    }

    /// Release is delayed: the geometry handle is queued and only
    /// destroyed at the next build, so in-flight kernels cannot see
    /// unmapped memory.
    pub fn release_bvh(&mut self, hiprt_geom: u64) {
        self.stale_bvh.push(hiprt_geom);
    }
    pub fn free_bvh_memory_delayed(&mut self) -> usize {
        let count = self.stale_bvh.len();
        for _ in 0..count {
            self.actions.push("hiprtDestroyGeometry(stale)".into());
        }
        self.stale_bvh.clear();
        count
    }

    /// Top-level build: flush delayed frees, then BLAS for a single
    /// geometry or TLAS (destroying the previous scene first).
    pub fn build_bvh(&mut self, is_tlas: bool, refit: bool) -> bool {
        if self.error.is_some() {
            return false;
        }
        self.free_bvh_memory_delayed();
        self.actions.push("Building HIPRT acceleration structure".into());
        if is_tlas {
            if self.scene != 0 {
                self.actions.push("hiprtDestroyScene".into());
                self.scene = 0;
            }
            let op = match tlas_build_operation(refit) {
                BuildOperation::Build => "build",
                BuildOperation::Update => "update",
            };
            self.actions.push(format!("hiprtBuildScene({op})"));
            self.scene = 1;
        } else {
            self.actions.push("build_blas".into());
        }
        true
    }

    /// Destructor order: delayed frees, scene buffers, stack buffer,
    /// function table, scene, module, context.
    pub fn destroy(&mut self) {
        self.free_bvh_memory_delayed();
        for name in [
            "user_instance_id.free",
            "prim_visibility.free",
            "hiprt_blas_ptr.free",
            "blas_ptr.free",
            "instance_transform_matrix.free",
            "transform_headers.free",
            "hiprtDestroyGlobalStackBuffer",
            "hiprtDestroyFuncTable",
            "hiprtDestroyScene",
        ] {
            self.actions.push(name.into());
        }
        if self.hiprt_module != 0 {
            self.actions.push("hipModuleUnload(hiprt)".into());
            self.hiprt_module = 0;
        }
        self.actions.push("hiprtDestroyContext".into());
        self.hiprt_context = 0;
        self.scene = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn support_and_transform() {
        assert!(is_supported(false, &[]));
        assert!(!is_supported(true, &[false, false, false]));
        assert!(is_supported(true, &[false, true, false]));
        assert_eq!(get_bvh_layout_mask(0), BVH_LAYOUT_HIPRT);
        let tfm = [[1.0, 0.0, 0.0, 2.0], [0.0, 1.0, 0.0, 3.0], [0.0, 0.0, 1.0, 4.0]];
        assert_eq!(get_hiprt_transform(tfm), tfm);
        assert!(compile_kernel_get_common_cflags("-std=c++17", "/hiprt").contains("WITH_HIPRT"));
    }
    #[test]
    fn blas_plans_and_inputs() {
        assert_eq!(build_blas_plan(GeometryKind::Mesh, 0), BlasPlan::Skip);
        assert_eq!(build_blas_plan(GeometryKind::SunLight, 5), BlasPlan::Skip);
        assert!(matches!(
            build_blas_plan(GeometryKind::Hair, 5),
            BlasPlan::Curve { quality: BuildQuality::PreferBalanced }
        ));
        let tri = prepare_triangle_blas(10, 30, false, true, true);
        assert_eq!(tri.primitive_kind, "triangle_mesh");
        assert_eq!(tri.triangle_stride, 12);
        let motion = prepare_triangle_blas(10, 30, true, false, true);
        assert_eq!(motion.geom_type, "motion_triangle");
        assert!(motion.error.is_some());
        assert_eq!(prepare_curve_blas(7, true).primitive_count, 7);
        assert!(prepare_point_blas(7, false).error.is_some());
    }
    #[test]
    fn tlas_mapping_and_lifecycle() {
        let instances = [
            TlasInstance { object_id: 10, has_blas: true, transform_frames: 2, visibility: 1 },
            TlasInstance { object_id: 11, has_blas: false, transform_frames: 1, visibility: 1 },
            TlasInstance { object_id: 12, has_blas: true, transform_frames: 1, visibility: 0 },
        ];
        let mapping = build_tlas_mapping(&instances);
        assert_eq!(mapping.user_instance_id, [10, 12]);
        assert_eq!(mapping.blas_ptr_present, [true, false, true]);
        assert_eq!(mapping.transform_headers, [(0, 2), (2, 1)]);
        assert_eq!(mapping.total_transform_frames, 3);

        let mut device = HiprtDevice::new();
        assert!(device.init(true, true, false));
        assert!(device.build_blas(
            build_blas_plan(GeometryKind::Mesh, 3),
            Some(4096),
            true,
            true
        ));
        assert_eq!(device.scratch_buffer_size, 4096);
        device.release_bvh(42);
        assert!(device.build_bvh(true, true));
        assert_eq!(device.stale_bvh.len(), 0);
        assert!(device.actions.iter().any(|a| a == "hiprtBuildScene(update)"));
        device.destroy();
        assert_eq!(device.hiprt_context, 0);
    }
}
