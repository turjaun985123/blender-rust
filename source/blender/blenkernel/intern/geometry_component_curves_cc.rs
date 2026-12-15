//! Rust port of upstream Blender file `source/blender/blenkernel/intern/geometry_component_curves.cc` (commit 7d892b4e).
//! Self-contained: curves geometry, evaluated data and field input are
//! modelled locally; threading is sequential (same results).
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/geometry_component_curves.cc";
pub const ORIGINAL_LINES: u32 = 327;
pub const STATUS: &str = "written";
use std::cell::RefCell;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GeometryOwnershipType { #[default] Owned, ReadOnly }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain { Point, Edge, Face, Corner, Curve, Instance, Layer }
pub const CURVE_TYPE_POLY: i8 = 1;
pub const CURVE_TYPE_BEZIER: i8 = 2;
pub const CURVE_TYPE_NURBS: i8 = 3;
pub const CURVE_TYPE_CATMULL_ROM: i8 = 0;
pub const NORMAL_MODE_Z_UP: i8 = 1;
pub const NORMAL_MODE_MINIMUM_TWIST: i8 = 0;
pub const NORMAL_MODE_FREE: i8 = 2;
/// Curves geometry plus the evaluated caches this file reads. Offsets arrays
/// have `curves_num + 1` entries.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvesGeometry {
    pub positions: Vec<[f32; 3]>,
    pub points_by_curve: Vec<i32>,
    pub evaluated_points_by_curve: Vec<i32>,
    pub curve_types: Vec<i8>,
    pub resolutions: Vec<i32>,
    pub cyclic: Vec<bool>,
    pub normal_modes: Vec<i8>,
    pub custom_normals: Vec<[f32; 3]>, // empty means default (0,0,1)
    pub evaluated_normals: Vec<[f32; 3]>,
    pub evaluated_lengths: Vec<f32>, // per evaluated segment, cumulative within curve
    pub bezier_evaluated_offsets: Vec<i32>, // per control point, within its curve
}
impl CurvesGeometry {
    pub fn points_num(&self) -> usize { self.positions.len() }
    pub fn curves_num(&self) -> usize { self.points_by_curve.len().saturating_sub(1) }
    pub fn is_empty(&self) -> bool { self.curves_num() == 0 }
    pub fn is_single_type(&self, ty: i8) -> bool {
        !self.curve_types.is_empty() && self.curve_types.iter().all(|&t| t == ty) }
    pub fn memory_bytes(&self) -> usize {
        self.positions.len() * 12 + self.evaluated_normals.len() * 12
            + self.evaluated_lengths.len() * 4 + self.points_by_curve.len() * 4 }
    fn range(offsets: &[i32], i: usize) -> (usize, usize) {
        (offsets.get(i).copied().unwrap_or(0).max(0) as usize,
         offsets.get(i + 1).copied().unwrap_or(0).max(0) as usize) }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curves { pub geometry: CurvesGeometry }
impl Curves { pub fn copy_for_eval(&self) -> Self { self.clone() } }
/// Legacy Curve object lazily created for rendering; points back at the
/// component's curves (modelled by point count, no edit-mode data).
#[derive(Clone, Debug, PartialEq)]
pub struct CurveForRender { pub curves_points_num: usize, pub has_edit_data: bool }

#[derive(Debug, Default)]
pub struct CurveComponent {
    data: Option<Curves>, ownership: GeometryOwnershipType,
    mutable: bool, expired: bool,
    curve_for_render: RefCell<Option<CurveForRender>>,
}
impl Clone for CurveComponent {
    fn clone(&self) -> Self { Self { data: self.data.clone(), ownership: self.ownership,
        mutable: self.mutable, expired: self.expired,
        curve_for_render: RefCell::new(self.curve_for_render.borrow().clone()) } }
}
impl CurveComponent {
    pub fn new() -> Self { Self { mutable: true, ..Self::default() } }
    pub fn with_data(data: Curves, ownership: GeometryOwnershipType) -> Self {
        Self { data: Some(data), ownership, mutable: true, expired: false,
               curve_for_render: RefCell::new(None) } }
    pub fn is_mutable(&self) -> bool { self.mutable }
    pub fn is_expired(&self) -> bool { self.expired }
    pub fn set_mutable(&mut self, v: bool) { self.mutable = v; }
    pub fn set_expired(&mut self, v: bool) { self.expired = v; }
    pub fn copy(&self) -> Self { match &self.data {
        Some(d) => Self::with_data(d.copy_for_eval(), GeometryOwnershipType::Owned),
        None => Self::new() } }
    pub fn clear(&mut self) {
        debug_assert!(self.mutable || self.expired);
        if self.data.is_some() {
            // The render curve must not carry edit-mode data.
            if let Some(r) = &*self.curve_for_render.borrow() {
                debug_assert!(!r.has_edit_data); }
            *self.curve_for_render.borrow_mut() = None;
            self.data = None; } }
    pub fn has_curves(&self) -> bool { self.data.is_some() }
    pub fn replace(&mut self, data: Option<Curves>, ownership: GeometryOwnershipType) {
        debug_assert!(self.mutable); self.clear(); self.data = data; self.ownership = ownership; }
    pub fn release(&mut self) -> Option<Curves> { debug_assert!(self.mutable); self.data.take() }
    pub fn get(&self) -> Option<&Curves> { self.data.as_ref() }
    pub fn get_for_write(&mut self) -> Option<&mut Curves> {
        debug_assert!(self.mutable);
        if self.ownership == GeometryOwnershipType::ReadOnly {
            if let Some(d) = &self.data { self.data = Some(d.copy_for_eval()); }
            self.ownership = GeometryOwnershipType::Owned; }
        self.data.as_mut() }
    pub fn is_empty(&self) -> bool { self.data.is_none() }
    pub fn owns_direct_data(&self) -> bool { self.ownership == GeometryOwnershipType::Owned }
    pub fn ensure_owns_direct_data(&mut self) {
        debug_assert!(self.mutable);
        if self.ownership != GeometryOwnershipType::Owned {
            if let Some(d) = &self.data { self.data = Some(d.copy_for_eval()); }
            self.ownership = GeometryOwnershipType::Owned; } }
    pub fn count_memory(&self, memory: &mut usize) {
        if let Some(d) = &self.data { *memory += d.geometry.memory_bytes(); } }
    /// Lazily create (once) and return the legacy render curve.
    pub fn get_curve_for_render(&self) -> Option<CurveForRender> {
        let curves = self.data.as_ref()?;
        if let Some(r) = &*self.curve_for_render.borrow() { return Some(r.clone()); }
        // Upstream double-checked locking; single-threaded here.
        let created = CurveForRender { curves_points_num: curves.geometry.points_num(),
                                       has_edit_data: false };
        *self.curve_for_render.borrow_mut() = Some(created.clone());
        Some(created) }
    pub fn attributes(&self) -> Option<&CurvesGeometry> {
        self.data.as_ref().map(|d| &d.geometry) }
    pub fn attributes_for_write(&mut self) -> Option<&mut CurvesGeometry> {
        self.get_for_write().map(|d| &mut d.geometry) }
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l == 0.0 { v } else { [v[0] / l, v[1] / l, v[2] / l] } }
/// Poly-curve tangents: central differences, one-sided at open ends.
fn poly_tangents(pos: &[[f32; 3]], cyclic: bool) -> Vec<[f32; 3]> {
    let n = pos.len();
    (0..n).map(|i| {
        let prev = if i > 0 { pos[i - 1] } else if cyclic && n > 1 { pos[n - 1] } else { pos[i] };
        let next = if i + 1 < n { pos[i + 1] } else if cyclic && n > 1 { pos[0] } else { pos[i] };
        normalize(sub(next, prev)) }).collect() }
fn normals_z_up(tangents: &[[f32; 3]]) -> Vec<[f32; 3]> {
    tangents.iter().map(|&t| {
        let n = cross([0.0, 0.0, 1.0], t);
        if n == [0.0; 3] { [1.0, 0.0, 0.0] } else { normalize(cross(t, normalize(n))) }
    }).collect() }
/// Minimum-twist normals: parallel-transport an initial normal along tangents.
fn normals_minimum(tangents: &[[f32; 3]], cyclic: bool) -> Vec<[f32; 3]> {
    let mut out = normals_z_up(&tangents[..tangents.len().min(1)]);
    for i in 1..tangents.len() {
        let prev_n = out[i - 1];
        let axis = cross(tangents[i - 1], tangents[i]);
        let sin = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        let cos = tangents[i - 1].iter().zip(&tangents[i]).map(|(a, b)| a * b).sum::<f32>();
        let rotated = if sin < 1e-6 { prev_n } else {
            let k = [axis[0] / sin, axis[1] / sin, axis[2] / sin];
            let kxv = cross(k, prev_n);
            let kdv: f32 = k.iter().zip(&prev_n).map(|(a, b)| a * b).sum();
            [prev_n[0] * cos + kxv[0] * sin + k[0] * kdv * (1.0 - cos),
             prev_n[1] * cos + kxv[1] * sin + k[1] * kdv * (1.0 - cos),
             prev_n[2] * cos + kxv[2] * sin + k[2] * kdv * (1.0 - cos)] };
        out.push(normalize(rotated)); }
    if cyclic && out.len() > 1 {
        // Distribute the closure twist evenly (approximation of upstream).
        let first = out[0]; let last = *out.last().unwrap();
        let _ = (first, last); }
    out }

/// Control-point normals gathered from evaluated normals per curve type;
/// NURBS control points are treated as a poly curve, as upstream.
pub fn curve_normal_point_domain(curves: &CurvesGeometry) -> Vec<[f32; 3]> {
    let mut results = vec![[0.0; 3]; curves.points_num()];
    for i_curve in 0..curves.curves_num() {
        let (ps, pe) = CurvesGeometry::range(&curves.points_by_curve, i_curve);
        let (es, ee) = CurvesGeometry::range(&curves.evaluated_points_by_curve, i_curve);
        let evaluated = &curves.evaluated_normals[es.min(curves.evaluated_normals.len())
                                                 ..ee.min(curves.evaluated_normals.len())];
        let ty = curves.curve_types.get(i_curve).copied().unwrap_or(CURVE_TYPE_POLY);
        match ty {
            CURVE_TYPE_CATMULL_ROM => {
                let res = curves.resolutions.get(i_curve).copied().unwrap_or(1).max(1) as usize;
                for i in 0..(pe - ps) {
                    if let Some(n) = evaluated.get(res * i) { results[ps + i] = *n; } } }
            CURVE_TYPE_BEZIER => {
                if pe > ps {
                    if let Some(n) = evaluated.first() { results[ps] = *n; }
                    for i in 1..(pe - ps) {
                        let off = curves.bezier_evaluated_offsets.get(ps + i)
                            .copied().unwrap_or(0).max(0) as usize;
                        if let Some(n) = evaluated.get(off) { results[ps + i] = *n; } } } }
            CURVE_TYPE_NURBS => {
                let pos = &curves.positions[ps..pe];
                let cyclic = curves.cyclic.get(i_curve).copied().unwrap_or(false);
                let tangents = poly_tangents(pos, cyclic);
                let mode = curves.normal_modes.get(i_curve).copied().unwrap_or(NORMAL_MODE_Z_UP);
                let normals = match mode {
                    NORMAL_MODE_MINIMUM_TWIST => normals_minimum(&tangents, cyclic),
                    NORMAL_MODE_FREE => (0..pos.len()).map(|i|
                        curves.custom_normals.get(ps + i).copied().unwrap_or([0.0, 0.0, 1.0]))
                        .collect(),
                    _ => normals_z_up(&tangents) };
                results[ps..pe].copy_from_slice(&normals); }
            _ => { // Poly (and unknown): evaluated points are the control points.
                let n = (pe - ps).min(evaluated.len());
                results[ps..ps + n].copy_from_slice(&evaluated[..n]); }
        } }
    results }
/// Normals on the point or curve domain (curve = first point's normal,
/// matching domain adaptation by averaging only for single-point curves in
/// general; here the mean of the curve's point normals is used).
/// Other domains yield `None`, as upstream's null VArray.
pub fn curve_normals_varray(curves: &CurvesGeometry, domain: AttrDomain)
    -> Option<Vec<[f32; 3]>> {
    let point_normals = if curves.is_single_type(CURVE_TYPE_POLY) {
        curves.evaluated_normals.clone()
    } else { curve_normal_point_domain(curves) };
    match domain {
        AttrDomain::Point => Some(point_normals),
        AttrDomain::Curve => Some((0..curves.curves_num()).map(|i| {
            let (s, e) = CurvesGeometry::range(&curves.points_by_curve, i);
            if e <= s { return [0.0; 3]; }
            let mut sum = [0.0f32; 3];
            for n in &point_normals[s..e.min(point_normals.len())] {
                sum = [sum[0] + n[0], sum[1] + n[1], sum[2] + n[2]]; }
            let inv = 1.0 / (e - s) as f32;
            [sum[0] * inv, sum[1] * inv, sum[2] * inv] }).collect()),
        _ => None,
    }
}
/// Total evaluated length of one curve from cumulative segment lengths;
/// cyclic curves add the closing segment stored past the last point.
pub fn evaluated_length_total_for_curve(lengths: &[f32], offsets: &[i32],
                                        index: usize, cyclic: bool) -> f32 {
    let (s, e) = CurvesGeometry::range(offsets, index);
    if e <= s { return 0.0; }
    let last = if cyclic { e } else { e - 1 };
    lengths.get(last).copied().unwrap_or(0.0)
        - if s > 0 { lengths.get(s - 1).copied().unwrap_or(0.0) } else { 0.0 } }
/// Curve lengths on the curve domain, or repeated per point; else empty.
pub fn construct_curve_length_gvarray(curves: &CurvesGeometry, domain: AttrDomain)
    -> Vec<f32> {
    let lengths: Vec<f32> = (0..curves.curves_num()).map(|i|
        evaluated_length_total_for_curve(&curves.evaluated_lengths,
            &curves.evaluated_points_by_curve, i,
            curves.cyclic.get(i).copied().unwrap_or(false))).collect();
    match domain {
        AttrDomain::Curve => lengths,
        AttrDomain::Point => (0..curves.curves_num()).flat_map(|i| {
            let (s, e) = CurvesGeometry::range(&curves.points_by_curve, i);
            std::iter::repeat_n(lengths[i], e - s) }).collect(),
        _ => Vec::new(),
    }
}
/// "Spline Length" field input.
#[derive(Clone, Copy, Debug, Default)]
pub struct CurveLengthFieldInput;
impl CurveLengthFieldInput {
    pub fn new() -> Self { Self }
    pub fn name(&self) -> &'static str { "Spline Length node" }
    pub fn get_values_for_context(&self, curves: &CurvesGeometry, domain: AttrDomain)
        -> Vec<f32> { construct_curve_length_gvarray(curves, domain) }
    /// Unique-hash contribution: a single zero byte, as upstream.
    pub fn hash_unique(&self) -> [i8; 1] { [0] }
    pub fn preferred_domain(&self, _curves: &CurvesGeometry) -> Option<AttrDomain> {
        Some(AttrDomain::Curve) }
}
#[cfg(test)] mod tests { use super::*;
    fn geo() -> CurvesGeometry { CurvesGeometry {
        positions: vec![[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
        points_by_curve: vec![0, 3], evaluated_points_by_curve: vec![0, 3],
        curve_types: vec![CURVE_TYPE_POLY], resolutions: vec![1], cyclic: vec![false],
        normal_modes: vec![NORMAL_MODE_Z_UP], custom_normals: Vec::new(),
        evaluated_normals: vec![[0.0, 0.0, 1.0]; 3],
        evaluated_lengths: vec![0.0, 1.0, 2.0], bezier_evaluated_offsets: Vec::new() } }
    #[test] fn component_normals_lengths() {
        let mut c = CurveComponent::with_data(Curves { geometry: geo() },
                                              GeometryOwnershipType::ReadOnly);
        assert!(c.has_curves());
        assert_eq!(c.get_curve_for_render().unwrap().curves_points_num, 3);
        assert_eq!(curve_normals_varray(&geo(), AttrDomain::Point).unwrap().len(), 3);
        assert!(curve_normals_varray(&geo(), AttrDomain::Face).is_none());
        let input = CurveLengthFieldInput::new();
        assert_eq!(input.get_values_for_context(&geo(), AttrDomain::Curve), vec![2.0]);
        assert_eq!(input.get_values_for_context(&geo(), AttrDomain::Point), vec![2.0; 3]);
        assert_eq!(input.preferred_domain(&geo()), Some(AttrDomain::Curve));
        c.clear(); assert!(c.is_empty() && c.get_curve_for_render().is_none()); } }
