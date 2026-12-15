//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/change_factor.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 69;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_factor";
pub const BL_LABEL: &str = "Change Factor";
pub const BL_DESCRIPTION: &str = "Change factor inputs of selected nodes";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
/// The `option` FloatProperty has no name/description/default upstream.
pub const FACTOR_SOCKET_NAME: &str = "Factor";
pub const FACTOR_SOCKET_TYPES: &[&str] = &["VALUE"];

#[derive(Debug, Clone, PartialEq)]
pub struct FactorSocket {
    pub node_name: String,
    pub hide: bool,
    pub default_value: f32,
    /// (min, max): group interface item limits when the node is a group,
    /// otherwise the RNA soft limits of `default_value`.
    pub min_value: f32,
    pub max_value: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Finished(Vec<FactorSocket>),
    /// Warning "No factor values were modified."
    Cancelled,
}

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library && selected >= 1
}

/// `get_socket_min_and_max`: group nodes read the interface item,
/// others the RNA property soft range.
pub fn socket_min_and_max(is_group: bool, interface: (f32, f32), rna_soft: (f32, f32))
    -> (f32, f32) {
    if is_group { interface } else { rna_soft }
}

/// Mirror of `execute`. `option` of exactly 0.0 or 1.0 sets the factor;
/// any other value steps it, clamped to the socket range, and only
/// counts as modified when the value actually moves towards the step.
/// Every touched socket is unhidden.
pub fn execute(sockets: &[FactorSocket], option: f32) -> Outcome {
    let mut out: Vec<FactorSocket> = sockets.to_vec();
    let mut modified = false;
    for socket in &mut out {
        socket.hide = false;
        if option == 0.0 || option == 1.0 {
            if socket.default_value != option {
                socket.default_value = option;
                modified = true;
            }
        } else if option < 0.0 && socket.default_value > socket.min_value {
            socket.default_value = socket.min_value.max(socket.default_value + option);
            modified = true;
        } else if option > 0.0 && socket.default_value < socket.max_value {
            socket.default_value = socket.max_value.min(socket.default_value + option);
            modified = true;
        }
    }
    if modified { Outcome::Finished(out) } else { Outcome::Cancelled }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sock(v: f32) -> FactorSocket {
        FactorSocket { node_name: "Mix".into(), hide: true, default_value: v,
            min_value: 0.0, max_value: 1.0 }
    }
    #[test]
    fn step_clamps_and_unhides() {
        match execute(&[sock(0.95)], 0.1) {
            Outcome::Finished(v) => { assert_eq!(v[0].default_value, 1.0); assert!(!v[0].hide); }
            Outcome::Cancelled => panic!("expected change"),
        }
    }
    #[test]
    fn already_at_limit_cancels() {
        assert_eq!(execute(&[sock(1.0)], 0.1), Outcome::Cancelled);
        assert_eq!(execute(&[sock(1.0)], 1.0), Outcome::Cancelled);
    }
}
