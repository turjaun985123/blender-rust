//! Rust port of `intern/cycles/device/metal/kernel.mm`: the shader
//! cache — per-architecture occupancy tuning, specialization
//! eligibility, pipeline request queueing with variant purging,
//! binary-archive naming, and best-pipeline selection. Native Metal
//! compilation is recorded as backend actions over stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/metal/kernel.mm";
pub const ORIGINAL_LINES: u32 = 935;
pub const STATUS: &str = "written-partial: MTLFunction/MTLComputePipelineState creation, function-constant binding, intersection-function table construction and compile-thread execution omitted; occupancy tuning tables, specialization eligibility, request queueing/purging, archive naming, constant-value descriptors and best-pipeline selection modelled over stand-ins";

use std::collections::VecDeque;

pub const MAX_POSSIBLE_GPUS_ON_SYSTEM: usize = 8;
/// Cached variants kept per kernel and pipeline type.
pub const MAX_VARIANTS_PER_PSO_TYPE: usize = 3;
/// Default compiler thread limit before the macOS 13.3 query.
pub const DEFAULT_COMPILER_THREADS: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AppleGpuArchitecture {
    M1,
    M2,
    M2Big,
    M3,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetalPipelineType {
    Generic,
    SpecializedIntersect,
    SpecializedShade,
}

impl MetalPipelineType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Generic => "PSO_GENERIC",
            Self::SpecializedIntersect => "PSO_SPECIALIZED_INTERSECT",
            Self::SpecializedShade => "PSO_SPECIALIZED_SHADE",
        }
    }
}

pub fn kernel_type_as_string(pso_type: MetalPipelineType) -> &'static str {
    pso_type.as_str()
}

/// Occupancy tuning for one kernel: threads per threadgroup and the
/// resulting threads-per-block figure. Zero means untuned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OccupancyTuningParameters {
    pub threads_per_threadgroup: i32,
    pub num_threads_per_block: i32,
}

/// Tuned kernels per architecture, as (kernel, threadgroup, block).
/// M3 relies on dynamic caching: everything at 64/64. The sort passes
/// are tuned to 1024/1024 on every architecture.
pub fn occupancy_tuning(
    architecture: AppleGpuArchitecture,
    kernel_name: &str,
) -> OccupancyTuningParameters {
    if matches!(kernel_name, "integrator_sort_bucket_pass" | "integrator_sort_write_pass") {
        return OccupancyTuningParameters { threads_per_threadgroup: 1024, num_threads_per_block: 1024 };
    }
    if architecture >= AppleGpuArchitecture::M3 {
        return OccupancyTuningParameters { threads_per_threadgroup: 64, num_threads_per_block: 64 };
    }
    let table: &[(&str, i32, i32)] = match architecture {
        AppleGpuArchitecture::M2Big => &[
            ("integrator_compact_shadow_states", 384, 128),
            ("integrator_init_from_camera", 640, 128),
            ("integrator_intersect_closest", 1024, 64),
            ("integrator_intersect_shadow", 704, 704),
            ("integrator_intersect_subsurface", 640, 32),
            ("integrator_queued_paths_array", 896, 768),
            ("integrator_shade_background", 512, 128),
            ("integrator_shade_shadow", 32, 32),
            ("integrator_shade_surface", 768, 576),
            ("integrator_sorted_paths_array", 896, 768),
        ],
        AppleGpuArchitecture::M2 => &[
            ("integrator_compact_shadow_states", 32, 32),
            ("integrator_init_from_camera", 832, 32),
            ("integrator_intersect_closest", 64, 64),
            ("integrator_intersect_shadow", 64, 64),
            ("integrator_intersect_subsurface", 704, 32),
            ("integrator_queued_paths_array", 1024, 256),
            ("integrator_shade_background", 64, 32),
            ("integrator_shade_shadow", 256, 256),
            ("integrator_shade_surface", 448, 384),
            ("integrator_sorted_paths_array", 1024, 1024),
        ],
        _ => &[
            ("integrator_compact_shadow_states", 256, 128),
            ("integrator_init_from_camera", 768, 32),
            ("integrator_intersect_closest", 512, 128),
            ("integrator_intersect_shadow", 384, 128),
            ("integrator_intersect_subsurface", 512, 64),
            ("integrator_queued_paths_array", 512, 256),
            ("integrator_shade_background", 512, 128),
            ("integrator_shade_shadow", 384, 32),
            ("integrator_shade_surface", 576, 384),
            ("integrator_sorted_paths_array", 832, 832),
        ],
    };
    for (name, threadgroup, block) in table {
        if *name == kernel_name {
            return OccupancyTuningParameters {
                threads_per_threadgroup: *threadgroup,
                num_threads_per_block: *block,
            };
        }
    }
    OccupancyTuningParameters::default()
}

