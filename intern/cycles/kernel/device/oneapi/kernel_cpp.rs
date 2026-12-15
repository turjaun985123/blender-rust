//! Rust port of upstream Blender file `intern/cycles/kernel/device/oneapi/kernel.cpp` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/oneapi/kernel.cpp";
pub const ORIGINAL_LINES: u32 = 911;
pub const STATUS: &str = "written-partial: SYCL queue submission and Embree GPU compilation modelled; kernel/feature selection logic ported";

/// oneAPI kernel loading and enqueue: name resolution, feature-based
/// kernel filtering, Embree feature translation and dispatch table.
pub const DEVICE_KERNELS: &[&str] = &["ADAPTIVE_SAMPLING_CONVERGENCE_CHECK", "ADAPTIVE_SAMPLING_CONVERGENCE_FILTER_X", "ADAPTIVE_SAMPLING_CONVERGENCE_FILTER_Y", "CRYPTOMATTE_POSTPROCESS", "FILM_CONVERT_", "FILTER_COLOR_FLIP_Y", "FILTER_COLOR_POSTPROCESS", "FILTER_COLOR_POSTPROCESS_FROM_SURFACE", "FILTER_COLOR_PREPROCESS", "FILTER_COLOR_PREPROCESS_TO_SURFACE", "FILTER_GUIDING_PREPROCESS", "FILTER_GUIDING_PREPROCESS_TO_SURFACE", "FILTER_GUIDING_SET_FAKE_ALBEDO", "INTEGRATOR_ACTIVE_PATHS_ARRAY", "INTEGRATOR_COMPACT_PATHS_ARRAY", "INTEGRATOR_COMPACT_SHADOW_PATHS_ARRAY", "INTEGRATOR_COMPACT_SHADOW_STATES", "INTEGRATOR_COMPACT_STATES", "INTEGRATOR_INIT_FROM_BAKE", "INTEGRATOR_INIT_FROM_CAMERA", "INTEGRATOR_INTERSECT_CLOSEST", "INTEGRATOR_INTERSECT_DEDICATED_LIGHT", "INTEGRATOR_INTERSECT_MNEE", "INTEGRATOR_INTERSECT_SHADOW", "INTEGRATOR_INTERSECT_SUBSURFACE", "INTEGRATOR_INTERSECT_VOLUME_STACK", "INTEGRATOR_MEGAKERNEL", "INTEGRATOR_QUEUED_PATHS_ARRAY", "INTEGRATOR_QUEUED_SHADOW_PATHS_ARRAY", "INTEGRATOR_RESET", "INTEGRATOR_SHADE_BACKGROUND", "INTEGRATOR_SHADE_DEDICATED_LIGHT", "INTEGRATOR_SHADE_LIGHT_FORWARD", "INTEGRATOR_SHADE_LIGHT_NEE", "INTEGRATOR_SHADE_SHADOW", "INTEGRATOR_SHADE_SURFACE", "INTEGRATOR_SHADE_SURFACE_RAYTRACE", "INTEGRATOR_SHADE_VOLUME", "INTEGRATOR_SHADE_VOLUME_RAY_MARCHING", "INTEGRATOR_SHADOW_CATCHER_COUNT_POSSIBLE_SPLITS", "INTEGRATOR_SHADOW_PATH_MNEE_PENDING", "INTEGRATOR_SORTED_PATHS_ARRAY", "INTEGRATOR_SORT_BUCKET_PASS", "INTEGRATOR_SORT_WRITE_PASS", "INTEGRATOR_TERMINATED_PATHS_ARRAY", "INTEGRATOR_TERMINATED_SHADOW_PATHS_ARRAY", "PREFIX_SUM", "SHADER_EVAL_BACKGROUND", "SHADER_EVAL_CURVE_SHADOW_TRANSPARENCY", "SHADER_EVAL_DISPLACE", "SHADER_EVAL_VOLUME_DENSITY", "VOLUME_GUIDING_FILTER_X", "VOLUME_GUIDING_FILTER_Y"];
pub fn device_kernel_from_name(name: &str) -> Option<usize> {
    let pos = name.find("ccl_gpu_kernel_")?;
    let short = &name[pos + "ccl_gpu_kernel_".len()..];
    DEVICE_KERNELS.iter().position(|k| k.to_lowercase() == short)
}
pub fn device_kernel_as_string(index: usize) -> Option<String> {
    DEVICE_KERNELS.get(index).map(|k| k.to_lowercase())
}
// Kernel feature bits (names from the original; values are local).
pub const KERNEL_FEATURE_HAIR: u64 = 1 << 0;
pub const KERNEL_FEATURE_HAIR_THICK: u64 = 1 << 1;
pub const KERNEL_FEATURE_POINTCLOUD: u64 = 1 << 2;
pub const KERNEL_FEATURE_OBJECT_MOTION: u64 = 1 << 3;
pub const KERNEL_FEATURE_GSPLATS: u64 = 1 << 4;
pub const KERNEL_FEATURE_NODE_RAYTRACE: u64 = 1 << 5;
pub const KERNEL_FEATURE_MNEE: u64 = 1 << 6;
pub const KERNEL_FEATURE_VOLUME: u64 = 1 << 7;
pub const KERNEL_FEATURE_PATH_TRACING: u64 = 1 << 8;
pub const KERNEL_FEATURE_BAKING: u64 = 1 << 9;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RtcFeatureFlags(pub u32);
pub const RTC_FEATURE_TRIANGLE: u32 = 1 << 0;
pub const RTC_FEATURE_CURVE: u32 = 1 << 1;
pub const RTC_FEATURE_POINT: u32 = 1 << 2;
pub const RTC_FEATURE_MOTION: u32 = 1 << 3;
pub fn embree_features_from_kernel_features(kernel_features: u64) -> RtcFeatureFlags {
    let mut f = RTC_FEATURE_TRIANGLE;
    if kernel_features & (KERNEL_FEATURE_HAIR | KERNEL_FEATURE_HAIR_THICK) != 0 {
        f |= RTC_FEATURE_CURVE;
    }
    if kernel_features & KERNEL_FEATURE_POINTCLOUD != 0 { f |= RTC_FEATURE_POINT; }
    if kernel_features & KERNEL_FEATURE_OBJECT_MOTION != 0 { f |= RTC_FEATURE_MOTION; }
    if kernel_features & KERNEL_FEATURE_GSPLATS != 0 { f |= RTC_FEATURE_POINT; }
    RtcFeatureFlags(f)
}
pub fn kernel_is_required_for_features(kernel_name: &str, kernel_features: u64) -> bool {
    if !kernel_name.contains("ccl_gpu_kernel_") { return false; }
    let has = |bit: u64| kernel_features & bit != 0;
    if !has(KERNEL_FEATURE_NODE_RAYTRACE)
        && kernel_name.contains("integrator_shade_surface_raytrace") { return false; }
    if !has(KERNEL_FEATURE_MNEE)
        && kernel_name.contains("integrator_intersect_mnee") { return false; }
    if !has(KERNEL_FEATURE_VOLUME)
        && kernel_name.contains("integrator_intersect_volume_stack") { return false; }
    if !has(KERNEL_FEATURE_PATH_TRACING | KERNEL_FEATURE_BAKING)
        && ["integrator_intersect_closest", "integrator_intersect_shadow",
            "integrator_intersect_subsurface", "integrator_intersect_mnee",
            "integrator_intersect_dedicated_light"]
            .iter().any(|k| kernel_name.contains(k)) { return false; }
    true
}
pub fn kernel_is_compatible_with_hardware_raytracing(kernel_name: &str) -> bool {
    !kernel_name.contains("integrator_intersect_mnee")
        && !kernel_name.contains("integrator_shade_surface_raytrace")
}
pub fn kernel_has_intersections(kernel_name: &str) -> bool {
    kernel_name.contains("intersect") || kernel_name.contains("raytrace")
}
#[derive(Clone, Copy, Debug, Default)]
pub struct KernelInfo { pub max_work_group_size: usize, pub max_sub_group_size: u32,
                        pub max_num_work_groups: usize, pub eus_per_xe_core: u32 }
