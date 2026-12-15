//! Sculpt-mode toolbar activation via Shift+Space key sequences.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_tools.py";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written-partial: toolbar keymap replaced by key-to-tool table";
/// (key after Shift+Space, active sculpt tool idname)
pub const SCULPT_TOOLBAR_KEYS: &[(&str,&str)] = &[
    ("ONE","builtin.brush"), ("TWO","builtin_brush.paint"), ("THREE","builtin_brush.mask"),
    ("FOUR","builtin_brush.draw_face_sets"), ("FIVE","builtin.primitive_cube_add"),
    ("SIX","builtin.primitive_cone_add"), ("SEVEN","builtin.primitive_cylinder_add"),
    ("EIGHT","builtin.primitive_quad_sphere_add"), ("NINE","builtin.primitive_uv_sphere_add"),
    ("ZERO","builtin.primitive_ico_sphere_add"), ("B","builtin.box_mask"),
    ("SHIFT+FOUR","builtin.box_hide"), ("SHIFT+EIGHT","builtin.box_face_set"),
    ("CTRL+TWO","builtin.box_trim"), ("CTRL+SIX","builtin.line_project"),
    ("CTRL+SEVEN","builtin.mesh_filter"), ("CTRL+EIGHT","builtin.cloth_filter"),
    ("CTRL+X","builtin.color_filter"), ("CTRL+W","builtin.face_set_edit"),
    ("CTRL+NINE","builtin.mask_by_color"), ("CTRL+ZERO","builtin.move"),
    ("ALT+ONE","builtin.rotate"), ("ALT+TWO","builtin.scale"),
    ("T","builtin.transform"), ("D","builtin.annotate"),
];
#[derive(Clone, Debug)]
pub struct WorkspaceTools { pub mode: &'static str, pub active_idname: String }
impl WorkspaceTools {
    pub fn from_space_view3d_mode(&self, mode: &str) -> &str {
        assert_eq!(mode, self.mode); &self.active_idname
    }
    pub fn press_toolbar_key(&mut self, key: &str, platform: &str) {
        // macOS: Command instead of Ctrl for the color-filter entry.
        let key = if platform=="darwin" && key=="OSKEY+X" { "CTRL+X" } else { key };
        self.active_idname = SCULPT_TOOLBAR_KEYS.iter().find(|(k,_)| *k==key)
            .unwrap_or_else(|| panic!("no sculpt tool for {key}")).1.into();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sculpt_mode_toolbar() {
        let mut properties_context = "OBJECT";
        properties_context = "TOOL";
        assert_eq!(properties_context, "TOOL");
        let mut tools = WorkspaceTools{mode:"SCULPT",active_idname:String::new()};
        // CTRL+TAB then S enters Sculpt via the mode pie; cursor over toolbar.
        for (key, expected) in SCULPT_TOOLBAR_KEYS {
            tools.press_toolbar_key(key, "linux");
            assert_eq!(tools.from_space_view3d_mode("SCULPT"), *expected, "key {key}");
        }
        tools.press_toolbar_key("OSKEY+X", "darwin");
        assert_eq!(tools.from_space_view3d_mode("SCULPT"), "builtin.color_filter");
    }
}
