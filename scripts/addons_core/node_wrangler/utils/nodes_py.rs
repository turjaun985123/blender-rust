//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Geometry, autolink and poll logic modelled over plain data;
//! bpy context access is the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/utils/nodes.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 401;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy context/preferences/datablock access omitted (geometry, autolink, poll checks, link transfer and socket lookup logic modelled over plain data)";

pub const COLLAPSED_NODE_OFFSET: f32 = 10.0;

/// `force_update`: tag the node tree for update (viewport refresh).
pub const FORCE_UPDATE_ACTION: &str = "space_data.node_tree.update_tag()";

/// `dpi_fac`: system preference DPI over 72.
pub fn dpi_fac(dpi: f32) -> f32 { dpi / 72.0 }
/// `prefs_line_width`: system preference pixel size.
pub fn prefs_line_width(pixel_size: f32) -> f32 { pixel_size }

#[derive(Debug, Clone, PartialEq)]
pub struct Socket {
    pub name: String,
    pub identifier: String,
    pub socket_type: String,
    pub enabled: bool,
    pub hide: bool,
    pub is_linked: bool,
    pub is_icon_visible: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub node_type: String,
    pub hide: bool,
    pub location: (f32, f32),
    pub location_absolute: (f32, f32),
    pub width: f32,
    pub height: f32,
    pub dimensions: (f32, f32),
    pub parent: Option<String>,
    pub inputs: Vec<Socket>,
    pub outputs: Vec<Socket>,
}

pub fn get_width(node: &Node) -> f32 { node.width }
pub fn get_height(node: &Node, dpi_fac: f32) -> f32 {
    if node.node_type == "FRAME" { node.height } else { node.dimensions.1 / dpi_fac }
}
pub fn get_left(node: &Node) -> f32 { node.location_absolute.0 }
pub fn get_center(node: &Node) -> f32 {
    if node.node_type == "REROUTE" { node.location_absolute.0 }
    else { node.location_absolute.0 + 0.5 * node.width }
}
pub fn get_right(node: &Node) -> f32 {
    if node.node_type == "REROUTE" { node.location_absolute.0 }
    else { node.location_absolute.0 + node.width }
}
pub fn get_top(node: &Node, dpi_fac: f32) -> f32 {
    if node.node_type == "REROUTE" { node.location_absolute.1 }
    else if node.hide {
        node.location_absolute.1 + 0.5 * get_height(node, dpi_fac) - COLLAPSED_NODE_OFFSET
    } else { node.location_absolute.1 }
}
pub fn get_middle(node: &Node, dpi_fac: f32) -> f32 {
    if node.node_type == "REROUTE" { node.location_absolute.1 }
    else if node.hide { node.location_absolute.1 - COLLAPSED_NODE_OFFSET }
    else { node.location_absolute.1 - 0.5 * get_height(node, dpi_fac) }
}
pub fn get_bottom(node: &Node, dpi_fac: f32) -> f32 {
    if node.node_type == "REROUTE" { node.location_absolute.1 }
    else if node.hide {
        node.location_absolute.1 - 0.5 * get_height(node, dpi_fac) - COLLAPSED_NODE_OFFSET
    } else { node.location_absolute.1 - get_height(node, dpi_fac) }
}

/// `autolink`: choose the socket pair to connect, in upstream priority
/// order — unlinked input with matching name, unlinked input with
/// matching type, first output to any unlinked input, matching type
/// even if linked, then first pair at all. Returns (output, input)
/// indices, or `None` (upstream prints a message and returns False).
pub fn autolink(node1: &Node, node2: &Node) -> Option<(usize, usize)> {
    let inputs: Vec<usize> = node2.inputs.iter().enumerate()
        .filter(|(_, s)| s.enabled && !s.hide).map(|(i, _)| i).collect();
    let outputs: Vec<usize> = node1.outputs.iter().enumerate()
        .filter(|(_, s)| s.enabled && !s.hide).map(|(i, _)| i).collect();
    for &o in &outputs {
        for &i in &inputs {
            if !node2.inputs[i].is_linked && node2.inputs[i].name == node1.outputs[o].name {
                return Some((o, i));
            }
        }
    }
    for &o in &outputs {
        for &i in &inputs {
            if !node2.inputs[i].is_linked
                && node2.inputs[i].socket_type == node1.outputs[o].socket_type {
                return Some((o, i));
            }
        }
    }
    if let Some(&o) = outputs.first() {
        for &i in &inputs {
            if !node2.inputs[i].is_linked { return Some((o, i)); }
        }
    }
    for &o in &outputs {
        for &i in &inputs {
            if node2.inputs[i].socket_type == node1.outputs[o].socket_type {
                return Some((o, i));
            }
        }
    }
    match (outputs.first(), inputs.first()) {
        (Some(&o), Some(&i)) => Some((o, i)),
        _ => None,
    }
}

