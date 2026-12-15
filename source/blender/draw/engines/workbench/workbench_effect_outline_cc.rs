//! Port of upstream Blender `source/blender/draw/engines/workbench/workbench_effect_outline.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_effect_outline.cc";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written-partial: GPU pass submission recorded as plan";

//! Outline effect: samples the object-id buffer to detect object outlines.

#[derive(Clone, Debug, PartialEq)]
pub struct OutlinePlan {
    pub shader: &'static str,
    pub write_color: bool,
    pub blend_alpha_premul: bool,
    pub bind_world_data_ubo: bool,
    pub bind_object_id_buffer: bool,
    /// Procedural fullscreen triangle: (prim, instance count, vertex count).
    pub draw_procedural: (&'static str, u32, u32),
    pub framebuffer_color_attachment: &'static str,
    pub framebuffer_depth_attachment: &'static str,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct OutlinePass { pub enabled: bool }

impl OutlinePass {
    pub fn init(&mut self, draw_outline: bool) { self.enabled = draw_outline; }

    pub fn sync(&self) -> Option<OutlinePlan> {
        if !self.enabled { return None; }
        Some(OutlinePlan {
            shader: "workbench_effect_outline",
            write_color: true, blend_alpha_premul: true,
            bind_world_data_ubo: true, bind_object_id_buffer: true,
            draw_procedural: ("GPU_PRIM_TRIS", 1, 3),
            framebuffer_color_attachment: "color_tx",
            framebuffer_depth_attachment: "GPU_ATTACHMENT_NONE",
        })
    }

    /// Returns true when a submission would happen.
    pub fn draw(&self) -> bool { self.enabled }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn disabled_is_noop() {
        let mut p = OutlinePass::default();
        p.init(false);
        assert!(p.sync().is_none() && !p.draw());
        p.init(true);
        assert_eq!(p.sync().unwrap().draw_procedural, ("GPU_PRIM_TRIS", 1, 3));
    }
}
