//! Rust conversion of upstream Blender file `scripts/modules/bpy_extras/node_utils.py`.
//!
//! Module API (3 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy_extras/node_utils.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 93;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy node tree access omitted; socket lookup/connection logic implemented over stand-ins";

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('connect_sockets', 'find_base_socket_type', 'find_node_input')"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("find_base_socket_type", "socket"),
    ("connect_sockets", "input, output"),
    ("find_node_input", "node, name"),
];

/// One node socket in stand-in form.
#[derive(Debug, Clone, PartialEq)]
pub struct Socket {
    pub name: String,
    pub socket_type: String,
    pub is_output: bool,
}

/// Base socket type for a socket type identifier
/// (mirrors `find_base_socket_type`'s prefix stripping).
pub fn find_base_socket_type(socket_type: &str) -> &str {
    socket_type
        .strip_prefix("NodeSocket")
        .unwrap_or(socket_type)
}

/// Find an input socket by name, falling back to the first input of the
/// requested base type (mirrors `find_node_input`).
pub fn find_node_input<'a>(
    inputs: &'a [Socket],
    name: &str,
    socket_type: &str,
) -> Option<&'a Socket> {
    inputs
        .iter()
        .find(|s| !s.is_output && s.name == name)
        .or_else(|| {
            inputs.iter().find(|s| {
                !s.is_output && find_base_socket_type(&s.socket_type) == find_base_socket_type(socket_type)
            })
        })
}

/// Whether two sockets can be connected: output to input with matching
/// base types (the check inside `connect_sockets`).
pub fn can_connect(output: &Socket, input: &Socket) -> bool {
    output.is_output
        && !input.is_output
        && find_base_socket_type(&output.socket_type) == find_base_socket_type(&input.socket_type)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_lookup_and_connection() {
        let inputs = vec![
            Socket { name: "Color".into(), socket_type: "NodeSocketColor".into(), is_output: false },
            Socket { name: "Fac".into(), socket_type: "NodeSocketFloat".into(), is_output: false },
        ];
        assert_eq!(find_node_input(&inputs, "Fac", "").map(|s| s.name.as_str()), Some("Fac"));
        assert_eq!(
            find_node_input(&inputs, "Missing", "NodeSocketColor").map(|s| s.name.as_str()),
            Some("Color")
        );
        let output = Socket { name: "Color".into(), socket_type: "NodeSocketColor".into(), is_output: true };
        assert!(can_connect(&output, &inputs[0]));
        assert!(!can_connect(&output, &inputs[1]));
    }
}
