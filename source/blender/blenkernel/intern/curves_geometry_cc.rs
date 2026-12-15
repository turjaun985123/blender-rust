// CurvesGeometry: storage, evaluation (poly/Catmull-Rom/Bezier/NURBS),
// tangents/normals/lengths, selection copy/remove/reverse, domain adaption.
// Omissions (written-partial): attribute storage/CustomData/vertex groups
// (only named builtin arrays modelled), implicit sharing & runtime caches
// (evaluation recomputes), blend IO, threading, exact cyclic Bezier-knot
// multiplicity placement, minimum-twist normal exactness (parallel-transport
// approximation), surface UV / deform verts beyond storage.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curves_geometry.cc";
pub const ORIGINAL_LINES: u32 = 2105;
pub const STATUS: &str = "written-partial";

use std::collections::BTreeMap;
use std::ops::Range;

pub const CURVE_TYPE_CATMULL_ROM: i8 = 0;
pub const CURVE_TYPE_POLY: i8 = 1;
pub const CURVE_TYPE_BEZIER: i8 = 2;
pub const CURVE_TYPE_NURBS: i8 = 3;
pub const CURVE_TYPES_NUM: usize = 4;
pub const NURBS_KNOT_MODE_NORMAL: i8 = 0;
pub const NURBS_KNOT_MODE_ENDPOINT: i8 = 1;
pub const NURBS_KNOT_MODE_BEZIER: i8 = 2;
pub const NURBS_KNOT_MODE_ENDPOINT_BEZIER: i8 = 3;
pub const NURBS_KNOT_MODE_CUSTOM: i8 = 4;
pub const NORMAL_MODE_MINIMUM_TWIST: i8 = 0;
pub const NORMAL_MODE_Z_UP: i8 = 1;
pub const NORMAL_MODE_FREE: i8 = 2;
pub const BEZIER_HANDLE_FREE: i8 = 0;
pub const BEZIER_HANDLE_VECTOR: i8 = 1;
pub const BEZIER_HANDLE_ALIGN: i8 = 2;
pub const BEZIER_HANDLE_AUTO: i8 = 3;
pub const BEZIER_HANDLE_AUTO_ANIM: i8 = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self([x,y,z]) }
    pub fn add(self,o:Self)->Self{Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]])}
    pub fn sub(self,o:Self)->Self{Self([self.0[0]-o.0[0],self.0[1]-o.0[1],self.0[2]-o.0[2]])}
    pub fn scale(self,s:f32)->Self{Self([self.0[0]*s,self.0[1]*s,self.0[2]*s])}
    pub fn dot(self,o:Self)->f32{self.0[0]*o.0[0]+self.0[1]*o.0[1]+self.0[2]*o.0[2]}
    pub fn cross(self,o:Self)->Self{Self([self.0[1]*o.0[2]-self.0[2]*o.0[1],
        self.0[2]*o.0[0]-self.0[0]*o.0[2],self.0[0]*o.0[1]-self.0[1]*o.0[0]])}
    pub fn len(self)->f32{self.dot(self).sqrt()}
    pub fn normalized(self)->Self{let l=self.len(); if l>1e-12 {self.scale(1.0/l)} else {Self::default()}}
    pub fn lerp(self,o:Self,t:f32)->Self{self.add(o.sub(self).scale(t))}
    pub fn is_zero(self)->bool{self.len()<=1e-12}
}

pub fn segments_num(points: usize, cyclic: bool) -> usize {
    if points==0 {0} else if cyclic {points} else {points-1}
}
pub fn is_valid_curve_type(t: i8) -> bool { (0..=3).contains(&t) }
pub fn sanitize_curve_types(types: &mut [i8]) {
    for t in types { if !is_valid_curve_type(*t) { *t = CURVE_TYPE_CATMULL_ROM; } }
}
pub fn calculate_type_counts(types: &[i8]) -> [usize; CURVE_TYPES_NUM] {
    let mut counts = [0; CURVE_TYPES_NUM];
    for t in types { if is_valid_curve_type(*t) { counts[*t as usize] += 1; } }
    counts
}

