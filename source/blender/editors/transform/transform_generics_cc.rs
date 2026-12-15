//! Rust equivalent of Blender `transform_generics.cc`: TransInfo init/reset/
//! post lifecycle, center calculation (bounds/median/cursor/active/local),
//! z-factor, proportional-editing falloff ratios, element restore, external
//! rotation application and mouse-delta-to-world direction. Stand-in types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_generics.cc";
pub const ORIGINAL_LINES: u32 = 1566;
pub const STATUS: &str = "written-partial: context/operator/RNA reads and draw-handle teardown are stand-ins";

pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY3: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
pub const IDENTITY4: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

pub const T_PROP_EDIT: u32 = 1 << 4;
pub const T_PROP_CONNECTED: u32 = 1 << 5;
pub const T_NO_CONSTRAINT: u32 = 1 << 2;
pub const T_NULL_ONE: u32 = 1 << 3;
pub const TD_SELECTED: u32 = 1 << 0;
pub const TD_SKIP: u32 = 1 << 7;
pub const TD_NOCENTER: u32 = 1 << 5;
pub const CTX_CURSOR: u32 = 1 << 1;
pub const CTX_NO_PET: u32 = 1 << 11;
pub const CTX_VIEW2D_EDGE_PAN: u32 = 1 << 15;
pub const T_NO_CURSOR_WRAP: u32 = 1 << 23;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Around {
    #[default]
    CenterBounds = 0,
    CenterMedian = 1,
    Cursor = 2,
    LocalOrigins = 3,
    Active = 4,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum PropMode {
    #[default]
    Smooth = 0,
    Sphere = 1,
    Root = 2,
    InverseSquare = 3,
    Sharp = 4,
    Linear = 5,
    Constant = 6,
    Random = 7,
}
impl PropMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sharp => "Sharp",
            Self::Smooth => "Smooth",
            Self::Root => "Root",
            Self::Linear => "Linear",
            Self::Constant => "Constant",
            Self::Sphere => "Sphere",
            Self::Random => "Random",
            Self::InverseSquare => "Inverse Square",
        }
    }
    /// Falloff factor for normalized distance `dist` in [0, 1]
    /// (1 at center, 0 at proportional size edge).
    pub fn factor(self, dist: f32, random01: f32) -> f32 {
        let d = dist.max(0.0);
        match self {
            Self::Sharp => d * d,
            Self::Smooth => (3.0 * d * d - 2.0 * d * d * d).min(1.0),
            Self::Root => d.sqrt(),
            Self::Linear => d,
            Self::Constant => 1.0,
            Self::Sphere => (2.0 * d - d * d).max(0.0).sqrt(),
            Self::Random => random01 * d,
            Self::InverseSquare => d * (2.0 - d),
        }
    }
}

pub fn add3(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn scale3(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn dot3(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn normalize3(a: Vec3) -> Vec3 {
    let l = dot3(a, a).sqrt();
    if l > f32::EPSILON { scale3(a, 1.0 / l) } else { a }
}
pub fn mul_m4_v3(m: &Mat4, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2] + m[3][0],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2] + m[3][1],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2] + m[3][2],
    ]
}
pub fn mul_m3_v3(m: &Mat3, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
    ]
}
pub fn mul_m3_m3m3(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = a[0][j] * b[i][0] + a[1][j] * b[i][1] + a[2][j] * b[i][2];
        }
    }
    r
}
pub fn normalize_m3(m: &Mat3) -> Mat3 {
    [normalize3(m[0]), normalize3(m[1]), normalize3(m[2])]
}
pub fn quat_normalize(q: Vec4) -> Vec4 {
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l > f32::EPSILON {
        [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
    } else {
        [1.0, 0.0, 0.0, 0.0]
    }
}
pub fn quat_mul(a: Vec4, b: Vec4) -> Vec4 {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}
pub fn mat3_to_quat(m: &Mat3) -> Vec4 {
    let (m00, m11, m22) = (m[0][0], m[1][1], m[2][2]);
    let trace = m00 + m11 + m22;
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [s / 4.0, (m[1][2] - m[2][1]) / s, (m[2][0] - m[0][2]) / s, (m[0][1] - m[1][0]) / s]
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [(m[1][2] - m[2][1]) / s, s / 4.0, (m[1][0] + m[0][1]) / s, (m[2][0] + m[0][2]) / s]
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [(m[2][0] - m[0][2]) / s, (m[1][0] + m[0][1]) / s, s / 4.0, (m[2][1] + m[1][2]) / s]
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [(m[0][1] - m[1][0]) / s, (m[2][0] + m[0][2]) / s, (m[2][1] + m[1][2]) / s, s / 4.0]
    };
    quat_normalize(q)
}

