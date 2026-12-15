//! Rust port of `intern/cycles/hydra/curves.cpp`: translating Hydra basis
//! curves into a Cycles hair geometry (topology, keys, radii, primvars).
//! Scene-delegate reads are replaced by plain input structs.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/curves.cpp";
pub const ORIGINAL_LINES: u32 = 226;
pub const STATUS: &str = "written-partial: HdSceneDelegate/HdBasisCurvesTopology and Hair attribute storage are stand-ins";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DirtyBits(pub u32);
impl DirtyBits {
    pub const CLEAN: Self = Self(0);
    pub const PRIM_ID: Self = Self(1 << 0);
    pub const TRANSFORM: Self = Self(1 << 1);
    pub const MATERIAL_ID: Self = Self(1 << 2);
    pub const VISIBILITY: Self = Self(1 << 3);
    pub const INSTANCER: Self = Self(1 << 4);
    pub const POINTS: Self = Self(1 << 5);
    pub const WIDTHS: Self = Self(1 << 6);
    pub const PRIMVAR: Self = Self(1 << 7);
    pub const TOPOLOGY: Self = Self(1 << 8);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn union(self, other: Self) -> Self { Self(self.0 | other.0) }
}
/// Mask inherited from the shared geometry base.
pub fn geometry_initial_mask() -> DirtyBits {
    DirtyBits::PRIM_ID.union(DirtyBits::TRANSFORM).union(DirtyBits::MATERIAL_ID)
        .union(DirtyBits::VISIBILITY).union(DirtyBits::INSTANCER)
}
pub fn initial_dirty_bits_mask() -> DirtyBits {
    geometry_initial_mask().union(DirtyBits::POINTS).union(DirtyBits::WIDTHS)
        .union(DirtyBits::PRIMVAR).union(DirtyBits::TOPOLOGY)
}
/// A topology change forces points, widths and primvars to be re-read.
pub fn propagate_dirty_bits(mut bits: DirtyBits) -> DirtyBits {
    if bits.contains(DirtyBits::TOPOLOGY) {
        bits = bits.union(DirtyBits::POINTS).union(DirtyBits::WIDTHS).union(DirtyBits::PRIMVAR);
    }
    bits
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Constant, Uniform, Varying, Vertex, FaceVarying, Instance, Count }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeElement { CurveKey, Curve, Object, CurveKeyNormal }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeStandard { None, Uv, VertexNormal }

/// Interpolation -> attribute element pairs scanned for primvars, in order.
pub const PRIMVAR_INTERPOLATIONS: &[(Interpolation, AttributeElement)] = &[
    (Interpolation::Vertex, AttributeElement::CurveKey),
    (Interpolation::Varying, AttributeElement::CurveKey),
    (Interpolation::Uniform, AttributeElement::Curve),
    (Interpolation::Constant, AttributeElement::Object),
];

/// Stand-in for the Cycles hair geometry being populated.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HairGeom {
    pub positions: Vec<[f32; 3]>,
    pub radius: Vec<f32>,
    pub curve_first_key: Vec<i32>,
    pub curve_shader: Vec<i32>,
    pub attributes: Vec<(String, AttributeElement, AttributeStandard)>,
    pub object_color: Option<[f32; 3]>,
    pub position_modified: bool,
    pub radius_modified: bool,
    pub cleared: bool,
}
impl HairGeom {
    pub fn num_keys(&self) -> usize { self.positions.len() }
    pub fn num_curves(&self) -> usize { self.curve_first_key.len() }
    pub fn clear(&mut self) {
        self.positions.clear(); self.radius.clear();
        self.curve_first_key.clear(); self.curve_shader.clear();
        self.attributes.clear(); self.cleared = true;
    }
    fn resize_curves(&mut self, num_curves: usize, num_keys: usize) {
        self.positions = vec![[0.0; 3]; num_keys];
        self.radius = vec![0.0; num_keys];
        self.curve_first_key = vec![0; num_curves];
        self.curve_shader = vec![0; num_curves];
    }
}

/// Topology inputs with the same defaults the original applies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurvesTopology {
    pub curve_type: String,   // default "linear"
    pub basis: String,        // default "bezier"
    pub wrap: String,         // default "nonperiodic"
    pub vertex_counts: Vec<i32>,
    pub curve_indices: Vec<i32>,
}
impl Default for CurvesTopology {
    fn default() -> Self {
        Self { curve_type: "linear".into(), basis: "bezier".into(),
               wrap: "nonperiodic".into(), vertex_counts: Vec::new(), curve_indices: Vec::new() }
    }
}
impl CurvesTopology {
    pub fn num_curves(&self) -> usize { self.vertex_counts.len() }
    /// Control points the topology needs: the plain sum of vertex counts.
    pub fn needed_control_points(&self) -> usize {
        self.vertex_counts.iter().map(|&c| c.max(0) as usize).sum()
    }
}

#[derive(Clone, Debug, Default)]
pub struct HdCyclesCurves { pub id: String, pub geom: HairGeom }
impl HdCyclesCurves {
    pub fn new(id: impl Into<String>) -> Self { Self { id: id.into(), geom: HairGeom::default() } }