/// `abs_node_location`: local location plus all frame parents.
pub fn abs_node_location(node: &Node, all: &[Node]) -> (f32, f32) {
    let mut loc = node.location;
    let mut parent = node.parent.clone();
    while let Some(name) = parent {
        match all.iter().find(|n| n.name == name) {
            Some(p) => { loc.0 += p.location.0; loc.1 += p.location.1;
                parent = p.parent.clone(); }
            None => break,
        }
    }
    loc
}

/// `node_at_pos`: nearest node by corner/edge-midpoint distance,
/// preferring a single node actually under the cursor. Frames are
/// skipped. Cursor position comes from `store_mouse_cursor` upstream.
pub fn node_at_pos(nodes: &[Node], cursor: (f32, f32), dpi_fac: f32) -> Option<String> {
    let (x, y) = cursor;
    let mut points: Vec<(&str, f32)> = Vec::new();
    for node in nodes.iter().filter(|n| n.node_type != "FRAME") {
        let dimx = node.dimensions.0 / dpi_fac;
        let dimy = node.dimensions.1 / dpi_fac;
        let (locx, locy) = abs_node_location(node, nodes);
        let corners = [
            (locx, locy), (locx + dimx, locy),
            (locx, locy - dimy), (locx + dimx, locy - dimy),
            (locx + dimx / 2.0, locy), (locx + dimx / 2.0, locy - dimy),
            (locx, locy - dimy / 2.0), (locx + dimx, locy - dimy / 2.0),
        ];
        for (px, py) in corners {
            points.push((&node.name, (x - px).hypot(y - py)));
        }
    }
    let nearest = points.iter()
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).map(|(n, _)| *n)?;
    let under: Vec<&str> = nodes.iter().filter(|n| n.node_type != "FRAME")
        .filter(|node| {
            let dimx = node.dimensions.0 / dpi_fac;
            let dimy = node.dimensions.1 / dpi_fac;
            let (locx, locy) = abs_node_location(node, nodes);
            locx <= x && x <= locx + dimx && locy - dimy <= y && y <= locy
        }).map(|n| n.name.as_str()).collect();
    if under.len() == 1 {
        Some(under[0].to_string())
    } else {
        Some(nearest.to_string())
    }
}

/// `store_mouse_cursor`: in the WINDOW region convert from region
/// coordinates, otherwise use the tree view centre.
pub fn store_mouse_cursor(region_type: &str, from_region: (f32, f32),
                          view_center: (f32, f32)) -> (f32, f32) {
    if region_type == "WINDOW" { from_region } else { view_center }
}

/// `get_internal_socket`: interface item with matching identifier from
/// the group (input/output nodes use their own tree, group nodes the
/// nested tree); falls back to the first item, `None` for plain nodes.
pub fn get_internal_socket<'a>(node_type: &str, has_node_tree: bool,
                               socket_identifier: &str,
                               interface_identifiers: &[&'a str]) -> Option<&'a str> {
    if node_type != "GROUP_OUTPUT" && node_type != "GROUP_INPUT" && !has_node_tree {
        return None;
    }
    interface_identifiers.iter().find(|id| **id == socket_identifier).cloned()
        .or_else(|| interface_identifiers.first().cloned())
}

/// `get_group_output_node`: first node of the type that is active output.
pub fn get_group_output_node<'a>(nodes: &'a [Node], active_flags: &[bool],
                                 output_node_type: &str) -> Option<&'a str> {
    nodes.iter().zip(active_flags)
        .find(|(n, active)| n.node_type == output_node_type && **active)
        .map(|(n, _)| n.name.as_str())
}

