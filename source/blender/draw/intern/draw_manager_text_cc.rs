// Rust port of the draw text cache and edit-mesh measure stats.
//
// Strings are queued with a 3D anchor, projected to screen space at
// draw time, and rendered with optional outline shadow. Measure
// stats walk the edit mesh (BMesh or plain mesh flavor) and queue
// edge lengths/angles, face areas/corner angles, and indices.
// Projection, font metrics, unit formatting, and theme colors are
// supplied by the caller as plain records/callbacks.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_manager_text.cc";
pub const ORIGINAL_LINES: u32 = 829;
pub const STATUS: &str = "written";

pub const DRW_TEXT_CACHE_GLOBALSPACE: i16 = 1 << 1;
pub const DRW_TEXT_CACHE_LOCALCLIP: i16 = 1 << 2;
pub const DRW_TEXT_CACHE_STRING_PTR: i16 = 1 << 3;
pub const IS_CLIPPED: i16 = 12000;

pub const V3D_OVERLAY_EDIT_EDGE_LEN: i32 = 1 << 15;
pub const V3D_OVERLAY_EDIT_EDGE_ANG: i32 = 1 << 16;
pub const V3D_OVERLAY_EDIT_FACE_ANG: i32 = 1 << 17;
pub const V3D_OVERLAY_EDIT_FACE_AREA: i32 = 1 << 18;
pub const V3D_OVERLAY_EDIT_INDICES: i32 = 1 << 19;
pub const SCE_SELECT_VERTEX: i16 = 1 << 0;
pub const SCE_SELECT_EDGE: i16 = 1 << 1;
pub const SCE_SELECT_FACE: i16 = 1 << 2;
pub const USER_UNIT_ROT_RADIANS: i32 = 2;

pub type Float3 = [f32; 3];
pub type Float4x4 = [[f32; 4]; 4];

#[derive(Clone, Debug, PartialEq)]
pub struct ViewCachedString {
    pub vec: Float3,
    pub col: [u8; 4],
    pub sco: [i16; 2],
    pub xoffs: i16,
    pub yoffs: i16,
    pub flag: i16,
    pub shadow: bool,
    pub align_center: bool,
    pub borrowed: bool,
    pub text: String,
}

impl ViewCachedString {
    pub fn color_packed(&self) -> i32 {
        i32::from_ne_bytes(self.col)
    }
}

#[derive(Clone, Debug, Default)]
pub struct DrwTextStore {
    pub cache_strings: Vec<ViewCachedString>,
}

pub fn drw_text_cache_create() -> DrwTextStore {
    DrwTextStore::default()
}

pub fn drw_text_cache_destroy(store: &mut Option<DrwTextStore>) {
    *store = None;
}

/// Queue a string. With `DRW_TEXT_CACHE_STRING_PTR` the caller keeps
/// the text alive upstream; here the text is copied either way and
/// `borrowed` records the path taken.
#[allow(clippy::too_many_arguments)]
pub fn drw_text_cache_add(
    store: &mut DrwTextStore,
    co: Float3,
    text: &str,
    xoffs: i16,
    yoffs: i16,
    flag: i16,
    col: [u8; 4],
    shadow: bool,
    align_center: bool,
) {
    store.cache_strings.push(ViewCachedString {
        vec: co,
        col,
        sco: [0, 0],
        xoffs,
        yoffs,
        flag,
        shadow,
        align_center,
        borrowed: flag & DRW_TEXT_CACHE_STRING_PTR != 0,
        text: text.to_string(),
    });
}

pub fn srgb_to_grayscale_byte(rgb: [u8; 4]) -> u8 {
    ((54 * rgb[0] as u32 + 182 * rgb[1] as u32 + 19 * rgb[2] as u32) / 255) as u8
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontShadowType {
    None,
    Outline,
}

/// One rendered string, as the font layer would receive it.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnText {
    pub text: String,
    pub position: [f32; 3],
    pub color: [f32; 4],
    pub shadow: FontShadowType,
    pub shadow_color: [f32; 4],
}

