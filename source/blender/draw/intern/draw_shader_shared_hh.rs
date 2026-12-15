// Rust port of the host/shader shared draw records.
//
// These structs are uploaded to uniform/storage buffers and read by
// shaders, so field order and padding match the upstream
// `[[host_shared]]` layouts. Matrices are column-major: `m[col][row]`,
// matching Blender's `float4x4` indexing (`m[3]` is translation).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_shader_shared.hh";
pub const ORIGINAL_LINES: u32 = 666;
pub const STATUS: &str = "written";

pub const DRW_RESOURCE_CHUNK_LEN: i32 = 512;
pub const DRW_GRID_PER_VOLUME_MAX: usize = 16;
pub const DRW_ATTRIBUTE_PER_CURVES_MAX: usize = 15;

/// Single-view default; multi-view builds define a larger length and
/// pack the view id into the low bits of the resource id.
pub const DRW_VIEW_LEN: u32 = 1;
pub const DRW_VIEW_SHIFT: u32 = 0;

/// Shift needed to pack `view_len` views into a resource id.
pub const fn drw_view_shift(view_len: u32) -> u32 {
    if view_len > 32 {
        6
    } else if view_len > 16 {
        5
    } else if view_len > 8 {
        4
    } else if view_len > 4 {
        3
    } else if view_len > 2 {
        2
    } else {
        1
    }
}

pub const fn drw_view_mask(view_len: u32) -> u32 {
    !(0xFFFF_FFFFu32 << drw_view_shift(view_len))
}

pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
pub type Float3x3 = [[f32; 3]; 3];
pub type Float4x4 = [[f32; 4]; 4];

pub const IDENTITY4: Float4x4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

pub fn dot3(a: Float3, b: Float3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn sub3(a: Float3, b: Float3) -> Float3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn length3(a: Float3) -> f32 {
    dot3(a, a).sqrt()
}
pub fn normalize3(a: Float3) -> Float3 {
    let len = length3(a);
    if len == 0.0 {
        return a;
    }
    [a[0] / len, a[1] / len, a[2] / len]
}
pub fn xyz(v: Float4) -> Float3 {
    [v[0], v[1], v[2]]
}

/// Matrix times column vector.
pub fn mul_mat4_vec4(m: &Float4x4, v: Float4) -> Float4 {
    let mut out = [0.0; 4];
    for row in 0..4 {
        out[row] = m[0][row] * v[0] + m[1][row] * v[1] + m[2][row] * v[2] + m[3][row] * v[3];
    }
    out
}

/// Matrix product `a * b` (apply `b` first).
pub fn mul_mat4(a: &Float4x4, b: &Float4x4) -> Float4x4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        out[col] = mul_mat4_vec4(a, b[col]);
    }
    out
}

pub fn transform_point(m: &Float4x4, p: Float3) -> Float3 {
    xyz(mul_mat4_vec4(m, [p[0], p[1], p[2], 1.0]))
}

pub fn to_float3x3(m: &Float4x4) -> Float3x3 {
    [
        [m[0][0], m[0][1], m[0][2]],
        [m[1][0], m[1][1], m[1][2]],
        [m[2][0], m[2][1], m[2][2]],
    ]
}

pub fn transpose3(m: &Float3x3) -> Float3x3 {
    let mut out = [[0.0; 3]; 3];
    for col in 0..3 {
        for row in 0..3 {
            out[col][row] = m[row][col];
        }
    }
    out
}

pub fn mul_mat3_vec3(m: &Float3x3, v: Float3) -> Float3 {
    let mut out = [0.0; 3];
    for row in 0..3 {
        out[row] = m[0][row] * v[0] + m[1][row] * v[1] + m[2][row] * v[2];
    }
    out
}

