//! Rust port of `source/blender/nodes/intern/geometry_nodes_gizmos.cc` (upstream 7d892b4e).
//! Gizmo propagation: which gizmo inputs reach which editable targets, which
//! gizmos are active in editors/modifiers, and applying gizmo changes via
//! inverse evaluation. Tree/context data are stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/geometry_nodes_gizmos.cc";
pub const ORIGINAL_LINES: u32 = 582;
pub const STATUS: &str =
    "written-partial: window/editor traversal, RNA and real inverse-eval omitted (stand-in models)";

pub const GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_X: u32 = 1 << 0;
pub const GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Y: u32 = 1 << 1;
pub const GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Z: u32 = 1 << 2;
pub const GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_X: u32 = 1 << 3;
pub const GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_Y: u32 = 1 << 4;
pub const GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_Z: u32 = 1 << 5;
pub const GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_X: u32 = 1 << 6;
pub const GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_Y: u32 = 1 << 7;
pub const GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_Z: u32 = 1 << 8;
pub const GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_ALL: u32 =
    GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_X
        | GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Y
        | GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Z;
pub const GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_ALL: u32 =
    GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_X
        | GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_Y
        | GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_Z;
pub const GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_ALL: u32 = GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_X
    | GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_Y
    | GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_Z;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GizmoNodeKind {
    Linear,
    Dial,
    Transform,
    Other,
}

pub fn is_builtin_gizmo_node(kind: GizmoNodeKind) -> bool {
    matches!(kind, GizmoNodeKind::Linear | GizmoNodeKind::Dial | GizmoNodeKind::Transform)
}

/// Editable element of a gizmo socket value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ElemVariant {
    pub float_all: bool,
    pub translation_all: bool,
    pub rotation_all: bool,
    pub scale_all: bool,
    pub generic_all: bool,
}

impl ElemVariant {
    pub fn merge(&mut self, other: ElemVariant) {
        self.float_all |= other.float_all;
        self.translation_all |= other.translation_all;
        self.rotation_all |= other.rotation_all;
        self.scale_all |= other.scale_all;
        self.generic_all |= other.generic_all;
    }
    pub fn is_empty(&self) -> bool {
        *self == ElemVariant::default()
    }
}

