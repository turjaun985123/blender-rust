//! Adding curves: surface-deform modifier setup and random-sphere primitive.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/intern/curves_add.cc";
pub const ORIGINAL_LINES: u32 = 157;
pub const STATUS: &str = "written-partial: node-tree/modifier creation recorded as actions; RNG is a deterministic stand-in";

pub type Vec3 = [f32; 3];
pub const DEFORM_NODE_TYPE: &str = "GeometryNodeDeformCurvesOnSurface";
pub const SURFACE_DEFORM_NAME: &str = "Surface Deform";

#[derive(Clone, Debug, Default)]
pub struct NodeTree {
    pub name: String,
    /// Node type identifiers present directly in this tree.
    pub node_types: Vec<String>,
    /// Nested group trees referenced by group nodes.
    pub group_trees: Vec<NodeTree>,
    pub is_modifier_asset: bool,
}
impl NodeTree {
    /// Recursive search through group nodes (upstream `nodes_by_type`
    /// plus descent into `group_nodes`).
    pub fn has_surface_deformation_node(&self) -> bool {
        self.node_types.iter().any(|t| t == DEFORM_NODE_TYPE)
            || self.group_trees.iter().any(|t| t.has_surface_deformation_node())
    }
}
#[derive(Clone, Debug, Default)]
pub struct Modifier {
    pub is_nodes: bool,
    pub node_group: Option<NodeTree>,
    pub node_group_missing: bool,
}
#[derive(Clone, Debug, Default)]
pub struct CurvesObject { pub modifiers: Vec<Modifier> }
impl CurvesObject {
    pub fn has_surface_deformation_node(&self) -> bool {
        self.modifiers.iter().filter(|m| m.is_nodes && !m.node_group_missing)
            .filter_map(|m| m.node_group.as_ref())
            .any(|t| t.has_surface_deformation_node())
    }
}