/// `get_output_location`: right of the rightmost node, mean y.
pub fn get_output_location(nodes: &[Node]) -> (f32, f32) {
    let rightmost = nodes.iter()
        .max_by(|a, b| a.location.0.partial_cmp(&b.location.0).unwrap())
        .expect("non-empty tree");
    let mean_y = nodes.iter().map(|n| n.location.1).sum::<f32>() / nodes.len() as f32;
    (rightmost.location.0 + rightmost.dimensions.0 + 80.0, mean_y)
}

/// `get_viewer_image`: first VIEWER image with no render slots and
/// non-zero size. Entries are (name, source, render slot count, size sum).
pub fn get_viewer_image<'a>(images: &[(&'a str, &str, usize, i32)]) -> Option<&'a str> {
    images.iter().find(|(_, source, slots, size)|
        *source == "VIEWER" && *slots == 0 && *size > 0).map(|(name, _, _, _)| *name)
}

// ---- Poll helpers: each returns Err(poll message) on failure. ----

pub fn nw_check(space_type: &str, has_tree: bool, tree_is_library: bool)
    -> Result<(), &'static str> {
    if space_type != "NODE_EDITOR" {
        return Err("Current editor is not a node editor.");
    }
    if !has_tree { return Err("No node tree was found in the current node editor."); }
    if tree_is_library {
        return Err("Current node tree is linked from another .blend file.");
    }
    Ok(())
}

pub fn nw_check_not_empty(node_count: usize) -> Result<(), &'static str> {
    if node_count == 0 { Err("Current node tree does not contain any nodes.") }
    else { Ok(()) }
}

pub fn nw_check_active(active_selected: bool) -> Result<(), &'static str> {
    if active_selected { Ok(()) } else { Err("No active node.") }
}

pub fn nw_check_selected(selected: usize, min: usize, max: usize)
    -> Result<(), String> {
    if selected < min {
        return Err(if min > 1 {
            format!("At least {} nodes must be selected.", min)
        } else { "At least one node must be selected.".into() });
    }
    if selected > max {
        return Err(format!(
            "{} nodes are selected, but this operator can only work on {}.",
            selected, max));
    }
    Ok(())
}

pub fn nw_check_space_type(tree_type: &str, types: &[&str]) -> Result<(), String> {
    if types.contains(&tree_type) { return Ok(()); }
    let mut sorted: Vec<&str> = types.to_vec();
    sorted.sort_unstable();
    let names: Vec<String> = sorted.iter()
        .map(|t| t.split("NodeTree").next().unwrap_or(t).to_lowercase()).collect();
    Err(format!("Current node tree type not supported.\nShould be one of {}.",
        names.join(", ")))
}

pub fn nw_check_node_type(active_type: &str, wanted: &str, invert: bool)
    -> Result<(), String> {
    if invert && active_type == wanted {
        Err(format!("Active node should not be of type {}.", wanted))
    } else if !invert && active_type != wanted {
        Err(format!("Active node should be of type {}.", wanted))
    } else { Ok(()) }
}

pub fn is_visible_socket(socket: &Socket) -> bool {
    !socket.hide && socket.enabled && socket.socket_type != "CUSTOM"
}

pub fn nw_check_visible_outputs(outputs: &[Socket]) -> Result<(), &'static str> {
    if outputs.iter().any(is_visible_socket) { Ok(()) }
    else { Err("Current node has no visible outputs.") }
}

pub fn nw_check_viewer_node(viewer_found: bool) -> Result<(), &'static str> {
    if viewer_found { Ok(()) } else { Err("Viewer image not found.") }
}

/// First enabled output, else the first output.
pub fn get_first_enabled_output(node: &Node) -> Option<usize> {
    node.outputs.iter().position(|s| s.enabled)
        .or(if node.outputs.is_empty() { None } else { Some(0) })
}

/// One link to recreate in `transfer_links`.
#[derive(Debug, Clone, PartialEq)]
pub struct TransferredLink {
    pub from_socket: String,
    pub to_socket: String,
    pub is_muted: bool,
    /// Multi-input sort id to swap with the old link, when applicable.
    pub swap_multi_input_sort_id: bool,
}