// ---------- NURBS knots / basis ----------
pub fn knots_num(points: usize, order: i8, cyclic: bool) -> usize {
    let order = order.max(1) as usize;
    points + order + if cyclic { order - 1 } else { 0 }
}
pub fn calculate_multiplicity_sequence(knots: &[f32]) -> Vec<i32> {
    let mut out: Vec<i32> = Vec::new();
    let mut prev: Option<f32> = None;
    for k in knots {
        if prev == Some(*k) { *out.last_mut().unwrap() += 1; }
        else { out.push(1); prev = Some(*k); }
    }
    out
}
fn expand_multiplicities(mult: &[usize]) -> Vec<f32> {
    let mut out = Vec::new();
    for (i,&m) in mult.iter().enumerate() { for _ in 0..m { out.push(i as f32); } }
    out
}
pub fn calculate_knots(points: usize, mode: i8, order: i8, cyclic: bool) -> Vec<f32> {
    let order = order.max(1) as usize;
    let degree = order - 1;
    let total = knots_num(points, order as i8, cyclic);
    match mode {
        NURBS_KNOT_MODE_ENDPOINT if !cyclic => {
            let mut knots = vec![0.0; order];
            let inner = points.saturating_sub(order);
            for i in 1..=inner { knots.push(i as f32); }
            for _ in 0..order { knots.push((inner+1) as f32); }
            knots.truncate(total); knots
        }
        NURBS_KNOT_MODE_ENDPOINT_BEZIER if !cyclic && degree > 0 => {
            let segments = (points.saturating_sub(1) + degree - 1) / degree;
            let mut mult = vec![degree; segments + 1];
            mult[0] = order;
            let used: usize = mult.iter().sum();
            // Last multiplicity absorbs the remainder (uneven point counts).
            mult[segments] = total.saturating_sub(used - degree);
            expand_multiplicities(&mult)
        }
        NURBS_KNOT_MODE_BEZIER if !cyclic && degree > 0 => {
            // Offset Bezier knots: first multiplicity 2 (order-2 clamped part
            // is outside the domain), interior degree, last absorbs rest.
            let mut mult = vec![2usize];
            while mult.iter().sum::<usize>() + degree < total { mult.push(degree); }
            let used: usize = mult.iter().sum();
            mult.push(total - used);
            expand_multiplicities(&mult)
        }
        _ => (0..total).map(|i| i as f32).collect(), // normal / cyclic: uniform
    }
}
/// Distinct knot spans inside the valid domain [knots[degree], knots[points]].
fn knot_spans(knots: &[f32], points: usize, order: usize) -> Vec<(f32,f32)> {
    if order == 0 || knots.len() < points + 1 { return Vec::new(); }
    let degree = order - 1;
    let lo = knots[degree.min(knots.len()-1)];
    let hi = knots[points.min(knots.len()-1)];
    let mut vals: Vec<f32> = knots.iter().copied().filter(|k| *k >= lo && *k <= hi).collect();
    vals.sort_by(|a,b| a.partial_cmp(b).unwrap());
    vals.dedup();
    vals.windows(2).map(|w| (w[0], w[1])).filter(|(a,b)| b > a).collect()
}
pub fn nurbs_evaluated_num(points: usize, order: i8, cyclic: bool, resolution: i32,
                           mode: i8, custom_knots: Option<&[f32]>) -> usize {
    if points == 0 { return 0; }
    if order < 2 { return points; }
    let res = resolution.max(1) as usize;
    if cyclic { return points * res; }
    let knots = match custom_knots {
        Some(k) if mode == NURBS_KNOT_MODE_CUSTOM => k.to_vec(),
        _ => calculate_knots(points, mode, order, false),
    };
    let spans = knot_spans(&knots, points, order as usize).len().max(1);
    spans * res + 1
}
/// Cox-de Boor basis weights for all control points at parameter u.
pub fn nurbs_basis_weights(points: usize, order: usize, knots: &[f32], u: f32) -> Vec<f32> {
    let degree = order - 1;
    let mut n = vec![0.0f32; points];
    // Degree 0.
    for i in 0..points {
        let (a,b) = (knots.get(i).copied().unwrap_or(0.0), knots.get(i+1).copied().unwrap_or(0.0));
        if (u >= a && u < b) || (u == b && b == *knots.last().unwrap_or(&b) && i == points-1) {
            n[i] = 1.0;
        }
    }
    if n.iter().all(|v| *v == 0.0) {
        // u at final knot: last point owns it.
        if let Some(last) = n.last_mut() { *last = 1.0; }
    }
    for d in 1..=degree {
        let mut next = vec![0.0f32; points];
        for i in 0..points {
            let k = |j: usize| knots.get(j).copied().unwrap_or(*knots.last().unwrap_or(&0.0));
            let denom1 = k(i+d) - k(i);
            let term1 = if denom1 > 0.0 { (u - k(i)) / denom1 * n[i] } else { 0.0 };
            let term2 = if i+1 < points {
                let denom2 = k(i+d+1) - k(i+1);
                if denom2 > 0.0 { (k(i+d+1) - u) / denom2 * n[i+1] } else { 0.0 }
            } else { 0.0 };
            next[i] = term1 + term2;
        }
        n = next;
    }
    n
}
/// Basis cache: per evaluated point, `order` consecutive weights
/// (starting control point advances with the span), as upstream stores.
#[derive(Clone, Debug, Default)]
pub struct BasisCache { pub weights: Vec<f32>, pub start_indices: Vec<usize> }
pub fn calculate_basis_cache(points: usize, order: i8, resolution: i32, cyclic: bool,
                             mode: i8, knots: &[f32]) -> BasisCache {
    let evaluated = nurbs_evaluated_num(points, order, cyclic, resolution, mode, Some(knots));
    let mut cache = BasisCache::default();
    if order < 2 || points == 0 { return cache; }
    let order_u = order as usize;
    let res = resolution.max(1) as usize;
    if cyclic {
        // Uniform periodic: sample u over points spans.
        let ext_knots: Vec<f32> = (0..points + 2*order_u).map(|i| i as f32).collect();
        for e in 0..evaluated {
            let u = (order_u - 1) as f32 + e as f32 / res as f32;
            let w = nurbs_basis_weights(points + order_u - 1, order_u, &ext_knots, u);
            let start = (e / res).min(points-1);
            cache.start_indices.push(start);
            for j in 0..order_u { cache.weights.push(w.get(start+j).copied().unwrap_or(0.0)); }
        }
        return cache;
    }
    let spans = knot_spans(knots, points, order_u);
    for (si,(a,b)) in spans.iter().enumerate() {
        let steps = if si+1 == spans.len() { res + 1 } else { res };
        for s in 0..steps {
            let u = a + (b-a) * (s as f32 / res as f32);
            let w = nurbs_basis_weights(points, order_u, knots, u.min(*b));
            let start = w.iter().position(|v| *v != 0.0).unwrap_or(points.saturating_sub(order_u));
            let start = start.min(points.saturating_sub(order_u));
            cache.start_indices.push(start);
            for j in 0..order_u { cache.weights.push(w.get(start+j).copied().unwrap_or(0.0)); }
        }
    }
    cache
}

// ---------- Bezier helpers ----------
pub fn segment_is_vector(right_type: i8, next_left_type: i8) -> bool {
    right_type == BEZIER_HANDLE_VECTOR && next_left_type == BEZIER_HANDLE_VECTOR
}
pub fn point_is_sharp(left: i8, right: i8) -> bool {
    left == BEZIER_HANDLE_VECTOR || right == BEZIER_HANDLE_VECTOR
}
/// Evaluated offsets per control point (+ final total), vector segments = 1.
pub fn bezier_evaluated_offsets(left: &[i8], right: &[i8], cyclic: bool, resolution: i32) -> Vec<usize> {
    let size = left.len();
    let mut offsets = vec![0usize; size + 1];
    if size == 0 { return offsets; }
    if size == 1 { offsets[1] = 1; return offsets; }
    let per = resolution.max(1) as usize;
    let mut offset = 0usize;
    for i in 0..size-1 {
        offsets[i] = offset;
        offset += if segment_is_vector(right[i], left[i+1]) { 1 } else { per };
    }
    offsets[size-1] = offset;
    offset += if cyclic {
        if segment_is_vector(right[size-1], left[0]) { 1 } else { per }
    } else { 1 };
    offsets[size] = offset;
    offsets
}
pub fn cubic_bezier(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let u = 1.0 - t;
    p0.scale(u*u*u).add(p1.scale(3.0*u*u*t)).add(p2.scale(3.0*u*t*t)).add(p3.scale(t*t*t))
}
pub fn catmull_rom(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let t2 = t*t; let t3 = t2*t;
    // 0.5 * [(2P1) + (-P0+P2)t + (2P0-5P1+4P2-P3)t^2 + (-P0+3P1-3P2+P3)t^3]
    p1.scale(2.0)
        .add(p2.sub(p0).scale(t))
        .add(p0.scale(2.0).sub(p1.scale(5.0)).add(p2.scale(4.0)).sub(p3).scale(t2))
        .add(p0.scale(-1.0).add(p1.scale(3.0)).sub(p2.scale(3.0)).add(p3).scale(t3))
        .scale(0.5)
}
fn calculate_aligned_handle(position: Vec3, other: Vec3, aligned: Vec3) -> Vec3 {
    let length = aligned.sub(position).len();
    let dir = other.sub(position).normalized();
    if dir.is_zero() { return aligned; }
    position.sub(dir.scale(length))
}
/// Auto/vector/align handle calculation for one curve (in place).
pub fn calculate_auto_handles(cyclic: bool, types_left: &[i8], types_right: &[i8],
                              positions: &[Vec3], handles_left: &mut [Vec3], handles_right: &mut [Vec3]) {
    let n = positions.len();
    if n == 0 { return; }
    let idx = |i: i64| -> usize {
        if cyclic { i.rem_euclid(n as i64) as usize } else { i.clamp(0, n as i64 - 1) as usize }
    };
    for i in 0..n {
        let prev = positions[idx(i as i64 - 1)];
        let next = positions[idx(i as i64 + 1)];
        let pos = positions[i];
        let dvec_a = pos.sub(prev);
        let dvec_b = next.sub(pos);
        let mut len_a = dvec_a.len(); if len_a == 0.0 { len_a = 1.0; }
        let mut len_b = dvec_b.len(); if len_b == 0.0 { len_b = 1.0; }
        if types_left[i] == BEZIER_HANDLE_AUTO || types_right[i] == BEZIER_HANDLE_AUTO
            || types_left[i] == BEZIER_HANDLE_AUTO_ANIM || types_right[i] == BEZIER_HANDLE_AUTO_ANIM {
            let tvec = dvec_b.scale(1.0/len_b).add(dvec_a.scale(1.0/len_a));
            let len = tvec.len() * 2.5614;
            if len != 0.0 {
                if matches!(types_left[i], BEZIER_HANDLE_AUTO|BEZIER_HANDLE_AUTO_ANIM) {
                    handles_left[i] = pos.sub(tvec.scale(len_a/len));
                }
                if matches!(types_right[i], BEZIER_HANDLE_AUTO|BEZIER_HANDLE_AUTO_ANIM) {
                    handles_right[i] = pos.add(tvec.scale(len_b/len));
                }
            }
        }
        if types_left[i] == BEZIER_HANDLE_VECTOR {
            handles_left[i] = pos.sub(dvec_a.scale(1.0/3.0));
        }
        if types_right[i] == BEZIER_HANDLE_VECTOR {
            handles_right[i] = pos.add(dvec_b.scale(1.0/3.0));
        }
        // Align: keep the non-aligned (or left) handle, mirror the other.
        if types_left[i] == BEZIER_HANDLE_ALIGN && types_right[i] != BEZIER_HANDLE_ALIGN {
            handles_left[i] = calculate_aligned_handle(pos, handles_right[i], handles_left[i]);
        }
        if types_right[i] == BEZIER_HANDLE_ALIGN && types_left[i] != BEZIER_HANDLE_ALIGN {
            handles_right[i] = calculate_aligned_handle(pos, handles_left[i], handles_right[i]);
        }
    }
}