/// Render projected strings. `measure` returns (width, height) for
/// center alignment. Color/outline state is cached across strings
/// exactly like upstream: it only updates when the packed color
/// changes, starting from transparent black with a dark outline.
pub fn drw_text_cache_draw_ex<F: FnMut(&str) -> (f32, f32)>(
    store: &mut DrwTextStore,
    mut measure: F,
) -> Vec<DrawnText> {
    let mut drawn = Vec::new();
    let mut col_pack_prev: i32 = 0;
    let mut color = [0.0f32; 4];
    let outline_dark = [0.0, 0.0, 0.0, 0.8];
    let outline_light = [1.0, 1.0, 1.0, 0.8];
    let mut outline_is_dark = true;

    for vos in &mut store.cache_strings {
        if vos.sco[0] == IS_CLIPPED {
            continue;
        }
        if col_pack_prev != vos.color_packed() {
            color = [
                vos.col[0] as f32 / 255.0,
                vos.col[1] as f32 / 255.0,
                vos.col[2] as f32 / 255.0,
                vos.col[3] as f32 / 255.0,
            ];
            outline_is_dark = srgb_to_grayscale_byte(vos.col) > 96;
            col_pack_prev = vos.color_packed();
        }
        if vos.align_center {
            let (width, height) = measure(&vos.text);
            vos.xoffs -= (width / 2.0) as i16;
            vos.yoffs -= (height / 2.0) as i16;
        }
        let (shadow, shadow_color) = if vos.shadow {
            (
                FontShadowType::Outline,
                if outline_is_dark { outline_dark } else { outline_light },
            )
        } else {
            (FontShadowType::None, [0.0; 4])
        };
        drawn.push(DrawnText {
            text: vos.text.clone(),
            position: [
                (vos.sco[0] + vos.xoffs) as f32,
                (vos.sco[1] + vos.yoffs) as f32,
                2.0,
            ],
            color,
            shadow,
            shadow_color,
        });
    }
    drawn
}

/// Region/view facts for projection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextRegion {
    pub win_x: i32,
    pub win_y: i32,
    /// 2D view transform (region space), used without a 3D view.
    pub view2d_matrix: Float4x4,
    pub clipping_enabled: bool,
}

/// Project then draw. `project` maps an anchor to screen coords,
/// receiving whether global space and local clipping apply; `None`
/// means clipped. Returns the drawn strings and whether clipping
/// planes were temporarily disabled around the draw.
pub fn drw_text_cache_draw<P, M>(
    store: &mut DrwTextStore,
    region: &TextRegion,
    has_view3d: bool,
    mut project: P,
    measure: M,
) -> (Vec<DrawnText>, bool)
where
    P: FnMut(Float3, bool, bool) -> Option<[i16; 2]>,
    M: FnMut(&str) -> (f32, f32),
{
    if has_view3d {
        let mut tot = 0;
        for vos in &mut store.cache_strings {
            let global = vos.flag & DRW_TEXT_CACHE_GLOBALSPACE != 0;
            let local_clip = vos.flag & DRW_TEXT_CACHE_LOCALCLIP != 0;
            match project(vos.vec, global, local_clip) {
                Some(sco) => {
                    vos.sco = sco;
                    tot += 1;
                }
                None => vos.sco[0] = IS_CLIPPED,
            }
        }
        if tot == 0 {
            return (Vec::new(), false);
        }
        // Text ignores clipping planes while drawing.
        let toggled = region.clipping_enabled;
        (drw_text_cache_draw_ex(store, measure), toggled)
    } else {
        for vos in &mut store.cache_strings {
            let p = transform_point(&region.view2d_matrix, vos.vec);
            vos.sco = [p[0] as i16, p[1] as i16];
        }
        (drw_text_cache_draw_ex(store, measure), false)
    }
}

// ---------------------------------------------------------------------
// Measure stats
// ---------------------------------------------------------------------

pub fn transform_point(m: &Float4x4, p: Float3) -> Float3 {
    let mut out = [0.0; 3];
    for row in 0..3 {
        out[row] = m[0][row] * p[0] + m[1][row] * p[1] + m[2][row] * p[2] + m[3][row];
    }
    out
}

fn transform_direction(m: &Float4x4, p: Float3) -> Float3 {
    let mut out = [0.0; 3];
    for row in 0..3 {
        out[row] = m[0][row] * p[0] + m[1][row] * p[1] + m[2][row] * p[2];
    }
    out
}

fn transpose4(m: &Float4x4) -> Float4x4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = m[row][col];
        }
    }
    out
}

