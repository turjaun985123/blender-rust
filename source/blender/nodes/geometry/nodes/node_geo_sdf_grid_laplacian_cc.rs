//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_sdf_grid_laplacian.cc` (upstream 7d892b4e).
//! SDF Grid Laplacian: replace values with discrete Laplacian.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_sdf_grid_laplacian.cc";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written-partial: OpenVDB filter replaced by dense-grid Laplacian";

pub const UI_NAMES: &[&str] = &["SDF Grid Laplacian"];
pub const UI_DESCRIPTION: &str = "Apply Laplacian flow smoothing to a signed distance field. Computationally efficient ";
pub const IDNAMES: &[&str] = &["GeometryNodeSDFGridLaplacian", "GeometryNodeSDFGridLaplacian"];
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
    SocketDef { name: "Iterations", identifier: "Iterations", socket_type: "Int", structure_type: "Single", default_value: "1", min: "0", max: "", flags: "", description: "Number of iterations to apply the filter" },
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

/// Laplacian = sum of 6 neighbours - 6*centre (per iteration; upstream
/// applies the filter `iterations` times).
pub fn laplacian_at(g: &SdfGrid, x:i32,y:i32,z:i32) -> f32 {
    g.neighbours6(x,y,z).iter().sum::<f32>() - 6.0*g.get(x,y,z) }
pub fn execute(grid: &SdfGrid, iterations: i32) -> SdfGrid {
    let mut cur = grid.clone();
    for _ in 0..iterations.max(0) {
        cur = cur.map_voxels(|g,x,y,z| laplacian_at(g,x,y,z));
    }
    cur
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn laplacian_of_spike() { let g=SdfGrid{dims:[3,3,3],voxel_size:1.0,
        values:{let mut v=vec![0.0;27]; v[13]=1.0; v},background:0.0};
        assert_eq!(laplacian_at(&g,1,1,1),-6.0);
        assert_eq!(execute(&g,1).values[13],-6.0); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 2);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
