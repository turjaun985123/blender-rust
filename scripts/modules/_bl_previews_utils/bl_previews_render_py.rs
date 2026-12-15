//! Generate/clear ID previews by rendering. Render-context lifecycle,
//! bbox math, per-type loops, save policy, and CLI are ported over
//! stand-in scene data; bpy rendering itself is the named omission.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_previews_utils/bl_previews_render.py";
pub const ORIGINAL_LINES: u32 = 538;
pub const STATUS: &str = "written-partial: bpy scene/render/preview data (stand-in model)";
pub const OBJECT_TYPES_RENDER: &[&str] = &["MESH", "CURVE", "SURFACE", "META", "FONT"];
#[derive(Clone, Debug, PartialEq)]
pub struct IdInfo {
    pub name: String,
    pub library: Option<String>,
    pub has_preview: bool,
    pub obj_type: String,
    pub hide_render: bool,
}
pub fn ids_nolib(bids: &[IdInfo]) -> Vec<&IdInfo> {
    bids.iter().filter(|b| b.library.is_none()).collect()
}
pub fn ids_nolib_with_preview(bids: &[IdInfo]) -> Vec<&IdInfo> {
    bids.iter().filter(|b| b.library.is_none() && b.has_preview).collect()
}
/// RNA property tree stand-in for backup/restore.
#[derive(Clone, Debug, PartialEq)]
pub enum RnaValue {
    Leaf(String),
    Pointer(Vec<(String, RnaValue, bool)>), // (identifier, value, readonly)
}
pub fn rna_backup_gen(
    data: &[(String, RnaValue, bool)],
    include_props: Option<&[Vec<String>]>,
    exclude_props: Option<&[Vec<String>]>,
    root: &[String],
) -> Vec<(Vec<String>, String)> {
    let mut out = Vec::new();
    for (pid, val, readonly) in data {
        if pid == "rna_type" || pid == "original" { continue; }
        let mut path = root.to_vec();
        path.push(pid.clone());
        if let Some(include) = include_props {
            if !include.contains(&path) { continue; }
        }
        if let Some(exclude) = exclude_props {
            if exclude.contains(&path) { continue; }
        }
        match val {
            RnaValue::Pointer(children) => {
                out.extend(rna_backup_gen(children, include_props, exclude_props, &path));
            }
            RnaValue::Leaf(v) => {
                if *readonly { continue; }
                out.push((path, v.clone()));
            }
        }
    }
    out
}
pub fn rna_backup_restore(
    data: &mut [(String, RnaValue, bool)],
    backup: &[(Vec<String>, String)],
) {
    for (path, val) in backup {
        fn set(data: &mut [(String, RnaValue, bool)], path: &[String], val: &str) {
            if path.len() == 1 {
                for (pid, v, _) in data.iter_mut() {
                    if *pid == path[0] { *v = RnaValue::Leaf(val.to_string()); }
                }
                return;
            }
            for (pid, v, _) in data.iter_mut() {
                if *pid == path[0] {
                    if let RnaValue::Pointer(children) = v {
                        set(children, &path[1..], val);
                    }
                }
            }
        }
        set(data, path, val);
    }
}
pub const TEMP_SCENE: &str = "TEMP_preview_render_scene";
pub const TEMP_WORLD: &str = "TEMP_preview_render_world";
pub const TEMP_CAMERA: &str = "TEMP_preview_render_camera";
pub const TEMP_LIGHT: &str = "TEMP_preview_render_light";
pub const TEMP_IMAGE: &str = "TEMP_render_image";
pub const TEMP_FILEPATH: &str = "TEMP_preview_render.png";
pub const CAMERA_ROTATION_EULER: [f64; 3] =
    [1.1635528802871704, 0.0, 0.7853981852531433]; // (66.67, 0, 45) deg
pub const LIGHT_ROTATION_EULER: [f64; 3] =
    [0.7853981852531433, 0.0, 1.7453292608261108]; // (45, 0, 100) deg
