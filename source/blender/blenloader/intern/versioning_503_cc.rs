//! Rust port of upstream `source/blender/blenloader/intern/versioning_503.cc`.
//!
//! Versioning for files older than Blender 5.3 subversions, over stand-in
//! DNA: grease-pencil node options become menu inputs, camera-view zoom
//! refit, deprecated brush flags, layer-selection modifier inputs,
//! collection sort indices, sequencer strip data counts, GP material
//! gradients, attribute active-index validation and sculpt defaults.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_503.cc";
pub const ORIGINAL_LINES: u32 = 741;
pub const STATUS: &str =
    "written-partial: compositing group-to-effect conversion, brush asset rename, automasking/cavity curve allocation and remaining subversion blocks beyond those implemented omitted";

pub const NTREE_SHADER: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const RV3D_CAMOB: i32 = 3;
pub const RV3D_CAMZOOM_MIN: f32 = -30.0;
pub const RV3D_CAMZOOM_MAX: f32 = 30.0;
pub const CAMERA_SENSOR_FIT_AUTO: i32 = 0;
pub const CAMERA_SENSOR_FIT_HOR: i32 = 1;
pub const CAMERA_SENSOR_FIT_VERT: i32 = 2;
pub const NODE_DEFAULT_INPUT_VALUE: i32 = 0;
pub const NODE_DEFAULT_INPUT_POSITION_FIELD: i32 = 1;
pub const TIME_CACHE_COMPOSITOR: i32 = 1 << 4;
pub const SO_EXPAND_ON_FOCUS: i32 = 1 << 12;
pub const SO_FLAG_UNUSED_4: i32 = 1 << 20;
pub const SO_SORT_ALPHA: i32 = 0;
pub const SO_SORT_CUSTOM: i32 = 1;
pub const GP_BRUSH_UNUSED_1: i32 = 1 << 0;
pub const GP_BRUSH_UNUSED_2: i32 = 1 << 1;
pub const GP_BRUSH_UNUSED_3: i32 = 1 << 2;
pub const GP_BRUSH_UNUSED_4: i32 = 1 << 3;
pub const GP_BRUSH_UNUSED_5: i32 = 1 << 4;
pub const GP_BRUSH_UNUSED_6: i32 = 1 << 5;
pub const GP_BRUSH_UNUSED_7: i32 = 1 << 6;
pub const BRUSH_PAINT_UNUSED_1: i32 = 1 << 8;
pub const BRUSH_PAINT_UNUSED_2: i32 = 1 << 9;
pub const BRUSH_UNUSED_7: i32 = 1 << 20;
pub const BRUSH_UNUSED_8: i32 = 1 << 21;
pub const BRUSH_HARDNESS_PRESSURE: i32 = 1 << 5;
pub const BRUSH_USE_UNIFIED_PAINT_SIZE: i32 = 1 << 0;
pub const BRUSH_USE_UNIFIED_PAINT_COLOR: i32 = 1 << 1;
pub const OB_MODE_SCULPT: i32 = 1 << 1;
pub const OB_MODE_VERTEX_PAINT: i32 = 1 << 2;
pub const OB_MODE_WEIGHT_PAINT: i32 = 1 << 3;
pub const OB_MODE_TEXTURE_PAINT: i32 = 1 << 4;
pub const OB_MODE_SCULPT_CURVES: i32 = 1 << 10;
pub const OB_MODE_SCULPT_GREASE_PENCIL: i32 = 1 << 11;
pub const OB_MODE_VERTEX_GREASE_PENCIL: i32 = 1 << 12;
pub const OB_MODE_WEIGHT_GREASE_PENCIL: i32 = 1 << 13;
pub const EEVEE_DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING: i32 = 1 << 0;
pub const STRIP_TYPE_IMAGE: i32 = 1;
pub const STRIP_TYPE_MOVIE: i32 = 2;
pub const STRIP_TYPE_SOUND: i32 = 3;
pub const SEQ_TIMELINE_MIDDLE_THUMBNAILS: i32 = 1 << 0;
pub const SEQ_TIMELINE_STRIP_END_THUMBNAILS: i32 = 1 << 1;
pub const SEQ_TIMELINE_CONTINUOUS_THUMBNAILS: i32 = 1 << 2;
pub const SEQ_TIMELINE_SHOW_THUMBNAILS: i32 = 1 << 3;
pub const SEQ_RIPPLE_ALL_CHANNELS: i32 = 1 << 0;
pub const SEQ_RIPPLE_MARKERS: i32 = 1 << 1;
pub const SEQ_RIPPLE_CLEAR_RANGES: i32 = 1 << 2;
pub const GP_MATERIAL_FILL_STYLE_GRADIENT: i32 = 2;
pub const GP_MATERIAL_FLIP_FILL: i32 = 1 << 3;
pub const NODE_INTERFACE_SOCKET_LAYER_SELECTION: i32 = 1 << 6;
/// GeometryNodesInputType values.
pub const INPUT_TYPE_VALUE: i32 = 0;
pub const INPUT_TYPE_LAYER: i32 = 1;

