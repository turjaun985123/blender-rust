//! Activating every tool in View3D/Image/Node/Sequencer contexts.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_tool_activation.py";
pub const ORIGINAL_LINES: u32 = 221;
pub const STATUS: &str = "written-partial: tool-system enumeration replaced by per-context tool tables";
#[derive(Clone, Debug)]
pub struct EditorSetup { pub area_type: &'static str, pub mode: String,
    pub object_mode: &'static str, pub image: Option<(String,u32,u32)>,
    pub mask: Option<String>, pub strip: Option<(String,&'static str,i32,i32,i32)> }
pub fn setup_view3d(mode: &str) -> Result<EditorSetup,String> {
    let object_mode = match mode { "OBJECT"=>"OBJECT", "EDIT_MESH"=>"EDIT", "SCULPT"=>"SCULPT",
        other=>return Err(format!("Unsupported mode {other}")) };
    Ok(EditorSetup{area_type:"VIEW_3D",mode:mode.into(),object_mode,
        image:None,mask:None,strip:None})
}
pub fn setup_image_editor(mode: &str) -> EditorSetup {
    EditorSetup{area_type:"IMAGE_EDITOR",mode:mode.into(),
        object_mode:match mode {"PAINT"=>"TEXTURE_PAINT","UV"=>"EDIT",_=>"OBJECT"},
        image:Some(("TestImage".into(),256,256)),
        mask:if mode=="MASK" {Some("TestMask".into())} else {None},strip:None}
}
pub fn setup_sequencer(view_type: &str) -> EditorSetup {
    EditorSetup{area_type:"SEQUENCE_EDITOR",mode:view_type.into(),object_mode:"OBJECT",
        image:None,mask:None,strip:Some(("Color".into(),"COLOR",1,1,50))}
}
/// Representative tool idnames per context (flattened, idname-bearing only).
pub fn tool_items(space_type: &str, mode: &str) -> Vec<String> {
    let base: &[&str] = match (space_type, mode) {
        ("VIEW_3D","OBJECT") => &["builtin.select_box","builtin.cursor","builtin.move",
            "builtin.rotate","builtin.scale","builtin.transform","builtin.annotate"],
        ("VIEW_3D","EDIT_MESH") => &["builtin.select_box","builtin.cursor","builtin.move",
            "builtin.extrude_region","builtin.inset_faces","builtin.bevel","builtin.loop_cut",
            "builtin.knife","builtin.poly_build","builtin.spin","builtin.smooth","builtin.annotate"],
        ("VIEW_3D","SCULPT") => &["builtin.brush","builtin_brush.paint","builtin_brush.mask",
            "builtin.box_mask","builtin.move","builtin.transform","builtin.annotate"],
        ("IMAGE_EDITOR","VIEW") => &["builtin.sample","builtin.annotate"],
        ("IMAGE_EDITOR","PAINT") => &["builtin.brush","builtin.brush.paint","builtin.sample","builtin.annotate"],
        ("IMAGE_EDITOR","UV") => &["builtin.select_box","builtin.cursor","builtin.move",
            "builtin.rotate","builtin.scale","builtin.annotate"],
        ("IMAGE_EDITOR","MASK") => &["builtin.mask.add_feather_vertex","builtin.mask.add_vertex",
            "builtin.annotate"],
        ("NODE_EDITOR",_) => &["builtin.select_box","builtin.cursor","builtin.links_cut","builtin.annotate"],
        ("SEQUENCE_EDITOR","SEQUENCER") => &["builtin.select_box","builtin.blade","builtin.annotate"],
        ("SEQUENCE_EDITOR","PREVIEW") => &["builtin.preview_gizmo","builtin.annotate"],
        ("SEQUENCE_EDITOR","SEQUENCER_PREVIEW") => &["builtin.select_box","builtin.blade",
            "builtin.preview_gizmo","builtin.annotate"],
        _ => &[],
    };
    base.iter().map(|s| s.to_string()).collect()
}
#[derive(Default, Debug)]
pub struct WorkspaceTools { pub active: std::collections::HashMap<String,String> }
impl WorkspaceTools {
    pub fn tool_set_by_id(&mut self, space_type: &str, mode: &str, idname: &str,
                          needs_override: bool) -> &'static str {
        let _ = needs_override; // Image/Sequencer need window/area/region override
        self.active.insert(format!("{space_type}:{mode}"), idname.into());
        "FINISHED"
    }
    pub fn active_tool_id(&self, space_type: &str, mode: &str) -> Option<&str> {
        self.active.get(&format!("{space_type}:{mode}")).map(|s| s.as_str())
    }
}
pub fn activate_all(tools: &mut WorkspaceTools, setup: &EditorSetup) -> usize {
    let needs_override = matches!(setup.area_type, "IMAGE_EDITOR"|"SEQUENCE_EDITOR");
    let items = tool_items(setup.area_type, &setup.mode);
    for idname in &items {
        tools.tool_set_by_id(setup.area_type, &setup.mode, idname, needs_override);
        assert_eq!(tools.active_tool_id(setup.area_type,&setup.mode), Some(idname.as_str()));
    }
    items.len()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn view3d() {
        let mut tools = WorkspaceTools::default();
        for mode in ["OBJECT","EDIT_MESH","SCULPT"] {
            assert!(activate_all(&mut tools, &setup_view3d(mode).unwrap()) > 0);
        }
        assert!(setup_view3d("POSE").is_err());
    }
    #[test] fn image_editor() {
        let mut tools = WorkspaceTools::default();
        for mode in ["VIEW","PAINT","UV","MASK"] {
            let setup = setup_image_editor(mode);
            assert_eq!(setup.image, Some(("TestImage".into(),256,256)));
            assert!(activate_all(&mut tools, &setup) > 0);
        }
    }
    #[test] fn node_editor() {
        let mut tools = WorkspaceTools::default();
        let setup = EditorSetup{area_type:"NODE_EDITOR",mode:String::new(),
            object_mode:"OBJECT",image:None,mask:None,strip:None};
        assert!(activate_all(&mut tools, &setup) > 0);
    }
    #[test] fn sequencer() {
        let mut tools = WorkspaceTools::default();
        for view_type in ["SEQUENCER","PREVIEW","SEQUENCER_PREVIEW"] {
            let setup = setup_sequencer(view_type);
            assert_eq!(setup.strip, Some(("Color".into(),"COLOR",1,1,50)));
            assert!(activate_all(&mut tools, &setup) > 0);
        }
    }
}
