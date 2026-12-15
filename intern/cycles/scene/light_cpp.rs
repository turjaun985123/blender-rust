//! Rust mirror of upstream `intern/cycles/scene/light.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/light.cpp";
pub const ORIGINAL_LINES: u32 = 1689;
pub const STATUS: &str = "written-partial: scene/device/shader-eval are stand-in records; IES parsing is slot bookkeeping; light-tree flatten is node-record plan";

//! Light implementation: kernel packing, distribution CDF,
//! background MIS map, IES slots and light manager logic.
use std::f32::consts::PI;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn one() -> Self { Self::new(1.0, 1.0, 1.0) }
    pub fn is_zero(&self) -> bool {
        self.x == 0.0 && self.y == 0.0 && self.z == 0.0 }
    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn len(self) -> f32 {
        (self.x*self.x + self.y*self.y + self.z*self.z).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.len();
        if l > 0.0 { self.scale(1.0/l) } else { self } }
    pub fn average(self) -> f32 { (self.x + self.y + self.z) / 3.0 }
}
/// Transform columns + translation stand-in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub cols: [Float3; 3], pub trans: Float3 }
impl Default for Transform {
    fn default() -> Self {
        Self { cols: [Float3::new(1.0,0.0,0.0), Float3::new(0.0,1.0,0.0),
                      Float3::new(0.0,0.0,1.0)], trans: Float3::default() } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum LightType {
    #[default] Point = 0, Sun = 1, Background = 2, Area = 3, Spot = 4,
    Triangle = 5 }
pub const LIGHT_NODE_TYPES: &[(&str, i32)] = &[("pointlight", 0),
    ("sunlight", 1), ("backgroundlight", 2), ("arealight", 3),
    ("spotlight", 4)];
pub const PRIMITIVE_LAMP: u32 = 1 << 5;
pub const SHADER_USE_MIS: i32 = 1 << 0;
pub const SHADER_CAST_SHADOW: i32 = 1 << 1;
pub const SHADER_EXCLUDE_CAMERA: i32 = 1 << 2;
pub const SHADER_EXCLUDE_DIFFUSE: i32 = 1 << 3;
pub const SHADER_EXCLUDE_GLOSSY: i32 = 1 << 4;
pub const SHADER_EXCLUDE_TRANSMIT: i32 = 1 << 5;
pub const SHADER_EXCLUDE_SCATTER: i32 = 1 << 6;
pub const SHADER_EXCLUDE_SHADOW_CATCHER: i32 = 1 << 7;
pub const PATH_RAY_VISIBILITY_CAMERA: u32 = 1 << 0;
pub const PATH_RAY_VISIBILITY_DIFFUSE: u32 = 1 << 1;
pub const PATH_RAY_VISIBILITY_GLOSSY: u32 = 1 << 2;
pub const PATH_RAY_VISIBILITY_TRANSMIT: u32 = 1 << 3;
pub const PATH_RAY_VISIBILITY_VOLUME_SCATTER: u32 = 1 << 4;
pub fn light_object_visibility_flags(visibility: u32,
                                     is_shadow_catcher: bool) -> i32 {
    let mut flag = 0;
    if visibility & PATH_RAY_VISIBILITY_CAMERA == 0 {
        flag |= SHADER_EXCLUDE_CAMERA; }
    if visibility & PATH_RAY_VISIBILITY_DIFFUSE == 0 {
        flag |= SHADER_EXCLUDE_DIFFUSE; }
    if visibility & PATH_RAY_VISIBILITY_GLOSSY == 0 {
        flag |= SHADER_EXCLUDE_GLOSSY; }
    if visibility & PATH_RAY_VISIBILITY_TRANSMIT == 0 {
        flag |= SHADER_EXCLUDE_TRANSMIT; }
    if visibility & PATH_RAY_VISIBILITY_VOLUME_SCATTER == 0 {
        flag |= SHADER_EXCLUDE_SCATTER; }
    if !is_shadow_catcher { flag |= SHADER_EXCLUDE_SHADOW_CATCHER; }
    flag
}
/// Unified light record (all subclasses' socket fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub light_type: LightType, pub strength: Float3,
    pub cast_shadow: bool, pub use_mis: bool, pub use_caustics: bool,
    pub is_enabled: bool, pub max_bounces: i32, pub normalize: bool,
    pub radius: f32, pub is_sphere: bool,
    pub spot_angle: f32, pub spot_smooth: f32,
    pub sizeu: f32, pub sizev: f32, pub ellipse: bool, pub spread: f32,
    pub is_portal: bool, pub sun_angle: f32,
    pub map_resolution: i32, pub average_radiance: f32,
    pub shader_emission_estimate: Option<Float3>,
    pub modified: bool, pub shader_modified: bool,
}
impl Default for Light {
    fn default() -> Self {
        Self { light_type: LightType::Point, strength: Float3::one(),
            cast_shadow: true, use_mis: false, use_caustics: false,
            is_enabled: true, max_bounces: 1024, normalize: true,
            radius: 0.0, is_sphere: true,
            spot_angle: PI / 4.0, spot_smooth: 0.0,
            sizeu: 1.0, sizev: 1.0, ellipse: false, spread: PI,
            is_portal: false, sun_angle: 0.0, map_resolution: 0,
            average_radiance: 0.0, shader_emission_estimate: None,
            modified: false, shader_modified: false } } }
impl Light {
    pub fn is_area_light(&self) -> bool {
        self.light_type == LightType::Area }
    pub fn is_background_light(&self) -> bool {
        self.light_type == LightType::Background }
    pub fn is_distant_light(&self) -> bool {
        matches!(self.light_type, LightType::Sun | LightType::Background) }
    pub fn is_portal_light(&self) -> bool {
        self.is_area_light() && self.is_portal }
    pub fn is_traceable(&self) -> bool {
        match self.light_type {
            LightType::Point | LightType::Spot => self.radius > 0.0,
            LightType::Area => self.sizeu * self.sizev > 0.0,
            _ => false,
        }
    }
    pub fn area(&self, tfm: &Transform) -> f32 {
        match self.light_type {
            LightType::Point | LightType::Spot => {
                let a = 4.0 * PI * self.radius * self.radius;
                if a == 0.0 { 4.0 } else { a } }
            LightType::Area => {
                let a = tfm.cols[0].scale(self.sizeu).len()
                    * tfm.cols[1].scale(self.sizev).len();
                if self.ellipse { a * PI / 4.0 } else { a } }
            LightType::Sun => {
                if self.sun_angle > 0.0 {
                    PI * (self.sun_angle * 0.5).sin().powi(2)
                } else { 1.0 } }
            LightType::Background => 1.0,
            LightType::Triangle => 0.0,
        }
    }
    pub fn has_contribution(&self, tfm: &Transform,
                            default_emission: Float3) -> bool {
        if self.strength.is_zero() { return false; }
        if self.is_portal_light() { return false; }
        if self.is_background_light() { return true; }
        if self.is_area_light()
            && (self.sizeu * self.sizev == 0.0
                || tfm.cols[0].is_zero() || tfm.cols[1].is_zero()) {
            return false; }
        let emission = self.shader_emission_estimate
            .unwrap_or(default_emission);
        !emission.is_zero()
    }
    /// Whether tag_update propagates to the light manager.
    pub fn tag_update_needed(&self) -> bool {
        self.modified || self.shader_modified }
    pub fn primitive_type(&self) -> u32 { PRIMITIVE_LAMP }
}
/// Packed kernel light plan.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelLight {
    pub light_type: LightType, pub co: Float3, pub shader_id: i32,
    pub object_id: i32, pub max_bounces: i32, pub strength: Float3,
    pub use_caustics: bool, pub radius: f32, pub eval_fac: f32,
    pub is_sphere: bool, pub dir: Float3,
    pub cos_half_spot_angle: f32, pub half_cot_half_spot_angle: f32,
    pub spot_smooth: f32, pub cos_half_larger_spread: f32,
    pub ray_segment_dp: f32, pub axis_u: Float3, pub len_u: f32,
    pub axis_v: Float3, pub len_v: f32, pub invarea: f32,
    pub tan_half_spread: f32, pub normalize_spread: f32,
    pub sun_half_angle: f32, pub sun_one_minus_cosangle: f32,
    pub sun_pdf: f32, pub sun_half_inv_sin_half_angle: f32,
}
impl Light {
    pub fn copy_to_kernel(&self, tfm: &Transform, object_id: i32,
        base_shader_id: i32, visibility: u32, is_shadow_catcher: bool,
        background_visibility: u32) -> KernelLight {
        let mut k = KernelLight { light_type: self.light_type,
            object_id, max_bounces: self.max_bounces,
            strength: self.strength, use_caustics: self.use_caustics,
            ..Default::default() };
        let mut shader_flags = 0i32;
        match self.light_type {
            LightType::Point | LightType::Spot => {
                let invarea = if self.normalize {
                    1.0 / self.area(tfm) } else { 1.0 };
                k.eval_fac = invarea / PI;
                if self.use_mis && self.radius > 0.0 {
                    shader_flags |= SHADER_USE_MIS; }
                k.co = tfm.trans;
                k.radius = self.radius;
                k.is_sphere = self.is_sphere && self.radius != 0.0;
                if self.light_type == LightType::Spot {
                    let cos_half = (self.spot_angle * 0.5).cos();
                    let tan_half = (self.spot_angle * 0.5).tan();
                    let dir = tfm.cols[2].scale(-1.0);
                    let len_w_sq = dir.dot(dir);
                    let len_u_sq = tfm.cols[0].dot(tfm.cols[0]);
                    let len_v_sq = tfm.cols[1].dot(tfm.cols[1]);
                    let tan_sq = tan_half * tan_half;
                    k.dir = dir.normalized();
                    k.cos_half_spot_angle = cos_half;
                    k.half_cot_half_spot_angle = 0.5 / tan_half;
                    k.spot_smooth = 1.0
                        / ((1.0 - cos_half) * self.spot_smooth);
                    k.cos_half_larger_spread = 1.0 / (1.0 + tan_sq
                        * len_u_sq.max(len_v_sq) / len_w_sq).sqrt();
                    k.ray_segment_dp = self.radius * (1.0 + len_w_sq
                        / (tan_sq * len_u_sq.min(len_v_sq))).sqrt();
                }
            }
            LightType::Area => {
                let extentu = tfm.cols[0].scale(self.sizeu);
                let extentv = tfm.cols[1].scale(self.sizev);
                k.len_u = extentu.len(); k.len_v = extentv.len();
                k.axis_u = extentu.normalized();
                k.axis_v = extentv.normalized();
                let area = self.area(tfm);
                let mut invarea = if (self.normalize || self.is_portal)
                    && area != 0.0 { 1.0 / area } else { 1.0 };
                if self.ellipse { invarea = -invarea; }
                k.co = tfm.trans;
                k.invarea = invarea;
                k.dir = tfm.cols[2].scale(-1.0).normalized();
                if !self.is_portal {
                    let half_spread = 0.5 * self.spread.max(0.0);
                    let tan_half = if self.spread == PI { f32::MAX }
                        else { half_spread.tan() };
                    k.tan_half_spread = tan_half;
                    k.normalize_spread = if half_spread > 0.0 {
                        if half_spread > 0.05 {
                            1.0 / (tan_half - half_spread)
                        } else { 3.0 / half_spread.powi(3) }
                    } else { f32::MAX };
                    if self.use_mis && area != 0.0 && self.spread > 0.0 {
                        shader_flags |= SHADER_USE_MIS; }
                }
            }
            LightType::Sun => {
                let half = self.sun_angle / 2.0;
                if self.use_mis && half > 0.0 {
                    shader_flags |= SHADER_USE_MIS; }
                let one_minus = 2.0 * (0.5 * half).sin().powi(2);
                k.co = tfm.cols[2].scale(-1.0).normalized();
                k.sun_half_angle = half;
                k.sun_one_minus_cosangle = one_minus;
                k.sun_pdf = if half > 0.0 {
                    1.0 / (2.0 * PI) / one_minus } else { 1.0 };
                k.eval_fac = if self.normalize {
                    1.0 / self.area(tfm) } else { 1.0 };
                k.sun_half_inv_sin_half_angle = if half == 0.0 { 0.0 }
                    else { 0.5 / (0.5 * half).sin() };
            }
            LightType::Background => {
                shader_flags |= SHADER_USE_MIS;
                if background_visibility
                    & PATH_RAY_VISIBILITY_DIFFUSE == 0 {
                    shader_flags |= SHADER_EXCLUDE_DIFFUSE; }
                if background_visibility
                    & PATH_RAY_VISIBILITY_GLOSSY == 0 {
                    shader_flags |= SHADER_EXCLUDE_GLOSSY; }
                if background_visibility
                    & PATH_RAY_VISIBILITY_TRANSMIT == 0 {
                    shader_flags |= SHADER_EXCLUDE_TRANSMIT; }
                if background_visibility
                    & PATH_RAY_VISIBILITY_VOLUME_SCATTER == 0 {
                    shader_flags |= SHADER_EXCLUDE_SCATTER; }
            }
            LightType::Triangle => {}
        }
        let mut shader_id = base_shader_id;
        if !self.cast_shadow { shader_id &= !SHADER_CAST_SHADOW; }
        shader_id |= light_object_visibility_flags(visibility,
                                                   is_shadow_catcher);
        k.shader_id = shader_id | shader_flags;
        k
    }
}
/// Background shader-eval inputs (u, v per pixel).
pub fn shade_background_inputs(width: i32, height: i32)
    -> Vec<(i32, i32, f32, f32)> {
    let mut out = Vec::with_capacity((width * height).max(0) as usize);
    for y in 0..height {
        for x in 0..width {
            out.push((width, height,
                (x as f32 + 0.5) / width as f32,
                (y as f32 + 0.5) / height as f32));
        }
    }
    out
}
/// Light distribution entry (CDF over triangles + lights).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LightDistribution {
    pub totarea: f32, pub prim: i32, pub object_id: i32,
    pub visibility_flag: i32 }
