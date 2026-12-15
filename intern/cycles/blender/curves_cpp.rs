//! Hair/curves sync: particle-system hair (cache segments, UV/color,
//! motion) and Curves geometry (points, radius, generic attributes,
//! velocity motion), with topology checks for motion reuse.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/curves.cpp";
pub const ORIGINAL_LINES: u32 = 1246;
pub const STATUS: &str = "written-partial: particle cache, BKE curves attributes and implicit sharing are stand-ins; strand subdivision approximated";

use std::collections::BTreeMap;

pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];

/// Radius along a strand from root/tip radii and shape exponent.
pub fn shaperadius(shape: f32, root: f32, tip: f32, time: f32) -> f32 {
    let t = time.clamp(0.0, 1.0);
    let shaped = if shape == 0.0 {
        t
    } else {
        // Upstream blends with a shape-controlled falloff.
        let s = shape.clamp(-1.0, 1.0);
        (t.powf(1.0 + s)).clamp(0.0, 1.0)
    };
    root + (tip - root) * shaped
}

#[derive(Clone, Debug, Default)]
pub struct ParticleCurveData {
    pub curve_firstkey: Vec<i32>,
    pub curve_keynum: Vec<i32>,
    pub curve_length: Vec<f32>,
    pub curvekey_co: Vec<Float4>, // xyz + radius
    pub curvekey_time: Vec<f32>,
    pub curve_shader: Vec<i32>,
    pub curve_uv: Vec<[f32; 2]>,
    pub curve_vcol: Vec<Float4>,
    pub curve_random: Vec<f32>,
}

#[derive(Clone, Debug)]
pub struct ParticleSystemHair {
    pub render_as_path: bool,
    pub is_hair: bool,
    pub kink_spiral: bool,
    pub material_index: i32,
    pub root_radius: f32,
    pub tip_radius: f32,
    pub shape: f32,
    /// Per-particle key positions (render steps).
    pub strands: Vec<Vec<Float3>>,
    pub strand_uv: Vec<[f32; 2]>,
    pub strand_color: Vec<Float4>,
}

impl Default for ParticleSystemHair {
    fn default() -> Self {
        Self { render_as_path: true, is_hair: true, kink_spiral: false,
            material_index: 1, root_radius: 0.01, tip_radius: 0.0, shape: 0.0,
            strands: Vec::new(), strand_uv: Vec::new(), strand_color: Vec::new() }
    }
}

fn usable(psys: &ParticleSystemHair) -> bool {
    psys.render_as_path && psys.is_hair
}

/// Collect particle cache strands into curve segment data.
pub fn obtain_cache_particle_data(
    cdata: &mut ParticleCurveData,
    systems: &[ParticleSystemHair],
    num_shaders: usize,
) -> bool {
    let mut any = false;
    for psys in systems {
        if !usable(psys) {
            continue;
        }
        any = true;
        let shader = (psys.material_index - 1)
            .clamp(0, num_shaders.saturating_sub(1) as i32);
        for strand in &psys.strands {
            if strand.len() < 2 {
                continue;
            }
            let first = cdata.curvekey_co.len() as i32;
            let mut length = 0.0f32;
            for (i, co) in strand.iter().enumerate() {
                let time = i as f32 / (strand.len() - 1) as f32;
                if i > 0 {
                    let prev = strand[i - 1];
                    length += ((co[0]-prev[0]).powi(2) + (co[1]-prev[1]).powi(2)
                        + (co[2]-prev[2]).powi(2)).sqrt();
                }
                let radius = shaperadius(psys.shape, psys.root_radius,
                    psys.tip_radius, time);
                cdata.curvekey_co.push([co[0], co[1], co[2], radius]);
                cdata.curvekey_time.push(time);
            }
            cdata.curve_firstkey.push(first);
            cdata.curve_keynum.push(strand.len() as i32);
            cdata.curve_length.push(length);
            cdata.curve_shader.push(shader);
        }
    }
    any
}

pub fn obtain_cache_particle_uv(cdata: &mut ParticleCurveData,
                                systems: &[ParticleSystemHair]) -> bool {
    let mut any = false;
    for psys in systems {
        if usable(psys) && !psys.strand_uv.is_empty() {
            any = true;
            cdata.curve_uv.extend_from_slice(&psys.strand_uv);
        }
    }
    any
}

