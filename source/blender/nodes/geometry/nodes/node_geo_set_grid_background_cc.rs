//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_grid_background.cc` (upstream 7d892b4e).
//! Set Grid Background: typed grid background value, optionally rewriting inactive voxels.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_grid_background.cc";
pub const ORIGINAL_LINES: u32 = 169;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Grid Background"];
pub const UI_DESCRIPTION: &str = "Set the background value used for inactive voxels and tiles";
pub const IDNAMES: &[&str] = &["GeometryNodeSetGridBackground"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 160;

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
    PropertyDef { name: "data_type", kind: "enum", default_value: "FLOAT", items: "FLOAT,INT,BOOLEAN,VECTOR,RGBA" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Grid", identifier: "Grid", socket_type: "Dynamic", structure_type: "Grid", default_value: "", min: "", max: "", flags: "hide_value", description: "" },
    SocketDef { name: "Background", identifier: "Background", socket_type: "Dynamic", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Update Inactive", identifier: "Update Inactive", socket_type: "Bool", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Override all values stored for inactive voxels as well" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Grid", identifier: "Grid", socket_type: "Dynamic", structure_type: "Grid", default_value: "", min: "", max: "", flags: "align_with_previous", description: "" },
];

/// Socket type stored in custom1 (init SOCK_FLOAT); grid and background
/// sockets share it, background is Single structure, grid is Grid.
pub const GRID_SOCKET_TYPES: &[&str] = &["Float", "Int", "Bool", "Vector", "Color"];
#[derive(Clone, Debug, PartialEq)]
pub struct GridStandIn<T> {
    pub background: T,
    pub active: Vec<Option<T>>, // None = inactive voxel/tile
}
/// Background always updates; inactive voxels are only rewritten when
/// Update Inactive is true. Empty grid yields default outputs upstream.
pub fn execute<T: Copy>(mut grid: GridStandIn<T>, background: T, update_inactive: bool)
    -> GridStandIn<T> {
    grid.background = background;
    if update_inactive {
        for v in grid.active.iter_mut() { if v.is_none() { *v = Some(background); } }
    }
    grid
}
/// Link-search: dragging a grid (or single) value adopts its socket type.
pub fn type_for_link(is_grid_structure: bool, socket_type: &str) -> Option<&str> {
    if GRID_SOCKET_TYPES.contains(&socket_type) { let _ = is_grid_structure; Some(socket_type) } else { None }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn inactive() {
        let g = GridStandIn { background: 0.0f32, active: vec![Some(1.0), None] };
        assert_eq!(execute(g.clone(), 9.0, false).active, vec![Some(1.0), None]);
        assert_eq!(execute(g, 9.0, true).active, vec![Some(1.0), Some(9.0)]);
    }
}
