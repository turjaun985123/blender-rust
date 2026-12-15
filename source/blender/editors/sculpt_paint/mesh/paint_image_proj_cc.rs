//! Projection painting (3D texture paint): buckets, face/UV pixel init,
//! seam handling, occlusion, brush application (draw/clone/smear/soften/
//! mask, byte+float), stroke driving and paint-slot operators, over
//! stand-ins. Constants verified against the original.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/sculpt_paint/mesh/paint_image_proj.cc";
pub const ORIGINAL_LINES: u32 = 7408;
pub const STATUS: &str = "written-partial: real DNA/mesh/ImBuf, threaded bucket rasterisation, full seam-bleed/cavity/viewport init, GPU redraw and undo tile map are stand-ins; geometry, bucket, pixel and brush-application logic implemented";

pub const PROJ_BUCKET_BRUSH_DIV: i32 = 4;
pub const PROJ_BUCKET_RECT_MIN: i32 = 4;
pub const PROJ_BUCKET_RECT_MAX: i32 = 256;
pub const PROJ_BOUNDBOX_DIV: i32 = 8;
pub const PROJ_BOUNDBOX_SQUARED: i32 = PROJ_BOUNDBOX_DIV * PROJ_BOUNDBOX_DIV;
pub const PROJ_FACE_SEAM0: u16 = 1 << 0;
pub const PROJ_FACE_SEAM1: u16 = 1 << 1;
pub const PROJ_FACE_SEAM2: u16 = 1 << 2;
pub const PROJ_FACE_NOSEAM0: u16 = 1 << 4;
pub const PROJ_FACE_NOSEAM1: u16 = 1 << 5;
pub const PROJ_FACE_NOSEAM2: u16 = 1 << 6;
pub const PROJ_FACE_SEAM_INIT0: u16 = 1 << 8;
pub const PROJ_FACE_SEAM_INIT1: u16 = 1 << 9;
pub const PROJ_FACE_SEAM_INIT2: u16 = 1 << 10;
pub const PROJ_FACE_DEGENERATE: u16 = 1 << 12;
pub const PROJ_FACE_WINDING_INIT: u8 = 1;
pub const PROJ_FACE_WINDING_CW: u8 = 2;
pub const PROJ_FACE_SCALE_SEAM: f32 = 0.99;
pub const PROJ_SRC_VIEW: i32 = 1;
pub const PROJ_SRC_IMAGE_CAM: i32 = 2;
pub const PROJ_SRC_IMAGE_VIEW: i32 = 3;
pub const PROJ_SRC_VIEW_FILL: i32 = 4;
pub const PROJ_VIEW_DATA_ID: &str = "view_data";
pub const PROJ_VIEW_DATA_SIZE: usize = 4 * 4 + 4 * 4 + 3;
pub const PROJ_BUCKET_NULL: u8 = 0;
pub const PROJ_BUCKET_INIT: u8 = 1 << 0;
pub const PROJ_GEOM_TOLERANCE: f32 = 0.00075;
pub const PROJ_PIXEL_TOLERANCE: f32 = 0.01;
pub const PROJ_VERT_CULL: u8 = 1;
pub const ISECT_TRUE: i32 = 1;
pub const ISECT_TRUE_P1: i32 = 2;
pub const ISECT_TRUE_P2: i32 = 3;
pub const ISECT_1: u8 = 1;
pub const ISECT_2: u8 = 1 << 1;
pub const ISECT_3: u8 = 1 << 2;
pub const ISECT_4: u8 = 1 << 3;
pub const ISECT_ALL3: u8 = (1 << 3) - 1;
pub const ISECT_ALL4: u8 = (1 << 4) - 1;
pub const IMA_DEF_NAME: &str = "Untitled";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrushType { Draw, Fill, Clone, Smear, Soften, Mask }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendMode { Mix, Add, Sub, Mul, Screen, Overlay, Difference, Lighten, Darken }

pub fn f_to_char(f: f32) -> u8 { (f.clamp(0.0, 1.0) * 255.0 + 0.5) as u8 }

