//! Render-engine bake operator (`OBJECT_OT_bake`) API layer.
//! Conversion over stand-ins: settings init from operator properties
//! (including upstream quirks), object/pass-filter validation, target
//! selection, pixel post-processing (tangent-normal bias, colour
//! conversion, accumulation), job/modal flow and the full property table
//! are reproduced. The render engine, depsgraph evaluation, image file
//! IO and margin dilation are caller callbacks.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_bake_api.cc";
pub const ORIGINAL_LINES: u32 = 2350;
pub const STATUS: &str =
    "written-partial: render-engine bake execution, depsgraph/evaluated meshes, cage ray casting, image file IO and margin dilation are stand-ins/callbacks";

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorStatus(pub u32);
impl OperatorStatus {
    pub const FINISHED: Self = Self(1);
    pub const CANCELLED: Self = Self(2);
    pub const RUNNING_MODAL: Self = Self(4);
    pub const PASS_THROUGH: Self = Self(8);
}
impl std::ops::BitOr for OperatorStatus {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportLevel { Info, Error }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report { pub level: ReportLevel, pub message: String }
#[derive(Clone, Debug, Default)]
pub struct ReportList(pub Vec<Report>);
impl ReportList {
    pub fn error(&mut self, m: impl Into<String>) {
        self.0.push(Report { level: ReportLevel::Error, message: m.into() });
    }
    pub fn info(&mut self, m: impl Into<String>) {
        self.0.push(Report { level: ReportLevel::Info, message: m.into() });
    }
}

/// Scene pass types (`SCE_PASS_*` subset used by bake).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassType {
    Combined, AmbientOcclusion, Shadow, Normal, Uv, Roughness, Emit,
    Environment, DiffuseDirect, DiffuseIndirect, DiffuseColor,
    GlossyDirect, GlossyIndirect, GlossyColor,
    TransmissionDirect, TransmissionIndirect, TransmissionColor,
    SubsurfaceDirect, SubsurfaceIndirect, SubsurfaceColor,
    Depth, Position, Vector, IndexObject, IndexMaterial, Other(i32),
}
impl PassType {
    pub fn identifier(self) -> &'static str {
        match self {
            Self::Combined => "COMBINED", Self::AmbientOcclusion => "AO",
            Self::Shadow => "SHADOW", Self::Normal => "NORMAL",
            Self::Uv => "UV", Self::Roughness => "ROUGHNESS",
            Self::Emit => "EMIT", Self::Environment => "ENVIRONMENT",
            Self::DiffuseDirect => "DIFFUSE_DIRECT",
            Self::DiffuseIndirect => "DIFFUSE_INDIRECT",
            Self::DiffuseColor => "DIFFUSE_COLOR",
            Self::GlossyDirect => "GLOSSY_DIRECT",
            Self::GlossyIndirect => "GLOSSY_INDIRECT",
            Self::GlossyColor => "GLOSSY_COLOR",
            Self::TransmissionDirect => "TRANSMISSION_DIRECT",
            Self::TransmissionIndirect => "TRANSMISSION_INDIRECT",
            Self::TransmissionColor => "TRANSMISSION_COLOR",
            Self::SubsurfaceDirect => "SUBSURFACE_DIRECT",
            Self::SubsurfaceIndirect => "SUBSURFACE_INDIRECT",
            Self::SubsurfaceColor => "SUBSURFACE_COLOR",
            Self::Depth => "DEPTH", Self::Position => "POSITION",
            Self::Vector => "VECTOR", Self::IndexObject => "INDEXOB",
            Self::IndexMaterial => "INDEXMA", Self::Other(_) => "",
        }
    }
}

/// `is_noncolor_pass`.
pub fn is_noncolor_pass(pass: PassType) -> bool {
    matches!(pass, PassType::Depth | PassType::Position | PassType::Normal
        | PassType::Vector | PassType::IndexObject | PassType::Uv
        | PassType::IndexMaterial)
}

