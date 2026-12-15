//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_sdf_grid_boolean.cc` (upstream 7d892b4e).
//! SDF Grid Boolean: union/intersect/difference of SDF grids.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_sdf_grid_boolean.cc";
pub const ORIGINAL_LINES: u32 = 233;
pub const STATUS: &str = "written-partial: OpenVDB CSG replaced by pointwise min/max on aligned stand-in grids";

pub const UI_NAMES: &[&str] = &["SDF Grid Boolean"];
pub const UI_DESCRIPTION: &str = "Cut, subtract, or join multiple SDF volume grid inputs";
pub const IDNAMES: &[&str] = &["GeometryNodeSDFGridBoolean", "GeometryNodeSDFGridBoolean"];
pub const ENUM_NAME_LEGACY: &[&str] = &["SDF_GRID_BOOLEAN"];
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
    PropertyDef { name: "operation", kind: "enum", default_value: "INTERSECT", items: "INTERSECT,UNION,DIFFERENCE" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Grid 1", identifier: "Grid 1", socket_type: "Float", structure_type: "Grid", default_value: "", min: "", max: "", flags: "hide_value", description: "" },
    SocketDef { name: "Grid", identifier: "Grid 2", socket_type: "Float", structure_type: "Grid", default_value: "", min: "", max: "", flags: "hide_value,multi_input", description: "" },
    SocketDef { name: "Grid 2", identifier: "Grid 2", socket_type: "Float", structure_type: "Grid", default_value: "", min: "", max: "", flags: "hide_value,multi_input", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Grid", identifier: "Grid", socket_type: "Float", structure_type: "Grid", default_value: "", min: "", max: "", flags: "hide_value", description: "" },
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Operation { Intersect, Union, Difference }
/// SDF CSG: union = min(a,b), intersect = max(a,b),
/// difference = max(a, -b). Grids are resampled by index (aligned
/// stand-in); background of the result follows the operation. SDF
/// background must be > 0 upstream.
pub fn execute(a: &SdfGrid, b: &SdfGrid, op: Operation) -> Result<SdfGrid, &'static str> {
    if a.background <= 0.0 || b.background <= 0.0 {
        return Err("SDF background value must be greater than zero"); }
    let combine = |x: f32, y: f32| match op {
        Operation::Union => x.min(y),
        Operation::Intersect => x.max(y),
        Operation::Difference => x.max(-y) };
    let mut out = a.map_voxels(|g,x,y,z| combine(g.get(x,y,z), b.get(x,y,z)));
    out.background = combine(a.background, b.background);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
fn grid(v: f32) -> SdfGrid { SdfGrid{dims:[1,1,1],voxel_size:1.0,
        values:vec![v],background:3.0} }
    #[test] fn csg_ops() { assert_eq!(execute(&grid(-1.0),&grid(2.0),Operation::Union)
            .unwrap().values,vec![-1.0]);
        assert_eq!(execute(&grid(-1.0),&grid(2.0),Operation::Intersect).unwrap().values,vec![2.0]);
        assert_eq!(execute(&grid(-1.0),&grid(-2.0),Operation::Difference).unwrap().values,vec![2.0]); }
    #[test] fn background_guard() { let mut g=grid(0.0); g.background=0.0;
        assert!(execute(&g,&grid(1.0),Operation::Union).is_err()); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 3);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