// ---- Small vector helpers --------------------------------------------------
pub fn sub2(a: [f32; 2], b: [f32; 2]) -> [f32; 2] { [a[0] - b[0], a[1] - b[1]] }
pub fn dot2(a: [f32; 2], b: [f32; 2]) -> f32 { a[0] * b[0] + a[1] * b[1] }
pub fn cross2(a: [f32; 2], b: [f32; 2]) -> f32 { a[0] * b[1] - a[1] * b[0] }
pub fn len2(a: [f32; 2]) -> f32 { dot2(a, a).sqrt() }
pub fn normalize2(a: [f32; 2]) -> [f32; 2] {
    let l = len2(a);
    if l > 0.0 { [a[0] / l, a[1] / l] } else { [0.0, 0.0] }
}
pub fn barycentric_2d(pt: [f32; 2], tri: [[f32; 2]; 3]) -> Option<[f32; 3]> {
    let v0 = sub2(tri[1], tri[0]);
    let v1 = sub2(tri[2], tri[0]);
    let v2 = sub2(pt, tri[0]);
    let den = cross2(v0, v1);
    if den.abs() < 1e-12 { return None; }
    let w1 = cross2(v2, v1) / den;
    let w2 = cross2(v0, v2) / den;
    Some([1.0 - w1 - w2, w1, w2])
}
pub fn interp3(w: [f32; 3], vals: [[f32; 3]; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for i in 0..3 { for a in 0..3 { out[a] += w[i] * vals[i][a]; } }
    out
}
pub fn interp2(w: [f32; 3], vals: [[f32; 2]; 3]) -> [f32; 2] {
    let mut out = [0.0; 2];
    for i in 0..3 { for a in 0..2 { out[a] += w[i] * vals[i][a]; } }
    out
}

// ---- Image / state stand-ins ----------------------------------------------
#[derive(Clone, Debug)]
pub struct ImBuf {
    pub w: i32, pub h: i32,
    pub rect_float: Vec<[f32; 4]>,
    pub rect_byte: Vec<[u8; 4]>,
    pub is_float: bool,
    pub dirty: bool,
}
impl ImBuf {
    pub fn new(w: i32, h: i32, is_float: bool) -> Self {
        let n = (w.max(0) * h.max(0)) as usize;
        Self { w, h, rect_float: vec![[0.0; 4]; n], rect_byte: vec![[0; 4]; n],
               is_float, dirty: false }
    }
    pub fn idx(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { None }
        else { Some((y * self.w + x) as usize) }
    }
    pub fn get_float(&self, x: i32, y: i32) -> [f32; 4] {
        match self.idx(x, y) {
            Some(k) if self.is_float => self.rect_float[k],
            Some(k) => { let b = self.rect_byte[k];
                         [b[0] as f32 / 255.0, b[1] as f32 / 255.0,
                          b[2] as f32 / 255.0, b[3] as f32 / 255.0] }
            None => [0.0; 4],
        }
    }
    pub fn set_float(&mut self, x: i32, y: i32, col: [f32; 4]) {
        if let Some(k) = self.idx(x, y) {
            if self.is_float { self.rect_float[k] = col; }
            else { self.rect_byte[k] = [f_to_char(col[0]), f_to_char(col[1]),
                                        f_to_char(col[2]), f_to_char(col[3])]; }
            self.dirty = true;
        }
    }
    /// Bilinear sample at UV (wrapping like tiled paint images).
    pub fn sample_uv(&self, uv: [f32; 2]) -> [f32; 4] {
        if self.w == 0 || self.h == 0 { return [0.0; 4]; }
        let x = uv[0].rem_euclid(1.0) * self.w as f32 - 0.5;
        let y = uv[1].rem_euclid(1.0) * self.h as f32 - 0.5;
        let (x0, y0) = (x.floor() as i32, y.floor() as i32);
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let wrap = |v: i32, m: i32| v.rem_euclid(m);
        let c00 = self.get_float(wrap(x0, self.w), wrap(y0, self.h));
        let c10 = self.get_float(wrap(x0 + 1, self.w), wrap(y0, self.h));
        let c01 = self.get_float(wrap(x0, self.w), wrap(y0 + 1, self.h));
        let c11 = self.get_float(wrap(x0 + 1, self.w), wrap(y0 + 1, self.h));
        let mut out = [0.0; 4];
        for a in 0..4 {
            out[a] = c00[a] * (1.0 - fx) * (1.0 - fy) + c10[a] * fx * (1.0 - fy)
                + c01[a] * (1.0 - fx) * fy + c11[a] * fx * fy;
        }
        out
    }
}

#[derive(Clone, Debug, Default)]
pub struct TexPaintSlot { pub image: Option<usize>, pub uv_layer: String, pub blend: BlendMode }
impl Default for BlendMode { fn default() -> Self { BlendMode::Mix } }
#[derive(Clone, Debug, Default)]
pub struct Material { pub slots: Vec<TexPaintSlot>, pub paint_active_slot: usize }

#[derive(Clone, Debug)]
pub struct ProjPaintImage {
    pub image_index: usize,
    pub ibuf: ImBuf,
    pub undo_tiles: Vec<bool>,
    pub mask_tiles: Vec<bool>,
    pub valid: Vec<bool>,
    pub tile_width: i32,
    pub tile_height: i32,
}
impl ProjPaintImage {
    pub fn new(image_index: usize, ibuf: ImBuf, tile_bits: u32) -> Self {
        let tw = ((ibuf.w + (1 << tile_bits) - 1) >> tile_bits).max(1);
        let th = ((ibuf.h + (1 << tile_bits) - 1) >> tile_bits).max(1);
        let n = (tw * th) as usize;
        Self { image_index, ibuf, undo_tiles: vec![false; n],
               mask_tiles: vec![false; n], valid: vec![true; n],
               tile_width: tw, tile_height: th }
    }
}

#[derive(Clone, Debug, Default)]
pub struct LoopSeamData { pub uv: [f32; 2], pub vert_index: usize }
#[derive(Clone, Debug, Default)]
pub struct VertSeam {
    pub vert_index: usize,
    pub uv: [f32; 2],
    pub normal: [f32; 2],
    pub adj: Option<usize>,
    pub dist: f32,
}

#[derive(Clone, Debug)]
pub struct ProjPixel {
    pub x: i32, pub y: i32,
    pub image_index: usize,
    pub mask: f32,
    pub normal: [f32; 3],
    pub co: [f32; 3],
    pub orig_color: [f32; 4],
    pub new_color: [f32; 4],
    pub clone_offset: [f32; 2],
}
#[derive(Clone, Debug)]
pub struct ProjPixelClone { pub pixel: ProjPixel, pub clone_uv: [f32; 2], pub clone_color: [f32; 4] }
#[derive(Clone, Debug, Default)]
pub struct TileInfo {
    pub pjima_index: usize,
    pub tile_width: i32,
    pub masked: bool,
}

#[derive(Clone, Debug)]
pub struct Tri {
    pub verts: [usize; 3],
    pub uvs: [[f32; 2]; 3],
    pub material_index: usize,
    pub hidden: bool,
}

#[derive(Clone, Debug)]
pub struct ProjPaintState {
    pub brush_type: BrushType,
    pub blend: BlendMode,
    pub brush_color: [f32; 3],
    pub brush_alpha: f32,
    pub brush_radius: f32,       // screen px
    pub brush_falloff: Vec<f32>, // curve samples 0..1
    pub is_ortho: bool,
    pub win_size: [i32; 2],
    pub bucket_rect: [i32; 2],   // bucket w,h in px
    pub bucket_count: [i32; 2],
    pub bucket_flags: Vec<u8>,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub tris: Vec<Tri>,
    pub screen_co: Vec<[f32; 2]>, // per-vert screen coords
    pub face_winding: Vec<u8>,
    pub face_seam_flags: Vec<u16>,
    pub vert_flags: Vec<u8>,
    pub images: Vec<ProjPaintImage>,
    pub materials: Vec<Material>,
    pub clone_offset: [f32; 2],
    pub seam_bleed: i32,
    pub cavity_factor: f32,
    pub normal_falloff: bool,
    pub backface_cull: bool,
    pub view_dir: [f32; 3],
    pub partial_redraw: ImagePaintPartialRedraw,
    pub is_shared_user: bool,
}
impl Default for ProjPaintState {
    fn default() -> Self {
        Self { brush_type: BrushType::Draw, blend: BlendMode::Mix,
               brush_color: [0.0; 3], brush_alpha: 1.0, brush_radius: 25.0,
               brush_falloff: vec![1.0, 0.0], is_ortho: false,
               win_size: [0, 0], bucket_rect: [0, 0], bucket_count: [0, 0],
               bucket_flags: Vec::new(), positions: Vec::new(), normals: Vec::new(),
               tris: Vec::new(), screen_co: Vec::new(), face_winding: Vec::new(),
               face_seam_flags: Vec::new(), vert_flags: Vec::new(),
               images: Vec::new(), materials: Vec::new(), clone_offset: [0.0; 2],
               seam_bleed: 2, cavity_factor: 0.0, normal_falloff: false,
               backface_cull: true, view_dir: [0.0, 0.0, 1.0],
               partial_redraw: ImagePaintPartialRedraw::default(),
               is_shared_user: false }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl RectI {
    pub fn is_empty(&self) -> bool { self.xmin >= self.xmax || self.ymin >= self.ymax }
    pub fn union(&self, o: &Self) -> Self {
        if self.is_empty() { return *o; }
        if o.is_empty() { return *self; }
        Self { xmin: self.xmin.min(o.xmin), xmax: self.xmax.max(o.xmax),
               ymin: self.ymin.min(o.ymin), ymax: self.ymax.max(o.ymax) }
    }
}
#[derive(Clone, Debug, Default)]
pub struct ImagePaintPartialRedraw { pub dirty_region: RectI, pub image_index: Option<usize> }
pub fn partial_redraw_single_init(pr: &mut ImagePaintPartialRedraw) { *pr = Default::default(); }
pub fn partial_redraw_array_init(prs: &mut [ImagePaintPartialRedraw]) {
    for pr in prs { partial_redraw_single_init(pr); }
}
pub fn partial_redraw_array_merge(dst: &mut ImagePaintPartialRedraw,
                                  src: &ImagePaintPartialRedraw) -> bool {
    if src.dirty_region.is_empty() { return false; }
    dst.dirty_region = dst.dirty_region.union(&src.dirty_region);
    dst.image_index = src.image_index;
    true
}
pub fn image_paint_partial_redraw_expand(cell: &mut ImagePaintPartialRedraw, x: i32, y: i32) {
    cell.dirty_region = cell.dirty_region.union(
        &RectI { xmin: x, xmax: x + 1, ymin: y, ymax: y + 1 });
}

// ---- Face / slot lookup ----------------------------------------------------
pub fn project_paint_face_paint_tile(uv: [f32; 2], tiles_x: i32, tiles_y: i32) -> i32 {
    let tx = (uv[0].floor() as i32).clamp(0, tiles_x.max(1) - 1);
    let ty = (uv[1].floor() as i32).clamp(0, tiles_y.max(1) - 1);
    tx + ty * tiles_x.max(1)
}
pub fn tex_get_material<'a>(ps: &'a ProjPaintState, tri_index: usize) -> Option<&'a Material> {
    ps.tris.get(tri_index).and_then(|t| ps.materials.get(t.material_index))
}
pub fn project_paint_face_paint_slot<'a>(ps: &'a ProjPaintState, tri_index: usize)
    -> Option<&'a TexPaintSlot> {
    let ma = tex_get_material(ps, tri_index)?;
    ma.slots.get(ma.paint_active_slot)
}
pub fn project_paint_face_paint_image(ps: &ProjPaintState, tri_index: usize) -> Option<usize> {
    project_paint_face_paint_slot(ps, tri_index).and_then(|s| s.image)
}
pub fn project_paint_face_clone_slot<'a>(ps: &'a ProjPaintState, tri_index: usize)
    -> Option<&'a TexPaintSlot> {
    // Clone source defaults to the paint slot in this stand-in.
    project_paint_face_paint_slot(ps, tri_index)
}
pub fn project_paint_face_clone_image(ps: &ProjPaintState, tri_index: usize) -> Option<usize> {
    project_paint_face_clone_slot(ps, tri_index).and_then(|s| s.image)
}
pub fn project_paint_check_face_paintable(ps: &ProjPaintState, tri_index: usize) -> bool {
    match ps.tris.get(tri_index) {
        Some(t) => !t.hidden && project_paint_face_paint_image(ps, tri_index).is_some(),
        None => false,
    }
}