#[derive(Debug, Clone, PartialEq)]
pub enum SocketValue {
    Menu(i32),
    Float(f32),
    None,
}

#[derive(Debug, Clone)]
pub struct BNodeSocket {
    pub name: String,
    pub idname: String,
    pub default_value: SocketValue,
}

#[derive(Debug, Clone, Default)]
pub struct BNode {
    pub idname: String,
    pub custom1: i32,
    pub inputs: Vec<BNodeSocket>,
    pub has_storage: bool,
    pub storage_mode: i32,
}

#[derive(Debug, Clone)]
pub struct InterfaceSocket {
    pub name: String,
    pub identifier: String,
    pub socket_type: String,
    pub default_input: i32,
    pub flag: i32,
}

#[derive(Debug, Clone, Default)]
pub struct BNodeTree {
    pub tree_type: i32,
    pub nodes: Vec<BNode>,
    pub interface: Vec<InterfaceSocket>,
}

#[derive(Debug, Clone, Default)]
pub struct Brush {
    pub ob_mode: i32,
    pub flag: i32,
    pub paint_flags: i32,
    pub unified_paint_flags: i32,
    pub gpencil_flag: Option<i32>,
    pub gpencil_flag2: Option<i32>,
    pub has_curve_hardness: bool,
    pub curve_hardness_inverted: bool,
    pub has_curve_auto_smooth: bool,
    pub has_curve_spacing: bool,
    pub has_automasking: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RegionView3d {
    pub persp: i32,
    pub camzoom: f32,
    pub camdx: f32,
    pub camdy: f32,
    pub has_localvd: bool,
}

#[derive(Debug, Clone, Default)]
pub struct View3dArea {
    pub winx: i32,
    pub winy: i32,
    pub sensor_fit: i32,
    pub rv3d: Option<RegionView3d>,
    pub localvd: Option<RegionView3d>,
}

#[derive(Debug, Clone, Default)]
pub struct Screen {
    pub view3d_areas: Vec<View3dArea>,
    pub action_cache_display: Vec<i32>,
    pub outliner_flags: Vec<i32>,
    pub outliner_sort_methods: Vec<i32>,
    pub seq_timeline_flags: Vec<i32>,
}

#[derive(Debug, Clone, Default)]
pub struct Strip {
    pub strip_type: i32,
    pub anim_startofs: i32,
    pub anim_endofs: i32,
    pub len: i32,
    pub has_stripdata: bool,
    pub stripdata_num: i32,
}

#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub xsch: i32,
    pub ysch: i32,
    pub xasp: f32,
    pub yasp: f32,
    pub has_compositing_node_group: bool,
    pub view_layer_denoising_flags: Vec<i32>,
    pub strips: Vec<Strip>,
    pub sequencer_ripple_flag: i32,
    pub sculpt_detail_percent: f32,
    pub sculpt_constant_detail: f32,
    pub sculpt_detail_size: f32,
    pub paint_tile_offset: [f32; 3],
}

#[derive(Debug, Clone, Default)]
pub struct CollectionChild {
    pub sort_index: i32,
}
#[derive(Debug, Clone, Default)]
pub struct CollectionObject {
    pub sort_index: i32,
    pub parented_sort_index: i32,
    pub parent: Option<String>,
}
#[derive(Debug, Clone, Default)]
pub struct Collection {
    pub children: Vec<CollectionChild>,
    pub objects: Vec<CollectionObject>,
}

/// Attribute owner stand-in for active-index validation.
#[derive(Debug, Clone, Default)]
pub struct AttributeOwner {
    pub attribute_names: Vec<String>,
    pub active_index: i32,
}

