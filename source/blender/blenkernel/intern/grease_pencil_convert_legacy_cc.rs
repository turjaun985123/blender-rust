// Legacy grease-pencil (GPv2) to grease-pencil (GPv3) conversion:
// strokes become curves with point/curve attributes, layers and
// frames carry over, legacy modifiers become object modifiers,
// layer tint/thickness adjustments and the thickness factor become
// modifiers, animation RNA paths are rebased/transferred, and
// annotation data is separated from object data first.
//
// Self-contained model: legacy and new data are explicit structs,
// modifiers are descriptors with a field map, animation is an
// F-curve list. Main/ID creation, node-tree building and the
// depsgraph are external (see STATUS).

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str =
    "source/blender/blenkernel/intern/grease_pencil_convert_legacy.cc";
pub const ORIGINAL_LINES: usize = 3388;
pub const STATUS: &str = "written-partial: Main/ID creation, library link-append remapping and depsgraph tagging external; offset-radius geometry-node tree represented as a descriptor (nodes/links named, not built); per-modifier RNA animation path tables reduced to the common influence paths plus thickness/tint specifics; edit-curve stroke regeneration and material-slot lookup are caller inputs";

/// Legacy thickness (pixels) to radius: 1/2000 (BKE_grease_pencil.hh).
pub const LEGACY_RADIUS_CONVERSION_FACTOR: f32 = 1.0 / 2000.0;
pub const OFFSET_RADIUS_NODETREE_NAME: &str = "GP Offset Radius";

pub mod legacy_flag {
    // bGPdata.flag / layer / stroke / point bits (DNA_gpencil_legacy_types.h
    // names; values only need internal consistency in this model).
    pub const GP_DATA_EXPAND: i32 = 1 << 0;
    pub const GP_DATA_AUTOLOCK_LAYERS: i32 = 1 << 1;
    pub const GP_DATA_ANNOTATIONS: i32 = 1 << 2;
    pub const GP_LAYER_HIDE: i32 = 1 << 0;
    pub const GP_LAYER_LOCKED: i32 = 1 << 1;
    pub const GP_LAYER_SELECT: i32 = 1 << 2;
    pub const GP_LAYER_FRAMELOCK: i32 = 1 << 3;
    pub const GP_LAYER_USE_LIGHTS: i32 = 1 << 4;
    pub const GP_LAYER_USE_MASK: i32 = 1 << 5;
    pub const GP_LAYER_ACTIVE: i32 = 1 << 6;
    pub const GP_LAYER_DISABLE_MASKS_IN_VIEWLAYER: i32 = 1 << 7;
    pub const GP_LAYER_ONIONSKIN: i32 = 1 << 0;
    pub const GP_STROKE_CYCLIC: i32 = 1 << 0;
    pub const GP_SPOINT_SELECT: i32 = 1 << 0;
    pub const GP_FRAME_SELECT: i32 = 1 << 0;
    pub const GP_ONION_GHOST_PREVCOL: i32 = 1 << 0;
    pub const GP_ONION_GHOST_NEXTCOL: i32 = 1 << 1;
    pub const GP_ONION_FADE: i32 = 1 << 2;
    pub const GP_ONION_LOOP: i32 = 1 << 3;
    pub const GP_MATERIAL_STROKE_SHOW: i32 = 1 << 0;
    pub const GP_MATERIAL_FILL_SHOW: i32 = 1 << 1;
}
pub const GP_DRAWMODE_3D: i32 = 1;

// ------------------------------------------------------------------
// Legacy (GPv2) data
// ------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct LegacyPoint {
    pub position: [f32; 3],
    pub pressure: f32,
    pub strength: f32,
    pub uv_rot: f32,
    pub vert_color: [f32; 4],
    pub flag: i32,
    pub time: f32,
}

#[derive(Clone, Debug, Default)]
pub struct DeformWeight {
    pub def_nr: i32,
    pub weight: f32,
}

#[derive(Clone, Debug, Default)]
pub struct LegacyStroke {
    pub points: Vec<LegacyPoint>,
    pub thickness: i32,
    pub flag: i32,
    pub mat_nr: i32,
    pub vert_color_fill: [f32; 4],
    pub init_time: f32,
    pub start_cap: i8,
    pub end_cap: i8,
    pub softness: f32,
    pub aspect_ratio: f32,
    pub uv_translation: [f32; 2],
    pub uv_rotation: f32,
    pub uv_scale: [f32; 2],
    /// Layer-space transform rows used for the texture matrix.
    pub layer_matrix: [[f32; 2]; 4],
    pub dverts: Vec<Vec<DeformWeight>>,
}

#[derive(Clone, Debug, Default)]
pub struct LegacyFrame {
    pub frame_number: i32,
    pub key_type: i32,
    pub flag: i32,
    pub strokes: Vec<LegacyStroke>,
}

#[derive(Clone, Debug, Default)]
pub struct LegacyLayerMask {
    pub name: String,
    pub flag: i32,
}

