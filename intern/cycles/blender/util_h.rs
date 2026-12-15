//! Host-access helpers: property-bag reads/writes (the RNA seam), colour
//! ramps and curve mappings sampled to tables, render resolution, image
//! paths, metadata, transforms, motion/subdivision/visibility queries and
//! an edge set. Own-word mirror over stand-ins; see STATUS.
pub const ORIGINAL_PATH: &str = "intern/cycles/blender/util.h";
pub const ORIGINAL_LINES: u32 = 823;
pub const STATUS: &str = "written-partial: direct RNA/DNA access, evaluated-mesh creation, subdivision modifier evaluation, fluid-domain lookup in modifier stack";
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq)]
pub enum PropValue { Bool(bool), Int(i64), Float(f32), Float2([f32; 2]),
    Float3([f32; 3]), Float4([f32; 4]), Str(String), Enum(i32, String) }
/// Stand-in for an RNA pointer: named typed properties.
#[derive(Clone, Debug, Default)]
pub struct PointerRna { pub props: BTreeMap<String, PropValue> }
impl PointerRna {
    pub fn new() -> Self { Self::default() }
    pub fn set(&mut self, name: &str, v: PropValue) { self.props.insert(name.into(), v); }
}
pub fn get_float2(p: &PointerRna, name: &str) -> [f32; 2] {
    match p.props.get(name) { Some(PropValue::Float2(v)) => *v, _ => [0.0; 2] } }
pub fn set_float2(p: &mut PointerRna, name: &str, v: [f32; 2]) { p.set(name, PropValue::Float2(v)); }
pub fn get_float3(p: &PointerRna, name: &str) -> [f32; 3] {
    match p.props.get(name) { Some(PropValue::Float3(v)) => *v, _ => [0.0; 3] } }
pub fn set_float3(p: &mut PointerRna, name: &str, v: [f32; 3]) { p.set(name, PropValue::Float3(v)); }
pub fn get_float4(p: &PointerRna, name: &str) -> [f32; 4] {
    match p.props.get(name) { Some(PropValue::Float4(v)) => *v, _ => [0.0; 4] } }
pub fn set_float4(p: &mut PointerRna, name: &str, v: [f32; 4]) { p.set(name, PropValue::Float4(v)); }
pub fn get_boolean(p: &PointerRna, name: &str) -> bool {
    matches!(p.props.get(name), Some(PropValue::Bool(true))) }
pub fn set_boolean(p: &mut PointerRna, name: &str, v: bool) { p.set(name, PropValue::Bool(v)); }
pub fn get_float(p: &PointerRna, name: &str) -> f32 {
    match p.props.get(name) { Some(PropValue::Float(v)) => *v, _ => 0.0 } }
pub fn set_float(p: &mut PointerRna, name: &str, v: f32) { p.set(name, PropValue::Float(v)); }
pub fn get_int(p: &PointerRna, name: &str) -> i64 {
    match p.props.get(name) { Some(PropValue::Int(v)) => *v, _ => 0 } }
pub fn set_int(p: &mut PointerRna, name: &str, v: i64) { p.set(name, PropValue::Int(v)); }
pub fn get_string(p: &PointerRna, name: &str) -> String {
    match p.props.get(name) { Some(PropValue::Str(s)) => s.clone(), _ => String::new() } }
pub fn set_string(p: &mut PointerRna, name: &str, v: &str) { p.set(name, PropValue::Str(v.into())); }
/// Enum read with fallback when the stored value is not a known item.
pub fn get_enum(p: &PointerRna, name: &str, valid: &[i32], fallback: i32) -> i32 {
    match p.props.get(name) {
        Some(PropValue::Enum(v, _)) if valid.contains(v) => *v,
        Some(PropValue::Int(v)) if valid.contains(&(*v as i32)) => *v as i32,
        _ => fallback,
    }
}
pub fn get_enum_identifier(p: &PointerRna, name: &str) -> String {
    match p.props.get(name) { Some(PropValue::Enum(_, s)) => s.clone(), _ => String::new() } }
pub fn set_enum(p: &mut PointerRna, name: &str, v: i32, identifier: &str) {
    p.set(name, PropValue::Enum(v, identifier.into())); }