/// Pass-filter flag bits (`R_BAKE_PASS_FILTER_*`).
pub mod pass_filter {
    pub const NONE: i32 = 0;
    pub const DIRECT: i32 = 1 << 0;
    pub const INDIRECT: i32 = 1 << 1;
    pub const COLOR: i32 = 1 << 2;
    pub const DIFFUSE: i32 = 1 << 3;
    pub const GLOSSY: i32 = 1 << 4;
    pub const TRANSMISSION: i32 = 1 << 5;
    pub const SUBSURFACE: i32 = 1 << 6;
    pub const EMIT: i32 = 1 << 7;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeTarget { ImageTextures, VertexColors }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeSaveMode { Internal, External }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeMarginType { Extend, AdjacentFaces }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormalSpace { Tangent, Object, World }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormalSwizzle { PosX, NegX, PosY, NegY, PosZ, NegZ }

/// Operator properties as read by `bake_init_api_data` / `bake_set_props`.
#[derive(Clone, Debug, PartialEq)]
pub struct BakeProps {
    pub pass_type: PassType,
    pub pass_filter: i32,
    pub filepath: String,
    pub width: i32,
    pub height: i32,
    pub margin: i32,
    pub margin_type: BakeMarginType,
    pub use_selected_to_active: bool,
    pub max_ray_distance: f32,
    pub cage_extrusion: f32,
    pub cage_object: String,
    pub normal_space: NormalSpace,
    pub normal_swizzle: [NormalSwizzle; 3],
    pub target: BakeTarget,
    pub save_mode: BakeSaveMode,
    pub use_clear: bool,
    pub use_cage: bool,
    pub use_split_materials: bool,
    pub use_automatic_name: bool,
    pub uv_layer: String,
    /// Which properties the caller explicitly set (RNA `is_set`).
    pub set: BTreeSet<&'static str>,
}
impl Default for BakeProps {
    fn default() -> Self {
        Self {
            pass_type: PassType::Combined, pass_filter: pass_filter::NONE,
            filepath: String::new(), width: 512, height: 512, margin: 16,
            margin_type: BakeMarginType::Extend, use_selected_to_active: false,
            max_ray_distance: 0.0, cage_extrusion: 0.0, cage_object: String::new(),
            normal_space: NormalSpace::Tangent,
            normal_swizzle: [NormalSwizzle::PosX, NormalSwizzle::PosY, NormalSwizzle::PosZ],
            target: BakeTarget::ImageTextures, save_mode: BakeSaveMode::Internal,
            use_clear: false, use_cage: false, use_split_materials: false,
            use_automatic_name: false, uv_layer: String::new(), set: BTreeSet::new(),
        }
    }
}

/// Scene bake defaults (`scene->r.bake`) used to fill unset properties.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneBakeDefaults {
    pub filepath: String,
    pub width: i32,
    pub margin: i32,
    pub margin_type: BakeMarginType,
    pub to_active: bool,
    pub max_ray_distance: f32,
    pub cage_extrusion: f32,
    pub cage_object_name: Option<String>,
    pub normal_space: NormalSpace,
    pub normal_swizzle: [NormalSwizzle; 3],
    pub target: BakeTarget,
    pub save_mode: BakeSaveMode,
    pub clear: bool,
    pub cage: bool,
    pub split_materials: bool,
    pub automatic_name: bool,
    pub pass_filter: i32,
}
impl Default for SceneBakeDefaults {
    fn default() -> Self {
        Self { filepath: String::new(), width: 512, margin: 16,
               margin_type: BakeMarginType::Extend, to_active: false,
               max_ray_distance: 0.0, cage_extrusion: 0.0, cage_object_name: None,
               normal_space: NormalSpace::Tangent,
               normal_swizzle: [NormalSwizzle::PosX, NormalSwizzle::PosY, NormalSwizzle::PosZ],
               target: BakeTarget::ImageTextures, save_mode: BakeSaveMode::Internal,
               clear: true, cage: false, split_materials: false,
               automatic_name: false, pass_filter: pass_filter::NONE }
    }
}

/// `bake_set_props`: fill unset operator properties from scene settings.
/// Note the upstream quirk preserved here: unset `height` is filled from
/// the scene bake *width*.
pub fn bake_set_props(props: &mut BakeProps, scene: &SceneBakeDefaults) {
    macro_rules! fill {
        ($name:literal, $field:ident, $value:expr) => {
            if !props.set.contains($name) { props.$field = $value; }
        };
    }
    fill!("filepath", filepath, scene.filepath.clone());
    fill!("width", width, scene.width);
    fill!("height", height, scene.width); // upstream uses bake->width
    fill!("margin", margin, scene.margin);
    fill!("margin_type", margin_type, scene.margin_type);
    fill!("use_selected_to_active", use_selected_to_active, scene.to_active);
    fill!("max_ray_distance", max_ray_distance, scene.max_ray_distance);
    fill!("cage_extrusion", cage_extrusion, scene.cage_extrusion);
    fill!("cage_object", cage_object,
          scene.cage_object_name.clone().unwrap_or_default());
    fill!("normal_space", normal_space, scene.normal_space);
    if !props.set.contains("normal_r") { props.normal_swizzle[0] = scene.normal_swizzle[0]; }
    if !props.set.contains("normal_g") { props.normal_swizzle[1] = scene.normal_swizzle[1]; }
    if !props.set.contains("normal_b") { props.normal_swizzle[2] = scene.normal_swizzle[2]; }
    fill!("target", target, scene.target);
    fill!("save_mode", save_mode, scene.save_mode);
    fill!("use_clear", use_clear, scene.clear);
    fill!("use_cage", use_cage, scene.cage);
    fill!("use_split_materials", use_split_materials, scene.split_materials);
    fill!("use_automatic_name", use_automatic_name, scene.automatic_name);
    fill!("pass_filter", pass_filter, scene.pass_filter);
}