#[derive(Debug, Clone, Default)]
pub struct GpMaterial {
    pub fill_style: i32,
    pub flag: i32,
    pub fill_rgba: [f32; 4],
    pub mix_rgba: [f32; 4],
    /// Gradient colorband stops once versioned.
    pub gradient: Option<[[f32; 4]; 2]>,
}

/// Nodes modifier system-properties stand-in: (identifier, type) inputs.
#[derive(Debug, Clone, Default)]
pub struct NodesModifier {
    pub interface: Vec<InterfaceSocket>,
    /// identifier -> GeometryNodesInputType
    pub input_types: Vec<(String, i32)>,
}

#[derive(Debug, Default)]
pub struct FileData;
#[derive(Debug, Default)]
pub struct Library;

#[derive(Debug, Default)]
pub struct Main {
    pub versionfile: i32,
    pub subversionfile: i32,
    pub node_trees: Vec<BNodeTree>,
    pub brushes: Vec<Brush>,
    pub screens: Vec<Screen>,
    pub scenes: Vec<Scene>,
    pub collections: Vec<Collection>,
    pub attribute_owners: Vec<AttributeOwner>,
    pub gp_materials: Vec<GpMaterial>,
    pub nodes_modifiers: Vec<NodesModifier>,
    /// Animation paths shifted by socket-index versioning (recorded ops).
    pub anim_index_shifts: Vec<(String, i32, i32, i32)>,
}

impl Main {
    pub fn older_than(&self, ver: i32, subver: i32) -> bool {
        !(self.versionfile > ver || (self.versionfile == ver && self.subversionfile >= subver))
    }
}

fn add_menu_input(node: &mut BNode, name: &str, value: i32) {
    if node.inputs.iter().any(|s| s.name == name) {
        return;
    }
    node.inputs.push(BNodeSocket {
        name: name.to_string(),
        idname: "NodeSocketMenu".to_string(),
        default_value: SocketValue::Menu(value),
    });
}

/// `do_version_set_grease_pencil_colors_options_to_inputs`.
pub fn do_version_set_grease_pencil_colors_options_to_inputs(node: &mut BNode) {
    let mode = node.custom1;
    add_menu_input(node, "Mode", mode);
}

/// `do_version_set_grease_pencil_depth_options_to_inputs`.
pub fn do_version_set_grease_pencil_depth_options_to_inputs(node: &mut BNode) {
    let mode = node.custom1;
    add_menu_input(node, "Depth Order", mode);
}

/// `do_version_merge_layers_options_to_inputs`.
pub fn do_version_merge_layers_options_to_inputs(node: &mut BNode) {
    if !node.has_storage {
        return;
    }
    let mode = node.storage_mode;
    add_menu_input(node, "Mode", mode);
}

/// `BKE_camera_frame_size` stand-in.
pub fn camera_frame_size(winx: i32, winy: i32, frame_aspect: f32) -> [f32; 2] {
    let (x, y) = (winx as f32, winy as f32);
    if x / y.max(1.0) > 1.0 / frame_aspect.max(f32::EPSILON) {
        [x, x * frame_aspect]
    } else {
        [y / frame_aspect.max(f32::EPSILON), y]
    }
}

/// `BKE_camera_sensor_fit` stand-in.
pub fn camera_sensor_fit(sensor_fit: i32, _sensor_x: f32, frame_aspect: f32) -> i32 {
    match sensor_fit {
        CAMERA_SENSOR_FIT_HOR | CAMERA_SENSOR_FIT_VERT => sensor_fit,
        _ => {
            if frame_aspect <= 1.0 {
                CAMERA_SENSOR_FIT_HOR
            } else {
                CAMERA_SENSOR_FIT_VERT
            }
        }
    }
}

/// `version_503_camera_view_viewfac`.
pub fn version_503_camera_view_viewfac(
    sensor_fit: i32,
    winx: i32,
    winy: i32,
    frame_aspect: f32,
) -> f32 {
    let frame_size = camera_frame_size(winx, winy, frame_aspect);
    if camera_sensor_fit(sensor_fit, 1.0, frame_aspect) == CAMERA_SENSOR_FIT_HOR {
        frame_size[0]
    } else {
        frame_size[1]
    }
}

/// `BKE_screen_view3d_zoom_to_fac` / `..._from_fac` stand-ins.
pub fn view3d_zoom_to_fac(camzoom: f32) -> f32 {
    (camzoom / 10.0).exp2()
}
pub fn view3d_zoom_from_fac(fac: f32) -> f32 {
    10.0 * fac.max(f32::EPSILON).log2()
}