    /// Run populate steps for the dirty mask; returns the rebuild flag, which
    /// is set when positions or radii changed.
    pub fn populate(&mut self, bits: DirtyBits, input: &CurvesInput) -> bool {
        if bits.contains(DirtyBits::TOPOLOGY) { self.populate_topology(&input.topology); }
        if bits.contains(DirtyBits::POINTS) { self.populate_points(input.points.as_deref()); }
        if bits.contains(DirtyBits::WIDTHS) {
            self.populate_widths(input.widths.as_deref(), input.widths_interpolation);
        }
        if bits.contains(DirtyBits::PRIMVAR) { self.populate_primvars(&input.primvars); }
        self.geom.position_modified || self.geom.radius_modified
    }

    pub fn populate_points(&mut self, points: Option<&[[f32; 3]]>) {
        // Missing or wrongly-typed points primvar: warn and keep old data.
        let Some(points) = points else { return };
        let n = points.len().min(self.geom.num_keys());
        self.geom.positions[..n].copy_from_slice(&points[..n]);
        self.geom.position_modified = true;
    }

    pub fn populate_widths(&mut self, widths: Option<&[f32]>, interp: Interpolation) {
        let Some(widths) = widths else { return };
        match interp {
            Interpolation::Constant => {
                if widths.len() != 1 { return; }
                let r = widths[0] * 0.5; // width is a diameter, Cycles wants radius
                for slot in &mut self.geom.radius { *slot = r; }
                self.geom.radius_modified = true;
            }
            Interpolation::Vertex => {
                if widths.len() != self.geom.num_keys() { return; }
                for (slot, w) in self.geom.radius.iter_mut().zip(widths) { *slot = w * 0.5; }
                self.geom.radius_modified = true;
            }
            _ => {}
        }
    }

    pub fn populate_primvars(&mut self, primvars: &[Primvar]) {
        for &(interp, elem) in PRIMVAR_INTERPOLATIONS {
            for pv in primvars.iter().filter(|p| p.interpolation == interp) {
                if pv.name == "points" || pv.name == "widths" || pv.is_empty { continue; }
                let mut std = AttributeStandard::None;
                if pv.role == "textureCoordinate" {
                    std = AttributeStandard::Uv;
                } else if pv.name == "normals" && interp == Interpolation::Vertex {
                    std = AttributeStandard::VertexNormal;
                } else if pv.name == "displayColor" && interp == Interpolation::Constant {
                    if let Some(color) = pv.constant_color { self.geom.object_color = Some(color); }
                }
                let needed = (std != AttributeStandard::None && pv.standard_needed) || pv.name_needed;
                if needed {
                    let elem = if std == AttributeStandard::VertexNormal {
                        AttributeElement::CurveKeyNormal
                    } else { elem };
                    self.geom.attributes.push((pv.name.clone(), elem, std));
                }
            }
        }
    }

    pub fn populate_topology(&mut self, topology: &CurvesTopology) {
        self.geom.clear();
        self.geom.resize_curves(topology.num_curves(), topology.needed_control_points());
        let mut key = 0i32;
        for (curve, &count) in topology.vertex_counts.iter().enumerate() {
            self.geom.curve_first_key[curve] = key;
            key += count;
        }
        // Every curve references shader slot zero (the prim material).
        for s in &mut self.geom.curve_shader { *s = 0; }
    }
}

#[derive(Clone, Debug)]
pub struct Primvar {
    pub name: String, pub role: String, pub interpolation: Interpolation,
    pub is_empty: bool, pub constant_color: Option<[f32; 3]>,
    pub standard_needed: bool, pub name_needed: bool,
}
#[derive(Clone, Debug, Default)]
pub struct CurvesInput {
    pub topology: CurvesTopology,
    pub points: Option<Vec<[f32; 3]>>,
    pub widths: Option<Vec<f32>>,
    pub widths_interpolation: Interpolation,
    pub primvars: Vec<Primvar>,
}
impl Default for Interpolation { fn default() -> Self { Interpolation::Count } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn topology_then_points_and_widths() {
        let mut c = HdCyclesCurves::new("/hair");
        let input = CurvesInput {
            topology: CurvesTopology { vertex_counts: vec![3, 2], ..Default::default() },
            points: Some(vec![[1.0, 0.0, 0.0]; 5]),
            widths: Some(vec![0.4]),
            widths_interpolation: Interpolation::Constant,
            primvars: Vec::new(),
        };
        let rebuild = c.populate(propagate_dirty_bits(DirtyBits::TOPOLOGY), &input);
        assert!(rebuild);
        assert_eq!(c.geom.curve_first_key, [0, 3]);
        assert_eq!(c.geom.radius, [0.2; 5]);
        assert!(initial_dirty_bits_mask().contains(DirtyBits::TOPOLOGY));
    }
    #[test]
    fn primvar_roles_map_to_standards() {
        let mut c = HdCyclesCurves::new("/hair");
        let pv = |name: &str, role: &str, interp: Interpolation| Primvar {
            name: name.into(), role: role.into(), interpolation: interp, is_empty: false,
            constant_color: None, standard_needed: true, name_needed: false,
        };
        c.populate_primvars(&[pv("st", "textureCoordinate", Interpolation::Varying),
                              pv("normals", "", Interpolation::Vertex),
                              pv("points", "", Interpolation::Vertex)]);
        assert_eq!(c.geom.attributes.len(), 2);
        assert_eq!(c.geom.attributes[1].1, AttributeElement::CurveKeyNormal);
    }
}