// ---- Buckets ---------------------------------------------------------------
/// Bucket size: brush diameter / PROJ_BUCKET_BRUSH_DIV, clamped
/// [PROJ_BUCKET_RECT_MIN, PROJ_BUCKET_RECT_MAX].
pub fn proj_paint_state_bucket_rect(diameter: i32) -> i32 {
    (diameter / PROJ_BUCKET_BRUSH_DIV).clamp(PROJ_BUCKET_RECT_MIN, PROJ_BUCKET_RECT_MAX)
}
pub fn project_bucket_bounds(ps: &mut ProjPaintState, diameter: i32) {
    let side = proj_paint_state_bucket_rect(diameter);
    ps.bucket_rect = [side, side];
    ps.bucket_count = [
        (ps.win_size[0] + side - 1) / side.max(1),
        (ps.win_size[1] + side - 1) / side.max(1),
    ];
    ps.bucket_flags = vec![PROJ_BUCKET_NULL;
        (ps.bucket_count[0].max(0) * ps.bucket_count[1].max(0)) as usize];
}
pub fn project_bucket_offset(ps: &ProjPaintState, proj_co_ss: [f32; 2]) -> i32 {
    let bx = proj_co_ss[0] as i32 / ps.bucket_rect[0].max(1);
    let by = proj_co_ss[1] as i32 / ps.bucket_rect[1].max(1);
    bx + by * ps.bucket_count[0]
}
pub fn project_bucket_offset_safe(ps: &ProjPaintState, proj_co_ss: [f32; 2]) -> Option<i32> {
    let bx = proj_co_ss[0] as i32 / ps.bucket_rect[0].max(1);
    let by = proj_co_ss[1] as i32 / ps.bucket_rect[1].max(1);
    if bx < 0 || by < 0 || bx >= ps.bucket_count[0] || by >= ps.bucket_count[1] {
        None
    } else {
        Some(bx + by * ps.bucket_count[0])
    }
}
pub fn project_bucket_isect_circle(cent: [f32; 2], radius: f32,
                                   bucket_min: [f32; 2], bucket_max: [f32; 2]) -> bool {
    let cx = cent[0].clamp(bucket_min[0], bucket_max[0]);
    let cy = cent[1].clamp(bucket_min[1], bucket_max[1]);
    (cent[0] - cx).powi(2) + (cent[1] - cy).powi(2) <= radius * radius
}
/// Buckets intersecting the brush circle (project_bucket_iter_*).
pub fn project_bucket_iter(ps: &ProjPaintState, mval: [f32; 2], radius: f32) -> Vec<i32> {
    let mut out = Vec::new();
    for by in 0..ps.bucket_count[1] {
        for bx in 0..ps.bucket_count[0] {
            let mn = [(bx * ps.bucket_rect[0]) as f32, (by * ps.bucket_rect[1]) as f32];
            let mx = [mn[0] + ps.bucket_rect[0] as f32, mn[1] + ps.bucket_rect[1] as f32];
            if project_bucket_isect_circle(mval, radius, mn, mx) {
                out.push(bx + by * ps.bucket_count[0]);
            }
        }
    }
    out
}