/// `transfer_links` plan: input links (sorted by multi-input sort id)
/// and output links of the old node are recreated on same-named
/// enabled, visible sockets of the new node, preserving muted state.
/// Entries: inputs are (socket name, [(from socket, muted, sort id)]),
/// outputs are (socket name, [(to socket, muted, is multi-input)]).
pub fn transfer_links(
    old_inputs: &[(&str, Vec<(&str, bool, i32)>)],
    old_outputs: &[(&str, Vec<(&str, bool, bool)>)],
    new_node: &Node) -> Vec<TransferredLink> {
    let mut out = Vec::new();
    for (name, links) in old_inputs {
        let mut sorted = links.clone();
        sorted.sort_by_key(|(_, _, sort_id)| *sort_id);
        if let Some(socket) = new_node.inputs.iter().find(|s| &s.name == name) {
            if socket.enabled && !socket.hide {
                for (from, muted, _) in sorted {
                    out.push(TransferredLink { from_socket: from.into(),
                        to_socket: name.to_string(), is_muted: muted,
                        swap_multi_input_sort_id: false });
                }
            }
        }
    }
    for (name, links) in old_outputs {
        if let Some(socket) = new_node.outputs.iter().find(|s| &s.name == name) {
            if socket.enabled && !socket.hide {
                for (to, muted, multi) in links {
                    out.push(TransferredLink { from_socket: name.to_string(),
                        to_socket: to.to_string(), is_muted: *muted,
                        swap_multi_input_sort_id: *multi });
                }
            }
        }
    }
    out
}

pub fn is_valid_socket(socket: &Socket, socket_types: Option<&[&str]>) -> bool {
    if !socket.enabled || !socket.is_icon_visible { return false; }
    match socket_types {
        None => true,
        Some(types) => types.contains(&socket.socket_type.as_str()),
    }
}

/// `get_input_by_name`: exact-name lookup first, then scan; both must
/// pass `is_valid_socket`.
pub fn get_input_by_name<'a>(node: &'a Node, name: &str,
                             socket_types: Option<&[&str]>) -> Option<&'a Socket> {
    if let Some(socket) = node.inputs.iter().find(|s| s.name == name) {
        if is_valid_socket(socket, socket_types) { return Some(socket); }
    }
    node.inputs.iter().find(|s| s.name == name && is_valid_socket(s, socket_types))
}

/// `NWBase.poll` is `nw_check`; `NWBaseMenu.poll` checks editor, tree
/// presence and non-library tree without messages.
pub fn nw_base_menu_poll(space_type: &str, has_tree: bool, tree_is_library: bool) -> bool {
    space_type == "NODE_EDITOR" && has_tree && !tree_is_library
}

/// `get_node_description`: RNA description of the node subclass, or
/// empty when unknown (lookup supplied by caller).
pub fn get_node_description(node_type: &str,
                            rna_description: &dyn Fn(&str) -> Option<String>) -> String {
    rna_description(node_type).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn socket(name: &str, ty: &str, linked: bool) -> Socket {
        Socket { name: name.into(), identifier: name.into(), socket_type: ty.into(),
            enabled: true, hide: false, is_linked: linked, is_icon_visible: true }
    }
    fn node(name: &str) -> Node {
        Node { name: name.into(), node_type: "MATH".into(), hide: false,
            location: (0.0, 0.0), location_absolute: (0.0, 0.0), width: 140.0,
            height: 100.0, dimensions: (140.0, 100.0), parent: None,
            inputs: vec![], outputs: vec![] }
    }
    #[test]
    fn autolink_prefers_name_then_type() {
        let mut a = node("A"); a.outputs = vec![socket("Color", "RGBA", false)];
        let mut b = node("B");
        b.inputs = vec![socket("Value", "VALUE", false), socket("Color", "RGBA", false)];
        assert_eq!(autolink(&a, &b), Some((0, 1)));
    }
    #[test]
    fn poll_messages() {
        assert_eq!(nw_check("VIEW_3D", true, false),
            Err("Current editor is not a node editor."));
        assert!(nw_check_selected(1, 2, usize::MAX).unwrap_err().contains("At least 2"));
        assert!(nw_check_space_type("ShaderNodeTree", &["CompositorNodeTree"])
            .unwrap_err().contains("compositor"));
    }
    #[test]
    fn geometry_helpers() {
        let mut n = node("A");
        n.location_absolute = (100.0, 200.0);
        assert_eq!(get_center(&n), 170.0);
        assert_eq!(get_bottom(&n, 1.0), 100.0);
        n.hide = true;
        assert_eq!(get_middle(&n, 1.0), 190.0);
    }
}
