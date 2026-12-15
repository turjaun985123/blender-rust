//! Node drawing support: button-callback assignment per legacy node type,
//! standard socket colours and widget choice, resize hit-testing, link
//! bezier geometry, link draw configuration and GPU batch bookkeeping.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/drawnode.cc";
pub const ORIGINAL_LINES: u32 = 2623;
pub const STATUS: &str =
    "written-partial: GPU batch submission and layout drawing modelled as plans/parameters; geometry and tables complete";

/// DNA `eNodeSocketDatatype` ids.
pub mod sock {
    pub const CUSTOM: i16 = -1;
    pub const FLOAT: i16 = 0;
    pub const VECTOR: i16 = 1;
    pub const RGBA: i16 = 2;
    pub const SHADER: i16 = 3;
    pub const BOOLEAN: i16 = 4;
    pub const INT: i16 = 6;
    pub const STRING: i16 = 7;
    pub const OBJECT: i16 = 8;
    pub const IMAGE: i16 = 9;
    pub const GEOMETRY: i16 = 10;
    pub const COLLECTION: i16 = 11;
    pub const TEXTURE: i16 = 12;
    pub const MATERIAL: i16 = 13;
    pub const ROTATION: i16 = 14;
    pub const MENU: i16 = 15;
    pub const MATRIX: i16 = 16;
    pub const BUNDLE: i16 = 17;
    pub const CLOSURE: i16 = 18;
    pub const FONT: i16 = 19;
    pub const SCENE: i16 = 20;
    pub const TEXT_ID: i16 = 21;
    pub const MASK: i16 = 22;
    pub const SOUND: i16 = 23;
    pub const INT_VECTOR: i16 = 24;
    pub const DYNAMIC: i16 = 25;
}

pub const SOCK_IN: i16 = 1 << 0;
pub const SOCK_OUT: i16 = 1 << 1;
pub const NTREE_SHADER: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_TEXTURE: i32 = 2;
pub const NTREE_GEOMETRY: i32 = 3;

pub const NODE_LINK_RESOL: usize = 24;
pub const LINK_RESOL: usize = 24;
pub const LINK_WIDTH: f32 = 2.5;
pub const NODELINK_GROUP_SIZE: usize = 256;
pub const MAX_SOCKET_PARAMETERS: usize = 4;
pub const MAX_SOCKET_INSTANCE: usize = 32;

/// Standard socket colours indexed by datatype id (index 5 is unused).
pub const STD_SOCKET_COLORS: [[f32; 4]; 26] = [
    [0.63, 0.63, 0.63, 1.0],
    [0.39, 0.39, 0.78, 1.0],
    [0.78, 0.78, 0.16, 1.0],
    [0.39, 0.78, 0.39, 1.0],
    [0.80, 0.65, 0.84, 1.0],
    [0.0, 0.0, 0.0, 0.0],
    [0.35, 0.55, 0.36, 1.0],
    [0.44, 0.70, 1.00, 1.0],
    [0.93, 0.62, 0.36, 1.0],
    [0.39, 0.22, 0.39, 1.0],
    [0.00, 0.84, 0.64, 1.0],
    [0.96, 0.96, 0.96, 1.0],
    [0.62, 0.31, 0.64, 1.0],
    [0.92, 0.46, 0.51, 1.0],
    [0.65, 0.39, 0.78, 1.0],
    [0.40, 0.40, 0.40, 1.0],
    [0.72, 0.20, 0.52, 1.0],
    [0.30, 0.50, 0.50, 1.0],
    [0.49, 0.49, 0.23, 1.0],
    [0.39, 0.34, 0.26, 1.0],
    [0.0, 0.0, 0.0, 1.0],
    [0.0, 0.0, 0.0, 1.0],
    [0.0, 0.0, 0.0, 1.0],
    [0.39, 0.34, 0.26, 1.0],
    [0.36, 0.47, 0.61, 1.0],
    [0.2, 0.2, 0.2, 1.0],
];

pub const VIRTUAL_SOCKET_COLOR: [f32; 4] = [0.2, 0.2, 0.2, 1.0];
pub const UNDEFINED_SOCKET_COLOR: [f32; 4] = [1.0, 0.0, 0.0, 1.0];

pub fn std_node_socket_colors_get(socket_type: i16) -> Option<[f32; 4]> {
    if socket_type < 0 {
        return None;
    }
    STD_SOCKET_COLORS.get(socket_type as usize).copied()
}

/// Colour for a socket type idname lookup result; unknown/custom is clear.
pub fn ed_node_type_draw_color(found_type: Option<i16>) -> [f32; 4] {
    match found_type {
        None => [0.0; 4],
        Some(t) if t == sock::CUSTOM => [0.0; 4],
        Some(t) => std_node_socket_colors_get(t).unwrap_or([0.0; 4]),
    }
}