pub fn obtain_cache_particle_vcol(cdata: &mut ParticleCurveData,
                                  systems: &[ParticleSystemHair]) -> bool {
    let mut any = false;
    for psys in systems {
        if usable(psys) && !psys.strand_color.is_empty() {
            any = true;
            cdata.curve_vcol.extend_from_slice(&psys.strand_color);
        }
    }
    any
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveShape { ThickLinear, Ribbon, Thick }

#[derive(Clone, Debug, Default)]
pub struct Hair {
    pub curve_first_key: Vec<i32>,
    pub curve_shader: Vec<i32>,
    pub position: Vec<Float3>,
    pub radius: Vec<f32>,
    pub attributes: BTreeMap<String, Vec<f32>>,
    pub curve_attributes: BTreeMap<String, Vec<Float4>>,
    pub motion_position: Vec<Option<Vec<Float3>>>,
    pub motion_radius: Vec<Option<Vec<f32>>>,
    pub motion_steps: usize,
    pub curve_shape: Option<CurveShape>,
    pub tagged_update: bool,
    pub rebuild: bool,
    pub used_shaders: Vec<String>,
}

impl Hair {
    pub fn num_curves(&self) -> usize { self.curve_first_key.len() }
    pub fn num_keys(&self) -> usize { self.position.len() }
    pub fn curve_num_keys(&self, curve: usize) -> usize {
        let start = self.curve_first_key[curve] as usize;
        let end = if curve + 1 < self.curve_first_key.len() {
            self.curve_first_key[curve + 1] as usize
        } else {
            self.position.len()
        };
        end.saturating_sub(start)
    }
    pub fn clear(&mut self) {
        self.curve_first_key.clear();
        self.curve_shader.clear();
        self.position.clear();
        self.radius.clear();
    }
    pub fn copy_center_to_motion_step(&mut self, motion_step: usize) {
        let step = motion_step + 1;
        if self.motion_position.len() <= step {
            self.motion_position.resize_with(step + 1, || None);
            self.motion_radius.resize_with(step + 1, || None);
        }
        self.motion_position[step] = Some(self.position.clone());
        self.motion_radius[step] = Some(self.radius.clone());
    }
}

fn strand_normal(keys: &[Float4], i: usize) -> Float3 {
    let prev = keys[i.saturating_sub(1)];
    let next = keys[(i + 1).min(keys.len().saturating_sub(1))];
    let tangent = [next[0]-prev[0], next[1]-prev[1], next[2]-prev[2]];
    // Any perpendicular; upstream derives from curve frame.
    let up = if tangent[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let n = [tangent[1]*up[2]-tangent[2]*up[1],
             tangent[2]*up[0]-tangent[0]*up[2],
             tangent[0]*up[1]-tangent[1]*up[0]];
    let len = (n[0]*n[0] + n[1]*n[1] + n[2]*n[2]).sqrt();
    if len == 0.0 { [0.0, 0.0, 1.0] } else { [n[0]/len, n[1]/len, n[2]/len] }
}

fn hash_random(index: usize) -> f32 {
    let mut h = (index as u32).wrapping_mul(0x9e37_79b9);
    h ^= h >> 16;
    (h & 0x00ff_ffff) as f32 / 0x0100_0000 as f32
}

/// Export collected particle segments into the hair geometry, creating
/// normal/intercept/length/random attributes when requested.
pub fn export_curve_segments(hair: &mut Hair, cdata: &ParticleCurveData,
                             need_normal: bool, need_intercept: bool,
                             need_length: bool, need_random: bool) {
    let base_curve = hair.num_curves();
    let base_key = hair.num_keys();
    let num_curves = cdata.curve_firstkey.len();
    let num_keys = cdata.curvekey_co.len();

    let mut normals: Vec<f32> = Vec::new();
    let mut intercepts: Vec<f32> = Vec::new();
    for curve in 0..num_curves {
        let first = cdata.curve_firstkey[curve] as usize;
        let count = cdata.curve_keynum[curve] as usize;
        hair.curve_first_key.push((base_key + first) as i32);
        hair.curve_shader.push(cdata.curve_shader.get(curve).copied().unwrap_or(0));
        for i in 0..count {
            let key = cdata.curvekey_co[first + i];
            hair.position.push([key[0], key[1], key[2]]);
            hair.radius.push(key[3]);
            if need_normal {
                let n = strand_normal(&cdata.curvekey_co[first..first + count], i);
                normals.extend_from_slice(&n);
            }
            if need_intercept {
                intercepts.push(cdata.curvekey_time[first + i]);
            }
        }
    }
    if need_normal {
        hair.attributes.insert("vertex_normal".into(), normals);
    }
    if need_intercept {
        hair.attributes.insert("curve_intercept".into(), intercepts);
    }
    if need_length {
        // Per-curve attribute expanded by upstream to curve element.
        hair.attributes.insert("curve_length".into(), cdata.curve_length.clone());
    }
    if need_random {
        hair.attributes.insert("curve_random".into(),
            (0..num_curves).map(|i| hash_random(base_curve + i)).collect());
    }
    if hair.num_keys() != base_key + num_keys {
        hair.clear();
    }
}

pub fn curve_segment_motion_cv(cdata: &ParticleCurveData, curve: usize,
                               key: usize) -> Float4 {
    let first = cdata.curve_firstkey[curve] as usize;
    cdata.curvekey_co[first + key]
}

pub fn lerp_curve_segment_motion_cv(a: Float4, b: Float4, t: f32) -> Float4 {
    [a[0] + (b[0]-a[0])*t, a[1] + (b[1]-a[1])*t,
     a[2] + (b[2]-a[2])*t, a[3] + (b[3]-a[3])*t]
}

/// Ensure motion attributes exist and match key count, seeding from center.
pub fn export_hair_motion_validate_attribute(hair: &mut Hair, motion_step: usize) {
    let step = motion_step + 1;
    if hair.motion_position.len() <= step {
        hair.motion_position.resize_with(step + 1, || None);
        hair.motion_radius.resize_with(step + 1, || None);
    }
    if hair.motion_position[step].as_ref().map(|v| v.len()) != Some(hair.num_keys()) {
        hair.motion_position[step] = Some(hair.position.clone());
        hair.motion_radius[step] = Some(hair.radius.clone());
    }
}

pub fn export_curve_segments_motion(hair: &mut Hair, cdata: &ParticleCurveData,
                                    motion_step: usize) {
    export_hair_motion_validate_attribute(hair, motion_step);
    let step = motion_step + 1;
    let num_keys = hair.num_keys();
    let mut mpos = hair.motion_position[step].clone().unwrap_or_default();
    let mut mrad = hair.motion_radius[step].clone().unwrap_or_default();
    mpos.resize(num_keys, [0.0; 3]);
    mrad.resize(num_keys, 0.0);
    let mut written = 0usize;
    for curve in 0..cdata.curve_firstkey.len().min(hair.num_curves()) {
        let center_keys = hair.curve_num_keys(curve);
        let motion_keys = cdata.curve_keynum[curve] as usize;
        let first = hair.curve_first_key[curve] as usize;
        for i in 0..center_keys {
            if first + i >= num_keys {
                break;
            }
            // Resample motion strand onto center key count.
            let t = if center_keys > 1 {
                i as f32 / (center_keys - 1) as f32
            } else { 0.0 };
            let mf = t * motion_keys.saturating_sub(1) as f32;
            let lo = mf.floor() as usize;
            let hi = (lo + 1).min(motion_keys.saturating_sub(1));
            let key = lerp_curve_segment_motion_cv(
                curve_segment_motion_cv(cdata, curve, lo),
                curve_segment_motion_cv(cdata, curve, hi),
                mf - lo as f32);
            mpos[first + i] = [key[0], key[1], key[2]];
            mrad[first + i] = key[3];
            written = first + i + 1;
        }
    }
    // Preserve center for keys the motion data did not cover.
    for i in written..num_keys {
        mpos[i] = hair.position[i];
        mrad[i] = hair.radius[i];
    }
    hair.motion_position[step] = Some(mpos);
    hair.motion_radius[step] = Some(mrad);
}

pub fn object_has_particle_hair(systems: &[ParticleSystemHair]) -> bool {
    systems.iter().any(usable)
}

#[derive(Clone, Debug, Default)]
pub struct BlenderCurves {
    pub points_by_curve: Vec<usize>,
    pub positions: Vec<Float3>,
    pub radius: Option<Vec<f32>>,
    pub default_radius: f32,
    pub attributes: BTreeMap<String, Vec<f32>>,
    pub curve_type_poly: bool,
    pub velocity: Option<Vec<Float3>>,
}

pub fn curve_point_as_float4(positions: &[Float3], radius: &[f32],
                             index: usize) -> Float4 {
    let p = positions[index];
    [p[0], p[1], p[2], radius.get(index).copied().unwrap_or(0.0)]
}

pub fn interpolate_curve_points(positions: &[Float3], radius: &[f32],
                                t: f32) -> Float4 {
    if positions.is_empty() {
        return [0.0; 4];
    }
    let f = t.clamp(0.0, 1.0) * (positions.len() - 1) as f32;
    let lo = f.floor() as usize;
    let hi = (lo + 1).min(positions.len() - 1);
    lerp_curve_segment_motion_cv(
        curve_point_as_float4(positions, radius, lo),
        curve_point_as_float4(positions, radius, hi),
        f - lo as f32)
}

/// Export Curves geometry points/radius and requested attributes.
pub fn export_hair_curves(hair: &mut Hair, curves: &BlenderCurves,
                          need_normal: bool, need_intercept: bool,
                          need_length: bool, need_random: bool) {
    hair.clear();
    let radius: Vec<f32> = curves.radius.clone()
        .unwrap_or_else(|| vec![curves.default_radius; curves.positions.len()]);
    let mut first = 0i32;
    let mut normals = Vec::new();
    let mut intercepts = Vec::new();
    let mut lengths = Vec::new();
    for &count in &curves.points_by_curve {
        hair.curve_first_key.push(first);
        hair.curve_shader.push(0);
        let mut length = 0.0f32;
        for i in 0..count {
            let index = first as usize + i;
            let p = curves.positions[index];
            hair.position.push(p);
            hair.radius.push(radius[index]);
            if i > 0 {
                let prev = curves.positions[index - 1];
                length += ((p[0]-prev[0]).powi(2) + (p[1]-prev[1]).powi(2)
                    + (p[2]-prev[2]).powi(2)).sqrt();
            }
            if need_intercept {
                intercepts.push(if count > 1 {
                    i as f32 / (count - 1) as f32
                } else { 0.0 });
            }
        }
        if need_normal {
            let keys: Vec<Float4> = (0..count).map(|i| {
                curve_point_as_float4(&curves.positions, &radius, first as usize + i)
            }).collect();
            for i in 0..count {
                normals.extend_from_slice(&strand_normal(&keys, i));
            }
        }
        lengths.push(length);
        first += count as i32;
    }
    if need_normal {
        hair.attributes.insert("vertex_normal".into(), normals);
    }
    if need_intercept {
        hair.attributes.insert("curve_intercept".into(), intercepts);
    }
    if need_length {
        hair.attributes.insert("curve_length".into(), lengths);
    }
    if need_random {
        hair.attributes.insert("curve_random".into(),
            (0..curves.points_by_curve.len()).map(hash_random).collect());
    }
    for (name, data) in &curves.attributes {
        hair.attributes.entry(name.clone()).or_insert_with(|| data.clone());
    }
}

pub fn hair_topology_matches(hair: &Hair, curves: &BlenderCurves) -> bool {
    if curves.positions.len() != hair.num_keys()
        || curves.points_by_curve.len() != hair.num_curves()
    {
        return false;
    }
    curves.points_by_curve.iter().enumerate()
        .all(|(i, &count)| count == hair.curve_num_keys(i))
}

pub fn export_hair_curves_motion(hair: &mut Hair, curves: &BlenderCurves,
                                 motion_step: usize) {
    export_hair_motion_validate_attribute(hair, motion_step);
    if !hair_topology_matches(hair, curves) {
        // Preserve motion blur by keeping center keys.
        hair.copy_center_to_motion_step(motion_step);
        return;
    }
    let step = motion_step + 1;
    let radius: Vec<f32> = curves.radius.clone()
        .unwrap_or_else(|| hair.radius.clone());
    hair.motion_position[step] = Some(curves.positions.clone());
    hair.motion_radius[step] = Some(radius);
}

/// Velocity-based motion: 3 steps around the center position.
pub fn attr_create_motion_from_velocity(hair: &mut Hair, velocity: &[Float3],
                                       motion_scale: f32) {
    hair.motion_steps = 3;
    for (step, sign) in [(0usize, -1.0f32), (2usize, 1.0f32)] {
        if hair.motion_position.len() <= step {
            hair.motion_position.resize_with(step + 1, || None);
            hair.motion_radius.resize_with(step + 1, || None);
        }
        hair.motion_position[step] = Some(hair.position.iter().enumerate()
            .map(|(i, p)| {
                let v = velocity.get(i).copied().unwrap_or([0.0; 3]);
                let s = sign * motion_scale;
                [p[0] + v[0]*s, p[1] + v[1]*s, p[2] + v[2]*s]
            }).collect());
        hair.motion_radius[step] = Some(hair.radius.clone());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain { Point, Curve, Corner, Edge, Face, Mesh }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrElement { Vertex, Curve, Corner, Mesh }

pub fn blender_domain_to_attr_element(domain: AttrDomain) -> AttrElement {
    match domain {
        AttrDomain::Point => AttrElement::Vertex,
        AttrDomain::Curve => AttrElement::Curve,
        AttrDomain::Corner => AttrElement::Corner,
        _ => AttrElement::Mesh,
    }
}

/// Sync particle hair into geometry, including generated/UV/color attrs.
pub fn sync_particle_hair(hair: &mut Hair, systems: &[ParticleSystemHair],
                          need_generated: bool, scene_hair_shape: CurveShape) {
    hair.clear();
    let mut cdata = ParticleCurveData::default();
    obtain_cache_particle_data(&mut cdata, systems, hair.used_shaders.len().max(1));
    export_curve_segments(hair, &cdata, true, true, true, true);
    if need_generated {
        let generated: Vec<Float4> = (0..hair.num_curves()).map(|curve| {
            let p = hair.position[hair.curve_first_key[curve] as usize];
            [p[0], p[1], p[2], 1.0]
        }).collect();
        hair.curve_attributes.insert("generated".into(), generated);
    }
    if obtain_cache_particle_vcol(&mut cdata, systems) {
        hair.curve_attributes.insert("color".into(), cdata.curve_vcol.clone());
    }
    if obtain_cache_particle_uv(&mut cdata, systems) {
        hair.curve_attributes.insert("uv".into(),
            cdata.curve_uv.iter().map(|uv| [uv[0], uv[1], 0.0, 0.0]).collect());
    }
    hair.curve_shape = Some(scene_hair_shape);
    hair.tagged_update = true;
    hair.rebuild = true;
}

pub fn sync_hair(hair: &mut Hair, curves: Option<&BlenderCurves>,
                 systems: &[ParticleSystemHair], scene_hair_shape: CurveShape) {
    match curves {
        Some(curves) => {
            export_hair_curves(hair, curves, true, true, true, true);
            hair.curve_shape = Some(if curves.curve_type_poly {
                CurveShape::ThickLinear
            } else {
                scene_hair_shape
            });
            if let Some(velocity) = &curves.velocity {
                attr_create_motion_from_velocity(hair, velocity, 0.5);
            }
        }
        None => sync_particle_hair(hair, systems, false, scene_hair_shape),
    }
    hair.tagged_update = true;
    hair.rebuild = true;
}

pub fn sync_hair_motion(hair: &mut Hair, curves: Option<&BlenderCurves>,
                        systems: &[ParticleSystemHair], motion_step: usize,
                        deform_modified: bool) {
    if hair.num_keys() == 0 {
        return;
    }
    if !deform_modified {
        hair.copy_center_to_motion_step(motion_step);
        return;
    }
    match curves {
        Some(curves) => export_hair_curves_motion(hair, curves, motion_step),
        None => {
            let mut cdata = ParticleCurveData::default();
            obtain_cache_particle_data(&mut cdata, systems, 1);
            export_curve_segments_motion(hair, &cdata, motion_step);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn particle_hair_export() {
        let psys = ParticleSystemHair {
            strands: vec![vec![[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, 2.0]]],
            strand_uv: vec![[0.5, 0.5]],
            ..Default::default()
        };
        assert!(object_has_particle_hair(&[psys.clone()]));
        let mut hair = Hair::default();
        sync_particle_hair(&mut hair, &[psys], true, CurveShape::Ribbon);
        assert_eq!(hair.num_curves(), 1);
        assert_eq!(hair.num_keys(), 3);
        assert_eq!(hair.radius[0], 0.01);
        assert_eq!(hair.radius[2], 0.0);
        assert_eq!(hair.attributes["curve_length"][0], 2.0);
        assert!(hair.curve_attributes.contains_key("generated"));
    }
    #[test]
    fn curves_topology_and_motion() {
        let curves = BlenderCurves { points_by_curve: vec![2, 2],
            positions: vec![[0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0]],
            radius: Some(vec![0.1; 4]), default_radius: 0.01,
            attributes: BTreeMap::new(), curve_type_poly: true, velocity: None };
        let mut hair = Hair::default();
        sync_hair(&mut hair, Some(&curves), &[], CurveShape::Ribbon);
        assert_eq!(hair.curve_shape, Some(CurveShape::ThickLinear));
        assert!(hair_topology_matches(&hair, &curves));
        let mut moved = curves.clone();
        moved.positions[0][0] = 5.0;
        sync_hair_motion(&mut hair, Some(&moved), &[], 0, true);
        assert_eq!(hair.motion_position[1].as_ref().unwrap()[0], [5.0, 0.0, 0.0]);
        assert!((shaperadius(0.0, 1.0, 0.0, 0.5) - 0.5).abs() < 1e-6);
    }
}