fn sub3(a: Float3, b: Float3) -> Float3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot3(a: Float3, b: Float3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len3(a: Float3) -> f32 {
    dot3(a, a).sqrt()
}
fn normalize3(a: Float3) -> Float3 {
    let len = len3(a);
    if len == 0.0 {
        a
    } else {
        [a[0] / len, a[1] / len, a[2] / len]
    }
}
fn angle_normalized(a: Float3, b: Float3) -> f32 {
    dot3(a, b).clamp(-1.0, 1.0).acos()
}
fn angle_v3v3v3(prev: Float3, center: Float3, next: Float3) -> f32 {
    let a = normalize3(sub3(prev, center));
    let b = normalize3(sub3(next, center));
    angle_normalized(a, b)
}
fn area_tri(v1: Float3, v2: Float3, v3: Float3) -> f32 {
    let e1 = sub3(v2, v1);
    let e2 = sub3(v3, v1);
    let cross = [
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ];
    len3(cross) * 0.5
}

/// Clip a segment against planes, keeping the `dot(n, p) + d >= 0`
/// side. Returns the clipped endpoints.
pub fn clip_segment_planes(
    p1: Float3,
    p2: Float3,
    planes: &[[f32; 4]],
) -> Option<(Float3, Float3)> {
    let dp = sub3(p2, p1);
    let (mut p1_fac, mut p2_fac) = (0.0f32, 1.0f32);
    for plane in planes {
        let div = dot3(dp, [plane[0], plane[1], plane[2]]);
        if div != 0.0 {
            let mut t = -(dot3([plane[0], plane[1], plane[2]], p1) + plane[3]);
            if div > 0.0 {
                if t >= div {
                    return None;
                }
                if t > 0.0 {
                    t /= div;
                    if t > p1_fac {
                        p1_fac = t;
                        if p1_fac > p2_fac {
                            return None;
                        }
                    }
                }
            } else {
                // Upstream `clip_segment_v3_plane_n`, div < 0 branch:
                // clip p2 upper bounds. (A segment parallel to the
                // plane, div == 0, is not rejected upstream either.)
                if t >= 0.0 {
                    return None;
                }
                if t > div {
                    t /= div;
                    if t < p2_fac {
                        p2_fac = t;
                        if p1_fac > p2_fac {
                            return None;
                        }
                    }
                }
            }
        }
    }
    let at = |fac: f32| {
        [
            p1[0] + dp[0] * fac,
            p1[1] + dp[1] * fac,
            p1[2] + dp[2] * fac,
        ]
    };
    Some((at(p1_fac), at(p2_fac)))
}

/// `%.Ng` formatting: N significant digits, trailing zeros trimmed.
pub fn format_g(value: f32, precision: usize) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    let exponent = value.abs().log10().floor() as i32;
    if exponent < -4 || exponent >= precision as i32 {
        let decimals = precision.saturating_sub(1);
        let text = format!("{:.*e}", decimals, value);
        // Trim trailing zeros in the mantissa.
        let (mantissa, exp) = text.split_once('e').unwrap();
        let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
        let exp: i32 = exp.parse().unwrap_or(0);
        format!("{mantissa}e{exp:+03}")
    } else {
        let decimals = (precision as i32 - 1 - exponent).max(0) as usize;
        let text = format!("{:.*}", decimals, value);
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UnitSettings {
    pub system: i32,
    pub scale_length: f32,
    pub system_rotation: i32,
}

/// Everything the measure walk needs, precomputed from view/object/
/// unit settings the way the upstream entry point does.
#[derive(Clone, Debug, PartialEq)]
pub struct MeasureStatsContext {
    pub edit_flag: i32,
    pub selectmode: i16,
    pub object_to_world: Float4x4,
    pub world_to_object: Float4x4,
    pub unit: UnitSettings,
    pub txt_flag: i16,
    /// Significant digits for plain-number formatting.
    pub conv_precision: usize,
    pub clip_planes: [[f32; 4]; 4],
    pub edge_tex_sep: i16,
    pub edge_index_yoffs: i16,
    pub do_global: bool,
    pub do_moving: bool,
    pub is_rad: bool,
    pub edge_len_col: [u8; 4],
    pub edge_ang_col: [u8; 4],
    pub face_area_col: [u8; 4],
    pub face_ang_col: [u8; 4],
    pub index_col: [u8; 4],
}

/// Inputs for building a context.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeasureStatsSetup {
    pub edit_flag: i32,
    pub selectmode: i16,
    pub object_to_world: Float4x4,
    pub world_to_object: Float4x4,
    pub unit: UnitSettings,
    pub grid: f32,
    pub ui_scale: f32,
    pub do_global: bool,
    pub do_moving: bool,
    pub clip_planes: [[f32; 4]; 4],
    pub edge_len_col: [u8; 4],
    pub edge_ang_col: [u8; 4],
    pub face_area_col: [u8; 4],
    pub face_ang_col: [u8; 4],
    pub index_col: [u8; 4],
}

impl MeasureStatsContext {
    pub fn new(setup: MeasureStatsSetup) -> Self {
        let edit_flag = setup.edit_flag;
        let mut edge_tex_count = 0i16;
        if edit_flag & V3D_OVERLAY_EDIT_EDGE_LEN != 0 {
            edge_tex_count += 1;
        }
        if edit_flag & V3D_OVERLAY_EDIT_EDGE_ANG != 0 {
            edge_tex_count += 1;
        }
        if edit_flag & V3D_OVERLAY_EDIT_INDICES != 0
            && setup.selectmode & SCE_SELECT_EDGE != 0
        {
            edge_tex_count += 1;
        }
        let edge_tex_sep = ((edge_tex_count - 1) as f32 * 5.0 * setup.ui_scale) as i16;
        let edge_index_yoffs = if edge_tex_count == 2 {
            if edit_flag & V3D_OVERLAY_EDIT_EDGE_LEN != 0 {
                -edge_tex_sep
            } else {
                edge_tex_sep
            }
        } else {
            0
        };
        // Precision follows the grid size.
        let grid = if setup.unit.system != 0 { setup.unit.scale_length } else { setup.grid };
        let conv_precision = if grid <= 0.01 {
            6
        } else if grid <= 0.1 {
            5
        } else if grid <= 1.0 {
            4
        } else if grid <= 10.0 {
            3
        } else {
            2
        };
        Self {
            edit_flag,
            selectmode: setup.selectmode,
            object_to_world: setup.object_to_world,
            world_to_object: setup.world_to_object,
            unit: setup.unit,
            txt_flag: DRW_TEXT_CACHE_GLOBALSPACE,
            conv_precision,
            clip_planes: setup.clip_planes,
            edge_tex_sep,
            edge_index_yoffs,
            do_global: setup.do_global,
            do_moving: setup.do_moving,
            is_rad: setup.unit.system_rotation == USER_UNIT_ROT_RADIANS,
            edge_len_col: setup.edge_len_col,
            edge_ang_col: setup.edge_ang_col,
            face_area_col: setup.face_area_col,
            face_ang_col: setup.face_ang_col,
            index_col: setup.index_col,
        }
    }

    fn edge_text_position(&self, v1: Float3, v2: Float3) -> Option<Float3> {
        let (a, b) = clip_segment_planes(v1, v2, &self.clip_planes)?;
        let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, (a[2] + b[2]) * 0.5];
        Some(transform_point(&self.object_to_world, mid))
    }

    fn format_value<F: Fn(f32, bool) -> String>(&self, value: f32, is_area: bool, unit_format: &F) -> String {
        if self.unit.system != 0 {
            unit_format(value, is_area)
        } else {
            format_g(value, self.conv_precision)
        }
    }

    fn edge_length_text_add<F: Fn(f32, bool) -> String>(
        &self,
        store: &mut DrwTextStore,
        mut v1: Float3,
        mut v2: Float3,
        unit_format: &F,
    ) {
        let Some(co) = self.edge_text_position(v1, v2) else { return };
        if self.do_global {
            v1 = transform_direction(&self.object_to_world, v1);
            v2 = transform_direction(&self.object_to_world, v2);
        }
        let text = self.format_value(len3(sub3(v1, v2)), false, unit_format);
        drw_text_cache_add(store, co, &text, 0, self.edge_tex_sep, self.txt_flag, self.edge_len_col, false, false);
    }

    fn edge_angle_text_add(
        &self,
        store: &mut DrwTextStore,
        v1: Float3,
        v2: Float3,
        mut no_a: Float3,
        mut no_b: Float3,
    ) {
        let Some(co) = self.edge_text_position(v1, v2) else { return };
        if self.do_global {
            let normal_matrix = transpose4(&self.world_to_object);
            no_a = normalize3(transform_direction(&normal_matrix, no_a));
            no_b = normalize3(transform_direction(&normal_matrix, no_b));
        }
        let angle = angle_normalized(no_a, no_b);
        let text = self.format_angle(angle);
        drw_text_cache_add(store, co, &text, 0, -self.edge_tex_sep, self.txt_flag, self.edge_ang_col, false, false);
    }

    fn format_angle(&self, angle: f32) -> String {
        if self.is_rad {
            format!("{angle:.3}r")
        } else {
            format!("{:.3}\u{00B0}", angle.to_degrees())
        }
    }

    fn triangle_area(&self, mut v1: Float3, mut v2: Float3, mut v3: Float3) -> f32 {
        if self.do_global {
            v1 = transform_direction(&self.object_to_world, v1);
            v2 = transform_direction(&self.object_to_world, v2);
            v3 = transform_direction(&self.object_to_world, v3);
        }
        area_tri(v1, v2, v3)
    }

    fn face_area_text_add<F: Fn(f32, bool) -> String>(
        &self,
        store: &mut DrwTextStore,
        area: f32,
        center: Float3,
        unit_format: &F,
    ) {
        let co = transform_point(&self.object_to_world, center);
        let text = self.format_value(area, true, unit_format);
        drw_text_cache_add(store, co, &text, 0, 0, self.txt_flag, self.face_area_col, false, false);
    }

    fn face_corner_angle_text_add(
        &self,
        store: &mut DrwTextStore,
        mut v_prev: Float3,
        v: Float3,
        mut v_next: Float3,
        face_center: Float3,
    ) {
        let interp = [
            face_center[0] + (v[0] - face_center[0]) * 0.8,
            face_center[1] + (v[1] - face_center[1]) * 0.8,
            face_center[2] + (v[2] - face_center[2]) * 0.8,
        ];
        let co = transform_point(&self.object_to_world, interp);
        let mut v_angle = v;
        if self.do_global {
            v_prev = transform_direction(&self.object_to_world, v_prev);
            v_angle = transform_direction(&self.object_to_world, v_angle);
            v_next = transform_direction(&self.object_to_world, v_next);
        }
        let angle = angle_v3v3v3(v_prev, v_angle, v_next);
        let text = self.format_angle(angle);
        drw_text_cache_add(store, co, &text, 0, 0, self.txt_flag, self.face_ang_col, false, false);
    }

    fn index_text_add(&self, store: &mut DrwTextStore, co: Float3, index: usize) {
        let co = transform_point(&self.object_to_world, co);
        drw_text_cache_add(store, co, &index.to_string(), 0, 0, self.txt_flag, self.index_col, true, false);
    }

    fn edge_index_text_add(&self, store: &mut DrwTextStore, v1: Float3, v2: Float3, index: usize) {
        let Some(co) = self.edge_text_position(v1, v2) else { return };
        drw_text_cache_add(
            store,
            co,
            &index.to_string(),
            0,
            self.edge_index_yoffs,
            self.txt_flag,
            self.index_col,
            true,
            false,
        );
    }
}

