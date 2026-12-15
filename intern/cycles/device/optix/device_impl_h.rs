//! Rust port of `intern/cycles/device/optix/device_impl.h`: OptiX
//! program-group layout (raygen/miss/hit/callable), pipelines, shader
//! binding table records, and the OptiX device class declaration.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/optix/device_impl.h";
pub const ORIGINAL_LINES: u32 = 166;
pub const STATUS: &str = "written";

/// Base class, forward declarations and feature gate.
pub const BASE_CLASS: &str = "CUDADevice";
pub const FORWARD_DECLS: [&str; 2] = ["BVHOptiX", "KernelParamsOptiX"];
pub const FEATURE_GATE: &str = "WITH_OPTIX";

/// Ray-generation program groups, in table order.
pub const RAYGEN_GROUPS: [&str; 20] = [
    "PG_RGEN_INTERSECT_CLOSEST",
    "PG_RGEN_INTERSECT_SHADOW",
    "PG_RGEN_INTERSECT_SUBSURFACE",
    "PG_RGEN_INTERSECT_VOLUME_STACK",
    "PG_RGEN_INTERSECT_DEDICATED_LIGHT",
    "PG_RGEN_INTERSECT_MNEE",
    "PG_RGEN_SHADE_BACKGROUND",
    "PG_RGEN_SHADE_LIGHT_NEE",
    "PG_RGEN_SHADE_LIGHT_FORWARD",
    "PG_RGEN_SHADE_SURFACE",
    "PG_RGEN_SHADE_SURFACE_RAYTRACE",
    "PG_RGEN_SHADE_VOLUME",
    "PG_RGEN_SHADE_VOLUME_RAY_MARCHING",
    "PG_RGEN_SHADE_SHADOW",
    "PG_RGEN_SHADE_DEDICATED_LIGHT",
    "PG_RGEN_EVAL_DISPLACE",
    "PG_RGEN_EVAL_BACKGROUND",
    "PG_RGEN_EVAL_CURVE_SHADOW_TRANSPARENCY",
    "PG_RGEN_INIT_FROM_CAMERA",
    "PG_RGEN_EVAL_VOLUME_DENSITY",
];

/// Hit program groups: default/shadow/local/volume variants across
/// triangle, motion, curve (linear/ribbon, with/without motion) and
/// point-cloud geometry.
pub const HIT_GROUPS: [&str; 24] = [
    "PG_HITD", "PG_HITS", "PG_HITL", "PG_HITV",
    "PG_HITD_MOTION", "PG_HITS_MOTION", "PG_HITL_MOTION", "PG_HITV_MOTION",
    "PG_HITD_CURVE_LINEAR", "PG_HITS_CURVE_LINEAR", "PG_HITV_CURVE_LINEAR",
    "PG_HITL_CURVE_LINEAR",
    "PG_HITD_CURVE_LINEAR_MOTION", "PG_HITS_CURVE_LINEAR_MOTION",
    "PG_HITV_CURVE_LINEAR_MOTION", "PG_HITL_CURVE_LINEAR_MOTION",
    "PG_HITD_CURVE_RIBBON", "PG_HITS_CURVE_RIBBON", "PG_HITV_CURVE_RIBBON",
    "PG_HITL_CURVE_RIBBON",
    "PG_HITD_POINTCLOUD", "PG_HITS_POINTCLOUD", "PG_HITV_POINTCLOUD",
    "PG_HITL_POINTCLOUD",
];

/// Callable program groups (SVM ambient occlusion and bevel).
pub const CALLABLE_GROUPS: [&str; 2] = ["PG_CALL_SVM_AO", "PG_CALL_SVM_BEVEL"];

pub const NUM_MISS_PROGRAM_GROUPS: usize = 1;
pub const NUM_HIT_PROGRAM_GROUPS: usize = 24;
pub const NUM_CALLABLE_PROGRAM_GROUPS: usize = 2;

/// Offsets into the single program-group table.
pub const MISS_PROGRAM_GROUP_OFFSET: usize = RAYGEN_GROUPS.len();
pub const HIT_PROGRAM_GROUP_OFFSET: usize = MISS_PROGRAM_GROUP_OFFSET + NUM_MISS_PROGRAM_GROUPS;
pub const CALLABLE_PROGRAM_GROUPS_BASE: usize =
    HIT_PROGRAM_GROUP_OFFSET + NUM_HIT_PROGRAM_GROUPS;
