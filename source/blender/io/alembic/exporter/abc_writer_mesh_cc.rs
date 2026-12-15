//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_mesh.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_mesh.cc";
pub const ORIGINAL_LINES: u32 = 739;
pub const STATUS: &str = "written-partial: Alembic OPolyMesh/OSubD/OFaceSet writes, triangulation and crease sharpness behind AbcMeshProvider trait; topology, normals, face sets and subdiv boundary mapping preserved";

use std::collections::BTreeMap;
pub const ABC_ACTIVE_COLOR_ATTRIBUTE_PROPNAME: &str = "blender:active_color_attribute";
pub const ABC_DEFAULT_COLOR_ATTRIBUTE_PROPNAME: &str = "blender:default_color_attribute";
pub const MODIFIER_TYPE_SUBSURF: i32 = 1;
pub const MODIFIER_TYPE_PARTICLE_SYSTEM: i32 = 19;
pub const MODIFIER_MODE_REALTIME: i32 = 1 << 0;
pub const MODIFIER_MODE_RENDER: i32 = 1 << 1;
pub const MODIFIER_MODE_DISABLE_TEMPORARY: u32 = 1 << 31;
pub const SUBSURF_UV_SMOOTH_NONE: i16 = 0;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS: i16 = 1;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS: i16 = 2;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE: i16 = 3;
pub const SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES: i16 = 4;
pub const SUBSURF_UV_SMOOTH_ALL: i16 = 5;
pub const SUBSURF_BOUNDARY_SMOOTH_ALL: i16 = 0;
pub const SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS: i16 = 1;
pub const EXCLUDED_MESH_ATTRS: [&str; 6] = [
    "position", "material_index", "velocity", "crease_vert", "custom_normal", "sharp_face",
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AbcFaceVaryingInterpolateBoundary {
    All = 0,
    EdgeAndCorners = 1,
    None = 2,
    Boundaries = 3,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AbcInterpolateBoundary {
    None = 0,
    EdgeAndCorners = 1,
    EdgeOnly = 2,
}
#[derive(Clone, Debug, Default)]
pub struct Modifier {
    pub modifier_type: i32,
    pub mode: u32,
    pub levels: i32,
    pub render_levels: i32,
    pub uv_smooth: i16,
    pub boundary_smooth: i16,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshNormalDomain {
    Point,
    Face,
    Corner,
}
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub faces: Vec<(usize, usize)>,
    pub corner_verts: Vec<i32>,
    pub edges: Vec<[i32; 2]>,
    pub material_indices: Vec<i32>,
    pub crease_edge: Option<Vec<f32>>,
    pub crease_vert: Option<Vec<f32>>,
    pub normals_domain: Option<MeshNormalDomain>,
    pub face_normals: Vec<[f32; 3]>,
    pub corner_normals: Vec<[f32; 3]>,
    pub velocity: Option<Vec<[f32; 3]>>,
    pub active_uv_name: String,
    pub uv_sample: Option<(Vec<[f32; 2]>, Vec<u32>)>,
    pub attribute_names: Vec<(String, String, String)>,
    pub needs_free: bool,
}
#[derive(Clone, Debug, Default)]
pub struct AlembicExportParams {
    pub apply_subdiv: bool,
    pub use_subdiv_schema: bool,
    pub triangulate: bool,
    pub quad_method: i32,
    pub ngon_method: i32,
    pub packuv: bool,
    pub uvs: bool,
    pub normals: bool,
    pub orcos: bool,
    pub face_sets: bool,
    pub vcolors: bool,
    pub evaluation_render: bool,
}
#[derive(Clone, Debug, Default)]
pub struct HierarchyContext {
    pub object_id: u64,
    pub object_name: String,
    pub visible: bool,
    pub modifiers: Vec<Modifier>,
    pub materials: Vec<Option<String>>,
    pub mesh: Option<MeshData>,
    pub active_color_attribute: Option<String>,
    pub default_color_attribute: Option<String>,
    pub is_mesh_data: bool,
}
#[derive(Clone, Debug, Default)]
pub struct PolyMeshSample {
    pub points: Vec<[f32; 3]>,
    pub face_verts: Vec<i32>,
    pub loop_counts: Vec<i32>,
    pub uv_source_name: Option<String>,
    pub uvs: Option<(Vec<[f32; 2]>, Vec<u32>)>,
    pub normals: Option<Vec<[f32; 3]>>,
    pub velocities: Option<Vec<[f32; 3]>>,
}
#[derive(Clone, Debug, Default)]
pub struct SubdSample {
    pub points: Vec<[f32; 3]>,
    pub face_verts: Vec<i32>,
    pub loop_counts: Vec<i32>,
    pub uv_source_name: Option<String>,
    pub uvs: Option<(Vec<[f32; 2]>, Vec<u32>)>,
    pub crease_indices: Vec<i32>,
    pub crease_lengths: Vec<i32>,
    pub crease_sharpnesses: Vec<f32>,
    pub corner_indices: Vec<i32>,
    pub corner_sharpnesses: Vec<f32>,
    pub face_varying_interpolate_boundary: Option<i32>,
    pub face_varying_propagate_corners: i32,
    pub interpolate_boundary: Option<i32>,
}
pub trait AbcMeshProvider {
    fn create_poly_mesh(&mut self, parent_path: &str, name: &str, timesample_index: u32) -> String;
    fn create_subd(&mut self, parent_path: &str, name: &str, timesample_index: u32) -> String;
    fn set_bool_property(&mut self, abc_path: &str, name: &str, value: bool);
    fn set_string_property(&mut self, abc_path: &str, name: &str, value: &str);
    fn set_int_property(&mut self, abc_path: &str, name: &str, value: i32);
    fn evaluated_mesh(&mut self, object_id: u64) -> Option<MeshData>;
    fn triangulate_mesh(&mut self, mesh: MeshData, quad_method: i32, ngon_method: i32) -> MeshData;
    fn free_mesh(&mut self, mesh: MeshData);
    fn write_poly_mesh_sample(&mut self, abc_path: &str, sample: &PolyMeshSample);
    fn write_subd_sample(&mut self, abc_path: &str, sample: &SubdSample);
    fn num_samples(&self, abc_path: &str) -> usize;
    fn write_face_set(&mut self, abc_path: &str, name: &str, faces: &[i32], empty_samples_before: usize);
    fn write_empty_face_set_samples(&mut self, abc_path: &str, name: &str, target_samples: usize);
    fn write_uv_maps(&mut self, abc_path: &str, mesh: &MeshData, pack_uvs: bool);
    fn write_generated_coordinates(&mut self, abc_path: &str, mesh: &MeshData);
    fn write_arb_geo_param(&mut self, abc_path: &str, attribute_name: &str, num_geom_samples_minus_one: usize);
    fn write_empty_attribute_samples(&mut self, abc_path: &str, num_geom_samples: usize);
    fn crease_to_sharpness(&self, crease: f32) -> f32;
    fn valid_abc_name(&self, name: &str) -> String;
}
#[derive(Clone, Debug, Default)]
pub struct AbcWriterConstructorArgs {
    pub abc_parent_path: String,
    pub abc_name: String,
    pub abc_path: String,
    pub time_sampling_index_shapes: u32,
    pub params: AlembicExportParams,
}
pub fn to_yup(v: [f32; 3]) -> [f32; 3] {
    [v[0], v[2], -v[1]]
}
/// Last subdiv modifier, ignoring trailing particle systems; must be
/// enabled for the evaluation mode.
pub fn get_last_subdiv_modifier<'a>(evaluation_render: bool, modifiers: &'a [Modifier]) -> Option<&'a Modifier> {
    let mut index = modifiers.len();
    while index > 0 {
        index -= 1;
        if modifiers[index].modifier_type != MODIFIER_TYPE_PARTICLE_SYSTEM {
            break;
        }
        if index == 0 {
            return None;
        }
    }
    let modifier = modifiers.get(index)?;
    let mode = if evaluation_render { MODIFIER_MODE_RENDER } else { MODIFIER_MODE_REALTIME };
    if modifier.mode & mode as u32 != mode as u32 {
        return None;
    }
    if modifier.modifier_type == MODIFIER_TYPE_SUBSURF {
        Some(modifier)
    } else {
        None
    }
}
pub fn export_as_subdivision_surface(modifiers: &[Modifier]) -> bool {
    modifiers.iter().any(|md| {
        md.modifier_type == MODIFIER_TYPE_SUBSURF
            && md.mode & MODIFIER_MODE_DISABLE_TEMPORARY != 0
    })
}
/// Face verts in reverse (clockwise) winding order.
pub fn get_topology(mesh: &MeshData) -> (Vec<i32>, Vec<i32>) {
    let mut face_verts = Vec::with_capacity(mesh.corner_verts.len());
    let mut loop_counts = Vec::with_capacity(mesh.faces.len());
    for &(start, size) in &mesh.faces {
        loop_counts.push(size as i32);
        for j in 0..size {
            face_verts.push(mesh.corner_verts[start + size - 1 - j]);
        }
    }
    (face_verts, loop_counts)
}
pub fn get_edge_creases<P: AbcMeshProvider>(
    provider: &P,
    mesh: &MeshData,
) -> (Vec<i32>, Vec<i32>, Vec<f32>) {
    let mut indices = Vec::new();
    let mut sharpnesses = Vec::new();
    if let Some(creases) = &mesh.crease_edge {
        for (i, edge) in mesh.edges.iter().enumerate() {
            let crease = creases.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
            if crease != 0.0 {
                indices.push(edge[0]);
                indices.push(edge[1]);
                sharpnesses.push(provider.crease_to_sharpness(crease));
            }
        }
    }
    let lengths = vec![2; sharpnesses.len()];
    (indices, lengths, sharpnesses)
}
pub fn get_vert_creases<P: AbcMeshProvider>(provider: &P, mesh: &MeshData) -> (Vec<i32>, Vec<f32>) {
    let mut indices = Vec::new();
    let mut sharpnesses = Vec::new();
    if let Some(creases) = &mesh.crease_vert {
        for (i, value) in creases.iter().enumerate() {
            let crease = value.clamp(0.0, 1.0);
            if crease != 0.0 {
                indices.push(i as i32);
                sharpnesses.push(provider.crease_to_sharpness(crease));
            }
        }
    }
    (indices, sharpnesses)
}
/// Loop normals; empty for point-domain (smooth) shading.
pub fn get_loop_normals(mesh: &MeshData) -> Vec<[f32; 3]> {
    match mesh.normals_domain {
        Some(MeshNormalDomain::Face) => {
            let mut normals = vec![[0.0f32; 3]; mesh.corner_verts.len()];
            for (i, &(start, size)) in mesh.faces.iter().enumerate() {
                let normal = to_yup(mesh.face_normals[i]);
                for corner in start..start + size {
                    normals[corner] = normal;
                }
            }
            normals
        }
        Some(MeshNormalDomain::Corner) => {
            let mut normals = vec![[0.0f32; 3]; mesh.corner_verts.len()];
            for &(start, size) in &mesh.faces {
                for j in 0..size {
                    normals[start + size - 1 - j] = to_yup(mesh.corner_normals[start + j]);
                }
            }
            normals
        }
        _ => Vec::new(),
    }
}
pub fn subdiv_boundary_mapping(
    uv_smooth: i16,
    boundary_smooth: i16,
) -> (AbcFaceVaryingInterpolateBoundary, i32, AbcInterpolateBoundary) {
    // Confusingly, ALL is NONE and NONE is ALL upstream.
    let mut propagate_corners = 0;
    let fvar = match uv_smooth {
        SUBSURF_UV_SMOOTH_PRESERVE_CORNERS | SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS => {
            AbcFaceVaryingInterpolateBoundary::EdgeAndCorners
        }
        SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE => {
            propagate_corners = 1;
            AbcFaceVaryingInterpolateBoundary::EdgeAndCorners
        }
        SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES => AbcFaceVaryingInterpolateBoundary::Boundaries,
        SUBSURF_UV_SMOOTH_ALL => AbcFaceVaryingInterpolateBoundary::None,
        _ => AbcFaceVaryingInterpolateBoundary::All,
    };
    let interpolate = match boundary_smooth {
        SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS => AbcInterpolateBoundary::EdgeAndCorners,
        _ => {
            if boundary_smooth == SUBSURF_BOUNDARY_SMOOTH_ALL {
                AbcInterpolateBoundary::EdgeOnly
            } else {
                AbcInterpolateBoundary::None
            }
        }
    };
    (fvar, propagate_corners, interpolate)
}
#[derive(Clone, Debug)]
pub struct AbcGenericMeshWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_mesh_path: String,
    pub is_subd: bool,
    pub has_subsurf_modifier: bool,
    pub timesample_index: u32,
    pub face_set_names: Vec<String>,
    pub has_attribute_maps: bool,
    pub pack_uvs: bool,
}
impl AbcGenericMeshWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        let timesample_index = args.time_sampling_index_shapes;
        Self {
            args,
            abc_mesh_path: String::new(),
            is_subd: false,
            has_subsurf_modifier: false,
            timesample_index,
            face_set_names: Vec::new(),
            has_attribute_maps: false,
            pack_uvs: false,
        }
    }
    pub fn create_alembic_objects<P: AbcMeshProvider>(&mut self, provider: &mut P, context: &HierarchyContext) {
        if !self.args.params.apply_subdiv && export_as_subdivision_surface(&context.modifiers) {
            self.is_subd = self.args.params.use_subdiv_schema;
        }
        self.has_subsurf_modifier = context
            .modifiers
            .iter()
            .any(|md| md.modifier_type == MODIFIER_TYPE_SUBSURF);
        if self.is_subd {
            self.abc_mesh_path = provider.create_subd(
                &self.args.abc_parent_path,
                &self.args.abc_name,
                self.timesample_index,
            );
        } else {
            self.abc_mesh_path = provider.create_poly_mesh(
                &self.args.abc_parent_path,
                &self.args.abc_name,
                self.timesample_index,
            );
            let path = self.abc_mesh_path.clone();
            provider.set_bool_property(&path, "meshtype", !self.has_subsurf_modifier);
        }
        if context.is_mesh_data {
            if let (Some(active), Some(default)) =
                (&context.active_color_attribute, &context.default_color_attribute)
            {
                let path = self.abc_mesh_path.clone();
                let active = provider.valid_abc_name(active);
                let default = provider.valid_abc_name(default);
                provider.set_string_property(&path, ABC_ACTIVE_COLOR_ATTRIBUTE_PROPNAME, &active);
                provider.set_string_property(&path, ABC_DEFAULT_COLOR_ATTRIBUTE_PROPNAME, &default);
            }
        }
    }
    pub fn alembic_object_path(&self) -> &str { &self.abc_mesh_path }
    pub fn abc_prop_for_custom_props(&self) -> String {
        format!("{}.userProperties", self.abc_mesh_path)
    }
    pub fn is_supported(&self, context: &HierarchyContext) -> bool {
        context.visible
    }
    pub fn do_write<P: AbcMeshProvider>(&mut self, provider: &mut P, context: &HierarchyContext) {
        let Some(mut mesh) = context.mesh.clone().or_else(|| provider.evaluated_mesh(context.object_id))
        else {
            return;
        };
        if self.args.params.triangulate {
            let needs_free = mesh.needs_free;
            let triangulated = provider.triangulate_mesh(
                mesh.clone(),
                self.args.params.quad_method,
                self.args.params.ngon_method,
            );
            if needs_free {
                provider.free_mesh(mesh);
            }
            mesh = triangulated;
            mesh.needs_free = true;
        }
        self.pack_uvs = self.args.params.packuv;
        if self.is_subd {
            self.write_subd(provider, context, &mesh);
        } else {
            self.write_mesh(provider, context, &mesh);
        }
        if mesh.needs_free {
            provider.free_mesh(mesh);
        }
    }
    fn uv_sample(&self, mesh: &MeshData) -> (Option<String>, Option<(Vec<[f32; 2]>, Vec<u32>)>) {
        match &mesh.uv_sample {
            Some((uvs, indices)) if !uvs.is_empty() && !indices.is_empty() => {
                (Some(mesh.active_uv_name.clone()), Some((uvs.clone(), indices.clone())))
            }
            _ => (None, None),
        }
    }
    pub fn write_mesh<P: AbcMeshProvider>(&mut self, provider: &mut P, context: &HierarchyContext, mesh: &MeshData) {
        let points: Vec<[f32; 3]> = mesh.positions.iter().map(|p| to_yup(*p)).collect();
        let (face_verts, loop_counts) = get_topology(mesh);
        if self.args.params.face_sets {
            self.write_face_sets(provider, context, mesh);
        }
        let mut sample = PolyMeshSample { points, face_verts, loop_counts, ..Default::default() };
        if self.args.params.uvs {
            let (name, uvs) = self.uv_sample(mesh);
            sample.uv_source_name = name;
            sample.uvs = uvs;
            provider.write_uv_maps(&self.abc_mesh_path.clone(), mesh, self.pack_uvs);
        }
        if self.args.params.normals {
            let normals = get_loop_normals(mesh);
            sample.normals = Some(normals);
        }
        if self.args.params.orcos {
            provider.write_generated_coordinates(&self.abc_mesh_path.clone(), mesh);
        }
        sample.velocities = mesh
            .velocity
            .as_ref()
            .filter(|v| !v.is_empty())
            .map(|v| v.iter().map(|p| to_yup(*p)).collect());
        provider.write_poly_mesh_sample(&self.abc_mesh_path.clone(), &sample);
        let num_samples = provider.num_samples(&self.abc_mesh_path.clone());
        self.write_arb_geo_params(provider, mesh, num_samples);
    }
    pub fn write_subd<P: AbcMeshProvider>(&mut self, provider: &mut P, context: &HierarchyContext, mesh: &MeshData) {
        let points: Vec<[f32; 3]> = mesh.positions.iter().map(|p| to_yup(*p)).collect();
        let (face_verts, loop_counts) = get_topology(mesh);
        let (crease_indices, crease_lengths, crease_sharpnesses) = get_edge_creases(provider, mesh);
        let (corner_indices, corner_sharpnesses) = get_vert_creases(provider, mesh);
        if self.args.params.face_sets {
            self.write_face_sets(provider, context, mesh);
        }
        let mut sample = SubdSample {
            points,
            face_verts,
            loop_counts,
            crease_indices,
            crease_lengths,
            crease_sharpnesses,
            corner_indices,
            corner_sharpnesses,
            ..Default::default()
        };
        if self.args.params.uvs {
            let (name, uvs) = self.uv_sample(mesh);
            sample.uv_source_name = name;
            sample.uvs = uvs;
            provider.write_uv_maps(&self.abc_mesh_path.clone(), mesh, self.pack_uvs);
        }
        if self.args.params.orcos {
            provider.write_generated_coordinates(&self.abc_mesh_path.clone(), mesh);
        }
        if let Some(subsurf) = get_last_subdiv_modifier(self.args.params.evaluation_render, &context.modifiers) {
            let (fvar, propagate, interpolate) =
                subdiv_boundary_mapping(subsurf.uv_smooth, subsurf.boundary_smooth);
            sample.face_varying_interpolate_boundary = Some(fvar as i32);
            sample.face_varying_propagate_corners = propagate;
            sample.interpolate_boundary = Some(interpolate as i32);
            let path = self.abc_mesh_path.clone();
            provider.set_int_property(&path, "subdivViewportLevels", subsurf.levels);
            provider.set_int_property(&path, "subdivRenderLevels", subsurf.render_levels);
        }
        provider.write_subd_sample(&self.abc_mesh_path.clone(), &sample);
        let num_samples = provider.num_samples(&self.abc_mesh_path.clone());
        self.write_arb_geo_params(provider, mesh, num_samples);
    }
    pub fn get_geo_groups(&self, context: &HierarchyContext, mesh: &MeshData) -> BTreeMap<String, Vec<i32>> {
        let mut groups: BTreeMap<String, Vec<i32>> = BTreeMap::new();
        for (i, &mnr) in mesh.material_indices.iter().enumerate() {
            let material = context.materials.get(mnr as usize).cloned().flatten();
            let Some(name) = material else { continue };
            groups.entry(name).or_default().push(i as i32);
        }
        if groups.is_empty() {
            let name = context
                .materials
                .first()
                .cloned()
                .flatten()
                .unwrap_or_else(|| "default".to_string());
            groups.insert(name, (0..mesh.faces.len() as i32).collect());
        }
        groups
    }
    pub fn write_face_sets<P: AbcMeshProvider>(&mut self, provider: &mut P, context: &HierarchyContext, mesh: &MeshData) {
        let groups = self.get_geo_groups(context, mesh);
        let num_geom_samples = provider.num_samples(&self.abc_mesh_path.clone());
        for (name, faces) in &groups {
            if !self.face_set_names.contains(name) {
                self.face_set_names.push(name.clone());
            }
            provider.write_face_set(&self.abc_mesh_path.clone(), name, faces, num_geom_samples);
        }
        for name in self.face_set_names.clone() {
            provider.write_empty_face_set_samples(
                &self.abc_mesh_path.clone(),
                &name,
                num_geom_samples + 1,
            );
        }
    }
    pub fn write_arb_geo_params<P: AbcMeshProvider>(
        &mut self,
        provider: &mut P,
        mesh: &MeshData,
        num_geom_samples: usize,
    ) {
        if self.has_attribute_maps {
            provider.write_empty_attribute_samples(
                &self.abc_mesh_path.clone(),
                num_geom_samples.saturating_sub(1),
            );
        }
        for (name, domain, data_type) in &mesh.attribute_names {
            if name.starts_with('.')
                || domain == "Edge"
                || EXCLUDED_MESH_ATTRS.contains(&name.as_str())
            {
                continue;
            }
            if domain == "Corner" {
                if data_type == "Float2" {
                    continue;
                }
                if (data_type == "ColorByte" || data_type == "ColorFloat")
                    && !self.args.params.vcolors
                {
                    continue;
                }
            }
            self.has_attribute_maps = true;
            provider.write_arb_geo_param(
                &self.abc_mesh_path.clone(),
                name,
                num_geom_samples.saturating_sub(1),
            );
        }
        if self.has_attribute_maps {
            provider.write_empty_attribute_samples(&self.abc_mesh_path.clone(), num_geom_samples);
        }
    }
}
#[derive(Clone, Debug)]
pub struct AbcMeshWriter {
    pub generic: AbcGenericMeshWriter,
}
impl AbcMeshWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        Self { generic: AbcGenericMeshWriter::new(args) }
    }
    pub fn get_export_mesh<P: AbcMeshProvider>(&mut self, provider: &mut P, object_id: u64) -> Option<MeshData> {
        provider.evaluated_mesh(object_id)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake {
        poly_samples: Vec<PolyMeshSample>,
        subd_samples: Vec<SubdSample>,
        face_sets: Vec<(String, Vec<i32>)>,
        arb: Vec<String>,
    }
    impl AbcMeshProvider for Fake {
        fn create_poly_mesh(&mut self, p: &str, n: &str, _t: u32) -> String { format!("{p}/{n}") }
        fn create_subd(&mut self, p: &str, n: &str, _t: u32) -> String { format!("{p}/{n}") }
        fn set_bool_property(&mut self, _p: &str, _n: &str, _v: bool) {}
        fn set_string_property(&mut self, _p: &str, _n: &str, _v: &str) {}
        fn set_int_property(&mut self, _p: &str, _n: &str, _v: i32) {}
        fn evaluated_mesh(&mut self, _id: u64) -> Option<MeshData> { None }
        fn triangulate_mesh(&mut self, mesh: MeshData, _q: i32, _n: i32) -> MeshData { mesh }
        fn free_mesh(&mut self, _m: MeshData) {}
        fn write_poly_mesh_sample(&mut self, _p: &str, s: &PolyMeshSample) { self.poly_samples.push(s.clone()); }
        fn write_subd_sample(&mut self, _p: &str, s: &SubdSample) { self.subd_samples.push(s.clone()); }
        fn num_samples(&self, _p: &str) -> usize { self.poly_samples.len() + self.subd_samples.len() }
        fn write_face_set(&mut self, _p: &str, name: &str, faces: &[i32], _e: usize) {
            self.face_sets.push((name.to_string(), faces.to_vec()));
        }
        fn write_empty_face_set_samples(&mut self, _p: &str, _n: &str, _t: usize) {}
        fn write_uv_maps(&mut self, _p: &str, _m: &MeshData, _pack: bool) {}
        fn write_generated_coordinates(&mut self, _p: &str, _m: &MeshData) {}
        fn write_arb_geo_param(&mut self, _p: &str, name: &str, _n: usize) { self.arb.push(name.to_string()); }
        fn write_empty_attribute_samples(&mut self, _p: &str, _n: usize) {}
        fn crease_to_sharpness(&self, crease: f32) -> f32 { crease * 10.0 }
        fn valid_abc_name(&self, name: &str) -> String { name.replace(' ', "_") }
    }
    fn quad_context() -> HierarchyContext {
        HierarchyContext {
            visible: true,
            materials: vec![Some("Mat".into())],
            mesh: Some(MeshData {
                positions: vec![[0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
                faces: vec![(0, 4)],
                corner_verts: vec![0, 1, 2, 3],
                material_indices: vec![0],
                attribute_names: vec![
                    ("position".into(), "Point".into(), "Float3".into()),
                    ("custom".into(), "Point".into(), "Float".into()),
                    ("UVMap".into(), "Corner".into(), "Float2".into()),
                ],
                ..Default::default()
            }),
            ..Default::default()
        }
    }
    #[test]
    fn topology_reversed() {
        let context = quad_context();
        let (face_verts, loop_counts) = get_topology(context.mesh.as_ref().unwrap());
        assert_eq!(face_verts, vec![3, 2, 1, 0]);
        assert_eq!(loop_counts, vec![4]);
    }
    #[test]
    fn poly_mesh_write_and_face_sets() {
        let args = AbcWriterConstructorArgs {
            abc_parent_path: "/".into(),
            abc_name: "Cube".into(),
            params: AlembicExportParams { face_sets: true, ..Default::default() },
            ..Default::default()
        };
        let mut w = AbcGenericMeshWriter::new(args);
        let mut provider = Fake::default();
        let context = quad_context();
        assert!(w.is_supported(&context));
        w.create_alembic_objects(&mut provider, &context);
        assert!(!w.is_subd);
        w.do_write(&mut provider, &context);
        assert_eq!(provider.poly_samples.len(), 1);
        assert_eq!(provider.face_sets, vec![("Mat".to_string(), vec![0])]);
        assert_eq!(provider.arb, vec!["custom".to_string()]);
    }
    #[test]
    fn subdiv_detection_and_boundary() {
        let modifiers = vec![
            Modifier { modifier_type: MODIFIER_TYPE_SUBSURF, mode: MODIFIER_MODE_DISABLE_TEMPORARY | 1,
                       levels: 1, render_levels: 2, uv_smooth: SUBSURF_UV_SMOOTH_ALL,
                       boundary_smooth: SUBSURF_BOUNDARY_SMOOTH_ALL },
            Modifier { modifier_type: MODIFIER_TYPE_PARTICLE_SYSTEM, mode: 1, ..Default::default() },
        ];
        assert!(export_as_subdivision_surface(&modifiers));
        let last = get_last_subdiv_modifier(false, &modifiers).unwrap();
        assert_eq!(last.levels, 1);
        let (fvar, propagate, interpolate) =
            subdiv_boundary_mapping(SUBSURF_UV_SMOOTH_ALL, SUBSURF_BOUNDARY_SMOOTH_ALL);
        assert_eq!(fvar, AbcFaceVaryingInterpolateBoundary::None);
        assert_eq!(propagate, 0);
        assert_eq!(interpolate, AbcInterpolateBoundary::EdgeOnly);
        let (fvar, propagate, _) = subdiv_boundary_mapping(
            SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE,
            SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS,
        );
        assert_eq!(fvar, AbcFaceVaryingInterpolateBoundary::EdgeAndCorners);
        assert_eq!(propagate, 1);
    }
}
