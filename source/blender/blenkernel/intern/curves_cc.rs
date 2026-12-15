//! Curves ID datablock: parameters, surface transforms, edit hints,
//! modifier-evaluation mode logic, material remap, batch-cache hooks.
//! Omissions (written-partial): Main/ID allocation & library linking,
//! blend IO, depsgraph/modifier execution (mode selection modelled),
//! geometry-set/bundle storage (surface bundle as a plain map),
//! field evaluation for normals (tangent-derived approximation).
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curves.cc";
pub const ORIGINAL_LINES: u32 = 423;
pub const STATUS: &str = "written-partial";

use std::collections::BTreeMap;

pub const ATTR_POSITION: &str = "position";
pub const ID_TYPE_NAME: &str = "Curves";
pub const ID_TYPE_NAME_PLURAL: &str = "hair_curves";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32;3]);
impl Vec3 {
    pub fn new(x:f32,y:f32,z:f32)->Self{Self([x,y,z])}
    pub fn sub(self,o:Self)->Self{Self([self.0[0]-o.0[0],self.0[1]-o.0[1],self.0[2]-o.0[2]])}
    pub fn scale(self,s:f32)->Self{Self([self.0[0]*s,self.0[1]*s,self.0[2]*s])}
    pub fn dot(self,o:Self)->f32{self.0[0]*o.0[0]+self.0[1]*o.0[1]+self.0[2]*o.0[2]}
    pub fn cross(self,o:Self)->Self{Self([self.0[1]*o.0[2]-self.0[2]*o.0[1],
        self.0[2]*o.0[0]-self.0[0]*o.0[2],self.0[0]*o.0[1]-self.0[1]*o.0[0]])}
    pub fn len(self)->f32{self.dot(self).sqrt()}
    pub fn normalized(self)->Self{let l=self.len(); if l>1e-12 {self.scale(1.0/l)} else {Self::default()}}
}

/// Row-major 4x4 matrix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4(pub [[f32;4];4]);
impl Mat4 {
    pub fn identity() -> Self {
        Self([[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]])
    }
    pub fn translation(t: Vec3) -> Self {
        let mut m = Self::identity();
        m.0[0][3]=t.0[0]; m.0[1][3]=t.0[1]; m.0[2][3]=t.0[2]; m
    }
    pub fn scale(s: Vec3) -> Self {
        Self([[s.0[0],0.0,0.0,0.0],[0.0,s.0[1],0.0,0.0],[0.0,0.0,s.0[2],0.0],[0.0,0.0,0.0,1.0]])
    }
    pub fn mul(&self, o: &Self) -> Self {
        let mut out = [[0.0;4];4];
        for i in 0..4 { for j in 0..4 {
            out[i][j] = (0..4).map(|k| self.0[i][k]*o.0[k][j]).sum();
        }}
        Self(out)
    }
    pub fn transpose(&self) -> Self {
        let mut out = [[0.0;4];4];
        for i in 0..4 { for j in 0..4 { out[i][j] = self.0[j][i]; } }
        Self(out)
    }
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        Vec3::new(
            self.0[0][0]*p.0[0]+self.0[0][1]*p.0[1]+self.0[0][2]*p.0[2]+self.0[0][3],
            self.0[1][0]*p.0[0]+self.0[1][1]*p.0[1]+self.0[1][2]*p.0[2]+self.0[1][3],
            self.0[2][0]*p.0[0]+self.0[2][1]*p.0[1]+self.0[2][2]*p.0[2]+self.0[2][3])
    }
    pub fn transform_direction(&self, p: Vec3) -> Vec3 {
        Vec3::new(
            self.0[0][0]*p.0[0]+self.0[0][1]*p.0[1]+self.0[0][2]*p.0[2],
            self.0[1][0]*p.0[0]+self.0[1][1]*p.0[1]+self.0[1][2]*p.0[2],
            self.0[2][0]*p.0[0]+self.0[2][1]*p.0[1]+self.0[2][2]*p.0[2])
    }
    /// General inverse via Gauss-Jordan; identity if singular.
    pub fn invert(&self) -> Self {
        let mut a = self.0;
        let mut inv = Self::identity().0;
        for col in 0..4 {
            // Pivot.
            let pivot = (col..4).max_by(|&r1,&r2|
                a[r1][col].abs().partial_cmp(&a[r2][col].abs()).unwrap()).unwrap();
            if a[pivot][col].abs() < 1e-12 { return Self::identity(); }
            a.swap(col, pivot); inv.swap(col, pivot);
            let d = a[col][col];
            for j in 0..4 { a[col][j] /= d; inv[col][j] /= d; }
            for row in 0..4 {
                if row == col { continue; }
                let f = a[row][col];
                if f != 0.0 {
                    for j in 0..4 { a[row][j] -= f*a[col][j]; inv[row][j] -= f*inv[col][j]; }
                }
            }
        }
        Self(inv)
    }
}
impl Default for Mat4 { fn default() -> Self { Self::identity() } }