/// Resolved bake job data (`BakeAPIRender` settings portion).
#[derive(Clone, Debug, PartialEq)]
pub struct BakeApiRender {
    pub active_object_id: Option<u64>,
    pub selected_object_ids: Vec<u64>,
    pub target: BakeTarget,
    pub pass_type: PassType,
    pub pass_filter: i32,
    pub margin: i32,
    pub margin_type: BakeMarginType,
    pub is_clear: bool,
    pub is_selected_to_active: bool,
    pub is_cage: bool,
    pub cage_extrusion: f32,
    pub max_ray_distance: f32,
    pub normal_space: NormalSpace,
    pub normal_swizzle: [NormalSwizzle; 3],
    pub uv_layer: String,
    pub custom_cage: String,
    pub save_mode: BakeSaveMode,
    pub filepath: String,
    pub is_automatic_name: bool,
    pub is_split_materials: bool,
    pub width: i32,
    pub height: i32,
    pub identifier: String,
    pub progress: Option<f32>,
    pub do_update: bool,
    pub stop: bool,
    pub global_break: bool,
}

/// `bake_init_api_data` decision logic: split-materials only for external
/// image-texture bakes; automatic-name identifier from pass type; external
/// saving is forced internal (upstream hack); tangent-normal and UV passes
/// force Extend margin.
pub fn bake_init_api_data(
    props: &BakeProps, active_object_id: Option<u64>, selected: Vec<u64>,
) -> BakeApiRender {
    let is_split_materials = props.target == BakeTarget::ImageTextures
        && props.save_mode == BakeSaveMode::External
        && props.use_split_materials;
    let identifier = if props.save_mode == BakeSaveMode::External
        && props.use_automatic_name {
        props.pass_type.identifier().to_string()
    } else {
        String::new()
    };
    // Forced internal regardless of requested external saving.
    let save_mode = BakeSaveMode::Internal;
    let margin_type = if (props.pass_type == PassType::Normal
        && props.normal_space == NormalSpace::Tangent)
        || props.pass_type == PassType::Uv {
        BakeMarginType::Extend
    } else {
        props.margin_type
    };
    BakeApiRender {
        active_object_id, selected_object_ids: selected,
        target: props.target, pass_type: props.pass_type,
        pass_filter: props.pass_filter, margin: props.margin, margin_type,
        is_clear: props.use_clear,
        is_selected_to_active: props.use_selected_to_active,
        is_cage: props.use_cage, cage_extrusion: props.cage_extrusion,
        max_ray_distance: props.max_ray_distance,
        normal_space: props.normal_space, normal_swizzle: props.normal_swizzle,
        uv_layer: props.uv_layer.clone(), custom_cage: props.cage_object.clone(),
        save_mode, filepath: props.filepath.clone(),
        is_automatic_name: props.use_automatic_name, is_split_materials,
        width: props.width, height: props.height, identifier,
        progress: None, do_update: false, stop: false, global_break: false,
    }
}

/// `bake_progress_update`.
pub fn bake_progress_update(job: &mut BakeApiRender, progress: f32) {
    if let Some(current) = job.progress {
        if current != progress {
            job.progress = Some(progress);
            job.do_update = true;
        }
    }
}