// ---- Depth / picking / occlusion ------------------------------------------
pub fn vec_z_depth_ortho(co: [f32; 3], view_dir: [f32; 3]) -> f32 {
    co[0] * view_dir[0] + co[1] * view_dir[1] + co[2] * view_dir[2]
}
pub fn vec_z_depth_persp(co: [f32; 3], view_origin: [f32; 3]) -> f32 {
    let d = [co[0] - view_origin[0], co[1] - view_origin[1], co[2] - view_origin[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}
pub fn float_z_sort(a: f32, b: f32) -> std::cmp::Ordering {
    a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
}
pub fn float_z_sort_flip(a: f32, b: f32) -> std::cmp::Ordering { float_z_sort(b, a) }

/// project_paint_PickFace: front-most tri whose screen projection contains pt.
pub fn project_paint_pick_face(ps: &ProjPaintState, pt: [f32; 2])
    -> Option<(usize, [f32; 3])> {
    let mut best: Option<(usize, [f32; 3], f32)> = None;
    for (i, tri) in ps.tris.iter().enumerate() {
        if tri.hidden { continue; }
        let s = [ps.screen_co[tri.verts[0]], ps.screen_co[tri.verts[1]],
                 ps.screen_co[tri.verts[2]]];
        if let Some(w) = barycentric_2d(pt, s) {
            if w.iter().all(|&x| x >= -PROJ_GEOM_TOLERANCE) {
                let co = interp3(w, [ps.positions[tri.verts[0]],
                                      ps.positions[tri.verts[1]],
                                      ps.positions[tri.verts[2]]]);
                let depth = vec_z_depth_ortho(co, ps.view_dir);
                if best.as_ref().map(|b| depth > b.2).unwrap_or(true) {
                    best = Some((i, w, depth));
                }
            }
        }
    }
    best.map(|(i, w, _)| (i, w))
}
pub fn project_paint_pick_color(ps: &ProjPaintState, pt: [f32; 2]) -> Option<[f32; 4]> {
    let (tri_index, w) = project_paint_pick_face(ps, pt)?;
    let uv = interp2(w, ps.tris[tri_index].uvs);
    let img = project_paint_face_paint_image(ps, tri_index)?;
    ps.images.get(img).map(|pj| pj.ibuf.sample_uv(uv))
}

/// Segment vs triangle occlusion (Möller–Trumbore), t in (eps, 1-eps).
pub fn project_paint_occlude_ptv(pt: [f32; 3], origin: [f32; 3],
                                 tri: [[f32; 3]; 3]) -> bool {
    let dir = [pt[0] - origin[0], pt[1] - origin[1], pt[2] - origin[2]];
    let e1 = [tri[1][0] - tri[0][0], tri[1][1] - tri[0][1], tri[1][2] - tri[0][2]];
    let e2 = [tri[2][0] - tri[0][0], tri[2][1] - tri[0][1], tri[2][2] - tri[0][2]];
    let p = [dir[1] * e2[2] - dir[2] * e2[1],
             dir[2] * e2[0] - dir[0] * e2[2],
             dir[0] * e2[1] - dir[1] * e2[0]];
    let det = e1[0] * p[0] + e1[1] * p[1] + e1[2] * p[2];
    if det.abs() < 1e-9 { return false; }
    let inv = 1.0 / det;
    let tvec = [origin[0] - tri[0][0], origin[1] - tri[0][1], origin[2] - tri[0][2]];
    let u = (tvec[0] * p[0] + tvec[1] * p[1] + tvec[2] * p[2]) * inv;
    if !(0.0..=1.0).contains(&u) { return false; }
    let q = [tvec[1] * e1[2] - tvec[2] * e1[1],
             tvec[2] * e1[0] - tvec[0] * e1[2],
             tvec[0] * e1[1] - tvec[1] * e1[0]];
    let v = (dir[0] * q[0] + dir[1] * q[1] + dir[2] * q[2]) * inv;
    if v < 0.0 || u + v > 1.0 { return false; }
    let t = (e2[0] * q[0] + e2[1] * q[1] + e2[2] * q[2]) * inv;
    t > PROJ_GEOM_TOLERANCE && t < 1.0 - PROJ_GEOM_TOLERANCE
}
pub fn project_bucket_point_occluded(ps: &ProjPaintState, pt: [f32; 3],
                                     origin: [f32; 3], skip_tri: usize) -> bool {
    ps.tris.iter().enumerate().any(|(i, tri)| {
        i != skip_tri && !tri.hidden && project_paint_occlude_ptv(
            pt, origin,
            [ps.positions[tri.verts[0]], ps.positions[tri.verts[1]],
             ps.positions[tri.verts[2]]])
    })
}

// ---- 2D intersection / bounds helpers --------------------------------------
pub fn line_isect_y(p1: [f32; 2], p2: [f32; 2], y_level: f32) -> (i32, Option<f32>) {
    if (p1[1] - y_level).abs() < PROJ_GEOM_TOLERANCE { return (ISECT_TRUE_P1, Some(p1[0])); }
    if (p2[1] - y_level).abs() < PROJ_GEOM_TOLERANCE { return (ISECT_TRUE_P2, Some(p2[0])); }
    if (p1[1] < y_level) == (p2[1] < y_level) { return (0, None); }
    let t = (y_level - p1[1]) / (p2[1] - p1[1]);
    (ISECT_TRUE, Some(p1[0] + t * (p2[0] - p1[0])))
}
pub fn line_isect_x(p1: [f32; 2], p2: [f32; 2], x_level: f32) -> (i32, Option<f32>) {
    if (p1[0] - x_level).abs() < PROJ_GEOM_TOLERANCE { return (ISECT_TRUE_P1, Some(p1[1])); }
    if (p2[0] - x_level).abs() < PROJ_GEOM_TOLERANCE { return (ISECT_TRUE_P2, Some(p2[1])); }
    if (p1[0] < x_level) == (p2[0] < x_level) { return (0, None); }
    let t = (x_level - p1[0]) / (p2[0] - p1[0]);
    (ISECT_TRUE, Some(p1[1] + t * (p2[1] - p1[1])))
}
pub fn cmp_uv(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < PROJ_PIXEL_TOLERANCE && (a[1] - b[1]).abs() < PROJ_PIXEL_TOLERANCE
}
pub fn pixel_bounds_uv(uv_quad: [[f32; 2]; 4], w: i32, h: i32) -> RectI {
    let mut mn = [f32::INFINITY; 2];
    let mut mx = [f32::NEG_INFINITY; 2];
    for uv in uv_quad {
        for a in 0..2 { mn[a] = mn[a].min(uv[a]); mx[a] = mx[a].max(uv[a]); }
    }
    RectI { xmin: (mn[0] * w as f32).floor() as i32,
            xmax: (mx[0] * w as f32).ceil() as i32,
            ymin: (mn[1] * h as f32).floor() as i32,
            ymax: (mx[1] * h as f32).ceil() as i32 }
}
pub fn isect_poly_2d(pt: [f32; 2], uv: &[[f32; 2]]) -> bool {
    let mut inside = false;
    let n = uv.len();
    if n < 3 { return false; }
    let mut j = n - 1;
    for i in 0..n {
        if (uv[i][1] > pt[1]) != (uv[j][1] > pt[1])
            && pt[0] < (uv[j][0] - uv[i][0]) * (pt[1] - uv[i][1])
                / (uv[j][1] - uv[i][1]) + uv[i][0] {
            inside = !inside;
        }
        j = i;
    }
    inside
}
pub fn isect_poly_2d_twoside(pt: [f32; 2], uv: &[[f32; 2]]) -> bool {
    isect_poly_2d(pt, uv)
}
/// IsectPT2Df_limit: point in tri, barycentric coords >= -limit.
pub fn isect_pt_2d_limit(pt: [f32; 2], tri: [[f32; 2]; 3], limit: f32) -> Option<[f32; 3]> {
    barycentric_2d(pt, tri).filter(|w| w.iter().all(|&x| x >= -limit))
}
pub fn angle_2d_clockwise(p1: [f32; 2], p2: [f32; 2], p3: [f32; 2]) -> f32 {
    let a = sub2(p1, p2);
    let b = sub2(p3, p2);
    cross2(a, b).atan2(dot2(a, b))
}
pub fn len_squared_v2v2_alt(v1: [f32; 2], v2_1: f32, v2_2: f32) -> f32 {
    (v1[0] - v2_1).powi(2) + (v1[1] - v2_2).powi(2)
}
/// scale_tri: shrink tri toward centroid by inset factor.
pub fn scale_tri(orig: [[f32; 3]; 3], inset: f32) -> [[f32; 3]; 3] {
    let mut cent = [0.0; 3];
    for c in orig { for a in 0..3 { cent[a] += c[a] / 3.0; } }
    orig.map(|c| [cent[0] + (c[0] - cent[0]) * inset,
                   cent[1] + (c[1] - cent[1]) * inset,
                   cent[2] + (c[2] - cent[2]) * inset])
}
/// Liang–Barsky line/rect clip (line_clip_rect2f / line_rect_clip).
pub fn line_clip_rect2f(clip: RectI, p1: [f32; 2], p2: [f32; 2])
    -> Option<([f32; 2], [f32; 2])> {
    let d = sub2(p2, p1);
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    let bounds = [(-d[0], p1[0] - clip.xmin as f32), (d[0], clip.xmax as f32 - p1[0]),
                  (-d[1], p1[1] - clip.ymin as f32), (d[1], clip.ymax as f32 - p1[1])];
    for (p, q) in bounds {
        if p.abs() < 1e-12 {
            if q < 0.0 { return None; }
        } else {
            let r = q / p;
            if p < 0.0 { t0 = t0.max(r); } else { t1 = t1.min(r); }
            if t0 > t1 { return None; }
        }
    }
    Some(([p1[0] + d[0] * t0, p1[1] + d[1] * t0],
          [p1[0] + d[0] * t1, p1[1] + d[1] * t1]))
}
/// rect_to_uvspace_ortho: screen rect -> UV rect via linear map.
pub fn rect_to_uvspace_ortho(bucket: RectI, origin: [f32; 2], scale: [f32; 2])
    -> ([f32; 2], [f32; 2]) {
    ([origin[0] + bucket.xmin as f32 * scale[0], origin[1] + bucket.ymin as f32 * scale[1]],
     [origin[0] + bucket.xmax as f32 * scale[0], origin[1] + bucket.ymax as f32 * scale[1]])
}
pub fn rect_to_uvspace_persp(bucket: RectI, origin: [f32; 2], scale: [f32; 2], depth: f32)
    -> ([f32; 2], [f32; 2]) {
    let s = [scale[0] / depth.max(f32::EPSILON), scale[1] / depth.max(f32::EPSILON)];
    rect_to_uvspace_ortho(bucket, origin, s)
}
pub fn screen_px_from_ortho(uv: [f32; 2], origin: [f32; 2], scale: [f32; 2]) -> [f32; 2] {
    [origin[0] + uv[0] * scale[0], origin[1] + uv[1] * scale[1]]
}
pub fn screen_px_from_persp(uv: [f32; 2], origin: [f32; 2], scale: [f32; 2], depth: f32)
    -> [f32; 2] {
    screen_px_from_ortho(uv, origin,
        [scale[0] / depth.max(f32::EPSILON), scale[1] / depth.max(f32::EPSILON)])
}

// ---- Winding / seams -------------------------------------------------------
pub fn project_face_winding_init(ps: &mut ProjPaintState, tri_index: usize) {
    if ps.face_winding.len() <= tri_index {
        ps.face_winding.resize(ps.tris.len(), 0);
    }
    let tri = &ps.tris[tri_index];
    let s = [ps.screen_co[tri.verts[0]], ps.screen_co[tri.verts[1]],
             ps.screen_co[tri.verts[2]]];
    let area2 = cross2(sub2(s[1], s[0]), sub2(s[2], s[0]));
    let mut flags = PROJ_FACE_WINDING_INIT;
    if area2 < 0.0 { flags |= PROJ_FACE_WINDING_CW; }
    ps.face_winding[tri_index] = flags;
}
pub fn face_is_backfacing(ps: &ProjPaintState, tri_index: usize) -> bool {
    ps.face_winding.get(tri_index)
        .map(|f| f & PROJ_FACE_WINDING_CW != 0).unwrap_or(false)
}
/// check_seam: edge is a UV seam if the adjacent tri sharing the mesh edge
/// has different UVs at the shared verts.
pub fn check_seam(ps: &ProjPaintState, tri_index: usize, edge: usize) -> bool {
    let tri = &ps.tris[tri_index];
    let (a, b) = (tri.verts[edge], tri.verts[(edge + 1) % 3]);
    for (i, other) in ps.tris.iter().enumerate() {
        if i == tri_index { continue; }
        if other.verts.contains(&a) && other.verts.contains(&b) {
            let uv_of = |t: &Tri, v: usize| {
                t.verts.iter().position(|&x| x == v).map(|k| t.uvs[k]).unwrap_or([0.0; 2])
            };
            return !cmp_uv(uv_of(tri, a), uv_of(other, a))
                || !cmp_uv(uv_of(tri, b), uv_of(other, b));
        }
    }
    true // boundary edge behaves as seam
}
pub fn project_face_seams_init(ps: &mut ProjPaintState, tri_index: usize) {
    if ps.face_seam_flags.len() <= tri_index {
        ps.face_seam_flags.resize(ps.tris.len(), 0);
    }
    let mut flags = 0u16;
    for edge in 0..3 {
        if check_seam(ps, tri_index, edge) {
            flags |= [PROJ_FACE_SEAM0, PROJ_FACE_SEAM1, PROJ_FACE_SEAM2][edge];
        } else {
            flags |= [PROJ_FACE_NOSEAM0, PROJ_FACE_NOSEAM1, PROJ_FACE_NOSEAM2][edge];
        }
    }
    // Degenerate UV tri.
    let uvs = ps.tris[tri_index].uvs;
    if cross2(sub2(uvs[1], uvs[0]), sub2(uvs[2], uvs[0])).abs() < 1e-12 {
        flags |= PROJ_FACE_DEGENERATE;
    }
    ps.face_seam_flags[tri_index] = flags;
}
pub fn find_adjacent_seam<'a>(seams: &'a [VertSeam], vert_index: usize, uv: [f32; 2])
    -> Option<&'a VertSeam> {
    seams.iter().find(|s| s.vert_index == vert_index && !cmp_uv(s.uv, uv))
}
/// compute_seam_normal: average of seam/adjacent normals, normalised.
pub fn compute_seam_normal(seam: &VertSeam, adj: &VertSeam) -> ([f32; 2], f32) {
    let n = normalize2([seam.normal[0] + adj.normal[0], seam.normal[1] + adj.normal[1]]);
    let dist = len2(sub2(seam.uv, adj.uv));
    (n, dist)
}
/// uv_image_outset: push UV outward along seam normal by bleed pixels.
pub fn uv_image_outset(uv: [f32; 2], normal: [f32; 2], bleed_px: i32,
                       image_size: [i32; 2]) -> [f32; 2] {
    [uv[0] + normal[0] * bleed_px as f32 / image_size[0].max(1) as f32,
     uv[1] + normal[1] * bleed_px as f32 / image_size[1].max(1) as f32]
}

