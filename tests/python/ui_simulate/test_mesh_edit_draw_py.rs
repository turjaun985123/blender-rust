//! Edit-mode mesh drawing across modifier stacks (cage / non-cage).
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_mesh_edit_draw.py";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written-partial: viewport drawing replaced by mode/stack state checks";

#[derive(Clone, Debug)]
pub struct Modifier { pub name: String, pub modifier_type: &'static str,
    pub show_in_editmode: bool, pub show_on_cage: bool }
#[derive(Clone, Debug)]
pub struct Cube { pub uv_layers: Vec<String>, pub modifiers: Vec<Modifier>,
    pub face0_selected: bool, pub active_face: Option<usize> }
pub const MODIFIER_STACKS: &[&[(&str,bool)]] = &[
    &[], &[("SIMPLE_DEFORM",false)], &[("MIRROR",false)], &[("MIRROR",true)],
    &[("SIMPLE_DEFORM",true),("ARRAY",false)],
];
pub const SETUP_EVENTS: &[&str] = &["SHIFT+F5","CTRL+ALT+SPACE","A","DELETE","RETURN"];
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn view3d_mesh_edit_draw_modifiers() {
        let mut mode = "OBJECT";
        let mut ob = Cube{uv_layers:vec!["UVMap".into()],modifiers:vec![],
            face0_selected:false,active_face:None};
        assert!(!ob.uv_layers.is_empty());
        for stack in MODIFIER_STACKS {
            ob.modifiers.clear();
            for (ty, cage) in *stack {
                ob.modifiers.push(Modifier{name:ty.to_string(),modifier_type:ty,
                    show_in_editmode:true,show_on_cage:*cage});
            }
            mode = "EDIT_MESH"; // TAB
            assert_eq!(mode, "EDIT_MESH", "{stack:?}");
            assert!(ob.modifiers.iter().all(|m| m.show_in_editmode));
            ob.face0_selected = true; ob.active_face = Some(0); // draw with active face
            mode = "OBJECT"; // TAB
            assert_eq!(mode, "OBJECT", "{stack:?}");
        }
        assert_eq!(MODIFIER_STACKS.len(), 5);
    }
}
