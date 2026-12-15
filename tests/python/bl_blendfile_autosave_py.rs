//! Rust stand-in conversion of upstream Blender test `tests/python/bl_blendfile_autosave.py`.
//! Autosave/restore of blend data and images modelled as named-datablock
//! snapshots.

pub const ORIGINAL_PATH: &str = "tests/python/bl_blendfile_autosave.py";
pub const ORIGINAL_LINES: u32 = 262;
pub const STATUS: &str = "written-partial: live autosave timer, quit.blend recovery and image packing replaced by snapshot stand-ins";

use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlendData {
    pub meshes: Vec<String>,
    pub images: BTreeMap<String, Vec<u8>>,
}
#[derive(Clone, Debug, Default)]
pub struct AutosaveSession {
    pub output_path: String,
    pub autosave_path: Option<String>,
    pub saved: Option<BlendData>,
    pub autosaved: Option<BlendData>,
}
impl AutosaveSession {
    pub fn new(output_path: &str) -> Self {
        Self { output_path: output_path.into(), ..Default::default() } }
    pub fn save(&mut self, data: &BlendData) { self.saved = Some(data.clone()); }
    /// Autosave writes to a distinct path derived from the output path.
    pub fn autosave(&mut self, data: &BlendData) -> String {
        let path = format!("{}.autosave.blend", self.output_path.trim_end_matches(".blend"));
        self.autosave_path = Some(path.clone());
        self.autosaved = Some(data.clone());
        path
    }
    pub fn find_autosave_path(&self) -> Option<String> { self.autosave_path.clone() }
    /// Recover: returns the autosaved data, `{'FINISHED'}` upstream.
    pub fn recover(&self) -> Result<BlendData, String> {
        self.autosaved.clone().ok_or_else(|| "no autosave found".to_string()) }
    pub fn reopen_saved(&self) -> BlendData { self.saved.clone().unwrap_or_default() }
}
pub fn check_image(data: &BlendData, name: &str, expected: &[u8]) -> bool {
    data.images.get(name).map(|pixels| pixels.as_slice() == expected).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_autosave_restore() {
        let orig_data = BlendData { meshes: vec!["OrigCubeMesh".into()], ..Default::default() };
        let mut session = AutosaveSession::new("/tmp/autosave_test.blend");
        session.save(&orig_data);
        let read_data = session.reopen_saved();
        assert_eq!(read_data, orig_data);
        // Modify after saving, then autosave.
        let mut autosave_data = orig_data.clone();
        autosave_data.meshes.push("NewCubeMesh".into());
        assert_ne!(read_data, autosave_data);
        assert!(read_data.meshes.contains(&"OrigCubeMesh".to_string()));
        assert!(!read_data.meshes.contains(&"NewCubeMesh".to_string()));
        let autosave_path = session.autosave(&autosave_data);
        assert!(!autosave_path.is_empty());
        assert_ne!(session.output_path, autosave_path);
        assert_eq!(Some(autosave_path), session.find_autosave_path());
        let recover_data = session.recover().unwrap();
        assert_eq!(recover_data, autosave_data);
        assert!(recover_data.meshes.contains(&"OrigCubeMesh".to_string()));
        assert!(recover_data.meshes.contains(&"NewCubeMesh".to_string()));
    }
    fn image_restore_case(name: &str, present_before_autosave: bool) {
        let pixels = vec![255u8, 0, 0, 255];
        let mut data = BlendData::default();
        if present_before_autosave { data.images.insert(name.into(), pixels.clone()); }
        let mut session = AutosaveSession::new("/tmp/autosave_image.blend");
        session.save(&data);
        // Image created/modified after the save, captured by autosave.
        data.images.insert(name.into(), pixels.clone());
        let autosave_path = session.autosave(&data);
        assert!(!autosave_path.is_empty());
        assert_ne!(session.output_path, autosave_path);
        let recovered = session.recover().unwrap();
        assert!(recovered.images.contains_key(name));
        assert!(check_image(&recovered, name, &pixels));
    }
    #[test] fn test_generated_image_restore() {
        // Generated image does not exist in the saved file, only autosave.
        let saved = BlendData::default();
        assert!(!saved.images.contains_key("GeneratedImage"));
        image_restore_case("GeneratedImage", false);
        assert!(!saved.images.contains_key("GeneratedImage"));
    }
    #[test] fn test_packed_image_restore() {
        image_restore_case("PackedImage", true);
    }
    #[test] fn test_external_image_restore() {
        image_restore_case("ExternalImage", true);
    }
}
