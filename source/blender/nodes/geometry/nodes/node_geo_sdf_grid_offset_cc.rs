//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_sdf_grid_offset.cc` (upstream 7d892b4e).
//! SDF Grid Offset: shift the SDF surface by a distance.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_sdf_grid_offset.cc";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written-partial: OpenVDB offset/reinitialization replaced by value shift";

pub const UI_NAMES: &[&str] = &["SDF Grid Offset"];
pub const UI_DESCRIPTION: &str = "Offset a signed distance field surface by a world-space distance. Dilates (positive) or ";
pub const IDNAMES: &[&str] = &["GeometryNodeSDFGridOffset", "GeometryNodeSDFGridOffset"];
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
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Grid", identifier: "Grid", socket_type: "Float", structure_type: "Grid", default_value: "", min: "", max: "", flags: "hide_value", description: "" },
    SocketDef { name: "Distance", identifier: "Distance", socket_type: "Float", structure_type: "Single", default_value: "0.1f", min: "", max: "", flags: "", description: "Object-space distance to offset the SDF surface" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Grid", identifier: "Grid", socket_type: "Float", structure_type: "Grid", default_value: "", min: "", max: "", flags: "align_with_previous", description: "" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SdfGrid { pub dims: [usize;3], pub voxel_size: f32,
                     pub values: Vec<f32>, pub background: f32 }
impl SdfGrid {
    pub fn get(&self, x: i32, y: i32, z: i32) -> f32 {
        if x<0||y<0||z<0||x as usize>=self.dims[0]||y as usize>=self.dims[1]
            ||z as usize>=self.dims[2] { return self.background; }
        self.values[(z as usize*self.dims[1]+y as usize)*self.dims[0]+x as usize]
    }
    fn map_voxels<F: Fn(&SdfGrid,i32,i32,i32)->f32>(&self, f: F) -> SdfGrid {
        let mut values=vec![0.0; self.values.len()];
        for z in 0..self.dims[2] as i32 { for y in 0..self.dims[1] as i32 {
            for x in 0..self.dims[0] as i32 {
                values[(z as usize*self.dims[1]+y as usize)*self.dims[0]+x as usize]
                    = f(self,x,y,z);
            } } }
        SdfGrid { dims: self.dims, voxel_size: self.voxel_size,
                  values, background: self.background }
    }
    /// 6-neighbourhood values (+x,-x,+y,-y,+z,-z).
    pub fn neighbours6(&self, x:i32,y:i32,z:i32) -> [f32;6] {
        [self.get(x+1,y,z),self.get(x-1,y,z),self.get(x,y+1,z),
         self.get(x,y-1,z),self.get(x,y,z+1),self.get(x,y,z-1)] }
}

/// Offsetting the surface outward by `distance` subtracts it from every
/// SDF value (negative distance shrinks). Background shifts too, clamped
/// to stay positive for a valid SDF.
pub fn execute(grid: &SdfGrid, distance: f32) -> SdfGrid {
    let mut out = grid.map_voxels(|g,x,y,z| g.get(x,y,z) - distance);
    out.background = (grid.background - distance).max(1e-6);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn offset_shifts() { let g=SdfGrid{dims:[2,1,1],voxel_size:0.1,
        values:vec![0.5,-0.5],background:3.0};
        let out=execute(&g,0.5); assert_eq!(out.values,vec![0.0,-1.0]);
        assert_eq!(out.background,2.5); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 2);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