pub const LIGHT_SPOT_SIZE: f64 = 1.0471975803375244; // 60 deg
pub const SCENE_BACKUP_EXCLUDE: &[&[&str]] = &[
    &["world"], &["camera"], &["tool_settings"], &["preview"], &["asset_data"],
    &["collection", "asset_data"],
    &["render", "bake", "image_settings", "linear_colorspace_settings"],
];
#[derive(Clone, Debug, PartialEq)]
pub struct RenderSettings {
    pub engine: Option<String>,
    pub film_transparent: bool,
    pub media_type: &'static str,
    pub file_format: &'static str,
    pub color_depth: &'static str,
    pub color_mode: &'static str,
    pub compression: u32,
    pub resolution_x: u32,
    pub resolution_y: u32,
    pub resolution_percentage: u32,
    pub filepath: String,
    pub use_overwrite: bool,
    pub use_stamp: bool,
    pub threads_mode: &'static str,
}
impl RenderSettings {
    pub fn preview(tempdir: &str, size: u32) -> Self {
        Self {
            engine: None, film_transparent: false,
            media_type: "IMAGE", file_format: "PNG", color_depth: "8",
            color_mode: "RGBA", compression: 25,
            resolution_x: size, resolution_y: size, resolution_percentage: 100,
            filepath: format!("{tempdir}/{TEMP_FILEPATH}"),
            use_overwrite: true, use_stamp: false, threads_mode: "AUTO",
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RenderContext {
    pub scene: String,
    pub world: Option<String>,
    pub camera: String,
    pub light: Option<String>,
    pub camera_data: String,
    pub light_data: Option<String>,
    pub image: String,
    /// None = temp data to delete; Some = backup to restore.
    pub backup_scene: Option<Vec<(Vec<String>, String)>>,
    pub backup_world: Option<Vec<(Vec<String>, String)>>,
    pub backup_camera: Option<Vec<(Vec<String>, String)>>,
    pub backup_light: Option<Vec<(Vec<String>, String)>>,
    pub backup_camera_data: Option<Vec<(Vec<String>, String)>>,
    pub backup_light_data: Option<Vec<(Vec<String>, String)>>,
    pub settings: RenderSettings,
}
/// render_context_create: '__SCENE' reuses the current scene (backing it
/// up, adding a temp camera only if none); otherwise a fresh Cycles
/// temp scene/world/camera/spot-light is described.
pub fn render_context_create(
    engine: &str, current_scene: &str, current_world: Option<&str>,
    current_camera: Option<&str>, scene_backup: Vec<(Vec<String>, String)>,
    tempdir: &str, preview_size: u32, objects_ignored: &mut Vec<(String, String)>,
) -> RenderContext {
    let mut settings = RenderSettings::preview(tempdir, preview_size);
    if engine == "__SCENE" {
        let (camera, backup_camera, backup_camera_data) = match current_camera {
            Some(cam) => (cam.to_string(), Some(Vec::new()), Some(Vec::new())),
            None => (TEMP_CAMERA.to_string(), None, None),
        };
        RenderContext {
            scene: current_scene.to_string(),
            world: current_world.map(str::to_string),
            camera, light: None,
            camera_data: TEMP_CAMERA.to_string(), light_data: None,
            image: TEMP_IMAGE.to_string(),
            backup_scene: Some(scene_backup),
            backup_world: Some(Vec::new()),
            backup_camera, backup_light: Some(Vec::new()),
            backup_camera_data, backup_light_data: Some(Vec::new()),
            settings,
        }
    } else {
        objects_ignored.push((TEMP_CAMERA.to_string(), TEMP_LIGHT.to_string()));
        settings.engine = Some("CYCLES".to_string());
        settings.film_transparent = true;
        RenderContext {
            scene: TEMP_SCENE.to_string(),
            world: Some(TEMP_WORLD.to_string()),
            camera: TEMP_CAMERA.to_string(),
            light: Some(TEMP_LIGHT.to_string()),
            camera_data: TEMP_CAMERA.to_string(),
            light_data: Some(TEMP_LIGHT.to_string()),
            image: TEMP_IMAGE.to_string(),
            backup_scene: None, backup_world: None, backup_camera: None,
            backup_light: None, backup_camera_data: None, backup_light_data: None,
            settings,
        }
    }
}
/// render_context_delete plan: ordered cleanup actions; any failure
/// flips success to false (caller then refuses to save).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CleanupAction {
    RestoreScene, RemoveScene, RestoreWorld, RemoveWorld,
    RestoreCamera, RemoveCamera, RestoreLight, RemoveLight, RemoveImage,
}
pub fn render_context_delete_plan(ctx: &RenderContext) -> Vec<CleanupAction> {
    let mut out = Vec::new();
    out.push(if ctx.backup_scene.is_none() {
        CleanupAction::RemoveScene
    } else { CleanupAction::RestoreScene });
    if ctx.world.is_some() {
        out.push(if ctx.backup_world.is_none() {
            CleanupAction::RemoveWorld
        } else { CleanupAction::RestoreWorld });
    }
    out.push(if ctx.backup_camera.is_none() {
        CleanupAction::RemoveCamera
    } else { CleanupAction::RestoreCamera });
    if ctx.light.is_some() {
        out.push(if ctx.backup_light.is_none() {
            CleanupAction::RemoveLight
        } else { CleanupAction::RestoreLight });
    }
    out.push(CleanupAction::RemoveImage);
    out
}
pub type Vec3 = [f64; 3];
pub fn mat_vec(m: &[[f64; 4]; 4], v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2] + m[0][3],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2] + m[1][3],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2] + m[2][3],
    ]
}
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectInfo {
    pub name: String,
    pub library: Option<String>,
    pub obj_type: String,
    pub instance_type: String,
    pub instance_collection: Option<Vec<ObjectInfo>>,
    pub instance_offset: Vec3,
    pub bound_box: Vec<Vec3>,
    pub scale: Vec3,
    pub matrix_world: [[f64; 4]; 4],
}
pub fn identity_matrix() -> [[f64; 4]; 4] {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
     [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
pub fn translation_matrix(t: Vec3) -> [[f64; 4]; 4] {
    let mut m = identity_matrix();
    m[0][3] = t[0]; m[1][3] = t[1]; m[2][3] = t[2];
    m
}
pub fn mat_mul(a: &[[f64; 4]; 4], b: &[[f64; 4]; 4]) -> [[f64; 4]; 4] {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}
/// Affine inverse (rotation/scale + translation), enough for camera matrices.
pub fn mat_inverted(m: &[[f64; 4]; 4]) -> [[f64; 4]; 4] {
    let (a, b, c) = (m[0][0], m[0][1], m[0][2]);
    let (d, e, f) = (m[1][0], m[1][1], m[1][2]);
    let (g, h, i) = (m[2][0], m[2][1], m[2][2]);
    let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    if det == 0.0 { return identity_matrix(); }
    let inv = [
        [(e * i - f * h) / det, (c * h - b * i) / det, (b * f - c * e) / det],
        [(f * g - d * i) / det, (a * i - c * g) / det, (c * d - a * f) / det],
        [(d * h - e * g) / det, (b * g - a * h) / det, (a * e - b * d) / det],
    ];
    let t = [m[0][3], m[1][3], m[2][3]];
    let mut out = identity_matrix();
    for r in 0..3 {
        for col in 0..3 { out[r][col] = inv[r][col]; }
        out[r][3] = -(inv[r][0] * t[0] + inv[r][1] * t[1] + inv[r][2] * t[2]);
    }
    out
}
/// object_bbox_merge into bbox (min, max) in camera-local space.
pub fn object_bbox_merge(
    bbox: &mut (Vec3, Vec3), ob: &ObjectInfo,
    camera_matrix_world: &[[f64; 4]; 4],
    offset_matrix: Option<&[[f64; 4]; 4]>,
) {
    let ob_bbox: Vec<Vec3> =
        if ob.obj_type == "EMPTY" && ob.instance_type == "COLLECTION" {
            match &ob.instance_collection {
                Some(objects) if !objects.is_empty() => {
                    let offset = mat_inverted(&translation_matrix(ob.instance_offset));
                    let cos = objects_bbox_calc(camera_matrix_world, objects, Some(&offset));
                    vec![[cos[0], cos[1], cos[2]], [cos[21], cos[22], cos[23]]]
                }
                _ => ob.bound_box.clone(),
            }
        } else if !ob.bound_box.is_empty() {
            ob.bound_box.clone()
        } else {
            vec![[-ob.scale[0], -ob.scale[1], -ob.scale[2]], ob.scale]
        };
    let cam_inv = mat_inverted(camera_matrix_world);
    for v in ob_bbox {
        let v = match offset_matrix {
            Some(m) => mat_vec(m, v),
            None => v,
        };
        let v = mat_vec(&mat_mul(&cam_inv, &ob.matrix_world), v);
        for axis in 0..3 {
            if bbox.0[axis] > v[axis] { bbox.0[axis] = v[axis]; }
            if bbox.1[axis] < v[axis] { bbox.1[axis] = v[axis]; }
        }
    }
}
/// objects_bbox_calc: 8 bbox corners (24 floats) back in world space.
pub fn objects_bbox_calc(
    camera_matrix_world: &[[f64; 4]; 4], objects: &[ObjectInfo],
    offset_matrix: Option<&[[f64; 4]; 4]>,
) -> [f64; 24] {
    let mut bbox: (Vec3, Vec3) = ([1e24; 3], [-1e24; 3]);
    for ob in objects {
        object_bbox_merge(&mut bbox, ob, camera_matrix_world, offset_matrix);
    }
    bbox.0 = mat_vec(camera_matrix_world, bbox.0);
    bbox.1 = mat_vec(camera_matrix_world, bbox.1);
    let (lo, hi) = bbox;
    [
        lo[0], lo[1], lo[2], lo[0], lo[1], hi[2],
        lo[0], hi[1], lo[2], lo[0], hi[1], hi[2],
        hi[0], lo[1], lo[2], hi[0], lo[1], hi[2],
        hi[0], hi[1], lo[2], hi[0], hi[1], hi[2],
    ]
}
/// preview_render_do camera clipping from bbox corners around fitted loc.
pub fn clip_range(cos: &[f64; 24], loc: Vec3) -> (f64, f64) {
    let mut min_dist = 1e24f64;
    let mut max_dist = -1e24f64;
    for chunk in cos.chunks_exact(3) {
        let d = ((chunk[0] - loc[0]).powi(2) + (chunk[1] - loc[1]).powi(2)
            + (chunk[2] - loc[2]).powi(2)).sqrt();
        if d < min_dist { min_dist = d; }
        if d > max_dist { max_dist = d; }
    }
    (min_dist / 2.0, max_dist * 2.0)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PreviewAction {
    ClearShadingPreviews,
    EnsurePreviews,
    RenderObject(String),
    RenderCollection(String),
    RenderScene(String),
    ClearPreview(String, String), // (container, name)
    Save,
    NotSave,
}
/// do_previews plan over stand-in ID lists; `cleanup_ok` per context
/// decides do_save. Object/collection renders share one CYCLES context;
/// scenes get their own __SCENE context each.
pub fn do_previews_plan(
    do_objects: bool, do_collections: bool, do_scenes: bool, do_data_intern: bool,
    objects: &[IdInfo], collections: &[IdInfo], scenes: &[IdInfo],
    cleanup_ok: bool,
) -> Vec<PreviewAction> {
    let mut out = Vec::new();
    let mut do_save = true;
    if do_data_intern {
        out.push(PreviewAction::ClearShadingPreviews);
        out.push(PreviewAction::EnsurePreviews);
    }
    if do_objects {
        for root in ids_nolib(objects) {
            if !OBJECT_TYPES_RENDER.contains(&root.obj_type.as_str()) { continue; }
            out.push(PreviewAction::RenderObject(root.name.clone()));
        }
        if !cleanup_ok { do_save = false; }
    }
    if do_collections {
        for grp in ids_nolib(collections) {
            out.push(PreviewAction::RenderCollection(grp.name.clone()));
        }
        if !cleanup_ok { do_save = false; }
    }
    if do_scenes {
        for scene in ids_nolib(scenes) {
            out.push(PreviewAction::RenderScene(scene.name.clone()));
            if !cleanup_ok { do_save = false; }
        }
    }
    out.push(if do_save { PreviewAction::Save } else { PreviewAction::NotSave });
    out
}
pub fn do_clear_previews_plan(
    do_objects: bool, do_collections: bool, do_scenes: bool, do_data_intern: bool,
    objects: &[IdInfo], collections: &[IdInfo], scenes: &[IdInfo],
) -> Vec<PreviewAction> {
    let mut out = Vec::new();
    if do_data_intern {
        out.push(PreviewAction::ClearShadingPreviews);
    }
    if do_objects {
        for ob in ids_nolib_with_preview(objects) {
            out.push(PreviewAction::ClearPreview("objects".into(), ob.name.clone()));
        }
    }
    if do_collections {
        for grp in ids_nolib_with_preview(collections) {
            out.push(PreviewAction::ClearPreview("collections".into(), grp.name.clone()));
        }
    }
    if do_scenes {
        for scene in ids_nolib_with_preview(scenes) {
            out.push(PreviewAction::ClearPreview("scenes".into(), scene.name.clone()));
        }
    }
    out.push(PreviewAction::Save);
    out
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MainArgs {
    pub clear: bool,
    pub no_backups: bool,
    pub do_scenes: bool,
    pub do_collections: bool,
    pub do_objects: bool,
    pub do_data_intern: bool,
}
pub const CLI_TABLE: &[(&str, &str)] = &[
    ("--clear", "Clear previews instead of generating them."),
    ("--no_backups", "Do not generate a backup .blend1 file when saving processed ones."),
    ("--no_scenes", "Do not generate/clear previews for scene IDs."),
    ("--no_collections", "Do not generate/clear previews for collection IDs."),
    ("--no_objects", "Do not generate/clear previews for object IDs."),
    ("--no_data_intern", "Do not generate/clear previews for mat/tex/image/etc. IDs (those handled by core Blender code)."),
];
pub fn parse_main_args(argv: &[String]) -> Result<MainArgs, String> {
    let argv: Vec<String> = match argv.iter().position(|a| a == "--") {
        Some(pos) => argv[pos + 1..].to_vec(),
        None => Vec::new(),
    };
    let mut args = MainArgs { clear: false, no_backups: false, do_scenes: true,
        do_collections: true, do_objects: true, do_data_intern: true };
    for a in &argv {
        match a.as_str() {
            "--clear" => args.clear = true,
            "--no_backups" => args.no_backups = true,
            "--no_scenes" => args.do_scenes = false,
            "--no_collections" => args.do_collections = false,
            "--no_objects" => args.do_objects = false,
            "--no_data_intern" => args.do_data_intern = false,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(args)
}
/// save_version handling in main().
pub fn save_version_during(no_backups: bool, orig_save_version: i64) -> i64 {
    if no_backups { 0 }
    else if orig_save_version < 1 { 1 }
    else { orig_save_version }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn bbox_and_plan() {
        let ob = ObjectInfo { name: "Cube".into(), library: None,
            obj_type: "MESH".into(), instance_type: "NONE".into(),
            instance_collection: None, instance_offset: [0.0; 3],
            bound_box: vec![[-1.0, -1.0, -1.0], [1.0, 1.0, 1.0]],
            scale: [1.0; 3], matrix_world: identity_matrix() };
        let cos = objects_bbox_calc(&identity_matrix(), &[ob], None);
        assert_eq!(&cos[0..3], &[-1.0, -1.0, -1.0]);
        assert_eq!(&cos[21..24], &[1.0, 1.0, 1.0]);
        let ids = vec![IdInfo { name: "Cube".into(), library: None,
            has_preview: true, obj_type: "MESH".into(), hide_render: false }];
        let plan = do_previews_plan(true, false, false, true, &ids, &[], &[], true);
        assert_eq!(plan.last(), Some(&PreviewAction::Save));
        let args = parse_main_args(&["--".into(), "--clear".into(), "--no_scenes".into()])
            .unwrap();
        assert!(args.clear && !args.do_scenes && args.do_objects);
    } }