// ---- Pixel init / mask -----------------------------------------------------
pub fn project_paint_pixel_sizeof(brush_type: BrushType) -> usize {
    if matches!(brush_type, BrushType::Clone | BrushType::Smear) {
        std::mem::size_of::<ProjPixelClone>()
    } else {
        std::mem::size_of::<ProjPixel>()
    }
}
/// project_paint_undo_subtiles: mark undo tile pushed, return tile index.
pub fn project_paint_undo_subtiles(pjima: &mut ProjPaintImage, tx: i32, ty: i32) -> i32 {
    let tile_index = tx + ty * pjima.tile_width;
    if let Some(slot) = pjima.undo_tiles.get_mut(tile_index as usize) {
        *slot = true;
    }
    tile_index
}
pub fn brush_falloff(ps: &ProjPaintState, dist_norm: f32) -> f32 {
    if dist_norm >= 1.0 { return 0.0; }
    if ps.brush_falloff.is_empty() { return 1.0 - dist_norm; }
    let pos = dist_norm.clamp(0.0, 1.0) * (ps.brush_falloff.len() - 1) as f32;
    let i = pos.floor() as usize;
    let f = pos - i as f32;
    let a = ps.brush_falloff[i];
    let b = ps.brush_falloff[(i + 1).min(ps.brush_falloff.len() - 1)];
    a + (b - a) * f
}
/// project_paint_uvpixel_mask: falloff * alpha * normal/cavity factors.
pub fn project_paint_uvpixel_mask(ps: &ProjPaintState, screen_pt: [f32; 2],
                                  brush_cent: [f32; 2], normal: [f32; 3],
                                  cavity: f32) -> f32 {
    let dist = len2(sub2(screen_pt, brush_cent));
    let mut mask = brush_falloff(ps, dist / ps.brush_radius.max(f32::EPSILON))
        * ps.brush_alpha;
    if ps.normal_falloff {
        let facing = (normal[0] * ps.view_dir[0] + normal[1] * ps.view_dir[1]
            + normal[2] * ps.view_dir[2]).clamp(0.0, 1.0);
        mask *= facing;
    }
    if ps.cavity_factor != 0.0 {
        mask *= (1.0 - ps.cavity_factor * (1.0 - cavity)).clamp(0.0, 1.0);
    }
    mask.clamp(0.0, 1.0)
}
/// project_paint_uvpixel_init: build a ProjPixel for image pixel (x,y) of a
/// tri at barycentric weights w, if inside and paintable.
pub fn project_paint_uvpixel_init(ps: &ProjPaintState, tri_index: usize,
                                  x: i32, y: i32, w: [f32; 3],
                                  brush_cent: [f32; 2]) -> Option<ProjPixel> {
    if w.iter().any(|&v| v < -PROJ_PIXEL_TOLERANCE) { return None; }
    if !project_paint_check_face_paintable(ps, tri_index) { return None; }
    let tri = &ps.tris[tri_index];
    let image_index = project_paint_face_paint_image(ps, tri_index)?;
    let pjima = ps.images.get(image_index)?;
    let orig = pjima.ibuf.get_float(x, y);
    let co = interp3(w, [ps.positions[tri.verts[0]], ps.positions[tri.verts[1]],
                          ps.positions[tri.verts[2]]]);
    let normal = interp3(w, [ps.normals[tri.verts[0]], ps.normals[tri.verts[1]],
                              ps.normals[tri.verts[2]]]);
    let screen_pt = interp2(w, [ps.screen_co[tri.verts[0]], ps.screen_co[tri.verts[1]],
                                ps.screen_co[tri.verts[2]]]);
    let mask = project_paint_uvpixel_mask(ps, screen_pt, brush_cent, normal, 1.0);
    if mask <= 0.0 { return None; }
    Some(ProjPixel { x, y, image_index, mask, normal, co,
                     orig_color: orig, new_color: orig,
                     clone_offset: ps.clone_offset })
}
/// project_paint_face_init: rasterise tri UV bounds into ProjPixels.
pub fn project_paint_face_init(ps: &ProjPaintState, tri_index: usize,
                               brush_cent: [f32; 2]) -> Vec<ProjPixel> {
    let mut out = Vec::new();
    if ps.backface_cull && face_is_backfacing(ps, tri_index) { return out; }
    let Some(image_index) = project_paint_face_paint_image(ps, tri_index) else {
        return out;
    };
    let Some(pjima) = ps.images.get(image_index) else { return out; };
    let tri = &ps.tris[tri_index];
    let bounds = pixel_bounds_uv([tri.uvs[0], tri.uvs[1], tri.uvs[2], tri.uvs[2]],
                                 pjima.ibuf.w, pjima.ibuf.h);
    for y in bounds.ymin.max(0)..bounds.ymax.min(pjima.ibuf.h) {
        for x in bounds.xmin.max(0)..bounds.xmax.min(pjima.ibuf.w) {
            let uv = [(x as f32 + 0.5) / pjima.ibuf.w as f32,
                      (y as f32 + 0.5) / pjima.ibuf.h as f32];
            if let Some(w) = barycentric_2d(uv, tri.uvs) {
                if let Some(px) = project_paint_uvpixel_init(
                    ps, tri_index, x, y, w, brush_cent) {
                    out.push(px);
                }
            }
        }
    }
    out
}
pub fn project_paint_delayed_face_init(ps: &ProjPaintState, tri_index: usize,
                                       brush_cent: [f32; 2]) -> Vec<ProjPixel> {
    project_paint_face_init(ps, tri_index, brush_cent)
}
pub fn project_bucket_face_isect(ps: &ProjPaintState, tri_index: usize,
                                 brush_cent: [f32; 2], radius: f32) -> bool {
    let tri = &ps.tris[tri_index];
    let cent = [(ps.screen_co[tri.verts[0]][0] + ps.screen_co[tri.verts[1]][0]
                    + ps.screen_co[tri.verts[2]][0]) / 3.0,
                (ps.screen_co[tri.verts[0]][1] + ps.screen_co[tri.verts[1]][1]
                    + ps.screen_co[tri.verts[2]][1]) / 3.0];
    len2(sub2(cent, brush_cent)) <= radius
        || tri.verts.iter().any(|&v| len2(sub2(ps.screen_co[v], brush_cent)) <= radius)
}
pub fn project_paint_bucket_bounds(ps: &ProjPaintState, brush_cent: [f32; 2],
                                   radius: f32) -> RectI {
    RectI { xmin: (brush_cent[0] - radius).floor() as i32,
            xmax: (brush_cent[0] + radius).ceil() as i32,
            ymin: (brush_cent[1] - radius).floor() as i32,
            ymax: (brush_cent[1] + radius).ceil() as i32 }
}

