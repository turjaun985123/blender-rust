//! Storm (Hydra/USD) render tests: backend/vendor blocklists and report configuration.
pub const ORIGINAL_PATH: &str = "tests/python/storm_render_tests.py";
pub const ORIGINAL_LINES: u32 = 364;
pub const STATUS: &str = "written-partial: Hydra Storm rendering modelled as blocklist/report construction; all blocklists preserved";
use std::path::Path;
pub const BLOCKLIST: &[&str] = &[
    "image_cache_evict.blend",
    "image_mipmap_.*.blend",
    "openpbr_.*.blend",
];
pub const BLOCKLIST_HYDRA: &[&str] = &[
    "image.*_half.*.blend",
    "image.*_float.*.blend",
    "image.blend",
    "normal_map_transform.blend",
    "overlapping_octrees.blend",
    "white_noise_256spp.blend",
    "principled_bsdf_thin_glass.blend",
    "osl_camera_.*.blend",
    "many_lights.blend",
    "principled_bsdf_dispersion.blend",
    "gsplat_.*.blend",
];
pub const BLOCKLIST_USD: &[&str] = &[
    "image.*_half.*.blend",
    "image.*_float.*.blend",
    "normal_map_transform.blend",
    "light_tree_node_subtended_angle.blend",
    "overlapping_octrees.blend",
    "white_noise_256spp.blend",
    "principled_bsdf_thin_glass.blend",
    "osl_camera_.*.blend",
    "principled_bsdf_dispersion.blend",
    "gsplat_.*.blend",
];
pub const BLOCKLIST_METAL: &[&str] = &[
    "principled.*thinfilm.*.blend",
    "metallic.*thinfilm.*.blend",
    "transparent.blend",
    "transparent_shadow.blend",
    "transparent_shadow_hair.blend",
    "transparent_shadow_hair_blur.blend",
    "transparent_shadow_hair_colored.blend",
    "shadow_all_max_bounces.blend",
    "underwater_caustics.blend",
    "shadow_link_transparency.blend",
    "principled_bsdf_transmission.blend",
    "light_path_is_shadow_ray.blend",
    "light_path_is_transmission_ray.blend",
    "light_path_ray_depth.blend",
    "light_path_ray_length.blend",
    "transparent_spatial_splits.blend",
    "light_link_surface_in_volume.blend",
    "openvdb.*.blend",
    "principled_bsdf_interior",
    "autosmooth_custom_normals.blend",
];
pub const BLOCKLIST_AMD: &[&str] = &[
    "principled.*thinfilm.*.blend",
    "metallic.*thinfilm.*.blend",
    "transparent.blend",
    "transparent_shadow.blend",
    "transparent_shadow_hair.blend",
    "transparent_shadow_hair_blur.blend",
    "transparent_shadow_hair_colored.blend",
    "shadow_all_max_bounces.blend",
    "underwater_caustics.blend",
    "shadow_link_transparency.blend",
    "principled_bsdf_transmission.blend",
    "light_path_is_shadow_ray.blend",
    "light_path_is_transmission_ray.blend",
    "light_path_ray_depth.blend",
    "light_path_ray_length.blend",
    "transparent_spatial_splits.blend",
    "light_link_surface_in_volume.blend",
    "openvdb.*.blend",
    "principled_bsdf_interior",
    "autosmooth_custom_normals.blend",
    "volume_tricubic_interpolation.blend",
    "holdout.blend",
    "principled_bsdf_anisotropic_transmission.blend",
    "principled_bsdf_coated_transmission.blend",
];
pub const BLOCKLIST_OPENGL_INTEL_LINUX: &[&str] = &[
    "hair_reflection.blend",
    "hair_transmission.blend",
    "principled_bsdf_emission.blend",
    "principled_bsdf_sheen.blend",
    "instance_types.blend",
];
pub const BLOCKLIST_VULKAN: &[&str] = &[
    "transparent_shadow_limit_0.blend",
    "transparent_shadow_limit_1.blend",
    "transparent_shadow_limit_1024.blend",
    "transparent_shadow_limit_401.blend",
    "shadow_link_simple_point_cloud.blend",
    "normal_types.blend",
    "normal_types_motion.blend",
    "normal.blend",
];
pub const BLOCKLIST_VULKA11: &[&str] = &[
    "multi_step_motion_blur.blend",
];
pub const BLOCKLIST_VULKAN_USD: &[&str] = &[
    "bvh_steps_curve_segments_0.blend",
    "bvh_steps_curve_segments_3.blend",
    "bvh_steps_line_segments_0.blend",
    "bvh_steps_line_segments_3.blend",
    "mblur_deform_autosmooth.blend",
    "mblur_deform_simple.blend",
];
pub const BLOCKLIST_VULKAN_INTEL_LINUX: &[&str] = &[
    ".*.blend",
];
pub const BLOCKLIST_VULKAN_NVIDIA: &[&str] = &[
    "principled_bsdf_emission.blend",
    "principled_bsdf_sheen.blend",
    "texture_coordinate_camera.blend",
    "texture_coordinate_object.blend",
    "texture_coordinate_generated.blend",
    "texture_coordinate_normal.blend",
    "freestyle_stroke_material.blendhair_instancer_uv.blend",
];
pub const BLOCKLIST_VULKAN_AMD: &[&str] = &[
    "hair_instancer_uv.blend",
];

