//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_dynamicpaint.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Dynamic paint: canvas surfaces (paint/wave/displace) and brush
//! settings, surface point data, baking state and per-frame updates.
/// Omission: the full solver (wave propagation is a damped grid step,
/// paint accumulation is per-point) and image-sequence output.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_dynamicpaint.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 146;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DynamicPaintSurfaceType { Paint, Wave, Displace, Weight }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DynamicPaintBrushType { Paint, Erase, Displace, Smear }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DynamicPaintFormat { Vertex, Image }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PaintPoint {
    pub color: [f32; 4],
    pub displace: f32,
    pub weight: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PaintWavePoint {
    pub height: f32,
    pub velocity: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DynamicPaintSurface {
    pub name: String,
    pub surface_type: DynamicPaintSurfaceType,
    pub format: DynamicPaintFormat,
    pub points: Vec<PaintPoint>,
    pub wave_points: Vec<PaintWavePoint>,
    pub grid_width: usize,
    pub grid_height: usize,
    pub frame_start: i32,
    pub frame_end: i32,
    pub substeps: i32,
    pub wave_speed: f32,
    pub wave_damping: f32,
    pub output_name: String,
}
impl DynamicPaintSurface {
    pub fn new(name: &str, surface_type: DynamicPaintSurfaceType,
               points_num: usize) -> Self {
        Self { name: name.into(), surface_type, format: DynamicPaintFormat::Vertex,
               points: vec![PaintPoint::default(); points_num],
               wave_points: vec![PaintWavePoint::default(); points_num],
               grid_width: 0, grid_height: 0, frame_start: 1, frame_end: 250,
               substeps: 1, wave_speed: 1.0, wave_damping: 0.0,
               output_name: String::new() }
    }
    pub fn clear(&mut self) {
        for p in &mut self.points { *p = PaintPoint::default(); }
        for p in &mut self.wave_points { *p = PaintWavePoint::default(); }
    }
    pub fn reset(&mut self) { self.clear(); }
    pub fn set_unique_name(&mut self, existing: &[String], desired: &str) {
        let mut name = desired.to_string();
        let mut i = 1;
        while existing.contains(&name) {
            name = format!("{desired}.{i:03}");
            i += 1;
        }
        self.name = name;
    }
    /// Apply a brush stamp: points within `radius` of `center_index`
    /// in index space (grid distance when a grid is set).
    pub fn apply_brush(&mut self, center: (usize, usize), radius: f32,
                       brush: &DynamicPaintBrush) {
        let (cx, cy) = (center.0 as f32, center.1 as f32);
        for y in 0..self.grid_height.max(1) {
            for x in 0..self.grid_width.max(1) {
                let i = y * self.grid_width.max(1) + x;
                if i >= self.points.len() { continue; }
                let dist = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
                if dist > radius { continue; }
                let falloff = (1.0 - dist / radius.max(f32::EPSILON)).clamp(0.0, 1.0);
                let strength = brush.strength * falloff;
                match brush.brush_type {
                    DynamicPaintBrushType::Paint => {
                        for c in 0..4 {
                            self.points[i].color[c] +=
                                (brush.color[c] - self.points[i].color[c]) * strength;
                        }
                        self.wave_points[i].velocity += brush.wave_factor * strength;
                    }
                    DynamicPaintBrushType::Erase => {
                        for c in 0..4 { self.points[i].color[c] *= 1.0 - strength; }
                    }
                    DynamicPaintBrushType::Displace => {
                        self.points[i].displace += brush.displace_factor * strength;
                    }
                    DynamicPaintBrushType::Smear => {
                        self.points[i].weight =
                            (self.points[i].weight + strength).clamp(0.0, 1.0);
                    }
                }
            }
        }
    }
    /// One wave-equation step on the grid (`dynamicPaint_calculateFrame`
    /// wave surface core).
    pub fn wave_step(&mut self, dt: f32) {
        if self.grid_width == 0 || self.grid_height == 0 { return; }
        let (w, h) = (self.grid_width, self.grid_height);
        let heights: Vec<f32> = self.wave_points.iter().map(|p| p.height).collect();
        let at = |x: i32, y: i32| -> f32 {
            let x = x.clamp(0, w as i32 - 1) as usize;
            let y = y.clamp(0, h as i32 - 1) as usize;
            heights[y * w + x]
        };
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let i = y as usize * w + x as usize;
                let laplacian = at(x-1, y) + at(x+1, y) + at(x, y-1) + at(x, y+1)
                    - 4.0 * heights[i];
                let point = &mut self.wave_points[i];
                point.velocity += laplacian * self.wave_speed * dt;
                point.velocity *= 1.0 - self.wave_damping.clamp(0.0, 1.0);
                point.height += point.velocity * dt;
            }
        }
    }
    pub fn output_layer_exists(&self, layers: &[String]) -> bool {
        !self.output_name.is_empty() && layers.contains(&self.output_name)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DynamicPaintBrush {
    pub brush_type: DynamicPaintBrushType,
    pub color: [f32; 4],
    pub strength: f32,
    pub wave_factor: f32,
    pub displace_factor: f32,
    pub radius: f32,
}
impl Default for DynamicPaintBrush {
    fn default() -> Self {
        Self { brush_type: DynamicPaintBrushType::Paint,
               color: [1.0, 1.0, 1.0, 1.0], strength: 1.0,
               wave_factor: 1.0, displace_factor: 1.0, radius: 1.0 }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DynamicPaintCanvasSettings {
    pub surfaces: Vec<DynamicPaintSurface>,
    pub active_surface: usize,
}
impl DynamicPaintCanvasSettings {
    pub fn create_new_surface(&mut self, name: &str,
                              surface_type: DynamicPaintSurfaceType,
                              points_num: usize) -> usize {
        let names: Vec<String> = self.surfaces.iter().map(|s| s.name.clone()).collect();
        let mut surface = DynamicPaintSurface::new(name, surface_type, points_num);
        surface.set_unique_name(&names, name);
        self.surfaces.push(surface);
        self.active_surface = self.surfaces.len() - 1;
        self.active_surface
    }
    pub fn get_active_surface(&self) -> Option<&DynamicPaintSurface> {
        self.surfaces.get(self.active_surface)
    }
    pub fn free_surface(&mut self, index: usize) -> bool {
        if index >= self.surfaces.len() { return false; }
        self.surfaces.remove(index);
        self.active_surface = self.active_surface.min(self.surfaces.len().saturating_sub(1));
        true
    }
    pub fn clear_surface(&mut self, index: usize) {
        if let Some(s) = self.surfaces.get_mut(index) { s.clear(); }
    }
    pub fn calculate_frame(&mut self, frame: i32, dt: f32) {
        for surface in &mut self.surfaces {
            if frame < surface.frame_start || frame > surface.frame_end { continue; }
            if surface.surface_type == DynamicPaintSurfaceType::Wave {
                for _ in 0..surface.substeps.max(1) {
                    surface.wave_step(dt / surface.substeps.max(1) as f32);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paint_and_wave() {
        let mut canvas = DynamicPaintCanvasSettings::default();
        let i = canvas.create_new_surface("Canvas", DynamicPaintSurfaceType::Wave, 25);
        canvas.surfaces[i].grid_width = 5;
        canvas.surfaces[i].grid_height = 5;
        let brush = DynamicPaintBrush::default();
        canvas.surfaces[i].apply_brush((2, 2), 1.5, &brush);
        assert!(canvas.surfaces[i].points[12].color[0] > 0.9);
        canvas.calculate_frame(10, 0.1);
        assert!(canvas.surfaces[i].wave_points.iter().any(|p| p.height != 0.0));
        canvas.clear_surface(i);
        assert_eq!(canvas.surfaces[i].points[12].color, [0.0; 4]);
    }
}
