//! Custom render engine: solid-color result, viewport update/draw with GPU texture.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.RenderEngine.1.py";
pub const ORIGINAL_LINES: u32 = 186;
pub const STATUS: &str = "written-partial: bpy RenderEngine/depsgraph and gpu texture/draw execution (sizing, pixels, panel compat logic written)";
pub const BL_IDNAME: &str = "CUSTOM"; pub const BL_LABEL: &str = "Custom";
pub const BL_USE_PREVIEW: bool = true;
pub const EXCLUDE_PANELS: &[&str] = &["VIEWLAYER_PT_filter", "VIEWLAYER_PT_layer_passes"];
#[derive(Clone, Copy, Debug)] pub struct RenderSettings { pub resolution_x: u32, pub resolution_y: u32,
    pub resolution_percentage: u32 }
#[derive(Clone, Debug, PartialEq)] pub struct RenderResult { pub size_x: u32, pub size_y: u32,
    pub pass_name: &'static str, pub rect: Vec<[f64; 4]> }
#[derive(Clone, Debug, Default)] pub struct CustomRenderEngine {
    pub size_x: u32, pub size_y: u32, pub is_preview: bool,
    pub scene_data: Option<Vec<String>>, pub draw_data: Option<CustomDrawData> }
impl CustomRenderEngine {
    pub fn new(is_preview: bool) -> Self { Self { is_preview, ..Self::default() } }
    /// `render()`: scale resolution, fill Combined pass with preview/final color.
    pub fn render(&mut self, scene: &RenderSettings) -> RenderResult {
        let scale = scene.resolution_percentage as f64 / 100.0;
        self.size_x = (scene.resolution_x as f64 * scale) as u32;
        self.size_y = (scene.resolution_y as f64 * scale) as u32;
        let color = if self.is_preview { [0.1, 0.2, 0.1, 1.0] } else { [0.2, 0.1, 0.1, 1.0] };
        let pixel_count = (self.size_x * self.size_y) as usize;
        RenderResult { size_x: self.size_x, size_y: self.size_y, pass_name: "Combined",
            rect: vec![color; pixel_count] } }
    /// `view_update()`: first call collects datablocks; later calls report
    /// updates; object instances are (re)built on first/material/object change.
    pub fn view_update(&mut self, datablock_names: &[&str], updated_names: &[&str],
            material_updated: bool, object_updated: bool) -> ViewUpdateReport {
        let first_time = self.scene_data.is_none();
        let mut messages = Vec::new();
        if first_time { self.scene_data = Some(datablock_names.iter().map(|s| s.to_string()).collect()); }
        else { for name in updated_names { messages.push(format!("Datablock updated: {}", name)); }
            if material_updated { messages.push("Materials updated".to_string()); } }
        ViewUpdateReport { first_time, messages,
            rebuild_instances: first_time || object_updated } }
    /// `view_draw()` command sequence; recreates draw data on dimension change.
    pub fn view_draw(&mut self, dimensions: (u32, u32)) -> Vec<&'static str> {
        let mut steps = vec!["gpu.state.blend_set(ALPHA_PREMULT)", "bind_display_space_shader(scene)"];
        if self.draw_data.as_ref().map(|d| d.dimensions) != Some(dimensions) {
            self.draw_data = Some(CustomDrawData::new(dimensions)); steps.push("CustomDrawData(dimensions)"); }
        steps.extend(["draw_data.draw()", "unbind_display_space_shader()", "gpu.state.blend_set(NONE)"]);
        steps }
}
#[derive(Clone, Debug, PartialEq)] pub struct ViewUpdateReport { pub first_time: bool,
    pub messages: Vec<String>, pub rebuild_instances: bool }
#[derive(Clone, Debug, PartialEq)] pub struct CustomDrawData { pub dimensions: (u32, u32),
    pub texture_format: &'static str, pub pixels: Vec<f32> }
impl CustomDrawData {
    /// RGBA16F texture filled with the green preview color, one texel per pixel.
    pub fn new(dimensions: (u32, u32)) -> Self { let (w, h) = dimensions;
        let mut pixels = Vec::with_capacity((w * h * 4) as usize);
        for _ in 0..(w * h) { pixels.extend([0.1f32, 0.2, 0.1, 1.0]); }
        Self { dimensions, texture_format: "RGBA16F", pixels } }
    pub fn draw_command(&self) -> (&'static str, (u32, u32), u32, u32) {
        ("draw_texture_2d", (0, 0), self.dimensions.0, self.dimensions.1) }
}
#[derive(Clone, Debug)] pub struct PanelCompat { pub name: &'static str, pub compat_engines: Vec<&'static str> }
/// Panels compatible with BLENDER_RENDER, minus the excluded two.
pub fn get_panels(panels: &[PanelCompat]) -> Vec<&'static str> { panels.iter()
    .filter(|p| p.compat_engines.contains(&"BLENDER_RENDER") && !EXCLUDE_PANELS.contains(&p.name))
    .map(|p| p.name).collect() }
pub fn register(panels: &mut [PanelCompat]) { for p in panels.iter_mut() {
    if p.compat_engines.contains(&"BLENDER_RENDER") && !EXCLUDE_PANELS.contains(&p.name)
        && !p.compat_engines.contains(&BL_IDNAME) { p.compat_engines.push(BL_IDNAME); } } }
pub fn unregister(panels: &mut [PanelCompat]) { for p in panels.iter_mut() {
    p.compat_engines.retain(|e| *e != BL_IDNAME); } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn render_fill() { let mut engine = CustomRenderEngine::new(true);
        let result = engine.render(&RenderSettings { resolution_x: 1920, resolution_y: 1080,
            resolution_percentage: 50 });
        assert_eq!((result.size_x, result.size_y), (960, 540));
        assert_eq!(result.rect.len(), 960 * 540); assert_eq!(result.rect[0], [0.1, 0.2, 0.1, 1.0]); }
    #[test] fn panels() { let mut panels = vec![
            PanelCompat { name: "A", compat_engines: vec!["BLENDER_RENDER"] },
            PanelCompat { name: "VIEWLAYER_PT_filter", compat_engines: vec!["BLENDER_RENDER"] }];
        register(&mut panels); assert!(panels[0].compat_engines.contains(&"CUSTOM"));
        assert!(!panels[1].compat_engines.contains(&"CUSTOM"));
        unregister(&mut panels); assert!(!panels[0].compat_engines.contains(&"CUSTOM")); } }