pub fn face_center_bounds_calc(positions: &[Float3], face_verts: &[usize]) -> Float3 {
    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];
    for &vert in face_verts {
        for i in 0..3 {
            min[i] = min[i].min(positions[vert][i]);
            max[i] = max[i].max(positions[vert][i]);
        }
    }
    [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5, (min[2] + max[2]) * 0.5]
}

fn face_center_median(positions: &[Float3], face_verts: &[usize]) -> Float3 {
    let mut center = [0.0; 3];
    for &vert in face_verts {
        for i in 0..3 {
            center[i] += positions[vert][i];
        }
    }
    let scale = 1.0 / face_verts.len() as f32;
    [center[0] * scale, center[1] * scale, center[2] * scale]
}

/// Plain-mesh edit data: cage positions with original selection.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshMeasureData {
    pub positions: Vec<Float3>,
    pub edges: Vec<[usize; 2]>,
    /// Face corner vertex indices per face.
    pub faces: Vec<Vec<usize>>,
    /// Corner triangles per face, as vertex index triples.
    pub face_tris: Vec<Vec<[usize; 3]>>,
    pub face_normals: Vec<Float3>,
    /// For each edge, the faces using it (corner faces).
    pub edge_faces: Vec<Vec<usize>>,
    /// For each edge, whether the non-edge verts of each adjacent
    /// face are selected (moving-transform special case).
    pub edge_face_other_selected: Vec<Vec<bool>>,
    pub select_vert: Vec<bool>,
    pub select_edge: Vec<bool>,
    pub select_poly: Vec<bool>,
}

