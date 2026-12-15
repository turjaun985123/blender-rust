//! Rust counterpart of upstream `usd_reader_pointinstancer.cc`: point
//! instancer import into a point cloud plus an "Instances" geometry
//! node group (Instance on Points over a Collection Info).

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_pointinstancer.cc";
pub const ORIGINAL_LINES: u32 = 342;
pub const STATUS: &str = "written";

pub const OB_POINTCLOUD: i32 = 28;
pub const CD_PROP_BOOL: i8 = 50;
pub const CD_PROP_INT32: i8 = 11;
pub const CD_PROP_FLOAT3: i8 = 48;
pub const CD_PROP_QUATERNION: i8 = 52;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PointInstancerPrim {
    pub path: String,
    pub name: String,
    pub valid: bool,
    pub positions: Vec<[f32; 3]>,
    pub scales: Vec<[f32; 3]>,
    pub orientations: Vec<[f32; 4]>,
    pub ids: Vec<i64>,
    pub proto_indices: Vec<i32>,
    pub mask: Vec<bool>,
    pub prototype_paths: Vec<String>,
    pub positions_time_varying: bool,
    pub scales_time_varying: bool,
    pub orientations_time_varying: bool,
    pub proto_indices_time_varying: bool,
}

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

#[derive(Debug, Clone, PartialEq)]
pub struct GeoNode {
    pub node_type: String,
    pub name: String,
    pub location: [f32; 2],
    pub attribute_name: Option<String>,
    pub attribute_type: i8,
    pub bool_defaults: Vec<(String, bool)>,
    pub collection: Option<String>,
    pub is_output: bool,
}

impl GeoNode {
    fn new(node_type: &str, name: &str, location: [f32; 2]) -> Self {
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

#[derive(Debug, Clone, Default, PartialEq)]
pub struct InstancesNodeGroup {
    pub name: String,
    pub interface_sockets: Vec<(String, bool)>,
    pub nodes: Vec<GeoNode>,
    pub links: Vec<(usize, String, usize, String)>,
}

impl InstancesNodeGroup {
    pub fn find_node(&self, name: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.name == name)
    }
    fn add_node(&mut self, node: GeoNode) -> usize {
        self.nodes.push(node);
        self.nodes.len() - 1
    }
    fn link(&mut self, from: usize, out: &str, to: usize, input: &str) {
        self.links.push((from, out.into(), to, input.into()));
    }
}

fn add_input_named_attrib_node(
    group: &mut InstancesNodeGroup,
    name: &str,
    prop_type: i8,
    location: [f32; 2],
) -> usize {
    let mut node = GeoNode::new("GeometryNodeInputNamedAttribute", "Named Attribute", location);
    node.attribute_name = Some(name.into());
    node.attribute_type = prop_type;
    group.add_node(node)
}

/// Build the node group upstream constructs in `read_object_data`.
pub fn build_instances_node_group() -> InstancesNodeGroup {
    let mut group = InstancesNodeGroup {
        name: "Instances".into(),
        interface_sockets: vec![
            ("Geometry".into(), true),
            ("Geometry".into(), false),
        ],
        ..Default::default()
    };
    let group_input = group.add_node(GeoNode::new("NodeGroupInput", "Group Input", [-400.0, 0.0]));
    let mut output_node = GeoNode::new("NodeGroupOutput", "Group Output", [500.0, 0.0]);
    output_node.is_output = true;
    let group_output = group.add_node(output_node);

    let mut instance_node =
        GeoNode::new("GeometryNodeInstanceOnPoints", "Instance on Points", [300.0, 0.0]);
    instance_node.bool_defaults.push(("Pick Instance".into(), true));
    let instance_on_points = group.add_node(instance_node);

    let mask_node = add_input_named_attrib_node(&mut group, "mask", CD_PROP_BOOL, [100.0, -100.0]);

    let mut collection_node =
        GeoNode::new("GeometryNodeCollectionInfo", "Collection Info", [100.0, -300.0]);
    collection_node.bool_defaults.push(("Separate Children".into(), true));
    let collection_info = group.add_node(collection_node);

    let indices_node =
        add_input_named_attrib_node(&mut group, "proto_index", CD_PROP_INT32, [100.0, -500.0]);
    let rotation_node =
        add_input_named_attrib_node(&mut group, "orientation", CD_PROP_QUATERNION, [100.0, -700.0]);
    let scale_node =
        add_input_named_attrib_node(&mut group, "scale", CD_PROP_FLOAT3, [100.0, -900.0]);

    group.link(group_input, "Geometry", instance_on_points, "Points");
    group.link(mask_node, "Attribute", instance_on_points, "Selection");
    group.link(indices_node, "Attribute", instance_on_points, "Instance Index");
    group.link(scale_node, "Attribute", instance_on_points, "Scale");
    group.link(rotation_node, "Attribute", instance_on_points, "Rotation");
    group.link(collection_info, "Instances", instance_on_points, "Instance");
    group.link(instance_on_points, "Instances", group_output, "Geometry");
    group
}

#[derive(Debug, Clone, PartialEq)]
pub struct UsdPointInstancerReader {
    pub prim: PointInstancerPrim,
    pub object_type: Option<i32>,
    pub point_cloud: Option<InstancerPointCloud>,
    pub node_group: Option<InstancesNodeGroup>,
    pub has_cache_modifier: bool,
    pub has_nodes_modifier: bool,
    pub active_modifier_is_nodes: bool,
}

impl UsdPointInstancerReader {
    pub fn new(prim: PointInstancerPrim) -> Self {
        Self {
            prim,
            object_type: None,
            point_cloud: None,
            node_group: None,
            has_cache_modifier: false,
            has_nodes_modifier: false,
            active_modifier_is_nodes: false,
        }
    }

