//! Node-group operators ("node tools"): register geometry node
//! groups/assets as operators, catalog menu tree, run execution.
//! Registration/idname/hash/tree logic is real; node evaluation,
//! depsgraph building and RNA struct generation are recorded.
pub const ORIGINAL_PATH: &str = "source/blender/editors/geometry/node_group_operator.cc";
pub const ORIGINAL_LINES: u32 = 2181;
pub const STATUS: &str =
    "written-partial: geometry-nodes evaluation, extra depsgraph, asset downloading and generated RNA structs recorded as actions";

use std::collections::BTreeMap;

// ---- trait flags ----
pub const GEO_NODE_ASSET_TOOL: u32 = 1 << 0;
pub const GEO_NODE_ASSET_OBJECT: u32 = 1 << 1;
pub const GEO_NODE_ASSET_EDIT: u32 = 1 << 2;
pub const GEO_NODE_ASSET_SCULPT: u32 = 1 << 3;
pub const GEO_NODE_ASSET_PAINT: u32 = 1 << 4;
pub const GEO_NODE_ASSET_MESH: u32 = 1 << 5;
pub const GEO_NODE_ASSET_CURVE: u32 = 1 << 6;
pub const GEO_NODE_ASSET_POINTCLOUD: u32 = 1 << 7;
pub const GEO_NODE_ASSET_GREASE_PENCIL: u32 = 1 << 8;
pub const GEO_NODE_ASSET_CURSOR: u32 = 1 << 9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType { Mesh, Curves, PointCloud, GreasePencil, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectMode {
    Object, Edit, Sculpt, SculptCurves, SculptGreasePencil,
    PaintGreasePencil, VertexPaint, WeightPaint, Other,
}
pub fn asset_flag_for_context(object_type: ObjectType, mode: ObjectMode) -> u32 {
    let (type_flag, modes): (u32, &[(ObjectMode, u32)]) = match object_type {
        ObjectType::Mesh => (GEO_NODE_ASSET_MESH, &[
            (ObjectMode::Object, GEO_NODE_ASSET_OBJECT),
            (ObjectMode::Edit, GEO_NODE_ASSET_EDIT),
            (ObjectMode::Sculpt, GEO_NODE_ASSET_SCULPT),
        ]),
        ObjectType::Curves => (GEO_NODE_ASSET_CURVE, &[
            (ObjectMode::Object, GEO_NODE_ASSET_OBJECT),
            (ObjectMode::Edit, GEO_NODE_ASSET_EDIT),
            (ObjectMode::SculptCurves, GEO_NODE_ASSET_SCULPT),
        ]),
        ObjectType::PointCloud => (GEO_NODE_ASSET_POINTCLOUD, &[
            (ObjectMode::Object, GEO_NODE_ASSET_OBJECT),
            (ObjectMode::Edit, GEO_NODE_ASSET_EDIT),
        ]),
        ObjectType::GreasePencil => (GEO_NODE_ASSET_GREASE_PENCIL, &[
            (ObjectMode::Object, GEO_NODE_ASSET_OBJECT),
            (ObjectMode::Edit, GEO_NODE_ASSET_EDIT),
            (ObjectMode::SculptGreasePencil, GEO_NODE_ASSET_SCULPT),
            (ObjectMode::PaintGreasePencil, GEO_NODE_ASSET_PAINT),
        ]),
        ObjectType::Other => return 0,
    };
    for (m, flag) in modes {
        if *m == mode { return GEO_NODE_ASSET_TOOL | flag | type_flag; }
    }
    0
}
pub fn get_builtin_menus(object_type: ObjectType, mode: ObjectMode) -> Vec<&'static str> {
    match (object_type, mode) {
        (ObjectType::Mesh, ObjectMode::Object) => vec!["VIEW3D_MT_object"],
        (ObjectType::Mesh, ObjectMode::Edit) => vec!["VIEW3D_MT_edit_mesh"],
        (ObjectType::Mesh, ObjectMode::Sculpt) => vec!["VIEW3D_MT_sculpt"],
        (ObjectType::Mesh, ObjectMode::VertexPaint) => vec!["VIEW3D_MT_paint_vertex"],
        (ObjectType::Mesh, ObjectMode::WeightPaint) => vec!["VIEW3D_MT_paint_weight"],
        (ObjectType::Curves, ObjectMode::Object) => vec!["VIEW3D_MT_object"],
        (ObjectType::Curves, ObjectMode::Edit) => vec!["VIEW3D_MT_edit_curves"],
        (ObjectType::Curves, ObjectMode::SculptCurves) => vec!["VIEW3D_MT_sculpt_curves"],
        (ObjectType::PointCloud, _) => vec!["VIEW3D_MT_object"],
        (ObjectType::GreasePencil, ObjectMode::Object) => vec!["VIEW3D_MT_object"],
        (ObjectType::GreasePencil, ObjectMode::Edit) => vec!["VIEW3D_MT_edit_grease_pencil"],
        (ObjectType::GreasePencil, ObjectMode::SculptGreasePencil) =>
            vec!["VIEW3D_MT_sculpt_grease_pencil"],
        (ObjectType::GreasePencil, ObjectMode::PaintGreasePencil) =>
            vec!["VIEW3D_MT_paint_grease_pencil"],
        _ => Vec::new(),
    }
}
// ---- errors / registration data ----
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ErrorsForType {
    pub duplicate_count: i32,
    pub is_builtin_operator: bool,
    pub invalid_metadata: bool,
    pub idname_validation_errors: Vec<String>,
    pub invalid_input_metadata_errors: Vec<String>,
}
impl ErrorsForType {
    pub fn has_errors(&self) -> bool {
        self.duplicate_count > 0 || self.is_builtin_operator || self.invalid_metadata
            || !self.idname_validation_errors.is_empty()
            || !self.invalid_input_metadata_errors.is_empty()
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TypeTreeItem {
    pub name: String,
    pub types: Vec<String>, // operator idnames
    pub children: Vec<TypeTreeItem>,
}
impl TypeTreeItem {
    pub fn find_child(&self, name: &str) -> Option<&TypeTreeItem> {
        self.children.iter().find(|c| c.name == name)
    }
    pub fn ensure_child(&mut self, name: &str) -> &mut TypeTreeItem {
        if let Some(pos) = self.children.iter().position(|c| c.name == name) {
            return &mut self.children[pos];
        }
        self.children.push(TypeTreeItem { name: name.to_string(), ..Default::default() });
        self.children.last_mut().unwrap()
    }
    pub fn find_tree_node(&self, path: &[&str]) -> Option<&TypeTreeItem> {
        let mut node = self;
        for part in path {
            node = node.find_child(part)?;
        }
        Some(node)
    }
    pub fn all_types(&self) -> Vec<&str> {
        let mut out: Vec<&str> = self.types.iter().map(String::as_str).collect();
        for child in &self.children { out.extend(child.all_types()); }
        out
    }
}
pub fn tree_add_type(roots: &mut Vec<TypeTreeItem>, catalog_path: &str, idname: &str) {
    let parts: Vec<&str> = catalog_path.split('/').filter(|p| !p.is_empty()).collect();
    if parts.is_empty() { return; }
    let root_pos = match roots.iter().position(|r| r.name == parts[0]) {
        Some(pos) => pos,
        None => {
            roots.push(TypeTreeItem { name: parts[0].to_string(), ..Default::default() });
            roots.len() - 1
        }
    };
    let mut node = &mut roots[root_pos];
    for part in &parts[1..] {
        node = node.ensure_child(part);
    }
    node.types.push(idname.to_string());
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegistrationData {
    pub local_types: Vec<String>,
    pub unassigned_types: Vec<String>,
    pub menu_path_tree_roots: Vec<TypeTreeItem>,
    pub errors_by_idname: BTreeMap<String, ErrorsForType>,
}
// ---- operator type data ----
#[derive(Clone, Debug, PartialEq)]
pub enum GroupRef {
    Asset { library_type: i32, library_id: Option<String>, relative_id: Option<String> },
    Local { session_uid: u32 },
}
#[derive(Clone, Debug, PartialEq)]
pub struct OperatorTypeData {
    pub name: String,
    pub idname: String,
    pub custom_idname: String,
    pub description: String,
    pub flag: u32,
    pub catalog_path: String,
    pub group_ref: GroupRef,
    pub asset_needs_downloading: bool,
    pub hash: (u64, u64),
    pub inputs: Vec<NodeInput>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct NodeInput {
    pub name: String,
    pub socket_type: SocketType,
    pub is_attribute_name: bool,
    pub enum_items: Vec<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketType {
    Float, Int, Bool, Vector, Color, String, Geometry, Object,
    Material, Image, Collection, Texture, Menu,
}
pub fn socket_type_to_id_type(socket: SocketType) -> Option<&'static str> {
    Some(match socket {
        SocketType::Object => "Object",
        SocketType::Material => "Material",
        SocketType::Image => "Image",
        SocketType::Collection => "Collection",
        SocketType::Texture => "Texture",
        _ => return None,
    })
}
fn fnv1a(bytes: &[u8], mut hash: u64) -> u64 {
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}
impl OperatorTypeData {
    /// ensure_hash: 128-bit hash over identity fields (xxh3 upstream;
    /// FNV pair here — equality semantics are what registration uses).
    pub fn ensure_hash(&mut self) {
        let mut lo = 0xcbf29ce484222325u64;
        let mut hi = 0x84222325cbf29ce4u64;
        for part in [&self.name, &self.description, &self.catalog_path] {
            lo = fnv1a(part.as_bytes(), lo);
            hi = fnv1a(part.as_bytes(), hi ^ lo);
        }
        lo = fnv1a(&self.flag.to_le_bytes(), lo);
        match &self.group_ref {
            GroupRef::Asset { library_type, library_id, relative_id } => {
                lo = fnv1a(&library_type.to_le_bytes(), lo);
                if let Some(id) = library_id { hi = fnv1a(id.as_bytes(), hi); }
                if let Some(id) = relative_id { hi = fnv1a(id.as_bytes(), hi); }
            }
            GroupRef::Local { session_uid } => {
                lo = fnv1a(&session_uid.to_le_bytes(), lo);
            }
        }
        self.hash = (lo, hi);
    }
    pub fn from_group(
        name: &str, custom_idname: Option<&str>, description: &str,
        flag: u32, session_uid: u32, inputs: Vec<NodeInput>,
        errors: &mut BTreeMap<String, ErrorsForType>,
    ) -> Option<OperatorTypeData> {
        let custom = custom_idname?;
        let idname = operator_idname_get(custom, Some(errors))?;
        let mut data = OperatorTypeData {
            name: name.to_string(), idname, custom_idname: custom.to_string(),
            description: description.to_string(), flag, catalog_path: String::new(),
            group_ref: GroupRef::Local { session_uid },
            asset_needs_downloading: false, hash: (0, 0), inputs,
        };
        data.ensure_hash();
        Some(data)
    }
    pub fn from_asset(
        name: &str, metadata: &AssetMetadata, catalog_path: &str,
        group_ref: GroupRef, needs_downloading: bool,
        errors: &mut BTreeMap<String, ErrorsForType>,
    ) -> Option<OperatorTypeData> {
        let custom = metadata.node_tool_idname.as_deref()?;
        let idname = operator_idname_get(custom, Some(errors))?;
        let mut data = OperatorTypeData {
            name: name.to_string(), idname, custom_idname: custom.to_string(),
            description: metadata.description.clone().unwrap_or_default(),
            flag: metadata.traits_flag, catalog_path: catalog_path.to_string(),
            group_ref, asset_needs_downloading: needs_downloading,
            hash: (0, 0), inputs: metadata.inputs.clone(),
        };
        data.ensure_hash();
        Some(data)
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetMetadata {
    pub node_tool_idname: Option<String>,
    pub description: Option<String>,
    pub traits_flag: u32,
    pub inputs: Vec<NodeInput>,
}
/// WM_operator_idname_ok + WM_operator_bl_idname: custom idnames use
/// "category.name" form and become "CATEGORY_OT_name".
pub fn operator_idname_get(
    custom_idname: &str, errors: Option<&mut BTreeMap<String, ErrorsForType>>,
) -> Option<String> {
    let valid = {
        let mut parts = custom_idname.splitn(2, '.');
        match (parts.next(), parts.next()) {
            (Some(cat), Some(name)) => {
                !cat.is_empty() && !name.is_empty()
                    && cat.chars().all(|c| c.is_ascii_lowercase() || c == '_')
                    && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            }
            _ => false,
        }
    };
    if !valid {
        if let Some(errors) = errors {
            errors.entry(custom_idname.to_string()).or_default()
                .idname_validation_errors
                .push(format!("Invalid operator idname: {custom_idname}"));
        }
        return None;
    }
    let (cat, name) = custom_idname.split_once('.').unwrap();
    Some(format!("{}_OT_{}", cat.to_ascii_uppercase(), name))
}
pub fn custom_idname_for_asset(metadata: &AssetMetadata) -> Option<&str> {
    metadata.node_tool_idname.as_deref()
}
// ---- registration diff ----
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegisteredOperator {
    pub idname: String,
    pub is_node_tool: bool,
    pub hash: (u64, u64),
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegistrationPlan {
    pub to_register: Vec<String>,
    pub to_remove: Vec<String>,
    pub unchanged: Vec<String>,
}
/// register_node_group_operators core diff: new/changed types are
/// (re)registered, stale node-tool types removed, builtin idname
/// collisions recorded as errors.
pub fn plan_registration(
    existing: &[RegisteredOperator],
    desired: &[OperatorTypeData],
    errors: &mut BTreeMap<String, ErrorsForType>,
) -> RegistrationPlan {
    let mut plan = RegistrationPlan::default();
    let mut seen: Vec<&str> = Vec::new();
    for data in desired {
        if seen.contains(&data.idname.as_str()) {
            errors.entry(data.idname.clone()).or_default().duplicate_count += 1;
            continue;
        }
        seen.push(&data.idname);
        match existing.iter().find(|e| e.idname == data.idname) {
            Some(existing_op) if !existing_op.is_node_tool => {
                errors.entry(data.idname.clone()).or_default().is_builtin_operator = true;
            }
            Some(existing_op) if existing_op.hash == data.hash => {
                plan.unchanged.push(data.idname.clone());
            }
            Some(_) => {
                plan.to_remove.push(data.idname.clone());
                plan.to_register.push(data.idname.clone());
            }
            None => plan.to_register.push(data.idname.clone()),
        }
    }
    for existing_op in existing {
        if existing_op.is_node_tool && !seen.contains(&existing_op.idname.as_str()) {
            plan.to_remove.push(existing_op.idname.clone());
        }
    }
    plan
}
pub fn get_node_tools_type_data(
    types: Vec<OperatorTypeData>, local_idnames: &[&str],
) -> RegistrationData {
    let mut data = RegistrationData::default();
    for ty in &types {
        if local_idnames.contains(&ty.idname.as_str()) {
            data.local_types.push(ty.idname.clone());
        } else if ty.catalog_path.is_empty() {
            data.unassigned_types.push(ty.idname.clone());
        } else {
            tree_add_type(&mut data.menu_path_tree_roots, &ty.catalog_path, &ty.idname);
        }
    }
    data
}
// ---- operator definition / properties ----
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_NODE_TOOL: u32 = 1 << 2;
pub const OPTYPE_DEPENDS_ON_CURSOR: u32 = 1 << 3;
#[derive(Clone, Debug, PartialEq)]
pub struct NodeToolOperatorType {
    pub name: String, pub idname: String, pub description: Option<String>,
    pub flag: u32, pub properties: Vec<String>,
}
pub fn register_node_tool(data: &OperatorTypeData) -> NodeToolOperatorType {
    let mut flag = OPTYPE_REGISTER | OPTYPE_UNDO | OPTYPE_NODE_TOOL;
    if data.flag & GEO_NODE_ASSET_CURSOR != 0 {
        flag |= OPTYPE_DEPENDS_ON_CURSOR;
    }
    NodeToolOperatorType {
        name: data.name.clone(), idname: data.idname.clone(),
        description: if data.description.is_empty() { None }
                     else { Some(data.description.clone()) },
        flag,
        properties: create_inputs_srna(&data.inputs),
    }
}
/// Generated RNA property identifiers for node inputs: value props,
/// attribute-name toggles and menu enums.
pub fn create_inputs_srna(inputs: &[NodeInput]) -> Vec<String> {
    let mut props = Vec::new();
    for (i, input) in inputs.iter().enumerate() {
        props.push(format!("input_{i}"));
        if input.is_attribute_name {
            props.push(format!("input_{i}_use_attribute"));
            props.push(format!("input_{i}_attribute_name"));
        }
        if input.socket_type == SocketType::Menu {
            props.push(format!("input_{i}_menu"));
        }
    }
    props
}
pub fn get_input_enum_items(input: &NodeInput) -> Vec<(i32, String)> {
    input.enum_items.iter().enumerate()
        .map(|(i, name)| (i as i32, name.clone())).collect()
}
// ---- execution (recorded) ----
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    GatherInputIds(Vec<String>),
    BuildExtraDepsgraph,
    EvaluateNodeGroup(String),
    StoreResultGeometry(usize),
    TagGeometry(usize),
    NotifyGeomData,
    DownloadAsset(String),
    ReportError(String),
}
pub fn object_has_editable_data(is_geometry_type: bool, is_linked: bool) -> bool {
    is_geometry_type && !is_linked
}
pub fn gather_supported_objects(
    objects: &[(usize, ObjectType, bool)], active_type: ObjectType,
) -> Vec<usize> {
    objects.iter()
        .filter(|(_, ty, editable)| *ty == active_type && *editable)
        .map(|(id, _, _)| *id).collect()
}
pub fn gather_node_group_ids(referenced_ids: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in referenced_ids {
        if !out.contains(id) { out.push(id.clone()); }
    }
    out
}
pub fn run_node_group_exec(
    data: &OperatorTypeData, supported_objects: &[usize],
    referenced_ids: &[String],
) -> Result<Vec<Action>, String> {
    if data.asset_needs_downloading {
        return Ok(vec![Action::DownloadAsset(data.idname.clone())]);
    }
    if supported_objects.is_empty() {
        return Err("No supported objects".to_string());
    }
    let mut actions = vec![
        Action::GatherInputIds(gather_node_group_ids(referenced_ids)),
        Action::BuildExtraDepsgraph,
        Action::EvaluateNodeGroup(data.idname.clone()),
    ];
    for &object in supported_objects {
        actions.push(Action::StoreResultGeometry(object));
        actions.push(Action::TagGeometry(object));
    }
    actions.push(Action::NotifyGeomData);
    Ok(actions)
}
pub fn run_node_group_poll(data: &OperatorTypeData, context_flag: u32) -> bool {
    context_flag != 0 && data.flag & context_flag == context_flag
}
// ---- shape keys as attributes ----
pub fn shape_key_attribute_name(key_block_name: &str) -> String {
    format!(".shape_key_{key_block_name}")
}
pub fn add_shape_keys_as_attributes(key_blocks: &[&str]) -> Vec<String> {
    key_blocks.iter().map(|name| shape_key_attribute_name(name)).collect()
}
pub fn remove_shape_key_attributes(attributes: &mut Vec<String>, key_blocks: &[&str]) {
    let names = add_shape_keys_as_attributes(key_blocks);
    attributes.retain(|a| !names.contains(a));
}
// ---- menus ----
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuType {
    pub idname: &'static str, pub label: &'static str, pub poll: &'static str,
}
pub fn node_group_operator_assets_menu() -> MenuType {
    MenuType { idname: "GEO_MT_node_operator_catalog_assets",
               label: "Node Tools", poll: "asset_menu_poll" }
}
pub fn node_group_operator_assets_menu_unassigned() -> MenuType {
    MenuType { idname: "GEO_MT_node_operator_catalog_assets_unassigned",
               label: "Unassigned", poll: "asset_menu_poll" }
}
pub fn menu_operators_poll(node: &TypeTreeItem, poll: impl Fn(&str) -> bool) -> bool {
    node.types.iter().any(|id| poll(id))
        || node.children.iter().any(|child| menu_operators_poll(child, &poll))
}
pub fn ui_template_node_operator_registration_errors(
    errors: &BTreeMap<String, ErrorsForType>,
) -> Vec<String> {
    let mut lines = Vec::new();
    for (idname, err) in errors {
        if err.duplicate_count > 0 {
            lines.push(format!("{idname}: duplicate operator ({}x)", err.duplicate_count + 1));
        }
        if err.is_builtin_operator {
            lines.push(format!("{idname}: conflicts with builtin operator"));
        }
        for msg in &err.idname_validation_errors {
            lines.push(format!("{idname}: {msg}"));
        }
    }
    lines
}
#[cfg(test)]
mod tests {
    use super::*;
    fn data(idname_custom: &str, uid: u32) -> OperatorTypeData {
        let mut errors = BTreeMap::new();
        OperatorTypeData::from_group("Tool", Some(idname_custom), "desc",
            GEO_NODE_ASSET_TOOL, uid, Vec::new(), &mut errors).unwrap()
    }
    #[test]
    fn idname_conversion_and_validation() {
        assert_eq!(operator_idname_get("mesh.my_tool", None).as_deref(),
                   Some("MESH_OT_my_tool"));
        let mut errors = BTreeMap::new();
        assert!(operator_idname_get("Bad Name", Some(&mut errors)).is_none());
        assert!(errors.values().next().unwrap().has_errors());
    }
    #[test]
    fn registration_diff() {
        let desired = vec![data("mesh.tool_a", 1), data("mesh.tool_b", 2)];
        let existing = vec![
            RegisteredOperator { idname: "MESH_OT_tool_a".into(), is_node_tool: true,
                                 hash: desired[0].hash },
            RegisteredOperator { idname: "MESH_OT_stale".into(), is_node_tool: true,
                                 hash: (0, 0) },
        ];
        let mut errors = BTreeMap::new();
        let plan = plan_registration(&existing, &desired, &mut errors);
        assert_eq!(plan.unchanged, vec!["MESH_OT_tool_a"]);
        assert_eq!(plan.to_register, vec!["MESH_OT_tool_b"]);
        assert_eq!(plan.to_remove, vec!["MESH_OT_stale"]);
    }
    #[test]
    fn catalog_tree() {
        let mut roots = Vec::new();
        tree_add_type(&mut roots, "Mesh/Transform", "MESH_OT_a");
        tree_add_type(&mut roots, "Mesh/Transform", "MESH_OT_b");
        tree_add_type(&mut roots, "Curve", "CURVE_OT_c");
        assert_eq!(roots[0].all_types().len(), 2);
        assert!(roots[0].find_tree_node(&["Transform"]).is_some());
    }
    #[test]
    fn context_flags() {
        let flag = asset_flag_for_context(ObjectType::Mesh, ObjectMode::Edit);
        assert_eq!(flag, GEO_NODE_ASSET_TOOL | GEO_NODE_ASSET_EDIT | GEO_NODE_ASSET_MESH);
        assert_eq!(asset_flag_for_context(ObjectType::Other, ObjectMode::Object), 0);
    }
}