/// `bake_has_been_canceled` / `bake_break`.
pub fn bake_has_been_canceled(job: Option<&BakeApiRender>, global_break: bool) -> bool {
    global_break || job.map(|j| j.stop || j.global_break).unwrap_or(false)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventType { Escape, Other }

/// `bake_modal`: no running job → finished+pass-through; ESC sets the
/// global break flag and stays modal; anything else passes through.
pub fn bake_modal(job_running: bool, event: EventType, global_break: &mut bool)
    -> OperatorStatus {
    if !job_running {
        return OperatorStatus::FINISHED | OperatorStatus::PASS_THROUGH;
    }
    match event {
        EventType::Escape => {
            *global_break = true;
            OperatorStatus::RUNNING_MODAL
        }
        EventType::Other => OperatorStatus::PASS_THROUGH,
    }
}

/// `bake_update_image`: point an image editor area at the baked image.
pub fn bake_update_image(area_is_image_editor: bool, area_image: &mut Option<u64>,
                         image_id: u64) {
    if area_is_image_editor {
        *area_image = Some(image_id);
    }
}

/// `bias_tangent_normal_pixels`: snap near-0.5 R/G values just above 0.5 so
/// byte quantization lands on 128, avoiding dents on flat surfaces.
pub fn bias_tangent_normal_pixels(rect: &mut [f32], channels: usize,
                                  width: usize, height: usize, stride: usize) {
    assert!(channels >= 3);
    for y in 0..height {
        for x in 0..width {
            let base = (y * stride + x) * channels;
            for channel in 0..2 {
                if let Some(v) = rect.get_mut(base + channel) {
                    if (*v - 0.5).abs() < 1.0 / 255.0 {
                        *v = 0.5 + 1e-5;
                    }
                }
            }
        }
    }
}

/// Object stand-in for validation.
#[derive(Clone, Debug, PartialEq)]
pub struct BakeObject {
    pub id: u64,
    pub name: String,
    pub in_view_layer: bool,
    pub enabled_render: bool,
    /// "MESH", "FONT", "CURVE", "SURFACE", "MBALL", ...
    pub object_type: &'static str,
    pub faces_num: usize,
    pub has_active_color_attribute: bool,
    pub active_color_attribute: String,
    pub has_active_uv: bool,
    /// Per material slot: (material name, active selected image id,
    /// image initialized, image connected to output).
    pub slots: Vec<MaterialSlot>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct MaterialSlot {
    pub material_name: Option<String>,
    pub image_id: Option<u64>,
    pub image_name: String,
    pub image_initialized: bool,
    pub node_selected: bool,
    pub connected_to_output: bool,
}

/// `bake_object_check`: validates one object and returns tagged image ids
/// (upstream `ID_TAG_DOIT`). Info reports for missing slot images and
/// circular dependencies do not fail the check.
pub fn bake_object_check(
    object: &BakeObject, target: BakeTarget, reports: &mut ReportList,
) -> Option<BTreeSet<u64>> {
    if !object.in_view_layer {
        reports.error(format!("Object \"{}\" is not in view layer", object.name));
        return None;
    }
    if !object.enabled_render {
        reports.error(format!("Object \"{}\" is not enabled for rendering", object.name));
        return None;
    }
    if object.object_type != "MESH" {
        reports.error(format!("Object \"{}\" is not a mesh", object.name));
        return None;
    }
    if object.faces_num == 0 {
        reports.error(format!("No faces found in the object \"{}\"", object.name));
        return None;
    }
    let mut tagged = BTreeSet::new();
    match target {
        BakeTarget::VertexColors => {
            if !object.has_active_color_attribute {
                reports.error(format!(
                    "Mesh does not have an active color attribute \"{}\"", object.name));
                return None;
            }
        }
        BakeTarget::ImageTextures => {
            if !object.has_active_uv {
                reports.error(format!(
                    "No active UV layer found in the object \"{}\"", object.name));
                return None;
            }
            for (i, slot) in object.slots.iter().enumerate() {
                // Unselected image nodes are skipped.
                let image = if slot.node_selected { slot.image_id } else { None };
                match image {
                    Some(id) => {
                        if slot.connected_to_output {
                            reports.info(format!(
                                "Circular dependency for image \"{}\" from object \"{}\"",
                                slot.image_name, object.name));
                        }
                        if !slot.image_initialized {
                            reports.error(format!(
                                "Uninitialized image \"{}\" from object \"{}\"",
                                slot.image_name, object.name));
                            return None;
                        }
                        tagged.insert(id);
                    }
                    None => {
                        if let Some(mat) = &slot.material_name {
                            reports.info(format!(
                                "No active and selected image texture node found in \
                                 material \"{mat}\" ({i}) for object \"{}\"", object.name));
                        } else {
                            reports.info(format!(
                                "No active image found in material slot ({i}) for \
                                 object \"{}\"", object.name));
                        }
                    }
                }
            }
        }
    }
    Some(tagged)
}

/// `bake_pass_filter_check`.
pub fn bake_pass_filter_check(pass: PassType, filter: i32, reports: &mut ReportList)
    -> bool {
    use pass_filter as f;
    match pass {
        PassType::Combined => {
            if filter & f::EMIT != 0 { return true; }
            let light = filter & (f::DIFFUSE | f::GLOSSY
                | f::TRANSMISSION | f::SUBSURFACE) != 0;
            if filter & (f::DIRECT | f::INDIRECT) != 0 && light {
                return true;
            }
            reports.error("Combined bake pass requires Emission, or a light pass \
                           with Direct or Indirect contributions enabled");
            false
        }
        PassType::DiffuseColor | PassType::GlossyColor
        | PassType::TransmissionColor | PassType::SubsurfaceColor => {
            if filter & (f::COLOR | f::DIRECT | f::INDIRECT) != 0 {
                true
            } else {
                reports.error("Bake pass requires Direct, Indirect, or Color \
                               contributions to be enabled");
                false
            }
        }
        _ => true,
    }
}

/// `bake_objects_check`: selected-to-active needs the active object valid
/// plus at least one convertible selected source; otherwise every selected
/// object must validate. Returns union of tagged images.
pub fn bake_objects_check(
    active: Option<&BakeObject>, selected: &[BakeObject],
    selected_to_active: bool, target: BakeTarget, reports: &mut ReportList,
) -> Option<BTreeSet<u64>> {
    if selected_to_active {
        let active = active?;
        let tagged = bake_object_check(active, target, reports)?;
        let mut sources = 0usize;
        for object in selected {
            if object.id == active.id { continue; }
            if !matches!(object.object_type,
                         "MESH" | "FONT" | "CURVE" | "SURFACE" | "MBALL") {
                reports.error(format!(
                    "Object \"{}\" is not a mesh or cannot be converted to a mesh \
                     (Curve, Text, Surface or Metaball)", object.name));
                return None;
            }
            sources += 1;
        }
        if sources == 0 {
            reports.error("No valid selected objects");
            return None;
        }
        Some(tagged)
    } else {
        if selected.is_empty() {
            reports.error("No valid selected objects");
            return None;
        }
        let mut tagged = BTreeSet::new();
        for object in selected {
            tagged.extend(bake_object_check(object, target, reports)?);
        }
        Some(tagged)
    }
}

/// `bake_targets_clear`: which tagged images to clear, and tangent flag.
pub fn bake_targets_clear(tagged: &BTreeSet<u64>, job: &BakeApiRender)
    -> (Vec<u64>, bool) {
    let is_tangent = job.pass_type == PassType::Normal
        && job.normal_space == NormalSpace::Tangent;
    (tagged.iter().copied().collect(), is_tangent)
}

/// One bake pixel from the renderer (`BakePixel` subset).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BakePixel {
    pub uv: [f32; 2],
    pub object_id: u32,
    pub primitive_id: u32,
    pub seed: u32,
}

/// Bake target resolution: internal images, external file, or colour attr.
#[derive(Clone, Debug, PartialEq)]
pub enum BakeTargets {
    Internal { image_ids: Vec<u64> },
    External { filepath: String, width: i32, height: i32 },
    VertexColors { attribute: String },
}

/// `bake_targets_init_image_textures` + init dispatch: image-texture target
/// needs at least one active image; vertex-colour target needs an active
/// colour attribute on a mesh.
pub fn bake_targets_init(
    job: &BakeApiRender, object: &BakeObject, tagged: &BTreeSet<u64>,
    reports: &mut ReportList,
) -> Option<BakeTargets> {
    match job.target {
        BakeTarget::VertexColors => {
            if object.object_type != "MESH" {
                reports.error("Color attribute baking is only supported for mesh objects");
                return None;
            }
            if !object.has_active_color_attribute {
                reports.error("No active color attribute to bake to");
                return None;
            }
            Some(BakeTargets::VertexColors {
                attribute: object.active_color_attribute.clone(),
            })
        }
        BakeTarget::ImageTextures => {
            let image_ids: Vec<u64> = object.slots.iter()
                .filter(|s| s.node_selected)
                .filter_map(|s| s.image_id)
                .filter(|id| tagged.contains(id))
                .collect();
            if image_ids.is_empty() {
                reports.error(
                    "No active image found, add a material or bake to an external file");
                return None;
            }
            match job.save_mode {
                BakeSaveMode::Internal => Some(BakeTargets::Internal { image_ids }),
                BakeSaveMode::External => Some(BakeTargets::External {
                    filepath: external_bake_filepath(job, object),
                    width: job.width, height: job.height,
                }),
            }
        }
    }
}

/// External filename: automatic name appends pass identifier; split
/// materials appends material/object name (upstream naming scheme subset).
pub fn external_bake_filepath(job: &BakeApiRender, object: &BakeObject) -> String {
    let base = if job.filepath.is_empty() { "bake".to_string() }
               else { job.filepath.clone() };
    let (stem, ext) = match base.rsplit_once('.') {
        Some((s, e)) if !e.contains('/') => (s.to_string(), format!(".{e}")),
        _ => (base, ".png".to_string()),
    };
    let mut name = stem;
    if job.is_split_materials {
        name.push('_');
        name.push_str(&object.name);
    }
    if job.is_automatic_name && !job.identifier.is_empty() {
        name.push('_');
        name.push_str(&job.identifier);
    }
    format!("{name}{ext}")
}

/// `find_original_loop`: first loop of the face containing `loop_index`,
/// given face start offsets; `None` when out of range.
pub fn find_original_loop(face_starts: &[usize], loop_index: usize) -> Option<usize> {
    if face_starts.is_empty() { return None; }
    let mut found = None;
    for &start in face_starts {
        if start <= loop_index { found = Some(start); } else { break; }
    }
    found
}

/// `bake_result_add_to_rgba`: accumulate 1/2/3/4-channel results into RGBA
/// (missing channels: G/B copy R for 1ch, alpha 1 unless 4ch present).
pub fn bake_result_add_to_rgba(rgba: &mut [f32; 4], result: &[f32]) {
    match result.len() {
        0 => {}
        1 => { rgba[0] += result[0]; rgba[1] += result[0];
               rgba[2] += result[0]; rgba[3] += 1.0; }
        2 => { rgba[0] += result[0]; rgba[1] += result[1]; rgba[3] += 1.0; }
        3 => { rgba[0] += result[0]; rgba[1] += result[1];
               rgba[2] += result[2]; rgba[3] += 1.0; }
        _ => { for i in 0..4 { rgba[i] += result[i]; } }
    }
}

/// `convert_float_color_to_byte_color`: clamp to [0,1], scale, round.
pub fn convert_float_color_to_byte_color(colors: &[[f32; 4]]) -> Vec<[u8; 4]> {
    colors.iter().map(|c| {
        let mut out = [0u8; 4];
        for i in 0..4 {
            out[i] = (c[i].clamp(0.0, 1.0) * 255.0).round() as u8;
        }
        out
    }).collect()
}

/// Write baked float buffer into an internal image buffer honouring the
/// bake mask (`write_internal_bake_pixels` core): masked-out pixels keep
/// their old value unless clearing, tangent normals are biased first.
pub fn write_internal_bake_pixels(
    image: &mut [f32], buffer: &[f32], mask: &[bool], channels: usize,
    width: usize, height: usize, is_clear: bool, is_tangent_normal: bool,
) -> bool {
    let pixels = width * height;
    if image.len() < pixels * channels || buffer.len() < pixels * channels
        || mask.len() < pixels {
        return false;
    }
    let mut src: Vec<f32> = buffer[..pixels * channels].to_vec();
    if is_tangent_normal && channels >= 3 {
        bias_tangent_normal_pixels(&mut src, channels, width, height, width);
    }
    for p in 0..pixels {
        if mask[p] || is_clear {
            let base = p * channels;
            image[base..base + channels].copy_from_slice(&src[base..base + channels]);
        }
    }
    true
}

/// Job lifecycle events (`bake_job_complete`/`bake_job_canceled` callbacks).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeJobEvent { Pre, Complete, Cancel }

/// Shared exec/startjob core: validate pass filter + objects, optionally
/// clear, then bake active (selected-to-active) or each selected object,
/// stopping on cancel. `bake_one` is the engine callback; returns whether
/// any bake succeeded. Clear only applies to a single selected object in
/// the non-selected-to-active path (upstream rule).
pub fn bake_run<F>(
    job: &mut BakeApiRender, active: Option<&BakeObject>,
    selected: &[BakeObject], reports: &mut ReportList,
    mut clear_targets: impl FnMut(&[u64], bool),
    mut bake_one: F,
) -> bool where F: FnMut(&BakeApiRender, &BakeObject) -> bool {
    if !bake_pass_filter_check(job.pass_type, job.pass_filter, reports) {
        return false;
    }
    let Some(tagged) = bake_objects_check(
        active, selected, job.is_selected_to_active, job.target, reports)
    else { return false };
    if job.is_clear {
        let (ids, is_tangent) = bake_targets_clear(&tagged, job);
        clear_targets(&ids, is_tangent);
    }
    let mut any = false;
    if job.is_selected_to_active {
        if let Some(active) = active {
            any = bake_one(job, active);
        }
    } else {
        job.is_clear = job.is_clear && selected.len() == 1;
        for object in selected {
            if bake_one(job, object) { any = true; }
            if bake_has_been_canceled(Some(job), job.global_break) { break; }
        }
    }
    any
}

/// `bake_exec` (synchronous) wrapper.
pub fn bake_exec<F>(
    props: &BakeProps, scene: &SceneBakeDefaults,
    active: Option<&BakeObject>, selected: &[BakeObject],
    reports: &mut ReportList, bake_one: F,
) -> OperatorStatus where F: FnMut(&BakeApiRender, &BakeObject) -> bool {
    let mut props = props.clone();
    bake_set_props(&mut props, scene);
    let mut job = bake_init_api_data(
        &props, active.map(|o| o.id), selected.iter().map(|o| o.id).collect());
    if bake_run(&mut job, active, selected, reports, |_, _| {}, bake_one) {
        OperatorStatus::FINISHED
    } else {
        OperatorStatus::CANCELLED
    }
}

/// `bake_invoke`: refuses when a bake job already runs; otherwise builds
/// the job (pre-callback fires) and returns RUNNING_MODAL with timer info.
#[derive(Clone, Debug, PartialEq)]
pub struct StartedBakeJob {
    pub job: BakeApiRender,
    pub title: &'static str,
    pub timer_seconds: f32,
    pub timer_is_geometry: bool,
    pub status: OperatorStatus,
    pub events: Vec<BakeJobEvent>,
}
pub fn bake_invoke(
    props: &BakeProps, scene: &SceneBakeDefaults, job_already_running: bool,
    active: Option<&BakeObject>, selected: &[BakeObject],
) -> Result<StartedBakeJob, OperatorStatus> {
    if job_already_running {
        return Err(OperatorStatus::CANCELLED);
    }
    let mut props = props.clone();
    bake_set_props(&mut props, scene);
    let job = bake_init_api_data(
        &props, active.map(|o| o.id), selected.iter().map(|o| o.id).collect());
    Ok(StartedBakeJob {
        timer_is_geometry: job.target == BakeTarget::VertexColors,
        job, title: "Baking texture...", timer_seconds: 0.5,
        status: OperatorStatus::RUNNING_MODAL,
        events: vec![BakeJobEvent::Pre],
    })
}

/// Property definition table entry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub default: &'static str,
    pub range: Option<(f64, f64)>,
    pub soft_range: Option<(f64, f64)>,
    pub enum_items: Option<&'static str>,
}
const fn prop(name: &'static str, kind: &'static str, label: &'static str,
              description: &'static str, default: &'static str) -> PropDef {
    PropDef { name, kind, label, description, default,
              range: None, soft_range: None, enum_items: None }
}