/// Geometry payload stand-in (points/curves + material indices).
#[derive(Clone, Debug, Default)]
pub struct CurvesGeometryData {
    pub positions: Vec<Vec3>,
    pub offsets: Vec<usize>,
    pub curve_types: Vec<i8>,
    pub material_index: Vec<i32>,
}
impl CurvesGeometryData {
    pub fn new(points: usize, curves: usize) -> Self {
        let mut offsets = vec![0; curves+1];
        if curves > 0 { offsets[curves] = points; }
        Self { positions: vec![Vec3::default(); points], offsets,
               curve_types: vec![0; curves], material_index: vec![0; curves] }
    }
    pub fn points_num(&self) -> usize { self.positions.len() }
    pub fn curves_num(&self) -> usize { self.curve_types.len() }
}

#[derive(Clone, Debug, Default)]
pub struct Curves {
    pub name: String,
    pub geometry: CurvesGeometryData,
    pub materials: Vec<Option<String>>, // material slot names (ID refs)
    pub surface: Option<String>,        // surface object name (ID ref)
    pub surface_uv_map: Option<String>,
    pub flag: i32,
    pub symmetry: i32,
    pub selection_domain: i32,
    pub surface_collision_distance: f32,
    pub attributes_active_index: i32,
    pub batch_cache_present: bool,
    pub is_nomain: bool,
}
impl Curves {
    pub fn add(name: &str) -> Self {
        Self { name: name.to_string(), ..Default::default() }
    }
    pub fn totcol(&self) -> usize { self.materials.len() }
    /// ID references visited by foreach_id: materials (user) + surface (nop).
    pub fn foreach_id(&self) -> Vec<(String, &'static str)> {
        let mut out: Vec<_> = self.materials.iter().flatten()
            .map(|m| (m.clone(), "user")).collect();
        if let Some(s) = &self.surface { out.push((s.clone(), "nop")); }
        out
    }
    pub fn copy_data(&self) -> Self {
        let mut copy = self.clone();
        copy.batch_cache_present = false;
        copy
    }
    pub fn copy_for_eval(&self) -> Self { self.copy_data() }
    pub fn free_data(&mut self) {
        self.geometry = CurvesGeometryData::default();
        self.materials.clear();
        self.surface_uv_map = None;
        self.batch_cache_present = false;
    }
    pub fn batch_cache_dirty_tag(&self, mode: i32, cb: Option<&dyn Fn(&Curves, i32)>) {
        if self.batch_cache_present {
            if let Some(cb) = cb { cb(self, mode); }
        }
    }
    pub fn batch_cache_free(&mut self, cb: Option<&dyn Fn(&Curves)>) {
        if self.batch_cache_present {
            if let Some(cb) = cb { cb(self); }
            self.batch_cache_present = false;
        }
    }
}

pub fn curves_attribute_required(name: &str) -> bool { name == ATTR_POSITION }

/// Remap material_index values through `remap` (out-of-range -> unchanged
/// clamped to last slot behaviour is caller-defined; here values >= remap
/// length are left as-is, matching index-remap helper semantics for
/// already-valid indices).
pub fn curves_material_remap(curves: &mut Curves, remap: &[u32]) {
    for idx in &mut curves.geometry.material_index {
        if *idx >= 0 && (*idx as usize) < remap.len() {
            *idx = remap[*idx as usize] as i32;
        }
    }
}

