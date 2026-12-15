//! Rust counterpart of upstream `usd_capi_export.cc`: the export entry
//! points — stage setup, hierarchy iteration, USDZ packaging, image
//! cache and point-instancer prototype handling.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_capi_export.cc";
pub const ORIGINAL_LINES: u32 = 934;
pub const STATUS: &str = "written-partial: pxr stage authoring, depsgraph evaluation, job scheduling and USDZ archiving are modeled as records/callbacks over stand-in types";

use std::collections::HashMap;
use std::path::Path;

pub const PXR_VERSION: i32 = 2408;
pub const BLENDER_VERSION: &str = "4.5";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum SubdivExportMode {
    Ignore = 0,
    Tessellate = 1,
    Match = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum TextureDownscaleSize {
    Custom = -1,
    Keep = 0,
    Size256 = 256,
    Size512 = 512,
    Size1024 = 1024,
    Size2048 = 2048,
    Size4096 = 4096,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum SceneUnits {
    Custom = -1,
    Meters = 0,
    Kilometers = 1,
    Centimeters = 2,
    Millimeters = 3,
    Inches = 4,
    Feet = 5,
    Yards = 6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Axis {
    XPositive = 0,
    YPositive = 1,
    ZPositive = 2,
    XNegative = 3,
    YNegative = 4,
    ZNegative = 5,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExportParams {
    pub root_prim_path: String,
    pub export_animation: bool,
    pub incremental_frames: i32,
    pub subdiv_mode: SubdivExportMode,
    pub export_world_material: bool,
    pub export_instancing: bool,
    pub export_shapekeys: bool,
    pub export_armatures: bool,
    pub convert_orientation: bool,
    pub forward_axis: Axis,
    pub up_axis: Axis,
    pub usdz_downscale_size: TextureDownscaleSize,
    pub usdz_custom_downscale_size: i32,
    pub scene_units: SceneUnits,
    pub custom_meters_per_unit: f64,
    pub collection: String,
    pub accessibility_label: String,
    pub accessibility_description: String,
    pub background_job: bool,
}

impl Default for ExportParams {
    fn default() -> Self {
        Self {
            root_prim_path: String::new(),
            export_animation: false,
            incremental_frames: 0,
            subdiv_mode: SubdivExportMode::Match,
            export_world_material: true,
            export_instancing: false,
            export_shapekeys: true,
            export_armatures: true,
            convert_orientation: false,
            forward_axis: Axis::ZNegative,
            up_axis: Axis::YPositive,
            usdz_downscale_size: TextureDownscaleSize::Keep,
            usdz_custom_downscale_size: 128,
            scene_units: SceneUnits::Meters,
            custom_meters_per_unit: 1.0,
            collection: String::new(),
            accessibility_label: String::new(),
            accessibility_description: String::new(),
            background_job: false,
        }
    }
}

pub fn get_meters_per_unit(params: &ExportParams) -> f64 {
    match params.scene_units {
        SceneUnits::Centimeters => 0.01,
        SceneUnits::Millimeters => 0.001,
        SceneUnits::Kilometers => 1000.0,
        SceneUnits::Inches => 0.0254,
        SceneUnits::Feet => 0.3048,
        SceneUnits::Yards => 0.9144,
        SceneUnits::Custom => params.custom_meters_per_unit,
        SceneUnits::Meters => 1.0,
    }
}

/// Syntactic validity of a USD prim path.
pub fn is_valid_path(path: &str) -> bool {
    if path.is_empty() {
        return false;
    }
    if path == "/" {
        return true;
    }
    path.starts_with('/')
        && path.split('/').skip(1).all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    pub messages: Vec<(String, String)>, // (level, message)
}

impl Report {
    pub fn error(&mut self, message: String) {
        self.messages.push(("error".into(), message));
    }
    pub fn info(&mut self, message: String) {
        self.messages.push(("info".into(), message));
    }
}

pub fn prim_path_valid(path: &str, reports: &mut Report) -> bool {
    if path.is_empty() {
        return true;
    }
    if !is_valid_path(path) {
        reports.error(format!("Invalid USD path: {path}"));
        return false;
    }
    if !path.starts_with('/') {
        reports.error(format!("USD path must be absolute: {path}"));
        return false;
    }
    true
}

pub fn export_params_valid(params: &ExportParams, reports: &mut Report) -> bool {
    prim_path_valid(&params.root_prim_path, reports)
}

/// Rotation converting Blender's Y-forward / Z-up frame to the requested
/// forward/up axes, as XYZ Euler degrees.
pub fn axis_conversion_euler_degrees(forward: Axis, up: Axis) -> [f64; 3] {
    fn axis_vector(axis: Axis) -> [f64; 3] {
        match axis {
            Axis::XPositive => [1.0, 0.0, 0.0],
            Axis::YPositive => [0.0, 1.0, 0.0],
            Axis::ZPositive => [0.0, 0.0, 1.0],
            Axis::XNegative => [-1.0, 0.0, 0.0],
            Axis::YNegative => [0.0, -1.0, 0.0],
            Axis::ZNegative => [0.0, 0.0, -1.0],
        }
    }
    let fwd = axis_vector(forward);
    let up_v = axis_vector(up);
    let right = [
        fwd[1] * up_v[2] - fwd[2] * up_v[1],
        fwd[2] * up_v[0] - fwd[0] * up_v[2],
        fwd[0] * up_v[1] - fwd[1] * up_v[0],
    ];
    let m = [
        [right[0], fwd[0], up_v[0]],
        [right[1], fwd[1], up_v[1]],
        [right[2], fwd[2], up_v[2]],
    ];
    let y = (-m[2][0]).clamp(-1.0, 1.0).asin();
    let (x, z) = if y.cos().abs() > 1e-6 {
        (m[2][1].atan2(m[2][2]), m[1][0].atan2(m[0][0]))
    } else {
        (m[1][2].atan2(m[1][1]), 0.0)
    };
    [x.to_degrees(), y.to_degrees(), z.to_degrees()]
}

/// Stand-in stage: authored prims and metadata.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stage {
    pub file_path: String,
    pub meters_per_unit: f64,
    pub up_axis: String,
    pub time_codes_per_second: f64,
    pub frames_per_second: f64,
    pub start_time_code: f64,
    pub end_time_code: f64,
    pub documentation: String,
    pub prims: Vec<StagePrim>,
    pub default_prim: Option<String>,
    pub save_count: i32,
    pub incremental_saves: i32,
    pub accessibility: Option<(Option<String>, Option<String>)>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StagePrim {
    pub path: String,
    pub type_name: String,
    pub specifier: String,
    pub scale: Option<f64>,
    pub rotate_xyz_degrees: Option<[f64; 3]>,
    pub colorspace: Option<String>,
    pub custom_data: HashMap<String, String>,
    pub documentation: String,
    pub is_point_instancer: bool,
    pub extent: Option<[[f32; 3]; 2]>,
    pub references: Vec<(String, String)>, // (asset path, prim path)
}

impl Stage {
    pub fn define_prim(&mut self, path: &str, type_name: &str) -> usize {
        if let Some(index) = self.prims.iter().position(|p| p.path == path) {
            return index;
        }
        self.prims.push(StagePrim {
            path: path.to_string(),
            type_name: type_name.to_string(),
            specifier: "def".into(),
            ..Default::default()
        });
        self.prims.len() - 1
    }
    pub fn prim(&self, path: &str) -> Option<&StagePrim> {
        self.prims.iter().find(|p| p.path == path)
    }
    pub fn prim_mut(&mut self, path: &str) -> Option<&mut StagePrim> {
        self.prims.iter_mut().find(|p| p.path == path)
    }
}

pub fn ensure_root_prim(stage: &mut Stage, params: &ExportParams, scene_linear_colorspace: &str) {
    if params.root_prim_path.is_empty() {
        return;
    }
    let root = stage.define_prim(&params.root_prim_path, "Xform");
    if params.scene_units != SceneUnits::Meters {
        stage.prims[root].scale = Some(1.0 / get_meters_per_unit(params));
    }
    if params.convert_orientation {
        stage.prims[root].rotate_xyz_degrees =
            Some(axis_conversion_euler_degrees(params.forward_axis, params.up_axis));
    }
    stage.prims[root].colorspace = Some(scene_linear_colorspace.to_string());
    let parts: Vec<&str> = params.root_prim_path.trim_start_matches('/').split('/').collect();
    let mut prefix = String::new();
    for part in parts {
        prefix.push('/');
        prefix.push_str(part);
        let index = stage.define_prim(&prefix, "Xform");
        stage.prims[index]
            .custom_data
            .insert("Blender:generated".into(), "true".into());
    }
}

pub fn write_root_accessibility_information(stage: &mut Stage, params: &ExportParams) {
    if params.accessibility_label.is_empty() && params.accessibility_description.is_empty() {
        return;
    }
    let label = (!params.accessibility_label.is_empty()).then(|| params.accessibility_label.clone());
    let description =
        (!params.accessibility_description.is_empty()).then(|| params.accessibility_description.clone());
    stage.accessibility = Some((label, description));
}

/// Collect point-instancer prototypes; returns (prototype, wrapper
/// parent) path pairs.
pub fn collect_point_instancer_prototypes_and_set_extent(
    stage: &mut Stage,
    instancer_path: &str,
    extent: [[f32; 3]; 2],
    warnings: &mut Vec<String>,
) -> Vec<(String, String)> {
    let mut collected = Vec::new();
    if stage.prim(instancer_path).is_none() {
        return collected;
    }
    if let Some(prim) = stage.prim_mut(instancer_path) {
        prim.extent = Some(extent);
    }
    let wrapper_path = instancer_path
        .rsplit_once('/')
        .map(|(parent, _)| if parent.is_empty() { "/".to_string() } else { parent.to_string() })
        .unwrap_or_default();
    let reference = stage.prim(&wrapper_path).and_then(|wrapper| {
        wrapper
            .references
            .iter()
            .find(|(asset, prim)| asset.is_empty() && !prim.is_empty())
            .map(|(_, prim)| prim.clone())
    });
    let Some(proto_path) = reference else {
        warnings.push(format!("Couldn't find prototype prim for instancer: {instancer_path}"));
        return collected;
    };
    if stage.prim(&proto_path).is_none() {
        warnings.push(format!("Couldn't find prototype prim: {proto_path}"));
        return collected;
    }
    collected.push((proto_path.clone(), wrapper_path));
    if let Some(proto) = stage.prim_mut(&proto_path) {
        proto.documentation =
            "Prototype prim, overridden so it is not imaged but remains referenceable."
                .to_string();
    }
    let nested: Vec<String> = stage
        .prims
        .iter()
        .filter(|p| p.is_point_instancer && p.path != instancer_path)
        .filter(|p| {
            p.path.starts_with(&format!("{proto_path}/"))
                || p.path.starts_with(&format!("{instancer_path}/"))
        })
        .map(|p| p.path.clone())
        .collect();
    for child in nested {
        let child_extent = stage.prim(&child).and_then(|p| p.extent).unwrap_or(extent);
        collected.extend(collect_point_instancer_prototypes_and_set_extent(
            stage,
            &child,
            child_extent,
            warnings,
        ));
    }
    collected
}

/// Downscale texture records for USDZ packaging.
pub fn process_usdz_textures(
    params: &ExportParams,
    textures: &mut [(String, i32, i32)], // (name, width, height)
) {
    if params.usdz_downscale_size == TextureDownscaleSize::Keep {
        return;
    }
    let max_size = if params.usdz_downscale_size == TextureDownscaleSize::Custom {
        params.usdz_custom_downscale_size
    } else {
        params.usdz_downscale_size as i32
    };
    for (_, width, height) in textures.iter_mut() {
        let longest = (*width).max(*height);
        if longest > max_size && longest > 0 {
            let scale = max_size as f64 / longest as f64;
            *width = ((*width as f64) * scale) as i32;
            *height = ((*height as f64) * scale) as i32;
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    pub name: String,
    pub unit_scale_length: f64,
    pub fps: f64,
    pub frame_start: i32,
    pub frame_end: i32,
    pub frame_current: i32,
    pub has_world: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExportJobData {
    pub scene: Scene,
    pub filepath: String,
    pub usdz_filepath: String,
    pub params: ExportParams,
    pub export_ok: bool,
    pub start_time: f64,
    pub progress: f64,
    pub interface_locked: bool,
    pub depsgraph_freed: bool,
    pub depsgraph_updates: i32,
    pub subdiv_disabled: bool,
    pub traversed_prims: Vec<String>,
    pub hook_converters_registered: bool,
    pub export_hooks_called: bool,
    pub skel_processed: bool,
    pub dome_light_created: bool,
    pub instancing_processed: bool,
    pub writers_released: bool,
    pub frames_written: Vec<i32>,
    pub reports: Report,
    pub warnings: Vec<String>,
}

impl ExportJobData {
    pub fn new(scene: Scene, filepath: String, params: ExportParams) -> Self {
        Self {
            scene,
            filepath,
            usdz_filepath: String::new(),
            params,
            export_ok: false,
            start_time: 0.0,
            progress: 0.0,
            interface_locked: false,
            depsgraph_freed: false,
            depsgraph_updates: 0,
            subdiv_disabled: false,
            traversed_prims: Vec::new(),
            hook_converters_registered: false,
            export_hooks_called: false,
            skel_processed: false,
            dome_light_created: false,
            instancing_processed: false,
            writers_released: false,
            frames_written: Vec::new(),
            reports: Report::default(),
            warnings: Vec::new(),
        }
    }
    pub fn targets_usdz(&self) -> bool {
        !self.usdz_filepath.is_empty()
    }
    pub fn export_filepath(&self) -> &str {
        if self.targets_usdz() {
            &self.usdz_filepath
        } else {
            &self.filepath
        }
    }
    pub fn report_job_duration(&self, now: f64) -> String {
        format!(
            "USD export of '{}' took {:.2} sec.",
            self.export_filepath(),
            now - self.start_time
        )
    }
}

/// Iterate the hierarchy into the stage (stand-in writer pass).
fn iterate_hierarchy(job: &mut ExportJobData, stage: &mut Stage, frame: i32) {
    job.frames_written.push(frame);
    for prim_path in job.traversed_prims.clone() {
        stage.define_prim(&prim_path, "Xform");
    }
}

pub fn export_to_stage(
    job: &mut ExportJobData,
    stage: Option<Stage>,
    mut break_check: impl FnMut() -> bool,
) -> Option<Stage> {
    let mut stage = stage?;
    if matches!(job.params.subdiv_mode, SubdivExportMode::Match | SubdivExportMode::Ignore) {
        job.subdiv_disabled = true;
        job.depsgraph_updates += 1;
    }
    job.progress = 0.10;
    stage.meters_per_unit = job.scene.unit_scale_length;
    stage.documentation = format!("Blender v{BLENDER_VERSION}");
    if job.params.export_animation {
        stage.time_codes_per_second = job.scene.fps;
        stage.frames_per_second = job.scene.fps;
        stage.start_time_code = job.scene.frame_start as f64;
        stage.end_time_code = job.scene.frame_end as f64;
    }
    let original_frame = job.scene.frame_current;
    job.hook_converters_registered = true;
    stage.up_axis = if job.params.convert_orientation {
        match job.params.up_axis {
            Axis::XPositive | Axis::XNegative => "X".into(),
            _ => "Y".into(),
        }
    } else {
        "Z".into()
    };
    stage.meters_per_unit = get_meters_per_unit(&job.params);
    ensure_root_prim(&mut stage, &job.params, "lin_rec709");
    job.progress = 0.11;

    if job.params.export_animation {
        let frame_count = (job.scene.frame_end - job.scene.frame_start + 1).max(1);
        let mut frame = job.scene.frame_start;
        while frame <= job.scene.frame_end {
            job.scene.frame_current = frame;
            job.depsgraph_updates += 1;
            iterate_hierarchy(job, &mut stage, frame);
            if job.params.incremental_frames != 0 && frame % job.params.incremental_frames == 0 {
                stage.incremental_saves += 1;
            }
            job.progress += 0.75 / frame_count as f64;
            if break_check() {
                break;
            }
            frame += 1;
        }
    } else {
        iterate_hierarchy(job, &mut stage, job.scene.frame_current);
    }
    job.progress = 0.86;
    job.writers_released = true;
    if job.params.export_shapekeys || job.params.export_armatures {
        job.skel_processed = true;
    }
    if job.params.export_world_material && job.scene.has_world {
        job.dome_light_created = true;
    }
    if stage.default_prim.is_none() {
        stage.default_prim = job.traversed_prims.first().cloned();
    }
    write_root_accessibility_information(&mut stage, &job.params);
    if job.params.export_instancing {
        job.instancing_processed = true;
    }
    job.export_hooks_called = true;
    job.progress = 0.88;
    if job.scene.frame_current != original_frame {
        job.scene.frame_current = original_frame;
        job.depsgraph_updates += 1;
    }
    job.progress = 0.9;
    Some(stage)
}

pub fn export_startjob(job: &mut ExportJobData, stage: Option<Stage>, now: f64) -> Option<Stage> {
    job.export_ok = false;
    job.start_time = now;
    job.interface_locked = true;
    job.progress = 0.01;
    job.progress = 0.1;
    job.depsgraph_updates += 1;
    let mut stage = match export_to_stage(job, stage, || false) {
        Some(stage) => stage,
        None => {
            job.reports.error(
                "USD export failed: could not create stage. Is the USD plugin installed?"
                    .to_string(),
            );
            return None;
        }
    };
    let instancers: Vec<String> = stage
        .prims
        .iter()
        .filter(|p| p.is_point_instancer)
        .map(|p| p.path.clone())
        .collect();
    let mut prototypes = Vec::new();
    for instancer in instancers {
        let extent = stage.prim(&instancer).and_then(|p| p.extent).unwrap_or([[0.0; 3]; 2]);
        prototypes.extend(collect_point_instancer_prototypes_and_set_extent(
            &mut stage,
            &instancer,
            extent,
            &mut job.warnings,
        ));
    }
    for (proto_path, _) in prototypes {
        if let Some(proto) = stage.prim_mut(&proto_path) {
            proto.specifier = "over".into();
        }
    }
    stage.save_count += 1;
    job.export_ok = true;
    job.progress = 1.0;
    Some(stage)
}

/// Convert the unarchived stage to USDZ (stand-in file operations).
pub fn perform_usdz_conversion(
    job: &mut ExportJobData,
    textures: &mut [(String, i32, i32)],
    existing_destination: bool,
    delete_succeeds: bool,
    move_succeeds: bool,
) -> bool {
    process_usdz_textures(&job.params, textures);
    if existing_destination && !delete_succeeds {
        job.reports
            .error(format!("USD export: couldn't delete existing file {}", job.usdz_filepath));
        return false;
    }
    if !move_succeeds {
        job.reports
            .error(format!("USD export: couldn't move USDZ file to {}", job.usdz_filepath));
        return false;
    }
    true
}

pub fn export_endjob(
    job: &mut ExportJobData,
    textures: &mut [(String, i32, i32)],
    existing_destination: bool,
    delete_succeeds: bool,
    move_succeeds: bool,
    unarchived_exists: bool,
    now: f64,
) -> String {
    job.depsgraph_freed = true;
    if job.targets_usdz()
        && !perform_usdz_conversion(job, textures, existing_destination, delete_succeeds, move_succeeds)
    {
        job.export_ok = false;
    }
    let _deleted_unarchived = !job.export_ok && unarchived_exists;
    job.interface_locked = false;
    job.report_job_duration(now)
}

/// Temp path for the unarchived stage of a USDZ export.
pub fn create_temp_path_for_usdz_export(filepath: &str, session_temp: &str) -> Option<String> {
    let path = Path::new(filepath);
    if path.extension().is_some_and(|ext| ext == "usdz") {
        let stem = path.file_stem()?.to_str()?;
        Some(format!("{session_temp}/USDZ/{stem}.usdc"))
    } else {
        None
    }
}

/// Image cache file path under the session temp directory.
pub fn get_image_cache_file(session_temp: &str, file_name: &str) -> String {
    format!("{session_temp}/usd/image_cache/{file_name}")
}

/// Cache a solid color as a 1x1 EXR; returns the cache file name.
pub fn cache_image_color(color: [f32; 4], existing: &mut Vec<String>) -> String {
    let channel = |value: f32| (value * 255.0) as i32;
    let file_name = format!(
        "color_{:02X}{:02X}{:02X}.exr",
        channel(color[0]),
        channel(color[1]),
        channel(color[2])
    );
    if !existing.contains(&file_name) {
        existing.push(file_name.clone());
    }
    file_name
}

pub fn usd_export(
    params: ExportParams,
    filepath: &str,
    scene: Scene,
    collection_exists: bool,
    stage: Option<Stage>,
    now: f64,
) -> (bool, Option<ExportJobData>) {
    let mut reports = Report::default();
    if !export_params_valid(&params, &mut reports) {
        return (false, None);
    }
    if !params.collection.is_empty() && !collection_exists {
        reports.error(format!("USD export: collection '{}' not found", params.collection));
        let mut job = ExportJobData::new(scene, filepath.to_string(), params);
        job.reports = reports;
        job.start_time = now;
        return (false, Some(job));
    }
    let usdz_filepath = if filepath.ends_with(".usdz") {
        filepath.to_string()
    } else {
        String::new()
    };
    let unarchived =
        create_temp_path_for_usdz_export(filepath, "/tmp/session").unwrap_or_else(|| filepath.to_string());
    let mut job = ExportJobData::new(scene, unarchived, params);
    job.usdz_filepath = usdz_filepath;
    job.reports = reports;
    job.start_time = now;
    if job.params.background_job {
        return (true, Some(job));
    }
    let stage = export_startjob(&mut job, stage, now);
    let mut textures: Vec<(String, i32, i32)> = Vec::new();
    export_endjob(&mut job, &mut textures, false, true, true, stage.is_some(), now);
    (job.export_ok, Some(job))
}

pub fn usd_get_version() -> i32 {
    PXR_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meters_per_unit_table() {
        let mut params = ExportParams::default();
        assert_eq!(get_meters_per_unit(&params), 1.0);
        params.scene_units = SceneUnits::Centimeters;
        assert_eq!(get_meters_per_unit(&params), 0.01);
        params.scene_units = SceneUnits::Feet;
        assert_eq!(get_meters_per_unit(&params), 0.3048);
        params.scene_units = SceneUnits::Custom;
        params.custom_meters_per_unit = 2.5;
        assert_eq!(get_meters_per_unit(&params), 2.5);
    }

    #[test]
    fn root_prim_path_validation() {
        let mut reports = Report::default();
        assert!(prim_path_valid("", &mut reports));
        assert!(prim_path_valid("/Root/Child", &mut reports));
        assert!(!prim_path_valid("Root", &mut reports));
        assert!(!prim_path_valid("/Root//Child", &mut reports));
        assert!(!prim_path_valid("/9bad", &mut reports));
    }

    #[test]
    fn ensure_root_prim_scales_and_marks_generated() {
        let mut stage = Stage::default();
        let params = ExportParams {
            root_prim_path: "/World/Root".into(),
            scene_units: SceneUnits::Centimeters,
            ..Default::default()
        };
        ensure_root_prim(&mut stage, &params, "lin_rec709");
        let root = stage.prim("/World/Root").unwrap();
        assert_eq!(root.scale, Some(100.0));
        assert_eq!(root.colorspace.as_deref(), Some("lin_rec709"));
        assert_eq!(stage.prim("/World").unwrap().custom_data["Blender:generated"], "true");
    }

    #[test]
    fn animated_export_writes_frames_and_restores() {
        let params = ExportParams {
            export_animation: true,
            incremental_frames: 2,
            ..Default::default()
        };
        let scene = Scene {
            fps: 24.0,
            frame_start: 1,
            frame_end: 4,
            frame_current: 3,
            unit_scale_length: 1.0,
            ..Default::default()
        };
        let mut job = ExportJobData::new(scene, "/tmp/out.usdc".into(), params);
        job.traversed_prims = vec!["/Cube".into()];
        let stage = export_startjob(&mut job, Some(Stage::default()), 0.0).unwrap();
        assert!(job.export_ok);
        assert_eq!(job.frames_written, vec![1, 2, 3, 4]);
        assert_eq!(job.scene.frame_current, 3);
        assert_eq!(stage.time_codes_per_second, 24.0);
        assert_eq!(stage.incremental_saves, 2);
        assert_eq!(stage.default_prim.as_deref(), Some("/Cube"));
        assert_eq!(job.progress, 1.0);
    }

    #[test]
    fn texture_downscale_and_color_cache() {
        let params = ExportParams {
            usdz_downscale_size: TextureDownscaleSize::Size512,
            ..Default::default()
        };
        let mut textures = vec![("a.png".to_string(), 1024, 512), ("b.png".to_string(), 100, 50)];
        process_usdz_textures(&params, &mut textures);
        assert_eq!(textures[0], ("a.png".to_string(), 512, 256));
        assert_eq!(textures[1], ("b.png".to_string(), 100, 50));

        let mut cache = Vec::new();
        assert_eq!(cache_image_color([1.0, 0.5, 0.0, 1.0], &mut cache), "color_FF7F00.exr");
        assert_eq!(cache_image_color([1.0, 0.5, 0.0, 1.0], &mut cache), "color_FF7F00.exr");
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn temp_usdz_path() {
        assert_eq!(
            create_temp_path_for_usdz_export("/home/user/model.usdz", "/tmp/session").as_deref(),
            Some("/tmp/session/USDZ/model.usdc")
        );
        assert_eq!(create_temp_path_for_usdz_export("/home/user/model.usdc", "/tmp/session"), None);
    }
}
