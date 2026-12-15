//! Window screenshot: find the View3D WINDOW region, save its pixels as PNG.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Window.screenshot.0.py";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written-partial: bpy window/region access and imbuf PNG write (region search and rect logic written)";
#[derive(Clone, Debug)] pub struct Region { pub kind: &'static str, pub x: i64, pub y: i64,
    pub width: i64, pub height: i64 }
#[derive(Clone, Debug)] pub struct Area { pub kind: &'static str, pub regions: Vec<Region> }
/// First WINDOW region of the first VIEW_3D area (both loops break early).
pub fn find_view3d_window_region(areas: &[Area]) -> Option<&Region> {
    for area in areas { if area.kind == "VIEW_3D" {
        for region in &area.regions { if region.kind == "WINDOW" { return Some(region); } }
        break; } } None }
pub fn region_rect(region: &Region) -> ((i64, i64), (i64, i64)) {
    ((region.x, region.y), (region.x + region.width, region.y + region.height)) }
pub const OUTPUT_FILEPATH: &str = "/tmp/viewport.png"; pub const FILE_TYPE: &str = "PNG";
/// Screenshot pixels are (height, width, channels); the image buffer is
/// created as (width, height) and filled with the raw bytes.
pub fn image_dimensions(pixel_shape: (usize, usize)) -> (usize, usize) {
    let (height, width) = pixel_shape; (width, height) }
pub fn steps(areas: &[Area]) -> Vec<&'static str> {
    if find_view3d_window_region(areas).is_none() { return Vec::new(); }
    vec!["window.screenshot(region=region_rect)", "imbuf.new((width, height))",
        "ibuf.file_type = PNG", "buf.cast(B)[:] = pixels.cast(B)", "imbuf.write(/tmp/viewport.png)"] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn finds_region() { let areas = vec![Area { kind: "VIEW_3D", regions: vec![
            Region { kind: "HEADER", x: 0, y: 0, width: 10, height: 2 },
            Region { kind: "WINDOW", x: 5, y: 7, width: 100, height: 50 }] }];
        let region = find_view3d_window_region(&areas).unwrap();
        assert_eq!(region_rect(region), ((5, 7), (105, 57)));
        assert_eq!(image_dimensions((50, 100)), (100, 50)); } }
