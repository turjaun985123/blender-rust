//! Node editor breadcrumb (context path) construction for shader,
//! compositor and geometry trees, including group navigation menus.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_context_path.cc";
pub const ORIGINAL_LINES: u32 = 362;
pub const STATUS: &str =
    "written-partial: RNA pointers and layout buttons modelled as path items; Freestyle branch included as data";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    None,
    Package,
    Linked,
    AssetManager,
    NodeTree,
    Scene,
    SeqStrip,
    NodeCompositing,
    GeometryNodes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct IdFlags {
    pub packed: bool,
    pub linked: bool,
    pub asset: bool,
    pub missing: bool,
}

pub fn node_tree_icon(flags: IdFlags) -> Icon {
    if flags.packed {
        Icon::Package
    } else if flags.linked {
        Icon::Linked
    } else if flags.asset {
        Icon::AssetManager
    } else {
        Icon::NodeTree
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupNodeRef {
    pub name: String,
    pub tree_name: String,
    pub is_group: bool,
    pub is_custom_group: bool,
    pub has_id: bool,
    pub id_flags: IdFlags,
}

pub fn node_group_is_enterable(node: &GroupNodeRef) -> bool {
    node.is_group && !node.is_custom_group && node.has_id && !node.id_flags.missing
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeRef {
    pub name: String,
    pub id_flags: IdFlags,
    pub group_nodes: Vec<GroupNodeRef>,
}

pub fn node_tree_has_enterable_group(tree: Option<&TreeRef>) -> bool {
    match tree {
        None => false,
        Some(tree) => tree.group_nodes.iter().any(node_group_is_enterable),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathAction {
    /// Clicking jumps back to the tree at this path index.
    TreePathParent(usize),
    /// Dropdown listing enterable groups of this tree.
    NavigateMenu(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextPathItem {
    pub rna_type: &'static str,
    pub name: String,
    pub icon: Icon,
    pub click: Option<PathAction>,
    pub menu: Option<PathAction>,
}

fn item(rna_type: &'static str, name: &str, icon: Icon) -> ContextPathItem {
    ContextPathItem {
        rna_type,
        name: name.to_string(),
        icon,
        click: None,
        menu: None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectType {
    Mesh,
    Curves,
    Lamp,
    CurvesLegacy,
    Font,
    Surf,
    Other,
}

pub fn context_path_add_object_data(
    path: &mut Vec<ContextPathItem>,
    object_type: ObjectType,
    data_name: Option<&str>,
) {
    let Some(data_name) = data_name else { return };
    let rna_type = match object_type {
        ObjectType::Mesh => "Mesh",
        ObjectType::Curves => "Curves",
        ObjectType::Lamp => "Light",
        ObjectType::CurvesLegacy | ObjectType::Font | ObjectType::Surf => "Curve",
        ObjectType::Other => return,
    };
    path.push(item(rna_type, data_name, Icon::None));
}

/// Natural (number-aware) case-insensitive ordering for group names.
pub fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let mut ai = a.chars().peekable();
    let mut bi = b.chars().peekable();
    loop {
        match (ai.peek(), bi.peek()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let na: String = std::iter::from_fn(|| {
                    ai.next_if(|c| c.is_ascii_digit())
                })
                .collect();
                let nb: String = std::iter::from_fn(|| {
                    bi.next_if(|c| c.is_ascii_digit())
                })
                .collect();
                let ord = na
                    .trim_start_matches('0')
                    .len()
                    .cmp(&nb.trim_start_matches('0').len())
                    .then_with(|| na.trim_start_matches('0').cmp(nb.trim_start_matches('0')));
                if ord != std::cmp::Ordering::Equal {
                    return ord;
                }
            }
            (Some(x), Some(y)) => {
                let ord = x.cmp(y);
                if ord != std::cmp::Ordering::Equal {
                    return ord;
                }
                ai.next();
                bi.next();
            }
        }
    }
}

/// Enterable groups of a tree, deduplicated by group tree (first node
/// wins), sorted by name; the child already in the path is highlighted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavigateEntry {
    pub group_tree: String,
    pub icon: Icon,
    pub is_current_child: bool,
}

pub fn navigate_menu_entries(
    tree: &TreeRef,
    child_tree_in_path: Option<&str>,
) -> Vec<NavigateEntry> {
    let mut seen: Vec<String> = Vec::new();
    let mut entries: Vec<NavigateEntry> = Vec::new();
    for node in tree.group_nodes.iter().filter(|n| node_group_is_enterable(n)) {
        if seen.contains(&node.tree_name) {
            continue;
        }
        seen.push(node.tree_name.clone());
        entries.push(NavigateEntry {
            is_current_child: child_tree_in_path == Some(node.tree_name.as_str()),
            icon: node_tree_icon(node.id_flags),
            group_tree: node.tree_name.clone(),
        });
    }
    entries.sort_by(|a, b| natural_cmp(&a.group_tree, &b.group_tree));
    entries
}

#[derive(Debug, Clone, Default)]
pub struct SpaceNode {
    pub pinned: bool,
    pub shader_from: ShaderFrom,
    pub compositor_sub_type: CompositorSubType,
    pub geometry_is_tool: bool,
    /// Tree path from root to the edited tree.
    pub treepath: Vec<Option<TreeRef>>,
    pub root_tree_name: Option<String>,
    pub edit_tree_name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShaderFrom {
    #[default]
    Object,
    World,
    LineStyle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CompositorSubType {
    #[default]
    Scene,
    Sequencer,
}

impl SpaceNode {
    fn in_root_tree(&self) -> bool {
        self.root_tree_name.is_some() && self.root_tree_name == self.edit_tree_name
    }
}

fn add_top_level(
    snode: &SpaceNode,
    path: &mut Vec<ContextPathItem>,
    rna_type: &'static str,
    name: &str,
    tree: Option<&TreeRef>,
) {
    let in_root = snode.in_root_tree();
    let has_group = if in_root {
        node_tree_has_enterable_group(tree)
    } else {
        true
    };
    let mut it = item(rna_type, name, Icon::None);
    if !in_root {
        it.click = Some(PathAction::TreePathParent(0));
    }
    if has_group {
        if let Some(tree) = tree {
            it.menu = Some(PathAction::NavigateMenu(tree.name.clone()));
        }
    }
    path.push(it);
}

fn add_tree_and_groups(
    snode: &SpaceNode,
    path: &mut Vec<ContextPathItem>,
    skip_base: bool,
) {
    let last = snode.treepath.len().saturating_sub(1);
    for (i, entry) in snode.treepath.iter().enumerate() {
        if skip_base && i == 0 {
            continue;
        }
        let Some(tree) = entry else { continue };
        let is_last = i == last;
        let has_group = if is_last {
            node_tree_has_enterable_group(Some(tree))
        } else {
            true
        };
        let mut it = item("NodeTree", &tree.name, node_tree_icon(tree.id_flags));
        if !is_last {
            it.click = Some(PathAction::TreePathParent(i));
        }
        if has_group {
            it.menu = Some(PathAction::NavigateMenu(tree.name.clone()));
        }
        path.push(it);
    }
}

#[derive(Debug, Clone, Default)]
pub struct ShaderContext {
    pub scene_name: Option<String>,
    pub world_name: Option<String>,
    pub object_name: Option<String>,
    pub object_type: Option<ObjectType>,
    pub object_data_name: Option<String>,
    /// Material slot comes from the object data rather than the object.
    pub material_from_data: bool,
    pub material_name: Option<String>,
    pub view_layer_name: Option<String>,
}

pub fn get_context_path_node_shader(
    snode: &SpaceNode,
    ctx: &ShaderContext,
) -> Vec<ContextPathItem> {
    let mut path = Vec::new();
    let root_tree = snode.treepath.first().and_then(|t| t.as_ref());
    if snode.pinned {
        if snode.shader_from == ShaderFrom::World {
            if let Some(scene) = &ctx.scene_name {
                path.push(item("Scene", scene, Icon::None));
                if let Some(world) = &ctx.world_name {
                    add_top_level(snode, &mut path, "World", world, root_tree);
                }
            }
            add_tree_and_groups(snode, &mut path, true);
        } else {
            add_tree_and_groups(snode, &mut path, false);
        }
        return path;
    }
    match snode.shader_from {
        ShaderFrom::Object => {
            if let Some(object) = &ctx.object_name {
                path.push(item("Object", object, Icon::None));
                if !ctx.material_from_data {
                    if let Some(ty) = ctx.object_type {
                        context_path_add_object_data(
                            &mut path,
                            ty,
                            ctx.object_data_name.as_deref(),
                        );
                    }
                }
                if let Some(material) = &ctx.material_name {
                    add_top_level(snode, &mut path, "Material", material, root_tree);
                }
            }
        }
        ShaderFrom::World => {
            if let Some(scene) = &ctx.scene_name {
                path.push(item("Scene", scene, Icon::None));
                if let Some(world) = &ctx.world_name {
                    add_top_level(snode, &mut path, "World", world, root_tree);
                }
            }
        }
        ShaderFrom::LineStyle => {
            if let Some(layer) = &ctx.view_layer_name {
                path.push(item("ViewLayer", layer, Icon::None));
            }
            if let Some(material) = &ctx.material_name {
                path.push(item("Material", material, Icon::None));
            }
        }
    }
    add_tree_and_groups(snode, &mut path, true);
    path
}

#[derive(Debug, Clone, Default)]
pub struct CompositorContext {
    pub scene_name: Option<String>,
    pub sequencer_scene_name: Option<String>,
    pub strip_name: Option<String>,
    pub strip_node_group: Option<TreeRef>,
    pub active_effect_name: Option<String>,
}

pub fn get_context_path_node_compositor(
    snode: &SpaceNode,
    ctx: &CompositorContext,
) -> Vec<ContextPathItem> {
    let mut path = Vec::new();
    if snode.pinned {
        add_tree_and_groups(snode, &mut path, false);
        return path;
    }
    if snode.compositor_sub_type == CompositorSubType::Sequencer {
        let mut skip_base = false;
        if let Some(scene) = &ctx.sequencer_scene_name {
            path.push(item("Scene", scene, Icon::Scene));
            if let Some(strip) = &ctx.strip_name {
                path.push(item("Strip", strip, Icon::SeqStrip));
                if let Some(group) = &ctx.strip_node_group {
                    add_top_level(snode, &mut path, "NodeTree", &group.name, Some(group));
                    skip_base = true;
                }
            }
        }
        add_tree_and_groups(snode, &mut path, skip_base);
        return path;
    }
    if let Some(scene) = &ctx.scene_name {
        path.push(item("Scene", scene, Icon::None));
    }
    if let Some(effect) = &ctx.active_effect_name {
        path.push(item("SceneCompositorEffect", effect, Icon::NodeCompositing));
    }
    add_tree_and_groups(snode, &mut path, false);
    path
}

#[derive(Debug, Clone, Default)]
pub struct GeometryContext {
    pub object_name: Option<String>,
    pub modifier_name: Option<String>,
}

pub fn get_context_path_node_geometry(
    snode: &SpaceNode,
    ctx: &GeometryContext,
) -> Vec<ContextPathItem> {
    let mut path = Vec::new();
    if snode.pinned || snode.geometry_is_tool {
        add_tree_and_groups(snode, &mut path, false);
        return path;
    }
    let Some(object) = &ctx.object_name else {
        add_tree_and_groups(snode, &mut path, false);
        return path;
    };
    path.push(item("Object", object, Icon::None));
    let Some(modifier) = &ctx.modifier_name else {
        add_tree_and_groups(snode, &mut path, false);
        return path;
    };
    path.push(item("Modifier", modifier, Icon::GeometryNodes));
    add_tree_and_groups(snode, &mut path, false);
    path
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeKind {
    Geometry,
    Shader,
    Compositor,
    Other,
}

pub fn context_path_for_space_node(
    kind: TreeKind,
    snode: Option<&SpaceNode>,
    shader: &ShaderContext,
    compositor: &CompositorContext,
    geometry: &GeometryContext,
) -> Vec<ContextPathItem> {
    let Some(snode) = snode else { return Vec::new() };
    match kind {
        TreeKind::Geometry => get_context_path_node_geometry(snode, geometry),
        TreeKind::Shader => get_context_path_node_shader(snode, shader),
        TreeKind::Compositor => get_context_path_node_compositor(snode, compositor),
        TreeKind::Other => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(name: &str) -> TreeRef {
        TreeRef { name: name.into(), id_flags: IdFlags::default(), group_nodes: vec![] }
    }

    #[test]
    fn icons_and_enterable() {
        assert_eq!(node_tree_icon(IdFlags { packed: true, linked: true, ..Default::default() }),
                   Icon::Package);
        assert_eq!(node_tree_icon(IdFlags::default()), Icon::NodeTree);
        assert!(!node_tree_has_enterable_group(None));
    }

    #[test]
    fn geometry_path() {
        let snode = SpaceNode {
            treepath: vec![Some(tree("Geo"))],
            root_tree_name: Some("Geo".into()),
            edit_tree_name: Some("Geo".into()),
            ..Default::default()
        };
        let ctx = GeometryContext {
            object_name: Some("Cube".into()),
            modifier_name: Some("GeometryNodes".into()),
        };
        let path = get_context_path_node_geometry(&snode, &ctx);
        assert_eq!(path.iter().map(|p| p.rna_type).collect::<Vec<_>>(),
                   vec!["Object", "Modifier", "NodeTree"]);
        assert_eq!(path[1].icon, Icon::GeometryNodes);
    }

    #[test]
    fn navigate_sort_dedupe() {
        let mk = |tree_name: &str| GroupNodeRef {
            name: tree_name.into(),
            tree_name: tree_name.into(),
            is_group: true,
            is_custom_group: false,
            has_id: true,
            id_flags: IdFlags::default(),
        };
        let t = TreeRef {
            name: "Root".into(),
            id_flags: IdFlags::default(),
            group_nodes: vec![mk("Group10"), mk("Group2"), mk("Group2")],
        };
        let entries = navigate_menu_entries(&t, Some("Group2"));
        assert_eq!(entries.iter().map(|e| e.group_tree.as_str()).collect::<Vec<_>>(),
                   vec!["Group2", "Group10"]);
        assert!(entries[0].is_current_child);
    }
}
