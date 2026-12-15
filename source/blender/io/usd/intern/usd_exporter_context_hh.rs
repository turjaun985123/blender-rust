//! Rust counterpart of upstream `usd_exporter_context.hh`: state bundle
//! handed to every USD writer during export.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_exporter_context.hh";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

use std::rc::Rc;

/// Subset of `USDExportParams` consulted through the context.
#[derive(Debug, Clone, PartialEq)]
pub struct UsdExportParams {
    pub root_prim_path: String,
    pub merge_parent_xform: bool,
    pub use_instancing: bool,
    pub export_shapekeys: bool,
    pub export_armatures: bool,
    pub allow_unicode: bool,
}

impl Default for UsdExportParams {
    fn default() -> Self {
        Self {
            root_prim_path: String::new(),
            merge_parent_xform: false,
            use_instancing: false,
            export_shapekeys: true,
            export_armatures: true,
            allow_unicode: true,
        }
    }
}

pub type ObjectId = String;
/// Current export time code; fetched per call because the context is
/// reused across animation frames.
pub type GetTimeCodeFn = Rc<dyn Fn() -> f64>;
/// Exports an image (name, frame) and returns its asset path.
pub type ExportImageFn = Rc<dyn Fn(&str, i32) -> String>;
/// Registers a skel/shape-key path for an object (point-instancer writer).
pub type AddSkelMappingFn = Rc<dyn Fn(&ObjectId, &str)>;

#[derive(Clone)]
pub struct UsdExporterContext {
    pub bmain_id: String,
    pub depsgraph_id: String,
    /// Root-layer real path of the stage being written.
    pub stage_root_layer_path: String,
    pub usd_path: String,
    pub get_time_code: GetTimeCodeFn,
    pub export_params: UsdExportParams,
    pub export_file_path: String,
    pub export_image_fn: Option<ExportImageFn>,
    pub add_skel_mapping_fn: Option<AddSkelMappingFn>,
    pub hierarchy_iterator_id: Option<String>,
}

impl UsdExporterContext {
    pub fn time_code(&self) -> f64 {
        (self.get_time_code)()
    }
    /// Copy retargeted at another prim path, sharing callbacks.
    pub fn with_path(&self, usd_path: String) -> Self {
        let mut copy = self.clone();
        copy.usd_path = usd_path;
        copy
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    #[test]
    fn time_code_from_callback() {
        let frame = Rc::new(Cell::new(3.0f64));
        let f2 = Rc::clone(&frame);
        let ctx = UsdExporterContext {
            bmain_id: "Main".into(),
            depsgraph_id: "Depsgraph".into(),
            stage_root_layer_path: "/tmp/out.usdc".into(),
            usd_path: "/root/Cube".into(),
            get_time_code: Rc::new(move || f2.get()),
            export_params: UsdExportParams::default(),
            export_file_path: "/tmp/out.usdc".into(),
            export_image_fn: None,
            add_skel_mapping_fn: None,
            hierarchy_iterator_id: None,
        };
        assert_eq!(ctx.time_code(), 3.0);
        frame.set(7.0);
        assert_eq!(ctx.time_code(), 7.0);
        assert_eq!(ctx.with_path("/root/Other".into()).usd_path, "/root/Other");
    }
}