/// Full `OBJECT_OT_bake` property table in upstream order.
pub const BAKE_PROPS: &[PropDef] = &[
    PropDef { enum_items: Some("rna_enum_bake_pass_type_items"),
        ..prop("type", "enum", "Type",
               "Type of pass to bake, some of them may not be supported by the current render engine",
               "COMBINED") },
    PropDef { enum_items: Some("rna_enum_bake_pass_filter_type_items"),
        ..prop("pass_filter", "enum_flag", "Pass Filter",
               "Filter to combined, diffuse, glossy, transmission and subsurface passes",
               "NONE") },
    prop("filepath", "string_filepath", "File Path",
         "Image filepath to use when saving externally", ""),
    PropDef { range: Some((1.0, i32::MAX as f64)), soft_range: Some((64.0, 4096.0)),
        ..prop("width", "int", "Width",
               "Horizontal dimension of the baking map (external only)", "512") },
    PropDef { range: Some((1.0, i32::MAX as f64)), soft_range: Some((64.0, 4096.0)),
        ..prop("height", "int", "Height",
               "Vertical dimension of the baking map (external only)", "512") },
    PropDef { range: Some((0.0, i32::MAX as f64)), soft_range: Some((0.0, 64.0)),
        ..prop("margin", "int", "Margin",
               "Extends the baked result as a post process filter", "16") },
    PropDef { enum_items: Some("rna_enum_bake_margin_type_items"),
        ..prop("margin_type", "enum", "Margin Type",
               "Which algorithm to use to generate the margin", "EXTEND") },
    prop("use_selected_to_active", "bool", "Selected to Active",
         "Bake shading on the surface of selected objects to the active object", "false"),
    PropDef { range: Some((0.0, f32::MAX as f64)), soft_range: Some((0.0, 1.0)),
        ..prop("max_ray_distance", "float", "Max Ray Distance",
               "The maximum ray distance for matching points between the active and selected objects. If zero, there is no limit",
               "0") },
    PropDef { range: Some((0.0, f32::MAX as f64)), soft_range: Some((0.0, 1.0)),
        ..prop("cage_extrusion", "float", "Cage Extrusion",
               "Inflate the active object by the specified distance for baking. This helps matching to points nearer to the outside of the selected object meshes",
               "0") },
    prop("cage_object", "string", "Cage Object",
         "Object to use as cage, instead of calculating the cage from the active object with cage extrusion", ""),
    PropDef { enum_items: Some("rna_enum_normal_space_items"),
        ..prop("normal_space", "enum", "Normal Space",
               "Choose normal space for baking", "TANGENT") },
    PropDef { enum_items: Some("rna_enum_normal_swizzle_items"),
        ..prop("normal_r", "enum", "R", "Axis to bake in red channel", "POS_X") },
    PropDef { enum_items: Some("rna_enum_normal_swizzle_items"),
        ..prop("normal_g", "enum", "G", "Axis to bake in green channel", "POS_Y") },
    PropDef { enum_items: Some("rna_enum_normal_swizzle_items"),
        ..prop("normal_b", "enum", "B", "Axis to bake in blue channel", "POS_Z") },
    PropDef { enum_items: Some("rna_enum_bake_target_items"),
        ..prop("target", "enum", "Target", "Where to output the baked map",
               "IMAGE_TEXTURES") },
    PropDef { enum_items: Some("rna_enum_bake_save_mode_items"),
        ..prop("save_mode", "enum", "Save Mode",
               "Where to save baked image textures", "INTERNAL") },
    prop("use_clear", "bool", "Clear",
         "Clear images before baking (only for internal saving)", "false"),
    prop("use_cage", "bool", "Cage", "Cast rays to active object from a cage", "false"),
    prop("use_split_materials", "bool", "Split Materials",
         "Split baked maps per material, using material name in output file (external only)", "false"),
    prop("use_automatic_name", "bool", "Automatic Name",
         "Automatically name the output file with the pass type", "false"),
    prop("uv_layer", "string", "UV Layer", "UV layer to override active", ""),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub description: &'static str,
    pub idname: &'static str,
    pub exec: &'static str,
    pub invoke: Option<&'static str>,
    pub modal: Option<&'static str>,
    pub poll: &'static str,
    pub flags: u32,
    pub props: &'static [PropDef],
}
pub fn object_ot_bake() -> OperatorDef {
    OperatorDef {
        name: "Bake",
        description: "Bake image textures of selected objects",
        idname: "OBJECT_OT_bake",
        exec: "bake_exec", invoke: Some("bake_invoke"),
        modal: Some("bake_modal"),
        poll: "ED_operator_object_active_editable_mesh",
        flags: 0, props: BAKE_PROPS,
    }
}
pub const OPERATORS: &[fn() -> OperatorDef] = &[object_ot_bake];