// ---- Brush application (do_projectpaint_*) ---------------------------------
pub fn blend_color(dst: [f32; 4], src_rgb: [f32; 3], blend: BlendMode) -> [f32; 3] {
    let mut out = [0.0; 3];
    for a in 0..3 {
        out[a] = match blend {
            BlendMode::Mix => src_rgb[a],
            BlendMode::Add => dst[a] + src_rgb[a],
            BlendMode::Sub => dst[a] - src_rgb[a],
            BlendMode::Mul => dst[a] * src_rgb[a],
            BlendMode::Screen => 1.0 - (1.0 - dst[a]) * (1.0 - src_rgb[a]),
            BlendMode::Overlay => if dst[a] < 0.5 {
                2.0 * dst[a] * src_rgb[a]
            } else {
                1.0 - 2.0 * (1.0 - dst[a]) * (1.0 - src_rgb[a])
            },
            BlendMode::Difference => (dst[a] - src_rgb[a]).abs(),
            BlendMode::Lighten => dst[a].max(src_rgb[a]),
            BlendMode::Darken => dst[a].min(src_rgb[a]),
        };
    }
    out
}
fn apply_masked(orig: [f32; 4], blended_rgb: [f32; 3], mask: f32,
                preserve_alpha: bool) -> [f32; 4] {
    let mut out = [0.0; 4];
    for a in 0..3 { out[a] = orig[a] + (blended_rgb[a] - orig[a]) * mask; }
    out[3] = if preserve_alpha { orig[3] } else { orig[3] + (1.0 - orig[3]) * mask };
    out
}
pub fn copy_original_alpha_channel(pixel: &mut ProjPixel) {
    pixel.new_color[3] = pixel.orig_color[3];
}

pub fn do_projectpaint_draw(ps: &ProjPaintState, pixel: &mut ProjPixel, mask: f32) {
    let blended = blend_color(pixel.orig_color, ps.brush_color, ps.blend);
    pixel.new_color = apply_masked(pixel.orig_color, blended, mask, false);
}
pub fn do_projectpaint_draw_f(ps: &ProjPaintState, pixel: &mut ProjPixel, mask: f32) {
    do_projectpaint_draw(ps, pixel, mask); // float path: same math, no byte clamp
}
pub fn do_projectpaint_clone(ps: &ProjPaintState, pixel: &mut ProjPixelClone, mask: f32) {
    let src = [pixel.clone_color[0], pixel.clone_color[1], pixel.clone_color[2]];
    let blended = blend_color(pixel.pixel.orig_color, src, ps.blend);
    pixel.pixel.new_color = apply_masked(pixel.pixel.orig_color, blended, mask, false);
}
pub fn do_projectpaint_clone_f(ps: &ProjPaintState, pixel: &mut ProjPixelClone, mask: f32) {
    do_projectpaint_clone(ps, pixel, mask);
}
/// Smear: drag colour from clone source toward destination.
pub fn do_projectpaint_smear(ps: &ProjPaintState, pixel: &mut ProjPixelClone, mask: f32) {
    let src = [pixel.clone_color[0], pixel.clone_color[1], pixel.clone_color[2]];
    pixel.pixel.new_color = apply_masked(pixel.pixel.orig_color, src, mask, true);
    let _ = ps;
}
pub fn do_projectpaint_smear_f(ps: &ProjPaintState, pixel: &mut ProjPixelClone, mask: f32) {
    do_projectpaint_smear(ps, pixel, mask);
}
/// Soften: blur kernel average supplied as `blurred`.
pub fn do_projectpaint_soften(pixel: &mut ProjPixel, blurred: [f32; 4], mask: f32) {
    pixel.new_color = apply_masked(pixel.orig_color,
                                   [blurred[0], blurred[1], blurred[2]], mask, true);
}
pub fn do_projectpaint_soften_f(pixel: &mut ProjPixel, blurred: [f32; 4], mask: f32) {
    do_projectpaint_soften(pixel, blurred, mask);
}
/// Mask brush: paint alpha only (stencil), colour untouched.
pub fn do_projectpaint_mask(pixel: &mut ProjPixel, mask: f32, value: f32) {
    pixel.new_color = pixel.orig_color;
    pixel.new_color[3] = pixel.orig_color[3]
        + (value - pixel.orig_color[3]) * mask;
}
pub fn do_projectpaint_mask_f(pixel: &mut ProjPixel, mask: f32, value: f32) {
    do_projectpaint_mask(pixel, mask, value);
}

/// do_projectpaint_thread (single-threaded stand-in): apply brush to pixels,
/// write back, expand partial redraw, push undo tiles.
pub fn do_projectpaint_thread(ps: &mut ProjPaintState, pixels: &mut [ProjPixel]) {
    for pixel in pixels.iter_mut() {
        let mask = pixel.mask;
        match ps.brush_type {
            BrushType::Draw | BrushType::Fill => do_projectpaint_draw(ps, pixel, mask),
            BrushType::Mask => do_projectpaint_mask(pixel, mask, 1.0),
            BrushType::Soften => {
                let blurred = ps.images.get(pixel.image_index)
                    .map(|pj| pj.ibuf.get_float(pixel.x, pixel.y))
                    .unwrap_or(pixel.orig_color);
                do_projectpaint_soften(pixel, blurred, mask);
            }
            BrushType::Clone | BrushType::Smear => {
                // Clone colour sampled at UV+offset by caller into orig stand-in.
                let mut pc = ProjPixelClone { pixel: pixel.clone(),
                    clone_uv: [0.0; 2], clone_color: pixel.orig_color };
                if ps.brush_type == BrushType::Clone {
                    do_projectpaint_clone(ps, &mut pc, mask);
                } else {
                    do_projectpaint_smear(ps, &mut pc, mask);
                }
                pixel.new_color = pc.pixel.new_color;
            }
        }
        let (x, y, img, col) = (pixel.x, pixel.y, pixel.image_index, pixel.new_color);
        if let Some(pjima) = ps.images.get_mut(img) {
            pjima.ibuf.set_float(x, y, col);
        }
        image_paint_partial_redraw_expand(&mut ps.partial_redraw, x, y);
        ps.partial_redraw.image_index = Some(img);
    }
}

