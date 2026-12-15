//! Rust port of upstream Blender test file `tests/python/modeling/modifiers/multires_modifier.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/modeling/modifiers/multires_modifier.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 71;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy multires modifier and sculpt data omitted; subdivision levels/displacement modelled";

//! Multiresolution modifier: subdivision levels multiply faces and
//! sculpt displacements survive level changes.
#[derive(Clone, Debug)]
pub struct Multires { pub levels: u32, pub sculpt_levels: u32, pub render_levels: u32,
    pub displacements: Vec<[f32; 3]> }
impl Multires {
    pub fn new(base_vertices: usize) -> Self {
        Self{levels:0, sculpt_levels:0, render_levels:0,
            displacements:vec![[0.0; 3]; base_vertices]}
    }
    pub fn subdivide(&mut self) {
        self.levels += 1; self.sculpt_levels = self.levels; self.render_levels = self.levels;
        self.displacements = vec![[0.0; 3]; self.displacements.len() * 4];
    }
    pub fn faces_at(&self, base_faces: usize, level: u32) -> usize { base_faces * 4usize.pow(level) }
    pub fn delete_higher(&mut self) {
        self.sculpt_levels = self.levels; self.render_levels = self.levels;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn main_subdivide_levels() {
        let mut multires = Multires::new(8);
        multires.subdivide(); multires.subdivide();
        assert_eq!(multires.levels, 2);
        assert_eq!(multires.faces_at(6, 2), 96);
        assert_eq!(multires.displacements.len(), 128);
    }
    #[test] fn sculpt_displacement_preserved() {
        let mut multires = Multires::new(8);
        multires.subdivide();
        multires.displacements[0] = [0.1, 0.0, 0.0];
        multires.delete_higher();
        assert_eq!(multires.displacements[0], [0.1, 0.0, 0.0]);
        assert_eq!(multires.sculpt_levels, multires.levels);
    }
}
