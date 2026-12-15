//! Image-buffer sampling operator helpers: draw callback for the
//! sample readout, exit/cancel cleanup, and the poll that requires
//! an image editor with an image. Sample colour math is real; the
//! region draw is recorded as an action.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_util_imbuf.hh";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written-partial: region draw recorded as an action";

#[derive(Clone, Debug, PartialEq)]
pub enum ImbufSampleAction {
    DrawSample { text: String, color: [f32; 4] },
    RemoveDrawCallback,
    Cancelled,
}

#[derive(Clone, Debug, Default)]
pub struct ImbufSampleState {
    pub active: bool,
    pub has_draw_callback: bool,
    pub sample_co: [i32; 2],
    pub sample_color: [f32; 4],
}

pub fn imbuf_sample_poll(has_image_space: bool, has_image: bool) -> bool {
    has_image_space && has_image
}

/// Sample a pixel from an RGBA float buffer (row-major, bottom-up).
pub fn sample_pixel(pixels: &[[f32; 4]], width: i32, height: i32,
                    co: [i32; 2]) -> Option<[f32; 4]> {
    if co[0] < 0 || co[1] < 0 || co[0] >= width || co[1] >= height {
        return None;
    }
    pixels.get((co[1] * width + co[0]) as usize).copied()
}

pub fn sample_text(co: [i32; 2], color: [f32; 4]) -> String {
    format!("({}, {}): R {:.3} G {:.3} B {:.3} A {:.3}",
        co[0], co[1], color[0], color[1], color[2], color[3])
}

pub fn imbuf_sample_draw(state: &ImbufSampleState) -> Option<ImbufSampleAction> {
    state.active.then(|| ImbufSampleAction::DrawSample {
        text: sample_text(state.sample_co, state.sample_color),
        color: state.sample_color,
    })
}

pub fn imbuf_sample_exit(state: &mut ImbufSampleState) -> Vec<ImbufSampleAction> {
    let mut actions = Vec::new();
    if state.has_draw_callback {
        actions.push(ImbufSampleAction::RemoveDrawCallback);
    }
    state.active = false;
    state.has_draw_callback = false;
    actions
}

pub fn imbuf_sample_cancel(state: &mut ImbufSampleState) -> Vec<ImbufSampleAction> {
    let mut actions = imbuf_sample_exit(state);
    actions.push(ImbufSampleAction::Cancelled);
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_and_lifecycle() {
        let pixels = vec![[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]];
        assert_eq!(sample_pixel(&pixels, 2, 1, [1, 0]), Some([0.0, 1.0, 0.0, 1.0]));
        assert_eq!(sample_pixel(&pixels, 2, 1, [5, 0]), None);
        let mut state = ImbufSampleState { active: true, has_draw_callback: true,
            sample_co: [1, 0], sample_color: [0.0, 1.0, 0.0, 1.0] };
        assert!(imbuf_sample_draw(&state).is_some());
        assert_eq!(imbuf_sample_cancel(&mut state).len(), 2);
        assert!(!state.active);
        assert!(imbuf_sample_poll(true, true));
        assert!(!imbuf_sample_poll(true, false));
    }
}
