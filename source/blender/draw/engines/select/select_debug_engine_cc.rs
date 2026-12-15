//! Rust equivalent of upstream `source/blender/draw/engines/select/select_debug_engine.cc` (write-only conversion, commit 7d892b4e).
//! Debug engine drawing the select-id texture as color-coded fullscreen pass.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/select/select_debug_engine.cc";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written-partial";
pub const OMISSIONS: &str = "GPU pass submission recorded as plan; texture/framebuffer objects are stand-ins";

#[derive(Clone, Debug, Default)]
pub struct ShaderCache { pub select_debug: &'static str }
impl ShaderCache {
    pub fn new() -> Self { Self { select_debug: "select_debug_fullscreen" } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DrawPlan {
    pub pass_name: &'static str,
    pub write_color: bool,
    pub blend_alpha: bool,
    pub shader: &'static str,
    pub texture_binding: &'static str,
    pub procedural_tris: u32,
    pub procedural_verts: u32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Instance;
impl Instance {
    pub fn name(&self) -> &'static str { "Select ID Debug" }
    /// None when the select texture does not exist yet (early return).
    pub fn draw(&self, has_select_texture: bool) -> Option<DrawPlan> {
        if !has_select_texture { return None; }
        Some(DrawPlan { pass_name: "SelectEngineDebug", write_color: true,
                        blend_alpha: true, shader: "select_debug_fullscreen",
                        texture_binding: "image", procedural_tris: 1,
                        procedural_verts: 3 })
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn debug_draw() {
        assert_eq!(Instance.name(), "Select ID Debug");
        assert!(Instance.draw(false).is_none());
        let p = Instance.draw(true).unwrap();
        assert!(p.write_color && p.blend_alpha && p.procedural_verts == 3);
    }
}