#[derive(Clone, Debug, Default)]
pub struct CustomData {
    pub data: Option<Vec<u8>>,
    pub use_free: bool,
    pub has_free_cb: bool,
}
impl CustomData {
    pub fn free(&mut self) {
        self.data = None;
        self.use_free = false;
    }
}
#[derive(Clone, Debug, Default)]
pub struct CustomDataContainer {
    pub mode: CustomData,
    pub type_data: CustomData,
}

#[derive(Clone, Copy, Debug)]
pub struct TransData {
    pub flag: u32,
    pub loc: Vec3,
    pub iloc: Vec3,
    pub center: Vec3,
    pub val: Option<f32>,
    pub ival: f32,
    pub dist: f32,
    pub rdist: f32,
    pub factor: f32,
    pub protectflag: i16,
}
impl Default for TransData {
    fn default() -> Self {
        Self {
            flag: 0,
            loc: [0.0; 3],
            iloc: [0.0; 3],
            center: [0.0; 3],
            val: None,
            ival: 0.0,
            dist: 0.0,
            rdist: 0.0,
            factor: 1.0,
            protectflag: 0,
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct TransDataMirror {
    pub loc: Vec3,
    pub iloc: Vec3,
    pub center: Vec3,
    pub flag: u32,
}
#[derive(Clone, Copy, Debug)]
pub struct TransDataExtension {
    pub drot: Vec3,
    pub dquat: Vec4,
    pub dscale: Vec3,
    pub rot: Option<Vec3>,
    pub irot: Vec3,
    pub quat: Option<Vec4>,
    pub iquat: Vec4,
    pub scale: Option<Vec3>,
    pub iscale: Vec3,
    pub rot_order: i32,
}
impl Default for TransDataExtension {
    fn default() -> Self {
        Self {
            drot: [0.0; 3],
            dquat: [1.0, 0.0, 0.0, 0.0],
            dscale: [1.0; 3],
            rot: None,
            irot: [0.0; 3],
            quat: None,
            iquat: [1.0, 0.0, 0.0, 0.0],
            scale: None,
            iscale: [1.0; 3],
            rot_order: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TransDataContainer {
    pub data: Vec<TransData>,
    pub data_ext: Vec<TransDataExtension>,
    pub data_mirror: Vec<TransDataMirror>,
    pub mat: Mat4,
    pub imat: Mat4,
    pub center_local: Vec3,
    pub use_local_mat: bool,
    pub custom: CustomDataContainer,
    pub obedit: Option<u64>,
}
impl Default for TransDataContainer {
    fn default() -> Self {
        Self {
            data: Vec::new(),
            data_ext: Vec::new(),
            data_mirror: Vec::new(),
            mat: IDENTITY4,
            imat: IDENTITY4,
            center_local: [0.0; 3],
            use_local_mat: false,
            custom: CustomDataContainer::default(),
            obedit: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TransInfo {
    pub containers: Vec<TransDataContainer>,
    pub options: u32,
    pub flag: u32,
    pub mode: i32,
    pub around: Around,
    pub center_global: Vec3,
    pub center2d: Vec2,
    pub aspect: Vec3,
    pub prop_size: f32,
    pub prop_mode: PropMode,
    pub proptext: String,
    pub zfac: f32,
    pub viewinv: Mat4,
    pub orient_matrices: [Mat3; 3],
    pub custom: CustomDataContainer,
    pub cursor_location: Vec3,
    pub active_center: Option<Vec3>,
    pub is_2d_edit: bool,
    pub rng_state: u64,
}
impl Default for TransInfo {
    fn default() -> Self {
        Self {
            containers: Vec::new(),
            options: 0,
            flag: 0,
            mode: 0,
            around: Around::CenterBounds,
            center_global: [0.0; 3],
            center2d: [0.0; 2],
            aspect: [1.0; 3],
            prop_size: 1.0,
            prop_mode: PropMode::Smooth,
            proptext: String::new(),
            zfac: 1.0,
            viewinv: IDENTITY4,
            orient_matrices: [IDENTITY3; 3],
            custom: CustomDataContainer::default(),
            cursor_location: [0.0; 3],
            active_center: None,
            is_2d_edit: false,
            rng_state: 0x9e37_79b9_7f4a_7c15,
        }
    }
}
impl TransInfo {
    pub fn next_random01(&mut self) -> f32 {
        // xorshift64* stand-in for BLI RNG.
        let mut x = self.rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng_state = x;
        let v = x.wrapping_mul(0x2545_f491_4f6c_dd1d);
        (v >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn data_len_all(&self) -> usize {
        self.containers.iter().map(|c| c.data.len()).sum()
    }
}

pub fn free_trans_custom_data(custom: &mut CustomData) {
    custom.free();
}
pub fn free_trans_custom_data_container(container: &mut CustomDataContainer) {
    free_trans_custom_data(&mut container.mode);
    free_trans_custom_data(&mut container.type_data);
}
pub fn free_trans_custom_data_for_mode(t: &mut TransInfo) {
    free_trans_custom_data(&mut t.custom.mode);
    for tc in t.containers.iter_mut() {
        free_trans_custom_data(&mut tc.custom.mode);
    }
}

/// Reset modal state for mode switching.
pub fn reset_trans_modal(t: &mut TransInfo) {
    free_trans_custom_data_for_mode(t);
}
/// Clear restriction flags (constraint/null-one) for a fresh mode.
pub fn reset_trans_restrictions(t: &mut TransInfo) {
    t.flag &= !(T_NO_CONSTRAINT | T_NULL_ONE);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceKind {
    View3d,
    Image,
    Graph,
    Clip,
    Sequencer,
    Other,
}
/// Pivot (`around`) selection: cursor context and bend force cursor;
/// sequencer/image/graph/clip use their own setting; default bounds center.
pub fn t_around_get(
    options: u32,
    is_bend_mode: bool,
    space: SpaceKind,
    space_around: Option<Around>,
) -> Around {
    if options & CTX_CURSOR != 0 || is_bend_mode {
        return Around::Cursor;
    }
    match space {
        SpaceKind::Image | SpaceKind::Graph | SpaceKind::Clip | SpaceKind::Sequencer => {
            space_around.unwrap_or(Around::CenterBounds)
        }
        _ => space_around.unwrap_or(Around::CenterBounds),
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct InitParams {
    pub center_override: Option<Vec3>,
    pub proportional_size: Option<f32>,
    pub proportional_falloff: Option<PropMode>,
    pub tool_prop_mode: PropMode,
    pub edge_pan: bool,
}

/// Initialize TransInfo fields that generics owns: center override scaled by
/// aspect, proportional size sanity (reset to 1 when tiny), falloff source,
/// cursor-wrap disabling under edge pan, local centers.
pub fn init_trans_info(t: &mut TransInfo, params: &InitParams) {
    t.center_global = [0.0; 3];
    if let Some(center) = params.center_override {
        t.center_global = [
            center[0] * t.aspect[0],
            center[1] * t.aspect[1],
            center[2] * t.aspect[2],
        ];
    }
    if let Some(size) = params.proportional_size {
        t.prop_size = size;
    }
    if t.prop_size < 0.00001 {
        t.prop_size = 1.0;
    }
    t.prop_mode = params.proportional_falloff.unwrap_or(params.tool_prop_mode);
    if params.edge_pan || t.options & CTX_VIEW2D_EDGE_PAN != 0 {
        t.flag |= T_NO_CURSOR_WRAP;
    }
    calculate_center_local(t, t.center_global);
}

/// Post-transform teardown: free all custom data (draw handles/cursor are
/// the caller's). Safe when nothing was selected.
pub fn post_trans(t: &mut TransInfo) {
    free_trans_custom_data_container(&mut t.custom);
    for tc in t.containers.iter_mut() {
        free_trans_custom_data_container(&mut tc.custom);
    }
}

pub fn transdata_restore_basic(loc: &mut Vec3, iloc: Vec3, val: &mut Option<f32>, ival: f32) {
    *loc = iloc;
    if val.is_some() {
        *val = Some(ival);
    }
}
pub fn restore_element(td: &mut TransData) {
    transdata_restore_basic(&mut td.loc, td.iloc, &mut td.val, td.ival);
}
pub fn restore_trans_objects(t: &mut TransInfo) {
    for tc in t.containers.iter_mut() {
        for td in tc.data.iter_mut() {
            restore_element(td);
        }
        for tdm in tc.data_mirror.iter_mut() {
            tdm.loc = tdm.iloc;
        }
    }
}

/// Global center of one element; `None` when it has no center.
pub fn transdata_center_global_get(tc: &TransDataContainer, td: &TransData) -> Option<Vec3> {
    if td.flag & TD_NOCENTER != 0 {
        return None;
    }
    if tc.use_local_mat {
        Some(mul_m4_v3(&tc.mat, td.center))
    } else {
        Some(td.center)
    }
}

pub fn calculate_center_median(t: &TransInfo) -> Vec3 {
    let mut partial = [0.0; 3];
    let mut count = 0usize;
    for tc in &t.containers {
        for td in &tc.data {
            if let Some(center) = transdata_center_global_get(tc, td) {
                partial = add3(partial, center);
                count += 1;
            }
        }
        for tdm in &tc.data_mirror {
            let center = if tc.use_local_mat { mul_m4_v3(&tc.mat, tdm.center) } else { tdm.center };
            partial = add3(partial, center);
            count += 1;
        }
    }
    if count > 0 {
        scale3(partial, 1.0 / count as f32)
    } else {
        [0.0; 3]
    }
}

pub fn calculate_center_bound(t: &TransInfo) -> Vec3 {
    let mut min = [f32::MAX; 3];
    let mut max = [-f32::MAX; 3];
    let mut any = false;
    for tc in &t.containers {
        for td in &tc.data {
            if let Some(center) = transdata_center_global_get(tc, td) {
                for i in 0..3 {
                    min[i] = min[i].min(center[i]);
                    max[i] = max[i].max(center[i]);
                }
                any = true;
            }
        }
        for tdm in &tc.data_mirror {
            let center = if tc.use_local_mat { mul_m4_v3(&tc.mat, tdm.center) } else { tdm.center };
            for i in 0..3 {
                min[i] = min[i].min(center[i]);
                max[i] = max[i].max(center[i]);
            }
            any = true;
        }
    }
    if any {
        [
            (min[0] + max[0]) * 0.5,
            (min[1] + max[1]) * 0.5,
            (min[2] + max[2]) * 0.5,
        ]
    } else {
        [0.0; 3]
    }
}

pub fn calculate_center_cursor(t: &TransInfo) -> Vec3 {
    let mut center = t.cursor_location;
    if t.is_2d_edit {
        center[2] = 0.0;
    }
    center
}
pub fn calculate_center_cursor_2d(cursor: Vec2, aspect: Vec3) -> Vec2 {
    [cursor[0] * aspect[0], cursor[1] * aspect[1]]
}
pub fn calculate_center_cursor_graph_2d(cursor_time: Option<f32>, current_frame: i32, cursor_val: f32) -> Vec2 {
    [cursor_time.unwrap_or(current_frame as f32), cursor_val]
}
pub fn calculate_center_active(t: &TransInfo, _select_only: bool) -> Option<Vec3> {
    if t.options & CTX_CURSOR != 0 {
        return None;
    }
    t.active_center
}

pub fn calculate_center_from_around(t: &TransInfo, around: Around) -> Vec3 {
    match around {
        Around::CenterBounds => calculate_center_bound(t),
        Around::CenterMedian => calculate_center_median(t),
        Around::Cursor => calculate_center_cursor(t),
        Around::LocalOrigins => calculate_center_median(t),
        Around::Active => calculate_center_active(t, false).unwrap_or_else(|| calculate_center_bound(t)),
    }
}

/// Perspective depth factor: 1/zoom in 2D spaces; supplied by view in 3D.
pub fn calculate_zfac(space: SpaceKind, zoom: f32, view_zfac: f32) -> f32 {
    match space {
        SpaceKind::Image | SpaceKind::Graph | SpaceKind::Clip | SpaceKind::Sequencer => {
            if zoom != 0.0 { 1.0 / zoom } else { 1.0 }
        }
        _ => view_zfac,
    }
}

/// Full center calculation: global center from pivot mode, 2D projection
/// supplied by caller, local centers per container.
pub fn calculate_center(t: &mut TransInfo, projected_2d: Vec2) {
    t.center_global = calculate_center_from_around(t, t.around);
    t.center2d = projected_2d;
    calculate_center_local(t, t.center_global);
}
pub fn calculate_center_2d(t: &mut TransInfo, projected_2d: Vec2) {
    t.center2d = projected_2d;
}
pub fn calculate_center_local(t: &mut TransInfo, center_global: Vec3) {
    for tc in t.containers.iter_mut() {
        tc.center_local = if tc.use_local_mat {
            mul_m4_v3(&tc.imat, center_global)
        } else {
            center_global
        };
    }
}

/// View changed during modal: refresh view orientation matrices and zfac;
/// returns the zoom ratio for mouse-factor correction.
pub fn transform_view_update(t: &mut TransInfo, new_viewinv: Mat4, new_zfac: f32) -> f32 {
    let zoom_prev = t.zfac;
    t.viewinv = new_viewinv;
    let mut view_m3 = IDENTITY3;
    for c in 0..3 {
        for r in 0..3 {
            view_m3[c][r] = new_viewinv[c][r];
        }
    }
    let view_m3 = normalize_m3(&view_m3);
    for slot in t.orient_matrices.iter_mut() {
        *slot = view_m3;
    }
    t.zfac = new_zfac;
    if zoom_prev != 0.0 {
        new_zfac / zoom_prev
    } else {
        1.0
    }
}

/// Proportional-editing ratios for every element.
pub fn calculate_prop_ratio(t: &mut TransInfo) {
    t.proptext.clear();
    if t.flag & T_PROP_EDIT == 0 || t.options & CTX_NO_PET != 0 {
        for tc in t.containers.iter_mut() {
            for td in tc.data.iter_mut() {
                td.factor = 1.0;
            }
        }
        return;
    }
    let connected = t.flag & T_PROP_CONNECTED != 0;
    let prop_size = t.prop_size;
    let prop_mode = t.prop_mode;
    // Collect randoms first to avoid borrow conflicts.
    let total: usize = t.containers.iter().map(|c| c.data.len()).sum();
    let randoms: Vec<f32> = (0..total).map(|_| t.next_random01()).collect();
    let mut ri = 0usize;
    for tc in t.containers.iter_mut() {
        for td in tc.data.iter_mut() {
            let r = randoms[ri];
            ri += 1;
            if td.flag & TD_SELECTED != 0 {
                td.factor = 1.0;
            } else if (if connected { td.dist } else { td.rdist }) > prop_size {
                td.factor = 0.0;
            } else {
                let dist = if connected {
                    (prop_size - td.dist) / prop_size
                } else {
                    (prop_size - td.rdist) / prop_size
                };
                td.factor = prop_mode.factor(dist.max(0.0), r);
            }
            debug_assert!(td.factor <= 1.0 + f32::EPSILON);
        }
    }
    t.proptext = format!("Proportional size: {prop_size:.3} ({})", prop_mode.label());
}

/// Rotate an element's extension data by `mat`, honoring delta rotation
/// (Euler drot) or delta quaternion, and protected channels via protectflag
/// bits (loc 0..2, rot 3..5, scale 6..8 in this stand-in encoding).
pub fn transform_data_ext_rotate(
    td: &TransData,
    td_ext: &mut TransDataExtension,
    mat: &Mat3,
    use_drot: bool,
) {
    let protect = td.protectflag as u32;
    if let Some(quat) = td_ext.quat {
        let delta = if use_drot {
            quat_normalize(td_ext.dquat)
        } else {
            mat3_to_quat(mat)
        };
        let mut result = quat_normalize(quat_mul(delta, quat));
        for i in 0..3 {
            if protect & (1 << (3 + i)) != 0 {
                result[i + 1] = quat[i + 1];
            }
        }
        td_ext.quat = Some(quat_normalize(result));
    }
    if let Some(rot) = td_ext.rot {
        // Euler path: rotate the axis representation through the matrix and
        // keep protected components at their initial values.
        let rotated = mul_m3_v3(mat, rot);
        let mut result = rotated;
        for i in 0..3 {
            if protect & (1 << (3 + i)) != 0 {
                result[i] = td_ext.irot[i];
            }
        }
        td_ext.rot = Some(result);
    }
    if let Some(scale) = td_ext.scale {
        let mut result = scale;
        for i in 0..3 {
            if protect & (1 << (6 + i)) != 0 {
                result[i] = td_ext.iscale[i];
            }
        }
        td_ext.scale = Some(result);
    }
    let _ = mul_m3_m3m3(mat, &IDENTITY3);
}

/// Armature object deforming a pose object, if any (stand-in lookup).
pub fn transform_object_deform_pose_armature_get(
    pose_object: Option<u64>,
    deform_armature_of: impl Fn(u64) -> Option<u64>,
) -> Option<u64> {
    pose_object.and_then(deform_armature_of)
}

/// 2D mouse delta to normalized world direction; `None` for zero delta.
pub fn mouse_delta_to_world_dir(t: &TransInfo, delta: Vec2, is_view3d: bool) -> Option<Vec3> {
    let dir = if is_view3d {
        let v = [delta[0], delta[1], 0.0];
        // viewinv rotation only (w=0 upstream).
        [
            t.viewinv[0][0] * v[0] + t.viewinv[1][0] * v[1],
            t.viewinv[0][1] * v[0] + t.viewinv[1][1] * v[1],
            t.viewinv[0][2] * v[0] + t.viewinv[1][2] * v[1],
        ]
    } else {
        [delta[0], delta[1], 0.0]
    };
    if dot3(dir, dir) <= f32::EPSILON {
        None
    } else {
        Some(normalize3(dir))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn info_with_centers(centers: &[Vec3]) -> TransInfo {
        let mut tc = TransDataContainer::default();
        tc.data = centers
            .iter()
            .map(|c| TransData { center: *c, flag: TD_SELECTED, ..Default::default() })
            .collect();
        TransInfo { containers: vec![tc], ..Default::default() }
    }
    #[test]
    fn median_and_bounds_centers() {
        let t = info_with_centers(&[[0.0, 0.0, 0.0], [2.0, 4.0, 6.0], [4.0, 4.0, 6.0]]);
        assert_eq!(calculate_center_median(&t), [2.0, 8.0 / 3.0, 4.0]);
        assert_eq!(calculate_center_bound(&t), [2.0, 2.0, 3.0]);
    }
    #[test]
    fn prop_falloff_curves() {
        assert_eq!(PropMode::Linear.factor(0.5, 0.0), 0.5);
        assert_eq!(PropMode::Sharp.factor(0.5, 0.0), 0.25);
        assert!((PropMode::Smooth.factor(0.5, 0.0) - 0.5).abs() < 1e-6);
        assert_eq!(PropMode::Constant.factor(0.1, 0.0), 1.0);
        assert!((PropMode::Sphere.factor(1.0, 0.0) - 1.0).abs() < 1e-6);
        assert!((PropMode::InverseSquare.factor(0.5, 0.0) - 0.75).abs() < 1e-6);
    }
    #[test]
    fn prop_ratio_selected_full_outside_zero() {
        let mut t = info_with_centers(&[[0.0; 3]]);
        t.flag |= T_PROP_EDIT;
        t.prop_size = 2.0;
        t.prop_mode = PropMode::Linear;
        t.containers[0].data.push(TransData { flag: 0, rdist: 1.0, ..Default::default() });
        t.containers[0].data.push(TransData { flag: 0, rdist: 3.0, ..Default::default() });
        calculate_prop_ratio(&mut t);
        assert_eq!(t.containers[0].data[0].factor, 1.0);
        assert_eq!(t.containers[0].data[1].factor, 0.5);
        assert_eq!(t.containers[0].data[2].factor, 0.0);
        assert!(t.proptext.contains("Linear"));
    }
    #[test]
    fn restore_and_reset() {
        let mut t = info_with_centers(&[[1.0, 2.0, 3.0]]);
        t.containers[0].data[0].loc = [9.0; 3];
        t.containers[0].data[0].iloc = [1.0, 2.0, 3.0];
        t.flag |= T_NO_CONSTRAINT | T_NULL_ONE;
        restore_trans_objects(&mut t);
        assert_eq!(t.containers[0].data[0].loc, [1.0, 2.0, 3.0]);
        reset_trans_restrictions(&mut t);
        assert_eq!(t.flag & (T_NO_CONSTRAINT | T_NULL_ONE), 0);
    }
    #[test]
    fn mouse_delta_world_dir() {
        let t = TransInfo::default();
        assert_eq!(mouse_delta_to_world_dir(&t, [3.0, 4.0], false), Some([0.6, 0.8, 0.0]));
        assert_eq!(mouse_delta_to_world_dir(&t, [0.0, 0.0], true), None);
    }
    #[test]
    fn init_tiny_prop_size_resets() {
        let mut t = TransInfo::default();
        init_trans_info(&mut t, &InitParams { proportional_size: Some(1e-9), ..Default::default() });
        assert_eq!(t.prop_size, 1.0);
    }
}