// ---------- CurvesGeometry ----------
#[derive(Clone, Debug, Default)]
pub struct CurvesGeometry {
    pub positions: Vec<Vec3>,
    pub offsets: Vec<usize>, // curves_num+1
    pub curve_types: Vec<i8>,
    pub cyclic: Vec<bool>,
    pub resolution: Vec<i32>,
    pub radius: Vec<f32>,
    pub tilt: Vec<f32>,
    pub handle_left: Vec<Vec3>,
    pub handle_right: Vec<Vec3>,
    pub handle_type_left: Vec<i8>,
    pub handle_type_right: Vec<i8>,
    pub nurbs_weight: Vec<f32>,
    pub nurbs_order: Vec<i8>,
    pub knots_mode: Vec<i8>,
    pub normal_mode: Vec<i8>,
    pub custom_normal: Vec<Vec3>,
    pub material_index: Vec<i32>,
    pub surface_uv: Vec<[f32;2]>,
    pub custom_knots: Vec<f32>,
    pub custom_knot_offsets: Vec<usize>, // per curve, curves_num+1 when used
    pub generic_point: BTreeMap<String, Vec<f32>>,
    pub generic_curve: BTreeMap<String, Vec<f32>>,
    pub type_counts: [usize; CURVE_TYPES_NUM],
    pub tags: Vec<&'static str>,
}
impl CurvesGeometry {
    pub fn new(points_num: usize, curves_num: usize) -> Self {
        let mut g = Self {
            positions: vec![Vec3::default(); points_num],
            offsets: vec![0; curves_num + 1],
            curve_types: vec![CURVE_TYPE_CATMULL_ROM; curves_num],
            cyclic: vec![false; curves_num],
            resolution: vec![12; curves_num],
            radius: vec![0.0; points_num],
            tilt: vec![0.0; points_num],
            handle_left: vec![Vec3::default(); points_num],
            handle_right: vec![Vec3::default(); points_num],
            handle_type_left: vec![BEZIER_HANDLE_AUTO; points_num],
            handle_type_right: vec![BEZIER_HANDLE_AUTO; points_num],
            nurbs_weight: vec![1.0; points_num],
            nurbs_order: vec![4; curves_num],
            knots_mode: vec![NURBS_KNOT_MODE_NORMAL; curves_num],
            normal_mode: vec![NORMAL_MODE_MINIMUM_TWIST; curves_num],
            custom_normal: vec![Vec3::default(); points_num],
            material_index: vec![0; curves_num],
            surface_uv: vec![[0.0;2]; points_num],
            ..Default::default()
        };
        if curves_num > 0 {
            // Even split by default is NOT upstream (offsets zeroed except
            // last = points); match that: caller sets offsets.
            g.offsets[curves_num] = points_num;
        }
        g.update_curve_types();
        g
    }
    pub fn points_num(&self) -> usize { self.positions.len() }
    pub fn curves_num(&self) -> usize { self.curve_types.len() }
    pub fn is_empty(&self) -> bool { self.points_num() == 0 && self.curves_num() == 0 }
    pub fn points_by_curve(&self) -> &[usize] { &self.offsets }
    pub fn curve_range(&self, i: usize) -> Range<usize> { self.offsets[i]..self.offsets[i+1] }
    pub fn set_offsets_from_counts(&mut self, counts: &[usize]) {
        self.offsets = vec![0; counts.len()+1];
        for (i,c) in counts.iter().enumerate() { self.offsets[i+1] = self.offsets[i] + c; }
    }
    pub fn fill_curve_types(&mut self, ty: i8) {
        for t in &mut self.curve_types { *t = ty; }
        self.update_curve_types();
    }
    pub fn fill_curve_types_selection(&mut self, selection: &[usize], ty: i8) {
        for &i in selection { if let Some(t) = self.curve_types.get_mut(i) { *t = ty; } }
        self.update_curve_types();
    }
    pub fn update_curve_types(&mut self) {
        sanitize_curve_types(&mut self.curve_types);
        self.type_counts = calculate_type_counts(&self.curve_types);
    }
    pub fn curve_type_counts(&self) -> [usize; CURVE_TYPES_NUM] { self.type_counts }
    pub fn has_cyclic_curve(&self) -> bool { self.cyclic.iter().any(|c| *c) }
    pub fn indices_for_curve_type(&self, ty: i8) -> Vec<usize> {
        self.curve_types.iter().enumerate().filter(|(_,t)| **t == ty).map(|(i,_)| i).collect()
    }
    pub fn indices_for_curve_type_in(&self, ty: i8, selection: &[usize]) -> Vec<usize> {
        selection.iter().copied().filter(|&i| self.curve_types.get(i) == Some(&ty)).collect()
    }
    pub fn point_to_curve_map(&self) -> Vec<usize> {
        let mut map = vec![0; self.points_num()];
        for ci in 0..self.curves_num() {
            for p in self.curve_range(ci) { map[p] = ci; }
        }
        map
    }
    pub fn tag_positions_changed(&mut self) { self.tags.push("positions"); }
    pub fn tag_topology_changed(&mut self) { self.tags.push("topology"); }
    pub fn tag_normals_changed(&mut self) { self.tags.push("normals"); }
    pub fn tag_radii_changed(&mut self) { self.tags.push("radii"); }
    pub fn tag_material_index_changed(&mut self) { self.tags.push("material_index"); }