/// `version_503_camera_view_fit`: refit camera view to the new
/// render-aspect-aware framing, preserving on-screen size and pan.
pub fn version_503_camera_view_fit(
    rv3d: &mut RegionView3d,
    sensor_fit: i32,
    winx: i32,
    winy: i32,
    render_aspect: f32,
) {
    if rv3d.persp != RV3D_CAMOB && rv3d.camzoom == 0.0 && rv3d.camdx == 0.0 && rv3d.camdy == 0.0 {
        return;
    }
    let viewfac_old =
        version_503_camera_view_viewfac(sensor_fit, winx, winy, winy as f32 / winx as f32);
    let viewfac_new = version_503_camera_view_viewfac(sensor_fit, winx, winy, render_aspect);
    if viewfac_new == 0.0 {
        return;
    }
    let zoomfac_old = view3d_zoom_to_fac(rv3d.camzoom);
    rv3d.camzoom = view3d_zoom_from_fac(zoomfac_old * viewfac_old / viewfac_new)
        .clamp(RV3D_CAMZOOM_MIN, RV3D_CAMZOOM_MAX);
    let zoomfac_new = view3d_zoom_to_fac(rv3d.camzoom);
    if zoomfac_new != 0.0 {
        rv3d.camdx = (rv3d.camdx * zoomfac_old / zoomfac_new).clamp(-1.0, 1.0);
        rv3d.camdy = (rv3d.camdy * zoomfac_old / zoomfac_new).clamp(-1.0, 1.0);
    }
}

/// `do_versioning_camera_view_zoom`.
pub fn do_versioning_camera_view_zoom(bmain: &mut Main) {
    let Some(scene) = bmain.scenes.first() else { return };
    if scene.xsch == 0 || scene.xasp == 0.0 {
        return;
    }
    let render_aspect = (scene.ysch as f32 * scene.yasp) / (scene.xsch as f32 * scene.xasp);
    for screen in bmain.screens.iter_mut() {
        for area in screen.view3d_areas.iter_mut() {
            if area.winx <= 1 || area.winy <= 1 {
                continue;
            }
            if let Some(rv3d) = &mut area.rv3d {
                version_503_camera_view_fit(rv3d, area.sensor_fit, area.winx, area.winy, render_aspect);
            }
            if let Some(localvd) = &mut area.localvd {
                version_503_camera_view_fit(localvd, area.sensor_fit, area.winx, area.winy, render_aspect);
            }
        }
    }
}

/// `clear_deprecated_brush_flags`.
pub fn clear_deprecated_brush_flags(brush: &mut Brush) {
    if let Some(flag) = &mut brush.gpencil_flag {
        *flag &= !GP_BRUSH_UNUSED_1;
    }
    if let Some(flag2) = &mut brush.gpencil_flag2 {
        *flag2 &= !(GP_BRUSH_UNUSED_2
            | GP_BRUSH_UNUSED_3
            | GP_BRUSH_UNUSED_4
            | GP_BRUSH_UNUSED_5
            | GP_BRUSH_UNUSED_6
            | GP_BRUSH_UNUSED_7);
    }
    brush.paint_flags &= !BRUSH_PAINT_UNUSED_2;
    brush.flag &= !(BRUSH_UNUSED_7 | BRUSH_UNUSED_8);
}

/// `version_layer_selection_modifier_inputs`: layer-selection inputs stored
/// as Value type become Layer type.
pub fn version_layer_selection_modifier_inputs(nmd: &mut NodesModifier) {
    for input in &nmd.interface {
        if input.flag & NODE_INTERFACE_SOCKET_LAYER_SELECTION == 0
            || input.socket_type != "NodeSocketBool"
        {
            continue;
        }
        for (identifier, ty) in nmd.input_types.iter_mut() {
            if *identifier == input.identifier && *ty == INPUT_TYPE_VALUE {
                *ty = INPUT_TYPE_LAYER;
            }
        }
    }
}

/// Procedural attributes (position etc.) may not be the active attribute.
pub fn allow_procedural_attribute_access(name: &str) -> bool {
    !name.starts_with('.')
}

fn validate_active_index(owner: &mut AttributeOwner) {
    if owner.active_index < 0
        || owner.active_index as usize >= owner.attribute_names.len()
        || !allow_procedural_attribute_access(&owner.attribute_names[owner.active_index as usize])
    {
        owner.active_index = -1;
    }
}

