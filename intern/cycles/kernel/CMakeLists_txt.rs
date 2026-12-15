//! Rust port of upstream Blender file `intern/cycles/kernel/CMakeLists.txt` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 467;
pub const STATUS: &str = "written-partial: CMake execution/install rules modelled as data and option logic";

// Kernel build description as data: header groups, install destinations,
// backend subdirectories and the interface library that ties them together.
#[derive(Clone,Copy,Debug)]
pub struct HeaderGroup { pub name:&'static str, pub source_group:&'static str,
    pub install_dir:Option<&'static str>, pub headers:&'static [&'static str] }
pub const HEADER_GROUPS:&[HeaderGroup]=&[
 HeaderGroup{name:"SRC_KERNEL_DEVICE_GPU_HEADERS",source_group:"device\\gpu",install_dir:Some("source/kernel/device/gpu"),headers:&["device/gpu/block_sizes.h","device/gpu/image.h","device/gpu/kernel.h","device/gpu/parallel_active_index.h","device/gpu/parallel_prefix_sum.h","device/gpu/parallel_sorted_index.h","device/gpu/work_stealing.h"]},
 HeaderGroup{name:"SRC_KERNEL_CLOSURE_HEADERS",source_group:"closure",install_dir:Some("source/kernel/closure"),headers:&["closure/alloc.h","closure/bsdf.h","closure/bsdf_ashikhmin_velvet.h","closure/bsdf_burley.h","closure/bsdf_diffuse.h","closure/bsdf_diffuse_ramp.h","closure/bsdf_microfacet.h","closure/bsdf_oren_nayar.h","closure/bsdf_phong_ramp.h","closure/bsdf_ray_portal.h","closure/bsdf_sheen.h","closure/bsdf_toon.h","closure/bsdf_transparent.h","closure/bsdf_util.h","closure/bsdf_ashikhmin_shirley.h","closure/bsdf_hair.h","closure/bssrdf.h","closure/emissive.h","closure/openpbr_util.h","closure/volume.h","closure/volume_util.h","closure/volume_henyey_greenstein.h","closure/volume_rayleigh.h","closure/volume_fournier_forand.h","closure/volume_draine.h","closure/bsdf_principled_hair_chiang.h","closure/bsdf_principled_hair_huang.h"]},
 HeaderGroup{name:"SRC_KERNEL_SVM_HEADERS",source_group:"svm",install_dir:Some("source/kernel/svm"),headers:&["svm/svm.h","svm/ao.h","svm/aov.h","svm/attribute.h","svm/bevel.h","svm/blackbody.h","svm/boolean_math.h","svm/bump.h","svm/camera.h","svm/clamp.h","svm/closure.h","svm/convert.h","svm/checker.h","svm/color_util.h","svm/brick.h","svm/displace.h","svm/fresnel.h","svm/wireframe.h","svm/wavelength.h","svm/gabor.h","svm/gamma.h","svm/brightness.h","svm/geometry.h","svm/gradient.h","svm/hsv.h","svm/ies.h","svm/image.h","svm/invert.h","svm/light_path.h","svm/magic.h","svm/map_range.h","svm/mapping.h","svm/mapping_util.h","svm/math.h","svm/math_util.h","svm/integer_math.h","svm/mix.h","svm/node_types.h","svm/node_types_template.h","svm/noise.h","svm/noisetex.h","svm/normal.h","svm/ramp.h","svm/ramp_util.h","svm/radial_tiling.h","svm/radial_tiling_shared.h","svm/raycast.h","svm/scene_time.h","svm/sepcomb_color.h","svm/sepcomb_vector.h","svm/sky.h","svm/tex_coord.h","svm/fractal_noise.h","svm/types.h","svm/util.h","svm/value.h","svm/vector_rotate.h","svm/vector_transform.h","svm/voronoi.h","svm/wave.h","svm/white_noise.h"]},
 HeaderGroup{name:"SRC_KERNEL_BAKE_HEADERS",source_group:"bake",install_dir:Some("source/kernel/bake"),headers:&["bake/bake.h"]},
 HeaderGroup{name:"SRC_KERNEL_BVH_HEADERS",source_group:"bvh",install_dir:Some("source/kernel/bvh"),headers:&["bvh/bvh.h","bvh/intersect_filter.h","bvh/nodes.h","bvh/shadow_all.h","bvh/local.h","bvh/traversal.h","bvh/types.h","bvh/util.h","bvh/volume.h","bvh/volume_all.h"]},
 HeaderGroup{name:"SRC_KERNEL_CAMERA_HEADERS",source_group:"camera",install_dir:Some("source/kernel/camera"),headers:&["camera/camera.h","camera/projection.h"]},
 HeaderGroup{name:"SRC_KERNEL_FILM_HEADERS",source_group:"film",install_dir:Some("source/kernel/film"),headers:&["film/adaptive_sampling.h","film/aov_passes.h","film/data_passes.h","film/denoising_passes.h","film/volume_guiding_denoise.h","film/cryptomatte_passes.h","film/light_passes.h","film/read.h","film/write.h"]},
 HeaderGroup{name:"SRC_KERNEL_INTEGRATOR_HEADERS",source_group:"integrator",install_dir:Some("source/kernel/integrator"),headers:&["integrator/displacement_shader.h","integrator/init_from_bake.h","integrator/init_from_camera.h","integrator/intersect_dedicated_light.h","integrator/intersect_closest.h","integrator/intersect_mnee.h","integrator/intersect_shadow.h","integrator/intersect_subsurface.h","integrator/intersect_volume_stack.h","integrator/guiding.h","integrator/megakernel.h","integrator/mnee.h","integrator/path_state.h","integrator/shade_background.h","integrator/shade_light.h","integrator/shade_shadow.h","integrator/shade_surface.h","integrator/shade_volume.h","integrator/shade_dedicated_light.h","integrator/shadow_catcher.h","integrator/shadow_linking.h","integrator/shadow_state_template.h","integrator/state_flow.h","integrator/state.h","integrator/state_template.h","integrator/state_util.h","integrator/subsurface_disk.h","integrator/subsurface.h","integrator/subsurface_random_walk.h","integrator/surface_shader.h","integrator/volume_shader.h","integrator/volume_stack.h"]},
 HeaderGroup{name:"SRC_KERNEL_LIGHT_HEADERS",source_group:"light",install_dir:Some("source/kernel/light"),headers:&["light/area.h","light/background.h","light/common.h","light/distribution.h","light/light.h","light/point.h","light/sample.h","light/spot.h","light/sun.h","light/tree.h","light/triangle.h"]},
 HeaderGroup{name:"SRC_KERNEL_SAMPLE_HEADERS",source_group:"sample",install_dir:Some("source/kernel/sample"),headers:&["sample/lcg.h","sample/mapping.h","sample/mis.h","sample/pattern.h","sample/sobol_burley.h","sample/tabulated_sobol.h","sample/util.h"]},
 HeaderGroup{name:"SRC_KERNEL_UTIL_HEADERS",source_group:"util",install_dir:Some("source/kernel/util"),headers:&["util/colorspace.h","util/differential.h","util/ies.h","util/image.h","util/image_2d.h","util/image_3d.h","util/lookup_table.h","util/nanovdb.h","util/profiler.h"]},
 HeaderGroup{name:"SRC_KERNEL_TYPES_HEADERS",source_group:"kernel",install_dir:Some("source/kernel"),headers:&["constants.h","data_arrays.h","data_template.h","features.h","globals.h","image.h","tables.h","types.h"]},
 HeaderGroup{name:"SRC_UTIL_HEADERS",source_group:"util",install_dir:Some("source/util"),headers:&["../util/atomic.h","../util/color.h","../util/defines.h","../util/guiding.h","../util/half.h","../util/hash.h","../util/math.h","../util/math_base.h","../util/math_fast.h","../util/math_intersect.h","../util/math_float2.h","../util/math_float3.h","../util/math_float4.h","../util/math_float8.h","../util/math_int2.h","../util/math_int3.h","../util/math_int4.h","../util/math_int8.h","../util/math_dual.h","../util/math_float3x3.h","../util/math_quaternion.h","../util/math_spherical_harmonics.h","../util/projection.h","../util/projection_inverse.h","../util/rect.h","../util/static_assert.h","../util/transform.h","../util/types.h","../util/types_base.h","../util/types_float2.h","../util/types_float3.h","../util/types_float4.h","../util/types_float8.h","../util/types_gpu_compressed.h","../util/types_image.h","../util/types_int2.h","../util/types_int3.h","../util/types_int4.h","../util/types_int8.h","../util/types_normal.h","../util/types_spectrum.h","../util/types_spherical_harmonics.h","../util/types_rgbe.h","../util/types_uchar2.h","../util/types_uchar3.h","../util/types_uchar4.h","../util/types_uint2.h","../util/types_uint3.h","../util/types_uint4.h","../util/types_ushort4.h","../util/types_dual.h","../util/types_float3x3.h","../util/types_quaternion.h"]},
];
pub const INCLUDE_DIRS:&[&str]=&[".."];
pub const SYSTEM_INCLUDE_DIRS:&[&str]=&[];
pub const LIBRARIES:&[&str]=&[];
/// OSL headers are only added when WITH_CYCLES_OSL is on.
pub const OSL_HEADERS:&[&str]=&["osl/osl.h","osl/camera.h","osl/closures_setup.h",
    "osl/closures_template.h","osl/services_gpu.h","osl/strings.h","osl/types.h"];
pub fn kernel_headers(with_osl:bool)->Vec<&'static str>{
    let mut out=Vec::new();
    for g in HEADER_GROUPS {
        if g.name=="SRC_UTIL_HEADERS"||g.name=="SRC_KERNEL_DEVICE_GPU_HEADERS" { continue; }
        out.extend_from_slice(g.headers); }
    if with_osl { out.extend_from_slice(OSL_HEADERS); }
    out }
/// Sources of the cycles_kernel INTERFACE library.
pub fn interface_sources(with_osl:bool)->Vec<&'static str>{
    let mut out=kernel_headers(with_osl);
    for g in HEADER_GROUPS {
        if g.name=="SRC_KERNEL_DEVICE_GPU_HEADERS"||g.name=="SRC_UTIL_HEADERS" {
            out.extend_from_slice(g.headers); } }
    out }
