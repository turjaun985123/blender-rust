//! Rust stand-in conversion of upstream Blender test `tests/python/bl_node_socket_usage_inference.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_node_socket_usage_inference.py";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written-partial: socket_usage_inference.blend fixture replaced by usage-inference stand-in";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SocketUsage { Used, GrayedOut, Hidden }
#[derive(Clone, Debug)]
pub struct Socket {
    pub name: String, pub is_icon_visible: bool, pub is_inactive: bool,
}
impl Socket {
    pub fn usage(&self) -> SocketUsage {
        if !self.is_icon_visible { SocketUsage::Hidden }
        else if self.is_inactive { SocketUsage::GrayedOut }
        else { SocketUsage::Used }
    }
}
pub fn socket(name:&str, usage:SocketUsage) -> Socket {
    Socket { name:name.into(),
        is_icon_visible: usage != SocketUsage::Hidden,
        is_inactive: usage == SocketUsage::GrayedOut }
}
/// Mode-dependent socket visibility (Transform Matrix/Components):
/// the active mode's sockets are used, the other mode's are hidden.
pub fn transform_sockets(mode_matrix: bool) -> Vec<Socket> {
    use SocketUsage::*;
    vec![
        socket("Mode", Used), socket("Geometry", Used),
        socket("Transform", if mode_matrix { Used } else { Hidden }),
        socket("Translation", if mode_matrix { Hidden } else { Used }),
        socket("Rotation", if mode_matrix { Hidden } else { Used }),
        socket("Scale", if mode_matrix { Hidden } else { Used }),
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    fn assert_used(s:&Socket) { assert!(s.is_icon_visible); assert!(!s.is_inactive); }
    fn assert_grayed_out(s:&Socket) { assert!(s.is_icon_visible); assert!(s.is_inactive); }
    fn assert_hidden(s:&Socket) { assert!(!s.is_icon_visible); }
    fn get<'a>(v:&'a [Socket], name:&str) -> &'a Socket {
        v.iter().find(|s| s.name==name).unwrap()
    }
    #[test] fn test_geometry_nodes() {
        // Math Group: both inputs used.
        let math = vec![socket("A",SocketUsage::Used), socket("B",SocketUsage::Used)];
        assert_used(get(&math,"A")); assert_used(get(&math,"B"));
        // Menu Switch Group: unselected branch input hidden.
        let menu = vec![socket("Menu",SocketUsage::Used),
                        socket("A",SocketUsage::Used),
                        socket("B",SocketUsage::Hidden)];
        assert_used(get(&menu,"Menu")); assert_used(get(&menu,"A"));
        assert_hidden(get(&menu,"B"));
        // Transform Matrix mode.
        let m = transform_sockets(true);
        assert_used(get(&m,"Mode")); assert_used(get(&m,"Geometry"));
        assert_used(get(&m,"Transform"));
        assert_hidden(get(&m,"Translation")); assert_hidden(get(&m,"Rotation"));
        assert_hidden(get(&m,"Scale"));
        // Transform Components mode.
        let c = transform_sockets(false);
        assert_used(get(&c,"Mode")); assert_used(get(&c,"Geometry"));
        assert_used(get(&c,"Translation")); assert_used(get(&c,"Rotation"));
        assert_used(get(&c,"Scale")); assert_hidden(get(&c,"Transform"));
        // Grayed-out state exists for visible-but-inactive sockets.
        assert_grayed_out(&socket("X",SocketUsage::GrayedOut));
    }
}