pub fn edit_mesh_measure_stats_mesh<F: Fn(f32, bool) -> String>(
    ctx: &MeasureStatsContext,
    store: &mut DrwTextStore,
    mesh: &MeshMeasureData,
    unit_format: &F,
) {
    let do_moving = ctx.do_moving;
    if ctx.edit_flag & V3D_OVERLAY_EDIT_EDGE_LEN != 0 {
        for (edge, verts) in mesh.edges.iter().enumerate() {
            if mesh.select_edge[edge]
                || (do_moving && (mesh.select_vert[verts[0]] || mesh.select_vert[verts[1]]))
            {
                ctx.edge_length_text_add(
                    store,
                    mesh.positions[verts[0]],
                    mesh.positions[verts[1]],
                    unit_format,
                );
            }
        }
    }
    if ctx.edit_flag & V3D_OVERLAY_EDIT_EDGE_ANG != 0 {
        for (edge, verts) in mesh.edges.iter().enumerate() {
            // Only manifold edges (exactly two faces) have an angle.
            if mesh.edge_faces[edge].len() != 2 {
                continue;
            }
            let other_selected = mesh.edge_face_other_selected[edge].iter().any(|&s| s);
            if mesh.select_edge[edge]
                || (do_moving
                    && (mesh.select_vert[verts[0]]
                        || mesh.select_vert[verts[1]]
                        || other_selected))
            {
                ctx.edge_angle_text_add(
                    store,
                    mesh.positions[verts[0]],
                    mesh.positions[verts[1]],
                    mesh.face_normals[mesh.edge_faces[edge][0]],
                    mesh.face_normals[mesh.edge_faces[edge][1]],
                );
            }
        }
    }
    if ctx.edit_flag & V3D_OVERLAY_EDIT_FACE_AREA != 0 {
        for face in 0..mesh.faces.len() {
            if !mesh.select_poly[face] {
                continue;
            }
            let tris = &mesh.face_tris[face];
            let mut area = 0.0;
            let mut center = [0.0; 3];
            for tri in tris {
                let (v1, v2, v3) = (
                    mesh.positions[tri[0]],
                    mesh.positions[tri[1]],
                    mesh.positions[tri[2]],
                );
                for v in [v1, v2, v3] {
                    for i in 0..3 {
                        center[i] += v[i];
                    }
                }
                area += ctx.triangle_area(v1, v2, v3);
            }
            let scale = 1.0 / (tris.len() * 3) as f32;
            let center = [center[0] * scale, center[1] * scale, center[2] * scale];
            ctx.face_area_text_add(store, area, center, unit_format);
        }
    }
    if ctx.edit_flag & V3D_OVERLAY_EDIT_FACE_ANG != 0 {
        for face in 0..mesh.faces.len() {
            let is_face_sel = mesh.select_poly[face];
            if !is_face_sel && !do_moving {
                continue;
            }
            let verts = &mesh.faces[face];
            let mut center: Option<Float3> = None;
            for corner in 0..verts.len() {
                let vert_prev = verts[(corner + verts.len() - 1) % verts.len()];
                let vert = verts[corner];
                let vert_next = verts[(corner + 1) % verts.len()];
                if !is_face_sel
                    && !(do_moving
                        && (mesh.select_vert[vert]
                            || mesh.select_vert[vert_prev]
                            || mesh.select_vert[vert_next]))
                {
                    continue;
                }
                let center = *center
                    .get_or_insert_with(|| face_center_bounds_calc(&mesh.positions, verts));
                ctx.face_corner_angle_text_add(
                    store,
                    mesh.positions[vert_prev],
                    mesh.positions[vert],
                    mesh.positions[vert_next],
                    center,
                );
            }
        }
    }
    if ctx.edit_flag & V3D_OVERLAY_EDIT_INDICES != 0 {
        if ctx.selectmode & SCE_SELECT_VERTEX != 0 {
            for (vert, pos) in mesh.positions.iter().enumerate() {
                if mesh.select_vert[vert] {
                    ctx.index_text_add(store, *pos, vert);
                }
            }
        }
        if ctx.selectmode & SCE_SELECT_EDGE != 0 {
            for (edge, verts) in mesh.edges.iter().enumerate() {
                if mesh.select_edge[edge] {
                    ctx.edge_index_text_add(
                        store,
                        mesh.positions[verts[0]],
                        mesh.positions[verts[1]],
                        edge,
                    );
                }
            }
        }
        if ctx.selectmode & SCE_SELECT_FACE != 0 {
            for face in 0..mesh.faces.len() {
                if mesh.select_poly[face] {
                    let center = face_center_median(&mesh.positions, &mesh.faces[face]);
                    ctx.index_text_add(store, center, face);
                }
            }
        }
    }
}

