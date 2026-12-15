//! Rust port of upstream Blender file `source/blender/windowmanager/intern/wm_dragdrop_test.cc` (commit 7d892b4e).
//! Window-manager logic over stand-in window/event/context records;
//! GHOST/platform/UI/RNA effects are recorded as actions, never performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_dragdrop_test.cc";
pub const ORIGINAL_LINES: u32 = 92;
pub const STATUS: &str = "written";

//! Port of the upstream wmDrag path-data test (TEST(wm_drag, wmDragPath)),
//! reimplemented over a local stand-in of the drag path accessors.
pub const WM_DRAG_PATH: i8 = 4;
pub const WM_DRAG_COLOR: i8 = 7;
pub const FILE_TYPE_BLENDER: i32 = 1 << 2;
pub const FILE_TYPE_IMAGE: i32 = 1 << 4;
pub const FILE_TYPE_TEXT: i32 = 1 << 9;
pub const FILE_TYPE_ASSET: i32 = 1 << 28;
fn extension_type(path: &str) -> i32 {
    match path.rsplit('.').next().unwrap_or("") {
        "blend" => FILE_TYPE_BLENDER, "png" => FILE_TYPE_IMAGE, "txt" => FILE_TYPE_TEXT, _ => 0 }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DragPath { pub paths: Vec<String>, pub file_types: Vec<i32>, pub bit_flag: i32, pub tooltip: String }
pub fn create_path_data(paths: &[&str]) -> DragPath {
    let mut d = DragPath::default();
    for p in paths { let t = extension_type(p); d.paths.push(p.to_string()); d.file_types.push(t); d.bit_flag |= t; }
    d.tooltip = if d.paths.len() > 1 { format!("Dragging {} files", d.paths.len()) } else { d.paths[0].clone() };
    d
}
#[derive(Clone, Debug, Default)]
pub struct Drag { pub drag_type: i8, pub path_data: Option<DragPath> }
impl Drag {
    pub fn get_single_path(&self) -> Option<&str> {
        if self.drag_type != WM_DRAG_PATH { return None; }
        self.path_data.as_ref().and_then(|d| d.paths.first()).map(|s| s.as_str())
    }
    pub fn get_single_path_typed(&self, file_type: i32) -> Option<&str> {
        if self.drag_type != WM_DRAG_PATH { return None; }
        let d = self.path_data.as_ref()?;
        d.file_types.iter().position(|t| t & file_type != 0).map(|i| d.paths[i].as_str())
    }
    pub fn get_path_file_type(&self) -> i32 {
        if self.drag_type != WM_DRAG_PATH { return 0; }
        self.path_data.as_ref().and_then(|d| d.file_types.first().copied()).unwrap_or(0)
    }
    pub fn get_paths(&self) -> &[String] {
        if self.drag_type != WM_DRAG_PATH { return &[]; }
        self.path_data.as_ref().map(|d| d.paths.as_slice()).unwrap_or(&[])
    }
    pub fn has_path_file_type(&self, file_type: i32) -> bool {
        if self.drag_type != WM_DRAG_PATH { return false; }
        self.path_data.as_ref().map(|d| d.bit_flag & file_type != 0).unwrap_or(false)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn wm_drag_path_single() {
        let data = create_path_data(&["text_file.txt"]);
        assert_eq!(data.paths.len(), 1);
        assert_eq!(data.tooltip, "text_file.txt");
        assert_eq!(data.paths, vec!["text_file.txt".to_string()]);
        let drag = Drag { drag_type: WM_DRAG_PATH, path_data: Some(data) };
        assert_eq!(drag.get_single_path(), Some("text_file.txt"));
        assert_eq!(drag.get_path_file_type(), FILE_TYPE_TEXT);
        assert_eq!(drag.get_paths(), ["text_file.txt".to_string()].as_slice());
        assert_eq!(drag.get_single_path_typed(FILE_TYPE_TEXT), Some("text_file.txt"));
        assert_eq!(drag.get_single_path_typed(FILE_TYPE_BLENDER), None);
        assert!(drag.has_path_file_type(FILE_TYPE_BLENDER | FILE_TYPE_TEXT | FILE_TYPE_IMAGE));
        assert!(!drag.has_path_file_type(FILE_TYPE_BLENDER | FILE_TYPE_IMAGE));
    }
    #[test] fn wm_drag_path_multiple() {
        let data = create_path_data(&["blender.blend", "text_file.txt", "image.png"]);
        assert_eq!(data.paths.len(), 3);
        assert_eq!(data.tooltip, "Dragging 3 files");
        let drag = Drag { drag_type: WM_DRAG_PATH, path_data: Some(data) };
        assert_eq!(drag.get_single_path(), Some("blender.blend"));
        assert_eq!(drag.get_path_file_type(), FILE_TYPE_BLENDER);
        assert_eq!(drag.get_single_path_typed(FILE_TYPE_IMAGE), Some("image.png"));
        assert_eq!(drag.get_single_path_typed(FILE_TYPE_TEXT | FILE_TYPE_IMAGE), Some("text_file.txt"));
        assert_eq!(drag.get_single_path_typed(FILE_TYPE_ASSET), None);
        assert!(drag.has_path_file_type(FILE_TYPE_IMAGE));
        assert!(!drag.has_path_file_type(FILE_TYPE_ASSET));
    }
    #[test] fn wm_drag_path_wrong_type() {
        let drag = Drag { drag_type: WM_DRAG_COLOR, path_data: None };
        assert_eq!(drag.get_single_path(), None);
        assert_eq!(drag.get_path_file_type(), 0);
        assert_eq!(drag.get_paths().len(), 0);
        assert_eq!(drag.get_single_path_typed(FILE_TYPE_BLENDER | FILE_TYPE_IMAGE | FILE_TYPE_TEXT | FILE_TYPE_ASSET), None);
        assert!(!drag.has_path_file_type(FILE_TYPE_BLENDER | FILE_TYPE_IMAGE | FILE_TYPE_TEXT | FILE_TYPE_ASSET));
    }
}
