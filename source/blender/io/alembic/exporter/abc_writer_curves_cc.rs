//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_curves.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_curves.cc";
pub const ORIGINAL_LINES: u32 = 373;
pub const STATUS: &str = "written-partial: Alembic OCurves sample write and legacy curve conversion behind AbcCurvesProvider trait; bezier/nurbs packing, width and excluded-attribute logic preserved";

pub const ABC_CURVE_RESOLUTION_U_PROPNAME: &str = "blender:resolution";
pub const EXCLUDED_ATTRS: [&str; 15] = [
    "position", "radius", "resolution", "id", "cyclic", "curve_type",
    "normal_mode", "handle_left", "handle_right", "handle_type_left",
    "handle_type_right", "knots_mode", "nurbs_order", "nurbs_weight",
    "velocity",
];
pub fn is_excluded_attr(name: &str) -> bool {
    EXCLUDED_ATTRS.contains(&name)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlenderCurveType {
    Poly,
    CatmullRom,
    Bezier,
    Nurbs,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbcBasisType {
    NoBasis,
    BezierBasis,
    BsplineBasis,
    CatmullromBasis,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbcCurveType {
    Linear,
    Cubic,
    VariableOrder,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurvePeriodicity {
    Periodic,
    NonPeriodic,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryScope {
    Constant,
    Vertex,
}
#[derive(Clone, Debug, Default)]
pub struct CurvesGeometry {
    pub positions: Vec<[f32; 3]>,
    /// (start, size) per curve.
    pub points_by_curve: Vec<(usize, usize)>,
    pub curve_types: Vec<BlenderCurveType>,
    pub cyclic: Vec<bool>,
    pub resolution: Vec<i32>,
    pub radius: Vec<f32>,
    pub radius_is_single: bool,
    pub handle_left: Option<Vec<[f32; 3]>>,
    pub handle_right: Option<Vec<[f32; 3]>>,
    pub nurbs_weights: Option<Vec<f32>>,
    pub nurbs_orders: Vec<i8>,
    pub velocity: Option<Vec<[f32; 3]>>,
    pub attribute_names: Vec<String>,
}
impl CurvesGeometry {
    pub fn is_empty(&self) -> bool { self.points_by_curve.is_empty() }
    pub fn curves_num(&self) -> usize { self.points_by_curve.len() }
    pub fn points_num(&self) -> usize { self.positions.len() }
}
#[derive(Clone, Debug, Default)]
pub struct CurvesSample {
    pub verts: Vec<[f32; 3]>,
    pub vert_counts: Vec<i32>,
    pub curve_type: Option<AbcCurveType>,
    pub periodicity: Option<CurvePeriodicity>,
    pub widths: Vec<f32>,
    pub width_scope: Option<GeometryScope>,
    pub basis: Option<AbcBasisType>,
    pub weights: Vec<f32>,
    pub orders: Vec<u8>,
    pub knots: Vec<f32>,
    pub velocities: Option<Vec<[f32; 3]>>,
}
#[derive(Clone, Debug, Default)]
pub struct ExportMesh {
    pub positions: Vec<[f32; 3]>,
    pub needs_free: bool,
}
pub trait AbcCurvesProvider {
    fn create_curves(&mut self, parent_path: &str, name: &str, timesample_index: u32) -> String;
    fn user_property_exists(&self, abc_path: &str, name: &str) -> bool;
    fn set_resolution_property(&mut self, abc_path: &str, resolution: i32);
    fn write_curves_sample(&mut self, abc_path: &str, sample: &CurvesSample);
    fn num_samples(&self, abc_path: &str) -> usize;
    fn write_arb_geo_param(&mut self, abc_path: &str, attribute_name: &str, num_geom_samples_minus_one: usize);
    fn write_empty_attribute_samples(&mut self, abc_path: &str, num_geom_samples: usize);
    fn warn(&mut self, message: &str);
    fn legacy_curve_to_curves(&mut self, object_id: u64) -> CurvesGeometry;
    fn evaluated_mesh(&mut self, object_id: u64) -> Option<ExportMesh>;
    fn mesh_new_from_curve(&mut self, object_id: u64) -> Option<ExportMesh>;
    fn curve_to_wire_mesh(&mut self, object_id: u64) -> Option<ExportMesh>;
}
#[derive(Clone, Debug, Default)]
pub struct AbcWriterConstructorArgs {
    pub abc_parent_path: String,
    pub abc_name: String,
    pub abc_path: String,
    pub time_sampling_index_shapes: u32,
}
#[derive(Clone, Debug, Default)]
pub struct HierarchyContext {
    pub object_id: u64,
    pub object_type: String,
    pub object_name: String,
    pub curves: CurvesGeometry,
}
pub fn to_yup(v: [f32; 3]) -> [f32; 3] {
    [v[0], v[2], -v[1]]
}
#[derive(Clone, Debug)]
pub struct AbcCurveWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_curve_path: String,
    pub timesample_index: u32,
    pub has_attribute_maps: bool,
}
impl AbcCurveWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        let timesample_index = args.time_sampling_index_shapes;
        Self { args, abc_curve_path: String::new(), timesample_index, has_attribute_maps: false }
    }
    pub fn create_alembic_objects<P: AbcCurvesProvider>(&mut self, provider: &mut P) {
        self.abc_curve_path = provider.create_curves(&self.args.abc_parent_path, &self.args.abc_name, self.timesample_index);
    }
    pub fn alembic_object_path(&self) -> &str { &self.abc_curve_path }
    pub fn abc_prop_for_custom_props(&self) -> String { format!("{}.userProperties", self.abc_curve_path) }
    pub fn do_write<P: AbcCurvesProvider>(&mut self, provider: &mut P, context: &HierarchyContext) {
        let curves = match context.object_type.as_str() {
            "CURVES_LEGACY" => provider.legacy_curve_to_curves(context.object_id),
            "CURVES" => context.curves.clone(),
            _ => return,
        };
        // Alembic supports one curve type / periodicity per object.
        let mut distinct_types: Vec<BlenderCurveType> = Vec::new();
        for ty in &curves.curve_types {
            if !distinct_types.contains(ty) {
                distinct_types.push(*ty);
            }
        }
        if distinct_types.len() > 1 {
            provider.warn("Cannot export mixed curve types in the same Curves object");
            return;
        }
        let any_cyclic = curves.cyclic.iter().any(|c| *c);
        let any_non_cyclic = curves.cyclic.iter().any(|c| !*c);
        if any_cyclic && any_non_cyclic {
            provider.warn("Cannot export mixed cyclic and non-cyclic curves in the same Curves object");
            return;
        }
        if !curves.is_empty()
            && !provider.user_property_exists(&self.abc_curve_path.clone(), ABC_CURVE_RESOLUTION_U_PROPNAME)
        {
            let resolution = curves.resolution.first().copied().unwrap_or(0);
            provider.set_resolution_property(&self.abc_curve_path.clone(), resolution);
        }
        let is_cyclic = !curves.is_empty() && curves.cyclic.first().copied().unwrap_or(false);
        let blender_type = if curves.is_empty() {
            BlenderCurveType::Poly
        } else {
            curves.curve_types.first().copied().unwrap_or(BlenderCurveType::Poly)
        };
        let (basis, curve_type) = match blender_type {
            BlenderCurveType::Poly => (AbcBasisType::NoBasis, AbcCurveType::Linear),
            BlenderCurveType::CatmullRom => (AbcBasisType::CatmullromBasis, AbcCurveType::Linear),
            BlenderCurveType::Bezier => (AbcBasisType::BezierBasis, AbcCurveType::Cubic),
            BlenderCurveType::Nurbs => (AbcBasisType::BsplineBasis, AbcCurveType::VariableOrder),
        };
        let periodicity = if is_cyclic { CurvePeriodicity::Periodic } else { CurvePeriodicity::NonPeriodic };
        let mut widths: Vec<f32> = Vec::new();
        let mut width_scope = GeometryScope::Vertex;
        if curves.radius_is_single && !curves.radius.is_empty() {
            width_scope = GeometryScope::Constant;
            widths.push(curves.radius[0] * 2.0);
        }
        let mut verts: Vec<[f32; 3]> = Vec::new();
        let mut vert_counts: Vec<i32> = vec![0; curves.curves_num()];
        let mut weights: Vec<f32> = Vec::new();
        let mut orders: Vec<u8> = Vec::new();
        let radius_at = |curves: &CurvesGeometry, i: usize| -> f32 {
            if curves.radius_is_single {
                curves.radius.first().copied().unwrap_or(0.0)
            } else {
                curves.radius.get(i).copied().unwrap_or(0.0)
            }
        };
        if blender_type == BlenderCurveType::Bezier
            && curves.handle_left.is_some()
            && curves.handle_right.is_some()
        {
            let handles_l = curves.handle_left.as_ref().unwrap();
            let handles_r = curves.handle_right.as_ref().unwrap();
            for (i_curve, &(start, size)) in curves.points_by_curve.iter().enumerate() {
                let current = verts.len();
                let last = start + size - 1;
                for i_point in start..last {
                    verts.push(to_yup(curves.positions[i_point]));
                    if width_scope != GeometryScope::Constant {
                        widths.push(radius_at(&curves, i_point) * 2.0);
                    }
                    verts.push(to_yup(handles_r[i_point]));
                    verts.push(to_yup(handles_l[i_point + 1]));
                }
                verts.push(to_yup(curves.positions[last]));
                if width_scope != GeometryScope::Constant {
                    widths.push(radius_at(&curves, last) * 2.0);
                }
                if is_cyclic {
                    verts.push(to_yup(handles_r[last]));
                    verts.push(to_yup(handles_l[start]));
                }
                vert_counts[i_curve] = (verts.len() - current) as i32;
            }
        } else {
            verts = curves.positions.iter().map(|p| to_yup(*p)).collect();
            if width_scope != GeometryScope::Constant {
                widths = (0..curves.points_num()).map(|i| radius_at(&curves, i) * 2.0).collect();
            }
            if blender_type == BlenderCurveType::Nurbs {
                if let Some(w) = &curves.nurbs_weights {
                    weights = w.clone();
                }
                orders = curves.nurbs_orders.iter().map(|o| *o as u8).collect();
            }
            for (i, &(_, size)) in curves.points_by_curve.iter().enumerate() {
                vert_counts[i] = size as i32;
            }
        }
        let velocities = curves
            .velocity
            .as_ref()
            .filter(|v| !v.is_empty())
            .map(|v| v.iter().map(|p| to_yup(*p)).collect());
        let sample = CurvesSample {
            verts,
            vert_counts,
            curve_type: Some(curve_type),
            periodicity: Some(periodicity),
            widths,
            width_scope: Some(width_scope),
            basis: Some(basis),
            weights,
            orders,
            knots: Vec::new(),
            velocities,
        };
        provider.write_curves_sample(&self.abc_curve_path.clone(), &sample);
        let num_samples = provider.num_samples(&self.abc_curve_path.clone());
        self.write_arb_geo_params(provider, &curves, num_samples);
    }
    pub fn write_arb_geo_params<P: AbcCurvesProvider>(
        &mut self,
        provider: &mut P,
        curves: &CurvesGeometry,
        num_geom_samples: usize,
    ) {
        for name in &curves.attribute_names {
            if name.starts_with('.') || is_excluded_attr(name) {
                continue;
            }
            self.has_attribute_maps = true;
            provider.write_arb_geo_param(
                &self.abc_curve_path.clone(),
                name,
                num_geom_samples.saturating_sub(1),
            );
        }
        if self.has_attribute_maps {
            provider.write_empty_attribute_samples(&self.abc_curve_path.clone(), num_geom_samples);
        }
    }
}
#[derive(Clone, Debug)]
pub struct AbcCurveMeshWriter {
    pub args: AbcWriterConstructorArgs,
}
impl AbcCurveMeshWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self { Self { args } }
    pub fn get_export_mesh<P: AbcCurvesProvider>(
        &mut self,
        provider: &mut P,
        object_type: &str,
        object_id: u64,
    ) -> Option<ExportMesh> {
        match object_type {
            "CURVES_LEGACY" => {
                if let Some(mut mesh) = provider.evaluated_mesh(object_id) {
                    mesh.needs_free = false;
                    return Some(mesh);
                }
                provider.mesh_new_from_curve(object_id).map(|mut mesh| {
                    mesh.needs_free = true;
                    mesh
                })
            }
            "CURVES" => provider.curve_to_wire_mesh(object_id).map(|mut mesh| {
                mesh.needs_free = true;
                mesh
            }),
            _ => None,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake {
        samples: Vec<CurvesSample>,
        warnings: Vec<String>,
        resolution: Option<i32>,
        arb: Vec<String>,
    }
    impl AbcCurvesProvider for Fake {
        fn create_curves(&mut self, p: &str, n: &str, _t: u32) -> String { format!("{p}/{n}") }
        fn user_property_exists(&self, _p: &str, _n: &str) -> bool { self.resolution.is_some() }
        fn set_resolution_property(&mut self, _p: &str, r: i32) { self.resolution = Some(r); }
        fn write_curves_sample(&mut self, _p: &str, s: &CurvesSample) { self.samples.push(s.clone()); }
        fn num_samples(&self, _p: &str) -> usize { self.samples.len() }
        fn write_arb_geo_param(&mut self, _p: &str, name: &str, _n: usize) { self.arb.push(name.to_string()); }
        fn write_empty_attribute_samples(&mut self, _p: &str, _n: usize) {}
        fn warn(&mut self, m: &str) { self.warnings.push(m.to_string()); }
        fn legacy_curve_to_curves(&mut self, _id: u64) -> CurvesGeometry { CurvesGeometry::default() }
        fn evaluated_mesh(&mut self, _id: u64) -> Option<ExportMesh> { None }
        fn mesh_new_from_curve(&mut self, _id: u64) -> Option<ExportMesh> { Some(ExportMesh::default()) }
        fn curve_to_wire_mesh(&mut self, _id: u64) -> Option<ExportMesh> { Some(ExportMesh::default()) }
    }
    fn bezier_context(cyclic: bool) -> HierarchyContext {
        HierarchyContext {
            object_type: "CURVES".into(),
            curves: CurvesGeometry {
                positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
                points_by_curve: vec![(0, 2)],
                curve_types: vec![BlenderCurveType::Bezier],
                cyclic: vec![cyclic],
                resolution: vec![12],
                radius: vec![0.5, 0.25],
                handle_left: Some(vec![[-1.0, 0.0, 0.0], [0.5, 0.0, 0.0]]),
                handle_right: Some(vec![[0.5, 0.0, 0.0], [2.0, 0.0, 0.0]]),
                attribute_names: vec!["position".into(), ".hidden".into(), "custom".into()],
                ..Default::default()
            },
            ..Default::default()
        }
    }
    #[test]
    fn bezier_packing() {
        let mut w = AbcCurveWriter::new(AbcWriterConstructorArgs::default());
        let mut provider = Fake::default();
        w.create_alembic_objects(&mut provider);
        w.do_write(&mut provider, &bezier_context(false));
        assert_eq!(provider.resolution, Some(12));
        let sample = &provider.samples[0];
        // point0, handle_r0, handle_l1, point1
        assert_eq!(sample.vert_counts, vec![4]);
        assert_eq!(sample.widths, vec![1.0, 0.5]);
        assert_eq!(sample.basis, Some(AbcBasisType::BezierBasis));
        assert_eq!(provider.arb, vec!["custom".to_string()]);
        w.do_write(&mut provider, &bezier_context(true));
        assert_eq!(provider.samples[1].vert_counts, vec![6]);
        assert_eq!(provider.samples[1].periodicity, Some(CurvePeriodicity::Periodic));
    }
    #[test]
    fn mixed_types_rejected() {
        let mut w = AbcCurveWriter::new(AbcWriterConstructorArgs::default());
        let mut provider = Fake::default();
        let mut context = bezier_context(false);
        context.curves.curve_types = vec![BlenderCurveType::Bezier, BlenderCurveType::Poly];
        w.do_write(&mut provider, &context);
        assert!(provider.samples.is_empty());
        assert_eq!(provider.warnings.len(), 1);
        assert!(is_excluded_attr("velocity"));
        assert!(!is_excluded_attr("custom"));
    }
}