    fn curve_knots(&self, ci: usize) -> Vec<f32> {
        let range = self.curve_range(ci);
        if self.knots_mode[ci] == NURBS_KNOT_MODE_CUSTOM
            && self.custom_knot_offsets.len() == self.curves_num() + 1 {
            let (a,b) = (self.custom_knot_offsets[ci], self.custom_knot_offsets[ci+1]);
            if b > a && b <= self.custom_knots.len() { return self.custom_knots[a..b].to_vec(); }
        }
        calculate_knots(range.len(), self.knots_mode[ci], self.nurbs_order[ci], self.cyclic[ci])
    }
    pub fn nurbs_custom_knot_curves(&self) -> Vec<usize> {
        (0..self.curves_num()).filter(|&i| self.knots_mode[i] == NURBS_KNOT_MODE_CUSTOM).collect()
    }
    pub fn evaluated_num_for_curve(&self, ci: usize) -> usize {
        let range = self.curve_range(ci);
        let n = range.len();
        if n == 0 { return 0; }
        if self.resolution[ci] < 1 { return n; } // invalid resolution: identity
        let res = self.resolution[ci].max(1);
        match self.curve_types[ci] {
            CURVE_TYPE_POLY => n,
            CURVE_TYPE_CATMULL_ROM => {
                if n == 1 { 1 } else { segments_num(n, self.cyclic[ci]) * res as usize
                    + if self.cyclic[ci] { 0 } else { 1 } }
            }
            CURVE_TYPE_BEZIER => {
                let offs = bezier_evaluated_offsets(
                    &self.handle_type_left[range.clone()], &self.handle_type_right[range],
                    self.cyclic[ci], res);
                *offs.last().unwrap()
            }
            CURVE_TYPE_NURBS => {
                let knots = self.curve_knots(ci);
                nurbs_evaluated_num(n, self.nurbs_order[ci], self.cyclic[ci], res,
                                    self.knots_mode[ci], Some(&knots))
            }
            _ => n,
        }
    }
    pub fn evaluated_points_by_curve(&self) -> Vec<usize> {
        let mut offsets = vec![0; self.curves_num()+1];
        for ci in 0..self.curves_num() {
            offsets[ci+1] = offsets[ci] + self.evaluated_num_for_curve(ci);
        }
        offsets
    }
    pub fn evaluated_points_num(&self) -> usize {
        *self.evaluated_points_by_curve().last().unwrap_or(&0)
    }
    /// (control index, segment parameter) for each evaluated point of a curve.
    fn evaluated_params(&self, ci: usize) -> Vec<(usize, f32)> {
        let range = self.curve_range(ci);
        let n = range.len();
        let res = self.resolution[ci].max(1) as usize;
        let cyclic = self.cyclic[ci];
        let mut out = Vec::new();
        if self.resolution[ci] < 1 {
            for i in 0..n { out.push((i, 0.0)); }
            return out;
        }
        match self.curve_types[ci] {
            CURVE_TYPE_POLY => { for i in 0..n { out.push((i, 0.0)); } }
            CURVE_TYPE_CATMULL_ROM => {
                if n == 1 { out.push((0,0.0)); return out; }
                let segs = segments_num(n, cyclic);
                for s in 0..segs { for j in 0..res { out.push((s, j as f32/res as f32)); } }
                if !cyclic { out.push((n-1, 0.0)); }
            }
            CURVE_TYPE_BEZIER => {
                if n == 1 { out.push((0,0.0)); return out; }
                let segs = segments_num(n, cyclic);
                for s in 0..segs {
                    let next = (s+1) % n;
                    let vector = segment_is_vector(self.handle_type_right[range.start+s],
                                                   self.handle_type_left[range.start+next]);
                    let steps = if vector { 1 } else { res };
                    for j in 0..steps { out.push((s, j as f32/steps as f32)); }
                }
                if !cyclic { out.push((n-1, 0.0)); }
            }
            CURVE_TYPE_NURBS => {
                // Params encoded as (0, u) handled in evaluated_positions;
                // here return uniform segment params for generic data.
                let total = self.evaluated_num_for_curve(ci);
                if self.nurbs_order[ci] < 2 {
                    for i in 0..n { out.push((i, 0.0)); }
                } else if cyclic {
                    for e in 0..total { out.push(((e/res)%n, (e%res) as f32/res as f32)); }
                } else {
                    let spans = ((total - 1) / res).max(1);
                    for e in 0..total {
                        let seg = (e/res).min(spans-1);
                        let t = if e == total-1 { 1.0 } else { (e%res) as f32/res as f32 };
                        // Map span to nearest control segment proportionally.
                        let ctrl = ((seg as f32 / spans as f32) * (n-1) as f32).floor() as usize;
                        out.push((ctrl.min(n-2), t));
                    }
                }
            }
            _ => { for i in 0..n { out.push((i,0.0)); } }
        }
        out
    }
    fn eval_curve_positions(&self, ci: usize) -> Vec<Vec3> {
        let range = self.curve_range(ci);
        let pts = &self.positions[range.clone()];
        let n = pts.len();
        if n == 0 { return Vec::new(); }
        if self.resolution[ci] < 1 { return pts.to_vec(); }
        let cyclic = self.cyclic[ci];
        let at = |i: i64| -> Vec3 {
            if cyclic { pts[i.rem_euclid(n as i64) as usize] }
            else { pts[i.clamp(0, n as i64-1) as usize] }
        };
        match self.curve_types[ci] {
            CURVE_TYPE_POLY => pts.to_vec(),
            CURVE_TYPE_CATMULL_ROM => self.evaluated_params(ci).iter().map(|&(s,t)| {
                if n == 1 { return pts[0]; }
                if t == 0.0 && s == n-1 && !cyclic { return pts[n-1]; }
                catmull_rom(at(s as i64-1), at(s as i64), at(s as i64+1), at(s as i64+2), t)
            }).collect(),
            CURVE_TYPE_BEZIER => self.evaluated_params(ci).iter().map(|&(s,t)| {
                if n == 1 { return pts[0]; }
                if t == 0.0 && s == n-1 && !cyclic { return pts[n-1]; }
                let next = (s+1) % n;
                cubic_bezier(pts[s], self.handle_right[range.start+s],
                             self.handle_left[range.start+next], pts[next], t)
            }).collect(),
            CURVE_TYPE_NURBS => {
                if self.nurbs_order[ci] < 2 { return pts.to_vec(); }
                let order = self.nurbs_order[ci] as usize;
                let weights: Vec<f32> = self.nurbs_weight[range.clone()].to_vec();
                let res = self.resolution[ci].max(1) as usize;
                if cyclic {
                    // Extended control polygon (wrap degree points).
                    let ext_pts: Vec<Vec3> = (0..n+order-1).map(|i| pts[i % n]).collect();
                    let ext_w: Vec<f32> = (0..n+order-1).map(|i| weights[i % n]).collect();
                    let knots: Vec<f32> = (0..ext_pts.len()+order).map(|i| i as f32).collect();
                    let total = n * res;
                    (0..total).map(|e| {
                        let u = (order-1) as f32 + e as f32 / res as f32;
                        let w = nurbs_basis_weights(ext_pts.len(), order, &knots, u);
                        weighted_sum(&ext_pts, &ext_w, &w)
                    }).collect()
                } else {
                    let knots = self.curve_knots(ci);
                    let spans = knot_spans(&knots, n, order);
                    let mut out = Vec::new();
                    for (si,(a,b)) in spans.iter().enumerate() {
                        let steps = if si+1 == spans.len() { res+1 } else { res };
                        for s in 0..steps {
                            let u = a + (b-a) * (s as f32 / res as f32);
                            let w = nurbs_basis_weights(n, order, &knots, u.min(*b));
                            out.push(weighted_sum(pts, &weights, &w));
                        }
                    }
                    if out.is_empty() { out = pts.to_vec(); }
                    out
                }
            }
            _ => pts.to_vec(),
        }
    }
    pub fn evaluated_positions(&self) -> Vec<Vec3> {
        (0..self.curves_num()).flat_map(|ci| self.eval_curve_positions(ci)).collect()
    }
    pub fn evaluated_tangents(&self) -> Vec<Vec3> {
        let positions = self.evaluated_positions();
        let offsets = self.evaluated_points_by_curve();
        let mut tangents = vec![Vec3::default(); positions.len()];
        for ci in 0..self.curves_num() {
            let (a,b) = (offsets[ci], offsets[ci+1]);
            let n = b - a;
            for i in 0..n {
                let prev = if i==0 { if self.cyclic[ci] && n>1 {positions[b-1]} else {positions[a]} }
                           else {positions[a+i-1]};
                let next = if i+1>=n { if self.cyclic[ci] && n>1 {positions[a]} else {positions[b-1]} }
                           else {positions[a+i+1]};
                let d = next.sub(prev);
                tangents[a+i] = if d.is_zero() { Vec3::new(1.0,0.0,0.0) } else { d.normalized() };
            }
        }
        tangents
    }
    pub fn evaluated_normals(&self) -> Vec<Vec3> {
        let tangents = self.evaluated_tangents();
        let offsets = self.evaluated_points_by_curve();
        let tilt = self.interpolate_to_evaluated_f32(&self.tilt);
        let mut normals = vec![Vec3::default(); tangents.len()];
        for ci in 0..self.curves_num() {
            let (a,b) = (offsets[ci], offsets[ci+1]);
            if a == b { continue; }
            let mut normal = match self.normal_mode[ci] {
                NORMAL_MODE_Z_UP => {
                    let z = Vec3::new(0.0,0.0,1.0);
                    let t = tangents[a];
                    let n = z.sub(t.scale(z.dot(t)));
                    if n.is_zero() { Vec3::new(0.0,1.0,0.0) } else { n.normalized() }
                }
                NORMAL_MODE_FREE => {
                    // Custom normals interpolated, projected orthogonal.
                    let range = self.curve_range(ci);
                    let cn = self.custom_normal.get(range.start).copied().unwrap_or_default();
                    if cn.is_zero() { arbitrary_normal(tangents[a]) }
                    else { cn.sub(tangents[a].scale(cn.dot(tangents[a]))).normalized() }
                }
                _ => arbitrary_normal(tangents[a]),
            };
            for i in a..b {
                let t = tangents[i];
                // Parallel transport: project previous normal.
                normal = normal.sub(t.scale(normal.dot(t)));
                if normal.is_zero() { normal = arbitrary_normal(t); } else { normal = normal.normalized(); }
                let mut n = normal;
                if self.normal_mode[ci] == NORMAL_MODE_Z_UP {
                    let z = Vec3::new(0.0,0.0,1.0);
                    let cand = z.sub(t.scale(z.dot(t)));
                    if !cand.is_zero() { n = cand.normalized(); normal = n; }
                }
                // Tilt rotates around tangent.
                let angle = tilt.get(i).copied().unwrap_or(0.0);
                if angle != 0.0 {
                    let binormal = t.cross(n);
                    n = n.scale(angle.cos()).add(binormal.scale(angle.sin())).normalized();
                }
                normals[i] = n;
            }
        }
        normals
    }
    pub fn evaluated_lengths(&self) -> Vec<f32> {
        let positions = self.evaluated_positions();
        let offsets = self.evaluated_points_by_curve();
        let mut lengths = vec![0.0; positions.len()];
        for ci in 0..self.curves_num() {
            let (a,b) = (offsets[ci], offsets[ci+1]);
            let mut acc = 0.0;
            for i in a..b {
                if i > a { acc += positions[i].sub(positions[i-1]).len(); }
                lengths[i] = acc;
            }
        }
        lengths
    }
    pub fn curve_lengths(&self) -> Vec<f32> {
        let lengths = self.evaluated_lengths();
        let offsets = self.evaluated_points_by_curve();
        (0..self.curves_num()).map(|ci| {
            let (a,b) = (offsets[ci], offsets[ci+1]);
            if a==b { 0.0 } else { lengths[b-1] }
        }).collect()
    }
    /// Linear interpolation of point-domain data to evaluated points.
    pub fn interpolate_to_evaluated_f32(&self, src: &[f32]) -> Vec<f32> {
        let mut out = Vec::new();
        for ci in 0..self.curves_num() {
            let range = self.curve_range(ci);
            let n = range.len();
            if n == 0 { continue; }
            let val = |i: usize| src.get(range.start + i % n).copied().unwrap_or(0.0);
            if self.curve_types[ci] == CURVE_TYPE_NURBS && self.nurbs_order[ci] >= 2 {
                // Use basis weights (unweighted by nurbs_weight for generic data).
                let order = self.nurbs_order[ci] as usize;
                let res = self.resolution[ci].max(1) as usize;
                if self.cyclic[ci] {
                    let ext: Vec<f32> = (0..n+order-1).map(|i| val(i)).collect();
                    let knots: Vec<f32> = (0..ext.len()+order).map(|i| i as f32).collect();
                    for e in 0..n*res {
                        let u = (order-1) as f32 + e as f32 / res as f32;
                        let w = nurbs_basis_weights(ext.len(), order, &knots, u);
                        out.push(ext.iter().zip(&w).map(|(v,w)| v*w).sum());
                    }
                } else {
                    let knots = self.curve_knots(ci);
                    let spans = knot_spans(&knots, n, order);
                    for (si,(a,b)) in spans.iter().enumerate() {
                        let steps = if si+1==spans.len() { res+1 } else { res };
                        for s in 0..steps {
                            let u = a + (b-a)*(s as f32/res as f32);
                            let w = nurbs_basis_weights(n, order, &knots, u.min(*b));
                            out.push((0..n).map(|i| val(i)*w[i]).sum());
                        }
                    }
                }
                continue;
            }
            for (s,t) in self.evaluated_params(ci) {
                if t == 0.0 { out.push(val(s)); }
                else { out.push(val(s) + (val(s+1)-val(s))*t); }
            }
        }
        out
    }
    pub fn resize(&mut self, points_num: usize, curves_num: usize) {
        let mut fresh = CurvesGeometry::new(points_num, curves_num);
        let copy_pts = points_num.min(self.points_num());
        let copy_curves = curves_num.min(self.curves_num());
        fresh.positions[..copy_pts].copy_from_slice(&self.positions[..copy_pts]);
        fresh.radius[..copy_pts].copy_from_slice(&self.radius[..copy_pts]);
        fresh.tilt[..copy_pts].copy_from_slice(&self.tilt[..copy_pts]);
        fresh.handle_left[..copy_pts].copy_from_slice(&self.handle_left[..copy_pts]);
        fresh.handle_right[..copy_pts].copy_from_slice(&self.handle_right[..copy_pts]);
        fresh.handle_type_left[..copy_pts].copy_from_slice(&self.handle_type_left[..copy_pts]);
        fresh.handle_type_right[..copy_pts].copy_from_slice(&self.handle_type_right[..copy_pts]);
        fresh.nurbs_weight[..copy_pts].copy_from_slice(&self.nurbs_weight[..copy_pts]);
        fresh.custom_normal[..copy_pts].copy_from_slice(&self.custom_normal[..copy_pts]);
        fresh.surface_uv[..copy_pts].copy_from_slice(&self.surface_uv[..copy_pts]);
        fresh.curve_types[..copy_curves].copy_from_slice(&self.curve_types[..copy_curves]);
        fresh.cyclic[..copy_curves].copy_from_slice(&self.cyclic[..copy_curves]);
        fresh.resolution[..copy_curves].copy_from_slice(&self.resolution[..copy_curves]);
        fresh.nurbs_order[..copy_curves].copy_from_slice(&self.nurbs_order[..copy_curves]);
        fresh.knots_mode[..copy_curves].copy_from_slice(&self.knots_mode[..copy_curves]);
        fresh.normal_mode[..copy_curves].copy_from_slice(&self.normal_mode[..copy_curves]);
        fresh.material_index[..copy_curves].copy_from_slice(&self.material_index[..copy_curves]);
        for i in 0..=copy_curves.min(curves_num) {
            if i < self.offsets.len() { fresh.offsets[i] = self.offsets[i].min(points_num); }
        }
        fresh.offsets[curves_num] = points_num;
        fresh.generic_point = self.generic_point.clone();
        fresh.generic_curve = self.generic_curve.clone();
        fresh.update_curve_types();
        *self = fresh;
        self.tag_topology_changed();
    }
    pub fn translate(&mut self, translation: Vec3) {
        for p in &mut self.positions { *p = p.add(translation); }
        for p in &mut self.handle_left { *p = p.add(translation); }
        for p in &mut self.handle_right { *p = p.add(translation); }
        self.tag_positions_changed();
    }
    /// Row-major 4x4 transform (positions/handles; normals via inverse-ish
    /// upper 3x3 normalized — exact for rotation/uniform scale).
    pub fn transform(&mut self, m: [[f32;4];4]) {
        let apply = |p: Vec3| Vec3::new(
            m[0][0]*p.0[0]+m[0][1]*p.0[1]+m[0][2]*p.0[2]+m[0][3],
            m[1][0]*p.0[0]+m[1][1]*p.0[1]+m[1][2]*p.0[2]+m[1][3],
            m[2][0]*p.0[0]+m[2][1]*p.0[1]+m[2][2]*p.0[2]+m[2][3]);
        for p in &mut self.positions { *p = apply(*p); }
        for p in &mut self.handle_left { *p = apply(*p); }
        for p in &mut self.handle_right { *p = apply(*p); }
        self.tag_positions_changed();
    }
    pub fn bounds_min_max(&self, use_radius: bool) -> Option<(Vec3, Vec3)> {
        if self.positions.is_empty() { return None; }
        let mut min = Vec3::new(f32::MAX,f32::MAX,f32::MAX);
        let mut max = Vec3::new(f32::MIN,f32::MIN,f32::MIN);
        for (i,p) in self.positions.iter().enumerate() {
            let r = if use_radius { self.radius.get(i).copied().unwrap_or(0.0) } else { 0.0 };
            for a in 0..3 {
                min.0[a] = min.0[a].min(p.0[a]-r);
                max.0[a] = max.0[a].max(p.0[a]+r);
            }
        }
        Some((min,max))
    }
    pub fn material_index_max(&self) -> Option<i32> {
        self.material_index.iter().copied().max()
    }
    pub fn calculate_bezier_auto_handles(&mut self) {
        for ci in 0..self.curves_num() {
            if self.curve_types[ci] != CURVE_TYPE_BEZIER { continue; }
            let range = self.curve_range(ci);
            let positions = self.positions[range.clone()].to_vec();
            let tl = self.handle_type_left[range.clone()].to_vec();
            let tr = self.handle_type_right[range.clone()].to_vec();
            let mut hl = self.handle_left[range.clone()].to_vec();
            let mut hr = self.handle_right[range.clone()].to_vec();
            calculate_auto_handles(self.cyclic[ci], &tl, &tr, &positions, &mut hl, &mut hr);
            self.handle_left[range.clone()].copy_from_slice(&hl);
            self.handle_right[range].copy_from_slice(&hr);
        }
    }
    pub fn calculate_bezier_aligned_handles(&mut self) {
        // Align pairs where one side is ALIGN (handled in auto pass too).
        self.calculate_bezier_auto_handles();
    }
    pub fn reverse_curves(&mut self, selection: &[usize]) {
        for &ci in selection {
            if ci >= self.curves_num() { continue; }
            let range = self.curve_range(ci);
            self.positions[range.clone()].reverse();
            self.radius[range.clone()].reverse();
            self.tilt[range.clone()].reverse();
            self.nurbs_weight[range.clone()].reverse();
            self.custom_normal[range.clone()].reverse();
            self.surface_uv[range.clone()].reverse();
            // Handles swap sides when reversing.
            let hl: Vec<_> = self.handle_left[range.clone()].iter().rev().copied().collect();
            let hr: Vec<_> = self.handle_right[range.clone()].iter().rev().copied().collect();
            self.handle_left[range.clone()].copy_from_slice(&hr);
            self.handle_right[range.clone()].copy_from_slice(&hl);
            let tl: Vec<_> = self.handle_type_left[range.clone()].iter().rev().copied().collect();
            let tr: Vec<_> = self.handle_type_right[range.clone()].iter().rev().copied().collect();
            self.handle_type_left[range.clone()].copy_from_slice(&tr);
            self.handle_type_right[range.clone()].copy_from_slice(&tl);
            let points_num = self.points_num();
            for data in self.generic_point.values_mut() {
                if data.len() == points_num { data[range.clone()].reverse(); }
            }
            // Custom knots reverse around their midpoint.
            if self.knots_mode[ci] == NURBS_KNOT_MODE_CUSTOM
                && self.custom_knot_offsets.len() == self.curves_num()+1 {
                let (a,b) = (self.custom_knot_offsets[ci], self.custom_knot_offsets[ci+1]);
                if b > a && b <= self.custom_knots.len() {
                    let (lo,hi) = (self.custom_knots[a], self.custom_knots[b-1]);
                    let reversed: Vec<f32> = self.custom_knots[a..b].iter().rev()
                        .map(|k| lo+hi-k).collect();
                    self.custom_knots[a..b].copy_from_slice(&reversed);
                }
            }
        }
        self.tag_topology_changed();
    }
    fn copy_curves_subset(&self, keep_curves: &[bool], keep_points: Option<&[bool]>) -> Self {
        let mut counts = Vec::new();
        let mut point_indices: Vec<usize> = Vec::new();
        let mut curve_indices: Vec<usize> = Vec::new();
        for ci in 0..self.curves_num() {
            if !keep_curves[ci] { continue; }
            curve_indices.push(ci);
            let mut count = 0;
            for p in self.curve_range(ci) {
                if keep_points.map(|k| k[p]).unwrap_or(true) {
                    point_indices.push(p); count += 1;
                }
            }
            counts.push(count);
        }
        let mut out = CurvesGeometry::new(point_indices.len(), curve_indices.len());
        out.set_offsets_from_counts(&counts);
        let gather_pts = |src: &[Vec3]| point_indices.iter().map(|&i| src[i]).collect::<Vec<_>>();
        out.positions = gather_pts(&self.positions);
        out.handle_left = gather_pts(&self.handle_left);
        out.handle_right = gather_pts(&self.handle_right);
        out.custom_normal = gather_pts(&self.custom_normal);
        out.radius = point_indices.iter().map(|&i| self.radius[i]).collect();
        out.tilt = point_indices.iter().map(|&i| self.tilt[i]).collect();
        out.nurbs_weight = point_indices.iter().map(|&i| self.nurbs_weight[i]).collect();
        out.handle_type_left = point_indices.iter().map(|&i| self.handle_type_left[i]).collect();
        out.handle_type_right = point_indices.iter().map(|&i| self.handle_type_right[i]).collect();
        out.surface_uv = point_indices.iter().map(|&i| self.surface_uv[i]).collect();
        out.curve_types = curve_indices.iter().map(|&i| self.curve_types[i]).collect();
        out.cyclic = curve_indices.iter().map(|&i| self.cyclic[i]).collect();
        out.resolution = curve_indices.iter().map(|&i| self.resolution[i]).collect();
        out.nurbs_order = curve_indices.iter().map(|&i| self.nurbs_order[i]).collect();
        out.knots_mode = curve_indices.iter().map(|&i| self.knots_mode[i]).collect();
        out.normal_mode = curve_indices.iter().map(|&i| self.normal_mode[i]).collect();
        out.material_index = curve_indices.iter().map(|&i| self.material_index[i]).collect();
        for (name,data) in &self.generic_point {
            if data.len() == self.points_num() {
                out.generic_point.insert(name.clone(),
                    point_indices.iter().map(|&i| data[i]).collect());
            }
        }
        for (name,data) in &self.generic_curve {
            if data.len() == self.curves_num() {
                out.generic_curve.insert(name.clone(),
                    curve_indices.iter().map(|&i| data[i]).collect());
            }
        }
        // Custom knots for kept curves.
        if self.custom_knot_offsets.len() == self.curves_num()+1 {
            out.custom_knot_offsets = vec![0];
            for &ci in &curve_indices {
                let (a,b) = (self.custom_knot_offsets[ci], self.custom_knot_offsets[ci+1]);
                if b <= self.custom_knots.len() && b >= a {
                    out.custom_knots.extend_from_slice(&self.custom_knots[a..b]);
                }
                out.custom_knot_offsets.push(out.custom_knots.len());
            }
        }
        out.update_curve_types();
        out
    }
    pub fn copy_curve_selection(&self, selection: &[usize]) -> Self {
        let mut keep = vec![false; self.curves_num()];
        for &i in selection { if i < keep.len() { keep[i] = true; } }
        self.copy_curves_subset(&keep, None)
    }
    pub fn copy_point_selection(&self, selection: &[usize]) -> Self {
        let mut keep_points = vec![false; self.points_num()];
        for &i in selection { if i < keep_points.len() { keep_points[i] = true; } }
        // Curves with no kept points are dropped.
        let keep_curves: Vec<bool> = (0..self.curves_num())
            .map(|ci| self.curve_range(ci).any(|p| keep_points[p])).collect();
        self.copy_curves_subset(&keep_curves, Some(&keep_points))
    }
    pub fn remove_curves(&mut self, to_delete: &[usize]) {
        let mut keep = vec![true; self.curves_num()];
        for &i in to_delete { if i < keep.len() { keep[i] = false; } }
        *self = self.copy_curves_subset(&keep, None);
        self.tag_topology_changed();
    }
    pub fn remove_points(&mut self, to_delete: &[usize]) {
        let mut keep_points = vec![true; self.points_num()];
        for &i in to_delete { if i < keep_points.len() { keep_points[i] = false; } }
        let keep_curves = vec![true; self.curves_num()];
        *self = self.copy_curves_subset(&keep_curves, Some(&keep_points));
        self.tag_topology_changed();
    }
    pub fn remove_attributes_based_on_types(&mut self) {
        // Drop builtin arrays no curve type needs (modelled by zeroing the
        // requirement flags through clearing when unused upstream would
        // remove storage; here keep arrays but report via tags).
        let counts = self.type_counts;
        if counts[CURVE_TYPE_BEZIER as usize] == 0 { self.tags.push("remove_bezier_attrs"); }
        if counts[CURVE_TYPE_NURBS as usize] == 0 { self.tags.push("remove_nurbs_attrs"); }
    }
    /// Point -> curve: first point value (bool: any) ; curve -> point: repeat.
    pub fn adapt_domain_point_to_curve(&self, src: &[f32]) -> Vec<f32> {
        (0..self.curves_num()).map(|ci| {
            let range = self.curve_range(ci);
            src.get(range.start).copied().unwrap_or(0.0)
        }).collect()
    }
    pub fn adapt_domain_point_to_curve_bool(&self, src: &[bool]) -> Vec<bool> {
        (0..self.curves_num()).map(|ci| {
            self.curve_range(ci).any(|p| src.get(p).copied().unwrap_or(false))
        }).collect()
    }
    pub fn adapt_domain_curve_to_point(&self, src: &[f32]) -> Vec<f32> {
        let map = self.point_to_curve_map();
        map.iter().map(|&ci| src.get(ci).copied().unwrap_or(0.0)).collect()
    }
    pub fn count_memory(&self) -> usize {
        self.positions.len()*12 + self.offsets.len()*8
            + (self.handle_left.len()+self.handle_right.len()+self.custom_normal.len())*12
            + (self.radius.len()+self.tilt.len()+self.nurbs_weight.len())*4
            + self.curve_types.len() * 16
    }
}
fn weighted_sum(pts: &[Vec3], weights: &[f32], basis: &[f32]) -> Vec3 {
    let mut num = Vec3::default();
    let mut den = 0.0;
    for i in 0..pts.len() {
        let w = basis.get(i).copied().unwrap_or(0.0) * weights.get(i).copied().unwrap_or(1.0);
        num = num.add(pts[i].scale(w));
        den += w;
    }
    if den.abs() > 1e-12 { num.scale(1.0/den) } else { num }
}
fn arbitrary_normal(tangent: Vec3) -> Vec3 {
    let axes = [Vec3::new(0.0,0.0,1.0), Vec3::new(0.0,1.0,0.0), Vec3::new(1.0,0.0,0.0)];
    let a = axes.iter().copied()
        .min_by(|a,b| a.dot(tangent).abs().partial_cmp(&b.dot(tangent).abs()).unwrap()).unwrap();
    a.sub(tangent.scale(a.dot(tangent))).normalized()
}
pub fn curves_new_no_attributes(points_num: usize, curves_num: usize) -> CurvesGeometry {
    CurvesGeometry::new(points_num, curves_num)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn basic(points: usize, curves: usize) -> CurvesGeometry {
        let mut g = CurvesGeometry::new(points, curves);
        let len = points / curves;
        g.set_offsets_from_counts(&vec![len; curves]);
        for i in 0..points { g.positions[i] = Vec3::new(i as f32, (i%len) as f32, 0.0); }
        g
    }
    #[test]
    fn empty_and_type_counts() {
        let empty = CurvesGeometry::new(0,0);
        assert!(empty.is_empty());
        assert!(empty.bounds_min_max(false).is_none());
        let mut g = basic(100,10);
        g.curve_types = vec![2,3,3,3,0,0,0,1,1,1];
        g.update_curve_types();
        assert_eq!(g.curve_type_counts(), [3,3,1,3]);
    }
    #[test]
    fn invalid_resolution_offsets() {
        let mut g = basic(40,4);
        g.curve_types = vec![2,3,0,1];
        g.update_curve_types();
        g.resolution = vec![0;4];
        assert_eq!(g.evaluated_points_by_curve(), vec![0,10,20,30,40]);
    }
    #[test]
    fn catmull_evaluation() {
        let mut g = CurvesGeometry::new(4,1);
        g.fill_curve_types(CURVE_TYPE_CATMULL_ROM);
        g.resolution[0] = 12;
        g.positions = vec![Vec3::new(1.,1.,0.),Vec3::new(0.,1.,0.),Vec3::new(0.,0.,0.),Vec3::new(-1.,0.,0.)];
        let eval = g.evaluated_positions();
        assert_eq!(eval.len(), 37);
        assert!((eval[1].0[0]-0.948495).abs()<1e-5 && (eval[1].0[1]-1.00318).abs()<1e-5);
        assert_eq!(eval[12], Vec3::new(0.,1.,0.));
        assert_eq!(*eval.last().unwrap(), Vec3::new(-1.,0.,0.));
        g.cyclic[0] = true;
        assert_eq!(g.evaluated_positions().len(), 48);
    }
    #[test]
    fn bezier_evaluation_and_generic() {
        let mut g = CurvesGeometry::new(3,1);
        g.fill_curve_types(CURVE_TYPE_BEZIER);
        g.resolution[0] = 8;
        g.positions = vec![Vec3::new(-1.,0.,0.),Vec3::new(1.,0.,0.),Vec3::new(2.,1.,0.)];
        g.handle_right[0] = Vec3::new(-1.,1.,0.);
        g.handle_left[1] = Vec3::new(0.,0.,0.);
        g.handle_right[1] = Vec3::new(2.,0.,0.);
        g.handle_left[2] = Vec3::new(1.,1.,0.);
        let eval = g.evaluated_positions();
        assert_eq!(eval.len(), 17);
        assert!((eval[4].0[0]+0.375).abs()<1e-6 && (eval[4].0[1]-0.375).abs()<1e-6);
        let radii = g.interpolate_to_evaluated_f32(&[0.0,1.0,2.0]);
        assert_eq!(radii.len(), 17);
        assert!((radii[8]-1.0).abs()<1e-6 && (radii[16]-2.0).abs()<1e-6);
    }
    #[test]
    fn nurbs_evaluation() {
        let mut g = CurvesGeometry::new(4,1);
        g.fill_curve_types(CURVE_TYPE_NURBS);
        g.resolution[0] = 10;
        g.positions = vec![Vec3::new(1.,1.,0.),Vec3::new(0.,1.,0.),Vec3::new(0.,0.,0.),Vec3::new(-1.,0.,0.)];
        let eval = g.evaluated_positions();
        assert_eq!(eval.len(), 11);
        assert!((eval[0].0[0]-0.166667).abs()<1e-5 && (eval[0].0[1]-0.833333).abs()<1e-5);
        assert!((eval[5].0[0]).abs()<1e-6 && (eval[5].0[1]-0.5).abs()<1e-6);
        g.cyclic[0] = true;
        assert_eq!(g.evaluated_positions().len(), 40);
        // Zero order returns control points.
        g.cyclic[0] = false; g.nurbs_order[0] = 0;
        assert_eq!(g.evaluated_positions(), g.positions);
    }
    #[test]
    fn knot_multiplicities() {
        let k = calculate_knots(7, NURBS_KNOT_MODE_NORMAL, 5, false);
        assert_eq!(calculate_multiplicity_sequence(&k), vec![1;12]);
        let k = calculate_knots(7, NURBS_KNOT_MODE_ENDPOINT, 3, false);
        assert_eq!(calculate_multiplicity_sequence(&k), vec![3,1,1,1,1,3]);
        let k = calculate_knots(9, NURBS_KNOT_MODE_ENDPOINT_BEZIER, 3, false);
        assert_eq!(calculate_multiplicity_sequence(&k), vec![3,2,2,2,3]);
        let k = calculate_knots(8, NURBS_KNOT_MODE_ENDPOINT_BEZIER, 3, false);
        assert_eq!(calculate_multiplicity_sequence(&k), vec![3,2,2,4]);
    }
    #[test]
    fn reverse_remove_adapt() {
        let mut g = basic(6,2);
        let first = g.positions[0];
        g.reverse_curves(&[0]);
        assert_eq!(g.positions[2], first);
        let copied = g.copy_curve_selection(&[1]);
        assert_eq!(copied.curves_num(), 1);
        assert_eq!(copied.points_num(), 3);
        g.remove_curves(&[0]);
        assert_eq!(g.curves_num(), 1);
        assert_eq!(g.adapt_domain_curve_to_point(&[5.0]), vec![5.0;3]);
        assert_eq!(g.adapt_domain_point_to_curve(&[1.0,2.0,3.0]), vec![1.0]);
    }
    #[test]
    fn lengths_and_normals() {
        let mut g = CurvesGeometry::new(2,1);
        g.fill_curve_types(CURVE_TYPE_POLY);
        g.positions = vec![Vec3::default(), Vec3::new(3.,4.,0.)];
        assert_eq!(g.curve_lengths(), vec![5.0]);
        let normals = g.evaluated_normals();
        let tangents = g.evaluated_tangents();
        assert!(normals[0].dot(tangents[0]).abs() < 1e-6);
        assert!((normals[0].len()-1.0).abs() < 1e-6);
    }
}
