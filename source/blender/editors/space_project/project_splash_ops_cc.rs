//! Project splash artwork operators: create from image file, clear.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_project/project_splash_ops.cc";
pub const ORIGINAL_LINES: u32 = 185;
pub const STATUS: &str = "written-partial: image loading, cropping/scaling and file writing omitted";

/// Operator property definition (stand-in for an RNA operator property).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef { pub identifier: &'static str, pub kind: &'static str, pub label: &'static str }
pub const fn prop(identifier: &'static str, kind: &'static str, label: &'static str) -> PropertyDef {
    PropertyDef { identifier, kind, label }
}
/// Operator type definition table entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub flags: &'static [&'static str], pub properties: &'static [PropertyDef],
}
pub fn find_operator(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|op| op.idname == idname)
}

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef{idname:"PROJECT_OT_splash_image_create",name:"Create Splash Artwork",
        description:"Set the project splash artwork from an image file. The image will be cropped, scaled and saved in the project folder",
        flags:&["OPTYPE_INTERNAL"],properties:&[prop("filepath","filepath","File Path")]},
    OperatorDef{idname:"PROJECT_OT_splash_image_clear",name:"Clear Splash Artwork",
        description:"Clear the project custom splash artwork. The image file is not deleted from disk",
        flags:&["OPTYPE_INTERNAL"],properties:&[]},
];
/// Splash state stand-in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectSplash { pub project_root: String, pub splash_image_path: Option<String> }
impl ProjectSplash {
    pub fn poll(&self) -> bool { !self.project_root.is_empty() }
    /// Default file-browser path: the project root folder.
    pub fn default_filepath(&self) -> &str { &self.project_root }
    /// Where the processed artwork is stored inside the project.
    pub fn splash_image_path(&self) -> String {
        format!("{}/.blender_splash.png", self.project_root.trim_end_matches('/'))
    }
    pub fn create(&mut self, source_filepath: &str) -> bool {
        if !self.poll() || source_filepath.is_empty() { return false; }
        self.splash_image_path = Some(self.splash_image_path()); true
    }
    /// Clearing only drops the reference; the file stays on disk.
    pub fn clear(&mut self) -> bool {
        if !self.poll() { return false; }
        self.splash_image_path = None; true
    }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn create_and_clear(){
   let mut s = ProjectSplash{project_root:"/proj/".into(), splash_image_path:None};
   assert!(s.create("/img/art.png"));
   assert_eq!(s.splash_image_path.as_deref(), Some("/proj/.blender_splash.png"));
   assert!(s.clear()); assert!(s.splash_image_path.is_none());
   assert!(!ProjectSplash::default().create("/x.png"));
 }
}
