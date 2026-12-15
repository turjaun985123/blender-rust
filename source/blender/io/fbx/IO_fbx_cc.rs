//! Rust equivalent of upstream Blender file `source/blender/io/fbx/IO_fbx.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/fbx/IO_fbx.cc";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written-partial: Blender context access and importer_main behind FbxImportProvider trait; timing report preserved";

use std::time::Instant;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FbxImportParams {
    pub filepath: String,
}
/// Stand-in Blender context data.
#[derive(Clone, Copy, Debug, Default)]
pub struct ContextData {
    pub main: u64,
    pub scene: Option<u64>,
    pub view_layer: Option<u64>,
}
pub trait FbxImportProvider {
    fn context_data(&self) -> ContextData;
    fn importer_main(
        &mut self, main: u64, scene: Option<u64>, view_layer: Option<u64>,
        params: &FbxImportParams,
    );
    fn print(&mut self, text: &str);
}
fn basename(path: &str) -> &str {
    path.trim_end_matches('/').rsplit('/').next().unwrap_or(path)
}
pub fn report_duration<P: FbxImportProvider>(
    provider: &mut P, job: &str, start: Instant, path: &str,
) {
    let duration = start.elapsed();
    provider.print(&format!(
        "FBX {} of '{}' took {:?}\n", job, basename(path), duration));
}
pub fn fbx_import<P: FbxImportProvider>(provider: &mut P, params: &FbxImportParams) {
    let start = Instant::now();
    let data = provider.context_data();
    let view_layer = if data.scene.is_some() { data.view_layer } else { None };
    provider.importer_main(data.main, data.scene, view_layer, params);
    report_duration(provider, "import", start, &params.filepath);
}
