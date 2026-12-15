//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_sdf_grid_fillet.cc` (upstream 7d892b4e).
//! SDF Grid Fillet: round convex/concave SDF edges by iterated smoothing.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_sdf_grid_fillet.cc";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: OpenVDB fillet filter approximated by mean-curvature-style smoothing";

pub const UI_NAMES: &[&str] = &["SDF Grid Fillet"];
pub const UI_DESCRIPTION: &str = "Round off concave internal corners in a signed distance field. Only affects areas with ";
pub const IDNAMES: &[&str] = &["GeometryNodeSDFGridFillet", "GeometryNodeSDFGridFillet"];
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

/// Each iteration moves values toward the 6-neighbour mean where the
/// discrete Laplacian indicates an edge (fillet stand-in), preserving
/// flat regions. Iterations <= 0 passes through.
pub fn execute(grid: &SdfGrid, iterations: i32) -> SdfGrid {
    let mut cur = grid.clone();
    for _ in 0..iterations.max(0) {
        cur = cur.map_voxels(|g,x,y,z| {
            let n = g.neighbours6(x,y,z);
            let mean = n.iter().sum::<f32>()/6.0;
            let v = g.get(x,y,z);
            // Only smooth near the surface band.
            if v.abs() <= g.voxel_size.max(1e-6)*2.0 { v + 0.5*(mean-v) } else { v }
        });
    }
    cur
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn smooths_spike() { let g=SdfGrid{dims:[3,1,1],voxel_size:1.0,
        values:vec![1.0,-1.0,1.0],background:3.0};
        let out=execute(&g,1); assert!(out.values[1] > -1.0);
        assert_eq!(execute(&g,0).values,g.values); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 2);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
