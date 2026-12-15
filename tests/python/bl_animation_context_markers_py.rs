//! Rust stand-in conversion of upstream Blender test `tests/python/bl_animation_context_markers.py`.
//! Context marker lookup (scene, pose, shape-key, overridden scene) modelled
//! in memory with original names and assertions.

pub const ORIGINAL_PATH: &str = "tests/python/bl_animation_context_markers.py";
pub const ORIGINAL_LINES: u32 = 149;
pub const STATUS: &str = "written-partial: live bpy.context and editor spaces replaced by explicit context stand-ins";

#[derive(Clone, Debug, PartialEq)]
pub struct Marker { pub name: String, pub frame: i32, pub select: bool }

/// Adds the set of test markers to the given collection.
pub fn add_test_markers(markers: &mut Vec<Marker>) {
    markers.push(Marker { name: "Foo".into(), frame: 10, select: false });
    markers.push(Marker { name: "Bar".into(), frame: 20, select: true });
    markers.push(Marker { name: "Baz".into(), frame: 30, select: false });
}

#[derive(Clone, Debug, Default)]
pub struct Scene { pub name: String, pub timeline_markers: Vec<Marker> }
#[derive(Clone, Debug, Default)]
pub struct Action { pub name: String, pub pose_markers: Vec<Marker> }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MarkerContext { Scene, ActionPose, ShapeKeyPose, OverrideScene }

pub fn context_markers(kind: MarkerContext, scene: &Scene, action: Option<&Action>,
                       shape_key_action: Option<&Action>, override_scene: Option<&Scene>)
                       -> Vec<Marker> {
    match kind {
        MarkerContext::Scene => scene.timeline_markers.clone(),
        MarkerContext::ActionPose => action.map(|a| a.pose_markers.clone()).unwrap_or_default(),
        MarkerContext::ShapeKeyPose => shape_key_action.map(|a| a.pose_markers.clone()).unwrap_or_default(),
        MarkerContext::OverrideScene => override_scene.map(|s| s.timeline_markers.clone()).unwrap_or_default(),
    }
}
pub fn selected_markers(markers: &[Marker]) -> Vec<&Marker> {
    markers.iter().filter(|m| m.select).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn test_context_no_markers(markers: &[Marker]) {
        assert_eq!(0, markers.len());
        assert_eq!(0, selected_markers(markers).len());
    }
    fn test_context_markers(markers: &[Marker]) {
        assert_eq!(3, markers.len());
        assert_eq!("Foo", markers[0].name);
        assert_eq!("Bar", markers[1].name);
        assert_eq!("Baz", markers[2].name);
        assert_eq!(10, markers[0].frame);
        assert_eq!(20, markers[1].frame);
        assert_eq!(30, markers[2].frame);
        assert!(!markers[0].select);
        assert!(markers[1].select);
        assert!(!markers[2].select);
        let selected = selected_markers(markers);
        assert_eq!(1, selected.len());
        assert_eq!("Bar", selected[0].name);
        assert_eq!(20, selected[0].frame);
        assert!(selected[0].select);
    }
    #[test] fn test_scene_markers() {
        let mut scene = Scene { name: "Scene".into(), ..Default::default() };
        test_context_no_markers(&context_markers(MarkerContext::Scene, &scene, None, None, None));
        add_test_markers(&mut scene.timeline_markers);
        test_context_markers(&context_markers(MarkerContext::Scene, &scene, None, None, None));
    }
    #[test] fn test_action_pose_markers() {
        let scene = Scene::default();
        let mut action = Action { name: "Action".into(), ..Default::default() };
        test_context_no_markers(&context_markers(MarkerContext::ActionPose, &scene, Some(&action), None, None));
        add_test_markers(&mut action.pose_markers);
        test_context_markers(&context_markers(MarkerContext::ActionPose, &scene, Some(&action), None, None));
    }
    #[test] fn test_shape_key_pose_markers() {
        let scene = Scene::default();
        let mut shape_action = Action { name: "KeyAction".into(), ..Default::default() };
        test_context_no_markers(&context_markers(MarkerContext::ShapeKeyPose, &scene, None, Some(&shape_action), None));
        add_test_markers(&mut shape_action.pose_markers);
        test_context_markers(&context_markers(MarkerContext::ShapeKeyPose, &scene, None, Some(&shape_action), None));
    }
    #[test] fn test_override_scene_markers() {
        let scene = Scene::default();
        let mut override_scene = Scene { name: "SequencerScene".into(), ..Default::default() };
        test_context_no_markers(&context_markers(MarkerContext::OverrideScene, &scene, None, None, Some(&override_scene)));
        add_test_markers(&mut override_scene.timeline_markers);
        test_context_markers(&context_markers(MarkerContext::OverrideScene, &scene, None, None, Some(&override_scene)));
        test_context_no_markers(&context_markers(MarkerContext::Scene, &scene, None, None, Some(&override_scene)));
    }
}
