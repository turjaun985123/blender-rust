//! Node creation operators: reroute cutting, group/asset/object/collection/
//! image/mask/material/import/group-input/colour insertion, and new-tree
//! creation including compositor sequencer groups.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_add.cc";
pub const ORIGINAL_LINES: u32 = 1985;
pub const STATUS: &str =
    "written-partial: asset import, file loading, modal timer and ID assignment modelled as plans over stand-in trees";

pub const NTREE_SHADER: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_TEXTURE: i32 = 2;
pub const NTREE_GEOMETRY: i32 = 3;
pub const NTREE_CUSTOM: i32 = -1;
pub const NODE_DY: f32 = 20.0;
pub const MAX_ID_NAME: usize = 66;
pub const STACK_ANIM_DURATION: f32 = 0.25;
pub const STACK_ANIM_TIMER: f64 = 0.02;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorProperty {
    pub name: &'static str,
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub default_bool: bool,
    pub default_int: i32,
    pub default_string: &'static str,
    pub hidden: bool,
    pub skip_save: bool,
}

const fn prop(name: &'static str, kind: &'static str, label: &'static str) -> OperatorProperty {
    OperatorProperty {
        name, kind, label, description: "",
        default_bool: false, default_int: 0, default_string: "",
        hidden: false, skip_save: false,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub internal: bool,
    pub depends_on_cursor: bool,
    pub id_lookup: bool,
    pub asset_reference_props: bool,
    pub properties: &'static [OperatorProperty],
}

const fn op(
    idname: &'static str,
    name: &'static str,
    description: &'static str,
    poll: &'static str,
) -> OperatorDef {
    OperatorDef {
        idname, name, description, poll,
        internal: true, depends_on_cursor: false,
        id_lookup: false, asset_reference_props: false, properties: &[],
    }
}

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef {
        internal: false,
        depends_on_cursor: true,
        properties: &[
            OperatorProperty { hidden: true, skip_save: true,
                ..prop("path", "collection", "Path") },
            prop("cursor", "int", "Cursor"),
        ],
        ..op("NODE_OT_add_reroute", "Add Reroute", "Add a reroute node",
              "ED_operator_node_editable")
    },
    OperatorDef {
        id_lookup: true,
        properties: &[OperatorProperty {
            label: "Show the data-block selector in the node",
            default_bool: true, hidden: true, skip_save: true,
            ..prop("show_datablock_in_node", "bool", "")
        }],
        ..op("NODE_OT_add_group", "Add Node Group",
              "Add an existing node group to the current node editor",
              "node_add_group_poll")
    },
    OperatorDef {
        asset_reference_props: true,
        ..op("NODE_OT_add_group_asset", "Add Node Group Asset",
              "Add a node group asset to the active node tree", "node_add_group_poll")
    },
    OperatorDef {
        asset_reference_props: true,
        ..op("NODE_OT_swap_group_asset", "Swap Node Group Asset",
              "Swap selected nodes with the specified node group asset",
              "node_swap_group_poll")
    },
    OperatorDef {
        id_lookup: true,
        ..op("NODE_OT_add_object", "Add Node Object",
              "Add an object info node to the current node editor", "node_add_object_poll")
    },
    OperatorDef {
        id_lookup: true,
        ..op("NODE_OT_add_collection", "Add Node Collection",
              "Add a collection info node to the current node editor",
              "node_add_collection_poll")
    },
    OperatorDef {
        internal: false,
        id_lookup: true,
        ..op("NODE_OT_add_image", "Add Image as Node",
              "Add a image/movie file as node to the current node editor",
              "node_add_image_poll")
    },
    OperatorDef {
        id_lookup: true,
        ..op("NODE_OT_add_mask", "Add Mask Node",
              "Add a mask node to the current node editor", "node_add_mask_poll")
    },
    OperatorDef {
        id_lookup: true,
        ..op("NODE_OT_add_material", "Add Material",
              "Add a material node to the current node editor", "node_add_material_poll")
    },
    OperatorDef {
        properties: &[
            OperatorProperty { description: "Directory of the file",
                hidden: true, skip_save: true,
                ..prop("directory", "string", "Directory") },
            OperatorProperty { hidden: true, skip_save: true,
                ..prop("files", "collection", "Files") },
        ],
        ..op("NODE_OT_add_import_node", "Add Import Node",
              "Add an import node to the node tree", "node_add_import_node_poll")
    },
    OperatorDef {
        properties: &[
            OperatorProperty {
                description: "Include only selected sockets/panels in the added group input node",
                default_bool: true, skip_save: true,
                ..prop("only_selected_sockets", "bool", "Only Selected Sockets")
            },
            OperatorProperty {
                description: "Include sockets in all selected panels, even if they have a panel toggle",
                skip_save: true,
                ..prop("all_panel_contents", "bool", "All Panel Contents")
            },
        ],
        ..op("NODE_OT_add_group_input_node", "Add Group Input Node",
              "Add a Group Input node with selected sockets to the current node editor",
              "node_add_group_input_node_poll")
    },
    OperatorDef {
        properties: &[
            OperatorProperty { description: "Source color",
                ..prop("color", "float_array", "Color") },
            OperatorProperty { description: "The source color is gamma corrected",
                ..prop("gamma", "bool", "Gamma Corrected") },
            OperatorProperty { description: "The source color contains an Alpha component",
                ..prop("has_alpha", "bool", "Has Alpha") },
        ],
        ..op("NODE_OT_add_color", "Add Color",
              "Add a color node to the current node editor", "node_add_color_poll")
    },
    OperatorDef {
        internal: false,
        properties: &[
            prop("type", "enum", "Tree Type"),
            OperatorProperty { default_string: "NodeTree",
                ..prop("name", "string", "Name") },
        ],
        ..op("NODE_OT_new_node_tree", "New Node Tree", "Create a new node tree", "")
    },
    OperatorDef {
        internal: false,
        properties: &[prop("name", "string", "Name")],
        ..op("NODE_OT_new_compositing_node_group", "New Compositing Node Group",
              "Create a new compositing node group and initialize it with default nodes. Deprecated and will be removed in 6.0",
              "")
    },
    OperatorDef {
        internal: false,
        ..op("NODE_OT_duplicate_compositing_modifier_node_group",
              "New Compositing Node Group",
              "Duplicate the currently assigned compositing node group.", "")
    },
    OperatorDef {
        internal: false,
        properties: &[OperatorProperty {
            default_string: "Sequencer Compositor Nodes",
            ..prop("name", "string", "Name")
        }],
        ..op("NODE_OT_new_compositor_sequencer_node_group",
              "New Compositor Sequencer Node Group",
              "Create a new compositor node group for sequencer", "")
    },
];

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub idname: String,
    pub location: [f32; 2],
    pub width: f32,
    pub height: f32,
    pub selected: bool,
    pub show_options: bool,
    pub parent_frame: Option<String>,
    pub referenced_id: Option<String>,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub hidden_sockets: Vec<String>,
}

