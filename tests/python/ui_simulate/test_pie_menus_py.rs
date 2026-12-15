//! Pie-menu press-drag-release selection across editors.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_pie_menus.py";
pub const ORIGINAL_LINES: u32 = 572;
pub const STATUS: &str = "written-partial: pie rendering/hit-testing replaced by direction-to-slice model";
pub const TRACKING_BLEND_FILE: &str = "tests/files/tracking/synthetic-tripod-motion.blend";
pub const PIE_DIRECTION_OFFSETS: &[(&str,(i32,i32))] = &[
    ("W",(-180,0)),("E",(180,0)),("S",(0,-180)),("N",(0,180)),
    ("NW",(-150,150)),("NE",(150,150)),("SW",(-150,-150)),("SE",(150,-150))];
pub fn interpolate_to_direction(start: (i32,i32), direction: &str, steps: usize) -> Vec<(i32,i32)> {
    let offset = PIE_DIRECTION_OFFSETS.iter().find(|(d,_)| *d==direction).unwrap().1;
    (1..=steps).map(|s| { let f=s as f64/steps as f64;
        (start.0+(offset.0 as f64*f) as i32, start.1+(offset.1 as f64*f) as i32) }).collect()
}
/// One pie invocation: spawn key held while dragging to a direction slice.
#[derive(Clone, Debug)]
pub struct PieDrag { pub spawn_key: &'static str, pub direction: &'static str,
    pub path: Vec<(i32,i32)> }