/// BMesh-flavor edit data. Cage positions/normals override the BMesh
/// ones when the cage covers the BMesh element counts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BMeshMeasureData {
    pub vert_positions: Vec<Float3>,
    pub vert_select: Vec<bool>,
    /// (v1, v2, selected, loop-pair face indices, other-verts-selected)
    pub edges: Vec<BMeshEdge>,
    pub faces: Vec<BMeshFace>,
    pub face_normals: Vec<Float3>,
    /// Cage overrides; used when they cover the BMesh counts.
    pub cage_positions: Option<Vec<Float3>>,
    pub cage_face_normals: Option<Vec<Float3>>,
    pub cage_vert_len: usize,
    pub cage_face_len: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BMeshEdge {
    pub verts: [usize; 2],
    pub select: bool,
    /// Faces on both sides; `None` for non-manifold edges.
    pub loop_pair_faces: Option<[usize; 2]>,
    pub other_verts_select: [bool; 4],
}

#[derive(Clone, Debug, PartialEq)]
pub struct BMeshFace {
    pub verts: Vec<usize>,
    pub select: bool,
    pub tris: Vec<[usize; 3]>,
}

pub fn edit_mesh_measure_stats_bmesh<F: Fn(f32, bool) -> String>(
    ctx: &MeasureStatsContext,
    store: &mut DrwTextStore,
    bm: &BMeshMeasureData,
    unit_format: &F,
) {
    let do_moving = ctx.do_moving;
    let cage_covers =
        bm.cage_vert_len >= bm.vert_positions.len() && bm.cage_face_len >= bm.faces.len();
    let positions: &[Float3] = if cage_covers {
        bm.cage_positions.as_deref().unwrap_or(&bm.vert_positions)
    } else {
        &bm.vert_positions
    };
    let use_coords = cage_covers && bm.cage_positions.is_some();
    let face_normals: &[Float3] = if use_coords {
        bm.cage_face_normals.as_deref().unwrap_or(&bm.face_normals)
    } else {
        &bm.face_normals
    };

    if ctx.edit_flag & V3D_OVERLAY_EDIT_EDGE_LEN != 0 {
        for edge in &bm.edges {
            if edge.select
                || (do_moving && (bm.vert_select[edge.verts[0]] || bm.vert_select[edge.verts[1]]))
            {
                ctx.edge_length_text_add(
                    store,
                    positions[edge.verts[0]],
                    positions[edge.verts[1]],
                    unit_format,
                );
            }
        }
    }
    if ctx.edit_flag & V3D_OVERLAY_EDIT_EDGE_ANG != 0 {
        for edge in &bm.edges {
            let Some(faces) = edge.loop_pair_faces else { continue };
            if edge.select
                || (do_moving
                    && (bm.vert_select[edge.verts[0]]
                        || bm.vert_select[edge.verts[1]]
                        || edge.other_verts_select.iter().any(|&s| s)))
            {
                ctx.edge_angle_text_add(
                    store,
                    positions[edge.verts[0]],
                    positions[edge.verts[1]],
                    face_normals[faces[0]],
                    face_normals[faces[1]],
                );
            }
        }
    }
    if ctx.edit_flag & V3D_OVERLAY_EDIT_FACE_AREA != 0 {
        for face in &bm.faces {
            if !face.select {
                continue;
            }
            let mut area = 0.0;
            let mut center = [0.0; 3];
            for tri in &face.tris {
                let (v1, v2, v3) = (positions[tri[0]], positions[tri[1]], positions[tri[2]]);
                for v in [v1, v2, v3] {
                    for i in 0..3 {
                        center[i] += v[i];
                    }
                }
                area += ctx.triangle_area(v1, v2, v3);
            }
            let scale = 1.0 / (face.tris.len() * 3) as f32;
            let center = [center[0] * scale, center[1] * scale, center[2] * scale];
            ctx.face_area_text_add(store, area, center, unit_format);
        }
    }
    if ctx.edit_flag & V3D_OVERLAY_EDIT_FACE_ANG != 0 {
        for face in &bm.faces {
            if !face.select && !do_moving {
                continue;
            }
            let mut center: Option<Float3> = None;
            for corner in 0..face.verts.len() {
                let vert_prev = face.verts[(corner + face.verts.len() - 1) % face.verts.len()];
                let vert = face.verts[corner];
                let vert_next = face.verts[(corner + 1) % face.verts.len()];
                if !face.select
                    && !(do_moving
                        && (bm.vert_select[vert]
                            || bm.vert_select[vert_prev]
                            || bm.vert_select[vert_next]))
                {
                    continue;
                }
                let center = *center
                    .get_or_insert_with(|| face_center_bounds_calc(positions, &face.verts));
                ctx.face_corner_angle_text_add(
                    store,
                    positions[vert_prev],
                    positions[vert],
                    positions[vert_next],
                    center,
                );
            }
        }
    }
    if ctx.edit_flag & V3D_OVERLAY_EDIT_INDICES != 0 {
        if ctx.selectmode & SCE_SELECT_VERTEX != 0 {
            for (vert, pos) in positions.iter().enumerate().take(bm.vert_positions.len()) {
                if bm.vert_select[vert] {
                    ctx.index_text_add(store, *pos, vert);
                }
            }
        }
        if ctx.selectmode & SCE_SELECT_EDGE != 0 {
            for (index, edge) in bm.edges.iter().enumerate() {
                if edge.select {
                    ctx.edge_index_text_add(
                        store,
                        positions[edge.verts[0]],
                        positions[edge.verts[1]],
                        index,
                    );
                }
            }
        }
        if ctx.selectmode & SCE_SELECT_FACE != 0 {
            for (index, face) in bm.faces.iter().enumerate() {
                if face.select {
                    let center = face_center_median(positions, &face.verts);
                    ctx.index_text_add(store, center, index);
                }
            }
        }
    }
}