impl Node {
    pub fn new(idname: &str) -> Self {
        Self {
            name: idname.to_string(),
            idname: idname.to_string(),
            location: [0.0, 0.0],
            width: 140.0,
            height: 100.0,
            selected: false,
            show_options: true,
            parent_frame: None,
            referenced_id: None,
            inputs: Vec::new(),
            outputs: Vec::new(),
            hidden_sockets: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub from_node: String,
    pub from_socket: String,
    pub to_node: String,
    pub to_socket: String,
    pub muted: bool,
    pub hidden_or_dimmed: bool,
    /// Evaluated bezier samples used for reroute cutting.
    pub samples: Vec<[f32; 2]>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeTree {
    pub name: String,
    pub tree_type: i32,
    pub type_idname: String,
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    pub active_node: Option<String>,
}

impl NodeTree {
    pub fn deselect_all(&mut self) {
        for node in &mut self.nodes {
            node.selected = false;
        }
    }
    pub fn node_mut(&mut self, name: &str) -> Option<&mut Node> {
        self.nodes.iter_mut().find(|n| n.name == name)
    }
    pub fn selected_names(&self) -> Vec<String> {
        self.nodes.iter().filter(|n| n.selected).map(|n| n.name.clone()).collect()
    }
}

pub fn position_node_based_on_mouse(location: [f32; 2], ui_scale: f32) -> [f32; 2] {
    [
        location[0] - NODE_DY * 1.5 / ui_scale,
        location[1] + NODE_DY * 0.5 / ui_scale,
    ]
}

/// Shared add path: deselect, create at the cursor, select and activate.
pub fn add_node(
    tree: &mut NodeTree,
    idname: &str,
    location: [f32; 2],
    ui_scale: f32,
) -> String {
    tree.deselect_all();
    let mut node = Node::new(idname);
    node.location = position_node_based_on_mouse(location, ui_scale);
    node.selected = true;
    // Unique-ish name within the stand-in tree.
    let mut name = idname.to_string();
    let mut suffix = 1;
    while tree.nodes.iter().any(|n| n.name == name) {
        name = format!("{idname}.{suffix:03}");
        suffix += 1;
    }
    node.name = name.clone();
    tree.nodes.push(node);
    tree.active_node = Some(name.clone());
    name
}

pub fn add_static_node(
    tree: &mut NodeTree,
    legacy_idname: &str,
    location: [f32; 2],
    ui_scale: f32,
) -> String {
    add_node(tree, legacy_idname, location, ui_scale)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateAssign {
    /// Assign through the active template-ID button property.
    ViaTemplateProperty,
    /// Assign as the editor's tree and refresh.
    ViaSpaceNode,
}

pub fn node_template_id_assign(has_template_property: bool, has_space: bool) -> Option<TemplateAssign> {
    if has_template_property {
        Some(TemplateAssign::ViaTemplateProperty)
    } else if has_space {
        Some(TemplateAssign::ViaSpaceNode)
    } else {
        None
    }
}

fn segment_intersection(
    a: [f32; 2],
    b: [f32; 2],
    c: [f32; 2],
    d: [f32; 2],
) -> Option<[f32; 2]> {
    let r = [b[0] - a[0], b[1] - a[1]];
    let s = [d[0] - c[0], d[1] - c[1]];
    let denom = r[0] * s[1] - r[1] * s[0];
    if denom.abs() < f32::EPSILON {
        return None;
    }
    let t = ((c[0] - a[0]) * s[1] - (c[1] - a[1]) * s[0]) / denom;
    let u = ((c[0] - a[0]) * r[1] - (c[1] - a[1]) * r[0]) / denom;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some([a[0] + t * r[0], a[1] + t * r[1]])
    } else {
        None
    }
}

pub fn link_path_intersection(link: &Link, path: &[[f32; 2]]) -> Option<[f32; 2]> {
    for pair in path.windows(2) {
        for seg in link.samples.windows(2) {
            if let Some(hit) = segment_intersection(pair[0], pair[1], seg[0], seg[1]) {
                return Some(hit);
            }
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq)]
pub struct RerouteCut {
    pub from_node: String,
    pub from_socket: String,
    /// (link index, cut location) pairs sharing this output socket.
    pub links: Vec<(usize, [f32; 2])>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RerouteOutcome {
    PassThrough,
    Finished { reroutes_created: usize, intersections: usize },
}

/// Cut every intersected link with one reroute per source socket, placed
/// at the average cut point; muted only when all cut links were muted.
pub fn add_reroute_exec(
    tree: &mut NodeTree,
    path: &[[f32; 2]],
    ui_scale: f32,
    frame_bounds: &[(String, [f32; 4])],
) -> RerouteOutcome {
    let path: Vec<[f32; 2]> = path.iter().take(256).copied().collect();
    if path.is_empty() {
        return RerouteOutcome::PassThrough;
    }
    tree.deselect_all();
    let mut cuts: Vec<RerouteCut> = Vec::new();
    let mut intersection_count = 0;
    for (index, link) in tree.links.iter().enumerate() {
        if link.hidden_or_dimmed {
            continue;
        }
        let Some(cut) = link_path_intersection(link, &path) else { continue };
        intersection_count += 1;
        if let Some(existing) = cuts
            .iter_mut()
            .find(|c| c.from_node == link.from_node && c.from_socket == link.from_socket)
        {
            if !existing.links.iter().any(|(i, _)| *i == index) {
                existing.links.push((index, cut));
            }
        } else {
            cuts.push(RerouteCut {
                from_node: link.from_node.clone(),
                from_socket: link.from_socket.clone(),
                links: vec![(index, cut)],
            });
        }
    }

    let mut created = 0;
    for cut in &cuts {
        let mut reroute = Node::new("NodeReroute");
        reroute.name = format!("Reroute.{}", created + 1);
        reroute.inputs = vec!["Input".into()];
        reroute.outputs = vec!["Output".into()];
        let average = cut
            .links
            .iter()
            .fold([0.0f32, 0.0], |acc, (_, p)| [acc[0] + p[0], acc[1] + p[1]]);
        let n = cut.links.len() as f32;
        let insert = [average[0] / n, average[1] / n];
        reroute.location = [insert[0] / ui_scale, insert[1] / ui_scale];
        // Attach to the topmost frame containing the insert point.
        for (frame, bounds) in frame_bounds.iter().rev() {
            if insert[0] >= bounds[0] && insert[0] <= bounds[2]
                && insert[1] >= bounds[1] && insert[1] <= bounds[3]
            {
                reroute.parent_frame = Some(frame.clone());
                break;
            }
        }
        let reroute_name = reroute.name.clone();
        tree.nodes.push(reroute);
        if intersection_count == 1 {
            tree.active_node = Some(reroute_name.clone());
        }
        let all_muted = cut.links.iter().all(|(i, _)| tree.links[*i].muted);
        tree.links.push(Link {
            from_node: cut.from_node.clone(),
            from_socket: cut.from_socket.clone(),
            to_node: reroute_name.clone(),
            to_socket: "Input".into(),
            muted: all_muted,
            hidden_or_dimmed: false,
            samples: Vec::new(),
        });
        for (index, _) in &cut.links {
            tree.links[*index].from_node = reroute_name.clone();
            tree.links[*index].from_socket = "Output".into();
        }
        created += 1;
    }
    RerouteOutcome::Finished { reroutes_created: created, intersections: intersection_count }
}

pub fn node_group_add_poll(
    tree_type: i32,
    group_type: i32,
    group_poll_ok: bool,
    disabled_hint: Option<&str>,
    tree_name: &str,
    group_name: &str,
) -> Result<(), String> {
    if group_type != tree_type {
        return Err(String::new());
    }
    if !group_poll_ok {
        return Err(match disabled_hint {
            Some(hint) => {
                format!("Cannot add node group '{group_name}' to '{tree_name}':\n  {hint}")
            }
            None => format!("Cannot add node group '{group_name}' to '{tree_name}'"),
        });
    }
    Ok(())
}

pub fn node_add_group_poll(editable: bool, tree_type: i32) -> Result<(), &'static str> {
    if !editable {
        return Err("");
    }
    if tree_type == NTREE_CUSTOM {
        return Err("Adding node groups isn't supported for custom (Python defined) node trees");
    }
    Ok(())
}

pub fn node_swap_group_poll(
    editable: bool,
    tree_type: i32,
    selected_count: usize,
) -> Result<(), &'static str> {
    node_add_group_poll(editable, tree_type)?;
    if selected_count == 0 {
        return Err("No nodes selected.");
    }
    Ok(())
}

/// Add a group node referencing `group_name`; the data-block selector is
/// hidden unless requested (assets) and width comes from the group.
pub fn add_group_node(
    tree: &mut NodeTree,
    group_idname: &str,
    group_name: &str,
    group_width: f32,
    show_datablock: bool,
    cursor: [f32; 2],
    ui_scale: f32,
) -> String {
    let name = add_node(tree, group_idname, cursor, ui_scale);
    if let Some(node) = tree.node_mut(&name) {
        node.name = group_name.to_string();
        node.referenced_id = Some(group_name.to_string());
        node.width = group_width;
        node.show_options = show_datablock;
    }
    tree.active_node = Some(group_name.to_string());
    group_name.to_string()
}

pub fn node_add_group_asset_description(description: Option<&str>) -> String {
    description.unwrap_or("").to_string()
}

/// Swap plan: delegate to the swap operator with the group assigned via a
/// settings expression referencing the group by index.
pub fn swap_group_asset_setting_value(node_group_index: usize) -> String {
    format!("bpy.data.node_groups[{node_group_index}]")
}

pub fn node_add_object_poll(editable: bool, tree_type: i32) -> bool {
    editable && (tree_type == NTREE_GEOMETRY || tree_type == NTREE_COMPOSIT)
}
pub fn node_add_collection_poll(editable: bool, tree_type: i32) -> bool {
    editable && tree_type == NTREE_GEOMETRY
}
pub fn node_add_mask_poll(editable: bool, tree_type: i32) -> bool {
    editable && tree_type == NTREE_COMPOSIT
}
pub fn node_add_material_poll(editable: bool, tree_type: i32) -> bool {
    editable && tree_type == NTREE_GEOMETRY
}
pub fn node_add_import_node_poll(editable: bool, tree_type: i32) -> bool {
    editable && (tree_type == NTREE_GEOMETRY || tree_type == NTREE_COMPOSIT)
}
pub fn node_add_color_poll(editable: bool, tree_type: i32) -> bool {
    editable
        && (tree_type == NTREE_SHADER || tree_type == NTREE_COMPOSIT
            || tree_type == NTREE_GEOMETRY)
}
pub fn node_add_image_poll(tree_idname: Option<&str>) -> bool {
    matches!(
        tree_idname,
        Some("ShaderNodeTree" | "CompositorNodeTree" | "TextureNodeTree" | "GeometryNodeTree")
    )
}

/// Generic single-ID insertion used by object/collection/mask/material.
pub fn add_id_node(
    tree: &mut NodeTree,
    node_idname: &str,
    referenced_id: Option<&str>,
    cursor: [f32; 2],
    ui_scale: f32,
) -> Option<String> {
    let referenced = referenced_id?;
    let name = add_static_node(tree, node_idname, cursor, ui_scale);
    if let Some(node) = tree.node_mut(&name) {
        node.referenced_id = Some(referenced.to_string());
    }
    Some(name)
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeStackAnimationData {
    pub node_names: Vec<String>,
    pub duration: f32,
}

impl NodeStackAnimationData {
    pub fn new(node_names: Vec<String>) -> Self {
        Self { node_names, duration: 0.0 }
    }
    /// Advance the stack spread; returns per-node y deltas and whether the
    /// animation finished (duration past the fixed window).
    pub fn modal_step(
        &mut self,
        time_delta: f32,
        node_heights: &[f32],
        ui_scale: f32,
    ) -> (Vec<f32>, bool) {
        let prev = self.duration;
        self.duration += time_delta;
        let ease = |t: f32| {
            let t = (t / STACK_ANIM_DURATION).clamp(0.0, 1.0);
            if t < 0.5 {
                4.0 * t * t * t
            } else {
                1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
            }
        };
        let delta_factor = ease(self.duration.min(STACK_ANIM_DURATION)) - ease(prev);
        let mut stack_offset = 0.0;
        let mut deltas = Vec::new();
        for (i, _) in self.node_names.iter().enumerate() {
            deltas.push(-stack_offset);
            let height = node_heights.get(i).copied().unwrap_or(0.0);
            stack_offset += height * delta_factor / ui_scale;
        }
        (deltas, self.duration > STACK_ANIM_DURATION)
    }
}

pub fn image_node_idname(tree_type: i32, shader_is_world: bool) -> Option<&'static str> {
    match tree_type {
        NTREE_SHADER => Some(if shader_is_world {
            "SH_NODE_TEX_ENVIRONMENT"
        } else {
            "SH_NODE_TEX_IMAGE"
        }),
        NTREE_TEXTURE => Some("TEX_NODE_IMAGE"),
        NTREE_COMPOSIT => Some("CMP_NODE_IMAGE"),
        NTREE_GEOMETRY => Some("GEO_NODE_IMAGE_TEXTURE"),
        _ => None,
    }
}

/// One node per loaded image, stacked with a 20-unit initial offset; a
/// modal stack animation starts only when more than one node was added.
pub fn node_add_image_exec(
    tree: &mut NodeTree,
    tree_type: i32,
    shader_is_world: bool,
    images: &[String],
    cursor: [f32; 2],
    ui_scale: f32,
) -> Option<NodeStackAnimationData> {
    let idname = image_node_idname(tree_type, shader_is_world)?;
    let mut position = cursor;
    let mut names = Vec::new();
    for image in images {
        let name = add_static_node(tree, idname, position, ui_scale);
        if let Some(node) = tree.node_mut(&name) {
            node.referenced_id = Some(image.clone());
        }
        names.push(name);
        position[1] -= 20.0;
    }
    if names.is_empty() {
        return None;
    }
    tree.deselect_all();
    for name in &names {
        if let Some(node) = tree.node_mut(name) {
            node.selected = true;
        }
    }
    tree.active_node = Some(names[0].clone());
    if names.len() == 1 {
        Some(NodeStackAnimationData::new(Vec::new()))
    } else {
        Some(NodeStackAnimationData::new(names))
    }
}

pub fn import_node_idname(path: &str, is_geometry_tree: bool) -> Option<&'static str> {
    let lower = path.to_lowercase();
    if is_geometry_tree && lower.ends_with(".csv") {
        Some("GeometryNodeImportCSV")
    } else if is_geometry_tree && lower.ends_with(".obj") {
        Some("GeometryNodeImportOBJ")
    } else if is_geometry_tree && lower.ends_with(".ply") {
        Some("GeometryNodeImportPLY")
    } else if is_geometry_tree && lower.ends_with(".spz") {
        Some("GeometryNodeImportSPZ")
    } else if is_geometry_tree && lower.ends_with(".stl") {
        Some("GeometryNodeImportSTL")
    } else if lower.ends_with(".txt") {
        Some("GeometryNodeImportText")
    } else if is_geometry_tree && lower.ends_with(".vdb") {
        Some("GeometryNodeImportVDB")
    } else {
        None
    }
}

pub fn node_add_import_node_exec(
    tree: &mut NodeTree,
    paths: &[String],
    cursor: [f32; 2],
    ui_scale: f32,
) -> Option<NodeStackAnimationData> {
    let is_geometry = tree.tree_type == NTREE_GEOMETRY;
    let mut names = Vec::new();
    for path in paths {
        let Some(idname) = import_node_idname(path, is_geometry) else { continue };
        let name = add_node(tree, idname, cursor, ui_scale);
        if let Some(node) = tree.node_mut(&name) {
            node.inputs = vec![format!("Path={path}")];
        }
        names.push(name);
    }
    if names.is_empty() {
        return None;
    }
    tree.deselect_all();
    for name in &names {
        if let Some(node) = tree.node_mut(name) {
            node.selected = true;
        }
    }
    tree.active_node = Some(names[0].clone());
    Some(NodeStackAnimationData::new(names))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InterfaceItem {
    Socket { identifier: String, is_input: bool, selected: bool },
    Panel { selected: bool, has_header_toggle: bool, children: Vec<InterfaceItem> },
}

pub fn contains_any_selected_input(item: &InterfaceItem, parent_selected: bool) -> bool {
    match item {
        InterfaceItem::Socket { is_input, selected, .. } => {
            *is_input && (parent_selected || *selected)
        }
        InterfaceItem::Panel { selected, children, .. } => children
            .iter()
            .any(|child| contains_any_selected_input(child, parent_selected || *selected)),
    }
}

pub fn hide_unselected_sockets(
    item: &InterfaceItem,
    panels_with_header_unselected: bool,
    hidden: &mut Vec<String>,
) {
    match item {
        InterfaceItem::Socket { identifier, is_input, selected } => {
            if *is_input && !selected {
                hidden.push(identifier.clone());
            }
        }
        InterfaceItem::Panel { selected, has_header_toggle, children } => {
            let ignored = panels_with_header_unselected && *has_header_toggle;
            if !selected || ignored {
                for child in children {
                    hide_unselected_sockets(child, panels_with_header_unselected, hidden);
                }
            }
        }
    }
}

pub fn node_add_group_input_node_poll(
    editable: bool,
    root: &InterfaceItem,
) -> Result<(), &'static str> {
    if !editable {
        return Err("");
    }
    if !contains_any_selected_input(root, false) {
        return Err("No selected input sockets or panels");
    }
    Ok(())
}

pub fn node_add_group_input_node_exec(
    tree: &mut NodeTree,
    root: &InterfaceItem,
    only_selected: bool,
    all_panel_contents: bool,
    cursor: [f32; 2],
    ui_scale: f32,
) -> String {
    let name = add_node(tree, "NodeGroupInput", cursor, ui_scale);
    if only_selected {
        let mut hidden = Vec::new();
        hide_unselected_sockets(root, !all_panel_contents, &mut hidden);
        hidden.push("__extend__".to_string());
        if let Some(node) = tree.node_mut(&name) {
            node.hidden_sockets = hidden;
        }
    }
    name
}

pub fn color_node_idname(tree_type: i32) -> Option<&'static str> {
    match tree_type {
        NTREE_SHADER => Some("ShaderNodeRGB"),
        NTREE_COMPOSIT => Some("CompositorNodeRGB"),
        NTREE_GEOMETRY => Some("FunctionNodeInputColor"),
        _ => None,
    }
}

/// sRGB to linear approximation for the gamma flag.
pub fn srgb_to_scene_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn node_add_color_exec(
    tree: &mut NodeTree,
    mut color: [f32; 4],
    gamma: bool,
    has_alpha: bool,
    cursor: [f32; 2],
    ui_scale: f32,
) -> Option<([f32; 4], String)> {
    if !has_alpha {
        color[3] = 1.0;
    }
    if gamma {
        for channel in &mut color[..3] {
            *channel = srgb_to_scene_linear(*channel);
        }
    }
    let idname = color_node_idname(tree.tree_type)?;
    let name = add_node(tree, idname, cursor, ui_scale);
    Some((color, name))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTreePlan {
    pub name: String,
    pub type_idname: String,
}

pub fn new_node_tree_exec(
    requested_type: Option<&str>,
    space_tree_idname: Option<&str>,
    known_types: &[(&str, &str)],
    requested_name: Option<&str>,
) -> Result<NewTreePlan, String> {
    let idname = match requested_type.or(space_tree_idname) {
        Some(idname) => idname,
        None => return Err(String::new()),
    };
    let Some((_, ui_name)) = known_types.iter().find(|(id, _)| *id == idname) else {
        return Err(format!("Node tree type {idname} undefined"));
    };
    Ok(NewTreePlan {
        name: requested_name.unwrap_or(ui_name).to_string(),
        type_idname: idname.to_string(),
    })
}

pub fn new_compositing_node_group_name(name_set: bool, name: &str) -> String {
    if name_set {
        name.to_string()
    } else {
        "Compositor Nodes".to_string()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceSocketDef {
    pub name: &'static str,
    pub socket_type: &'static str,
    pub is_input: bool,
}

/// Interface of a fresh sequencer compositor group: effect inputs depend
/// on how many inputs the strip has; modifiers take image and mask.
pub fn initialize_compositor_sequencer_interface(
    for_effect: bool,
    effect_input_count: usize,
) -> Vec<InterfaceSocketDef> {
    let mut sockets = Vec::new();
    if for_effect {
        if effect_input_count == 2 {
            sockets.push(InterfaceSocketDef {
                name: "Input 1", socket_type: "NodeSocketColor", is_input: true });
            sockets.push(InterfaceSocketDef {
                name: "Input 2", socket_type: "NodeSocketColor", is_input: true });
        } else if effect_input_count == 1 {
            sockets.push(InterfaceSocketDef {
                name: "Input", socket_type: "NodeSocketColor", is_input: true });
        }
        sockets.push(InterfaceSocketDef {
            name: "Effect Fader", socket_type: "NodeSocketFloat", is_input: true });
    } else {
        sockets.push(InterfaceSocketDef {
            name: "Image", socket_type: "NodeSocketColor", is_input: true });
        sockets.push(InterfaceSocketDef {
            name: "Mask", socket_type: "NodeSocketColor", is_input: true });
    }
    sockets.push(InterfaceSocketDef {
        name: "Image", socket_type: "NodeSocketColor", is_input: false });
    sockets
}

/// Group input/output node placement for the sequencer group.
pub fn sequencer_group_io_locations(input_width: f32) -> ([f32; 2], [f32; 2]) {
    ([-150.0 - input_width, 0.0], [200.0, 0.0])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequencerAssign {
    None,
    EffectData,
    NewModifier,
    ExistingModifier,
}

pub fn sequencer_group_assignment(
    strip_is_compositor_effect: bool,
    has_effect_data: bool,
    has_active_compositor_modifier: bool,
    strip_is_sound: bool,
) -> SequencerAssign {
    if strip_is_sound {
        return SequencerAssign::None;
    }
    if strip_is_compositor_effect && has_effect_data {
        return SequencerAssign::EffectData;
    }
    if has_active_compositor_modifier {
        SequencerAssign::ExistingModifier
    } else {
        SequencerAssign::NewModifier
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operator_table() {
        assert_eq!(OPERATORS.len(), 16);
        assert!(OPERATORS[0].depends_on_cursor);
        assert_eq!(OPERATORS[12].properties[1].default_string, "NodeTree");
        assert_eq!(OPERATORS[15].properties[0].default_string,
                   "Sequencer Compositor Nodes");
    }

    #[test]
    fn reroute_cut() {
        let mut tree = NodeTree {
            tree_type: NTREE_GEOMETRY,
            nodes: vec![Node::new("A"), Node::new("B")],
            links: vec![Link {
                from_node: "A".into(), from_socket: "Out".into(),
                to_node: "B".into(), to_socket: "In".into(),
                muted: true, hidden_or_dimmed: false,
                samples: vec![[0.0, 0.0], [100.0, 0.0]],
            }],
            ..Default::default()
        };
        tree.nodes[0].name = "A".into();
        tree.nodes[1].name = "B".into();
        let outcome = add_reroute_exec(&mut tree, &[[50.0, -10.0], [50.0, 10.0]], 1.0, &[]);
        assert_eq!(outcome, RerouteOutcome::Finished { reroutes_created: 1, intersections: 1 });
        assert_eq!(tree.links[0].from_node, "Reroute.1");
        assert!(tree.links[1].muted);
        assert_eq!(add_reroute_exec(&mut tree, &[], 1.0, &[]), RerouteOutcome::PassThrough);
    }

    #[test]
    fn polls_and_import() {
        assert!(node_add_object_poll(true, NTREE_COMPOSIT));
        assert!(!node_add_collection_poll(true, NTREE_COMPOSIT));
        assert_eq!(import_node_idname("mesh.OBJ", true), Some("GeometryNodeImportOBJ"));
        assert_eq!(import_node_idname("notes.txt", false), Some("GeometryNodeImportText"));
        assert_eq!(import_node_idname("mesh.obj", false), None);
        assert_eq!(node_swap_group_poll(true, NTREE_GEOMETRY, 0),
                   Err("No nodes selected."));
    }

    #[test]
    fn group_input_and_color() {
        let root = InterfaceItem::Panel {
            selected: false,
            has_header_toggle: false,
            children: vec![
                InterfaceItem::Socket { identifier: "A".into(), is_input: true, selected: true },
                InterfaceItem::Socket { identifier: "B".into(), is_input: true, selected: false },
            ],
        };
        let mut tree = NodeTree { tree_type: NTREE_GEOMETRY, ..Default::default() };
        let name = node_add_group_input_node_exec(&mut tree, &root, true, false, [0.0, 0.0], 1.0);
        assert_eq!(tree.nodes[0].hidden_sockets, vec!["B".to_string(), "__extend__".into()]);
        assert_eq!(name, "NodeGroupInput");
        let (color, _) = node_add_color_exec(
            &mut tree, [0.5, 0.5, 0.5, 0.25], false, false, [0.0, 0.0], 1.0).unwrap();
        assert_eq!(color[3], 1.0);
    }

    #[test]
    fn sequencer_interface() {
        let effect = initialize_compositor_sequencer_interface(true, 2);
        assert_eq!(effect.len(), 4);
        assert_eq!(effect[2].name, "Effect Fader");
        let modifier = initialize_compositor_sequencer_interface(false, 0);
        assert_eq!(modifier.iter().map(|s| s.name).collect::<Vec<_>>(),
                   vec!["Image", "Mask", "Image"]);
    }
}