/// Values that can be remapped between screen UV and NDC space.
pub trait ScreenNdc: Copy {
    fn screen_to_ndc(self) -> Self;
    fn ndc_to_screen(self) -> Self;
}
impl ScreenNdc for f32 {
    fn screen_to_ndc(self) -> Self {
        self * 2.0 - 1.0
    }
    fn ndc_to_screen(self) -> Self {
        self * 0.5 + 0.5
    }
}
impl ScreenNdc for Float2 {
    fn screen_to_ndc(self) -> Self {
        [self[0].screen_to_ndc(), self[1].screen_to_ndc()]
    }
    fn ndc_to_screen(self) -> Self {
        [self[0].ndc_to_screen(), self[1].ndc_to_screen()]
    }
}
impl ScreenNdc for Float3 {
    fn screen_to_ndc(self) -> Self {
        [self[0].screen_to_ndc(), self[1].screen_to_ndc(), self[2].screen_to_ndc()]
    }
    fn ndc_to_screen(self) -> Self {
        [self[0].ndc_to_screen(), self[1].ndc_to_screen(), self[2].ndc_to_screen()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct FrustumCorners {
    pub corners: [Float4; 8],
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct FrustumPlanes {
    /// Left, right, bottom, top, near, far.
    pub planes: [Float4; 6],
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct ViewCullingData {
    pub frustum_corners: FrustumCorners,
    pub frustum_planes: FrustumPlanes,
    /// Center xyz, radius w.
    pub bound_sphere: Float4,
}

impl Default for ViewCullingData {
    fn default() -> Self {
        Self {
            frustum_corners: FrustumCorners { corners: [[0.0; 4]; 8] },
            frustum_planes: FrustumPlanes { planes: [[0.0; 4]; 6] },
            bound_sphere: [0.0; 4],
        }
    }
}

/// View/projection matrices and the space conversions shaders use.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct ViewMatrices {
    pub viewmat: Float4x4,
    pub viewinv: Float4x4,
    pub winmat: Float4x4,
    pub wininv: Float4x4,
}

impl Default for ViewMatrices {
    fn default() -> Self {
        Self { viewmat: IDENTITY4, viewinv: IDENTITY4, winmat: IDENTITY4, wininv: IDENTITY4 }
    }
}

impl ViewMatrices {
    pub fn is_perspective(&self) -> bool {
        self.winmat[3][3] == 0.0
    }
    /// View forward, pointing towards the viewer.
    pub fn forward(&self) -> Float3 {
        xyz(self.viewinv[2])
    }
    pub fn up(&self) -> Float3 {
        xyz(self.viewinv[1])
    }
    pub fn right(&self) -> Float3 {
        xyz(self.viewinv[0])
    }
    pub fn position(&self) -> Float3 {
        xyz(self.viewinv[3])
    }
    /// Positive distance in front of the view origin.
    pub fn z_distance(&self, p: Float3) -> f32 {
        let f = self.forward();
        dot3(sub3(p, self.position()), [-f[0], -f[1], -f[2]])
    }
    pub fn far(&self) -> f32 {
        if self.is_perspective() {
            -self.winmat[3][2] / (self.winmat[2][2] + 1.0)
        } else {
            -(self.winmat[3][2] - 1.0) / self.winmat[2][2]
        }
    }
    pub fn near(&self) -> f32 {
        if self.is_perspective() {
            -self.winmat[3][2] / (self.winmat[2][2] - 1.0)
        } else {
            -(self.winmat[3][2] + 1.0) / self.winmat[2][2]
        }
    }
    pub fn world_incident_vector(&self, p: Float3) -> Float3 {
        if self.is_perspective() {
            normalize3(sub3(self.position(), p))
        } else {
            self.forward()
        }
    }
    pub fn view_incident_vector(&self, vp: Float3) -> Float3 {
        if self.is_perspective() {
            normalize3([-vp[0], -vp[1], -vp[2]])
        } else {
            [0.0, 0.0, 1.0]
        }
    }
    pub fn screen_to_ndc<T: ScreenNdc>(&self, ss: T) -> T {
        ss.screen_to_ndc()
    }
    pub fn ndc_to_screen<T: ScreenNdc>(&self, ndc: T) -> T {
        ndc.ndc_to_screen()
    }
    pub fn normal_view_to_world(&self, vn: Float3) -> Float3 {
        mul_mat3_vec3(&to_float3x3(&self.viewinv), vn)
    }
    pub fn normal_world_to_view(&self, n: Float3) -> Float3 {
        mul_mat3_vec3(&to_float3x3(&self.viewmat), n)
    }
    pub fn perspective_divide(&self, hs: Float4) -> Float3 {
        [hs[0] / hs[3], hs[1] / hs[3], hs[2] / hs[3]]
    }
    pub fn point_view_to_world(&self, vp: Float3) -> Float3 {
        transform_point(&self.viewinv, vp)
    }
    pub fn point_view_to_homogenous(&self, vp: Float3) -> Float4 {
        mul_mat4_vec4(&self.winmat, [vp[0], vp[1], vp[2], 1.0])
    }
    pub fn point_homogeneous_to_view(&self, hp: Float4) -> Float3 {
        xyz(mul_mat4_vec4(&self.wininv, hp))
    }
    pub fn point_view_to_ndc(&self, vp: Float3) -> Float3 {
        self.perspective_divide(self.point_view_to_homogenous(vp))
    }
    pub fn point_world_to_view(&self, p: Float3) -> Float3 {
        transform_point(&self.viewmat, p)
    }
    pub fn point_world_to_homogenous(&self, p: Float3) -> Float4 {
        mul_mat4_vec4(&self.winmat, mul_mat4_vec4(&self.viewmat, [p[0], p[1], p[2], 1.0]))
    }
    pub fn point_homogeneous_to_world(&self, hp: Float4) -> Float3 {
        self.point_view_to_world(self.point_homogeneous_to_view(hp))
    }
    pub fn point_world_to_ndc(&self, p: Float3) -> Float3 {
        self.perspective_divide(self.point_world_to_homogenous(p))
    }
    pub fn point_ndc_to_view(&self, ss: Float3) -> Float3 {
        self.perspective_divide(mul_mat4_vec4(&self.wininv, [ss[0], ss[1], ss[2], 1.0]))
    }
    pub fn point_ndc_to_world(&self, ss: Float3) -> Float3 {
        self.point_view_to_world(self.point_ndc_to_view(ss))
    }
    pub fn point_view_to_screen(&self, vp: Float3) -> Float3 {
        self.ndc_to_screen(self.point_view_to_ndc(vp))
    }
    pub fn point_world_to_screen(&self, p: Float3) -> Float3 {
        self.ndc_to_screen(self.point_world_to_ndc(p))
    }
    pub fn point_screen_to_view(&self, ss: Float3) -> Float3 {
        self.point_ndc_to_view(self.screen_to_ndc(ss))
    }
    pub fn point_screen_to_world(&self, ss: Float3) -> Float3 {
        self.point_view_to_world(self.point_screen_to_view(ss))
    }
    pub fn depth_view_to_screen(&self, v_depth: f32) -> f32 {
        self.point_view_to_screen([0.0, 0.0, v_depth])[2]
    }
    pub fn depth_screen_to_view(&self, ss_depth: f32) -> f32 {
        self.point_screen_to_view([0.0, 0.0, ss_depth])[2]
    }
}

/// Per-object model matrices.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct ObjectMatrices {
    pub model: Float4x4,
    pub model_inverse: Float4x4,
}

impl Default for ObjectMatrices {
    fn default() -> Self {
        Self { model: IDENTITY4, model_inverse: IDENTITY4 }
    }
}

impl ObjectMatrices {
    /// Normal matrix: transpose of the inverse model 3x3.
    pub fn normal(&self) -> Float3x3 {
        transpose3(&to_float3x3(&self.model_inverse))
    }
    pub fn normal_inverse(&self) -> Float3x3 {
        transpose3(&to_float3x3(&self.model))
    }
    pub fn normal_object_to_world(&self, ln: Float3) -> Float3 {
        mul_mat3_vec3(&self.normal(), ln)
    }
    pub fn normal_world_to_object(&self, n: Float3) -> Float3 {
        mul_mat3_vec3(&self.normal_inverse(), n)
    }
    pub fn normal_object_to_view(&self, view: &ViewMatrices, ln: Float3) -> Float3 {
        mul_mat3_vec3(&to_float3x3(&view.viewmat), self.normal_object_to_world(ln))
    }
    pub fn normal_view_to_object(&self, view: &ViewMatrices, vn: Float3) -> Float3 {
        mul_mat3_vec3(
            &self.normal_inverse(),
            mul_mat3_vec3(&to_float3x3(&view.viewinv), vn),
        )
    }
    pub fn point_object_to_world(&self, lp: Float3) -> Float3 {
        transform_point(&self.model, lp)
    }
    pub fn point_world_to_object(&self, p: Float3) -> Float3 {
        transform_point(&self.model_inverse, p)
    }
    pub fn point_object_to_view(&self, view: &ViewMatrices, lp: Float3) -> Float3 {
        transform_point(&view.viewmat, self.point_object_to_world(lp))
    }
    pub fn point_view_to_object(&self, view: &ViewMatrices, vp: Float3) -> Float3 {
        self.point_world_to_object(view.point_view_to_world(vp))
    }
    pub fn point_object_to_homogenous(&self, view: &ViewMatrices, lp: Float3) -> Float4 {
        view.point_world_to_homogenous(self.point_object_to_world(lp))
    }
    pub fn point_object_to_ndc(&self, view: &ViewMatrices, lp: Float3) -> Float3 {
        view.perspective_divide(self.point_object_to_homogenous(view, lp))
    }
}

pub type EObjectInfoFlag = u32;
pub const OBJECT_SELECTED: EObjectInfoFlag = 1 << 0;
pub const OBJECT_FROM_DUPLI: EObjectInfoFlag = 1 << 1;
pub const OBJECT_FROM_SET: EObjectInfoFlag = 1 << 2;
pub const OBJECT_ACTIVE: EObjectInfoFlag = 1 << 3;
pub const OBJECT_NEGATIVE_SCALE: EObjectInfoFlag = 1 << 4;
pub const OBJECT_HOLDOUT: EObjectInfoFlag = 1 << 5;
pub const OBJECT_ACTIVE_EDIT_MODE: EObjectInfoFlag = 1 << 6;
/// Skipped-info marker; chosen so it cannot affect culling.
pub const OBJECT_NO_INFO: EObjectInfoFlag = !OBJECT_HOLDOUT;

/// Per-object info record. `orco_add`/`orco_mul` are packed float3s,
/// each followed by a word of attribute bookkeeping.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct ObjectInfos {
    pub orco_add: Float3,
    pub object_attrs_offset: u32,
    pub orco_mul: Float3,
    pub object_attrs_len: u32,
    pub ob_color: Float4,
    pub index: u32,
    /// Light-linking membership: receiver set in the low byte,
    /// blocker set in the next byte.
    pub light_and_shadow_set_membership: u32,
    pub random: f32,
    pub flag: EObjectInfoFlag,
    pub shadow_terminator_normal_offset: f32,
    pub shadow_terminator_geometry_offset: f32,
    pub _pad1: f32,
    pub _pad2: f32,
}

impl Default for ObjectInfos {
    fn default() -> Self {
        Self {
            orco_add: [0.0; 3],
            object_attrs_offset: 0,
            orco_mul: [0.0; 3],
            object_attrs_len: 0,
            ob_color: [0.0; 4],
            index: 0,
            light_and_shadow_set_membership: 0,
            random: 0.0,
            flag: OBJECT_NO_INFO,
            shadow_terminator_normal_offset: 0.0,
            shadow_terminator_geometry_offset: 0.0,
            _pad1: 0.0,
            _pad2: 0.0,
        }
    }
}

pub fn receiver_light_set_get(infos: &ObjectInfos) -> u32 {
    infos.light_and_shadow_set_membership & 0xFF
}
pub fn blocker_shadow_set_get(infos: &ObjectInfos) -> u32 {
    (infos.light_and_shadow_set_membership >> 8) & 0xFF
}

/// Object bounds for GPU culling. Corners are bbox vertices
/// (0, 4, 3, 1) in local space on upload, later expanded on GPU.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct ObjectBounds {
    pub bounding_corners: [Float4; 4],
    pub bounding_sphere: Float4,
}

impl Default for ObjectBounds {
    fn default() -> Self {
        Self {
            bounding_corners: [[f32::NAN; 4]; 4],
            bounding_sphere: [f32::NAN, f32::NAN, f32::NAN, -1.0],
        }
    }
}

impl ObjectBounds {
    pub fn inner_sphere_radius(&self) -> f32 {
        self.bounding_corners[3][3]
    }
    pub fn inner_sphere_radius_set(&mut self, value: f32) {
        self.bounding_corners[3][3] = value;
    }
}

/// Corners are usable (sphere may not be computed yet).
pub fn drw_bounds_corners_are_valid(bounds: &ObjectBounds) -> bool {
    bounds.bounding_sphere[3] != -1.0
}
/// Bounds are ready for culling.
pub fn drw_bounds_are_valid(bounds: &ObjectBounds) -> bool {
    bounds.bounding_sphere[3] >= 0.0
}

/// Affine range used to pack values known to lie in `[add, add+mul]`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ScalingRange {
    pub range_add: Float3,
    pub _pad0: f32,
    pub range_mul: Float3,
    pub _pad1: f32,
}

