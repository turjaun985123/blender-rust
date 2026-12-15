//! Rust port of `intern/cycles/device/metal/kernel.h`: pipeline
//! types, intersection-function table kinds, kernel/dispatch pipeline
//! descriptors, and the shader-cache interface.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/metal/kernel.h";
pub const ORIGINAL_LINES: u32 = 134;
pub const STATUS: &str = "written";

/// Intersection function tables, one per ray kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetalRtTable {
    Default,
    Shadow,
    ShadowAll,
    Volume,
    Local,
    LocalMotionBlur,
    LocalSingleHit,
    LocalSingleHitMotionBlur,
}

impl MetalRtTable {
    pub const COUNT: usize = 8;
    pub fn all() -> [Self; 8] {
        [
            Self::Default,
            Self::Shadow,
            Self::ShadowAll,
            Self::Volume,
            Self::Local,
            Self::LocalMotionBlur,
            Self::LocalSingleHit,
            Self::LocalSingleHitMotionBlur,
        ]
    }
    pub fn index(&self) -> usize {
        *self as usize
    }
}

/// Pipeline state object types: a generic kernel usable everywhere,
/// and specialised intersection/shading kernels compiled per scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MetalPipelineType {
    Generic,
    SpecializedIntersect,
    SpecializedShade,
}

impl MetalPipelineType {
    pub const COUNT: usize = 3;
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Generic => "PSO_GENERIC",
            Self::SpecializedIntersect => "PSO_SPECIALIZED_INTERSECT",
            Self::SpecializedShade => "PSO_SPECIALIZED_SHADE",
        }
    }
    /// Specialised pipelines are per-scene; the generic one is shared
    /// and cached across sessions.
    pub fn is_specialized(&self) -> bool {
        *self != Self::Generic
    }
}

/// Kernel features that require MetalRT intersection tables.
pub mod metalrt_feature {
    pub const HAIR: u64 = 1 << 0;
    pub const HAIR_THICK: u64 = 1 << 1;
    pub const POINTCLOUD: u64 = 1 << 2;
    pub const MASK: u64 = HAIR | HAIR_THICK | POINTCLOUD;
}

pub fn kernel_type_as_string(pso_type: MetalPipelineType) -> &'static str {
    pso_type.as_str()
}

/// A pipeline shareable between queues.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetalKernelPipeline {
    pub pipeline_id: i32,
    pub originating_device_id: i32,
    pub mtl_library: u64,
    pub pso_type: MetalPipelineType,
    pub kernels_md5: String,
    pub usage_count: usize,
    pub use_metalrt: bool,
    pub kernel_features: u64,
    pub threads_per_threadgroup: i32,
    pub device_kernel: String,
    pub loaded: bool,
    pub function: u64,
    pub pipeline: u64,
    pub num_threads_per_block: i32,
    pub error_str: String,
    pub table_function_counts: [usize; MetalRtTable::COUNT],
}

impl MetalKernelPipeline {
    pub fn new(pipeline_id: i32, device_kernel: &str, pso_type: MetalPipelineType) -> Self {
        Self {
            pipeline_id,
            originating_device_id: 0,
            mtl_library: 0,
            pso_type,
            kernels_md5: String::new(),
            usage_count: 0,
            use_metalrt: false,
            kernel_features: 0,
            threads_per_threadgroup: 0,
            device_kernel: device_kernel.to_string(),
            loaded: false,
            function: 0,
            pipeline: 0,
            num_threads_per_block: 0,
            error_str: String::new(),
            table_function_counts: [0; MetalRtTable::COUNT],
        }
    }
    /// Binary archives cache specialised pipelines; generic ones are
    /// already cached as libraries.
    pub fn should_use_binary_archive(&self) -> bool {
        self.pso_type.is_specialized()
    }
    pub fn is_ready(&self) -> bool {
        self.loaded && self.pipeline != 0
    }
}

/// An instanced pipeline bound to one queue, with its intersection
/// function tables.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetalDispatchPipeline {
    pub pipeline_id: i32,
    pub device_id: i32,
    pub pso_type: MetalPipelineType,
    pub pipeline: u64,
    pub num_threads_per_block: i32,
    pub intersection_func_tables: [u64; MetalRtTable::COUNT],
}

impl Default for MetalDispatchPipeline {
    fn default() -> Self {
        Self {
            pipeline_id: -1,
            device_id: 0,
            pso_type: MetalPipelineType::Generic,
            pipeline: 0,
            num_threads_per_block: 0,
            intersection_func_tables: [0; MetalRtTable::COUNT],
        }
    }
}

impl MetalDispatchPipeline {
    pub fn free_intersection_function_tables(&mut self) {
        self.intersection_func_tables = [0; MetalRtTable::COUNT];
    }
    pub fn has_table(&self, table: MetalRtTable) -> bool {
        self.intersection_func_tables[table.index()] != 0
    }
}

/// Shader-cache interface operations.
pub const KERNELS_OPERATIONS: [&str; 7] = [
    "num_incomplete_specialization_requests",
    "get_loaded_kernel_count",
    "should_load_kernels",
    "load",
    "get_best_pipeline",
    "wait_for_all",
    "is_benchmark_warmup",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pipeline_types_and_tables() {
        assert_eq!(kernel_type_as_string(MetalPipelineType::Generic), "PSO_GENERIC");
        assert!(!MetalPipelineType::Generic.is_specialized());
        assert!(MetalPipelineType::SpecializedShade.is_specialized());
        assert_eq!(MetalRtTable::all().len(), MetalRtTable::COUNT);
        assert_eq!(MetalRtTable::LocalSingleHitMotionBlur.index(), 7);
        assert_eq!(metalrt_feature::MASK, 0b111);
    }
    #[test]
    fn pipeline_descriptors() {
        let mut pipeline =
            MetalKernelPipeline::new(1, "integrator_shade_surface", MetalPipelineType::SpecializedShade);
        assert!(pipeline.should_use_binary_archive());
        assert!(!pipeline.is_ready());
        pipeline.loaded = true;
        pipeline.pipeline = 5;
        assert!(pipeline.is_ready());
        let mut dispatch = MetalDispatchPipeline::default();
        assert_eq!(dispatch.pipeline_id, -1);
        dispatch.intersection_func_tables[MetalRtTable::Shadow.index()] = 3;
        assert!(dispatch.has_table(MetalRtTable::Shadow));
        dispatch.free_intersection_function_tables();
        assert!(!dispatch.has_table(MetalRtTable::Shadow));
    }
}
