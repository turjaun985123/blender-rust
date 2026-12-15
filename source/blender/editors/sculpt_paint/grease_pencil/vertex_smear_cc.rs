//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/vertex_smear.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/vertex_smear.cc";
pub const ORIGINAL_LINES: u32 = 210;
pub const STATUS: &str = "written-partial: drawing retrieval/projection are stand-ins; colour-grid smear logic implemented";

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
    pub fn length(self)->f32{(self.x*self.x+self.y*self.y+self.z*self.z).sqrt()}
}
pub const GRAIN_SIZE: usize = 4096;
/// Screen delta -> layer-space delta stand-in (identity in XY).
pub fn project_delta(delta: Vec2) -> Vec3 { Vec3::new(delta.x, delta.y, 0.0) }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color4 { pub r: f32, pub g: f32, pub b: f32, pub a: f32 }
impl Color4 {
    pub fn new(r:f32,g:f32,b:f32,a:f32)->Self{Self{r,g,b,a}}
    pub fn interpolate(self, o: Self, f: f32) -> Self {
        Self::new(self.r+(o.r-self.r)*f, self.g+(o.g-self.g)*f,
                  self.b+(o.b-self.b)*f, self.a+(o.a-self.a)*f)
    }
    pub fn premultiply(self) -> Self {
        Self::new(self.r*self.a, self.g*self.a, self.b*self.a, self.a)
    }
    pub fn unpremultiply(self) -> Self {
        if self.a > 0.0 { Self::new(self.r/self.a, self.g/self.a, self.b/self.a, self.a) }
        else { self }
    }
}
pub const FILL_GRAIN_SIZE: usize = 1024;

pub const CELL_SIZE_PX: f32 = 10.0;
#[derive(Clone, Debug, Default)]
pub struct ColorGrid {
    pub center: Vec2, pub size: i32, pub cell_size_px: f32,
    pub colors: Vec<Color4>, // rgb sum/average, a = has-data flag after init
}
impl ColorGrid {
    pub fn pos_to_coords(&self, pos: Vec2) -> (i32, i32) {
        let half = self.size as f32 / 2.0;
        (((pos.x - self.center.x) / self.cell_size_px + half).floor() as i32,
         ((pos.y - self.center.y) / self.cell_size_px + half).floor() as i32)
    }
    pub fn coords_to_pos(&self, coords: (i32, i32)) -> Vec2 {
        let half = self.size as f32 / 2.0;
        Vec2::new(self.center.x + (coords.0 as f32 - half + 0.5) * self.cell_size_px,
                  self.center.y + (coords.1 as f32 - half + 0.5) * self.cell_size_px)
    }
    pub fn pos_to_index(&self, pos: Vec2) -> i32 {
        let (x, y) = self.pos_to_coords(pos);
        if x < 0 || y < 0 || x >= self.size || y >= self.size { -1 }
        else { y * self.size + x }
    }
}
#[derive(Clone, Debug, Default)]
pub struct VertexSmearOperation { pub prev: Vec2, pub color_grid: ColorGrid }
impl VertexSmearOperation {
    pub fn new() -> Self { Self::default() }
    /// Build grid over brush diameter; average colours per cell.
    pub fn init_color_grid(&mut self, center: Vec2, radius: f32,
                           colors: &[Color4], view: &[Vec2], mask: &[usize]) {
        let size = ((radius * 2.0) / CELL_SIZE_PX).ceil() as i32;
        self.color_grid = ColorGrid { center, size: size.max(1),
            cell_size_px: CELL_SIZE_PX,
            colors: vec![Color4::default(); (size.max(1) * size.max(1)) as usize] };
        let mut counts = vec![0usize; self.color_grid.colors.len()];
        for &i in mask {
            if i >= colors.len() || i >= view.len() { continue; }
            let cell = self.color_grid.pos_to_index(view[i]);
            if cell < 0 { continue; }
            let c = &mut self.color_grid.colors[cell as usize];
            c.r += colors[i].r; c.g += colors[i].g; c.b += colors[i].b; c.a = 1.0;
            counts[cell as usize] += 1;
        }
        for (c, &n) in self.color_grid.colors.iter_mut().zip(&counts) {
            if n > 0 { let inv = 1.0 / n as f32; c.r *= inv; c.g *= inv; c.b *= inv; }
        }
    }
    pub fn on_stroke_begin(&mut self, mouse: Vec2, radius: f32,
                           colors: &[Color4], view: &[Vec2], mask: &[usize]) {
        self.prev = mouse;
        self.init_color_grid(mouse, radius, colors, view, mask);
    }
    pub fn on_stroke_done(&mut self) {}
    /// Sample grid at point offset by mouse delta; blend by influence *
    /// distance falloff clamp(1 - dist/radius*2).
    pub fn on_stroke_extended(&mut self, mouse: Vec2, radius: f32,
        colors: &mut [Color4], view: &[Vec2], influences: &[f32], mask: &[usize]) -> bool {
        let delta = mouse.sub(self.prev);
        for &i in mask {
            if i >= colors.len() || i >= view.len() || i >= influences.len() { continue; }
            let sample_pos = view[i].sub(delta);
            let cell = self.color_grid.pos_to_index(sample_pos);
            if cell < 0 { continue; }
            let grid_color = self.color_grid.colors[cell as usize];
            if grid_color.a == 0.0 { continue; }
            let falloff = (1.0 - self.color_grid.center.distance(view[i]) / radius * 2.0)
                .clamp(0.0, 1.0);
            let influence = influences[i] * falloff;
            if influence > 0.0 {
                colors[i] = colors[i].interpolate(
                    Color4::new(grid_color.r, grid_color.g, grid_color.b, 1.0), influence);
            }
        }
        self.prev = mouse; true
    }
}
pub fn new_vertex_smear_operation() -> VertexSmearOperation { VertexSmearOperation::new() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn grid_roundtrip() {
        let mut op = new_vertex_smear_operation();
        let colors = vec![Color4::new(1.0,0.0,0.0,1.0)];
        op.on_stroke_begin(Vec2::default(), 25.0, &colors, &[Vec2::default()], &[0]);
        assert_eq!(op.color_grid.size, 5);
        let idx = op.color_grid.pos_to_index(Vec2::default());
        assert!(idx >= 0);
        assert_eq!(op.color_grid.colors[idx as usize].r, 1.0);
    } }