impl ScalingRange {
    pub fn scale_from_unit(&self, value: Float3) -> Float3 {
        [
            value[0] * self.range_mul[0] + self.range_add[0],
            value[1] * self.range_mul[1] + self.range_add[1],
            value[2] * self.range_mul[2] + self.range_add[2],
        ]
    }
    pub fn scale_to_unit(&self, value: Float3) -> Float3 {
        let mut out = [0.0; 3];
        for i in 0..3 {
            let reciprocal = if self.range_mul[i] == 0.0 { 1.0 } else { 1.0 / self.range_mul[i] };
            out[i] = ((value[i] - self.range_add[i]) * reciprocal).clamp(0.0, 1.0);
        }
        out
    }
}

/// Unpacking ranges for quantized Gaussian-splat data.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct GSplatInfos {
    pub splat_mean_range: ScalingRange,
    pub splat_scale_range: ScalingRange,
    pub radiance_base_range: ScalingRange,
    pub radiance_sh_range: ScalingRange,
}

/// Per-volume grid transforms and shading scales.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct VolumeInfos {
    pub grids_xform: [Float4x4; DRW_GRID_PER_VOLUME_MAX],
    pub color_mul: Float4,
    pub density_scale: f32,
    pub temperature_mul: f32,
    pub temperature_bias: f32,
    pub _pad: f32,
}