#[derive(Clone, Debug)]
pub struct StormReport { pub title: String, pub gpu_backend: Option<String>,
    pub reference_dir: String, pub reference_override_dir: Option<String>,
    pub compare_engine: Option<(String, Option<String>)>,
    pub pixelated: bool, pub fail_threshold: f64, pub fail_percent: f64,
    pub blocklist: Vec<String> }
impl StormReport {
    pub fn get_render_arguments(&self, filepath: &Path,
                                base_output_filepath: &Path) -> Vec<String> {
        get_arguments(filepath, base_output_filepath,
                      self.gpu_backend.as_deref(), Path::new("storm_render_tests.py"))
    }
}
/// Inside Blender: enable hydra_storm, set every scene to HYDRA_STORM
/// with the export method from BLENDER_HYDRA_EXPORT_METHOD.
pub fn setup_sequence(export_method: &str) -> Vec<String> {
    vec!["addon_utils.enable(\"hydra_storm\")".into(),
         "scene.render.engine = 'HYDRA_STORM'".into(),
         format!("scene.hydra.export_method = {export_method:?}")]
}
pub fn get_arguments(filepath: &Path, output_filepath: &Path,
                     gpu_backend: Option<&str>, script: &Path) -> Vec<String> {
    let mut arguments: Vec<String> = [
        "--background", "--factory-startup", "--enable-autoexec",
        "--debug-memory", "--console-crash-handler", "--debug-exit-on-error",
    ].iter().map(|s| s.to_string()).collect();
    if let Some(backend) = gpu_backend {
        arguments.extend(["--gpu-backend".into(), backend.into(),
                          "--debug-gpu-backend-no-fallback".into()]);
    }
    arguments.push(filepath.to_string_lossy().into_owned());
    arguments.push("-P".into());
    arguments.push(script.to_string_lossy().into_owned());
    arguments.push("-o".into());
    arguments.push(output_filepath.to_string_lossy().into_owned());
    arguments.extend(["-F".into(), "PNG".into(), "-f".into(), "1".into()]);
    arguments
}
pub fn argparse_spec() -> Vec<(&'static str, bool)> {
    vec![("--blender", true), ("--testdir", true), ("--outdir", true),
         ("--oiiotool", true), ("--export_method", true),
         ("--batch", false), ("--gpu-backend", false)]
}
/// Blocklist assembly by backend / export method / GPU vendor.
/// Vendor blocklists are skipped when BLENDER_TEST_IGNORE_VENDOR_BLOCKLIST
/// is set.
pub fn assemble_blocklist(gpu_backend: Option<&str>, export_method: &str,
                          gpu_vendor: &str, platform: &str,
                          ignore_vendor_blocklist: bool) -> Vec<String> {
    let mut blocklist: Vec<String> =
        BLOCKLIST.iter().map(|s| s.to_string()).collect();
    let mut extend = |list: &[&str], blocklist: &mut Vec<String>| {
        blocklist.extend(list.iter().map(|s| s.to_string()));
    };
    match gpu_backend {
        Some("metal") => extend(BLOCKLIST_METAL, &mut blocklist),
        Some("vulkan") => {
            extend(BLOCKLIST_VULKAN, &mut blocklist);
            if export_method == "HYDRA" {
                extend(BLOCKLIST_VULKA11, &mut blocklist);
            } else {
                extend(BLOCKLIST_VULKAN_USD, &mut blocklist);
            }
            if !ignore_vendor_blocklist {
                match gpu_vendor {
                    "NVIDIA" => extend(BLOCKLIST_VULKAN_NVIDIA, &mut blocklist),
                    "AMD" => extend(BLOCKLIST_VULKAN_AMD, &mut blocklist),
                    "INTEL" if platform == "linux" =>
                        extend(BLOCKLIST_VULKAN_INTEL_LINUX, &mut blocklist),
                    _ => {}
                }
            }
        }
        _ => {
            if !ignore_vendor_blocklist {
                if gpu_vendor == "AMD" {
                    extend(BLOCKLIST_AMD, &mut blocklist);
                } else if gpu_vendor == "INTEL" && platform == "linux" {
                    extend(BLOCKLIST_OPENGL_INTEL_LINUX, &mut blocklist);
                }
            }
        }
    }
    if export_method == "HYDRA" {
        extend(BLOCKLIST_HYDRA, &mut blocklist);
    } else {
        extend(BLOCKLIST_USD, &mut blocklist);
    }
    blocklist
}
pub fn configure(gpu_backend: Option<&str>, export_method: &str,
                 test_dir_name: &str, blocklist: Vec<String>) -> StormReport {
    let mut report = StormReport {
        title: String::new(), gpu_backend: gpu_backend.map(|s| s.into()),
        reference_dir: "storm_renders".into(), reference_override_dir: None,
        compare_engine: None, pixelated: true, fail_threshold: 0.0,
        fail_percent: 0.0, blocklist };
    if export_method == "HYDRA" {
        report.title = "Storm Hydra".into();
        report.reference_override_dir = Some("storm_hydra_renders".into());
        report.compare_engine = Some(if gpu_backend == Some("vulkan") {
            ("storm_hydra".into(), Some("opengl".into()))
        } else { ("cycles".into(), Some("CPU".into())) });
    } else {
        report.title = "Storm USD".into();
        report.compare_engine = Some(match gpu_backend {
            Some("metal") => ("storm_hydra".into(), Some("metal".into())),
            Some("vulkan") => ("storm_hydra".into(), Some("vulkan".into())),
            Some("opengl") => ("storm_hydra".into(), Some("opengl".into())),
            _ => ("cycles".into(), Some("CPU".into())),
        });
    }
    // Account for image filtering differences from OS/drivers.
    match test_dir_name {
        "image_mapping" => { report.fail_threshold = 0.028;
                             report.fail_percent = 1.3; }
        "image_colorspace" => { report.fail_threshold = 0.032;
                                report.fail_percent = 1.5; }
        "mesh" => { report.fail_threshold = 0.036;
                    report.fail_percent = 1.3; }
        "sss" | "hair" => { report.fail_threshold = 0.036;
                            report.fail_percent = 2.3; }
        _ => {}
    }
    report
}
/// Environment set before running (OpenUSD barycentrics workaround).
pub fn run_environment(export_method: &str) -> Vec<(&'static str, String)> {
    vec![("BLENDER_HYDRA_EXPORT_METHOD", export_method.to_string()),
         ("HGIVULKAN_ENABLE_BUILTIN_BARYCENTRICS", "0".into()),
         ("HGIGL_ENABLE_BUILTIN_BARYCENTRICS", "0".into())]
}
pub fn exit_code(ok: bool) -> i32 { if ok { 0 } else { 1 } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn blocklists_present() {
        assert_eq!(BLOCKLIST.len(), 3);
        assert_eq!(BLOCKLIST_HYDRA.len(), 11);
        assert_eq!(BLOCKLIST_METAL.len(), 20);
        assert!(BLOCKLIST_AMD.len() > BLOCKLIST_METAL.len());
    }
    #[test] fn blocklist_assembly_by_backend_and_vendor() {
        let vulkan_nvidia = assemble_blocklist(Some("vulkan"), "HYDRA",
            "NVIDIA", "linux", false);
        assert!(vulkan_nvidia.len() > BLOCKLIST.len() + BLOCKLIST_VULKAN.len());
        let ignored = assemble_blocklist(Some("vulkan"), "HYDRA",
            "NVIDIA", "linux", true);
        assert!(ignored.len() < vulkan_nvidia.len());
        let metal = assemble_blocklist(Some("metal"), "USD",
            "APPLE", "darwin", false);
        assert!(metal.iter().any(|e| BLOCKLIST_METAL.contains(&e.as_str())));
        let amd_gl = assemble_blocklist(Some("opengl"), "HYDRA",
            "AMD", "linux", false);
        assert!(amd_gl.len() > metal.len() - BLOCKLIST_USD.len());
    }
    #[test] fn configure_titles_and_thresholds() {
        let hydra = configure(Some("vulkan"), "HYDRA", "mesh", vec![]);
        assert_eq!(hydra.title, "Storm Hydra");
        assert_eq!(hydra.reference_override_dir.as_deref(),
                   Some("storm_hydra_renders"));
        assert_eq!(hydra.fail_threshold, 0.036);
        let usd = configure(Some("metal"), "USD", "hair", vec![]);
        assert_eq!(usd.title, "Storm USD");
        assert_eq!(usd.fail_percent, 2.3);
        assert!(usd.pixelated);
    }
    #[test] fn arguments_and_environment() {
        let args = get_arguments(Path::new("a.blend"), Path::new("/out/tmp"),
            Some("vulkan"), Path::new("storm_render_tests.py"));
        assert!(args.contains(&"--gpu-backend".to_string()));
        assert_eq!(run_environment("HYDRA")[0].1, "HYDRA");
        assert_eq!(setup_sequence("USD").len(), 3);
    }
}