pub const OBJECT_NONE: i32 = -1;
/// Build distribution: triangle areas then equal light shares.
pub fn device_update_distribution(triangles: &[(i32, i32, i32, f32)],
    num_lights: usize, light_object_ids: &[i32])
    -> (Vec<LightDistribution>, f32, f32, bool) {
    // triangles: (prim, object_id, visibility_flag, area)
    let mut dist = Vec::new();
    let mut totarea = 0.0f32;
    for (prim, object_id, visibility_flag, area) in triangles {
        dist.push(LightDistribution { totarea, prim: *prim,
            object_id: *object_id, visibility_flag: *visibility_flag });
        totarea += area;
    }
    let trianglearea = totarea;
    if num_lights > 0 {
        let lightarea = if totarea > 0.0 {
            totarea / num_lights as f32 } else { 1.0 };
        for (i, object_id) in light_object_ids.iter().enumerate() {
            dist.push(LightDistribution { totarea, prim: !(i as i32),
                object_id: *object_id, visibility_flag: 0 });
            totarea += lightarea;
        }
    }
    let num_distribution = dist.len();
    dist.push(LightDistribution { totarea, prim: 0,
        object_id: OBJECT_NONE, visibility_flag: 0 });
    if totarea > 0.0 {
        for entry in dist.iter_mut().take(num_distribution) {
            entry.totarea /= totarea; }
        dist[num_distribution].totarea = 1.0;
    }
    let mut pdf_triangles = 0.0f32;
    let mut pdf_lights = 0.0f32;
    if trianglearea > 0.0 {
        pdf_triangles = 1.0 / trianglearea;
        if num_lights > 0 { pdf_triangles *= 0.5; }
    }
    if num_lights > 0 {
        pdf_lights = 1.0 / num_lights as f32;
        if trianglearea > 0.0 { pdf_lights *= 0.5; }
    }
    (dist, pdf_triangles, pdf_lights, totarea > 0.0)
}
/// Background MIS CDFs from shaded pixels; returns
/// (marginal, conditional, average_radiance).
pub fn background_cdf(pixels: &[Float3], res_x: usize, res_y: usize)
    -> (Vec<(f32, f32)>, Vec<(f32, f32)>, f32) {
    let cdf_width = res_x + 1;
    let mut cond = vec![(0.0f32, 0.0f32); cdf_width * res_y];
    let mut marg = vec![(0.0f32, 0.0f32); res_y + 1];
    for y in 0..res_y {
        let sin_theta = (PI * (y as f32 + 0.5) / res_y as f32).sin();
        let mut sum = 0.0f32;
        for x in 0..res_x {
            let p = pixels[y * res_x + x];
            let lum = p.average().max(0.0) * sin_theta;
            sum += lum;
            cond[y * cdf_width + x] = (sum, lum);
        }
        cond[y * cdf_width + res_x] = (sum, 0.0);
        if sum > 0.0 {
            for x in 0..res_x {
                cond[y * cdf_width + x].0 /= sum; }
        }
        marg[y] = (sum, sin_theta);
    }
    let total: f32 = marg[..res_y].iter().map(|m| m.0).sum();
    let mut cumulative = 0.0f32;
    for y in 0..res_y {
        cumulative += marg[y].0;
        marg[y].0 = if total > 0.0 { cumulative / total } else { 0.0 };
    }
    marg[res_y] = (1.0, 0.0);
    let average = if res_y > 0 {
        total / (res_x * res_y) as f32 * PI / 2.0 } else { 0.0 };
    (marg, cond, average)
}
pub const UPDATE_ALL: u32 = u32::MAX;
pub const LIGHT_MODIFIED: u32 = 1 << 2;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IesSlot { pub content: String, pub hash: u32, pub users: i32 }
#[derive(Clone, Debug, PartialEq)]
pub struct LightManager {
    pub need_update_background: bool,
    pub ies_slots: Vec<Option<IesSlot>>,
    pub last_background_enabled: bool,
    pub last_background_resolution: i32,
    pub update_flags: u32 }
