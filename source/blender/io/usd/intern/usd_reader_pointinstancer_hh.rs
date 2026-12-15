//! Rust counterpart of upstream `usd_reader_pointinstancer.hh`: wraps
//! `UsdGeomPointInstancer`, producing a point-cloud object plus a
//! geometry-nodes instancing setup.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_pointinstancer.hh";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written";

/// Custom-data property types used for named-attribute nodes.
pub const CD_PROP_BOOL: i8 = 50;
pub const CD_PROP_INT32: i8 = 11;
pub const CD_PROP_FLOAT3: i8 = 48;
pub const CD_PROP_QUATERNION: i8 = 52;

/// Stand-in `UsdGeomPointInstancer` prim at one time sample.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PointInstancerPrim {
    pub path: String,
    pub name: String,
    pub valid: bool,
    pub positions: Vec<[f32; 3]>,
    pub scales: Vec<[f32; 3]>,
    /// Orientations as (w, x, y, z), widened from half precision.
    pub orientations: Vec<[f32; 4]>,
    pub ids: Vec<i64>,
    pub proto_indices: Vec<i32>,
    /// Computed visibility mask.
    pub mask: Vec<bool>,
    pub prototype_paths: Vec<String>,
    pub positions_time_varying: bool,
    pub scales_time_varying: bool,
    pub orientations_time_varying: bool,
    pub proto_indices_time_varying: bool,
}

/// Stand-in point cloud with instancing attributes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InstancerPointCloud {
    pub positions: Vec<[f32; 3]>,
    pub scale: Vec<[f32; 3]>,
    pub orientation: Vec<[f32; 4]>,
    pub id: Option<Vec<i32>>,
    pub proto_index: Vec<i32>,
    pub mask: Vec<bool>,
}

impl InstancerPointCloud {
    pub fn totpoint(&self) -> usize {
        self.positions.len()
    }
}

/// One node in the generated "Instances" geometry node group.
#[derive(Debug, Clone, PartialEq)]
pub struct GeoNode {
    pub node_type: String,
    pub name: String,
    pub location: [f32; 2],
    /// Named-attribute storage: attribute name + property type.
    pub attribute_name: Option<String>,
    pub attribute_type: i8,
    /// Boolean socket defaults by socket name.
    pub bool_defaults: Vec<(String, bool)>,
    pub collection: Option<String>,
    pub is_output: bool,
}

impl GeoNode {
    pub fn new(node_type: &str, name: &str, location: [f32; 2]) -> Self {
        Self {
            node_type: node_type.into(),
            name: name.into(),
            location,
            attribute_name: None,
            attribute_type: 0,
            bool_defaults: Vec::new(),
            collection: None,
            is_output: false,
        }
    }
}

/// Generated node group: interface sockets, nodes, links by node index.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InstancesNodeGroup {
    pub name: String,
    pub interface_sockets: Vec<(String, bool)>, // (name, is_output)
    pub nodes: Vec<GeoNode>,
    pub links: Vec<(usize, String, usize, String)>,
}

impl InstancesNodeGroup {
    pub fn find_node(&self, name: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.name == name)
    }
}

/// Reader declared by the header; behavior in the `_cc` counterpart.
#[derive(Debug, Clone, PartialEq)]
pub struct UsdPointInstancerReader {
    pub prim: PointInstancerPrim,
    pub object_name: Option<String>,
    pub point_cloud: Option<InstancerPointCloud>,
    pub node_group: Option<InstancesNodeGroup>,
    pub has_cache_modifier: bool,
    pub has_nodes_modifier: bool,
}

impl UsdPointInstancerReader {
    pub fn new(prim: PointInstancerPrim) -> Self {
        Self {
            prim,
            object_name: None,
            point_cloud: None,
            node_group: None,
            has_cache_modifier: false,
            has_nodes_modifier: false,
        }
    }
    pub fn valid(&self) -> bool {
        self.prim.valid
    }
    pub fn proto_paths(&self) -> Vec<String> {
        self.prim.prototype_paths.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proto_paths_passthrough() {
        let mut prim = PointInstancerPrim { valid: true, ..Default::default() };
        prim.prototype_paths = vec!["/Prototypes/Cube".into()];
        let reader = UsdPointInstancerReader::new(prim);
        assert!(reader.valid());
        assert_eq!(reader.proto_paths(), vec!["/Prototypes/Cube".to_string()]);
    }
}