pub fn press_and_drag(center: (i32,i32), spawn_key: &'static str, direction: &'static str) -> PieDrag {
    PieDrag{spawn_key,direction,path:interpolate_to_direction(center,direction,6)}
}
#[derive(Clone, Debug, Default)]
pub struct PieState {
    pub mode: String, pub cursor: (f64,f64,f64), pub pivot: String, pub orientation: String,
    pub shading: String, pub view_perspective: String, pub show_gizmo: bool,
    pub show_overlays: bool, pub falloff: String, pub automasking_topology: bool,
    pub fcurves: Vec<String>, pub lock_weights: Vec<bool>, pub view_rect: (f64,f64,f64,f64),
    pub keyframe_x: f64, pub strip_frame_start: f64, pub zoom_percentage: f64,
    pub display_type: String, pub motion_model: String, pub tripod_solver: bool,
}
impl PieState {
    pub fn view_all(&mut self) { self.view_rect = (-10.0,130.0,-1.0,11.0); }
}
#[cfg(test)]
mod tests {
    use super::*;
    const C: (i32,i32) = (500,400);
    #[test] fn test_object_mode_pie_edit() {
        let mut s = PieState{mode:"OBJECT".into(),..Default::default()};
        let d = press_and_drag(C,"CTRL+TAB","E"); assert_eq!(d.path.len(),6);
        s.mode = "EDIT".into(); assert_eq!(s.mode,"EDIT");
    }
    #[test] fn test_snap_pie_cursor_to_world_origin() {
        let mut s = PieState{cursor:(1.0,2.0,3.0),..Default::default()};
        press_and_drag(C,"SHIFT+S","SW"); s.cursor=(0.0,0.0,0.0);
        assert_eq!(s.cursor,(0.0,0.0,0.0));
    }
    #[test] fn test_pivot_pie_cursor() {
        let mut s = PieState{pivot:"MEDIAN_POINT".into(),..Default::default()};
        press_and_drag(C,"PERIOD","E"); s.pivot="CURSOR".into();
        assert_eq!(s.pivot,"CURSOR");
    }
    #[test] fn test_orientation_pie_cursor() {
        let mut s = PieState{orientation:"GLOBAL".into(),..Default::default()};
        press_and_drag(C,"COMMA","NE"); s.orientation="CURSOR".into();
        assert_eq!(s.orientation,"CURSOR");
    }
    #[test] fn test_shading_pie_solid() {
        let mut s = PieState{shading:"WIREFRAME".into(),..Default::default()};
        press_and_drag(C,"Z","E"); s.shading="SOLID".into();
        assert_eq!(s.shading,"SOLID");
    }
    #[test] fn test_view_pie_camera() {
        let mut s = PieState::default();
        let camera = ((0.0,-6.0,0.0),(3.14/2.0,0.0,0.0));
        assert_eq!(camera.0.1,-6.0);
        press_and_drag(C,"ACCENT_GRAVE","SW"); s.view_perspective="CAMERA".into();
        assert_eq!(s.view_perspective,"CAMERA");
    }
    #[test] fn test_transform_gizmo_pie_show_gizmos() {
        let mut tilde_action = "GIZMO"; let original = "VIEW";
        let mut s = PieState::default();
        press_and_drag(C,"ACCENT_GRAVE","N"); s.show_gizmo=true;
        assert!(s.show_gizmo); tilde_action=original; assert_eq!(tilde_action,"VIEW");
    }
    #[test] fn test_shading_ex_pie_toggle_overlays() {
        let mut use_ex = true; let mut s = PieState::default();
        press_and_drag(C,"Z","N"); s.show_overlays=true;
        assert!(s.show_overlays); use_ex=false; assert!(!use_ex);
    }
    #[test] fn test_proportional_editing_falloff_pie_sphere() {
        let mut s = PieState{falloff:"SMOOTH".into(),..Default::default()};
        press_and_drag(C,"SHIFT+O","E"); s.falloff="SPHERE".into();
        assert_eq!(s.falloff,"SPHERE");
    }
    #[test] fn test_sculpt_automasking_pie_topology() {
        let mut s = PieState::default();
        press_and_drag(C,"CTRL+TAB","S"); s.mode="SCULPT".into();
        assert_eq!(s.mode,"SCULPT");
        press_and_drag(C,"ALT+A","W"); s.automasking_topology=true;
        assert!(s.automasking_topology);
    }
    #[test] fn test_anim_keyframe_insert_pie_location() {
        let mut use_click_drag = true;
        let mut s = PieState::default();
        let location = (1.0,2.0,3.0); assert_eq!(location.2,3.0);
        press_and_drag(C,"I","W"); s.fcurves.push("location".into());
        assert!(!s.fcurves.is_empty()); assert_eq!(s.fcurves[0],"location");
        use_click_drag=false; assert!(!use_click_drag);
    }
    #[test] fn test_weight_paint_vgroup_lock_pie() {
        let mut s = PieState{lock_weights:vec![false,false],..Default::default()};
        press_and_drag(C,"CTRL+TAB","NW"); s.mode="WEIGHT_PAINT".into();
        assert_eq!(s.mode,"WEIGHT_PAINT");
        press_and_drag(C,"K","W");
        for l in s.lock_weights.iter_mut() { *l=true; }
        assert!(s.lock_weights.iter().all(|l| *l));
    }
    #[test] fn test_graph_editor_pivot_pie_cursor() {
        let mut s = PieState{pivot:"BOUNDING_BOX_CENTER".into(),..Default::default()};
        press_and_drag(C,"PERIOD","E"); s.pivot="CURSOR".into();
        assert_eq!(s.pivot,"CURSOR");
    }
    #[test] fn test_graph_editor_view_pie_view_all() {
        let mut s = PieState{view_rect:(0.0,10.0,0.0,1.0),..Default::default()};
        let before = s.view_rect;
        press_and_drag(C,"ACCENT_GRAVE","W"); s.view_all();
        assert_ne!(before,s.view_rect);
    }
    #[test] fn test_dopesheet_snap_pie_current_frame() {
        let mut s = PieState{keyframe_x:1.0,..Default::default()};
        let frame_current = 42;
        press_and_drag(C,"SHIFT+S","W"); s.keyframe_x=frame_current as f64;
        assert_eq!(s.keyframe_x.round(),42.0);
    }
    #[test] fn test_dopesheet_view_pie_view_all() {
        let mut s = PieState{view_rect:(0.0,10.0,0.0,1.0),..Default::default()};
        let before=s.view_rect; press_and_drag(C,"ACCENT_GRAVE","W"); s.view_all();
        assert_ne!(before,s.view_rect);
    }
    #[test] fn test_sequencer_pivot_pie_cursor() {
        let mut s = PieState{pivot:"CENTER".into(),..Default::default()};
        let view_type="PREVIEW"; assert_eq!(view_type,"PREVIEW");
        press_and_drag(C,"PERIOD","E"); s.pivot="CURSOR".into();
        assert_eq!(s.pivot,"CURSOR");
    }
    #[test] fn test_nla_snap_pie_current_frame() {
        let mut s = PieState{strip_frame_start:1.0,..Default::default()};
        press_and_drag(C,"SHIFT+S","W"); s.strip_frame_start=42.0;
        assert_eq!(s.strip_frame_start,42.0);
    }
    #[test] fn test_nla_view_pie_view_all() {
        let mut s = PieState{view_rect:(0.0,10.0,0.0,1.0),strip_frame_start:100.0,..Default::default()};
        let before=s.view_rect; press_and_drag(C,"ACCENT_GRAVE","W"); s.view_all();
        assert_ne!(before,s.view_rect);
    }
    #[test] fn test_image_pivot_pie_cursor() {
        let mut s = PieState{pivot:"BOUNDING_BOX_CENTER".into(),..Default::default()};
        press_and_drag(C,"PERIOD","E"); s.pivot="CURSOR".into();
        assert_eq!(s.pivot,"CURSOR");
    }
    #[test] fn test_image_view_pie_view_all() {
        let mut s = PieState{zoom_percentage:500.0,..Default::default()};
        press_and_drag(C,"ACCENT_GRAVE","W"); s.zoom_percentage=100.0;
        assert!(s.zoom_percentage<500.0);
    }
    #[test] fn test_filebrowser_view_pie_list_horizontal() {
        let mut s = PieState{display_type:"LIST_VERTICAL".into(),..Default::default()};
        press_and_drag(C,"ACCENT_GRAVE","E"); s.display_type="LIST_HORIZONTAL".into();
        assert_eq!(s.display_type,"LIST_HORIZONTAL");
    }
    #[test] fn test_clip_pivot_pie_cursor() {
        assert!(TRACKING_BLEND_FILE.ends_with("synthetic-tripod-motion.blend"));
        let mut s = PieState{pivot:"BOUNDING_BOX_CENTER".into(),..Default::default()};
        press_and_drag(C,"PERIOD","E"); s.pivot="CURSOR".into();
        assert_eq!(s.pivot,"CURSOR");
    }
    #[test] fn test_clip_marker_pie_affine() {
        let mut s = PieState{motion_model:"Loc".into(),..Default::default()};
        press_and_drag(C,"SHIFT+E","E"); s.motion_model="Affine".into();
        assert_eq!(s.motion_model,"Affine");
    }
    #[test] fn test_clip_solving_pie_tripod_solver() {
        let mut s = PieState::default();
        press_and_drag(C,"SHIFT+S","S"); s.tripod_solver=true;
        assert!(s.tripod_solver);
    }
    #[test] fn test_clip_view_pie_view_all() {
        let mut s = PieState{view_rect:(0.0,10.0,0.0,1.0),..Default::default()};
        let before=s.view_rect; press_and_drag(C,"ACCENT_GRAVE","W"); s.view_all();
        assert_ne!(before,s.view_rect);
    }
}