pub mod kernel_feature {
    pub const NODE_RAYTRACE: u64 = 1 << 0;
    pub const MNEE: u64 = 1 << 1;
}

/// Shading kernels specialise under the shade PSO, intersection
/// kernels under the intersect PSO.
pub fn is_shade_kernel(kernel_name: &str) -> bool {
    matches!(
        kernel_name,
        "integrator_shade_background"
            | "integrator_shade_light_nee"
            | "integrator_shade_light_forward"
            | "integrator_shade_surface"
            | "integrator_shade_surface_raytrace"
            | "integrator_shade_volume"
            | "integrator_shade_volume_ray_marching"
            | "integrator_shade_shadow"
            | "integrator_shade_dedicated_light"
    )
}

pub fn is_intersection_kernel(kernel_name: &str) -> bool {
    kernel_name.starts_with("integrator_intersect_")
        || kernel_name == "integrator_shade_surface_raytrace"
}

/// Whether a pipeline should be requested: cache running, kernel has
/// a GPU function, feature-gated kernels need their feature,
/// specialised PSOs only cover shading/intersection kernels of the
/// matching kind, and an identical md5 is not re-requested.
#[allow(clippy::too_many_arguments)]
pub fn should_load_kernel(
    running: bool,
    kernel_name: &str,
    kernel_ordinal: usize,
    intersect_closest_ordinal: usize,
    kernel_features: u64,
    pso_type: MetalPipelineType,
    device_kernels_md5: &str,
    cached_md5s: &[String],
) -> bool {
    if !running {
        return false;
    }
    if matches!(kernel_name, "integrator_megakernel" | "integrator_shadow_path_mnee_pending") {
        return false;
    }
    if kernel_name == "integrator_shade_surface_raytrace"
        && kernel_features & kernel_feature::NODE_RAYTRACE == 0
    {
        return false;
    }
    if kernel_name == "integrator_intersect_mnee" && kernel_features & kernel_feature::MNEE == 0 {
        return false;
    }
    if pso_type != MetalPipelineType::Generic {
        if kernel_ordinal < intersect_closest_ordinal
            || !(is_shade_kernel(kernel_name) || is_intersection_kernel(kernel_name))
        {
            return false;
        }
        let is_shade_pso = pso_type == MetalPipelineType::SpecializedShade;
        if is_shade_pso != is_shade_kernel(kernel_name) {
            return false;
        }
        if cached_md5s.iter().any(|md5| md5 == device_kernels_md5) {
            return false;
        }
    }
    true
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pipeline {
    pub pipeline_id: i32,
    pub originating_device_id: i32,
    pub pso_type: MetalPipelineType,
    pub kernels_md5: String,
    pub device_kernel: String,
    pub threads_per_threadgroup: i32,
    pub num_threads_per_block: i32,
    pub loaded: bool,
    pub usage_count: usize,
}

/// Shader cache for one GPU: request queue, cached pipelines per
/// kernel, and incomplete-request accounting.
#[derive(Clone, Debug)]
pub struct ShaderCache {
    pub architecture: AppleGpuArchitecture,
    pub running: bool,
    pub pipelines: Vec<Vec<Pipeline>>,
    pub request_queue: VecDeque<Pipeline>,
    pub incomplete_requests: i32,
    pub incomplete_specialization_requests: i32,
    pub compiler_threads_spawned: usize,
    next_pipeline_id: i32,
}

impl ShaderCache {
    pub fn new(architecture: AppleGpuArchitecture, kernel_count: usize) -> Self {
        Self {
            architecture,
            running: true,
            pipelines: vec![Vec::new(); kernel_count],
            request_queue: VecDeque::new(),
            incomplete_requests: 0,
            incomplete_specialization_requests: 0,
            compiler_threads_spawned: 0,
            next_pipeline_id: 0,
        }
    }

    /// Queue a pipeline request, spawning compiler threads on first
    /// use and applying occupancy tuning over the device default.
    #[allow(clippy::too_many_arguments)]
    pub fn load_kernel(
        &mut self,
        kernel: usize,
        kernel_name: &str,
        originating_device_id: i32,
        pso_type: MetalPipelineType,
        kernels_md5: &str,
        device_max_threads_per_threadgroup: i32,
        max_compiler_threads: usize,
    ) -> bool {
        if self.compiler_threads_spawned == 0 {
            self.compiler_threads_spawned = max_compiler_threads.max(DEFAULT_COMPILER_THREADS);
        }
        let cached: Vec<String> = self
            .pipelines
            .get(kernel)
            .map(|c| c.iter().map(|p| p.kernels_md5.clone()).collect())
            .unwrap_or_default();
        if !should_load_kernel(
            self.running,
            kernel_name,
            kernel,
            2,
            kernel_feature::NODE_RAYTRACE | kernel_feature::MNEE,
            pso_type,
            kernels_md5,
            &cached,
        ) {
            return false;
        }
        self.incomplete_requests += 1;
        if pso_type != MetalPipelineType::Generic {
            self.incomplete_specialization_requests += 1;
        }
        let tuning = occupancy_tuning(self.architecture, kernel_name);
        let (threadgroup, block) = if tuning.threads_per_threadgroup != 0 {
            (tuning.threads_per_threadgroup, tuning.num_threads_per_block)
        } else {
            (device_max_threads_per_threadgroup, 0)
        };
        let pipeline = Pipeline {
            pipeline_id: self.next_pipeline_id,
            originating_device_id,
            pso_type,
            kernels_md5: kernels_md5.to_string(),
            device_kernel: kernel_name.to_string(),
            threads_per_threadgroup: threadgroup,
            num_threads_per_block: block,
            loaded: false,
            usage_count: 0,
        };
        self.next_pipeline_id += 1;
        self.request_queue.push_back(pipeline);
        true
    }

    /// Service one queued request: cancelled devices drop their
    /// requests; completed pipelines enter the cache, purging the
    /// oldest variants beyond three per pipeline type.
    pub fn compile_next(&mut self, kernel: usize, device_cancelled: bool) -> bool {
        let Some(mut pipeline) = self.request_queue.pop_front() else {
            return false;
        };
        self.incomplete_requests -= 1;
        if pipeline.pso_type != MetalPipelineType::Generic {
            self.incomplete_specialization_requests -= 1;
        }
        if device_cancelled || !self.running {
            return true;
        }
        pipeline.loaded = true;
        if kernel < self.pipelines.len() {
            let collection = &mut self.pipelines[kernel];
            collection.push(pipeline);
            let pso_type = collection.last().unwrap().pso_type;
            while collection.iter().filter(|p| p.pso_type == pso_type).count()
                > MAX_VARIANTS_PER_PSO_TYPE
            {
                if let Some(pos) = collection.iter().position(|p| p.pso_type == pso_type) {
                    collection.remove(pos);
                } else {
                    break;
                }
            }
        }
        true
    }

    /// Fastest available pipeline: a loaded specialised variant
    /// matching the device md5 wins over the generic one.
    pub fn get_best_pipeline(
        &self,
        kernel: usize,
        specialization_level: MetalPipelineType,
        device_kernels_md5: &str,
    ) -> Option<&Pipeline> {
        let collection = self.pipelines.get(kernel)?;
        if specialization_level != MetalPipelineType::Generic {
            if let Some(p) = collection.iter().find(|p| {
                p.loaded && p.pso_type == specialization_level && p.kernels_md5 == device_kernels_md5
            }) {
                return Some(p);
            }
        }
        collection.iter().find(|p| p.loaded && p.pso_type == MetalPipelineType::Generic)
    }

    pub fn loaded_kernel_count(&self) -> usize {
        self.pipelines.iter().filter(|c| c.iter().any(|p| p.loaded)).count()
    }
    pub fn wait_for_all(&self) -> bool {
        self.incomplete_requests == 0
    }
}

/// Binary archive path: device name sanitised to alphanumerics and
/// underscores, then kernel, pipeline type, and md5.
pub fn binary_archive_name(
    device_name: &str,
    kernel_name: &str,
    pso_type: MetalPipelineType,
    md5_hex: &str,
) -> String {
    let sanitised: String = device_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    format!("kernels/{sanitised}/{kernel_name}/{}/{md5_hex}.bin", pso_type.as_str())
}

/// Function-constant descriptor for one kernel-data member: index,
/// Metal data type, and whether it is specialised or left dummy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstantValue {
    pub index_name: String,
    pub metal_data_type: &'static str,
    pub specialised: bool,
}

