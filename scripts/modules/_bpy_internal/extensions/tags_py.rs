//! Extension tag names (for translation pickup).
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/extensions/tags.py";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";

pub const ADDONS:&[&str]=&["3D View","Add Curve","Add Mesh","All","Animation","Bake","Camera","Compositing","Development","Game Engine","Geometry Nodes","Grease Pencil","Import-Export","Lighting","Material","Mesh","Modeling","Node","Object","Paint","Physics","Pipeline","Render","Rigging","Scene","Sculpt","Sequencer","System","Text Editor","Tracking","UV","User Interface"];
pub const ASSET_LIBRARIES:&[&str]=&["Brush","Compositor","Geometry Nodes","Hair","Material","Model","Shading","World"];
pub const THEMES:&[&str]=&["Accessibility","Colorful","Dark","High Contrast","Inspired By","Light","Print"];
#[cfg(test)] mod tests{use super::*;#[test] fn tables(){assert!(ADDONS.contains(&"Animation"));assert!(THEMES.contains(&"Dark"));}}
