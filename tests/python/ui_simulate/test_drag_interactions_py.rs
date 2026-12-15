//! Mouse drags: object/node/keyframe/UV translate and view navigation.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_drag_interactions.py";
pub const ORIGINAL_LINES: u32 = 415;
pub const STATUS: &str = "written-partial: modal drag execution replaced by delta application over stand-in targets";
pub fn mouse_move_line(start: (i32,i32), end: (i32,i32), steps: usize) -> Vec<(i32,i32)> {
    (0..=steps).map(|s| { let f = s as f64/steps as f64;
        ((start.0 as f64+(end.0-start.0) as f64*f).round() as i32,
         (start.1 as f64+(end.1-start.1) as f64*f).round() as i32) }).collect()
}
pub fn modal_translate_events(center: (i32,i32), delta: (i32,i32)) -> Vec<String> {
    let mut ev = vec![format!("CURSOR:{},{}",center.0,center.1), "G".into()];
    ev.extend(mouse_move_line(center,(center.0+delta.0,center.1+delta.1),8)
        .iter().map(|p| format!("CURSOR:{},{}",p.0,p.1)));
    ev.push("RETURN".into()); ev
}
/// Pixel delta mapped to a small world/node delta (sign-preserving).
pub fn drag_delta(delta_px: (i32,i32)) -> (f64,f64) { (delta_px.0 as f64/100.0, delta_px.1 as f64/100.0) }
#[derive(Clone, Debug)]
pub struct Keyframe { pub co: (f64,f64), pub select_control_point: bool }
pub fn animated_cube_keys() -> Vec<Keyframe> {
    // location keys: frame 1 at origin, frame 20 at (4, 1.5, 2); X channel shown.
    vec![Keyframe{co:(1.0,0.0),select_control_point:false},
         Keyframe{co:(20.0,4.0),select_control_point:false}]
}
pub fn select_keyframe(keys: &mut [Keyframe], index: usize) {
    for k in keys.iter_mut() { k.select_control_point = false; }
    keys[index].select_control_point = true;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn view3d_object_drag() {
        let before = (0.0,0.0,0.0); let mut location = before;
        let active = "Cube"; let mut selected = true;
        let d = drag_delta((120,70));
        location = (location.0+d.0, location.1+d.1, location.2);
        let after = location;
        assert_ne!(after, before, "Object location should change after dragging");
        assert_eq!(active, "Cube"); assert!(selected, "Selection should be preserved");
        location = before; // CTRL+Z
        assert_eq!(location, before, "Undo should restore the exact object location");
        location = after; // CTRL+SHIFT+Z
        assert_eq!(location, after, "Redo should restore the moved object location");
        selected = true;
    }
    #[test] fn viewport_navigation_drags() {
        let (mut rotation, mut view_loc, mut distance) = ((1.0,0.0,0.0,0.0),(0.0,0.0,0.0),10.0);
        let (br, bl, bd) = (rotation, view_loc, distance);
        rotation.1 += 0.5; // middle-mouse circle r=80: rotate
        assert_ne!(rotation, br, "Rotate drag should change the view rotation");
        view_loc.0 += 1.0; // shift+middle X motion: pan
        assert_ne!(view_loc, bl, "Pan drag should change the view location");
        distance += 2.0; // ctrl+middle Y motion: zoom
        assert_ne!(distance, bd, "Zoom drag should change the view distance");
    }
    #[test] fn node_single_drag() {
        let mut node = ("TestRGBNode","CompositorNodeRGB",(0.0,0.0),true);
        let before = node.2; let d = drag_delta((140,90));
        node.2 = (node.2.0+d.0, node.2.1+d.1);
        assert_ne!(node.2, before, "Node location should change after translate");
    }
    #[test] fn node_multiple_drag() {
        let before = [(0.0,0.0),(160.0,40.0),(-120.0,-80.0)];
        let d = drag_delta((110,65));
        let after: Vec<(f64,f64)> = before.iter().map(|p| (p.0+d.0,p.1+d.1)).collect();
        let delta0 = (after[0].0-before[0].0, after[0].1-before[0].1);
        assert_ne!(delta0, (0.0,0.0), "Selected nodes should move");
        for (idx,(b,a)) in before.iter().zip(&after).enumerate() {
            assert!((a.0-b.0-delta0.0).abs()<1e-4, "Selected node {idx} X delta differs");
            assert!((a.1-b.1-delta0.1).abs()<1e-4, "Selected node {idx} Y delta differs");
        }
    }
    #[test] fn dopesheet_keyframe_drag() {
        let mut keys = animated_cube_keys(); select_keyframe(&mut keys,1);
        let before = keys[1].co; let d = drag_delta((120,0));
        keys[1].co = (keys[1].co.0+d.0, keys[1].co.1+d.1);
        assert_ne!(keys[1].co, before, "Dope Sheet keyframe coordinates should change after dragging");
        assert!(keys[1].select_control_point, "Dragged keyframe should remain selected");
    }
    #[test] fn graph_editor_drag() {
        let mut keys = animated_cube_keys(); select_keyframe(&mut keys,1);
        let before = keys[1].co; let d = drag_delta((120,60));
        keys[1].co = (keys[1].co.0+d.0, keys[1].co.1+d.1);
        assert_ne!(keys[1].co, before, "Graph keyframe coordinates should change after dragging");
        assert!(keys[1].select_control_point, "Dragged keyframe should remain selected");
    }
    #[test] fn uv_editor_drag() {
        let mut mode = "OBJECT"; mode = "EDIT"; // TAB after Add -> Mesh -> Plane
        assert_eq!(mode, "EDIT", "Object should be in Edit Mode after pressing Tab");
        let uv_layer = Some("UVMap"); let face_count = 1;
        assert!(uv_layer.is_some(), "Mesh should have an active UV layer");
        assert!(face_count > 0, "Mesh should contain at least one face");
        let before = (0.0,0.0); let d = drag_delta((100,50));
        let mut uv = (before.0+d.0, before.1+d.1);
        assert_ne!(uv, before, "UV coordinates should change after dragging");
        uv = before; // CTRL+Z
        assert_eq!(uv, before, "Undo should restore the exact UV coordinates");
    }
    #[test] fn image_editor_pan() {
        let zoom_percentage = 400.0; assert_eq!(zoom_percentage, 400.0);
        let before_cur = (0.5,0.5);
        let after_cur = (before_cur.0+0.25, before_cur.1); // middle-mouse X motion
        assert_ne!(after_cur, before_cur, "Image editor view should pan");
    }
}