pub fn compute_max_num_work_groups(info: &KernelInfo, work_group_size: usize) -> usize {
    if info.eus_per_xe_core == 0 || info.max_sub_group_size == 0 { return 0; }
    if work_group_size == 0 || work_group_size > info.max_work_group_size { return 0; }
    let subgroups = work_group_size.div_ceil(info.max_sub_group_size as usize);
    (info.eus_per_xe_core as usize) / subgroups.max(1)
}
/// Test kernel: B = A + 1 elementwise, verified on the host.
pub fn run_test_kernel(a: &[i32]) -> (Vec<i32>, bool) {
    let b: Vec<i32> = a.iter().map(|x| x + 1).collect();
    let ok = b.iter().zip(a).all(|(y, x)| *y == x + 1);
    (b, ok)
}
pub fn zero_memory_on_device(buffer: &mut [u8]) -> bool {
    buffer.iter_mut().for_each(|b| *b = 0); true
}
#[derive(Clone, Debug, Default)]
pub struct LoadedKernels { pub names: Vec<String>, pub infos: Vec<KernelInfo> }
pub fn load_kernels(all_names: &[&str], kernel_features: u64,
                    use_hardware_raytracing: bool) -> LoadedKernels {
    let names: Vec<String> = all_names.iter().copied()
        .filter(|n| kernel_is_required_for_features(n, kernel_features))
        .filter(|n| !use_hardware_raytracing
                    || kernel_is_compatible_with_hardware_raytracing(n))
        .map(|n| n.to_string()).collect();
    let infos = vec![KernelInfo::default(); names.len()];
    LoadedKernels { names, infos }
}
pub fn enqueue_kernel(loaded: &LoadedKernels, kernel_index: usize,
                      global_size: usize, local_size: usize) -> bool {
    kernel_index < loaded.names.len() && global_size > 0 && local_size > 0
        && global_size % local_size == 0
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn feature_filtering() {
        let rt = "ccl_gpu_kernel_integrator_shade_surface_raytrace";
        assert!(!kernel_is_required_for_features(rt, KERNEL_FEATURE_PATH_TRACING));
        assert!(kernel_is_required_for_features(
            rt, KERNEL_FEATURE_PATH_TRACING | KERNEL_FEATURE_NODE_RAYTRACE));
        assert!(!kernel_is_compatible_with_hardware_raytracing(rt));
        assert!(kernel_has_intersections("ccl_gpu_kernel_integrator_intersect_closest"));
        let f = embree_features_from_kernel_features(KERNEL_FEATURE_HAIR);
        assert!(f.0 & RTC_FEATURE_CURVE != 0);
        assert_eq!(run_test_kernel(&[1, 2]).0, vec![2, 3]);
    }
}
