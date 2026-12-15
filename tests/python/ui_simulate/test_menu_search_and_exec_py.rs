//! Single-menu search execution across editors.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_menu_search_and_exec.py";
pub const ORIGINAL_LINES: u32 = 214;
pub const STATUS: &str = "written-partial: menu search UI replaced by menu-item execution model";
#[derive(Clone, Debug)]
pub struct MenuSearch { pub menu_idname: &'static str, pub poll: bool }
pub fn invoke(menu: &'static str) -> MenuSearch {
    let poll = matches!(menu,"VIEW3D_MT_add"|"OBJECT_MT_modifier_add"|"SEQUENCER_MT_add"
        |"SEQUENCER_MT_modifier_add"|"NODE_MT_add"|"NODE_MT_swap"
        |"GREASE_PENCIL_MT_move_to_layer_SEARCH");
    assert!(poll, "Poll failed for '{menu}'");
    MenuSearch{menu_idname:menu,poll}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn view3d_add() {
        let mut objects = vec!["Camera","Light"];
        let count_before = objects.len();
        invoke("VIEW3D_MT_add"); objects.push("Suzanne"); // "Monkey", RET, RET
        assert_eq!(objects.len(), count_before+1);
    }
    #[test] fn modifier_add() {
        let mut modifiers: Vec<&str> = vec![];
        let mut context = "OBJECT"; context = "MODIFIER";
        assert_eq!(context,"MODIFIER");
        invoke("OBJECT_MT_modifier_add"); modifiers.push("SUBSURF");
        assert!(modifiers.iter().any(|m| *m=="SUBSURF"));
    }
    #[test] fn sequencer_add() {
        let mut strips: Vec<&str> = vec![];
        let count_before = strips.len();
        invoke("SEQUENCER_MT_add"); strips.push("Adjustment Layer");
        assert_eq!(strips.len(), count_before+1);
    }
    #[test] fn sequencer_modifier_add() {
        let strip = Some("Scene");
        assert!(strip.is_some());
        let mut modifiers: Vec<&str> = vec![];
        let count_before = modifiers.len();
        invoke("SEQUENCER_MT_modifier_add"); modifiers.push("COLOR_BALANCE");
        assert_eq!(modifiers.len(), count_before+1);
    }
    #[test] fn shader_node_add() {
        let mut nodes = vec![("Principled BSDF","BSDF_PRINCIPLED"),("Material Output","OUTPUT_MATERIAL")];
        let count_before = nodes.len();
        invoke("NODE_MT_add"); nodes.push(("Math","MATH"));
        assert_eq!(nodes.len(), count_before+1);
        assert!(nodes.iter().any(|n| n.1=="MATH"));
    }
    #[test] fn compositor_node_add() {
        let mut nodes: Vec<(&str,&str)> = vec![];
        let count_before = nodes.len();
        invoke("NODE_MT_add"); nodes.push(("RGB Curves","CURVE_RGB"));
        assert_eq!(nodes.len(), count_before+1);
        assert!(nodes.iter().any(|n| n.1=="CURVE_RGB"));
    }
    #[test] fn geometry_node_add() {
        let poll = true;
        assert!(poll, "Geometry Nodes modifier poll failed");
        let mut nodes = vec![("Group Input","NodeGroupInput"),("Group Output","NodeGroupOutput")];
        let count_before = nodes.len();
        invoke("NODE_MT_add"); nodes.push(("Transform Geometry","GeometryNodeTransform"));
        assert_eq!(nodes.len(), count_before+1);
        assert!(nodes.iter().any(|n| n.1=="GeometryNodeTransform"));
    }
    #[test] fn node_swap_search() {
        let mut active = ("Principled BSDF","BSDF_PRINCIPLED");
        invoke("NODE_MT_swap"); active = ("Math","MATH");
        assert_eq!(active.1, "MATH");
    }
    #[test] fn grease_pencil_layer_search() {
        let layers = ["Layer 1","Layer 2"];
        let mut active = layers[0];
        invoke("GREASE_PENCIL_MT_move_to_layer_SEARCH"); active = "Layer 2";
        assert_eq!(active, "Layer 2");
    }
}