/// Linear/dial edit the whole float; transform edits translation if any
/// translation axis is enabled, and rotation+scale together if any rotation
/// or scale axis is enabled (upstream grouping). Other nodes: whole socket.
pub fn get_gizmo_socket_elem(
    kind: GizmoNodeKind,
    transform_flag: u32,
    socket_type_has_elem: bool,
) -> Option<ElemVariant> {
    match kind {
        GizmoNodeKind::Linear | GizmoNodeKind::Dial => {
            Some(ElemVariant { float_all: true, ..Default::default() })
        }
        GizmoNodeKind::Transform => {
            let mut elem = ElemVariant::default();
            if transform_flag & GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_ALL != 0 {
                elem.translation_all = true;
            }
            if transform_flag
                & (GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_ALL
                    | GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_ALL)
                != 0
            {
                elem.rotation_all = true;
                elem.scale_all = true;
            }
            Some(elem)
        }
        GizmoNodeKind::Other => {
            if socket_type_has_elem {
                Some(ElemVariant { generic_all: true, ..Default::default() })
            } else {
                None
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SocketRef {
    pub node: String,
    pub socket_index: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SocketElem {
    pub socket: SocketRef,
    pub elem: ElemVariant,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeGizmoPropagation {
    pub gizmo_nodes: Vec<String>,
    pub gizmo_endpoint_sockets: Vec<SocketRef>,
    /// (target input socket, gizmo inputs reaching it)
    pub gizmo_inputs_by_node_inputs: Vec<(SocketElem, Vec<SocketElem>)>,
    pub gizmo_inputs_by_value_nodes: Vec<(String, Vec<SocketElem>)>,
    /// (group input index, gizmo inputs)
    pub gizmo_inputs_by_group_inputs: Vec<(usize, Vec<SocketElem>)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GizmoInput {
    pub gizmo_socket: SocketRef,
    pub propagation_start_socket: SocketRef,
    pub elem: ElemVariant,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InverseEvalTargets {
    pub input_sockets: Vec<SocketElem>,
    pub value_nodes: Vec<String>,
    pub group_inputs: Vec<usize>,
}

impl InverseEvalTargets {
    pub fn has_target(&self) -> bool {
        !self.input_sockets.is_empty() || !self.group_inputs.is_empty() || !self.value_nodes.is_empty()
    }
}

/// Build propagation from gathered gizmo inputs; `convert` and `find_targets`
/// stand in for socket-elem conversion and local inverse-eval target search.
/// Inputs with no conversion or no target are dropped.
pub fn build_tree_gizmo_propagation<C, F>(
    gizmo_nodes: Vec<String>,
    gizmo_inputs: &[GizmoInput],
    mut convert: C,
    mut find_targets: F,
) -> TreeGizmoPropagation
where
    C: FnMut(&GizmoInput) -> Option<ElemVariant>,
    F: FnMut(&SocketRef, ElemVariant) -> InverseEvalTargets,
{
    let mut prop = TreeGizmoPropagation { gizmo_nodes, ..Default::default() };
    let mut add_endpoint = |prop: &mut TreeGizmoPropagation, s: &SocketRef| {
        if !prop.gizmo_endpoint_sockets.contains(s) {
            prop.gizmo_endpoint_sockets.push(s.clone());
        }
    };
    for input in gizmo_inputs {
        add_endpoint(&mut prop, &input.gizmo_socket);
        let Some(converted) = convert(input) else { continue };
        let targets = find_targets(&input.propagation_start_socket, converted);
        if !targets.has_target() {
            continue;
        }
        let gizmo_elem = SocketElem { socket: input.gizmo_socket.clone(), elem: input.elem };
        for target in &targets.input_sockets {
            add_endpoint(&mut prop, &target.socket);
            push_mapping(&mut prop.gizmo_inputs_by_node_inputs, target.clone(), gizmo_elem.clone());
        }
        for node in &targets.value_nodes {
            add_endpoint(&mut prop, &SocketRef { node: node.clone(), socket_index: 0 });
            push_mapping_str(&mut prop.gizmo_inputs_by_value_nodes, node.clone(), gizmo_elem.clone());
        }
        for &index in &targets.group_inputs {
            push_mapping_usize(&mut prop.gizmo_inputs_by_group_inputs, index, gizmo_elem.clone());
        }
    }
    prop
}

fn push_mapping(map: &mut Vec<(SocketElem, Vec<SocketElem>)>, key: SocketElem, value: SocketElem) {
    if let Some((_, v)) = map.iter_mut().find(|(k, _)| *k == key) {
        v.push(value);
    } else {
        map.push((key, vec![value]));
    }
}
fn push_mapping_str(map: &mut Vec<(String, Vec<SocketElem>)>, key: String, value: SocketElem) {
    if let Some((_, v)) = map.iter_mut().find(|(k, _)| *k == key) {
        v.push(value);
    } else {
        map.push((key, vec![value]));
    }
}
fn push_mapping_usize(map: &mut Vec<(usize, Vec<SocketElem>)>, key: usize, value: SocketElem) {
    if let Some((_, v)) = map.iter_mut().find(|(k, _)| *k == key) {
        v.push(value);
    } else {
        map.push((key, vec![value]));
    }
}

/// Update propagation; a link cycle clears it. Returns whether it changed.
pub fn update_tree_gizmo_propagation(
    current: &mut Option<TreeGizmoPropagation>,
    has_link_cycle: bool,
    new_propagation: TreeGizmoPropagation,
) -> bool {
    if has_link_cycle {
        let changed = current.is_some();
        *current = None;
        return changed;
    }
    let changed = current.as_ref() != Some(&new_propagation);
    *current = Some(new_propagation);
    changed
}

/// Which gizmo inputs are "used" in an open editor: value-node/input targets
/// selected or gizmo-pinned (inactive inputs skipped), or the gizmo node
/// itself selected/pinned. Each entry: (target_selected_or_pinned,
/// target_inactive, gizmo_inputs with their owner-selected flags).
pub fn used_gizmo_inputs_in_editor(
    targets: &[(bool, bool, Vec<(SocketElem, bool)>)],
    builtin_gizmos: &[(bool, bool, SocketElem)], // (muted, selected_or_pinned, input)
) -> Vec<SocketElem> {
    let mut used: Vec<SocketElem> = Vec::new();
    let mut add = |used: &mut Vec<SocketElem>, e: &SocketElem| {
        if !used.contains(e) {
            used.push(e.clone());
        }
    };
    for (selected_or_pinned, inactive, inputs) in targets {
        if *inactive {
            continue;
        }
        if *selected_or_pinned {
            for (e, _) in inputs {
                add(&mut used, e);
            }
        } else {
            for (e, owner_selected) in inputs {
                if *owner_selected {
                    add(&mut used, e);
                }
            }
        }
    }
    for (muted, selected_or_pinned, input) in builtin_gizmos {
        if !muted && *selected_or_pinned {
            add(&mut used, input);
        }
    }
    used
}

/// Gizmos exposed to a modifier: group inputs that are used and have inputs.
pub fn gizmos_exposed_to_modifier<'a>(
    prop: &'a TreeGizmoPropagation,
    group_input_used: impl Fn(usize) -> bool,
) -> Vec<&'a SocketElem> {
    let mut out = Vec::new();
    for (index, inputs) in &prop.gizmo_inputs_by_group_inputs {
        if inputs.is_empty() || !group_input_used(*index) {
            continue;
        }
        out.extend(inputs.iter());
    }
    out
}

/// Editable elem: start from the socket type's elem, merge path elems that
/// belong to the gizmo socket itself in the same context.
pub fn get_editable_gizmo_elem(
    socket_type_elem: ElemVariant,
    path: &[(u64, SocketRef, ElemVariant)],
    gizmo_context_hash: u64,
    gizmo_socket: &SocketRef,
) -> ElemVariant {
    let mut found = socket_type_elem;
    for (hash, socket, elem) in path {
        if *hash == gizmo_context_hash && socket == gizmo_socket {
            found.merge(*elem);
        }
    }
    found
}

#[derive(Clone, Debug, PartialEq)]
pub struct SocketToUpdate {
    pub from_socket: SocketRef,
    pub new_value: f32,
}

/// Apply a gizmo change: for each used, non-dangling link with a logged and
/// convertible old value, transform it and collect for backpropagation.
pub fn apply_gizmo_change<F, G>(
    links: &[(SocketRef, bool, bool)], // (from socket, is_used, from_is_dangling_reroute)
    mut logged_value: F,
    mut convert: G,
    apply: impl Fn(f32) -> f32,
) -> Vec<SocketToUpdate>
where
    F: FnMut(&SocketRef) -> Option<f32>,
    G: FnMut(&SocketRef, f32) -> Option<f32>,
{
    let mut out = Vec::new();
    for (from, is_used, dangling) in links {
        if !is_used || *dangling {
            continue;
        }
        let Some(old) = logged_value(from) else { continue };
        let Some(converted) = convert(from, old) else { continue };
        out.push(SocketToUpdate { from_socket: from.clone(), new_value: apply(converted) });
    }
    out
}

pub fn value_node_has_gizmo(prop: Option<&TreeGizmoPropagation>, node: &str) -> bool {
    match prop {
        None => false,
        Some(p) => p
            .gizmo_endpoint_sockets
            .contains(&SocketRef { node: node.into(), socket_index: 0 }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transform_elem_grouping() {
        let e = get_gizmo_socket_elem(
            GizmoNodeKind::Transform,
            GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_Y,
            true,
        )
        .unwrap();
        assert!(e.rotation_all && e.scale_all && !e.translation_all);
        let e = get_gizmo_socket_elem(
            GizmoNodeKind::Transform,
            GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_X,
            true,
        )
        .unwrap();
        assert!(e.translation_all && !e.rotation_all);
        assert!(get_gizmo_socket_elem(GizmoNodeKind::Dial, 0, false).unwrap().float_all);
        assert_eq!(get_gizmo_socket_elem(GizmoNodeKind::Other, 0, false), None);
    }
    #[test]
    fn propagation_drops_targetless() {
        let input = GizmoInput {
            gizmo_socket: SocketRef { node: "G".into(), socket_index: 0 },
            propagation_start_socket: SocketRef { node: "V".into(), socket_index: 0 },
            elem: ElemVariant { float_all: true, ..Default::default() },
        };
        let prop = build_tree_gizmo_propagation(
            vec!["G".into()],
            &[input.clone(), input],
            |_| Some(ElemVariant::default()),
            |_, _| InverseEvalTargets { value_nodes: vec!["V".into()], ..Default::default() },
        );
        assert_eq!(prop.gizmo_inputs_by_value_nodes[0].1.len(), 2);
        assert!(value_node_has_gizmo(Some(&prop), "V"));
        let mut current = Some(prop);
        assert!(update_tree_gizmo_propagation(&mut current, true, Default::default()));
        assert!(current.is_none());
        assert!(!update_tree_gizmo_propagation(&mut current, true, Default::default()));
    }
    #[test]
    fn apply_change_filters_links() {
        let links = vec![
            (SocketRef { node: "A".into(), socket_index: 0 }, true, false),
            (SocketRef { node: "B".into(), socket_index: 0 }, false, false),
            (SocketRef { node: "C".into(), socket_index: 0 }, true, true),
        ];
        let out = apply_gizmo_change(&links, |_| Some(1.0), |_, v| Some(v * 2.0), |v| v + 1.0);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].new_value, 3.0);
    }
}
