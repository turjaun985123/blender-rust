//! Sequencer compositor modifier with a single-input node group and ID mask.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_sequencer.py";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written-partial: strip/node datablocks replaced by stand-in structs";
#[derive(Clone, Debug)]
pub struct Socket { pub name: &'static str, pub in_out: &'static str, pub socket_type: &'static str }
#[derive(Clone, Debug)]
pub struct NodeGroup { pub name: &'static str, pub tree_type: &'static str,
    pub interface: Vec<Socket>, pub nodes: Vec<&'static str>, pub links: Vec<(&'static str,&'static str)> }
#[derive(Clone, Debug)]
pub struct StripModifier { pub name: &'static str, pub modifier_type: &'static str,
    pub node_group: Option<String>, pub show_expanded: bool,
    pub input_mask_type: &'static str, pub input_mask_id: Option<String> }
#[derive(Clone, Debug)]
pub struct MovieStrip { pub name: &'static str, pub filepath: String, pub channel: i32,
    pub frame_start: i32, pub select: bool, pub modifiers: Vec<StripModifier> }
pub fn movie_path(dir: &str) -> String {
    format!("{}/../../files/compositor/motion.mp4", dir.trim_end_matches('/'))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn compositor_modifier_mask_with_single_input() {
        let mut strip = MovieStrip{name:"Movie",filepath:movie_path("/ui_simulate"),
            channel:1,frame_start:1,select:true,modifiers:vec![]};
        assert!(strip.filepath.ends_with("files/compositor/motion.mp4"));
        let group = NodeGroup{name:"Compositor Nodes",tree_type:"CompositorNodeTree",
            interface:vec![Socket{name:"Image",in_out:"INPUT",socket_type:"NodeSocketColor"},
                           Socket{name:"Image",in_out:"OUTPUT",socket_type:"NodeSocketColor"}],
            nodes:vec!["NodeGroupInput","NodeGroupOutput"],
            links:vec![("Group Input.Image","Group Output.Image")]};
        assert_eq!(group.interface.iter().filter(|s| s.in_out=="INPUT").count(), 1);
        assert_eq!(group.interface.iter().filter(|s| s.in_out=="OUTPUT").count(), 1);
        strip.modifiers.push(StripModifier{name:"Compositor",modifier_type:"COMPOSITOR",
            node_group:Some(group.name.into()),show_expanded:true,
            input_mask_type:"STRIP",input_mask_id:None});
        let mut properties_context = "SCENE";
        properties_context = "STRIP_MODIFIER";
        assert_eq!(properties_context, "STRIP_MODIFIER");
        let mask = "Mask".to_string();
        strip.modifiers[0].input_mask_type = "ID";
        strip.modifiers[0].input_mask_id = Some(mask.clone());
        assert_eq!(strip.modifiers[0].input_mask_type, "ID");
        assert_eq!(strip.modifiers[0].input_mask_id.as_deref(), Some(mask.as_str()));
    }
}
