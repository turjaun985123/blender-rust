//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/paint_cursor.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/paint_cursor.cc";
pub const ORIGINAL_LINES: u32 = 205;
pub const STATUS: &str = "written-partial: GPU immediate-mode drawing and view projection are stand-ins returning draw commands";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 { pub x: f32, pub y: f32 }
impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
    pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}
    pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
    pub fn length(self)->f32{(self.x*self.x+self.y*self.y).sqrt()}
    pub fn distance(self,o:Self)->f32{self.sub(o).length()}
    pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y}
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
    pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
    pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
    pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
}
pub const GRAIN_SIZE: usize = 4096;

pub const ERASER_COLOR: [f32; 4] = [1.0, 0.39, 0.39, 0.78];
pub const DASH_WIDTH: f32 = 12.0;
pub const UDASH_FACTOR: f32 = 0.5;
pub const SMOOTH_STROKE_COLOR: [f32; 3] = [1.0, 0.4, 0.4];
pub const RING_ALPHA: f32 = 0.8;
pub const DARK_RING_FACTOR: f32 = 0.40;
pub const CIRCLE_SEGMENTS: u32 = 32;
pub const LINE_WIDTH: f32 = 1.0;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintMode { PaintGpencil, SculptGpencil, VertexGpencil, WeightGpencil, Other }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CircleDraw { pub center: Vec2, pub radius: f32, pub color: [f32; 4],
                        pub segments: u32, pub dashed: bool }
/// Projected brush radius: unprojected radius / pixel size when size-locked.
pub fn project_brush_radius(lock_size: bool, unprojected_radius: f32, pixel_size: f32,
                            brush_radius_px: f32) -> f32 {
    if lock_size && pixel_size > 0.0 { unprojected_radius / pixel_size } else { brush_radius_px }
}
pub fn grease_pencil_eraser_draw(center: Vec2, pixel_radius: f32) -> CircleDraw {
    CircleDraw { center, radius: pixel_radius, color: ERASER_COLOR,
                 segments: CIRCLE_SEGMENTS, dashed: true }
}
#[derive(Clone, Copy, Debug)]
pub struct CursorContext {
    pub mode: PaintMode, pub brush_radius_px: f32, pub smooth_stroke: bool,
    pub use_vertex_color: bool, pub vertex_color: [f32; 3],
    pub material_stroke_color: Option<[f32; 3]>, pub is_draw_brush: bool,
    pub fixed_size_radius: Option<f32>,
}
/// Inner ring (brush/material colour) + outer dark ring at radius+1.
pub fn grease_pencil_cursor_draw(ctx: &CursorContext, center: Vec2) -> Vec<CircleDraw> {
    let mut radius = ctx.brush_radius_px;
    let mut color = [1.0f32; 3];
    match ctx.mode {
        PaintMode::PaintGpencil => {
            if let Some(fixed) = ctx.fixed_size_radius {
                radius = fixed;
            }
            if ctx.is_draw_brush && !ctx.smooth_stroke {
                if ctx.use_vertex_color { color = ctx.vertex_color; }
                else if let Some(c) = ctx.material_stroke_color { color = c; }
            }
            if ctx.smooth_stroke { color = SMOOTH_STROKE_COLOR; }
        }
        PaintMode::VertexGpencil => { color = ctx.vertex_color; }
        _ => {}
    }
    let dark = [color[0] * DARK_RING_FACTOR, color[1] * DARK_RING_FACTOR,
                color[2] * DARK_RING_FACTOR];
    vec![
        CircleDraw { center, radius, color: [color[0], color[1], color[2], RING_ALPHA],
                     segments: CIRCLE_SEGMENTS, dashed: false },
        CircleDraw { center, radius: radius + 1.0,
                     color: [dark[0], dark[1], dark[2], RING_ALPHA],
                     segments: CIRCLE_SEGMENTS, dashed: false },
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rings() {
        let ctx = CursorContext { mode: PaintMode::PaintGpencil, brush_radius_px: 10.0,
            smooth_stroke: true, use_vertex_color: false, vertex_color: [0.0;3],
            material_stroke_color: None, is_draw_brush: true, fixed_size_radius: None };
        let rings = grease_pencil_cursor_draw(&ctx, Vec2::default());
        assert_eq!(rings.len(), 2); assert_eq!(rings[1].radius, 11.0);
        assert_eq!(rings[0].color[1], 0.4);
        assert_eq!(project_brush_radius(true, 2.0, 0.5, 9.0), 4.0);
    }
}