impl Default for VolumeInfos {
    fn default() -> Self {
        Self {
            grids_xform: [IDENTITY4; DRW_GRID_PER_VOLUME_MAX],
            color_mul: [0.0; 4],
            density_scale: 0.0,
            temperature_mul: 0.0,
            temperature_bias: 0.0,
            _pad: 0.0,
        }
    }
}

/// Curves tessellation parameters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct CurvesInfos {
    /// One bit per attribute: set means point domain.
    pub is_point_attribute: u32,
    pub vertex_per_segment: u32,
    pub half_cylinder_face_count: u32,
    pub _pad0: u32,
}

/// One object attribute value, packed to 20 bytes (4-byte alignment).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ObjectAttribute {
    pub data_x: f32,
    pub data_y: f32,
    pub data_z: f32,
    pub data_w: f32,
    pub hash_code: u32,
}

impl ObjectAttribute {
    pub fn data(&self) -> Float4 {
        [self.data_x, self.data_y, self.data_z, self.data_w]
    }
    pub fn set_data(&mut self, data: Float4) {
        self.data_x = data[0];
        self.data_y = data[1];
        self.data_z = data[2];
        self.data_w = data[3];
    }
}

/// One view-layer attribute value. `buffer_length` is only meaningful
/// in the first record of the buffer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct LayerAttribute {
    pub data: Float4,
    pub hash_code: u32,
    pub buffer_length: u32,
    pub _pad1: u32,
    pub _pad2: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    #[test]
    fn shared_layout_sizes() {
        assert_eq!(size_of::<FrustumCorners>(), 128);
        assert_eq!(size_of::<FrustumPlanes>(), 96);
        assert_eq!(size_of::<ViewCullingData>(), 240);
        assert_eq!(size_of::<ViewMatrices>(), 256);
        assert_eq!(size_of::<ObjectMatrices>(), 128);
        assert_eq!(size_of::<ObjectInfos>(), 80);
        assert_eq!(size_of::<ObjectBounds>(), 80);
        assert_eq!(size_of::<ScalingRange>(), 32);
        assert_eq!(size_of::<GSplatInfos>(), 128);
        assert_eq!(size_of::<VolumeInfos>(), 1056);
        assert_eq!(size_of::<CurvesInfos>(), 16);
        assert_eq!(size_of::<ObjectAttribute>(), 20);
        assert_eq!(size_of::<LayerAttribute>(), 32);
    }

    #[test]
    fn view_shift_table() {
        assert_eq!(drw_view_shift(1), 1);
        assert_eq!(drw_view_shift(2), 1);
        assert_eq!(drw_view_shift(3), 2);
        assert_eq!(drw_view_shift(64), 6);
        assert_eq!(drw_view_mask(64), 0x3F);
    }

    #[test]
    fn identity_view_transforms() {
        let view = ViewMatrices::default();
        assert!(!view.is_perspective());
        assert_eq!(view.point_world_to_ndc([0.5, -0.5, 0.0]), [0.5, -0.5, 0.0]);
        assert_eq!(view.point_world_to_screen([0.0, 0.0, 0.0]), [0.5, 0.5, 0.5]);
        assert_eq!(view.screen_to_ndc(0.25f32), -0.5);
        assert_eq!(view.ndc_to_screen([0.0, 1.0]), [0.5, 1.0]);
        assert_eq!(view.forward(), [0.0, 0.0, 1.0]);
        assert_eq!(view.z_distance([0.0, 0.0, -3.0]), 3.0);
    }

    #[test]
    fn perspective_near_far() {
        // Standard perspective winmat for near=0.1, far=100 (column-major).
        let mut view = ViewMatrices::default();
        let (near, far) = (0.1f32, 100.0f32);
        view.winmat = [[0.0; 4]; 4];
        view.winmat[0][0] = 1.0;
        view.winmat[1][1] = 1.0;
        view.winmat[2][2] = -(far + near) / (far - near);
        view.winmat[2][3] = -1.0;
        view.winmat[3][2] = -2.0 * far * near / (far - near);
        assert!(view.is_perspective());
        // Upstream `near()`/`far()` return signed view-space Z of the
        // clip planes (`-winmat[3][2] / (winmat[2][2] -/+ 1)`), i.e.
        // -near / -far for this winmat; callers negate for distances.
        assert!((view.near() + near).abs() < 1e-5);
        assert!((view.far() + far).abs() < 1e-3);
    }

    #[test]
    fn bounds_validity_and_scaling() {
        let mut bounds = ObjectBounds::default();
        assert!(!drw_bounds_corners_are_valid(&bounds));
        bounds.bounding_sphere[3] = 0.0;
        assert!(drw_bounds_corners_are_valid(&bounds));
        assert!(drw_bounds_are_valid(&bounds));
        bounds.bounding_sphere[3] = 2.0;
        assert!(drw_bounds_are_valid(&bounds));

        let range = ScalingRange { range_add: [10.0, 0.0, -1.0], range_mul: [4.0, 0.0, 2.0], ..Default::default() };
        assert_eq!(range.scale_from_unit([0.5, 0.5, 0.5]), [12.0, 0.0, 0.0]);
        assert_eq!(range.scale_to_unit([12.0, 5.0, 0.0]), [0.5, 1.0, 0.5]);
    }

    #[test]
    fn light_set_bytes() {
        let infos = ObjectInfos { light_and_shadow_set_membership: 0x1234, ..Default::default() };
        assert_eq!(receiver_light_set_get(&infos), 0x34);
        assert_eq!(blocker_shadow_set_get(&infos), 0x12);
        assert_eq!(OBJECT_NO_INFO, !OBJECT_HOLDOUT);
    }
}
