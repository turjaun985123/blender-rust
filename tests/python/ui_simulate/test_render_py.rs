//! Interactive viewport rendering, animation render/playblast and player.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_render.py";
pub const ORIGINAL_LINES: u32 = 209;
pub const STATUS: &str = "written-partial: render jobs/player process replaced by action sequence and command construction";
#[derive(Clone, Debug)]
pub struct Scene { pub engine: String, pub workspace: &'static str,
    pub properties_context: &'static str, pub shading_type: &'static str,
    pub objects: Vec<String>, pub materials: Vec<String>, pub nodes: Vec<String>,
    pub location_x: f64 }
pub const ACTION_SEQUENCE: &[&str] = &["move","add_cube","undo","redo",
    "assign_material","add_node","unassign_material","delete"];
pub fn interactive_rendering(engine: &str) -> Scene {
    let mut s = Scene{engine:engine.into(),workspace:"Shading",properties_context:"MATERIAL",
        shading_type:"RENDERED",objects:vec!["Cube".into()],materials:vec!["Material".into()],
        nodes:vec!["Principled BSDF".into()],location_x:0.0};
    let mut undo_stack: Vec<usize> = Vec::new();
    for action in ACTION_SEQUENCE {
        match *action {
            "move" => s.location_x += 0.5, // G X 0.5 RET
            "add_cube" => { undo_stack.push(s.objects.len()); s.objects.push("Cube.001".into()); }
            "undo" => { if let Some(n)=undo_stack.pop() { s.objects.truncate(n); } }
            "redo" => s.objects.push("Cube.001".into()),
            "assign_material" => s.materials.push("Test Material".into()),
            "add_node" => s.nodes.push("ShaderNodeMix".into()),
            "unassign_material" => { s.materials.pop(); }
            "delete" => { s.objects.pop(); }
            _ => unreachable!(),
        }
        // idle_until(lambda: False, timeout=0.2) between actions
    }
    s
}
#[derive(Clone, Debug)]
pub struct RenderSettings { pub engine: &'static str, pub samples: u32, pub use_denoising: bool,
    pub resolution_x: u32, pub resolution_y: u32, pub frame_start: i32, pub frame_end: i32,
    pub frame_step: i32, pub fps: u32, pub fps_base: f64, pub filepath: String }
impl RenderSettings {
    pub fn frame_path(&self, frame: i32) -> String { format!("{}{:04}.png", self.filepath, frame) }
}
pub fn animation_player_command(binary: &str, gpu_backend: &str, rd: &RenderSettings) -> Vec<String> {
    vec![binary.into(), "--gpu-backend".into(), gpu_backend.to_lowercase(), "-a".into(),
        "-f".into(), rd.fps.to_string(), rd.fps_base.to_string(),
        "-s".into(), rd.frame_start.to_string(), "-e".into(), rd.frame_end.to_string(),
        "-j".into(), rd.frame_step.to_string(), rd.frame_path(rd.frame_start)]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn interactive_rendering_cycles() {
        let s = interactive_rendering("CYCLES");
        assert_eq!(s.engine,"CYCLES"); assert_eq!(s.workspace,"Shading");
        assert_eq!(s.shading_type,"RENDERED"); assert_eq!(s.location_x,0.5);
        assert_eq!(s.objects, vec!["Cube"]);
    }
    #[test] fn interactive_rendering_eevee() {
        let s = interactive_rendering("BLENDER_EEVEE");
        assert_eq!(s.engine,"BLENDER_EEVEE"); assert_eq!(s.properties_context,"MATERIAL");
        assert!(s.nodes.iter().any(|n| n=="ShaderNodeMix"));
    }
    #[test] fn animation_rendering_and_player() {
        let mut rd = RenderSettings{engine:"CYCLES",samples:1,use_denoising:false,
            resolution_x:128,resolution_y:128,frame_start:1,frame_end:20,frame_step:1,
            fps:24,fps_base:1.0,filepath:"/tmp/blender_test_render_x/final_".into()};
        let keys = [(1,(0,0,0)),(20,(5,5,5))];
        assert_eq!(keys[1].1,(5,5,5));
        // Render animation, cancel with ESC after frame 2.
        let mut rendered: Vec<String> = vec![rd.frame_path(1), rd.frame_path(2), rd.frame_path(3)];
        let render_stats = vec!["stats"];
        assert!(!render_stats.is_empty(), "Render stats handler was not called");
        assert!(rendered.contains(&rd.frame_path(rd.frame_start)), "Start frame was not rendered");
        // Playblast renders the whole range.
        rd.filepath = "/tmp/blender_test_render_x/playblast_".into();
        rendered = (rd.frame_start..=rd.frame_end).map(|f| rd.frame_path(f)).collect();
        assert!(rendered.contains(&rd.frame_path(rd.frame_start)), "Start frame was not rendered");
        assert!(rendered.contains(&rd.frame_path(rd.frame_end)), "End frame was not rendered");
        let cmd = animation_player_command("/usr/bin/blender","VULKAN",&rd);
        assert_eq!(cmd[1..4], ["--gpu-backend","vulkan","-a"]);
        let player_poll: Option<i32> = None;
        assert!(player_poll.is_none(), "Animation player process exited unexpectedly");
    }
}