/// Side effects the host must perform to create the modifier + node tree,
/// in upstream order.
#[derive(Clone, Debug, PartialEq)]
pub enum AddAction {
    AddNodesModifier { name: &'static str },
    CreateNodeTree { name: &'static str, tree_type: &'static str },
    MarkModifierAsset,
    AddInterfaceSocket { name: &'static str, socket_type: &'static str, is_output: bool },
    AddNode { node_type: &'static str, location_x: f32 },
    AddLink { from: &'static str, from_socket: &'static str,
              to: &'static str, to_socket: &'static str },
    EnsureMainInvariants,
}
pub const SURFACE_DEFORM_ACTIONS: &[AddAction] = &[
    AddAction::AddNodesModifier { name: SURFACE_DEFORM_NAME },
    AddAction::CreateNodeTree { name: SURFACE_DEFORM_NAME, tree_type: "GeometryNodeTree" },
    AddAction::MarkModifierAsset,
    AddAction::AddInterfaceSocket { name: "Geometry", socket_type: "NodeSocketGeometry", is_output: true },
    AddAction::AddInterfaceSocket { name: "Geometry", socket_type: "NodeSocketGeometry", is_output: false },
    AddAction::AddNode { node_type: "NodeGroupInput", location_x: -200.0 },
    AddAction::AddNode { node_type: "NodeGroupOutput", location_x: 200.0 },
    AddAction::AddNode { node_type: DEFORM_NODE_TYPE, location_x: 0.0 },
    AddAction::EnsureMainInvariants,
    AddAction::AddLink { from: "NodeGroupInput", from_socket: "Geometry",
                         to: DEFORM_NODE_TYPE, to_socket: "Curves" },
    AddAction::AddLink { from: DEFORM_NODE_TYPE, from_socket: "Curves",
                         to: "NodeGroupOutput", to_socket: "Geometry" },
    AddAction::EnsureMainInvariants,
];

/// `ensure_surface_deformation_node_exists`: no actions when a deform node
/// already exists anywhere in the modifier stack; otherwise the creation
/// script above, and the stand-in object gains the modifier.
pub fn ensure_surface_deformation_node_exists(object: &mut CurvesObject) -> Vec<AddAction> {
    if object.has_surface_deformation_node() { return Vec::new(); }
    object.modifiers.push(Modifier {
        is_nodes: true, node_group_missing: false,
        node_group: Some(NodeTree {
            name: SURFACE_DEFORM_NAME.into(), is_modifier_asset: true,
            node_types: vec!["NodeGroupInput".into(), DEFORM_NODE_TYPE.into(),
                             "NodeGroupOutput".into()],
            group_trees: Vec::new(),
        }),
    });
    SURFACE_DEFORM_ACTIONS.to_vec()
}

/// Deterministic stand-in for `RandomNumberGenerator` (xorshift32).
#[derive(Clone, Debug)]
pub struct Rng(u32);
impl Rng {
    pub fn new(seed: u32) -> Self { Self(if seed == 0 { 0x9e37_79b9 } else { seed }) }
    pub fn get_float(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 17; x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}

#[derive(Clone, Debug, Default)]
pub struct CurvesGeometry {
    pub offsets: Vec<usize>, pub positions: Vec<Vec3>, pub radius: Vec<f32>,
}

/// `primitive_random_sphere`: `curves_size` strands starting on the unit
/// sphere, random-walking outward; radius tapers 0.02 -> 0 along each.
pub fn primitive_random_sphere(curves_size: usize, points_per_curve: usize,
                               rng: &mut Rng) -> CurvesGeometry {
    let mut curves = CurvesGeometry {
        offsets: (0..=curves_size).map(|i| points_per_curve * i).collect(),
        positions: vec![[0.0; 3]; points_per_curve * curves_size],
        radius: vec![0.0; points_per_curve * curves_size],
    };
    if points_per_curve == 0 { return curves; }
    for i in 0..curves_size {
        let theta = 2.0 * std::f32::consts::PI * rng.get_float();
        let phi = (2.0 * rng.get_float() - 1.0).clamp(-1.0, 1.0).acos();
        let mut no = [theta.sin() * phi.sin(), theta.cos() * phi.sin(), phi.cos()];
        let len = (no[0] * no[0] + no[1] * no[1] + no[2] * no[2]).sqrt();
        if len > 0.0 { for v in &mut no { *v /= len; } }
        let mut co = no;
        for key in 0..points_per_curve {
            let t = if points_per_curve > 1 {
                key as f32 / (points_per_curve - 1) as f32
            } else { 0.0 };
            let idx = i * points_per_curve + key;
            curves.positions[idx] = co;
            curves.radius[idx] = 0.02 * (1.0 - t);
            let offset = [rng.get_float() * 2.0 - 1.0,
                          rng.get_float() * 2.0 - 1.0,
                          rng.get_float() * 2.0 - 1.0];
            for a in 0..3 { co[a] += (offset[a] + no[a]) / points_per_curve as f32; }
        }
    }
    curves
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ensure_is_idempotent() {
        let mut ob = CurvesObject::default();
        assert_eq!(ensure_surface_deformation_node_exists(&mut ob).len(),
                   SURFACE_DEFORM_ACTIONS.len());
        assert!(ensure_surface_deformation_node_exists(&mut ob).is_empty());
        // Nested group tree also counts.
        let mut ob2 = CurvesObject { modifiers: vec![Modifier { is_nodes: true,
            node_group_missing: false,
            node_group: Some(NodeTree { group_trees: vec![NodeTree {
                node_types: vec![DEFORM_NODE_TYPE.into()], ..Default::default() }],
                ..Default::default() }) }] };
        assert!(ensure_surface_deformation_node_exists(&mut ob2).is_empty());
    }
    #[test]
    fn sphere_shape() {
        let c = primitive_random_sphere(4, 5, &mut Rng::new(7));
        assert_eq!(c.offsets, vec![0, 5, 10, 15, 20]);
        assert_eq!(c.radius[0], 0.02);
        assert_eq!(c.radius[4], 0.0);
        let p = c.positions[0];
        assert!((p.iter().map(|v| v * v).sum::<f32>().sqrt() - 1.0).abs() < 1e-5);
    }
}