/// Host object stand-in for object-data queries.
#[derive(Clone, Debug, Default)]
pub struct BObject {
    pub name: String, pub data_name: String, pub data_kind: String,
    pub evaluated_data_name: String, pub use_adaptive_subdivision: bool,
    pub hide_render: bool, pub is_deform_modified: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BObjectInfo {
    pub iter_object: BObject,
    pub real_object: BObject,
    pub object_data_name: String,
    pub use_adaptive_subdivision: bool,
}
impl BObjectInfo {
    pub fn is_real_object_data(&self) -> bool {
        object_get_data(&self.real_object, self.use_adaptive_subdivision)
            == self.object_data_name
    }
}
/// Adaptive subdivision reads the evaluated/original data differently:
/// with it, the object's own data; without, the evaluated copy.
pub fn object_get_data(ob: &BObject, use_adaptive_subdivision: bool) -> String {
    if use_adaptive_subdivision || ob.evaluated_data_name.is_empty() {
        ob.data_name.clone()
    } else { ob.evaluated_data_name.clone() }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshData { pub name: String, pub num_vertices: usize, pub num_triangles: usize }
pub fn object_copy_mesh_data(info: &BObjectInfo, source: &MeshData) -> MeshData {
    MeshData { name: format!("{}:copy", info.real_object.name), ..source.clone() }
}
pub fn object_to_mesh(info: &BObjectInfo, source: &MeshData) -> Option<MeshData> {
    if info.real_object.data_kind == "Mesh" || info.use_adaptive_subdivision {
        Some(object_copy_mesh_data(info, source))
    } else { None }
}
pub fn free_object_to_mesh(_info: &BObjectInfo, mesh: MeshData) { drop(mesh); }
pub fn bke_object_is_deform_modified(info: &BObjectInfo) -> bool {
    info.iter_object.is_deform_modified || info.real_object.is_deform_modified
}

/// Colour ramp sampled into a lookup table (linear between stops).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RampStop { pub pos: f32, pub color: [f32; 4] }
pub fn colorramp_to_array(stops: &[RampStop], size: usize) -> Vec<[f32; 4]> {
    if stops.is_empty() || size == 0 { return vec![[0.0; 4]; size]; }
    let mut sorted = stops.to_vec();
    sorted.sort_by(|a, b| a.pos.partial_cmp(&b.pos).unwrap_or(std::cmp::Ordering::Equal));
    (0..size).map(|i| {
        let t = if size == 1 { 0.0 } else { i as f32 / (size - 1) as f32 };
        sample_stops(&sorted, t)
    }).collect()
}
fn sample_stops(stops: &[RampStop], t: f32) -> [f32; 4] {
    if t <= stops[0].pos { return stops[0].color; }
    for w in stops.windows(2) {
        if t <= w[1].pos {
            let span = (w[1].pos - w[0].pos).max(f32::EPSILON);
            let f = (t - w[0].pos) / span;
            return std::array::from_fn(|c| w[0].color[c] + (w[1].color[c] - w[0].color[c]) * f);
        }
    }
    stops[stops.len() - 1].color
}
/// One curve of a curve mapping: control points plus clip range.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurveMap { pub points: Vec<[f32; 2]>, pub clip_min: [f32; 2], pub clip_max: [f32; 2] }
pub fn curvemap_minmax_curve(curve: &CurveMap) -> ([f32; 2], [f32; 2]) {
    let mut lo = curve.clip_min;
    let mut hi = curve.clip_max;
    for p in &curve.points {
        for a in 0..2 { lo[a] = lo[a].min(p[a]); hi[a] = hi[a].max(p[a]); }
    }
    (lo, hi)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurveMapping { pub curves: Vec<CurveMap> }
pub fn curvemapping_minmax(cumap: &CurveMapping) -> ([f32; 2], [f32; 2]) {
    let mut lo = [f32::INFINITY; 2];
    let mut hi = [f32::NEG_INFINITY; 2];
    for c in &cumap.curves {
        let (clo, chi) = curvemap_minmax_curve(c);
        for a in 0..2 { lo[a] = lo[a].min(clo[a]); hi[a] = hi[a].max(chi[a]); }
    }
    if cumap.curves.is_empty() { ([0.0; 2], [1.0; 2]) } else { (lo, hi) }
}
fn sample_curve(curve: &CurveMap, t: f32) -> f32 {
    if curve.points.is_empty() { return t; }
    let mut pts = curve.points.clone();
    pts.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap_or(std::cmp::Ordering::Equal));
    if t <= pts[0][0] { return pts[0][1]; }
    for w in pts.windows(2) {
        if t <= w[1][0] {
            let span = (w[1][0] - w[0][0]).max(f32::EPSILON);
            return w[0][1] + (w[1][1] - w[0][1]) * (t - w[0][0]) / span;
        }
    }
    pts[pts.len() - 1][1]
}
/// Sample every curve into one table row per input step.
pub fn curvemapping_to_array(cumap: &CurveMapping, size: usize) -> Vec<Vec<f32>> {
    (0..size).map(|i| {
        let t = if size <= 1 { 0.0 } else { i as f32 / (size - 1) as f32 };
        cumap.curves.iter().map(|c| sample_curve(c, t)).collect()
    }).collect()
}
pub fn curvemapping_float_to_array(cumap: &CurveMapping, size: usize) -> Vec<f32> {
    curvemapping_to_array(cumap, size).into_iter()
        .map(|row| row.first().copied().unwrap_or(0.0)).collect()
}
pub fn curvemapping_color_to_array(cumap: &CurveMapping, size: usize) -> Vec<[f32; 3]> {
    curvemapping_to_array(cumap, size).into_iter().map(|row| {
        [row.first().copied().unwrap_or(0.0),
         row.get(1).copied().unwrap_or(0.0),
         row.get(2).copied().unwrap_or(0.0)]
    }).collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderData { pub resolution_x: i32, pub resolution_y: i32, pub resolution_percentage: i32 }
pub fn render_resolution_x(r: &RenderData) -> i32 {
    (r.resolution_x * r.resolution_percentage.max(0)) / 100 }
pub fn render_resolution_y(r: &RenderData) -> i32 {
    (r.resolution_y * r.resolution_percentage.max(0)) / 100 }

#[derive(Clone, Debug, Default)]
pub struct ImageUser { pub frame_current: i32, pub frame_offset: i32, pub use_auto_refresh: bool }
#[derive(Clone, Debug, Default)]
pub struct BImage { pub filepath: String, pub source: String, pub is_builtin: bool }
/// Frame number for an image user: scene frame plus offset, clamped >= 1.
pub fn image_user_frame_number(iuser: &ImageUser, scene_frame: i32) -> i32 {
    (scene_frame + iuser.frame_offset).max(1)
}
/// Expand a `####`-style frame placeholder in an image path.
pub fn image_user_file_path(image: &BImage, iuser: &ImageUser, scene_frame: i32,
                            base_dir: &str) -> String {
    let frame = image_user_frame_number(iuser, scene_frame);
    let mut path = image.filepath.clone();
    if let Some(at) = path.find('#') {
        let run = path[at..].chars().take_while(|c| *c == '#').count();
        path.replace_range(at..at + run, &format!("{:0width$}", frame, width = run));
    }
    if path.starts_with("//") { format!("{}/{}", base_dir.trim_end_matches('/'), &path[2..]) }
    else { path }
}
pub fn image_is_builtin(image: &BImage, engine_is_preview: bool) -> bool {
    image.is_builtin && !engine_is_preview
}
pub fn render_add_metadata(metadata: &mut Vec<(String, String)>, name: &str, value: &str) {
    if let Some(e) = metadata.iter_mut().find(|e| e.0 == name) { e.1 = value.into(); }
    else { metadata.push((name.into(), value.into())); }
}

/// Row-major 4x4 host matrix to a Cycles-style transform (rows of basis
/// plus translation, transposed from host column-major storage).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Transform { pub basis: [[f32; 3]; 3], pub translation: [f32; 3] }
pub fn get_transform(matrix_col_major: [f32; 16]) -> Transform {
    let m = matrix_col_major;
    Transform {
        basis: [[m[0], m[4], m[8]], [m[1], m[5], m[9]], [m[2], m[6], m[10]]],
        translation: [m[12], m[13], m[14]],
    }
}
pub fn blender_absolute_path(filepath: &str, base_dir: &str) -> String {
    if let Some(rest) = filepath.strip_prefix("//") {
        format!("{}/{}", base_dir.trim_end_matches('/'), rest)
    } else { filepath.to_string() }
}
pub fn get_text_datablock_content(lines: Option<&[String]>) -> String {
    lines.map(|l| l.join("\n")).unwrap_or_default()
}
/// Texture space from mesh bounds: centre and half-extents.
pub fn mesh_texture_space(bounds_min: [f32; 3], bounds_max: [f32; 3])
    -> ([f32; 3], [f32; 3]) {
    let loc = std::array::from_fn(|a| (bounds_min[a] + bounds_max[a]) * 0.5);
    let size = std::array::from_fn(|a| ((bounds_max[a] - bounds_min[a]) * 0.5).max(f32::EPSILON));
    (loc, size)
}
#[derive(Clone, Copy, Debug, Default)]
pub struct MotionSettings { pub use_motion_blur: bool, pub motion_steps: u32,
    pub deformation_steps: u32, pub is_deform_modified: bool }
/// Motion steps actually needed: 1 without blur, else the larger of the
/// object/deformation step counts when deformation is present.
pub fn object_motion_steps(s: &MotionSettings) -> u32 {
    if !s.use_motion_blur { return 1; }
    let deform = if s.is_deform_modified { s.deformation_steps } else { 1 };
    s.motion_steps.max(deform).max(1)
}
pub fn object_use_deform_motion(s: &MotionSettings) -> bool {
    s.use_motion_blur && s.is_deform_modified && s.deformation_steps > 1
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SubdivisionType { #[default] None, Linear, CatmullClark }
pub fn object_subdivision_type(has_modifier: bool, adaptive: bool,
                               catmull_clark: bool) -> SubdivisionType {
    if !has_modifier { SubdivisionType::None }
    else if adaptive || catmull_clark { SubdivisionType::CatmullClark }
    else { SubdivisionType::Linear }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PathRayVisibility { pub camera: bool, pub diffuse: bool, pub glossy: bool,
    pub transmission: bool, pub scatter: bool, pub shadow: bool }
pub fn object_ray_visibility(flags: u32) -> PathRayVisibility {
    PathRayVisibility { camera: flags & 1 != 0, diffuse: flags & 2 != 0,
        glossy: flags & 4 != 0, transmission: flags & 8 != 0,
        scatter: flags & 16 != 0, shadow: flags & 32 != 0 }
}
pub fn object_need_motion_attribute(has_motion: bool, scene_has_motion: bool,
                                    attribute_is_motion: bool) -> bool {
    has_motion && scene_has_motion && attribute_is_motion
}
pub fn region_view3d_navigating_or_transforming(navigating: bool, transforming: bool) -> bool {
    navigating || transforming
}

/// Undirected edge set with normalised endpoint order.
#[derive(Clone, Debug, Default)]
pub struct EdgeMap { edges: BTreeSet<(i32, i32)> }
impl EdgeMap {
    pub fn new() -> Self { Self::default() }
    pub fn clear(&mut self) { self.edges.clear(); }
    fn sorted(mut v0: i32, mut v1: i32) -> (i32, i32) {
        if v0 > v1 { std::mem::swap(&mut v0, &mut v1); } (v0, v1)
    }
    pub fn insert(&mut self, v0: i32, v1: i32) { self.edges.insert(Self::sorted(v0, v1)); }
    pub fn exists(&self, v0: i32, v1: i32) -> bool { self.edges.contains(&Self::sorted(v0, v1)) }
    pub fn len(&self) -> usize { self.edges.len() }
    pub fn is_empty(&self) -> bool { self.edges.is_empty() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn property_round_trip_and_enum_fallback() {
        let mut p = PointerRna::new();
        set_float3(&mut p, "color", [1.0, 0.5, 0.0]);
        set_enum(&mut p, "mode", 7, "SEVEN");
        assert_eq!(get_float3(&p, "color"), [1.0, 0.5, 0.0]);
        assert_eq!(get_enum(&p, "mode", &[1, 2], 1), 1);
        assert_eq!(get_enum_identifier(&p, "mode"), "SEVEN");
        assert!(!get_boolean(&p, "missing"));
    }
    #[test] fn ramp_and_curve_sampling() {
        let ramp = [RampStop { pos: 0.0, color: [0.0; 4] },
                    RampStop { pos: 1.0, color: [1.0; 4] }];
        assert_eq!(colorramp_to_array(&ramp, 3)[1], [0.5; 4]);
        let cumap = CurveMapping { curves: vec![CurveMap {
            points: vec![[0.0, 0.0], [1.0, 2.0]], clip_min: [0.0; 2], clip_max: [1.0; 2] }] };
        assert_eq!(curvemapping_float_to_array(&cumap, 3), vec![0.0, 1.0, 2.0]);
    }
    #[test] fn paths_resolution_edges() {
        let img = BImage { filepath: "//frames/img_####.png".into(), ..Default::default() };
        let iu = ImageUser { frame_offset: 2, ..Default::default() };
        assert_eq!(image_user_file_path(&img, &iu, 10, "/proj"), "/proj/frames/img_0012.png");
        let r = RenderData { resolution_x: 1920, resolution_y: 1080, resolution_percentage: 50 };
        assert_eq!((render_resolution_x(&r), render_resolution_y(&r)), (960, 540));
        let mut e = EdgeMap::new(); e.insert(3, 1);
        assert!(e.exists(1, 3) && e.len() == 1);
    }
}