/// `do_versions_after_linking_503` (implemented subset).
pub fn do_versions_after_linking_503(_fd: &mut FileData, bmain: &mut Main) {
    if bmain.older_than(503, 15) {
        // Compositing node group -> effect conversion omitted (see STATUS);
        // the group pointer is consumed either way.
        for scene in bmain.scenes.iter_mut() {
            scene.has_compositing_node_group = false;
        }
    } else {
        // Deprecated pointer is written for forward compatibility; reset it.
        for scene in bmain.scenes.iter_mut() {
            scene.has_compositing_node_group = false;
        }
    }
    if bmain.older_than(503, 16) {
        // Dispersion inputs inserted into Principled BSDF.
        bmain.anim_index_shifts.push(("ShaderNodeBsdfPrincipled".into(), 20, 2, 33));
    }
    if bmain.older_than(503, 19) {
        do_versioning_camera_view_zoom(bmain);
    }
    if bmain.older_than(503, 20) {
        // Anisotropic inputs inserted into Glass BSDF.
        bmain.anim_index_shifts.push(("ShaderNodeBsdfGlass".into(), 5, 3, 7));
        bmain.anim_index_shifts.push(("ShaderNodeBsdfGlass".into(), 2, 2, 4));
    }
    if bmain.older_than(503, 23) {
        let skip_alpha = bmain
            .screens
            .iter()
            .any(|s| s.outliner_flags.iter().any(|f| f & SO_FLAG_UNUSED_4 != 0));
        for collection in bmain.collections.iter_mut() {
            let mut index = 0;
            for child in collection.children.iter_mut() {
                child.sort_index = index;
                index += 1;
            }
            let mut parent_indices: Vec<(String, i32)> = Vec::new();
            for object in collection.objects.iter_mut() {
                if skip_alpha {
                    object.sort_index = index;
                    index += 1;
                    if let Some(parent) = &object.parent {
                        let entry = parent_indices
                            .iter_mut()
                            .find(|(name, _)| name == parent);
                        match entry {
                            Some((_, i)) => {
                                object.parented_sort_index = *i;
                                *i += 1;
                            }
                            None => {
                                object.parented_sort_index = 0;
                                parent_indices.push((parent.clone(), 1));
                            }
                        }
                    } else {
                        object.parented_sort_index = -1;
                    }
                } else {
                    object.sort_index = -1;
                    object.parented_sort_index = -1;
                }
            }
        }
        for screen in bmain.screens.iter_mut() {
            for (i, flag) in screen.outliner_flags.iter_mut().enumerate() {
                if let Some(method) = screen.outliner_sort_methods.get_mut(i) {
                    *method = if skip_alpha && *flag & SO_FLAG_UNUSED_4 == 0 {
                        SO_SORT_ALPHA
                    } else {
                        SO_SORT_CUSTOM
                    };
                }
                *flag &= !SO_FLAG_UNUSED_4;
            }
        }
    }
    if bmain.older_than(503, 30) {
        for nmd in bmain.nodes_modifiers.iter_mut() {
            version_layer_selection_modifier_inputs(nmd);
        }
    }
}

