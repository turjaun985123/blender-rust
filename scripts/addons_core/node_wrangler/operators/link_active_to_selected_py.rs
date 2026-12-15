//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/link_active_to_selected.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 98;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_link_active_to_selected";
pub const BL_LABEL: &str = "Link Active Node to Selected";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
/// BoolProperties with no name/description/default upstream.
pub const PROPERTIES: &[&str] = &["replace", "use_node_name", "use_outputs_names"];

#[derive(Debug, Clone, PartialEq)]
pub struct OutputSocket {
    pub name: String,
    pub socket_type: String,
    /// For `R_LAYERS` outputs: enabled state of the represented pass
    /// (`Alpha` is always treated as used upstream).
    pub pass_enabled: Option<bool>,
    /// (output name, EXR output name) of the matching render-layer
    /// entry, when one matches this socket name.
    pub rl_names: Option<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InputSocket { pub name: String, pub socket_type: String, pub is_linked: bool }

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub label: String,
    pub node_type: String,
    pub select: bool,
    pub inputs: Vec<InputSocket>,
}

/// A planned link: active output socket to a selected node's input.
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedLink {
    pub from_socket: String,
    pub to_node: String,
    pub to_socket: String,
}

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool,
            active_selected: bool, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library && active_selected && selected >= 2
}

/// Usable outputs of the active node. Non-`R_LAYERS` nodes expose all
/// outputs; render-layer outputs only when their pass is used.
pub fn usable_outputs(active_type: &str, outputs: &[OutputSocket]) -> Vec<OutputSocket> {
    if active_type != "R_LAYERS" { return outputs.to_vec(); }
    outputs.iter().filter(|out| {
        out.name == "Alpha" || out.pass_enabled == Some(true)
    }).cloned().collect()
}

/// Mirror of `execute`. Without name matching, only the first output
/// that links anywhere is used (`doit` latch); with node/output name
/// matching every output is tried against each selected node's name or
/// label. A link goes to the first input of matching type (reroutes
/// accept any), skipping linked inputs unless `replace`.
pub fn execute(active_name: &str, active_label: &str, active_type: &str,
               outputs: &[OutputSocket], selected: &[Node],
               replace: bool, use_node_name: bool, use_outputs_names: bool)
    -> Vec<PlannedLink> {
    let mut links = Vec::new();
    let mut doit = true;
    for out in usable_outputs(active_type, outputs) {
        if !doit { break; }
        for node in selected {
            let dst_name = if node.label.is_empty() { &node.name } else { &node.label };
            let valid = if use_node_name {
                let src = if active_label.is_empty() { active_name } else { active_label };
                dst_name == src
            } else if use_outputs_names {
                match &out.rl_names {
                    Some((a, b)) => dst_name == a || dst_name == b,
                    None => dst_name == &out.name,
                }
            } else { true };
            if !valid { continue; }
            for input in &node.inputs {
                if input.socket_type == out.socket_type || node.node_type == "REROUTE" {
                    if replace || !input.is_linked {
                        links.push(PlannedLink { from_socket: out.name.clone(),
                            to_node: node.name.clone(), to_socket: input.name.clone() });
                        if !use_node_name && !use_outputs_names { doit = false; }
                    }
                    break;
                }
            }
        }
    }
    links
}

#[cfg(test)]
mod tests {
    use super::*;
    fn out(name: &str, ty: &str) -> OutputSocket {
        OutputSocket { name: name.into(), socket_type: ty.into(),
            pass_enabled: None, rl_names: None }
    }
    fn node(name: &str, ty: &str, linked: bool) -> Node {
        Node { name: name.into(), label: String::new(), node_type: "MATH".into(),
            select: true, inputs: vec![InputSocket { name: "Value".into(),
                socket_type: ty.into(), is_linked: linked }] }
    }
    #[test]
    fn plain_mode_uses_first_output_only() {
        let outputs = vec![out("A", "VALUE"), out("B", "VALUE")];
        let links = execute("Src", "", "MATH", &outputs, &[node("Dst", "VALUE", false)],
            false, false, false);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].from_socket, "A");
    }
    #[test]
    fn linked_input_needs_replace() {
        let outputs = vec![out("A", "VALUE")];
        let sel = [node("Dst", "VALUE", true)];
        assert!(execute("Src", "", "MATH", &outputs, &sel, false, false, false).is_empty());
        assert_eq!(execute("Src", "", "MATH", &outputs, &sel, true, false, false).len(), 1);
    }
}