pub fn curves_new_nomain(points_num: usize, curves_num: usize) -> Curves {
    let mut c = Curves::default();
    c.is_nomain = true;
    c.geometry = CurvesGeometryData::new(points_num, curves_num);
    c
}
pub fn curves_new_nomain_single(points_num: usize, curve_type: i8) -> Curves {
    let mut c = curves_new_nomain(points_num, 1);
    c.geometry.offsets = vec![0, points_num];
    c.geometry.curve_types = vec![curve_type];
    c
}
pub fn curves_new_nomain_from_geometry(geometry: CurvesGeometryData) -> Curves {
    let mut c = Curves::default();
    c.is_nomain = true;
    c.geometry = geometry;
    c
}
/// Copy parameters (not geometry) from src to dst.
pub fn curves_copy_parameters(src: &Curves, dst: &mut Curves) {
    dst.flag = src.flag;
    dst.materials = src.materials.clone();
    dst.symmetry = src.symmetry;
    dst.selection_domain = src.selection_domain;
    dst.surface = src.surface.clone();
    dst.surface_uv_map = src.surface_uv_map.clone();
    dst.surface_collision_distance = src.surface_collision_distance;
}

/// Surface info stored into the geometry bundle; no-op without both
/// surface object and UV map name.
pub fn curves_store_surface_in_geometry_bundle(
    curves: &Curves, evaluated_surface: Option<&str>,
    bundle: &mut BTreeMap<String, String>) {
    let (Some(_surface), Some(uv_map)) = (&curves.surface, &curves.surface_uv_map) else {
        return;
    };
    if let Some(eval) = evaluated_surface {
        bundle.insert("surface_object".to_string(), eval.to_string());
    }
    bundle.insert("surface_uv_map_name".to_string(), uv_map.clone());
}