pub fn constant_values(members: &[(&str, &str, &str, bool)]) -> Vec<ConstantValue> {
    let mut values = vec![ConstantValue {
        index_name: "Kernel_DummyConstant".into(),
        metal_data_type: "int",
        specialised: false,
    }];
    for (parent, name, kind, specialised) in members {
        values.push(ConstantValue {
            index_name: format!("KernelData_{parent}_{name}"),
            metal_data_type: match *kind {
                "float" => "float",
                "float2" => "float2",
                "float4" => "float4",
                _ => "int",
            },
            specialised: *specialised,
        });
    }
    values
}

/// GPU function name inside the Metal library.
pub fn metal_function_name(kernel_name: &str) -> String {
    format!("cycles_metal_{kernel_name}")
}

/// Benchmark warm-up is signalled by a `--warm-up` process argument.
pub fn is_benchmark_warmup(args: &[String]) -> bool {
    args.iter().any(|arg| arg == "--warm-up")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tuning_tables() {
        let m3 = occupancy_tuning(AppleGpuArchitecture::M3, "integrator_shade_surface");
        assert_eq!((m3.threads_per_threadgroup, m3.num_threads_per_block), (64, 64));
        let m1 = occupancy_tuning(AppleGpuArchitecture::M1, "integrator_shade_surface");
        assert_eq!((m1.threads_per_threadgroup, m1.num_threads_per_block), (576, 384));
        let sort = occupancy_tuning(AppleGpuArchitecture::M2, "integrator_sort_write_pass");
        assert_eq!(sort.threads_per_threadgroup, 1024);
        assert_eq!(
            occupancy_tuning(AppleGpuArchitecture::M2, "integrator_reset"),
            OccupancyTuningParameters::default()
        );
    }
    #[test]
    fn eligibility() {
        let features = kernel_feature::NODE_RAYTRACE;
        assert!(should_load_kernel(
            true, "integrator_shade_surface", 11, 2, features,
            MetalPipelineType::SpecializedShade, "abc", &[]
        ));
        assert!(!should_load_kernel(
            true, "integrator_shade_surface", 11, 2, features,
            MetalPipelineType::SpecializedIntersect, "abc", &[]
        ));
        assert!(!should_load_kernel(
            true, "integrator_shade_surface", 11, 2, features,
            MetalPipelineType::SpecializedShade, "abc", &["abc".to_string()]
        ));
        assert!(!should_load_kernel(
            true, "integrator_intersect_mnee", 7, 2, features,
            MetalPipelineType::Generic, "abc", &[]
        ));
        assert!(!should_load_kernel(
            false, "integrator_reset", 31, 2, features, MetalPipelineType::Generic, "abc", &[]
        ));
    }
    #[test]
    fn cache_flow() {
        let mut cache = ShaderCache::new(AppleGpuArchitecture::M2Big, 40);
        assert!(cache.load_kernel(
            11, "integrator_shade_surface", 1, MetalPipelineType::Generic, "md5", 512, 2
        ));
        assert_eq!(cache.incomplete_requests, 1);
        assert_eq!(cache.compiler_threads_spawned, 2);
        assert!(cache.compile_next(11, false));
        assert!(cache.wait_for_all());
        let best = cache.get_best_pipeline(11, MetalPipelineType::Generic, "md5").unwrap();
        assert_eq!(best.threads_per_threadgroup, 768);
        assert_eq!(cache.loaded_kernel_count(), 1);
        // Cancelled device requests are dropped, not cached.
        assert!(cache.load_kernel(
            12, "integrator_shade_volume", 2, MetalPipelineType::Generic, "md5", 512, 2
        ));
        assert!(cache.compile_next(12, true));
        assert_eq!(cache.loaded_kernel_count(), 1);
        assert_eq!(
            binary_archive_name("Apple M2 Pro", "integrator_reset", MetalPipelineType::Generic, "ff"),
            "kernels/Apple_M2_Pro/integrator_reset/PSO_GENERIC/ff.bin"
        );
        assert!(is_benchmark_warmup(&["blender".into(), "--warm-up".into()]));
        assert_eq!(metal_function_name("integrator_reset"), "cycles_metal_integrator_reset");
    }
}