impl Default for LightManager {
    fn default() -> Self {
        Self { need_update_background: true, ies_slots: Vec::new(),
            last_background_enabled: false,
            last_background_resolution: 0, update_flags: UPDATE_ALL } } }
fn hash_content(s: &str) -> u32 {
    let mut h = 2166136261u32;
    for b in s.bytes() { h ^= b as u32; h = h.wrapping_mul(16777619); }
    h
}
impl LightManager {
    pub fn new() -> Self { Self::default() }
    pub fn add_ies(&mut self, content: &str) -> i32 {
        let hash = hash_content(content);
        for (i, slot) in self.ies_slots.iter_mut().enumerate() {
            if let Some(slot) = slot {
                if slot.hash == hash && slot.content == content {
                    slot.users += 1;
                    return i as i32;
                }
            }
        }
        for (i, slot) in self.ies_slots.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = Some(IesSlot { content: content.into(), hash,
                                       users: 1 });
                return i as i32;
            }
        }
        self.ies_slots.push(Some(IesSlot {
            content: content.into(), hash, users: 1 }));
        self.ies_slots.len() as i32 - 1
    }
    pub fn remove_ies(&mut self, slot: i32) {
        if slot < 0 { return; }
        if let Some(entry) = self.ies_slots.get_mut(slot as usize) {
            if let Some(ies) = entry {
                ies.users -= 1;
                if ies.users <= 0 { *entry = None; }
            }
        }
    }
    pub fn has_background_light(&self, lights: &[Light]) -> bool {
        lights.iter().any(|l| l.is_background_light() && l.is_enabled) }
    /// Enable/disable lights by contribution; returns enabled count.
    pub fn test_enabled_lights(&mut self, lights: &mut [Light],
        transforms: &[Transform], default_emission: Float3,
        background_shader_spatial_varying: bool) -> usize {
        let mut has_portal = false;
        let mut num_lights = 0usize;
        for (i, light) in lights.iter_mut().enumerate() {
            let tfm = transforms.get(i).copied().unwrap_or_default();
            light.is_enabled =
                light.has_contribution(&tfm, default_emission);
            has_portal |= light.is_portal_light();
            if light.is_enabled { num_lights += 1; }
        }
        let mut background_enabled = false;
        let mut background_resolution = 0;
        for light in lights.iter_mut() {
            if light.is_background_light() {
                light.is_enabled = has_portal
                    || (light.use_mis
                        && background_shader_spatial_varying);
                if light.is_enabled {
                    background_enabled = true;
                    background_resolution = light.map_resolution;
                }
            }
        }
        if self.last_background_enabled != background_enabled
            || self.last_background_resolution != background_resolution {
            self.last_background_enabled = background_enabled;
            self.last_background_resolution = background_resolution;
            self.need_update_background = true;
        }
        num_lights
    }
    /// (num_lights, num_distant, num_background, num_portals, portal_offset)
    pub fn count_lights(&self, lights: &[Light])
        -> (usize, usize, usize, usize, usize) {
        let (mut n, mut distant, mut background, mut portals) =
            (0, 0, 0, 0);
        for light in lights {
            if light.is_enabled && !light.is_portal_light() {
                n += 1;
                if light.is_distant_light() { distant += 1; }
                if light.is_background_light() { background += 1; }
            }
            if light.is_portal_light() { portals += 1; }
        }
        (n, distant, background, portals, n)
    }
    pub fn tag_update(&mut self, flag: u32) { self.update_flags |= flag; }
    pub fn need_update(&self) -> bool { self.update_flags != 0 }
    pub fn device_free(&mut self, free_background: bool) {
        self.update_flags = UPDATE_ALL;
        if free_background { self.need_update_background = true; } }
}
/// Background map resolution choice: manual, texture, or 1024x512.
pub fn background_resolution(map_resolution: i32,
                             texture_resolution: Option<i32>) -> (i32, i32) {
    if map_resolution > 0 {
        (map_resolution, map_resolution / 2)
    } else if let Some(res) = texture_resolution {
        (res, res / 2)
    } else { (1024, 512) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn areas_and_kernel() {
        let tfm = Transform::default();
        let point = Light::default();
        assert_eq!(point.area(&tfm), 4.0);
        let mut area_light = Light { light_type: LightType::Area,
            ..Default::default() };
        assert_eq!(area_light.area(&tfm), 1.0);
        area_light.ellipse = true;
        assert!((area_light.area(&tfm) - PI/4.0).abs() < 1e-6);
        let k = Light::default().copy_to_kernel(&tfm, 0,
            SHADER_CAST_SHADOW, u32::MAX, true, u32::MAX);
        assert!((k.eval_fac - 1.0/(4.0*PI)).abs() < 1e-7);
        let sun = Light { light_type: LightType::Sun, sun_angle: 0.0,
            ..Default::default() };
        let ks = sun.copy_to_kernel(&tfm, 0, 0, u32::MAX, true, u32::MAX);
        assert_eq!(ks.sun_pdf, 1.0);
    }
    #[test] fn distribution_and_manager() {
        let (dist, pdf_t, pdf_l, direct) = device_update_distribution(
            &[(0, 0, 0, 2.0), (1, 0, 0, 2.0)], 2, &[5, 6]);
        assert!(direct);
        assert_eq!(dist.len(), 5);
        assert_eq!(dist[4].totarea, 1.0);
        assert!((pdf_t - 0.125).abs() < 1e-7);
        assert!((pdf_l - 0.25).abs() < 1e-7);
        let mut m = LightManager::new();
        let slot = m.add_ies("ies-data");
        assert_eq!(m.add_ies("ies-data"), slot);
        m.remove_ies(slot);
        assert!(m.ies_slots[slot as usize].is_some());
        m.remove_ies(slot);
        assert!(m.ies_slots[slot as usize].is_none());
        assert_eq!(background_resolution(0, None), (1024, 512));
    }
}