/// Sample colour shared with curve-mapping widgets; `None` clears it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SampleColor(pub Option<[f32; 4]>);
impl SampleColor {
    pub fn set(&mut self, color: Option<[f32; 4]>) {
        self.0 = color;
    }
    pub fn draw_sample(&self) -> bool {
        self.0.is_some()
    }
    pub fn sample_rgb(&self) -> Option<[f32; 3]> {
        self.0.map(|c| [c[0], c[1], c[2]])
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonCallback {
    None,
    MixRgb,
    Time,
    ColorRamp,
    CurveVec,
    CurveFloat,
    CurveCol,
    Normal,
    Texture,
    Math,
    CombSepColor,
    Group,
    FrameEx,
    ShaderTexImage,
    ShaderTexImageEx,
    ShaderTexEnvironment,
    ShaderTexEnvironmentEx,
    Displacement,
    Glossy,
    OutputShader,
    Scatter,
    CompositImage,
    CompositImageEx,
    HueCorrect,
    CompositCombSepColor,
    CryptomatteLegacy,
    CryptomatteLegacyEx,
    Cryptomatte,
    TextureBricks,
    TextureProc,
    TextureImage,
    TextureImageEx,
    TextureOutput,
    TextureCombSepColor,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NodeTypeDraw {
    pub draw_buttons: ButtonCallback,
    pub draw_buttons_ex: ButtonCallback,
}
impl Default for ButtonCallback {
    fn default() -> Self {
        ButtonCallback::None
    }
}

/// Legacy type ids are matched by name here; the assignment tables mirror
/// the common/shader/compositor/texture switches.
pub fn node_common_set_butfunc(legacy_name: &str) -> NodeTypeDraw {
    match legacy_name {
        "NODE_GROUP" => NodeTypeDraw {
            draw_buttons: ButtonCallback::Group,
            ..Default::default()
        },
        "NODE_FRAME" => NodeTypeDraw {
            draw_buttons_ex: ButtonCallback::FrameEx,
            ..Default::default()
        },
        _ => NodeTypeDraw::default(),
    }
}

pub fn node_shader_set_butfunc(legacy_name: &str) -> NodeTypeDraw {
    let (buttons, ex) = match legacy_name {
        "SH_NODE_NORMAL" => (ButtonCallback::Normal, ButtonCallback::None),
        "SH_NODE_CURVE_VEC" => (ButtonCallback::CurveVec, ButtonCallback::None),
        "SH_NODE_CURVE_RGB" => (ButtonCallback::CurveCol, ButtonCallback::None),
        "SH_NODE_CURVE_FLOAT" => (ButtonCallback::CurveFloat, ButtonCallback::None),
        "SH_NODE_MIX_RGB_LEGACY" => (ButtonCallback::MixRgb, ButtonCallback::None),
        "SH_NODE_VALTORGB" => (ButtonCallback::ColorRamp, ButtonCallback::None),
        "SH_NODE_MATH" => (ButtonCallback::Math, ButtonCallback::None),
        "SH_NODE_COMBINE_COLOR" | "SH_NODE_SEPARATE_COLOR" => {
            (ButtonCallback::CombSepColor, ButtonCallback::None)
        }
        "SH_NODE_TEX_IMAGE" => {
            (ButtonCallback::ShaderTexImage, ButtonCallback::ShaderTexImageEx)
        }
        "SH_NODE_TEX_ENVIRONMENT" => (
            ButtonCallback::ShaderTexEnvironment,
            ButtonCallback::ShaderTexEnvironmentEx,
        ),
        "SH_NODE_DISPLACEMENT" | "SH_NODE_VECTOR_DISPLACEMENT" => {
            (ButtonCallback::Displacement, ButtonCallback::None)
        }
        "SH_NODE_BSDF_REFRACTION" => (ButtonCallback::Glossy, ButtonCallback::None),
        "SH_NODE_OUTPUT_MATERIAL" | "SH_NODE_OUTPUT_LIGHT" | "SH_NODE_OUTPUT_WORLD" => {
            (ButtonCallback::OutputShader, ButtonCallback::None)
        }
        "SH_NODE_VOLUME_SCATTER" => (ButtonCallback::Scatter, ButtonCallback::None),
        _ => (ButtonCallback::None, ButtonCallback::None),
    };
    NodeTypeDraw { draw_buttons: buttons, draw_buttons_ex: ex }
}

pub fn node_composit_set_butfunc(legacy_name: &str) -> NodeTypeDraw {
    let (buttons, ex) = match legacy_name {
        "CMP_NODE_IMAGE" => (ButtonCallback::CompositImage, ButtonCallback::CompositImageEx),
        "CMP_NODE_NORMAL" => (ButtonCallback::Normal, ButtonCallback::None),
        "CMP_NODE_CURVE_RGB" => (ButtonCallback::CurveCol, ButtonCallback::None),
        "CMP_NODE_TIME" => (ButtonCallback::Time, ButtonCallback::None),
        "CMP_NODE_HUECORRECT" => (ButtonCallback::HueCorrect, ButtonCallback::None),
        "CMP_NODE_COMBINE_COLOR" | "CMP_NODE_SEPARATE_COLOR" => {
            (ButtonCallback::CompositCombSepColor, ButtonCallback::None)
        }
        "CMP_NODE_CRYPTOMATTE" => (ButtonCallback::Cryptomatte, ButtonCallback::None),
        "CMP_NODE_CRYPTOMATTE_LEGACY" => (
            ButtonCallback::CryptomatteLegacy,
            ButtonCallback::CryptomatteLegacyEx,
        ),
        _ => (ButtonCallback::None, ButtonCallback::None),
    };
    NodeTypeDraw { draw_buttons: buttons, draw_buttons_ex: ex }
}

/// Procedural texture nodes occupy a contiguous legacy id range.
pub fn node_texture_set_butfunc(
    legacy_name: &str,
    legacy_id: i32,
    proc_range: std::ops::Range<i32>,
) -> NodeTypeDraw {
    if proc_range.contains(&legacy_id) {
        return NodeTypeDraw {
            draw_buttons: ButtonCallback::TextureProc,
            ..Default::default()
        };
    }
    let (buttons, ex) = match legacy_name {
        "TEX_NODE_MATH" => (ButtonCallback::Math, ButtonCallback::None),
        "TEX_NODE_MIX_RGB" => (ButtonCallback::MixRgb, ButtonCallback::None),
        "TEX_NODE_VALTORGB" => (ButtonCallback::ColorRamp, ButtonCallback::None),
        "TEX_NODE_CURVE_RGB" => (ButtonCallback::CurveCol, ButtonCallback::None),
        "TEX_NODE_CURVE_TIME" => (ButtonCallback::Time, ButtonCallback::None),
        "TEX_NODE_TEXTURE" => (ButtonCallback::Texture, ButtonCallback::None),
        "TEX_NODE_BRICKS" => (ButtonCallback::TextureBricks, ButtonCallback::None),
        "TEX_NODE_IMAGE" => (ButtonCallback::TextureImage, ButtonCallback::TextureImageEx),
        "TEX_NODE_OUTPUT" => (ButtonCallback::TextureOutput, ButtonCallback::None),
        "TEX_NODE_COMBINE_COLOR" | "TEX_NODE_SEPARATE_COLOR" => {
            (ButtonCallback::TextureCombSepColor, ButtonCallback::None)
        }
        _ => (ButtonCallback::None, ButtonCallback::None),
    };
    NodeTypeDraw { draw_buttons: buttons, draw_buttons_ex: ex }
}

/// Property rows a button callback draws, for the simple callbacks.
pub fn button_callback_properties(
    callback: ButtonCallback,
    tree_type: i32,
) -> Vec<&'static str> {
    match callback {
        ButtonCallback::MixRgb => {
            let mut rows = vec!["blend_type"];
            if tree_type == NTREE_COMPOSIT || tree_type == NTREE_TEXTURE {
                rows.push("use_alpha");
            }
            rows.push("use_clamp");
            rows
        }
        ButtonCallback::Math => vec!["operation", "use_clamp"],
        ButtonCallback::CombSepColor | ButtonCallback::TextureCombSepColor => vec!["mode"],
        ButtonCallback::FrameEx => vec!["label_size", "shrink", "text"],
        ButtonCallback::Group => vec!["node_tree"],
        ButtonCallback::TextureBricks => {
            vec!["offset", "offset_frequency", "squash", "squash_frequency"]
        }
        ButtonCallback::TextureOutput => vec!["filepath"],
        ButtonCallback::Time | ButtonCallback::CurveVec | ButtonCallback::CurveFloat
        | ButtonCallback::CurveCol | ButtonCallback::HueCorrect => vec!["mapping"],
        ButtonCallback::ColorRamp => vec!["color_ramp"],
        _ => vec![],
    }
}

pub mod resize {
    pub const NONE: u8 = 0;
    pub const RIGHT: u8 = 1 << 0;
    pub const LEFT: u8 = 1 << 1;
    pub const TOP: u8 = 1 << 2;
    pub const BOTTOM: u8 = 1 << 3;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub xmin: f32,
    pub ymin: f32,
    pub xmax: f32,
    pub ymax: f32,
}
impl Rect {
    pub fn center_y(&self) -> f32 {
        (self.ymin + self.ymax) / 2.0
    }
}

/// Resize hit-test. Frames resize from all sides when resizeable; regular
/// nodes only horizontally, with a dead zone over the collapse icon.
pub fn node_get_resize_direction(
    bounds: Rect,
    is_frame: bool,
    frame_resizeable: bool,
    collapsed: bool,
    aspect: f32,
    resize_margin: f32,
    widget_unit: f32,
    x: f32,
    y: f32,
) -> u8 {
    let size = resize_margin * aspect.max(1.0) * if collapsed { 3.0 } else { 1.0 };
    if is_frame {
        if !frame_resizeable {
            return resize::NONE;
        }
        let mut dir = resize::NONE;
        if x > bounds.xmax - size && x <= bounds.xmax && y >= bounds.ymin && y < bounds.ymax {
            dir |= resize::RIGHT;
        }
        if x >= bounds.xmin && x < bounds.xmin + size && y >= bounds.ymin && y < bounds.ymax {
            dir |= resize::LEFT;
        }
        if x >= bounds.xmin && x < bounds.xmax && y >= bounds.ymax - size && y < bounds.ymax {
            dir |= resize::TOP;
        }
        if x >= bounds.xmin && x < bounds.xmax && y >= bounds.ymin && y < bounds.ymin + size {
            dir |= resize::BOTTOM;
        }
        return dir;
    }
    let mut dir = resize::NONE;
    if x >= bounds.xmax - size && x < bounds.xmax && y >= bounds.ymin && y < bounds.ymax {
        dir |= resize::RIGHT;
    }
    if x >= bounds.xmin && x < bounds.xmin + size && y >= bounds.ymin && y < bounds.ymax {
        dir |= resize::LEFT;
        if collapsed
            && (y - bounds.center_y()).abs() < 0.4 * widget_unit
            && x > bounds.xmin + 0.4 * widget_unit
        {
            dir = resize::NONE;
        }
    }
    dir
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketWidget {
    LabelOnly,
    DefaultValue,
    ComponentMenu,
    ColumnDefaultValue,
    ColorSplit,
    AttributeSearch,
    LayerSearch,
    VolumeGridSearch,
    BundleTypeSearch,
    MenuValue,
    MenuNoItems,
    MenuError,
    MenuUndefined,
    IdValue,
    SoundTemplate,
    FontTemplate,
    ImageTemplate,
    TextureTemplate,
    ClosureValue,
    Undefined,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SocketDrawInput {
    pub datatype: i16,
    pub in_out: i16,
    pub hide_value: bool,
    pub logically_linked: bool,
    pub tree_type: i32,
    pub display_shape_is_list_or_grid: bool,
    pub compact: bool,
    pub is_direction_subtype: bool,
    pub needs_attribute_search: bool,
    pub needs_layer_search: bool,
    pub needs_volume_grid_search: bool,
    pub needs_bundle_type_search: bool,
    pub menu_has_items: Option<bool>,
    pub menu_has_conflict: bool,
    pub closure_has_widget_value: bool,
}

pub fn std_node_socket_widget(input: &SocketDrawInput) -> SocketWidget {
    if input.in_out == SOCK_OUT || input.hide_value || input.logically_linked {
        return SocketWidget::LabelOnly;
    }
    if input.tree_type == NTREE_GEOMETRY && input.display_shape_is_list_or_grid {
        return SocketWidget::LabelOnly;
    }
    match input.datatype {
        sock::FLOAT | sock::INT | sock::BOOLEAN => SocketWidget::DefaultValue,
        sock::VECTOR | sock::INT_VECTOR => {
            if input.compact {
                SocketWidget::ComponentMenu
            } else if input.datatype == sock::VECTOR && input.is_direction_subtype {
                SocketWidget::DefaultValue
            } else {
                SocketWidget::ColumnDefaultValue
            }
        }
        sock::ROTATION => SocketWidget::ColumnDefaultValue,
        sock::MATRIX => SocketWidget::LabelOnly,
        sock::RGBA => SocketWidget::ColorSplit,
        sock::STRING => {
            if input.needs_attribute_search {
                SocketWidget::AttributeSearch
            } else if input.needs_layer_search {
                SocketWidget::LayerSearch
            } else if input.needs_volume_grid_search {
                SocketWidget::VolumeGridSearch
            } else if input.needs_bundle_type_search {
                SocketWidget::BundleTypeSearch
            } else {
                SocketWidget::DefaultValue
            }
        }
        sock::MENU => match input.menu_has_items {
            Some(true) => SocketWidget::MenuValue,
            Some(false) => SocketWidget::MenuNoItems,
            None if input.menu_has_conflict => SocketWidget::MenuError,
            None => SocketWidget::MenuUndefined,
        },
        sock::COLLECTION | sock::OBJECT | sock::MATERIAL | sock::SCENE
        | sock::TEXT_ID | sock::MASK => SocketWidget::IdValue,
        sock::SOUND => SocketWidget::SoundTemplate,
        sock::FONT => SocketWidget::FontTemplate,
        sock::IMAGE => {
            if input.tree_type == NTREE_GEOMETRY {
                SocketWidget::ImageTemplate
            } else {
                SocketWidget::DefaultValue
            }
        }
        sock::TEXTURE => SocketWidget::TextureTemplate,
        sock::CLOSURE => {
            if input.closure_has_widget_value {
                SocketWidget::ClosureValue
            } else {
                SocketWidget::LabelOnly
            }
        }
        _ => SocketWidget::LabelOnly,
    }
}

pub fn socket_needs_search(
    has_declaration: bool,
    skip_updating_sockets: bool,
    in_out: i16,
    declaration_flag: bool,
) -> bool {
    has_declaration && !skip_updating_sockets && in_out != SOCK_OUT && declaration_flag
}

pub fn socket_needs_bundle_type_search(
    node_idname: &str,
    is_combine_bundle_legacy: bool,
    socket_name: &str,
    type_item_name: &str,
) -> bool {
    if is_combine_bundle_legacy {
        return socket_name == type_item_name;
    }
    if node_idname == "NodeGetNestedBundlePaths" {
        return socket_name == "Bundle Type";
    }
    false
}

/// Interface-socket property rows per datatype.
pub fn interface_socket_properties(datatype: i16) -> Vec<&'static str> {
    match datatype {
        sock::FLOAT => vec!["subtype", "default_value", "min_value", "max_value",
                             "step", "precision"],
        sock::INT => vec!["subtype", "default_value", "min_value", "max_value"],
        sock::VECTOR | sock::INT_VECTOR => {
            vec!["subtype", "dimensions", "default_value", "min_value", "max_value"]
        }
        sock::STRING => vec!["subtype", "default_value"],
        sock::MENU => vec!["default_value", "menu_expanded"],
        sock::CLOSURE => vec!["closure_type", "always_expanded"],
        sock::BOOLEAN | sock::ROTATION | sock::RGBA | sock::OBJECT
        | sock::COLLECTION | sock::IMAGE | sock::TEXTURE | sock::MATERIAL
        | sock::FONT | sock::SCENE | sock::TEXT_ID | sock::MASK | sock::SOUND => {
            vec!["default_value"]
        }
        _ => vec![],
    }
}

/// Extra interface rows below the datatype-specific ones.
pub fn interface_socket_extra_properties(
    datatype: i16,
    is_input: bool,
    tree_type: i32,
) -> Vec<&'static str> {
    let mut rows = Vec::new();
    if is_input && (tree_type == NTREE_GEOMETRY || tree_type == NTREE_COMPOSIT) {
        let eligible = matches!(datatype, sock::INT | sock::FLOAT | sock::VECTOR | sock::MATRIX)
            || (tree_type == NTREE_GEOMETRY && datatype == sock::OBJECT);
        if eligible {
            rows.push("default_input");
        }
    }
    if is_input {
        rows.push("optional_label");
    }
    rows.push("hide_value");
    if is_input {
        if tree_type == NTREE_GEOMETRY {
            if datatype == sock::BOOLEAN {
                rows.push("layer_selection_field");
            }
            rows.push("hide_in_modifier");
            rows.push("structure_type");
        } else if tree_type == NTREE_COMPOSIT {
            rows.push("hide_in_modifier");
        }
    }
    rows
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BackdropPlan {
    pub draw_region_callbacks: bool,
    pub draw_viewer_image: bool,
    pub offset: [f32; 2],
    pub position: [f32; 2],
}

pub fn draw_nodespace_back_pix_plan(
    backdraw_flag: bool,
    is_compositor: bool,
    is_scene_subtype: bool,
    parent_key_matches_active_viewer: bool,
    region_size: [f32; 2],
    image_size: Option<[f32; 2]>,
    zoom: f32,
    view_offset: [f32; 2],
    display_offset: [f32; 2],
) -> BackdropPlan {
    let draw_image = backdraw_flag
        && is_compositor
        && is_scene_subtype
        && parent_key_matches_active_viewer
        && image_size.is_some();
    let offset = [
        view_offset[0] + display_offset[0] * zoom,
        view_offset[1] + display_offset[1] * zoom,
    ];
    let position = match image_size {
        Some(size) => [
            (region_size[0] - zoom * size[0]) / 2.0 + offset[0],
            (region_size[1] - zoom * size[1]) / 2.0 + offset[1],
        ],
        None => [0.0, 0.0],
    };
    BackdropPlan {
        draw_region_callbacks: true,
        draw_viewer_image: draw_image,
        offset,
        position,
    }
}

/// Multi-input socket connection point: spread links around the socket.
pub fn multi_input_position(
    socket_location: [f32; 2],
    sort_id: i32,
    total_inputs: i32,
    socket_spacing: f32,
) -> [f32; 2] {
    let total = total_inputs.max(1) as f32;
    let index = sort_id.clamp(0, total_inputs.max(1) - 1) as f32;
    [
        socket_location[0],
        socket_location[1] + (total - 1.0) * socket_spacing / 2.0
            - index * socket_spacing,
    ]
}

pub fn socket_link_connection_location(
    socket_location: [f32; 2],
    is_multi_input: bool,
    is_input: bool,
    node_collapsed: bool,
    sort_id: i32,
    total_inputs: i32,
    socket_spacing: f32,
) -> [f32; 2] {
    if is_multi_input && is_input && !node_collapsed {
        multi_input_position(socket_location, sort_id, total_inputs, socket_spacing)
    } else {
        socket_location
    }
}

pub fn calculate_inner_link_bezier_points(
    points: &mut [[f32; 2]; 4],
    noodle_curving: i32,
) {
    if noodle_curving == 0 {
        for (i, t) in [(1usize, 1.0 / 3.0), (2usize, 2.0 / 3.0)] {
            points[i] = [
                points[0][0] + (points[3][0] - points[0][0]) * t,
                points[0][1] + (points[3][1] - points[0][1]) * t,
            ];
        }
        return;
    }
    let dist_x = (points[3][0] - points[0][0]).abs();
    let dist_y = (points[3][1] - points[0][1]).abs();
    let slope = if dist_x == 0.0 { 0.0 } else { dist_y / dist_x };
    let clamp_factor = (slope * (4.5 - 0.25 * noodle_curving as f32)).min(1.0);
    let handle_offset = noodle_curving as f32 * 0.1 * dist_x * clamp_factor;
    points[1] = [points[0][0] + handle_offset, points[0][1]];
    points[2] = [points[3][0] - handle_offset, points[3][1]];
}

pub fn node_link_bezier_points(
    from: [f32; 2],
    to: [f32; 2],
    noodle_curving: i32,
) -> [[f32; 2]; 4] {
    let mut points = [from, from, to, to];
    calculate_inner_link_bezier_points(&mut points, noodle_curving);
    points
}

pub fn node_link_draw_is_visible(view_x_range: (f32, f32), points: &[[f32; 2]; 4]) -> bool {
    let min_x = points.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
    let max_x = points.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
    min_x <= view_x_range.1 && max_x >= view_x_range.0
}

/// Cubic bezier samples, `NODE_LINK_RESOL + 1` points.
pub fn node_link_bezier_points_evaluated(
    from: [f32; 2],
    to: [f32; 2],
    noodle_curving: i32,
) -> Vec<[f32; 2]> {
    let p = node_link_bezier_points(from, to, noodle_curving);
    (0..=NODE_LINK_RESOL)
        .map(|i| {
            let t = i as f32 / NODE_LINK_RESOL as f32;
            let mt = 1.0 - t;
            let w = [mt * mt * mt, 3.0 * mt * mt * t, 3.0 * mt * t * t, t * t * t];
            [
                w[0] * p[0][0] + w[1] * p[1][0] + w[2] * p[2][0] + w[3] * p[3][0],
                w[0] * p[0][1] + w[1] * p[1][1] + w[2] * p[2][1] + w[3] * p[3][1],
            ]
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodeSocketShaderParameters {
    pub rect: [f32; 4],
    pub color_inner: [f32; 4],
    pub color_outline: [f32; 4],
    pub outline_thickness: f32,
    pub outline_offset: f32,
    pub shape: f32,
    pub aspect: f32,
}

pub fn node_draw_nodesocket_params(
    rect: Rect,
    color_inner: [f32; 4],
    color_outline: [f32; 4],
    outline_thickness: f32,
    shape: i32,
    aspect: f32,
) -> NodeSocketShaderParameters {
    NodeSocketShaderParameters {
        rect: [rect.xmin, rect.xmax, rect.ymin, rect.ymax],
        color_inner,
        color_outline,
        outline_thickness,
        outline_offset: 0.0,
        shape: shape as f32 + 0.1,
        aspect,
    }
}

/// Socket instance batch: flushes at capacity, single vs instanced draw.
#[derive(Debug, Default)]
pub struct GBatchNodesocket {
    pub params: Vec<NodeSocketShaderParameters>,
    pub enabled: bool,
    pub batch_created: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketDrawMode {
    None,
    Single,
    Instanced(usize),
}

impl GBatchNodesocket {
    pub fn start(&mut self) {
        debug_assert!(!self.enabled);
        self.enabled = true;
    }
    pub fn flush(&mut self) -> SocketDrawMode {
        if self.params.is_empty() {
            return SocketDrawMode::None;
        }
        self.batch_created = true;
        let mode = if self.params.len() == 1 {
            SocketDrawMode::Single
        } else {
            SocketDrawMode::Instanced(self.params.len())
        };
        self.params.clear();
        mode
    }
    pub fn end(&mut self) -> SocketDrawMode {
        debug_assert!(self.enabled);
        self.enabled = false;
        self.flush()
    }
    /// Returns a flush mode when the batch filled up.
    pub fn draw(&mut self, params: NodeSocketShaderParameters) -> Option<SocketDrawMode> {
        if !self.enabled {
            self.batch_created = true;
            return Some(SocketDrawMode::Single);
        }
        self.params.push(params);
        if self.params.len() >= MAX_SOCKET_INSTANCE {
            Some(self.flush())
        } else {
            None
        }
    }
}

pub const ARROW_VERTS: [[f32; 2]; 3] = [[-1.0, 1.0], [0.0, 0.0], [-1.0, -1.0]];
pub const ARROW_EXPAND_AXIS: [[f32; 2]; 3] =
    [[0.7071, 0.7071], [std::f32::consts::SQRT_2, 0.0], [0.7071, -0.7071]];
pub const MUTE_VERTS: [[f32; 2]; 3] = [[0.7071, 1.0], [0.7071, 0.0], [0.7071, -1.0]];
pub const MUTE_EXPAND_AXIS: [[f32; 2]; 3] = [[1.0, 0.0], [1.0, 0.0], [1.0, -0.0]];

/// Vertex count of the link strip geometry (curve + arrow + mute, doubled
/// for the shadow pass, with restart vertices).
pub fn nodelink_vertex_count() -> usize {
    let mut vcount = LINK_RESOL * 2;
    vcount += 2;
    vcount += 3 * 2;
    vcount += 2;
    vcount += 3 * 2;
    vcount *= 2;
    vcount += 2;
    vcount
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeColor {
    Wire,
    WireInner,
    Active,
    EdgeSelect,
    RedAlert,
    Select,
    Other,
}

pub fn nodelink_get_color_id(color: ThemeColor) -> i8 {
    match color {
        ThemeColor::Wire => 1,
        ThemeColor::WireInner => 2,
        ThemeColor::Active => 3,
        ThemeColor::EdgeSelect => 4,
        ThemeColor::RedAlert => 5,
        _ => 0,
    }
}

/// Alert colour alpha is boosted so invalid wires stay visible.
pub fn alert_color_alpha(alpha: f32) -> f32 {
    (alpha + 0.6).min(0.8)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodeLinkDrawConfig {
    pub th_col1: ThemeColor,
    pub th_col2: ThemeColor,
    pub th_col3: Option<ThemeColor>,
    pub start_color: [f32; 4],
    pub end_color: [f32; 4],
    pub outline_color: [f32; 4],
    pub draw_arrow: bool,
    pub draw_muted: bool,
    pub highlighted: bool,
    pub has_back_link: bool,
    pub dim_factor: f32,
    pub thickness: f32,
    pub dash_length: f32,
    pub dash_factor: f32,
    pub dash_alpha: f32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct LinkDrawInput {
    pub valid: bool,
    pub insert_target: bool,
    pub insert_target_invalid: bool,
    pub muted: bool,
    pub temp_highlight: bool,
    pub from_is_reroute: bool,
    pub to_is_reroute: bool,
    pub selected: bool,
    pub dim_factor: f32,
    pub field_link: bool,
    pub gizmo_link: bool,
    pub view_scale: f32,
    pub ui_scale: f32,
    pub dash_alpha: f32,
    pub wire_colors_overlay: bool,
    pub socket_start_color: [f32; 4],
    pub socket_end_color: [f32; 4],
    pub theme_start_color: [f32; 4],
    pub theme_end_color: [f32; 4],
    pub theme_outline_color: [f32; 4],
    pub select_color: [f32; 4],
    pub highlight_color: [f32; 4],
    pub has_from_socket: bool,
    pub has_to_socket: bool,
}

/// Theme colours for a link before the draw config is built.
pub fn node_draw_link_theme_colors(
    input: &LinkDrawInput,
) -> Option<(ThemeColor, ThemeColor, ThemeColor)> {
    if !input.has_from_socket && !input.has_to_socket {
        return None;
    }
    let (mut c1, mut c2, mut c3) =
        (ThemeColor::WireInner, ThemeColor::WireInner, ThemeColor::Wire);
    if input.valid {
        if input.insert_target && !input.insert_target_invalid {
            c1 = ThemeColor::Active;
            c2 = ThemeColor::Active;
        } else if input.muted {
            c1 = ThemeColor::RedAlert;
            c2 = ThemeColor::RedAlert;
        }
    } else {
        c1 = ThemeColor::RedAlert;
        c2 = ThemeColor::RedAlert;
        c3 = ThemeColor::RedAlert;
    }
    Some((c1, c2, c3))
}

fn blend_rgb(dst: [f32; 4], src: [f32; 4], factor: f32) -> [f32; 4] {
    [
        dst[0] + (src[0] - dst[0]) * factor,
        dst[1] + (src[1] - dst[1]) * factor,
        dst[2] + (src[2] - dst[2]) * factor,
        dst[3],
    ]
}

pub fn nodelink_get_draw_config(
    input: &LinkDrawInput,
    th_col1: ThemeColor,
    th_col2: ThemeColor,
    th_col3: ThemeColor,
) -> NodeLinkDrawConfig {
    let (mut start_color, mut end_color) = if input.wire_colors_overlay {
        (input.socket_start_color, input.socket_end_color)
    } else {
        (input.theme_start_color, input.theme_end_color)
    };
    let mut outline_color = input.theme_outline_color;
    outline_color[3] = 1.0;

    if input.selected && input.select_color[3] != 0.0 {
        if input.has_from_socket {
            start_color = blend_rgb(start_color, input.select_color, input.select_color[3]);
        }
        if input.has_to_socket {
            end_color = blend_rgb(end_color, input.select_color, input.select_color[3]);
        }
    }
    if input.temp_highlight {
        end_color = input.highlight_color;
    }

    NodeLinkDrawConfig {
        th_col1,
        th_col2,
        th_col3: Some(th_col3),
        start_color,
        end_color,
        outline_color,
        draw_arrow: input.from_is_reroute && input.to_is_reroute,
        draw_muted: input.muted,
        highlighted: input.temp_highlight,
        has_back_link: input.gizmo_link,
        dim_factor: if input.selected { 1.0 } else { input.dim_factor },
        thickness: LINK_WIDTH
            * (input.ui_scale * input.view_scale).max(1.0)
            * if input.field_link { 0.7 } else { 1.0 },
        dash_length: 10.0 * input.ui_scale,
        dash_factor: if input.field_link { 0.75 } else { 1.0 },
        dash_alpha: input.dash_alpha,
    }
}

pub fn node_link_is_field_link(
    tree_type: i32,
    has_from_socket: bool,
    socket_supports_fields: bool,
    datatype: i16,
    may_be_field: bool,
) -> bool {
    tree_type == NTREE_GEOMETRY
        && has_from_socket
        && (socket_supports_fields || datatype == sock::DYNAMIC)
        && may_be_field
}

pub fn node_link_is_gizmo_link(
    tree_type: i32,
    from_on_gizmo_path: bool,
    to_on_gizmo_path: bool,
) -> bool {
    tree_type == NTREE_GEOMETRY && from_on_gizmo_path && to_on_gizmo_path
}

pub fn link_end_marker_radius(outline: bool, node_sock_size: f32) -> f32 {
    (if outline { 0.65 } else { 0.45 }) * node_sock_size
}

/// Link instance batch bookkeeping.
#[derive(Debug, Default)]
pub struct NodeLinkBatch {
    pub count: usize,
    pub enabled: bool,
    pub batch_created: bool,
}

impl NodeLinkBatch {
    pub fn start(&mut self) {
        self.enabled = true;
    }
    /// Adds one link; returns true when a flush draw is due.
    pub fn add_link(&mut self) -> bool {
        self.batch_created = true;
        self.count += 1;
        if self.count == NODELINK_GROUP_SIZE {
            self.count = 0;
            true
        } else {
            false
        }
    }
    pub fn end(&mut self) -> bool {
        let draw = self.count > 0;
        self.count = 0;
        self.enabled = false;
        draw
    }
}

/// Dragged-link bezier: the missing end follows the cursor.
pub fn node_link_bezier_points_dragged(
    from: Option<[f32; 2]>,
    to: Option<[f32; 2]>,
    cursor: [f32; 2],
    ui_scale: f32,
    noodle_curving: i32,
) -> [[f32; 2]; 4] {
    let cursor = [cursor[0] * ui_scale, cursor[1] * ui_scale];
    node_link_bezier_points(from.unwrap_or(cursor), to.unwrap_or(cursor), noodle_curving)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_colors() {
        assert_eq!(std_node_socket_colors_get(sock::FLOAT), Some([0.63, 0.63, 0.63, 1.0]));
        assert_eq!(std_node_socket_colors_get(sock::CUSTOM), None);
        assert_eq!(ed_node_type_draw_color(None), [0.0; 4]);
        assert_eq!(ed_node_type_draw_color(Some(sock::GEOMETRY))[1], 0.84);
    }

    #[test]
    fn butfunc_tables() {
        assert_eq!(node_shader_set_butfunc("SH_NODE_TEX_IMAGE").draw_buttons_ex,
                   ButtonCallback::ShaderTexImageEx);
        assert_eq!(node_composit_set_butfunc("CMP_NODE_TIME").draw_buttons,
                   ButtonCallback::Time);
        assert_eq!(node_texture_set_butfunc("ANY", 5, 0..10).draw_buttons,
                   ButtonCallback::TextureProc);
        assert_eq!(button_callback_properties(ButtonCallback::MixRgb, NTREE_COMPOSIT),
                   vec!["blend_type", "use_alpha", "use_clamp"]);
    }

    #[test]
    fn resize_and_widget() {
        let bounds = Rect { xmin: 0.0, ymin: 0.0, xmax: 100.0, ymax: 50.0 };
        assert_eq!(
            node_get_resize_direction(bounds, false, false, false, 1.0, 5.0, 20.0, 98.0, 25.0),
            resize::RIGHT
        );
        assert_eq!(
            node_get_resize_direction(bounds, true, false, false, 1.0, 5.0, 20.0, 98.0, 25.0),
            resize::NONE
        );
        let mut input = SocketDrawInput { datatype: sock::STRING, in_out: SOCK_IN,
            needs_attribute_search: true, ..Default::default() };
        assert_eq!(std_node_socket_widget(&input), SocketWidget::AttributeSearch);
        input.in_out = SOCK_OUT;
        assert_eq!(std_node_socket_widget(&input), SocketWidget::LabelOnly);
    }

    #[test]
    fn bezier_and_config() {
        let pts = node_link_bezier_points([0.0, 0.0], [90.0, 0.0], 0);
        assert_eq!(pts[1], [30.0, 0.0]);
        assert_eq!(node_link_bezier_points_evaluated([0.0, 0.0], [90.0, 0.0], 5).len(),
                   NODE_LINK_RESOL + 1);
        assert!(node_link_draw_is_visible((-10.0, 10.0), &pts));
        assert_eq!(nodelink_vertex_count(), 130);
        let input = LinkDrawInput {
            valid: false, has_from_socket: true, has_to_socket: true,
            ui_scale: 1.0, view_scale: 0.5, ..Default::default()
        };
        assert_eq!(node_draw_link_theme_colors(&input),
                   Some((ThemeColor::RedAlert, ThemeColor::RedAlert, ThemeColor::RedAlert)));
        let cfg = nodelink_get_draw_config(&input, ThemeColor::WireInner,
                                           ThemeColor::WireInner, ThemeColor::Wire);
        assert_eq!(cfg.thickness, LINK_WIDTH);
    }

    #[test]
    fn batches() {
        let mut batch = GBatchNodesocket::default();
        batch.start();
        let params = node_draw_nodesocket_params(
            Rect { xmin: 0.0, ymin: 0.0, xmax: 10.0, ymax: 10.0 },
            [1.0; 4], [0.0; 4], 1.0, 2, 1.0);
        assert_eq!(params.shape, 2.1);
        assert_eq!(batch.draw(params), None);
        assert_eq!(batch.end(), SocketDrawMode::Single);
        let mut links = NodeLinkBatch::default();
        links.start();
        assert!(!links.add_link());
        assert!(links.end());
    }
}