#[cfg(test)]
mod tests {
    use super::*;
    fn object(id: u64) -> BakeObject {
        BakeObject {
            id, name: format!("Ob{id}"), in_view_layer: true, enabled_render: true,
            object_type: "MESH", faces_num: 6, has_active_color_attribute: true,
            active_color_attribute: "Color".into(), has_active_uv: true,
            slots: vec![MaterialSlot {
                material_name: Some("Mat".into()), image_id: Some(10),
                image_name: "Bake".into(), image_initialized: true,
                node_selected: true, connected_to_output: false }],
        }
    }
    #[test]
    fn noncolor_passes() {
        assert!(is_noncolor_pass(PassType::Normal));
        assert!(is_noncolor_pass(PassType::Uv));
        assert!(!is_noncolor_pass(PassType::Combined));
        assert!(!is_noncolor_pass(PassType::DiffuseColor));
    }
    #[test]
    fn pass_filter_rules() {
        use pass_filter as f;
        let mut r = ReportList::default();
        assert!(!bake_pass_filter_check(PassType::Combined, f::NONE, &mut r));
        assert!(bake_pass_filter_check(PassType::Combined, f::EMIT, &mut r));
        assert!(bake_pass_filter_check(
            PassType::Combined, f::DIRECT | f::DIFFUSE, &mut r));
        assert!(!bake_pass_filter_check(PassType::Combined, f::DIRECT, &mut r));
        assert!(bake_pass_filter_check(PassType::DiffuseColor, f::COLOR, &mut r));
        assert!(!bake_pass_filter_check(PassType::GlossyColor, f::NONE, &mut r));
        assert!(bake_pass_filter_check(PassType::Normal, f::NONE, &mut r));
    }
    #[test]
    fn set_props_height_uses_scene_width_quirk() {
        let mut props = BakeProps::default();
        let mut scene = SceneBakeDefaults::default();
        scene.width = 1024;
        bake_set_props(&mut props, &scene);
        assert_eq!(props.width, 1024);
        assert_eq!(props.height, 1024);
        let mut props = BakeProps::default();
        props.height = 256;
        props.set.insert("height");
        bake_set_props(&mut props, &scene);
        assert_eq!(props.height, 256);
    }
    #[test]
    fn init_forces_internal_and_extend_margin() {
        let mut props = BakeProps::default();
        props.save_mode = BakeSaveMode::External;
        props.use_automatic_name = true;
        props.use_split_materials = true;
        props.pass_type = PassType::Uv;
        props.margin_type = BakeMarginType::AdjacentFaces;
        let job = bake_init_api_data(&props, Some(1), vec![1]);
        assert_eq!(job.save_mode, BakeSaveMode::Internal);
        assert_eq!(job.margin_type, BakeMarginType::Extend);
        assert_eq!(job.identifier, "UV");
        assert!(job.is_split_materials);
    }
    #[test]
    fn object_check_gates() {
        let mut r = ReportList::default();
        assert_eq!(bake_object_check(&object(1), BakeTarget::ImageTextures, &mut r),
                   Some(BTreeSet::from([10])));
        let mut o = object(1); o.in_view_layer = false;
        assert!(bake_object_check(&o, BakeTarget::ImageTextures, &mut r).is_none());
        let mut o = object(1); o.faces_num = 0;
        assert!(bake_object_check(&o, BakeTarget::ImageTextures, &mut r).is_none());
        let mut o = object(1); o.slots[0].node_selected = false;
        // Unselected node: info only, no tag, still passes.
        assert_eq!(bake_object_check(&o, BakeTarget::ImageTextures, &mut r),
                   Some(BTreeSet::new()));
        let mut o = object(1); o.has_active_color_attribute = false;
        assert!(bake_object_check(&o, BakeTarget::VertexColors, &mut r).is_none());
    }
    #[test]
    fn objects_check_selected_to_active() {
        let mut r = ReportList::default();
        let active = object(1);
        let mut source = object(2);
        source.object_type = "FONT";
        assert!(bake_objects_check(Some(&active), &[active.clone(), source],
                true, BakeTarget::ImageTextures, &mut r).is_some());
        assert!(bake_objects_check(Some(&active), &[active.clone()],
                true, BakeTarget::ImageTextures, &mut r).is_none());
        assert!(bake_objects_check(None, &[], false,
                BakeTarget::ImageTextures, &mut r).is_none());
    }
    #[test]
    fn pixel_helpers() {
        let mut rect = vec![0.5, 0.499, 1.0, 1.0, 0.2, 0.8, 1.0, 1.0];
        bias_tangent_normal_pixels(&mut rect, 4, 2, 1, 2);
        assert!(rect[0] > 0.5 && rect[1] > 0.5);
        assert_eq!(rect[4], 0.2);
        let mut rgba = [0.0; 4];
        bake_result_add_to_rgba(&mut rgba, &[0.25]);
        assert_eq!(rgba, [0.25, 0.25, 0.25, 1.0]);
        assert_eq!(convert_float_color_to_byte_color(&[[0.5, 1.0, -1.0, 2.0]]),
                   vec![[128, 255, 0, 255]]);
        assert_eq!(find_original_loop(&[0, 4, 7], 5), Some(4));
        assert_eq!(find_original_loop(&[0, 4, 7], 9), Some(7));
    }
    #[test]
    fn modal_escape_sets_break() {
        let mut br = false;
        assert_eq!(bake_modal(true, EventType::Escape, &mut br),
                   OperatorStatus::RUNNING_MODAL);
        assert!(br);
        assert_eq!(bake_modal(false, EventType::Other, &mut br),
                   OperatorStatus::FINISHED | OperatorStatus::PASS_THROUGH);
    }
    #[test]
    fn prop_table_shape() {
        assert_eq!(BAKE_PROPS.len(), 22);
        assert_eq!(BAKE_PROPS[0].name, "type");
        assert_eq!(BAKE_PROPS[21].name, "uv_layer");
    }
}
