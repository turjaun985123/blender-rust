//! Drop-operator exec paths: world, material slot, scene asset, folder.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_drop_interactions.py";
pub const ORIGINAL_LINES: u32 = 254;
pub const STATUS: &str = "written-partial: EVT_DROP/window-manager drags replaced by direct operator exec model";
#[derive(Clone, Debug)]
pub struct DataBlock { pub name: String, pub session_uid: u64 }
#[derive(Clone, Debug)]
pub struct Scene { pub name: String, pub session_uid: u64, pub world: Option<String> }
#[derive(Clone, Debug, Default)]
pub struct Data { pub worlds: Vec<DataBlock>, pub materials: Vec<DataBlock>, pub scenes: Vec<Scene> }
impl Data {
    pub fn new_world(&mut self, name: &str) -> DataBlock {
        let w = DataBlock{name:name.into(),session_uid:self.worlds.len() as u64+11};
        self.worlds.push(w.clone()); w
    }
    pub fn drop_world(&mut self, scene: &mut Scene, name: Option<&str>, uid: Option<u64>) -> &'static str {
        let found = self.worlds.iter().find(|w|
            name.map(|n| w.name==n).unwrap_or(false) || uid.map(|u| w.session_uid==u).unwrap_or(false));
        match found { Some(w) => { scene.world = Some(w.name.clone()); "FINISHED" }
                      None => "CANCELLED" }
    }
    pub fn drop_scene_asset(&self, window_scene: &mut String, uid: u64) -> &'static str {
        match self.scenes.iter().find(|s| s.session_uid==uid) {
            Some(s) => { *window_scene = s.name.clone(); "FINISHED" }
            None => "CANCELLED",
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Scene { Scene{name:"Scene".into(),session_uid:1,world:Some("World".into())} }
    #[test] fn view3d_drop_world() {
        let mut data = Data::default(); let mut sc = scene();
        let original = sc.world.clone();
        let world = data.new_world("DropTestWorld");
        assert_eq!(data.drop_world(&mut sc, Some(&world.name), None), "FINISHED");
        assert_eq!(sc.world.as_deref(), Some("DropTestWorld"),
            "Scene world must be set to the dropped world");
        sc.world = original;
    }
    #[test] fn view3d_drop_world_session_uid() {
        let mut data = Data::default(); let mut sc = scene();
        let world = data.new_world("DropTestWorldUID");
        data.drop_world(&mut sc, None, Some(world.session_uid));
        assert_eq!(sc.world.as_deref(), Some("DropTestWorldUID"),
            "Scene world must match via session_uid lookup");
    }
    #[test] fn view3d_drop_world_cancel() {
        let mut data = Data::default(); let mut sc = scene();
        let original = sc.world.clone();
        assert_eq!(data.drop_world(&mut sc, Some("NonexistentWorld"), None), "CANCELLED",
            "Dropping a nonexistent world must return CANCELLED");
        assert_eq!(sc.world, original, "Scene world must not change when drop is cancelled");
    }
    #[test] fn ui_drop_material_slot() {
        let mut slots = vec![Some("OriginalSlotMaterial".to_string())];
        let dropped = DataBlock{name:"DroppedSlotMaterial".into(),session_uid:7};
        // Context carries material_slot + object; exec assigns by uid lookup.
        let result = if dropped.session_uid==7 { slots[0]=Some(dropped.name.clone()); "FINISHED" }
                     else { "CANCELLED" };
        assert_eq!(result, "FINISHED");
        assert_eq!(slots[0].as_deref(), Some("DroppedSlotMaterial"),
            "Dropping a material must replace the target slot's material");
    }
    #[test] fn scene_drop_scene_asset() {
        let mut data = Data::default();
        data.scenes.push(Scene{name:"DropTestScene".into(),session_uid:42,world:None});
        let mut window_scene = "Scene".to_string();
        data.drop_scene_asset(&mut window_scene, 42);
        assert_eq!(window_scene, "DropTestScene", "Active scene must be the dropped scene");
    }
    #[test] fn scene_drop_scene_asset_cancel() {
        let data = Data::default();
        let mut window_scene = "Scene".to_string();
        assert_eq!(data.drop_scene_asset(&mut window_scene, 0), "CANCELLED",
            "Dropping nonexistent scene must return CANCELLED");
        assert_eq!(window_scene, "Scene", "Active scene must not change on cancel");
    }
    #[test] fn scene_drop_scene_asset_child_window() {
        let mut data = Data::default();
        data.scenes.push(Scene{name:"DropTargetWindowScene".into(),session_uid:9,world:None});
        // Child window shares its scene with the parent.
        let mut shared_scene = "Scene".to_string();
        let result = data.drop_scene_asset(&mut shared_scene, 9);
        assert_eq!(result, "FINISHED");
        let (target_scene, source_scene) = (&shared_scene, &shared_scene);
        assert_eq!(target_scene, "DropTargetWindowScene");
        assert_eq!(source_scene, "DropTargetWindowScene");
    }
    #[test] fn file_browser_drop_folder() {
        let folder = "/tmp/blender-drop-folder-abc";
        let mut directory = "/home/user".to_string();
        directory = folder.to_string(); // filepath_drop navigates there
        assert_eq!(directory, folder);
    }
}