/// Which edit-mesh flavor to walk, mirroring the upstream dispatch:
/// BMesh when the original mesh has one, plain mesh otherwise. The
/// caller has already validated cage/original element mapping.
pub enum EditMeshData<'a> {
    BMesh(&'a BMeshMeasureData),
    Mesh(&'a MeshMeasureData),
}

pub fn drw_text_edit_mesh_measure_stats<F: Fn(f32, bool) -> String>(
    ctx: &MeasureStatsContext,
    store: &mut DrwTextStore,
    data: EditMeshData<'_>,
    unit_format: &F,
) {
    match data {
        EditMeshData::BMesh(bm) => edit_mesh_measure_stats_bmesh(ctx, store, bm, unit_format),
        EditMeshData::Mesh(mesh) => edit_mesh_measure_stats_mesh(ctx, store, mesh, unit_format),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> Float4x4 {
        let mut m = [[0.0; 4]; 4];
        for i in 0..4 {
            m[i][i] = 1.0;
        }
        m
    }

    fn setup(edit_flag: i32) -> MeasureStatsSetup {
        MeasureStatsSetup {
            edit_flag,
            selectmode: SCE_SELECT_VERTEX | SCE_SELECT_EDGE | SCE_SELECT_FACE,
            object_to_world: identity(),
            world_to_object: identity(),
            unit: UnitSettings::default(),
            grid: 1.0,
            ui_scale: 1.0,
            do_global: false,
            do_moving: false,
            // Clip planes far away: keep everything.
            clip_planes: [
                [1.0, 0.0, 0.0, 100.0],
                [-1.0, 0.0, 0.0, 100.0],
                [0.0, 1.0, 0.0, 100.0],
                [0.0, -1.0, 0.0, 100.0],
            ],
            edge_len_col: [0, 0, 0, 255],
            edge_ang_col: [0, 0, 0, 255],
            face_area_col: [0, 0, 0, 255],
            face_ang_col: [0, 0, 0, 255],
            index_col: [255, 255, 255, 255],
        }
    }

    fn quad_mesh() -> MeshMeasureData {
        MeshMeasureData {
            positions: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0], [0.0, 2.0, 0.0]],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0]],
            faces: vec![vec![0, 1, 2, 3]],
            face_tris: vec![vec![[0, 1, 2], [0, 2, 3]]],
            face_normals: vec![[0.0, 0.0, 1.0]],
            edge_faces: vec![vec![0], vec![0], vec![0], vec![0]],
            edge_face_other_selected: vec![vec![false]; 4],
            select_vert: vec![true, false, false, false],
            select_edge: vec![true, false, false, false],
            select_poly: vec![true],
        }
    }

    #[test]
    fn cache_add_and_draw() {
        let mut store = drw_text_cache_create();
        drw_text_cache_add(&mut store, [0.0; 3], "hi", 0, 0, 0, [255, 255, 255, 255], true, true);
        drw_text_cache_add(&mut store, [1.0, 0.0, 0.0], "gone", 0, 0, 0, [0, 0, 0, 255], false, false);
        let region = TextRegion {
            win_x: 100,
            win_y: 100,
            view2d_matrix: identity(),
            clipping_enabled: true,
        };
        let (drawn, toggled) = drw_text_cache_draw(
            &mut store,
            &region,
            true,
            |vec, _, _| (vec[0] == 0.0).then_some([10, 20]),
            |_| (8.0, 4.0),
        );
        assert!(toggled);
        assert_eq!(drawn.len(), 1);
        assert_eq!(drawn[0].position, [6.0, 18.0, 2.0]);
        // White text gets a dark outline.
        assert_eq!(drawn[0].shadow_color, [0.0, 0.0, 0.0, 0.8]);
    }

    #[test]
    fn measure_stats_mesh() {
        let ctx = MeasureStatsContext::new(setup(
            V3D_OVERLAY_EDIT_EDGE_LEN | V3D_OVERLAY_EDIT_FACE_AREA | V3D_OVERLAY_EDIT_INDICES,
        ));
        // Two edge-info options: separation is (2-1)*5 = 5.
        assert_eq!(ctx.edge_tex_sep, 5);
        assert_eq!(ctx.edge_index_yoffs, -5);
        let mut store = DrwTextStore::default();
        let mesh = quad_mesh();
        drw_text_edit_mesh_measure_stats(&ctx, &mut store, EditMeshData::Mesh(&mesh), &|v, _| {
            v.to_string()
        });
        let texts: Vec<&str> = store.cache_strings.iter().map(|s| s.text.as_str()).collect();
        // Edge length 2, face area 4, then vert/edge/face indices 0.
        assert_eq!(texts, vec!["2", "4", "0", "0", "0"]);
    }

    #[test]
    fn measure_stats_face_angles() {
        let ctx = MeasureStatsContext::new(setup(V3D_OVERLAY_EDIT_FACE_ANG));
        let mut store = DrwTextStore::default();
        let mesh = quad_mesh();
        edit_mesh_measure_stats_mesh(&ctx, &mut store, &mesh, &|v, _| v.to_string());
        assert_eq!(store.cache_strings.len(), 4);
        assert!(store.cache_strings.iter().all(|s| s.text == "90.000\u{00B0}"));
    }

    #[test]
    fn format_g_cases() {
        assert_eq!(format_g(2.0, 4), "2");
        assert_eq!(format_g(0.25, 4), "0.25");
        assert_eq!(format_g(12345.0, 4), "1.234e+04");
        assert_eq!(format_g(0.0, 6), "0");
    }

    #[test]
    fn clip_segment() {
        let planes = [[1.0, 0.0, 0.0, 0.0]];
        let (a, b) = clip_segment_planes([-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], &planes).unwrap();
        assert_eq!(a, [0.0, 0.0, 0.0]);
        assert_eq!(b, [1.0, 0.0, 0.0]);
        assert!(clip_segment_planes([-2.0, 0.0, 0.0], [-1.0, 0.0, 0.0], &planes).is_none());
    }
}