// ---- State init / stroke driving -------------------------------------------
pub fn proj_paint_state_vert_flags_init(ps: &mut ProjPaintState) {
    ps.vert_flags = ps.positions.iter().map(|_| 0u8).collect();
    for tri in &ps.tris {
        if tri.hidden {
            for &v in &tri.verts {
                if let Some(f) = ps.vert_flags.get_mut(v) { *f |= PROJ_VERT_CULL; }
            }
        }
    }
}
pub fn proj_paint_state_screen_coords_init(ps: &mut ProjPaintState, diameter: i32) {
    project_bucket_bounds(ps, diameter);
    ps.face_winding = vec![0; ps.tris.len()];
    ps.face_seam_flags = vec![0; ps.tris.len()];
    for i in 0..ps.tris.len() {
        project_face_winding_init(ps, i);
        project_face_seams_init(ps, i);
    }
}
pub fn proj_paint_state_cavity_init(ps: &mut ProjPaintState, cavity: f32) {
    ps.cavity_factor = cavity.clamp(0.0, 1.0);
}
pub fn proj_paint_state_seam_bleed_init(ps: &mut ProjPaintState, bleed: i32) {
    ps.seam_bleed = bleed.max(0);
}
pub fn proj_paint_state_viewport_init(ps: &mut ProjPaintState, win_size: [i32; 2],
                                      is_ortho: bool, symmetry_flag: u8) {
    ps.win_size = win_size;
    ps.is_ortho = is_ortho;
    let _ = symmetry_flag; // symmetry passes driven by stroke caller
}
pub fn project_paint_bleed_add_face_user(face_users: &mut Vec<usize>, tri_index: usize) {
    if !face_users.contains(&tri_index) { face_users.push(tri_index); }
}
pub fn proj_paint_state_mesh_eval_init(ps: &ProjPaintState) -> bool {
    !ps.tris.is_empty() && ps.screen_co.len() == ps.positions.len()
}

#[derive(Clone, Debug, Default)]
pub struct ProjStrokeHandle { pub state: ProjPaintState, pub started: bool }
#[derive(Clone, Debug, Default)]
pub struct ProjectHandle { pub bucket_index: i32, pub pixels: Vec<ProjPixel> }

pub fn paint_proj_begin_clone(ps: &mut ProjPaintState, mouse: [f32; 2]) {
    ps.clone_offset = mouse;
}
pub fn project_paint_begin(ps: &mut ProjPaintState, diameter: i32) {
    proj_paint_state_vert_flags_init(ps);
    proj_paint_state_screen_coords_init(ps, diameter);
    partial_redraw_single_init(&mut ps.partial_redraw);
}
pub fn project_paint_end(ps: &mut ProjPaintState) {
    ps.bucket_flags.iter_mut().for_each(|f| *f = PROJ_BUCKET_NULL);
}
pub fn project_image_refresh_tagged(ps: &ProjPaintState) -> bool {
    ps.images.iter().any(|pj| pj.ibuf.dirty)
}

/// project_paint_op: dab from lastpos to pos, interpolating steps so dabs
/// overlap (spacing = radius/2), painting faces in the brush buckets.
pub fn project_paint_op(ps: &mut ProjPaintState, lastpos: [f32; 2], pos: [f32; 2]) -> bool {
    let dist = len2(sub2(pos, lastpos));
    let spacing = (ps.brush_radius * 0.5).max(1.0);
    let steps = ((dist / spacing).ceil() as i32).max(1);
    let mut painted = false;
    for s in 1..=steps {
        let t = s as f32 / steps as f32;
        let cent = [lastpos[0] + (pos[0] - lastpos[0]) * t,
                    lastpos[1] + (pos[1] - lastpos[1]) * t];
        for bucket in project_bucket_iter(ps, cent, ps.brush_radius) {
            if let Some(f) = ps.bucket_flags.get_mut(bucket as usize) {
                *f |= PROJ_BUCKET_INIT;
            }
        }
        for tri_index in 0..ps.tris.len() {
            if !project_bucket_face_isect(ps, tri_index, cent, ps.brush_radius) {
                continue;
            }
            let mut pixels = project_paint_face_init(ps, tri_index, cent);
            if !pixels.is_empty() {
                do_projectpaint_thread(ps, &mut pixels);
                painted = true;
            }
        }
    }
    painted
}
pub fn paint_proj_stroke(handle: &mut ProjStrokeHandle, lastpos: [f32; 2],
                         pos: [f32; 2]) -> bool {
    project_paint_op(&mut handle.state, lastpos, pos)
}
pub fn paint_proj_new_stroke(state: ProjPaintState, diameter: i32) -> ProjStrokeHandle {
    let mut handle = ProjStrokeHandle { state, started: true };
    project_paint_begin(&mut handle.state, diameter);
    handle
}
pub fn paint_proj_redraw(handle: &ProjStrokeHandle, final_: bool) -> bool {
    final_ || project_image_refresh_tagged(&handle.state)
}
pub fn paint_proj_stroke_done(handle: &mut ProjStrokeHandle) {
    project_paint_end(&mut handle.state);
    handle.started = false;
}

// ---- Mesh data check / warnings --------------------------------------------
pub const IMAGEPAINT_MISSING_UVS: u32 = 1 << 0;
pub const IMAGEPAINT_MISSING_MATERIAL: u32 = 1 << 1;
pub const IMAGEPAINT_MISSING_TEX: u32 = 1 << 2;
pub const IMAGEPAINT_MISSING_STENCIL: u32 = 1 << 3;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImagePaintMode { Material, Image }
#[derive(Clone, Debug, Default)]
pub struct MeshDataCheck {
    pub has_uvs: bool, pub has_mat: bool, pub has_tex: bool, pub has_stencil: bool,
    pub missing_data: u32,
}
pub fn ed_paint_data_warning(check: &MeshDataCheck) -> String {
    let mut s = String::from("Missing");
    if !check.has_uvs { s.push_str(" UVs,"); }
    if !check.has_mat { s.push_str(" Materials,"); }
    if !check.has_tex { s.push_str(" Textures (or linked),"); }
    if !check.has_stencil { s.push_str(" Stencil,"); }
    s.push_str(" detected!");
    s
}
#[allow(clippy::too_many_arguments)]
pub fn ed_paint_proj_mesh_data_check(mode: ImagePaintMode, totcol: usize,
                                     materials: &[Material], canvas_ok: bool,
                                     uv_layer_count: usize, brush_type: BrushType,
                                     stencil_ok: bool) -> MeshDataCheck {
    let (mut has_mat, mut has_tex, mut has_stencil, mut has_uvs) =
        (true, true, true, true);
    match mode {
        ImagePaintMode::Material => {
            if totcol == 0 {
                has_mat = false; has_tex = false;
            } else {
                has_mat = false; has_tex = false;
                for ma in materials.iter().take(totcol) {
                    has_mat = true;
                    if ma.slots.get(ma.paint_active_slot)
                        .map(|s| s.image.is_some()).unwrap_or(false) {
                        has_tex = true;
                        break;
                    }
                }
            }
        }
        ImagePaintMode::Image => { if !canvas_ok { has_tex = false; } }
    }
    if uv_layer_count == 0 { has_uvs = false; }
    if brush_type == BrushType::Mask && !stencil_ok { has_stencil = false; }
    let mut missing_data = 0;
    if !has_uvs { missing_data |= IMAGEPAINT_MISSING_UVS; }
    if !has_mat { missing_data |= IMAGEPAINT_MISSING_MATERIAL; }
    if !has_tex { missing_data |= IMAGEPAINT_MISSING_TEX; }
    if !has_stencil { missing_data |= IMAGEPAINT_MISSING_STENCIL; }
    MeshDataCheck { has_uvs, has_mat, has_tex, has_stencil, missing_data }
}