pub const BACKEND_SUBDIRECTORIES:&[&str]=&["device/cpu","device/cuda","device/hip",
    "device/hiprt","device/metal","device/oneapi","device/optix"];
pub const BACKEND_LIBRARIES:&[&str]=&["cycles_kernel_cpu","cycles_kernel_cuda",
    "cycles_kernel_optix","cycles_kernel_hip","cycles_kernel_hiprt",
    "cycles_kernel_oneapi"];
#[derive(Clone,Copy,Debug,Default)]
pub struct BuildOptions { pub with_blender:bool, pub with_cycles_osl:bool,
    pub with_compiler_asan:bool, pub unix_not_apple:bool,
    pub parallel_device_kernel_build:bool }
impl BuildOptions {
    /// Install path differs for standalone Cycles vs Blender.
    pub fn install_path(&self)->&'static str{
        if self.with_blender{"../"}else{"cycles"} }
    pub fn runtime_lib_dir(&self)->Option<&'static str>{
        if self.unix_not_apple{Some("lib")}else{None} }
    /// GPU kernel targets depend on the CPU kernel target unless parallel
    /// device kernel builds are enabled.
    pub fn gpu_kernel_dependencies(&self)->Vec<(&'static str,&'static str)>{
        if self.parallel_device_kernel_build { return Vec::new(); }
        BACKEND_LIBRARIES.iter().filter(|l|**l!="cycles_kernel_cpu")
            .map(|l|(*l,"cycles_kernel_cpu")).collect() }
}
/// zstd_compress helper executable (kernel source compression).
pub const ZSTD_COMPRESS_SOURCE:&str="../cmake/zstd_compress.cpp";
pub const ZSTD_COMPRESS_LIBRARIES:&[&str]=&["bf::dependencies::zstd",
    "bf::dependencies::pthreads"];
pub fn group_by_name(name:&str)->Option<&'static HeaderGroup>{
    HEADER_GROUPS.iter().find(|g|g.name==name) }
#[cfg(test)] mod tests { use super::*;
  #[test] fn groups_present(){ assert!(group_by_name("SRC_KERNEL_BVH_HEADERS")
      .unwrap().headers.contains(&"bvh/bvh.h"));
    assert!(kernel_headers(false).len()<kernel_headers(true).len());
    assert!(interface_sources(false).len()>kernel_headers(false).len()); }
  #[test] fn dependencies(){ let o=BuildOptions::default();
    assert_eq!(o.gpu_kernel_dependencies().len(),5);
    let p=BuildOptions{parallel_device_kernel_build:true,..Default::default()};
    assert!(p.gpu_kernel_dependencies().is_empty()); } }
