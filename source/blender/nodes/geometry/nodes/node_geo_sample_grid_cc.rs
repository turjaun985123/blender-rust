//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_sample_grid.cc` (upstream 7d892b4e).
//! Sample Grid: interpolate volume grid values at positions.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_sample_grid.cc";
pub const ORIGINAL_LINES: u32 = 283;
pub const STATUS: &str = "written-partial: OpenVDB samplers replaced by dense-grid nearest/trilinear/triquadratic/tricubic stand-ins";

pub const UI_NAMES: &[&str] = &["Sample Grid"];
pub const UI_DESCRIPTION: &str = "Retrieve values from the specified volume grid";
pub const IDNAMES: &[&str] = &["GeometryNodeSampleGrid", "GeometryNodeSampleGrid"];
pub const ENUM_NAME_LEGACY: &[&str] = &["SAMPLE_GRID"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { name: "data_type", kind: "enum", default_value: "FLOAT", items: "FLOAT,INT,BOOLEAN,VECTOR,COLOR" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Grid", identifier: "Grid", socket_type: "Dynamic:data_type", structure_type: "Grid", default_value: "", min: "", max: "", flags: "hide_value", description: "" },
    SocketDef { name: "Position", identifier: "Position", socket_type: "Vector", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Interpolation", identifier: "Interpolation", socket_type: "Menu", structure_type: "Single", default_value: "InterpolationMode::TriLinear", min: "", max: "", flags: "", description: "How to interpolate the values between neighboring voxels" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Value", identifier: "Value", socket_type: "Dynamic:data_type", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Nearest, TriLinear, TriQuadratic, TriCubic }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grid { pub dims: [usize;3], pub origin: [f32;3], pub voxel_size: f32,
                  pub values: Vec<f32>, pub background: f32 }
impl Grid {
    pub fn voxel(&self, x: i32, y: i32, z: i32) -> f32 {
        if x < 0 || y < 0 || z < 0 || x as usize >= self.dims[0]
            || y as usize >= self.dims[1] || z as usize >= self.dims[2] {
            return self.background;
        }
        self.values[(z as usize*self.dims[1] + y as usize)*self.dims[0] + x as usize]
    }
    /// Position in voxel-centre coordinates.
    fn coords(&self, p: [f32;3]) -> [f32;3] {
        [0,1,2].map(|k| (p[k]-self.origin[k])/self.voxel_size - 0.5) }
    pub fn sample(&self, p: [f32;3], mode: Interpolation) -> f32 {
        if self.voxel_size <= 0.0 || self.values.is_empty() { return self.background; }
        let c = self.coords(p);
        match mode {
            Interpolation::Nearest => self.voxel(c[0].round() as i32,
                c[1].round() as i32, c[2].round() as i32),
            Interpolation::TriLinear => self.sample_kernel(c, 1, |t| (1.0-t.abs()).max(0.0)),
            Interpolation::TriQuadratic => self.sample_kernel(c, 2, |t| {
                let t=t.abs(); if t<0.5 {0.75-t*t} else if t<1.5 {0.5*(1.5-t)*(1.5-t)} else {0.0} }),
            Interpolation::TriCubic => self.sample_kernel(c, 2, |t| {
                let t=t.abs(); if t<1.0 {2.0/3.0-t*t+0.5*t*t*t}
                else if t<2.0 {let u=2.0-t; u*u*u/6.0} else {0.0} }),
        }
    }
    fn sample_kernel<F: Fn(f32)->f32>(&self, c: [f32;3], radius: i32, kernel: F) -> f32 {
        let base = [c[0].floor() as i32, c[1].floor() as i32, c[2].floor() as i32];
        let mut sum = 0.0; let mut wsum = 0.0;
        for dz in -radius+1..=radius { for dy in -radius+1..=radius {
            for dx in -radius+1..=radius {
                let idx = [base[0]+dx, base[1]+dy, base[2]+dz];
                let w = (0..3).map(|k| kernel(c[k]-idx[k] as f32)).product::<f32>();
                if w != 0.0 { sum += w*self.voxel(idx[0],idx[1],idx[2]); wsum += w; }
            } } }
        if wsum > 0.0 { sum/wsum } else { self.background }
    }
}
pub fn execute(grid: &Grid, positions: &[[f32;3]], mode: Interpolation) -> Vec<f32> {
    positions.iter().map(|&p| grid.sample(p, mode)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
fn grid() -> Grid { Grid { dims:[2,1,1], origin:[0.0;3], voxel_size:1.0,
        values:vec![0.0,10.0], background:-1.0 } }
    #[test] fn nearest_and_linear() {
        assert_eq!(grid().sample([0.5,0.5,0.5],Interpolation::Nearest),0.0);
        assert_eq!(grid().sample([1.5,0.5,0.5],Interpolation::Nearest),10.0);
        assert!((grid().sample([1.0,0.5,0.5],Interpolation::TriLinear)-5.0).abs()<1e-6); }
    #[test] fn outside_background() {
        assert_eq!(grid().sample([99.0,0.5,0.5],Interpolation::Nearest),-1.0); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 3);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
