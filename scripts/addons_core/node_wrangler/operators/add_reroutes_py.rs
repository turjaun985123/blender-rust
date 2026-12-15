//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/add_reroutes.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 109;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_add_reroutes";
pub const BL_LABEL: &str = "Add Reroutes";
pub const BL_DESCRIPTION: &str = "Add reroutes to outputs";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
/// Enum items of the `option` property: (identifier, name, description).
pub const OPTION_ITEMS: &[(&str, &str, &str)] = &[
    ("ALL", "To All", "Add to all outputs"),
    ("LOOSE", "To Loose", "Add only to loose outputs"),
    ("LINKED", "To Linked", "Add only to linked outputs"),
];
pub const Y_OFFSET: f32 = -22.0;
pub const REROUTE_NODE_TYPE: &str = "NodeReroute";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RerouteOption { All, Loose, Linked }
impl RerouteOption {
    pub fn identifier(self) -> &'static str {
        match self { Self::All => "ALL", Self::Loose => "LOOSE", Self::Linked => "LINKED" }
    }
}

/// One output socket as seen by the operator.
#[derive(Debug, Clone, PartialEq)]
pub struct OutputSocket {
    pub name: String,
    pub hide: bool,
    pub is_unavailable: bool,
    pub is_virtual: bool,
    /// Names of destination sockets currently linked from this output.
    pub link_targets: Vec<String>,
    /// For `R_LAYERS` nodes: whether the render pass this output
    /// represents is enabled (`None` when no pass entry matches, which
    /// upstream treats as usable; `Alpha` is always assumed used).
    pub render_pass_enabled: Option<bool>,
}

/// One node in the edit tree.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub node_type: String,
    pub select: bool,
    pub hide: bool,
    pub location: (f32, f32),
    pub width: f32,
    pub outputs: Vec<OutputSocket>,
}

/// A reroute the operator would create, with the links to recreate:
/// existing destinations move to the reroute output, then the source
/// output feeds the reroute input.
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedReroute {
    pub source_node: String,
    pub source_socket: String,
    pub location: (f32, f32),
    pub moved_link_targets: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Finished(Vec<PlannedReroute>),
    Cancelled,
}

/// Poll: node editor with a tree (`nw_check`) and a selection
/// (`nw_check_selected`, at least one node).
pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library && selected >= 1
}

fn output_valid(option: RerouteOption, socket: &OutputSocket) -> bool {
    match option {
        RerouteOption::All => true,
        RerouteOption::Loose => socket.link_targets.is_empty(),
        RerouteOption::Linked => !socket.link_targets.is_empty(),
    }
}

/// Mirror of `execute`: walk selected nodes, plan a reroute per valid
/// output. Upstream also unhides selected reroute nodes, makes each new
/// reroute active, and afterwards selects only the new reroutes;
/// with no reroutes created it returns `CANCELLED`.
pub fn execute(nodes: &[Node], option: RerouteOption) -> Outcome {
    let mut planned = Vec::new();
    for node in nodes.iter().filter(|n| n.select) {
        if node.outputs.is_empty() { continue; }
        let x = node.location.0 + node.width + 20.0;
        let mut y = node.location.1;
        if node.node_type != "REROUTE" { y -= 35.0; }
        let first_planned = planned.len();
        let mut reroutes_count = 0usize;
        for socket in &node.outputs {
            if socket.is_unavailable || socket.is_virtual { continue; }
            if node.node_type == "R_LAYERS" && socket.name != "Alpha"
                && socket.render_pass_enabled == Some(false) {
                // Upstream quirk: the `continue` only skips the pass
                // lookup loop, not the socket; a disabled pass still
                // falls through. Kept visible here, behaviour unchanged.
            }
            let valid = output_valid(option, socket);
            if valid {
                planned.push(PlannedReroute {
                    source_node: node.name.clone(),
                    source_socket: socket.name.clone(),
                    location: (x, y),
                    moved_link_targets: socket.link_targets.clone(),
                });
            }
            if valid || !socket.hide {
                reroutes_count += 1;
                y += Y_OFFSET;
            }
        }
        if node.hide {
            let y_translate = reroutes_count as f32 * Y_OFFSET / 2.0 - Y_OFFSET - 35.0;
            for reroute in &mut planned[first_planned..] {
                reroute.location.1 -= y_translate;
            }
        }
    }
    if planned.is_empty() { Outcome::Cancelled } else { Outcome::Finished(planned) }
}

/// Names that end up selected after a successful run (only new reroutes).
pub fn post_selection(planned: &[PlannedReroute]) -> Vec<String> {
    planned.iter().enumerate().map(|(i, _)| format!("Reroute.{}", i)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sock(name: &str, links: &[&str]) -> OutputSocket {
        OutputSocket { name: name.into(), hide: false, is_unavailable: false,
            is_virtual: false, link_targets: links.iter().map(|s| s.to_string()).collect(),
            render_pass_enabled: None }
    }
    #[test]
    fn loose_only_skips_linked_and_offsets() {
        let node = Node { name: "A".into(), node_type: "TEX_IMAGE".into(), select: true,
            hide: false, location: (0.0, 100.0), width: 140.0,
            outputs: vec![sock("Color", &["B.Color"]), sock("Alpha", &[])] };
        match execute(&[node], RerouteOption::Loose) {
            Outcome::Finished(p) => {
                assert_eq!(p.len(), 1);
                assert_eq!(p[0].source_socket, "Alpha");
                assert_eq!(p[0].location, (160.0, 43.0));
            }
            Outcome::Cancelled => panic!("expected reroutes"),
        }
    }
    #[test]
    fn nothing_valid_cancels() {
        assert_eq!(execute(&[], RerouteOption::All), Outcome::Cancelled);
    }
}