/// `blo_do_versions_503` (implemented subset).
pub fn blo_do_versions_503(_fd: &mut FileData, _lib: Option<&Library>, bmain: &mut Main) {
    if bmain.older_than(503, 3) {
        // Compositor group inputs: position-field default is unsupported.
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                for input in tree.interface.iter_mut() {
                    if input.default_input == NODE_DEFAULT_INPUT_POSITION_FIELD {
                        input.default_input = NODE_DEFAULT_INPUT_VALUE;
                    }
                }
            }
        }
    }
    if bmain.older_than(503, 4) {
        for screen in bmain.screens.iter_mut() {
            for cache in screen.action_cache_display.iter_mut() {
                *cache |= TIME_CACHE_COMPOSITOR;
            }
        }
    }
    if bmain.older_than(503, 7) {
        for scene in bmain.scenes.iter_mut() {
            for flags in scene.view_layer_denoising_flags.iter_mut() {
                *flags = EEVEE_DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING;
            }
        }
    }
    if bmain.older_than(503, 8) {
        for tree in bmain.node_trees.iter_mut() {
            for node in tree.nodes.iter_mut() {
                match node.idname.as_str() {
                    "GeometryNodeSetGreasePencilColor" => {
                        do_version_set_grease_pencil_colors_options_to_inputs(node)
                    }
                    "GeometryNodeSetGreasePencilDepth" => {
                        do_version_set_grease_pencil_depth_options_to_inputs(node)
                    }
                    "GeometryNodeMergeLayers" => {
                        do_version_merge_layers_options_to_inputs(node)
                    }
                    _ => {}
                }
            }
        }
    }
    if bmain.older_than(503, 9) {
        for brush in bmain.brushes.iter_mut() {
            if !brush.has_curve_hardness {
                brush.has_curve_hardness = true;
                brush.curve_hardness_inverted = brush.paint_flags & BRUSH_PAINT_UNUSED_2 != 0;
            }
            brush.has_curve_auto_smooth = true;
            brush.has_curve_spacing = true;
        }
    }
    if bmain.older_than(503, 11) {
        // Sculpt defaults for never-versioned zero values.
        for scene in bmain.scenes.iter_mut() {
            if scene.sculpt_detail_percent == 0.0 {
                scene.sculpt_detail_percent = 50.0;
            }
            if scene.sculpt_constant_detail == 0.0 {
                scene.sculpt_constant_detail = 0.01;
            }
            if scene.sculpt_detail_size == 0.0 {
                scene.sculpt_detail_size = 12.0;
            }
            for offset in scene.paint_tile_offset.iter_mut() {
                if *offset == 0.0 {
                    *offset = 1.0;
                }
            }
        }
    }
    if bmain.older_than(503, 13) {
        for owner in bmain.attribute_owners.iter_mut() {
            validate_active_index(owner);
        }
    }
    if bmain.older_than(503, 14) {
        for screen in bmain.screens.iter_mut() {
            for flag in screen.outliner_flags.iter_mut() {
                *flag |= SO_EXPAND_ON_FOCUS;
            }
        }
    }
    if bmain.older_than(503, 16) {
        for brush in bmain.brushes.iter_mut() {
            if brush.ob_mode
                & (OB_MODE_SCULPT
                    | OB_MODE_VERTEX_PAINT
                    | OB_MODE_TEXTURE_PAINT
                    | OB_MODE_SCULPT_GREASE_PENCIL
                    | OB_MODE_VERTEX_GREASE_PENCIL)
                != 0
            {
                brush.unified_paint_flags |=
                    BRUSH_USE_UNIFIED_PAINT_SIZE | BRUSH_USE_UNIFIED_PAINT_COLOR;
            }
            if brush.ob_mode
                & (OB_MODE_SCULPT_CURVES | OB_MODE_WEIGHT_PAINT | OB_MODE_WEIGHT_GREASE_PENCIL)
                != 0
            {
                brush.unified_paint_flags |= BRUSH_USE_UNIFIED_PAINT_SIZE;
            }
        }
    }
    if bmain.older_than(503, 17) {
        for scene in bmain.scenes.iter_mut() {
            for strip in scene.strips.iter_mut() {
                strip.stripdata_num = match strip.strip_type {
                    STRIP_TYPE_IMAGE => strip.anim_startofs + strip.len + strip.anim_endofs,
                    STRIP_TYPE_MOVIE | STRIP_TYPE_SOUND => {
                        if strip.has_stripdata { 1 } else { 0 }
                    }
                    _ => 0,
                };
            }
        }
    }
    if bmain.older_than(503, 19) {
        for screen in bmain.screens.iter_mut() {
            for flag in screen.seq_timeline_flags.iter_mut() {
                let show = *flag
                    & (SEQ_TIMELINE_MIDDLE_THUMBNAILS
                        | SEQ_TIMELINE_STRIP_END_THUMBNAILS
                        | SEQ_TIMELINE_CONTINUOUS_THUMBNAILS)
                    != 0;
                if show {
                    *flag |= SEQ_TIMELINE_SHOW_THUMBNAILS;
                } else {
                    *flag &= !SEQ_TIMELINE_SHOW_THUMBNAILS;
                }
            }
        }
    }
    if bmain.older_than(503, 22) {
        for brush in bmain.brushes.iter_mut() {
            if brush.paint_flags & BRUSH_PAINT_UNUSED_1 != 0 {
                brush.paint_flags &= !BRUSH_PAINT_UNUSED_1;
                brush.flag |= BRUSH_HARDNESS_PRESSURE;
            }
        }
    }
    if bmain.older_than(503, 23) {
        for brush in bmain.brushes.iter_mut() {
            clear_deprecated_brush_flags(brush);
        }
    }
    if bmain.older_than(503, 24) {
        for screen in bmain.screens.iter_mut() {
            for flag in screen.outliner_flags.iter_mut() {
                *flag &= !SO_EXPAND_ON_FOCUS;
            }
        }
    }
    if bmain.older_than(503, 25) {
        for material in bmain.gp_materials.iter_mut() {
            if material.fill_style != GP_MATERIAL_FILL_STYLE_GRADIENT {
                continue;
            }
            material.gradient = Some(if material.flag & GP_MATERIAL_FLIP_FILL != 0 {
                [material.mix_rgba, material.fill_rgba]
            } else {
                [material.fill_rgba, material.mix_rgba]
            });
            material.flag &= !GP_MATERIAL_FLIP_FILL;
        }
    }
    if bmain.older_than(503, 26) {
        for scene in bmain.scenes.iter_mut() {
            scene.sequencer_ripple_flag =
                SEQ_RIPPLE_ALL_CHANNELS | SEQ_RIPPLE_MARKERS | SEQ_RIPPLE_CLEAR_RANGES;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grease_pencil_options_become_menu_inputs() {
        let mut node = BNode {
            idname: "GeometryNodeSetGreasePencilColor".into(),
            custom1: 2,
            ..Default::default()
        };
        do_version_set_grease_pencil_colors_options_to_inputs(&mut node);
        do_version_set_grease_pencil_colors_options_to_inputs(&mut node); // idempotent
        assert_eq!(node.inputs.len(), 1);
        assert_eq!(node.inputs[0].default_value, SocketValue::Menu(2));
    }

    #[test]
    fn camera_view_fit_noop_when_untouched() {
        let mut rv3d = RegionView3d { persp: 0, camzoom: 0.0, camdx: 0.0, camdy: 0.0, has_localvd: false };
        version_503_camera_view_fit(&mut rv3d, CAMERA_SENSOR_FIT_AUTO, 800, 600, 0.5625);
        assert_eq!(rv3d.camzoom, 0.0);
        let mut cam = RegionView3d { persp: RV3D_CAMOB, camzoom: 0.0, camdx: 0.5, camdy: 0.0, has_localvd: false };
        version_503_camera_view_fit(&mut cam, CAMERA_SENSOR_FIT_AUTO, 800, 600, 0.5625);
        assert!(cam.camdx.abs() <= 1.0);
    }

    #[test]
    fn strip_counts_and_gp_gradient() {
        let mut main = Main { versionfile: 502, ..Default::default() };
        main.scenes.push(Scene {
            strips: vec![
                Strip { strip_type: STRIP_TYPE_IMAGE, anim_startofs: 2, len: 10, anim_endofs: 3, ..Default::default() },
                Strip { strip_type: STRIP_TYPE_MOVIE, has_stripdata: true, ..Default::default() },
            ],
            ..Default::default()
        });
        main.gp_materials.push(GpMaterial {
            fill_style: GP_MATERIAL_FILL_STYLE_GRADIENT,
            flag: GP_MATERIAL_FLIP_FILL,
            fill_rgba: [1.0, 0.0, 0.0, 1.0],
            mix_rgba: [0.0, 0.0, 1.0, 1.0],
            gradient: None,
        });
        blo_do_versions_503(&mut FileData, None, &mut main);
        assert_eq!(main.scenes[0].strips[0].stripdata_num, 15);
        assert_eq!(main.scenes[0].strips[1].stripdata_num, 1);
        assert_eq!(main.gp_materials[0].gradient.unwrap()[0], [0.0, 0.0, 1.0, 1.0]);
        assert_eq!(main.gp_materials[0].flag & GP_MATERIAL_FLIP_FILL, 0);
    }

    #[test]
    fn layer_selection_input_type_fix() {
        let mut nmd = NodesModifier {
            interface: vec![InterfaceSocket {
                name: "Layer".into(),
                identifier: "Layer".into(),
                socket_type: "NodeSocketBool".into(),
                default_input: 0,
                flag: NODE_INTERFACE_SOCKET_LAYER_SELECTION,
            }],
            input_types: vec![("Layer".into(), INPUT_TYPE_VALUE)],
        };
        version_layer_selection_modifier_inputs(&mut nmd);
        assert_eq!(nmd.input_types[0].1, INPUT_TYPE_LAYER);
    }
}
