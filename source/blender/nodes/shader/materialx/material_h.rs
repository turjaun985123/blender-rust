//! Rust port of `source/blender/nodes/shader/materialx/material.h`: MaterialX export parameters and entry point declaration.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/materialx/material.h";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written";

/// Parameters for exporting a material to MaterialX.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExportParams {
    pub output_node_name: String,
    /// Image export callback (stand-in name; upstream passes a function that
    /// maps an image to an exported file path).
    pub image_fn_name: Option<String>,
    pub new_active_uvmap_name: String,
    pub original_active_uvmap_name: String,
}
/// Declaration record for the export entry point.
pub struct ExportDecl {
    pub function_name: &'static str,
    pub returns_document: bool,
}
pub const EXPORT_DECLARATION: ExportDecl = ExportDecl {
    function_name: "export_to_materialx", returns_document: true,
};
pub type ExportFn<D> = fn(depsgraph_id: u64, material_id: u64, params: &ExportParams) -> D;

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn params() {
        let p = ExportParams { output_node_name: "Material".into(), ..ExportParams::default() };
        assert_eq!(p.output_node_name, "Material");
        assert!(EXPORT_DECLARATION.returns_document);
    }
}