#[derive(Clone, Debug)]
pub struct LegacyLayer {
    pub info: String,
    pub flag: i32,
    pub onion_flag: i32,
    pub color: [f32; 3],
    pub blend_mode: i32,
    pub parent: Option<u64>,
    pub parent_bone: String,
    pub parent_inverse: [[f32; 4]; 4],
    pub location: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
    pub view_layer_name: String,
    pub masks: Vec<LegacyLayerMask>,
    pub opacity: f32,
    pub pass_index: i32,
    pub tint_color: [f32; 4],
    pub line_change: i32,
    pub frames: Vec<LegacyFrame>,
}
impl Default for LegacyLayer {
    fn default() -> Self {
        Self {
            info: String::new(),
            flag: 0,
            onion_flag: 0,
            color: [0.0; 3],
            blend_mode: 0,
            parent: None,
            parent_bone: String::new(),
            parent_inverse: [[0.0; 4]; 4],
            location: [0.0; 3],
            rotation: [0.0; 3],
            scale: [1.0; 3],
            view_layer_name: String::new(),
            masks: Vec::new(),
            opacity: 1.0,
            pass_index: 0,
            tint_color: [0.0; 4],
            line_change: 0,
            frames: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct LegacyGpData {
    pub name: String,
    pub flag: i32,
    pub draw_mode: i32,
    pub fake_user: bool,
    pub layers: Vec<LegacyLayer>,
    pub vertex_group_names: Vec<String>,
    pub vertex_group_active_index: i32,
    /// Thickness pixel factor.
    pub pixfactor: f32,
    pub onion_factor: f32,
    pub onion_flag: i32,
    pub onion_keytype_filter: i32,
    pub gstep: i32,
    pub gstep_next: i32,
    pub gcolor_prev: [f32; 3],
    pub gcolor_next: [f32; 3],
}

// ------------------------------------------------------------------
// New (GPv3) data
// ------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Drawing {
    pub curve_offsets: Vec<i32>,
    pub positions: Vec<[f32; 3]>,
    pub radii: Vec<f32>,
    pub opacities: Vec<f32>,
    pub delta_times: Vec<f32>,
    pub rotations: Vec<f32>,
    pub vertex_colors: Vec<[f32; 4]>,
    pub selection: Vec<bool>,
    pub cyclic: Vec<bool>,
    pub init_times: Vec<f32>,
    pub start_caps: Vec<i8>,
    pub end_caps: Vec<i8>,
    pub softness: Vec<f32>,
    pub aspect_ratios: Vec<f32>,
    pub fill_colors: Vec<[f32; 4]>,
    pub material_indices: Vec<i32>,
    pub texture_matrices: Vec<[[f32; 2]; 4]>,
    pub vertex_group_names: Vec<String>,
    pub deform_verts: Vec<Vec<DeformWeight>>,
    /// Filled by the material-toggle conversion when needed.
    pub hide_stroke: Option<Vec<bool>>,
    pub fill_ids: Option<Vec<i32>>,
    pub extra_attributes: HashMap<String, Vec<bool>>,
}
impl Drawing {
    pub fn curves_num(&self) -> usize {
        self.curve_offsets.len().saturating_sub(1)
    }
    pub fn is_empty(&self) -> bool {
        self.curves_num() == 0
    }
}

#[derive(Clone, Debug, Default)]
pub struct NewFrame {
    pub drawing_index: i32,
    pub key_type: i32,
    pub selected: bool,
}

#[derive(Clone, Debug, Default)]
pub struct NewLayer {
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub selected: bool,
    pub mute: bool,
    pub use_lights: bool,
    pub hide_onion_skinning: bool,
    pub hide_masks: bool,
    pub disable_masks_in_view_layer: bool,
    pub color: [f32; 3],
    pub blend_mode: i32,
    pub parent: Option<u64>,
    pub parent_bone: String,
    pub parent_inverse: [[f32; 4]; 4],
    pub translation: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
    pub view_layer_name: String,
    pub masks: Vec<LegacyLayerMask>,
    pub opacity: f32,
    pub pass_index: i32,
    pub frames: Vec<(i32, NewFrame)>,
}

#[derive(Clone, Debug, Default)]
pub struct OnionSkinning {
    pub opacity: f32,
    pub use_custom_colors: bool,
    pub use_fade: bool,
    pub show_loop: bool,
    pub keytype_filter: i32,
    pub num_frames_before: i32,
    pub num_frames_after: i32,
    pub color_before: [f32; 3],
    pub color_after: [f32; 3],
}

#[derive(Clone, Debug, Default)]
pub struct GreasePencil {
    pub name: String,
    pub fake_user: bool,
    pub anim_channel_expanded: bool,
    pub autolock_layers: bool,
    pub stroke_order_3d: bool,
    pub layers: Vec<NewLayer>,
    pub drawings: Vec<Drawing>,
    pub active_layer: Option<usize>,
    pub vertex_group_names: Vec<String>,
    pub vertex_group_active_index: i32,
    pub onion: OnionSkinning,
}

// ------------------------------------------------------------------
// Stroke/frame conversion
// ------------------------------------------------------------------

/// Vertex groups actually weighted in a frame: reduced name list
/// plus old-index -> new-index map (-1 for unused/invalid).
pub fn find_used_vertex_groups(
    frame: &LegacyFrame,
    vertex_group_names: &[String],
) -> (Vec<String>, Vec<i32>) {
    let num = vertex_group_names.len();
    let mut used = vec![false; num];
    for stroke in &frame.strokes {
        for dvert in &stroke.dverts {
            for weight in dvert {
                if weight.def_nr >= 0 && (weight.def_nr as usize) < num {
                    used[weight.def_nr as usize] = true;
                }
            }
        }
    }
    let mut names = Vec::new();
    let mut indices = vec![-1; num];
    for (old, &is_used) in used.iter().enumerate() {
        if is_used {
            indices[old] = names.len() as i32;
            names.push(vertex_group_names[old].clone());
        }
    }
    (names, indices)
}

fn safe_rcp(v: f32) -> f32 {
    if v == 0.0 { 0.0 } else { 1.0 / v }
}

/// Stroke-space to texture-space 3x2 matrix from legacy UV transform:
/// centre on (0.5, 0.5), rotate, translate, inverse-scale.
pub fn legacy_stroke_to_texture_matrix(
    uv_translation: [f32; 2],
    uv_rotation: f32,
    uv_scale: [f32; 2],
) -> [[f32; 2]; 3] {
    let (sin_r, cos_r) = uv_rotation.sin_cos();
    // Rotation about the centre, as rows [x-axis, y-axis, origin].
    let mut m = [
        [cos_r, sin_r],
        [-sin_r, cos_r],
        [0.5 - 0.5 * (cos_r - sin_r), 0.5 - 0.5 * (sin_r + cos_r)],
    ];
    m[2][0] += uv_translation[0];
    m[2][1] += uv_translation[1];
    let inv = [safe_rcp(uv_scale[0]), safe_rcp(uv_scale[1])];
    for row in &mut m {
        row[0] *= inv[0];
        row[1] *= inv[1];
    }
    m
}

/// Full 4x2 texture matrix: layer transform rows with the UV
/// transform folded into the last two rows' planar part.
pub fn legacy_texture_matrix(stroke: &LegacyStroke) -> [[f32; 2]; 4] {
    let uv = legacy_stroke_to_texture_matrix(
        stroke.uv_translation,
        stroke.uv_rotation,
        stroke.uv_scale,
    );
    [
        stroke.layer_matrix[0],
        stroke.layer_matrix[1],
        [uv[0][0] + stroke.layer_matrix[2][0], uv[0][1] + stroke.layer_matrix[2][1]],
        [uv[2][0] + stroke.layer_matrix[3][0], uv[2][1] + stroke.layer_matrix[3][1]],
    ]
}

/// Convert one legacy frame to a drawing. Empty frames (no strokes
/// or no points) become empty drawings.
pub fn legacy_frame_to_drawing(
    frame: &LegacyFrame,
    vertex_group_names: &[String],
) -> Drawing {
    let total_points: usize = frame.strokes.iter().map(|s| s.points.len()).sum();
    if frame.strokes.is_empty() || total_points == 0 {
        return Drawing::default();
    }
    let (used_names, def_nr_map) = find_used_vertex_groups(frame, vertex_group_names);
    let use_dverts = !used_names.is_empty();
    let mut drawing = Drawing {
        vertex_group_names: used_names,
        ..Drawing::default()
    };
    drawing.curve_offsets.push(0);
    for stroke in &frame.strokes {
        drawing.cyclic.push(stroke.flag & legacy_flag::GP_STROKE_CYCLIC != 0);
        drawing.init_times.push(stroke.init_time);
        drawing.start_caps.push(stroke.start_cap);
        drawing.end_caps.push(stroke.end_cap);
        drawing.softness.push(stroke.softness);
        drawing.aspect_ratios.push(stroke.aspect_ratio);
        drawing.fill_colors.push(stroke.vert_color_fill);
        drawing.material_indices.push(stroke.mat_nr);
        drawing.texture_matrices.push(legacy_texture_matrix(stroke));
        let stroke_radius = stroke.thickness as f32 * LEGACY_RADIUS_CONVERSION_FACTOR;
        for (point_i, point) in stroke.points.iter().enumerate() {
            drawing.positions.push(point.position);
            drawing.radii.push(stroke_radius * point.pressure);
            drawing.opacities.push(point.strength);
            drawing.delta_times.push(point.time);
            drawing.rotations.push(point.uv_rot);
            drawing.vertex_colors.push(point.vert_color);
            drawing.selection.push(point.flag & legacy_flag::GP_SPOINT_SELECT != 0);
            if use_dverts {
                let weights = stroke
                    .dverts
                    .get(point_i)
                    .map(|dvert| {
                        dvert
                            .iter()
                            .filter_map(|w| {
                                let mapped =
                                    def_nr_map.get(w.def_nr as usize).copied().unwrap_or(-1);
                                (mapped >= 0).then_some(DeformWeight {
                                    def_nr: mapped,
                                    weight: w.weight,
                                })
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                drawing.deform_verts.push(weights);
            }
        }
        drawing.curve_offsets.push(drawing.positions.len() as i32);
    }
    drawing
}

/// Convert a whole legacy data-block. Duplicate frame numbers in a
/// layer keep the first (GPv3 keyframes must be unique per frame).
pub fn legacy_to_grease_pencil(legacy: &LegacyGpData) -> GreasePencil {
    let mut gp = GreasePencil {
        name: legacy.name.clone(),
        fake_user: legacy.fake_user,
        anim_channel_expanded: legacy.flag & legacy_flag::GP_DATA_EXPAND != 0,
        autolock_layers: legacy.flag & legacy_flag::GP_DATA_AUTOLOCK_LAYERS != 0,
        stroke_order_3d: legacy.draw_mode == GP_DRAWMODE_3D,
        vertex_group_names: legacy.vertex_group_names.clone(),
        vertex_group_active_index: legacy.vertex_group_active_index,
        onion: OnionSkinning {
            opacity: legacy.onion_factor,
            use_custom_colors: legacy.onion_flag
                & legacy_flag::GP_ONION_GHOST_PREVCOL
                != 0
                && legacy.onion_flag & legacy_flag::GP_ONION_GHOST_NEXTCOL != 0,
            use_fade: legacy.onion_flag & legacy_flag::GP_ONION_FADE != 0,
            show_loop: legacy.onion_flag & legacy_flag::GP_ONION_LOOP != 0,
            keytype_filter: legacy.onion_keytype_filter,
            num_frames_before: legacy.gstep,
            num_frames_after: legacy.gstep_next,
            color_before: legacy.gcolor_prev,
            color_after: legacy.gcolor_next,
        },
        ..GreasePencil::default()
    };
    for (layer_idx, gpl) in legacy.layers.iter().enumerate() {
        let mut layer = NewLayer {
            name: gpl.info.clone(),
            visible: gpl.flag & legacy_flag::GP_LAYER_HIDE == 0,
            locked: gpl.flag & legacy_flag::GP_LAYER_LOCKED != 0,
            selected: gpl.flag & legacy_flag::GP_LAYER_SELECT != 0,
            mute: gpl.flag & legacy_flag::GP_LAYER_FRAMELOCK != 0,
            use_lights: gpl.flag & legacy_flag::GP_LAYER_USE_LIGHTS != 0,
            hide_onion_skinning: gpl.onion_flag & legacy_flag::GP_LAYER_ONIONSKIN == 0,
            hide_masks: gpl.flag & legacy_flag::GP_LAYER_USE_MASK == 0,
            disable_masks_in_view_layer: gpl.flag
                & legacy_flag::GP_LAYER_DISABLE_MASKS_IN_VIEWLAYER
                != 0,
            color: gpl.color,
            blend_mode: gpl.blend_mode,
            parent: gpl.parent,
            parent_bone: gpl.parent_bone.clone(),
            parent_inverse: gpl.parent_inverse,
            translation: gpl.location,
            rotation: gpl.rotation,
            scale: gpl.scale,
            view_layer_name: gpl.view_layer_name.clone(),
            masks: gpl.masks.clone(),
            opacity: gpl.opacity,
            pass_index: gpl.pass_index,
            frames: Vec::new(),
        };
        let mut seen_frames: HashSet<i32> = HashSet::new();
        for gpf in &gpl.frames {
            if !seen_frames.insert(gpf.frame_number) {
                continue;
            }
            let drawing = legacy_frame_to_drawing(gpf, &legacy.vertex_group_names);
            let drawing_index = gp.drawings.len() as i32;
            gp.drawings.push(drawing);
            layer.frames.push((
                gpf.frame_number,
                NewFrame {
                    drawing_index,
                    key_type: gpf.key_type,
                    selected: gpf.flag & legacy_flag::GP_FRAME_SELECT != 0,
                },
            ));
        }
        layer.frames.sort_by_key(|(frame, _)| *frame);
        if gpl.flag & legacy_flag::GP_LAYER_ACTIVE != 0 {
            gp.active_layer = Some(layer_idx);
        }
        gp.layers.push(layer);
    }
    gp
}

// ------------------------------------------------------------------
// Animation conversion
// ------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    /// (frame, value) keys; handles scale with the value.
    pub keys: Vec<(f32, f32)>,
    /// Owning action id, or None for a driver.
    pub owner_action: Option<u64>,
    pub in_nla: bool,
}

#[derive(Clone, Debug, Default)]
pub struct AnimData {
    pub action: Option<u64>,
    pub tmp_action: Option<u64>,
    pub fcurves: Vec<FCurve>,
}

/// One path mapping, relative to the convertor's root paths, with an
/// optional value transform applied to converted curves.
pub struct FCurveConvertor {
    pub relative_src: &'static str,
    pub relative_dst: &'static str,
    pub convert_values: Option<fn(&mut FCurve)>,
}

/// Rebases F-curve RNA paths from a source root to a destination
/// root, either wholesale or through explicit relative mappings.
/// Transfer mode (different IDs) skips NLA and collects curves to
/// move; same-ID mode edits in place.
pub struct AnimDataConvertor {
    pub root_path_src: String,
    pub root_path_dst: String,
    pub convertors: Vec<FCurveConvertor>,
    pub is_transfer_between_ids: bool,
    pub has_changes: bool,
    /// Indices (into the source list) collected for transfer.
    pub collected: Vec<usize>,
}

impl AnimDataConvertor {
    pub fn same_id(convertors: Vec<FCurveConvertor>) -> Self {
        Self {
            root_path_src: String::new(),
            root_path_dst: String::new(),
            convertors,
            is_transfer_between_ids: false,
            has_changes: false,
            collected: Vec::new(),
        }
    }
    pub fn transfer(convertors: Vec<FCurveConvertor>) -> Self {
        Self { is_transfer_between_ids: true, ..Self::same_id(convertors) }
    }
    fn curve_eligible(&self, anim: &AnimData, curve: &FCurve) -> bool {
        if self.is_transfer_between_ids && curve.in_nla {
            return false;
        }
        match curve.owner_action {
            None => true,
            Some(owner) => Some(owner) == anim.action || Some(owner) == anim.tmp_action,
        }
    }
    pub fn source_has_animation_to_convert(&self, anim: &AnimData) -> bool {
        anim.fcurves.iter().any(|curve| {
            if !self.curve_eligible(anim, curve) {
                return false;
            }
            if self.convertors.is_empty() {
                return curve.rna_path.starts_with(&self.root_path_src);
            }
            self.convertors.iter().any(|c| {
                curve.rna_path == format!("{}{}", self.root_path_src, c.relative_src)
            })
        })
    }
    /// Convert matching curves in place; in transfer mode also
    /// record which curves move to the destination.
    pub fn fcurves_convert(&mut self, anim: &mut AnimData) {
        // Eligibility reads only the (unchanging) action fields; snapshot
        // it before mutably iterating the curves.
        let eligible: Vec<bool> = anim.fcurves.iter()
            .map(|curve| self.curve_eligible(anim, curve)).collect();
        for ((index, curve), eligible) in anim.fcurves.iter_mut().enumerate().zip(eligible) {
            if !eligible {
                continue;
            }
            let mut converted = false;
            if self.convertors.is_empty() {
                if let Some(rest) = curve.rna_path.strip_prefix(&self.root_path_src) {
                    curve.rna_path = format!("{}{}", self.root_path_dst, rest);
                    converted = true;
                }
            } else {
                for convertor in &self.convertors {
                    if curve.rna_path
                        == format!("{}{}", self.root_path_src, convertor.relative_src)
                    {
                        curve.rna_path =
                            format!("{}{}", self.root_path_dst, convertor.relative_dst);
                        if let Some(transform) = convertor.convert_values {
                            transform(curve);
                        }
                        converted = true;
                        break;
                    }
                }
            }
            if converted {
                self.has_changes = true;
                if self.is_transfer_between_ids {
                    self.collected.push(index);
                }
            }
        }
    }
    /// Move collected curves from source to destination animation.
    /// Returns whether anything moved (depsgraph tagging upstream).
    pub fn fcurves_convert_finalize(
        &mut self,
        src: &mut AnimData,
        dst: &mut AnimData,
    ) -> bool {
        if !self.is_transfer_between_ids {
            return self.has_changes;
        }
        if self.collected.is_empty() {
            return false;
        }
        let collected: HashSet<usize> = self.collected.drain(..).collect();
        let mut remaining = Vec::new();
        for (index, curve) in src.fcurves.drain(..).enumerate() {
            if collected.contains(&index) {
                dst.fcurves.push(curve);
            } else {
                remaining.push(curve);
            }
        }
        src.fcurves = remaining;
        true
    }
}

/// Thickness F-curve values are pixel offsets; scale to radius.
pub fn fcurve_convert_thickness_cb(curve: &mut FCurve) {
    for key in &mut curve.keys {
        key.1 *= LEGACY_RADIUS_CONVERSION_FACTOR;
    }
}

pub fn escape_rna_name(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}

// ------------------------------------------------------------------
// Modifier conversion
// ------------------------------------------------------------------

/// Legacy GP modifier type values (DNA_grease_pencil_modifier_types.h).
pub mod gp_modifier_type {
    pub const NONE: i32 = 0;
    pub const NOISE: i32 = 1;
    pub const SUBDIV: i32 = 2;
    pub const THICK: i32 = 3;
    pub const TINT: i32 = 4;
    pub const ARRAY: i32 = 5;
    pub const BUILD: i32 = 6;
    pub const OPACITY: i32 = 7;
    pub const COLOR: i32 = 8;
    pub const LATTICE: i32 = 9;
    pub const SIMPLIFY: i32 = 10;
    pub const SMOOTH: i32 = 11;
    pub const HOOK: i32 = 12;
    pub const OFFSET: i32 = 13;
    pub const MIRROR: i32 = 14;
    pub const ARMATURE: i32 = 15;
    pub const TIME: i32 = 16;
    pub const MULTIPLY: i32 = 17;
    pub const TEXTURE: i32 = 18;
    pub const LINEART: i32 = 19;
    pub const LENGTH: i32 = 20;
    pub const WEIGHT_PROXIMITY: i32 = 21;
    pub const DASH: i32 = 22;
    pub const WEIGHT_ANGLE: i32 = 23;
    pub const SHRINKWRAP: i32 = 24;
    pub const ENVELOPE: i32 = 25;
    pub const OUTLINE: i32 = 26;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Influence {
    pub layer_name: String,
    pub material: Option<u64>,
    pub vertex_group_name: String,
    pub pass_index: i32,
    pub invert_layer: bool,
    pub invert_pass: bool,
    pub invert_material: bool,
    pub invert_vertex_group: bool,
}

#[derive(Clone, Debug, Default)]
pub struct LegacyModifier {
    pub ty: i32,
    pub name: String,
    pub mode: i32,
    pub flag: i32,
    pub influence: Influence,
    /// Type-specific numeric fields by name.
    pub fields: HashMap<String, f32>,
    pub object: Option<u64>,
    pub lineart: Option<LineartData>,
}

/// Converted object-modifier descriptor.
#[derive(Clone, Debug, Default)]
pub struct NewModifier {
    /// e.g. "GreasePencilNoise", "Nodes".
    pub kind: String,
    pub name: String,
    pub influence: Influence,
    pub fields: HashMap<String, f32>,
    pub object: Option<u64>,
    pub node_group: Option<String>,
    pub settings: HashMap<String, String>,
    pub lineart: Option<LineartData>,
}

pub fn new_modifier_kind(legacy_type: i32) -> Option<&'static str> {
    use gp_modifier_type as t;
    Some(match legacy_type {
        t::NOISE => "GreasePencilNoise",
        t::SUBDIV => "GreasePencilSubdiv",
        t::THICK => "GreasePencilThickness",
        t::TINT => "GreasePencilTint",
        t::ARRAY => "GreasePencilArray",
        t::BUILD => "GreasePencilBuild",
        t::OPACITY => "GreasePencilOpacity",
        t::COLOR => "GreasePencilColor",
        t::LATTICE => "GreasePencilLattice",
        t::SIMPLIFY => "GreasePencilSimplify",
        t::SMOOTH => "GreasePencilSmooth",
        t::HOOK => "GreasePencilHook",
        t::OFFSET => "GreasePencilOffset",
        t::MIRROR => "GreasePencilMirror",
        t::ARMATURE => "GreasePencilArmature",
        t::TIME => "GreasePencilTime",
        t::MULTIPLY => "GreasePencilMultiply",
        t::TEXTURE => "GreasePencilTexture",
        t::LINEART => "GreasePencilLineart",
        t::LENGTH => "GreasePencilLength",
        t::WEIGHT_PROXIMITY => "GreasePencilWeightProximity",
        t::DASH => "GreasePencilDash",
        t::WEIGHT_ANGLE => "GreasePencilWeightAngle",
        t::SHRINKWRAP => "GreasePencilShrinkwrap",
        t::ENVELOPE => "GreasePencilEnvelope",
        t::OUTLINE => "GreasePencilOutline",
        _ => return None,
    })
}

fn unique_modifier_name(existing: &[NewModifier], name: &str) -> String {
    if !existing.iter().any(|m| m.name == name) {
        return name.to_string();
    }
    for i in 1..1000 {
        let candidate = format!("{name}.{i:03}");
        if !existing.iter().any(|m| m.name == candidate) {
            return candidate;
        }
    }
    name.to_string()
}

/// Convert one legacy modifier. Unknown/None types are dropped.
/// Thickness values are rescaled from pixels to radius.
pub fn convert_legacy_modifier(
    legacy: &LegacyModifier,
    existing: &[NewModifier],
) -> Option<NewModifier> {
    let kind = new_modifier_kind(legacy.ty)?;
    let mut fields = legacy.fields.clone();
    if legacy.ty == gp_modifier_type::THICK {
        if let Some(thickness) = fields.remove("thickness") {
            fields.insert(
                "thickness".to_string(),
                thickness * LEGACY_RADIUS_CONVERSION_FACTOR,
            );
        }
    }
    Some(NewModifier {
        kind: kind.to_string(),
        name: unique_modifier_name(existing, &legacy.name),
        influence: legacy.influence.clone(),
        fields,
        object: legacy.object,
        node_group: None,
        settings: HashMap::new(),
        lineart: legacy.lineart.clone(),
    })
}

pub fn convert_legacy_modifiers(legacy: &[LegacyModifier]) -> Vec<NewModifier> {
    let mut out: Vec<NewModifier> = Vec::new();
    for modifier in legacy {
        if let Some(converted) = convert_legacy_modifier(modifier, &out) {
            out.push(converted);
        }
    }
    out
}

/// Descriptor of the generated offset-radius node group: geometry
/// in/out, radius-offset and layer-name sockets, and the node chain
/// (named layer selection -> set curve radius with clamped
/// input-radius + offset).
#[derive(Clone, Debug, PartialEq)]
pub struct OffsetRadiusNodeTree {
    pub name: &'static str,
    pub inputs: Vec<&'static str>,
    pub outputs: Vec<&'static str>,
    pub nodes: Vec<&'static str>,
}
pub fn offset_radius_node_tree() -> OffsetRadiusNodeTree {
    OffsetRadiusNodeTree {
        name: OFFSET_RADIUS_NODETREE_NAME,
        inputs: vec!["Geometry", "Radius Offset", "Layer Name"],
        outputs: vec!["Geometry"],
        nodes: vec![
            "NodeGroupInput",
            "GeometryNodeInputNamedLayerSelection",
            "GeometryNodeInputRadius",
            "ShaderNodeMath",
            "ShaderNodeClamp",
            "GeometryNodeSetCurveRadius",
            "NodeGroupOutput",
        ],
    }
}

/// Layer tint/thickness adjustments become modifiers appended after
/// the converted legacy modifiers. Returns the modifiers plus the
/// animation convertors primed for each (caller runs them against
/// the source/destination animation data).
pub fn layer_adjustments_to_modifiers(
    legacy: &LegacyGpData,
    object_scale: [f32; 3],
    existing: &[NewModifier],
) -> Vec<NewModifier> {
    let mut out: Vec<NewModifier> = Vec::new();
    let uniform_scale = (object_scale[0] + object_scale[1] + object_scale[2]) / 3.0;
    for layer in &legacy.layers {
        let tint_factor = layer.tint_color[3];
        if tint_factor > 0.0 {
            let mut fields = HashMap::new();
            fields.insert("color_r".to_string(), layer.tint_color[0]);
            fields.insert("color_g".to_string(), layer.tint_color[1]);
            fields.insert("color_b".to_string(), layer.tint_color[2]);
            fields.insert("factor".to_string(), tint_factor);
            let name = format!("Tint {}", layer.info);
            let mut all: Vec<NewModifier> = existing.to_vec();
            all.extend(out.iter().cloned());
            out.push(NewModifier {
                kind: "GreasePencilTint".to_string(),
                name: unique_modifier_name(&all, &name),
                influence: Influence {
                    layer_name: layer.info.clone(),
                    ..Influence::default()
                },
                fields,
                ..NewModifier::default()
            });
        }
        if layer.line_change != 0 {
            let radius_offset = if uniform_scale == 0.0 {
                0.0
            } else {
                layer.line_change as f32 * LEGACY_RADIUS_CONVERSION_FACTOR / uniform_scale
            };
            let mut settings = HashMap::new();
            settings.insert("Socket_2".to_string(), radius_offset.to_string());
            settings.insert("Socket_3".to_string(), layer.info.clone());
            let name = format!("Thickness {}", layer.info);
            let mut all: Vec<NewModifier> = existing.to_vec();
            all.extend(out.iter().cloned());
            out.push(NewModifier {
                kind: "Nodes".to_string(),
                name: unique_modifier_name(&all, &name),
                node_group: Some(OFFSET_RADIUS_NODETREE_NAME.to_string()),
                settings,
                ..NewModifier::default()
            });
        }
    }
    out
}

/// The data-block thickness factor becomes a thickness modifier,
/// appended last, when it differs from 1 or is animated.
pub fn thickness_factor_to_modifier(
    thickness_factor: f32,
    has_animation: bool,
    existing: &[NewModifier],
) -> Option<NewModifier> {
    if thickness_factor == 1.0 && !has_animation {
        return None;
    }
    let mut fields = HashMap::new();
    fields.insert("thickness_factor".to_string(), thickness_factor);
    Some(NewModifier {
        kind: "GreasePencilThickness".to_string(),
        name: unique_modifier_name(existing, "Thickness"),
        fields,
        ..NewModifier::default()
    })
}

// ------------------------------------------------------------------
// Annotations, objects, material toggles, lineart wrap
// ------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct LegacyObject {
    pub name: String,
    pub is_legacy_gpencil: bool,
    pub data_index: Option<usize>,
    pub modifiers: Vec<LegacyModifier>,
    pub scale: [f32; 3],
}

/// Separate annotation data from object data: an annotation pointer
/// to data also used by an object is redirected to a duplicated,
/// annotation-tagged copy. Returns the (possibly extended) data
/// list and rewritten annotation indices.
pub fn sanitize_annotations(
    data: &mut Vec<LegacyGpData>,
    objects: &[LegacyObject],
    annotation_indices: &mut [Option<usize>],
) {
    let mut object_data: HashSet<usize> = HashSet::new();
    for object in objects {
        if object.is_legacy_gpencil {
            if let Some(index) = object.data_index {
                data[index].flag &= !legacy_flag::GP_DATA_ANNOTATIONS;
                object_data.insert(index);
            }
        }
    }
    let mut duplicates: HashMap<usize, usize> = HashMap::new();
    for slot in annotation_indices.iter_mut() {
        let Some(index) = *slot else { continue };
        if !object_data.contains(&index) {
            data[index].flag |= legacy_flag::GP_DATA_ANNOTATIONS;
            continue;
        }
        let duplicate = *duplicates.entry(index).or_insert_with(|| {
            let mut copy = data[index].clone();
            copy.flag |= legacy_flag::GP_DATA_ANNOTATIONS;
            data.push(copy);
            data.len() - 1
        });
        *slot = Some(duplicate);
    }
}

/// Full object conversion: data (shared between objects converted
/// once), modifiers, layer adjustments, thickness factor last.
pub struct ConversionData {
    pub legacy_to_new: HashMap<usize, usize>,
    pub offset_radius_libraries: HashSet<u64>,
}
impl Default for ConversionData {
    fn default() -> Self {
        Self::new()
    }
}
impl ConversionData {
    pub fn new() -> Self {
        Self { legacy_to_new: HashMap::new(), offset_radius_libraries: HashSet::new() }
    }
}

pub fn convert_legacy_object(
    conversion: &mut ConversionData,
    legacy_data: &[LegacyGpData],
    converted: &mut Vec<GreasePencil>,
    object: &LegacyObject,
) -> Option<(usize, Vec<NewModifier>)> {
    if !object.is_legacy_gpencil {
        return None;
    }
    let data_index = object.data_index?;
    let new_index = *conversion.legacy_to_new.entry(data_index).or_insert_with(|| {
        converted.push(legacy_to_grease_pencil(&legacy_data[data_index]));
        converted.len() - 1
    });
    let mut modifiers = convert_legacy_modifiers(&object.modifiers);
    let adjustments =
        layer_adjustments_to_modifiers(&legacy_data[data_index], object.scale, &modifiers);
    modifiers.extend(adjustments);
    if let Some(thickness) = thickness_factor_to_modifier(
        legacy_data[data_index].pixfactor,
        false,
        &modifiers,
    ) {
        modifiers.push(thickness);
    }
    Some((new_index, modifiers))
}

/// Material stroke/fill toggles become curve attributes: a
/// `hide_stroke` bool attribute only when some stroke is hidden,
/// and sequential `fill_id`s only when some material fills.
/// Pre-existing attributes with those names are renamed aside and
/// reported. `material_flags` is indexed by material slot.
pub fn material_toggles_to_attributes(
    drawing: &mut Drawing,
    material_flags: &[Option<i32>],
    object_name: &str,
    layer_name: &str,
    frame_number: i32,
    reports: &mut Vec<String>,
) {
    if drawing.is_empty() {
        return;
    }
    let mut hides_stroke = vec![false; drawing.curves_num()];
    let mut uses_fill = vec![false; drawing.curves_num()];
    for curve in 0..drawing.curves_num() {
        let material_index = drawing.material_indices.get(curve).copied().unwrap_or(0);
        if let Some(Some(flag)) = material_flags.get(material_index as usize) {
            hides_stroke[curve] = flag & legacy_flag::GP_MATERIAL_STROKE_SHOW == 0;
            uses_fill[curve] = flag & legacy_flag::GP_MATERIAL_FILL_SHOW != 0;
        }
    }
    if hides_stroke.iter().any(|&h| h) {
        if drawing.hide_stroke.is_some() {
            let unique = unique_attribute_name(drawing, "hide_stroke");
            let old = drawing.hide_stroke.take().unwrap();
            drawing.extra_attributes.insert(unique.clone(), old);
            reports.push(format!(
                "Renamed attribute 'hide_stroke' to '{unique}' in object '{object_name}' on layer '{layer_name}' on frame {frame_number}!"
            ));
        }
        drawing.hide_stroke = Some(hides_stroke);
    }
    if uses_fill.iter().any(|&f| f) {
        if drawing.fill_ids.is_some() {
            reports.push(format!(
                "Renamed attribute 'fill_id' in object '{object_name}' on layer '{layer_name}' on frame {frame_number}!"
            ));
        }
        let mut fill_ids = vec![0; drawing.curves_num()];
        let mut current = 1;
        for (curve, &fill) in uses_fill.iter().enumerate() {
            if fill {
                fill_ids[curve] = current;
                current += 1;
            }
        }
        drawing.fill_ids = Some(fill_ids);
    }
}

fn unique_attribute_name(drawing: &Drawing, base: &str) -> String {
    for i in 1..1000 {
        let candidate = format!("{base}.{i:03}");
        if !drawing.extra_attributes.contains_key(&candidate) {
            return candidate;
        }
    }
    base.to_string()
}

/// Lineart modifier fields shared by the legacy and new layouts;
/// only thickness <-> radius changes units.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineartData {
    pub edge_types: i32,
    pub source_type: i32,
    pub use_multiple_levels: bool,
    pub level_start: i32,
    pub level_end: i32,
    pub source_camera: Option<u64>,
    pub light_contour_object: Option<u64>,
    pub source_object: Option<u64>,
    pub source_collection: Option<u64>,
    pub target_material: Option<u64>,
    pub target_layer: String,
    pub source_vertex_group: String,
    pub vertex_group_name: String,
    pub overscan: f32,
    pub shadow_camera_fov: f32,
    pub shadow_camera_size: f32,
    pub shadow_camera_near: f32,
    pub shadow_camera_far: f32,
    pub opacity: f32,
    /// Legacy: thickness in pixels. New: radius.
    pub thickness_or_radius: f32,
    pub mask_switches: i32,
    pub material_mask_bits: i32,
    pub intersection_mask: i32,
    pub shadow_selection: i32,
    pub silhouette_selection: i32,
    pub crease_threshold: f32,
    pub angle_splitting_threshold: f32,
    pub chain_smooth_tolerance: f32,
    pub chaining_image_threshold: f32,
    pub calculation_flags: i32,
    pub flags: i32,
    pub stroke_depth_offset: f32,
    pub level_start_override: i32,
    pub level_end_override: i32,
    pub edge_types_override: i32,
    pub shadow_selection_override: i32,
    pub shadow_use_silhouette_override: bool,
}

pub fn lineart_wrap_v3(legacy: &LineartData) -> LineartData {
    let mut wrapped = legacy.clone();
    wrapped.thickness_or_radius =
        legacy.thickness_or_radius * LEGACY_RADIUS_CONVERSION_FACTOR;
    wrapped
}
pub fn lineart_unwrap_v3(new: &LineartData) -> LineartData {
    let mut unwrapped = new.clone();
    unwrapped.thickness_or_radius =
        new.thickness_or_radius / LEGACY_RADIUS_CONVERSION_FACTOR;
    unwrapped
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stroke(points: usize, thickness: i32) -> LegacyStroke {
        LegacyStroke {
            points: (0..points)
                .map(|i| LegacyPoint {
                    position: [i as f32, 0.0, 0.0],
                    pressure: 0.5,
                    strength: 0.8,
                    ..LegacyPoint::default()
                })
                .collect(),
            thickness,
            mat_nr: 1,
            ..LegacyStroke::default()
        }
    }

    #[test]
    fn frame_to_drawing_attributes() {
        let frame = LegacyFrame {
            frame_number: 1,
            strokes: vec![stroke(3, 10), stroke(2, 20)],
            ..LegacyFrame::default()
        };
        let drawing = legacy_frame_to_drawing(&frame, &[]);
        assert_eq!(drawing.curve_offsets, vec![0, 3, 5]);
        // radius = thickness/2000 * pressure
        assert!((drawing.radii[0] - 10.0 / 2000.0 * 0.5).abs() < 1e-9);
        assert!((drawing.radii[3] - 20.0 / 2000.0 * 0.5).abs() < 1e-9);
        assert_eq!(drawing.material_indices, vec![1, 1]);
        assert!(legacy_frame_to_drawing(&LegacyFrame::default(), &[]).is_empty());
    }

    #[test]
    fn used_vertex_groups_remap() {
        let mut s = stroke(2, 10);
        s.dverts = vec![
            vec![DeformWeight { def_nr: 2, weight: 1.0 }],
            vec![DeformWeight { def_nr: 9, weight: 1.0 }],
        ];
        let frame = LegacyFrame { strokes: vec![s], ..LegacyFrame::default() };
        let names = vec!["A".to_string(), "B".to_string(), "C".to_string()];
        let (used, map) = find_used_vertex_groups(&frame, &names);
        assert_eq!(used, vec!["C".to_string()]);
        assert_eq!(map, vec![-1, -1, 0]);
        let drawing = legacy_frame_to_drawing(&frame, &names);
        assert_eq!(drawing.deform_verts[0][0].def_nr, 0);
        assert!(drawing.deform_verts[1].is_empty());
    }

    #[test]
    fn data_conversion_layers_frames_onion() {
        let mut layer = LegacyLayer {
            info: "Sketch".into(),
            flag: legacy_flag::GP_LAYER_ACTIVE | legacy_flag::GP_LAYER_LOCKED,
            opacity: 0.5,
            ..LegacyLayer::default()
        };
        layer.frames = vec![
            LegacyFrame { frame_number: 10, strokes: vec![stroke(2, 10)], ..Default::default() },
            LegacyFrame { frame_number: 10, strokes: vec![stroke(2, 10)], ..Default::default() },
            LegacyFrame { frame_number: 1, strokes: vec![stroke(2, 10)], ..Default::default() },
        ];
        let legacy = LegacyGpData {
            name: "GP".into(),
            draw_mode: GP_DRAWMODE_3D,
            layers: vec![layer],
            onion_factor: 0.5,
            gstep: 2,
            ..LegacyGpData::default()
        };
        let gp = legacy_to_grease_pencil(&legacy);
        assert!(gp.stroke_order_3d);
        assert_eq!(gp.active_layer, Some(0));
        assert!(gp.layers[0].locked);
        assert!(gp.layers[0].visible);
        // Duplicate frame dropped, sorted by frame number.
        let frames: Vec<i32> = gp.layers[0].frames.iter().map(|(f, _)| *f).collect();
        assert_eq!(frames, vec![1, 10]);
        assert_eq!(gp.onion.num_frames_before, 2);
    }

    #[test]
    fn anim_rebase_and_transfer() {
        let mut anim = AnimData {
            action: Some(1),
            fcurves: vec![
                FCurve {
                    rna_path: "layers[\"A\"].tint_factor".into(),
                    array_index: 0,
                    keys: vec![(1.0, 0.5)],
                    owner_action: Some(1),
                    in_nla: false,
                },
                FCurve {
                    rna_path: "layers[\"A\"].opacity".into(),
                    array_index: 0,
                    keys: vec![],
                    owner_action: Some(1),
                    in_nla: true,
                },
            ],
            ..AnimData::default()
        };
        let mut convertor = AnimDataConvertor::transfer(vec![FCurveConvertor {
            relative_src: ".tint_factor",
            relative_dst: ".factor",
            convert_values: None,
        }]);
        convertor.root_path_src = "layers[\"A\"]".into();
        convertor.root_path_dst = "modifiers[\"Tint A\"]".into();
        assert!(convertor.source_has_animation_to_convert(&anim));
        convertor.fcurves_convert(&mut anim);
        assert_eq!(anim.fcurves[0].rna_path, "modifiers[\"Tint A\"].factor");
        let mut dst = AnimData::default();
        assert!(convertor.fcurves_convert_finalize(&mut anim, &mut dst));
        assert_eq!(dst.fcurves.len(), 1);
        assert_eq!(anim.fcurves.len(), 1); // NLA curve stayed

        let mut curve = FCurve {
            rna_path: "x".into(),
            array_index: 0,
            keys: vec![(1.0, 2000.0)],
            owner_action: None,
            in_nla: false,
        };
        fcurve_convert_thickness_cb(&mut curve);
        assert!((curve.keys[0].1 - 1.0).abs() < 1e-9);
    }

    #[test]
    fn modifiers_and_adjustments() {
        let legacy = vec![
            LegacyModifier {
                ty: gp_modifier_type::NOISE,
                name: "Noise".into(),
                ..LegacyModifier::default()
            },
            LegacyModifier { ty: gp_modifier_type::NONE, ..LegacyModifier::default() },
            LegacyModifier {
                ty: gp_modifier_type::THICK,
                name: "Noise".into(),
                fields: HashMap::from([("thickness".to_string(), 2000.0)]),
                ..LegacyModifier::default()
            },
        ];
        let converted = convert_legacy_modifiers(&legacy);
        assert_eq!(converted.len(), 2);
        assert_eq!(converted[0].kind, "GreasePencilNoise");
        assert_eq!(converted[1].name, "Noise.001");
        assert!((converted[1].fields["thickness"] - 1.0).abs() < 1e-9);

        let mut layer = LegacyLayer { info: "L".into(), line_change: 4, ..Default::default() };
        layer.tint_color = [1.0, 0.0, 0.0, 0.25];
        let data = LegacyGpData { layers: vec![layer], pixfactor: 2.0, ..Default::default() };
        let adjustments = layer_adjustments_to_modifiers(&data, [2.0, 2.0, 2.0], &converted);
        assert_eq!(adjustments.len(), 2);
        assert_eq!(adjustments[0].kind, "GreasePencilTint");
        assert_eq!(adjustments[1].kind, "Nodes");
        // radius offset = 4/2000/2 = 0.001
        let offset: f32 = adjustments[1].settings["Socket_2"].parse().unwrap();
        assert!((offset - 0.001).abs() < 1e-9);
        assert!(thickness_factor_to_modifier(1.0, false, &[]).is_none());
        assert!(thickness_factor_to_modifier(1.0, true, &[]).is_some());
    }

    #[test]
    fn sanitize_annotations_duplicates_shared() {
        let mut data = vec![
            LegacyGpData { name: "Shared".into(), ..Default::default() },
            LegacyGpData { name: "Notes".into(), ..Default::default() },
        ];
        let objects = vec![LegacyObject {
            is_legacy_gpencil: true,
            data_index: Some(0),
            scale: [1.0; 3],
            ..LegacyObject::default()
        }];
        let mut annotations = vec![Some(0), Some(1), Some(0)];
        sanitize_annotations(&mut data, &objects, &mut annotations);
        assert_eq!(data.len(), 3);
        assert_eq!(annotations[0], Some(2));
        assert_eq!(annotations[2], Some(2));
        assert_eq!(annotations[1], Some(1));
        assert!(data[2].flag & legacy_flag::GP_DATA_ANNOTATIONS != 0);
        assert!(data[0].flag & legacy_flag::GP_DATA_ANNOTATIONS == 0);
    }

    #[test]
    fn material_toggles_and_lineart() {
        let frame = LegacyFrame {
            strokes: vec![stroke(2, 10), stroke(2, 10)],
            ..LegacyFrame::default()
        };
        let mut drawing = legacy_frame_to_drawing(&frame, &[]);
        drawing.material_indices = vec![0, 1];
        let flags = vec![
            Some(legacy_flag::GP_MATERIAL_STROKE_SHOW),
            Some(legacy_flag::GP_MATERIAL_FILL_SHOW),
        ];
        let mut reports = Vec::new();
        material_toggles_to_attributes(&mut drawing, &flags, "Obj", "L", 1, &mut reports);
        assert_eq!(drawing.hide_stroke, Some(vec![false, true]));
        assert_eq!(drawing.fill_ids, Some(vec![0, 1]));

        let legacy = LineartData { thickness_or_radius: 2000.0, ..LineartData::default() };
        let wrapped = lineart_wrap_v3(&legacy);
        assert!((wrapped.thickness_or_radius - 1.0).abs() < 1e-9);
        let back = lineart_unwrap_v3(&wrapped);
        // f32 factor 1/2000 is inexact: 2000 -> 1.0 -> 1999.99988,
        // so a 1e-6 absolute tolerance is unattainable upstream too.
        assert!((back.thickness_or_radius - 2000.0).abs() < 1e-3);
    }

    #[test]
    fn texture_matrix_identity_uv() {
        let m = legacy_stroke_to_texture_matrix([0.0, 0.0], 0.0, [1.0, 1.0]);
        assert_eq!(m, [[1.0, 0.0], [0.0, 1.0], [0.0, 0.0]]);
    }
}