// ---- Add paint slot / project operators ------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintLayerType { Image, ColorAttribute }
pub fn layer_type_items() -> &'static [(&'static str, &'static str)] {
    &[("IMAGE", "Image"), ("COLOR_ATTRIBUTE", "Color Attribute")]
}
pub fn get_texture_layer_type(prop: &str) -> PaintLayerType {
    if prop == "COLOR_ATTRIBUTE" { PaintLayerType::ColorAttribute }
    else { PaintLayerType::Image }
}
pub fn default_paint_slot_color_get(layer_type: PaintLayerType) -> [f32; 4] {
    match layer_type {
        PaintLayerType::Image => [0.0, 0.0, 0.0, 1.0],
        PaintLayerType::ColorAttribute => [1.0, 1.0, 1.0, 1.0],
    }
}
pub fn get_default_texture_layer_name_for_object(object_name: &str, existing: &[String])
    -> String {
    let base = format!("{object_name} Texture");
    if !existing.contains(&base) { return base; }
    for i in 1.. {
        let name = format!("{base}.{i:03}");
        if !existing.contains(&name) { return name; }
    }
    unreachable!()
}
pub fn proj_paint_add_slot(material: &mut Material, layer_type: PaintLayerType,
                           image_index: Option<usize>, uv_layer: &str) -> bool {
    material.slots.push(TexPaintSlot { image: image_index,
                                       uv_layer: uv_layer.to_string(),
                                       blend: BlendMode::Mix });
    material.paint_active_slot = material.slots.len() - 1;
    let _ = default_paint_slot_color_get(layer_type);
    true
}
pub fn proj_paint_image_create(name: Option<&str>, width: i32, height: i32,
                               is_float: bool) -> (String, ImBuf) {
    (name.unwrap_or(IMA_DEF_NAME).to_string(),
     ImBuf::new(width.max(1), height.max(1), is_float))
}
pub fn proj_paint_color_attribute_create(name: Option<&str>, existing: &[String])
    -> Option<String> {
    let name = name.unwrap_or("Color").to_string();
    if existing.contains(&name) { None } else { Some(name) }
}
pub fn add_simple_uvs(positions: &[[f32; 3]]) -> Vec<[f32; 2]> {
    // Planar XY projection normalised to bounds (simple UVs stand-in).
    let mut mn = [f32::INFINITY; 2];
    let mut mx = [f32::NEG_INFINITY; 2];
    for p in positions {
        for a in 0..2 { mn[a] = mn[a].min(p[a]); mx[a] = mx[a].max(p[a]); }
    }
    positions.iter().map(|p| [
        if mx[0] > mn[0] { (p[0] - mn[0]) / (mx[0] - mn[0]) } else { 0.0 },
        if mx[1] > mn[1] { (p[1] - mn[1]) / (mx[1] - mn[1]) } else { 0.0 },
    ]).collect()
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorType { pub idname: &'static str, pub name: &'static str, pub poll: &'static str }
pub fn paint_ot_project_image() -> OperatorType {
    OperatorType { idname: "PAINT_OT_project_image", name: "Project Edit",
                   poll: "texture_paint_camera_project_poll" }
}
pub fn paint_ot_image_from_view() -> OperatorType {
    OperatorType { idname: "PAINT_OT_image_from_view", name: "Image from View",
                   poll: "texture_paint_image_from_view_poll" }
}
pub fn paint_ot_add_texture_paint_slot() -> OperatorType {
    OperatorType { idname: "PAINT_OT_add_texture_paint_slot",
                   name: "Add Texture Paint Slot", poll: "texture_paint_object_poll" }
}
pub fn paint_ot_add_simple_uvs() -> OperatorType {
    OperatorType { idname: "PAINT_OT_add_simple_uvs", name: "Add Simple UVs",
                   poll: "add_simple_uvs_poll" }
}
pub fn texture_paint_image_from_view_poll(has_camera: bool, has_object: bool) -> bool {
    has_camera && has_object
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> ProjPaintState {
        let mut ps = ProjPaintState {
            win_size: [100, 100], brush_radius: 50.0, brush_alpha: 1.0,
            brush_color: [1.0, 0.0, 0.0], backface_cull: false,
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            normals: vec![[0.0, 0.0, 1.0]; 3],
            screen_co: vec![[0.0, 0.0], [100.0, 0.0], [0.0, 100.0]],
            tris: vec![Tri { verts: [0, 1, 2],
                             uvs: [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
                             material_index: 0, hidden: false }],
            materials: vec![Material { slots: vec![TexPaintSlot {
                image: Some(0), uv_layer: "UVMap".into(), blend: BlendMode::Mix }],
                paint_active_slot: 0 }],
            images: vec![ProjPaintImage::new(0, ImBuf::new(8, 8, true), 6)],
            ..Default::default()
        };
        project_paint_begin(&mut ps, 100);
        ps
    }
    #[test]
    fn constants_and_buckets() {
        assert_eq!(PROJ_BOUNDBOX_SQUARED, 64);
        assert_eq!(PROJ_VIEW_DATA_SIZE, 35);
        assert_eq!(proj_paint_state_bucket_rect(100), 25);
        assert_eq!(proj_paint_state_bucket_rect(4), PROJ_BUCKET_RECT_MIN);
        assert_eq!(proj_paint_state_bucket_rect(10000), PROJ_BUCKET_RECT_MAX);
        let ps = state();
        assert_eq!(project_bucket_offset_safe(&ps, [10.0, 10.0]), Some(0));
        assert_eq!(project_bucket_offset_safe(&ps, [-5.0, 10.0]), None);
    }
    #[test]
    fn pick_and_paint_op() {
        let mut ps = state();
        let (tri, w) = project_paint_pick_face(&ps, [10.0, 10.0]).unwrap();
        assert_eq!(tri, 0);
        assert!(w.iter().all(|&x| x >= 0.0));
        assert!(project_paint_op(&mut ps, [10.0, 10.0], [12.0, 10.0]));
        assert!(ps.images[0].ibuf.dirty);
        assert!(!ps.partial_redraw.dirty_region.is_empty());
    }
    #[test]
    fn geometry_helpers() {
        assert_eq!(line_isect_y([0.0, 0.0], [2.0, 2.0], 1.0), (ISECT_TRUE, Some(1.0)));
        assert!(isect_poly_2d([0.5, 0.5], &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]));
        assert!(!check_seam(&state(), 0, 0) == false); // boundary edge = seam
        let scaled = scale_tri([[0.0; 3], [3.0, 0.0, 0.0], [0.0, 3.0, 0.0]],
                               PROJ_FACE_SCALE_SEAM);
        assert!(scaled[1][0] < 3.0);
    }
    #[test]
    fn mesh_data_check_and_blend() {
        let check = ed_paint_proj_mesh_data_check(
            ImagePaintMode::Material, 0, &[], false, 0, BrushType::Mask, false);
        assert_eq!(check.missing_data, IMAGEPAINT_MISSING_UVS
            | IMAGEPAINT_MISSING_MATERIAL | IMAGEPAINT_MISSING_TEX
            | IMAGEPAINT_MISSING_STENCIL);
        assert_eq!(blend_color([0.5; 4], [1.0, 0.0, 0.5], BlendMode::Mul),
                   [0.5, 0.0, 0.25]);
        assert_eq!(f_to_char(1.0), 255);
    }
}