    pub fn valid(&self) -> bool {
        self.prim.valid
    }

    pub fn create_object(&mut self) {
        self.object_type = Some(OB_POINTCLOUD);
        self.point_cloud = Some(InstancerPointCloud::default());
    }

    pub fn is_animated(&self) -> bool {
        self.prim.positions_time_varying
            || self.prim.scales_time_varying
            || self.prim.orientations_time_varying
            || self.prim.proto_indices_time_varying
    }

    pub fn proto_paths(&self) -> Vec<String> {
        self.prim.prototype_paths.clone()
    }

    pub fn read_geometry(&mut self, _time: f64) {
        let prim = self.prim.clone();
        let count = prim.positions.len();
        let needs_new = self
            .point_cloud
            .as_ref()
            .map(|cloud| cloud.totpoint() != count)
            .unwrap_or(true);
        if needs_new {
            self.point_cloud = Some(InstancerPointCloud::default());
        }
        let cloud = self.point_cloud.as_mut().expect("created above");
        cloud.positions = prim.positions.clone();

        // Short attribute arrays are padded with defaults upstream.
        cloud.scale = vec![[1.0; 3]; count];
        for i in 0..count.min(prim.scales.len()) {
            cloud.scale[i] = prim.scales[i];
        }
        cloud.orientation = vec![[1.0, 0.0, 0.0, 0.0]; count];
        for i in 0..count.min(prim.orientations.len()) {
            cloud.orientation[i] = prim.orientations[i];
        }
        if !prim.ids.is_empty() {
            let mut ids = vec![0i32; count];
            for i in 0..count.min(prim.ids.len()) {
                // Blender ID attributes are 32-bit; narrow the value.
                ids[i] = prim.ids[i] as i32;
            }
            cloud.id = Some(ids);
        } else {
            cloud.id = None;
        }
        cloud.proto_index = vec![0; count];
        for i in 0..count.min(prim.proto_indices.len()) {
            cloud.proto_index[i] = prim.proto_indices[i];
        }
        cloud.mask = vec![true; count];
        for i in 0..count.min(prim.mask.len()) {
            cloud.mask[i] = prim.mask[i];
        }
    }

    pub fn read_object_data(&mut self, time: f64) {
        self.read_geometry(time);
        if self.is_animated() {
            self.has_cache_modifier = true;
        }
        self.node_group = Some(build_instances_node_group());
        self.has_nodes_modifier = true;
        self.active_modifier_is_nodes = true;
    }

    /// Point the Collection Info node at the prototype collection.
    /// Returns false when the node setup is missing (assert upstream).
    pub fn set_collection(&mut self, collection: &str) -> bool {
        let Some(group) = self.node_group.as_mut() else { return false };
        let Some(index) = group.find_node("Collection Info") else { return false };
        if group.nodes[index].collection.as_deref() != Some(collection) {
            group.nodes[index].collection = Some(collection.to_string());
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prim() -> PointInstancerPrim {
        PointInstancerPrim {
            path: "/Instancer".into(),
            name: "Instancer".into(),
            valid: true,
            positions: vec![[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
            scales: vec![[2.0; 3]],
            orientations: vec![],
            ids: vec![10, 4_294_967_306],
            proto_indices: vec![0, 1],
            mask: vec![true, false],
            prototype_paths: vec!["/Prototypes/Cube".into(), "/Prototypes/Sphere".into()],
            ..Default::default()
        }
    }

    #[test]
    fn geometry_defaults_pad_short_arrays() {
        let mut reader = UsdPointInstancerReader::new(prim());
        reader.create_object();
        reader.read_object_data(0.0);
        let cloud = reader.point_cloud.as_ref().unwrap();
        assert_eq!(cloud.scale[0], [2.0; 3]);
        assert_eq!(cloud.scale[1], [1.0; 3]);
        assert_eq!(cloud.orientation[2], [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(cloud.proto_index, vec![0, 1, 0]);
        assert_eq!(cloud.mask, vec![true, false, true]);
        // ID narrowed to i32.
        assert_eq!(cloud.id.as_ref().unwrap()[1], 10);
        assert_eq!(reader.proto_paths().len(), 2);
    }

    #[test]
    fn node_group_wiring_and_collection() {
        let mut reader = UsdPointInstancerReader::new(prim());
        reader.create_object();
        assert!(!reader.set_collection("Protos"));
        reader.read_object_data(0.0);
        assert!(reader.has_nodes_modifier && reader.active_modifier_is_nodes);
        let group = reader.node_group.as_ref().unwrap();
        assert_eq!(group.name, "Instances");
        assert_eq!(group.nodes.len(), 8);
        assert_eq!(group.links.len(), 7);
        let instance = &group.nodes[group.find_node("Instance on Points").unwrap()];
        assert_eq!(instance.bool_defaults, vec![("Pick Instance".to_string(), true)]);
        assert!(reader.set_collection("Protos"));
        let group = reader.node_group.as_ref().unwrap();
        let collection = &group.nodes[group.find_node("Collection Info").unwrap()];
        assert_eq!(collection.collection.as_deref(), Some("Protos"));
    }
}
