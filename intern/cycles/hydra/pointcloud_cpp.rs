//! Rust port of `intern/cycles/hydra/pointcloud.cpp`: translating Hydra
//! points into a Cycles point cloud (positions, radii, primvars).
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/pointcloud.cpp";
pub const ORIGINAL_LINES: u32 = 171;
pub const STATUS: &str = "written-partial: HdSceneDelegate primvar reads and PointCloud attribute storage are stand-ins";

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
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
    pub fn union(self, o: Self) -> Self { Self(self.0 | o.0) }
}
pub fn initial_dirty_bits_mask() -> DirtyBits {
    DirtyBits::PRIM_ID.union(DirtyBits::TRANSFORM).union(DirtyBits::MATERIAL_ID)
        .union(DirtyBits::VISIBILITY).union(DirtyBits::INSTANCER)
        .union(DirtyBits::POINTS).union(DirtyBits::WIDTHS).union(DirtyBits::PRIMVAR)
}
/// Points and widths resize together, so either dirties both.
pub fn propagate_dirty_bits(mut bits: DirtyBits) -> DirtyBits {
    if bits.contains(DirtyBits::POINTS) || bits.contains(DirtyBits::WIDTHS) {
        bits = bits.union(DirtyBits::POINTS).union(DirtyBits::WIDTHS);
    }
    bits
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Constant, Uniform, Varying, Vertex, FaceVarying, Instance, Count }
impl Default for Interpolation { fn default() -> Self { Interpolation::Count } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeElement { Vertex, Object }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeStandard { None, Uv, VertexColor, VertexNormal }
pub const PRIMVAR_INTERPOLATIONS: &[(Interpolation, AttributeElement)] = &[
    (Interpolation::Vertex, AttributeElement::Vertex),
    (Interpolation::Constant, AttributeElement::Object),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointCloudGeom {
    pub positions: Vec<[f32; 3]>,
    pub radius: Vec<f32>,
    pub shader: Vec<i32>,
    pub attributes: Vec<(String, AttributeElement, AttributeStandard)>,
    pub object_color: Option<[f32; 3]>,
}
impl PointCloudGeom {
    pub fn num_points(&self) -> usize { self.positions.len() }
    fn resize(&mut self, n: usize) {
        self.positions = vec![[0.0; 3]; n];
        self.radius = vec![0.0; n];
    }
}

#[derive(Clone, Debug)]
pub struct Primvar {
    pub name: String, pub role: String, pub interpolation: Interpolation,
    pub is_empty: bool, pub constant_color: Option<[f32; 3]>,
    pub standard_needed: bool, pub name_needed: bool,
}
#[derive(Clone, Debug, Default)]
pub struct PointsInput {
    pub points: Option<Vec<[f32; 3]>>,
    pub widths: Option<Vec<f32>>,
    pub widths_interpolation: Interpolation,
    pub primvars: Vec<Primvar>,
}

#[derive(Clone, Debug, Default)]
pub struct HdCyclesPoints { pub id: String, pub geom: PointCloudGeom }
impl HdCyclesPoints {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), geom: PointCloudGeom::default() }
    }
    /// Returns rebuild: true when the point count changed.
    pub fn populate(&mut self, bits: DirtyBits, input: &PointsInput) -> bool {
        let mut rebuild = false;
        if bits.contains(DirtyBits::POINTS) || bits.contains(DirtyBits::WIDTHS) {
            let old_count = self.geom.num_points();
            self.populate_points(input.points.as_deref());
            self.populate_widths(input.widths.as_deref(), input.widths_interpolation);
            rebuild = self.geom.num_points() != old_count;
            // Every point references shader slot zero.
            self.geom.shader = vec![0; self.geom.num_points()];
        }
        if bits.contains(DirtyBits::PRIMVAR) { self.populate_primvars(&input.primvars); }
        rebuild
    }
    pub fn populate_points(&mut self, points: Option<&[[f32; 3]]>) {
        let Some(points) = points else { return }; // invalid data: warn, keep
        self.geom.resize(points.len());
        self.geom.positions.copy_from_slice(points);
    }
    pub fn populate_widths(&mut self, widths: Option<&[f32]>, interp: Interpolation) {
        let Some(widths) = widths else { return };
        match interp {
            Interpolation::Constant => {
                if widths.len() != 1 { return; }
                let r = widths[0] * 0.5;
                for slot in &mut self.geom.radius { *slot = r; }
            }
            Interpolation::Vertex => {
                if widths.len() != self.geom.num_points() { return; }
                for (slot, w) in self.geom.radius.iter_mut().zip(widths) {
                    *slot = w * 0.5;
                }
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
                } else if interp == Interpolation::Vertex {
                    if pv.name == "displayColor" || pv.role == "color" {
                        std = AttributeStandard::VertexColor;
                    } else if pv.name == "normals" {
                        std = AttributeStandard::VertexNormal;
                    }
                } else if pv.name == "displayColor" && interp == Interpolation::Constant {
                    if let Some(c) = pv.constant_color { self.geom.object_color = Some(c); }
                }
                let needed = (std != AttributeStandard::None && pv.standard_needed)
                    || pv.name_needed;
                if needed {
                    self.geom.attributes.push((pv.name.clone(), elem, std));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn populate_resizes_and_halves_widths() {
        let mut p = HdCyclesPoints::new("/pts");
        let input = PointsInput {
            points: Some(vec![[0.0; 3], [1.0; 3]]),
            widths: Some(vec![0.2, 0.6]),
            widths_interpolation: Interpolation::Vertex,
            primvars: Vec::new(),
        };
        let rebuild = p.populate(propagate_dirty_bits(DirtyBits::WIDTHS), &input);
        assert!(rebuild);
        assert_eq!(p.geom.radius, [0.1, 0.3]);
        assert_eq!(p.geom.shader, [0, 0]);
        let again = p.populate(DirtyBits::POINTS, &input);
        assert!(!again); // same count: no rebuild
    }
}