pub const NUM_PROGRAM_GROUPS: usize =
    CALLABLE_PROGRAM_GROUPS_BASE + NUM_CALLABLE_PROGRAM_GROUPS;

/// Which section of the table an index falls in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramGroupKind {
    Raygen,
    Miss,
    Hit,
    Callable,
}

pub fn program_group_kind(index: usize) -> Option<ProgramGroupKind> {
    if index < MISS_PROGRAM_GROUP_OFFSET {
        Some(ProgramGroupKind::Raygen)
    } else if index < HIT_PROGRAM_GROUP_OFFSET {
        Some(ProgramGroupKind::Miss)
    } else if index < CALLABLE_PROGRAM_GROUPS_BASE {
        Some(ProgramGroupKind::Hit)
    } else if index < NUM_PROGRAM_GROUPS {
        Some(ProgramGroupKind::Callable)
    } else {
        None
    }
}

/// Name of a program group by table index.
pub fn program_group_name(index: usize) -> Option<&'static str> {
    match program_group_kind(index)? {
        ProgramGroupKind::Raygen => RAYGEN_GROUPS.get(index).copied(),
        ProgramGroupKind::Miss => Some("PG_MISS"),
        ProgramGroupKind::Hit => HIT_GROUPS.get(index - HIT_PROGRAM_GROUP_OFFSET).copied(),
        ProgramGroupKind::Callable => {
            CALLABLE_GROUPS.get(index - CALLABLE_PROGRAM_GROUPS_BASE).copied()
        }
    }
}

/// The two pipelines: shading and intersection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pipeline {
    Shade,
    Intersect,
}
pub const NUM_PIPELINES: usize = 2;
pub const NUM_BUILTIN_MODULES: usize = 4;

/// Shader binding table record: just the OptiX header in this layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SbtRecord {
    pub header: [u8; 32],
}

impl Default for SbtRecord {
    fn default() -> Self {
        Self { header: [0; 32] }
    }
}

/// Device class state mirroring the header members; native OptiX
/// handles are presence flags / counts.
#[derive(Clone, Debug)]
pub struct OptixDevice {
    pub device_id: String,
    pub headless: bool,
    pub has_context: bool,
    pub has_module: bool,
    pub has_mnee_module: bool,
    pub has_shader_raytrace_module: bool,
    pub builtin_modules_loaded: usize,
    pub pipelines_created: usize,
    pub program_groups_created: usize,
    pub osl_modules: usize,
    pub osl_groups: usize,
    pub error: String,
}

impl OptixDevice {
    pub fn new(device_id: impl Into<String>, headless: bool) -> Self {
        Self {
            device_id: device_id.into(),
            headless,
            has_context: false,
            has_module: false,
            has_mnee_module: false,
            has_shader_raytrace_module: false,
            builtin_modules_loaded: 0,
            pipelines_created: 0,
            program_groups_created: 0,
            osl_modules: 0,
            osl_groups: 0,
            error: String::new(),
        }
    }
    /// Ready to launch when context, module, both pipelines and the
    /// full program-group table exist.
    pub fn launch_ready(&self) -> bool {
        self.has_context
            && self.has_module
            && self.pipelines_created == NUM_PIPELINES
            && self.program_groups_created == NUM_PROGRAM_GROUPS
            && self.error.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_layout() {
        assert_eq!(MISS_PROGRAM_GROUP_OFFSET, 20);
        assert_eq!(HIT_PROGRAM_GROUP_OFFSET, 21);
        assert_eq!(CALLABLE_PROGRAM_GROUPS_BASE, 45);
        assert_eq!(NUM_PROGRAM_GROUPS, 47);
        assert_eq!(program_group_name(0), Some("PG_RGEN_INTERSECT_CLOSEST"));
        assert_eq!(program_group_name(20), Some("PG_MISS"));
        assert_eq!(program_group_name(21), Some("PG_HITD"));
        assert_eq!(program_group_name(46), Some("PG_CALL_SVM_BEVEL"));
        assert_eq!(program_group_name(47), None);
        assert_eq!(program_group_kind(30), Some(ProgramGroupKind::Hit));
    }
    #[test]
    fn launch_readiness() {
        let mut d = OptixDevice::new("OPTIX_0", false);
        assert!(!d.launch_ready());
        d.has_context = true;
        d.has_module = true;
        d.pipelines_created = NUM_PIPELINES;
        d.program_groups_created = NUM_PROGRAM_GROUPS;
        assert!(d.launch_ready());
    }
}