#[derive(Clone, Copy, Debug)]
pub struct CurvesSurfaceTransforms {
    pub curves_to_world: Mat4,
    pub world_to_curves: Mat4,
    pub surface_to_world: Mat4,
    pub world_to_surface: Mat4,
    pub surface_to_curves: Mat4,
    pub curves_to_surface: Mat4,
    pub surface_to_curves_normal: Mat4,
    pub has_surface: bool,
}
impl CurvesSurfaceTransforms {
    pub fn new(curves_to_world: Mat4, surface_to_world: Option<Mat4>) -> Self {
        let world_to_curves = curves_to_world.invert();
        match surface_to_world {
            Some(s2w) => {
                let world_to_surface = s2w.invert();
                let surface_to_curves = world_to_curves.mul(&s2w);
                let curves_to_surface = world_to_surface.mul(&curves_to_world);
                let surface_to_curves_normal = surface_to_curves.invert().transpose();
                Self { curves_to_world, world_to_curves, surface_to_world: s2w,
                       world_to_surface, surface_to_curves, curves_to_surface,
                       surface_to_curves_normal, has_surface: true }
            }
            None => Self { curves_to_world, world_to_curves,
                           surface_to_world: Mat4::identity(),
                           world_to_surface: Mat4::identity(),
                           surface_to_curves: Mat4::identity(),
                           curves_to_surface: Mat4::identity(),
                           surface_to_curves_normal: Mat4::identity(),
                           has_surface: false },
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct CurvesEditHints {
    pub original_points_num: usize,
    pub positions_data: Option<Vec<Vec3>>,
    pub deform_mats: Option<Vec<Mat4>>,
}
impl CurvesEditHints {
    pub fn new(original: &Curves) -> Self {
        Self { original_points_num: original.geometry.points_num(), ..Default::default() }
    }
    pub fn is_valid(&self) -> bool {
        if let Some(p) = &self.positions_data {
            if p.len() != self.original_points_num { return false; }
        }
        if let Some(d) = &self.deform_mats {
            if d.len() != self.original_points_num { return false; }
        }
        true
    }
    pub fn positions(&self) -> Option<&[Vec3]> {
        self.positions_data.as_deref()
            .map(|p| &p[..self.original_points_num.min(p.len())])
    }
    pub fn positions_for_write(&mut self) -> Option<&mut [Vec3]> {
        let n = self.original_points_num;
        self.positions_data.as_mut().map(|p| {
            let len = n.min(p.len());
            &mut p[..len]
        })
    }
}

// Modifier evaluation mode selection.
pub const MODIFIER_MODE_REALTIME: i32 = 1;
pub const MODIFIER_MODE_RENDER: i32 = 2;
pub const MODIFIER_MODE_EDITMODE: i32 = 4;
pub const MOD_APPLY_USECACHE: i32 = 1;
pub const MOD_APPLY_RENDER: i32 = 2;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModifierEvalPlan { pub required_mode: i32, pub apply_flag: i32, pub use_render: bool }
pub fn curves_evaluate_modifiers_plan(render: bool, editmode: bool) -> ModifierEvalPlan {
    let mut required_mode = if render { MODIFIER_MODE_RENDER } else { MODIFIER_MODE_REALTIME };
    if editmode { required_mode |= MODIFIER_MODE_EDITMODE; }
    ModifierEvalPlan {
        required_mode,
        apply_flag: if render { MOD_APPLY_RENDER } else { MOD_APPLY_USECACHE },
        use_render: render,
    }
}
pub fn modifier_is_enabled(modifier_mode: i32, required_mode: i32) -> bool {
    // Enabled when it supports the required realtime/render bit and, if
    // editmode is required, the editmode bit.
    let base = required_mode & (MODIFIER_MODE_REALTIME|MODIFIER_MODE_RENDER);
    if modifier_mode & base == 0 { return false; }
    if required_mode & MODIFIER_MODE_EDITMODE != 0
        && modifier_mode & MODIFIER_MODE_EDITMODE == 0 { return false; }
    true
}
pub const OB_MODE_EDIT: i32 = 1;
pub const OB_MODE_SCULPT_CURVES: i32 = 2;
pub fn edit_hints_needed(object_mode: i32) -> bool {
    object_mode == OB_MODE_EDIT || object_mode == OB_MODE_SCULPT_CURVES
}

/// Point-domain normals from positions/offsets (field-evaluator stand-in):
/// normal perpendicular to the local tangent, parallel-transported.
pub fn curves_normals_point_domain_calc(geometry: &CurvesGeometryData) -> Vec<Vec3> {
    let mut normals = vec![Vec3::default(); geometry.points_num()];
    let curves = geometry.curves_num();
    for ci in 0..curves {
        let (a,b) = (geometry.offsets[ci], geometry.offsets[ci+1]);
        if a >= b { continue; }
        let mut normal = Vec3::new(0.0,0.0,1.0);
        for i in a..b {
            let prev = if i==a { geometry.positions[a] } else { geometry.positions[i-1] };
            let next = if i+1>=b { geometry.positions[b-1] } else { geometry.positions[i+1] };
            let tangent = next.sub(prev).normalized();
            if tangent.len() == 0.0 { normals[i] = normal; continue; }
            let projected = normal.sub(tangent.scale(normal.dot(tangent)));
            normal = if projected.len() < 1e-12 {
                arbitrary_normal(tangent)
            } else { projected.normalized() };
            normals[i] = normal;
        }
    }
    normals
}
fn arbitrary_normal(tangent: Vec3) -> Vec3 {
    let axes = [Vec3::new(0.0,0.0,1.0), Vec3::new(0.0,1.0,0.0), Vec3::new(1.0,0.0,0.0)];
    let a = axes.iter().copied()
        .min_by(|a,b| a.dot(tangent).abs().partial_cmp(&b.dot(tangent).abs()).unwrap()).unwrap();
    a.sub(tangent.scale(a.dot(tangent))).normalized()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_and_required() {
        let c = Curves::add("Hair");
        assert_eq!(c.name, "Hair");
        assert!(curves_attribute_required("position"));
        assert!(!curves_attribute_required("radius"));
    }
    #[test]
    fn copy_parameters_and_foreach_id() {
        let mut src = Curves::add("A");
        src.materials = vec![Some("Mat".into()), None];
        src.surface = Some("Head".into());
        src.surface_uv_map = Some("UVMap".into());
        src.symmetry = 3;
        let mut dst = Curves::add("B");
        curves_copy_parameters(&src, &mut dst);
        assert_eq!(dst.materials.len(), 2);
        assert_eq!(dst.symmetry, 3);
        assert_eq!(dst.foreach_id(),
                   vec![("Mat".to_string(),"user"), ("Head".to_string(),"nop")]);
    }
    #[test]
    fn material_remap() {
        let mut c = curves_new_nomain(0, 3);
        c.geometry.material_index = vec![0,1,2];
        curves_material_remap(&mut c, &[2,0,1]);
        assert_eq!(c.geometry.material_index, vec![2,0,1]);
    }
    #[test]
    fn nomain_single() {
        let c = curves_new_nomain_single(5, 2);
        assert!(c.is_nomain);
        assert_eq!(c.geometry.offsets, vec![0,5]);
        assert_eq!(c.geometry.curve_types, vec![2]);
    }
    #[test]
    fn surface_bundle_requires_both() {
        let mut c = Curves::add("A");
        let mut bundle = BTreeMap::new();
        curves_store_surface_in_geometry_bundle(&c, Some("HeadEval"), &mut bundle);
        assert!(bundle.is_empty());
        c.surface = Some("Head".into());
        curves_store_surface_in_geometry_bundle(&c, Some("HeadEval"), &mut bundle);
        assert!(bundle.is_empty());
        c.surface_uv_map = Some("UVMap".into());
        curves_store_surface_in_geometry_bundle(&c, Some("HeadEval"), &mut bundle);
        assert_eq!(bundle["surface_object"], "HeadEval");
        assert_eq!(bundle["surface_uv_map_name"], "UVMap");
    }
    #[test]
    fn surface_transforms_roundtrip() {
        let curves_to_world = Mat4::translation(Vec3::new(1.0,2.0,3.0));
        let surface_to_world = Mat4::translation(Vec3::new(0.0,0.0,1.0))
            .mul(&Mat4::scale(Vec3::new(2.0,2.0,2.0)));
        let t = CurvesSurfaceTransforms::new(curves_to_world, Some(surface_to_world));
        let p = Vec3::new(0.5,0.25,0.0);
        let in_curves = t.surface_to_curves.transform_point(p);
        let back = t.curves_to_surface.transform_point(in_curves);
        for a in 0..3 { assert!((back.0[a]-p.0[a]).abs() < 1e-6); }
        let no_surface = CurvesSurfaceTransforms::new(curves_to_world, None);
        assert!(!no_surface.has_surface);
    }
    #[test]
    fn edit_hints_validity() {
        let c = curves_new_nomain(3, 1);
        let mut hints = CurvesEditHints::new(&c);
        assert!(hints.is_valid());
        hints.positions_data = Some(vec![Vec3::default(); 2]);
        assert!(!hints.is_valid());
        hints.positions_data = Some(vec![Vec3::default(); 3]);
        assert!(hints.is_valid());
        assert_eq!(hints.positions().unwrap().len(), 3);
    }
    #[test]
    fn modifier_plan() {
        let plan = curves_evaluate_modifiers_plan(true, true);
        assert_eq!(plan.required_mode, MODIFIER_MODE_RENDER|MODIFIER_MODE_EDITMODE);
        assert_eq!(plan.apply_flag, MOD_APPLY_RENDER);
        assert!(modifier_is_enabled(MODIFIER_MODE_RENDER|MODIFIER_MODE_EDITMODE, plan.required_mode));
        assert!(!modifier_is_enabled(MODIFIER_MODE_REALTIME|MODIFIER_MODE_EDITMODE, plan.required_mode));
        assert!(edit_hints_needed(OB_MODE_SCULPT_CURVES));
        assert!(!edit_hints_needed(0));
    }
    #[test]
    fn normals_perpendicular() {
        let mut c = curves_new_nomain_single(3, 1);
        c.geometry.positions = vec![Vec3::default(), Vec3::new(1.0,0.0,0.0), Vec3::new(2.0,0.0,0.0)];
        let normals = curves_normals_point_domain_calc(&c.geometry);
        assert_eq!(normals.len(), 3);
        for n in normals { assert!(n.dot(Vec3::new(1.0,0.0,0.0)).abs() < 1e-6); }
    }
}
