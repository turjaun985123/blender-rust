//! Rust equivalent of Blender `transform_draw_cursors.cc`: help-line and
//! arrow cursor drawing during modal transform, expressed as segment/arrow
//! geometry with foreground/background passes (GPU submission is caller's).

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_draw_cursors.cc";
pub const ORIGINAL_LINES: u32 = 267;
pub const STATUS: &str = "written-partial: GPU immediate-mode submission and theme color lookup are stand-ins";

pub const DASH_WIDTH: f32 = 1.0;
pub fn arrow_width(pixelsize: f32) -> f32 { 2.0 * pixelsize }
pub fn dash_length(pixelsize: f32) -> f32 { 8.0 * DASH_WIDTH * pixelsize }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrowDirection {
    Up,
    Down,
    Left,
    Right,
}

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

#[derive(Clone, Copy, Debug)]
pub struct DrawStyle {
    pub pixelsize: f32,
    pub ui_scale: f32,
    pub fg: [f32; 4],
    pub bg: [f32; 4],
}
impl Default for DrawStyle {
    fn default() -> Self {
        Self { pixelsize: 1.0, ui_scale: 1.0, fg: [1.0, 1.0, 1.0, 1.0], bg: [0.0, 0.0, 0.0, 0.5] }
    }
}
impl DrawStyle {
    /// Foreground alpha is forced opaque, background half-transparent.
    pub fn normalized(mut self) -> Self {
        self.fg[3] = 1.0;
        self.bg[3] = 0.5;
        self
    }
}

/// Arrowhead polygon (4 vertices) pointing `dir` from `origin`, sized like
/// upstream: length `6*ui_scale + 4*pixelsize`, half-size `3*ui_scale +
/// 2*pixelsize`, offset by half the arrow width so the point lines up.
pub fn draw_arrow(dir: ArrowDirection, origin: [f32; 2], style: &DrawStyle) -> [[f32; 2]; 4] {
    let length = 6.0 * style.ui_scale + 4.0 * style.pixelsize;
    let mut size = 3.0 * style.ui_scale + 2.0 * style.pixelsize;
    let offset = arrow_width(style.pixelsize) * 0.5;
    let (axis, sign) = match dir {
        ArrowDirection::Up => (1usize, 1.0f32),
        ArrowDirection::Down => (1, -1.0),
        ArrowDirection::Right => (0, 1.0),
        ArrowDirection::Left => (0, -1.0),
    };
    if sign < 0.0 {
        size = -size;
    }
    let mut pts = [[0.0f32; 2]; 4];
    // Tip, then two barbs, then shaft end — a simple arrowhead quad strip.
    let along = [offset + length, offset + length - size.abs(), offset + length - size.abs(), offset];
    let across = [0.0, -size, size, 0.0];
    for i in 0..4 {
        let mut p = origin;
        p[axis] += sign * along[i];
        p[1 - axis] += across[i] * sign;
        pts[i] = p;
    }
    pts
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub color: [f32; 4],
    pub dashed: bool,
    pub width: f32,
}
#[derive(Clone, Debug, Default)]
pub struct CursorDrawList {
    pub segments: Vec<Segment>,
    pub arrows: Vec<([ [f32; 2]; 4 ], [f32; 4])>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CursorContext {
    pub has_transform: bool,
    pub helpline: Helpline,
    pub center: [f32; 2],
    pub mouse: [f32; 2],
    /// Custom-points direction for `CArrow` (angle in radians).
    pub custom_angle: f32,
}

pub fn transform_draw_cursor_poll(ctx: &CursorContext) -> bool {
    ctx.has_transform && ctx.helpline != Helpline::None
}

fn push_arrow_pair(list: &mut CursorDrawList, dirs: &[ArrowDirection], origin: [f32; 2], style: &DrawStyle) {
    // Background pass first (wider, offset by one pixel), then foreground.
    let bg_origin = [origin[0] - style.pixelsize, origin[1] + style.pixelsize];
    for d in dirs {
        list.arrows.push((draw_arrow(*d, bg_origin, style), style.bg));
    }
    for d in dirs {
        list.arrows.push((draw_arrow(*d, origin, style), style.fg));
    }
}

/// Full draw: dashed center->mouse line for spring/angle/error-dash, solid
/// for error, plus the arrow set per help-line kind.
pub fn transform_draw_cursor_draw(ctx: &CursorContext, style_in: &DrawStyle) -> CursorDrawList {
    let style = style_in.normalized();
    let mut list = CursorDrawList::default();
    if !transform_draw_cursor_poll(ctx) {
        return list;
    }
    let dashed = matches!(ctx.helpline, Helpline::Spring | Helpline::Angle | Helpline::ErrorDash);
    if dashed || ctx.helpline == Helpline::Error {
        let off = [-style.pixelsize, style.pixelsize];
        list.segments.push(Segment {
            from: [ctx.center[0] + off[0], ctx.center[1] + off[1]],
            to: [ctx.mouse[0] + off[0], ctx.mouse[1] + off[1]],
            color: style.bg,
            dashed,
            width: arrow_width(style.pixelsize) + 2.0,
        });
        list.segments.push(Segment {
            from: ctx.center,
            to: ctx.mouse,
            color: style.fg,
            dashed,
            width: arrow_width(style.pixelsize),
        });
    }
    use ArrowDirection::*;
    match ctx.helpline {
        Helpline::Spring | Helpline::VArrow => push_arrow_pair(&mut list, &[Up, Down], ctx.mouse, &style),
        Helpline::HArrow => push_arrow_pair(&mut list, &[Right, Left], ctx.mouse, &style),
        Helpline::CArrow => {
            // Direction from custom points: pick dominant axis arrows.
            let (c, s) = (ctx.custom_angle.cos(), ctx.custom_angle.sin());
            if c.abs() >= s.abs() {
                push_arrow_pair(&mut list, &[Right, Left], ctx.mouse, &style);
            } else {
                push_arrow_pair(&mut list, &[Up, Down], ctx.mouse, &style);
            }
        }
        Helpline::Angle => push_arrow_pair(&mut list, &[Down, Up], ctx.mouse, &style),
        Helpline::Trackball => push_arrow_pair(&mut list, &[Right, Left, Up, Down], ctx.mouse, &style),
        _ => {}
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arrow_points_up() {
        let style = DrawStyle::default();
        let pts = draw_arrow(ArrowDirection::Up, [0.0, 0.0], &style);
        assert!(pts[0][1] > pts[3][1]);
        assert_eq!(pts[0][0], 0.0);
    }
    #[test]
    fn spring_draws_dashed_line_and_arrows() {
        let ctx = CursorContext {
            has_transform: true,
            helpline: Helpline::Spring,
            center: [0.0, 0.0],
            mouse: [10.0, 0.0],
            custom_angle: 0.0,
        };
        let list = transform_draw_cursor_draw(&ctx, &DrawStyle::default());
        assert_eq!(list.segments.len(), 2);
        assert!(list.segments.iter().all(|s| s.dashed));
        assert_eq!(list.arrows.len(), 4); // bg + fg, up + down
        assert_eq!(list.segments[1].color[3], 1.0);
        assert_eq!(list.segments[0].color[3], 0.5);
    }
    #[test]
    fn none_draws_nothing() {
        let ctx = CursorContext { has_transform: true, ..Default::default() };
        assert!(transform_draw_cursor_draw(&ctx, &DrawStyle::default()).segments.is_empty());
    }
}
