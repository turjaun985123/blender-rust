//! Rust equivalent of Blender `transform_draw_cursors.hh`: paint-cursor
//! callback declarations for transform help-lines. Stand-ins replace
//! `bContext`; geometry production lives here, GPU submission in the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_draw_cursors.hh";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";

/// Help-line kinds mirrored from `eTHelpline` in `transform.hh`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Helpline {
    #[default]
    None = 0,
    Spring = 1,
    Angle = 2,
    HArrow = 3,
    VArrow = 4,
    CArrow = 5,
    Trackball = 6,
    Error = 7,
    ErrorDash = 8,
}
impl Helpline {
    pub fn from_i32(v: i32) -> Option<Self> {
        Some(match v {
            0 => Self::None,
            1 => Self::Spring,
            2 => Self::Angle,
            3 => Self::HArrow,
            4 => Self::VArrow,
            5 => Self::CArrow,
            6 => Self::Trackball,
            7 => Self::Error,
            8 => Self::ErrorDash,
            _ => return None,
        })
    }
    pub fn is_dashed(self) -> bool {
        matches!(self, Self::Spring | Self::Angle | Self::ErrorDash)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CursorContext {
    pub has_transform: bool,
    pub helpline: Helpline,
    pub center: [f32; 2],
    pub mouse: [f32; 2],
}

/// Poll callback: cursor drawing only during a transform with a help-line.
pub fn transform_draw_cursor_poll(ctx: &CursorContext) -> bool {
    ctx.has_transform && ctx.helpline != Helpline::None
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CursorSegment {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub dashed: bool,
}

/// Draw callback as geometry: main help-line center->mouse for line modes;
/// arrow-only modes are produced by the `.cc` arrow pass.
pub fn transform_draw_cursor_draw(ctx: &CursorContext, _xy: [i32; 2], _tilt: [f32; 2]) -> Vec<CursorSegment> {
    if !transform_draw_cursor_poll(ctx) {
        return Vec::new();
    }
    match ctx.helpline {
        Helpline::Spring | Helpline::Angle | Helpline::Error | Helpline::ErrorDash => {
            vec![CursorSegment { from: ctx.center, to: ctx.mouse, dashed: ctx.helpline.is_dashed() }]
        }
        _ => Vec::new(),
    }
}

pub struct PaintCursorCallbacks {
    pub poll: fn(&CursorContext) -> bool,
    pub draw: fn(&CursorContext, [i32; 2], [f32; 2]) -> Vec<CursorSegment>,
}
pub const TRANSFORM_CURSOR_CALLBACKS: PaintCursorCallbacks = PaintCursorCallbacks {
    poll: transform_draw_cursor_poll,
    draw: transform_draw_cursor_draw,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn poll_requires_active_helpline() {
        assert!(!transform_draw_cursor_poll(&CursorContext::default()));
        let ctx = CursorContext { has_transform: true, helpline: Helpline::Spring, center: [0.0, 0.0], mouse: [3.0, 4.0] };
        assert!(transform_draw_cursor_poll(&ctx));
        let segs = transform_draw_cursor_draw(&ctx, [3, 4], [0.0, 0.0]);
        assert_eq!(segs.len(), 1);
        assert!(segs[0].dashed);
    }
    #[test]
    fn helpline_round_trip() {
        for v in 0..=8 {
            assert_eq!(Helpline::from_i32(v).unwrap() as i32, v);
        }
        assert!(Helpline::from_i32(9).is_none());
    }
}
