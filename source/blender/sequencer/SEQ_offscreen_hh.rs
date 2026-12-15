//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_offscreen.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: GPU offscreen drawing callback modelled as registered state.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_offscreen.hh";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written-partial";

pub const OB_RENDER: i32 = 6;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DrawViewRequest {
    pub depsgraph_id: u64,
    pub scene_id: u64,
    pub draw_type: i32,
    pub object_id: Option<u64>,
    pub width: i32,
    pub height: i32,
    pub imbuf_flags: u32,
    pub offscreen_flags: u32,
    pub view_id: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawViewResult {
    pub image_id: Option<u64>,
    pub error: String,
}
/// Registered `view3d_fn` stand-in: editors install the real drawer.
#[derive(Clone, Debug, Default)]
pub struct OffscreenDrawer {
    pub registered: bool,
    pub last_request: Option<DrawViewRequest>,
}
impl OffscreenDrawer {
    pub fn register(&mut self) { self.registered = true; }
    pub fn draw(&mut self, request: DrawViewRequest) -> DrawViewResult {
        self.last_request = Some(request);
        if !self.registered {
            return DrawViewResult { image_id: None,
                                    error: "no offscreen draw function registered".into() };
        }
        if request.width <= 0 || request.height <= 0 {
            return DrawViewResult { image_id: None, error: "invalid size".into() };
        }
        DrawViewResult { image_id: Some(1), error: String::new() }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_gate() {
        let mut d = OffscreenDrawer::default();
        let req = DrawViewRequest { width: 64, height: 64, ..Default::default() };
        assert!(d.draw(req).image_id.is_none());
        d.register();
        assert!(d.draw(req).image_id.is_some());
    }
}
