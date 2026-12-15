//! Conversion of `source/blender/render/intern/bake.cc`: bake pixel
//! population by UV rasterization, denoise margin, mask/margin filling,
//! high-poly ray casting from cage/extrusion origins, and normal-space
//! conversion (world/object/tangent) with swizzle compression.
//! Mesh/BVH/ImBuf are stand-ins (plain triangle lists); rasterization,
//! ray casting and normal math are real.

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/bake.cc";
pub const ORIGINAL_LINES: u32 = 1169;
pub const STATUS: &str =
    "written-partial: Mesh/BVH/ImBuf and tangent-space generation are stand-ins";

pub const FILTER_MASK_NULL: u8 = 0;
pub const FILTER_MASK_USED: u8 = 1;
pub const FILTER_MASK_MARGIN: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeNormalSwizzle { PosX, PosY, PosZ, NegX, NegY, NegZ }
impl BakeNormalSwizzle {
    fn index_sign(self) -> (usize, f32) {
        use BakeNormalSwizzle::*;
        match self {
            PosX => (0, 1.0), PosY => (1, 1.0), PosZ => (2, 1.0),
            NegX => (0, -1.0), NegY => (1, -1.0), NegZ => (2, -1.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BakePixel {
    pub primitive_id: i32,
    pub object_id: i32,
    pub seed: i32,
    /// Barycentric-ish UV within the primitive (u, v; w = 1-u-v).
    pub uv: [f32; 2],
    pub du_dx: f32, pub du_dy: f32,
    pub dv_dx: f32, pub dv_dy: f32,
    pub is_margin: bool,
}
impl Default for BakePixel {
    fn default() -> Self {
        BakePixel { primitive_id: -1, object_id: 0, seed: 0, uv: [0.0; 2],
                    du_dx: 0.0, du_dy: 0.0, dv_dx: 0.0, dv_dy: 0.0,
                    is_margin: false }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BakeImage {
    pub width: i32,
    pub height: i32,
    pub offset: usize,
    pub uv_offset: [f32; 2],
}
impl BakeImage {
    pub fn pixels(&self) -> usize {
        (self.width.max(0) * self.height.max(0)) as usize
    }
}

#[derive(Clone, Debug, Default)]
pub struct BakeTargets {
    pub images: Vec<BakeImage>,
    pub material_to_image: Vec<Option<usize>>,
    pub is_noncolor: bool,
}

/// Tessellated triangle with everything bake needs.
#[derive(Clone, Copy, Debug)]
pub struct TriTessFace {
    pub positions: [[f32; 3]; 3],
    pub vert_normals: [[f32; 3]; 3],
    /// Tangent + bitangent sign per corner (Mikktspace w).
    pub tspace: [[f32; 4]; 3],
    pub loop_normals: Option<[[f32; 3]; 3]>,
    pub normal: [f32; 3],
    pub is_smooth: bool,
    pub uvs: [[f32; 2]; 3],
    pub material_index: i32,
}
impl TriTessFace {
    pub fn flat(positions: [[f32; 3]; 3], uvs: [[f32; 2]; 3]) -> Self {
        let n = normalize(cross(sub(positions[1], positions[0]),
                                sub(positions[2], positions[0])));
        TriTessFace { positions, vert_normals: [n; 3],
            tspace: [[1.0, 0.0, 0.0, 1.0]; 3], loop_normals: None,
            normal: n, is_smooth: false, uvs, material_index: 0 }
    }
    pub fn interp_position(&self, bary: [f32; 3]) -> [f32; 3] {
        interp3(&self.positions, bary)
    }
    pub fn interp_normal(&self, bary: [f32; 3]) -> [f32; 3] {
        if self.is_smooth {
            let src = self.loop_normals.as_ref().unwrap_or(&self.vert_normals);
            normalize(interp3(src, bary))
        } else {
            self.normal
        }
    }
}

// ---- small vec helpers -------------------------------------------------
pub fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn scale(a: [f32; 3], s: f32) -> [f32; 3] { [a[0] * s, a[1] * s, a[2] * s] }
pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1],
     a[2] * b[0] - a[0] * b[2],
     a[0] * b[1] - a[1] * b[0]]
}
pub fn normalize(a: [f32; 3]) -> [f32; 3] {
    let len = dot(a, a).sqrt();
    if len < 1e-12 { [0.0, 0.0, 1.0] } else { scale(a, 1.0 / len) }
}
pub fn interp3(v: &[[f32; 3]; 3], bary: [f32; 3]) -> [f32; 3] {
    [v[0][0] * bary[0] + v[1][0] * bary[1] + v[2][0] * bary[2],
     v[0][1] * bary[0] + v[1][1] * bary[1] + v[2][1] * bary[2],
     v[0][2] * bary[0] + v[1][2] * bary[1] + v[2][2] * bary[2]]
}
/// Column-major 4x4 times direction (no translation).
pub fn mat3_mul(m: &[[f32; 4]; 4], v: [f32; 3]) -> [f32; 3] {
    [m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
     m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
     m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2]]
}
/// Transposed 3x3 times vector (world -> object for normals upstream).
pub fn mat3_transposed_mul(m: &[[f32; 4]; 4], v: [f32; 3]) -> [f32; 3] {
    [m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
     m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
     m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2]]
}
pub fn mat4_mul_point(m: &[[f32; 4]; 4], v: [f32; 3]) -> [f32; 3] {
    add(mat3_mul(m, v), [m[3][0], m[3][1], m[3][2]])
}
pub const IDENTITY4: [[f32; 4]; 4] =
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
     [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

// ---- mask / margin -----------------------------------------------------
pub fn bake_mask_fill(pixels: &[BakePixel], mask: &mut [u8]) {
    for (px, m) in pixels.iter().zip(mask.iter_mut()) {
        if px.primitive_id != -1 && !px.is_margin {
            *m = FILTER_MASK_USED;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeMarginType { AdjacentFaces, Extend }

#[derive(Clone, Debug)]
pub struct ImBufStandIn {
    pub x: usize, pub y: usize, pub channels: usize,
    pub float_data: Vec<f32>,
    pub can_contain_alpha: bool,
}
impl ImBufStandIn {
    pub fn new(x: usize, y: usize, channels: usize) -> Self {
        ImBufStandIn { x, y, channels,
                       float_data: vec![0.0; x * y * channels],
                       can_contain_alpha: true }
    }
    pub fn rectfill(&mut self, color: [f32; 4]) {
        for px in self.float_data.chunks_mut(self.channels) {
            for (i, v) in px.iter_mut().enumerate() {
                *v = color[i.min(3)];
            }
        }
    }
    pub fn rectfill_alpha(&mut self, alpha: f32) {
        if self.channels == 4 {
            for px in self.float_data.chunks_mut(4) { px[3] = alpha; }
        }
    }
}

/// Extend island colours into masked-out pixels by repeated neighbour
/// copying (IMB_filter_extend stand-in).
pub fn filter_extend(ibuf: &mut ImBufStandIn, mask: &mut [u8], margin: i32) {
    let (w, h, ch) = (ibuf.x, ibuf.y, ibuf.channels);
    for _ in 0..margin.max(0) {
        let snapshot = ibuf.float_data.clone();
        let prev_mask = mask.to_vec();
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if prev_mask[i] != FILTER_MASK_NULL { continue; }
                let neighbours = [(x.wrapping_sub(1), y), (x + 1, y),
                                  (x, y.wrapping_sub(1)), (x, y + 1)];
                for (nx, ny) in neighbours {
                    if nx < w && ny < h && prev_mask[ny * w + nx] == FILTER_MASK_USED {
                        let src = (ny * w + nx) * ch;
                        ibuf.float_data[i * ch..(i + 1) * ch]
                            .copy_from_slice(&snapshot[src..src + ch]);
                        mask[i] = FILTER_MASK_MARGIN;
                        break;
                    }
                }
            }
        }
        for m in mask.iter_mut() {
            if *m == FILTER_MASK_MARGIN { *m = FILTER_MASK_USED; }
        }
    }
}

/// RE_bake_margin: adjacent-faces or extend, then alpha is forced to 1
/// for images that cannot contain alpha.
pub fn bake_margin(ibuf: &mut ImBufStandIn, mask: &mut [u8], margin: i32,
                   margin_type: BakeMarginType,
                   adjacent: impl FnOnce(&mut ImBufStandIn, &mut [u8], i32)) {
    match margin_type {
        BakeMarginType::AdjacentFaces => adjacent(ibuf, mask, margin),
        BakeMarginType::Extend => filter_extend(ibuf, mask, margin),
    }
    if !ibuf.can_contain_alpha {
        ibuf.rectfill_alpha(1.0);
    }
}

// ---- pixel population --------------------------------------------------
/// UV differentials for a triangle (dPdu = P1-P3 convention upstream).
pub fn bake_differentials(uvs: &[[f32; 2]; 3]) -> (f32, f32, f32, f32) {
    let a = (uvs[1][0] - uvs[0][0]) * (uvs[2][1] - uvs[0][1])
        - (uvs[2][0] - uvs[0][0]) * (uvs[1][1] - uvs[0][1]);
    if a.abs() > f32::EPSILON {
        let inv = 1.0 / a;
        ((uvs[1][1] - uvs[2][1]) * inv,   // du_dx
         (uvs[2][0] - uvs[1][0]) * inv,   // du_dy
         (uvs[2][1] - uvs[0][1]) * inv,   // dv_dx
         (uvs[0][0] - uvs[2][0]) * inv)   // dv_dy
    } else {
        (0.0, 0.0, 0.0, 0.0)
    }
}

fn barycentric_uv(uvs: &[[f32; 2]; 3], p: [f32; 2]) -> Option<[f32; 3]> {
    let [a, b, c] = *uvs;
    let det = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
    if det.abs() < 1e-12 { return None; }
    let w0 = ((b[1] - c[1]) * (p[0] - c[0]) + (c[0] - b[0]) * (p[1] - c[1])) / det;
    let w1 = ((c[1] - a[1]) * (p[0] - c[0]) + (a[0] - c[0]) * (p[1] - c[1])) / det;
    Some([w0, w1, 1.0 - w0 - w1])
}

/// Rasterize low-poly UV triangles into bake pixels per target image.
/// Material index (clamped) selects the image; `conservative` widens
/// coverage slightly like the wireframe-conservative zspan path.
pub fn bake_pixels_populate(tris: &[TriTessFace], targets: &BakeTargets,
                            margin: i32, conservative: bool) -> Vec<BakePixel> {
    let total: usize = targets.images.iter().map(|i| i.pixels()).sum();
    let mut pixels = vec![BakePixel::default(); total];
    if tris.is_empty() { return pixels; }
    let materials_num = targets.material_to_image.len().max(1);
    for (prim_id, tri) in tris.iter().enumerate() {
        let material = tri.material_index.clamp(0, materials_num as i32 - 1) as usize;
        let image_id = targets.material_to_image.get(material)
            .copied().flatten().unwrap_or(0);
        let Some(image) = targets.images.get(image_id) else { continue };
        let (w, h) = (image.width.max(0) as usize, image.height.max(0) as usize);
        if w == 0 || h == 0 { continue; }
        let uvs = tri.uvs.map(|uv| [uv[0] - image.uv_offset[0],
                                     uv[1] - image.uv_offset[1]]);
        let (du_dx, du_dy, dv_dx, dv_dy) = bake_differentials(&uvs);
        // Pixel bounding box of the UV triangle.
        let min_u = uvs.iter().map(|u| u[0]).fold(f32::MAX, f32::min);
        let max_u = uvs.iter().map(|u| u[0]).fold(f32::MIN, f32::max);
        let min_v = uvs.iter().map(|u| u[1]).fold(f32::MAX, f32::min);
        let max_v = uvs.iter().map(|u| u[1]).fold(f32::MIN, f32::max);
        let x0 = ((min_u * w as f32).floor() as i32).clamp(0, w as i32 - 1);
        let x1 = ((max_u * w as f32).ceil() as i32).clamp(0, w as i32 - 1);
        let y0 = ((min_v * h as f32).floor() as i32).clamp(0, h as i32 - 1);
        let y1 = ((max_v * h as f32).ceil() as i32).clamp(0, h as i32 - 1);
        let eps = if conservative { -0.01 } else { 0.0 };
        for y in y0..=y1 {
            for x in x0..=x1 {
                let uv = [(x as f32 + 0.5) / w as f32,
                          (y as f32 + 0.5) / h as f32];
                let Some(bary) = barycentric_uv(&uvs, uv) else { continue };
                if bary.iter().any(|v| *v < eps) { continue; }
                let i = image.offset + y as usize * w + x as usize;
                pixels[i] = BakePixel {
                    primitive_id: prim_id as i32, object_id: 0,
                    seed: i as i32, uv: [bary[0], bary[1]],
                    du_dx, du_dy, dv_dx, dv_dy, is_margin: false,
                };
            }
        }
    }
    bake_pixels_add_denoise_margin(&mut pixels, targets, margin.min(4));
    pixels
}

/// Copy neighbouring island pixels outward (up to 4 px) flagged as
/// margin, so denoising sees plausible values at island borders.
pub fn bake_pixels_add_denoise_margin(pixels: &mut [BakePixel],
                                      targets: &BakeTargets, margin: i32) {
    for image in &targets.images {
        let (w, h) = (image.width.max(0) as usize, image.height.max(0) as usize);
        if w == 0 || h == 0 { continue; }
        let mut mask = vec![FILTER_MASK_NULL; w * h];
        bake_mask_fill(&pixels[image.offset..image.offset + w * h], &mut mask);
        for _ in 0..margin.max(0) {
            for y in 0..h {
                for x in 0..w {
                    let i = y * w + x;
                    if mask[i] != FILTER_MASK_NULL { continue; }
                    let copy = if y != 0 && mask[i - w] == FILTER_MASK_USED {
                        Some(i - w)
                    } else if y + 1 < h && mask[i + w] == FILTER_MASK_USED {
                        Some(i + w)
                    } else if x != 0 && mask[i - 1] == FILTER_MASK_USED {
                        Some(i - 1)
                    } else if x + 1 < w && mask[i + 1] == FILTER_MASK_USED {
                        Some(i + 1)
                    } else { None };
                    if let Some(src) = copy {
                        mask[i] = FILTER_MASK_MARGIN;
                        pixels[image.offset + i] = pixels[image.offset + src];
                        pixels[image.offset + i].seed = (image.offset + i) as i32;
                        pixels[image.offset + i].is_margin = true;
                    }
                }
            }
            for m in mask.iter_mut() {
                if *m == FILTER_MASK_MARGIN { *m = FILTER_MASK_USED; }
            }
        }
    }
}

// ---- high-poly ray casting ---------------------------------------------
#[derive(Clone, Copy, Debug)]
pub struct RayHit {
    pub primitive_id: i32,
    pub bary: [f32; 3],
    pub distance: f32,
    pub position: [f32; 3],
}

/// Möller–Trumbore against a triangle list (BVH stand-in).
pub fn cast_ray(tris: &[TriTessFace], origin: [f32; 3], dir: [f32; 3],
                max_distance: f32) -> Option<RayHit> {
    let mut best: Option<RayHit> = None;
    for (i, tri) in tris.iter().enumerate() {
        let e1 = sub(tri.positions[1], tri.positions[0]);
        let e2 = sub(tri.positions[2], tri.positions[0]);
        let p = cross(dir, e2);
        let det = dot(e1, p);
        if det.abs() < 1e-12 { continue; }
        let inv = 1.0 / det;
        let tvec = sub(origin, tri.positions[0]);
        let u = dot(tvec, p) * inv;
        if !(0.0..=1.0).contains(&u) { continue; }
        let q = cross(tvec, e1);
        let v = dot(dir, q) * inv;
        if v < 0.0 || u + v > 1.0 { continue; }
        let dist = dot(e2, q) * inv;
        if dist < 0.0 || (max_distance > 0.0 && dist > max_distance) { continue; }
        if best.map(|b| dist < b.distance).unwrap_or(true) {
            best = Some(RayHit { primitive_id: i as i32,
                bary: [1.0 - u - v, u, v], distance: dist,
                position: add(origin, scale(dir, dist)) });
        }
    }
    best
}

/// Origin/direction from cage: point on cage, direction toward the
/// corresponding low-poly point.
pub fn calc_point_from_barycentric_cage(low: &TriTessFace, cage: &TriTessFace,
                                        bary: [f32; 3],
                                        mat_low: &[[f32; 4]; 4],
                                        mat_cage: &[[f32; 4]; 4])
                                        -> ([f32; 3], [f32; 3]) {
    let co_low = mat4_mul_point(mat_low, low.interp_position(bary));
    let co_cage = mat4_mul_point(mat_cage, cage.interp_position(bary));
    (co_cage, normalize(sub(co_low, co_cage)))
}
/// Origin/direction from extrusion along the interpolated normal.
pub fn calc_point_from_barycentric_extrusion(tri: &TriTessFace, bary: [f32; 3],
                                             cage_extrusion: f32,
                                             mat: &[[f32; 4]; 4])
                                             -> ([f32; 3], [f32; 3]) {
    let co = mat4_mul_point(mat, tri.interp_position(bary));
    let normal = normalize(mat3_mul(mat, tri.interp_normal(bary)));
    (add(co, scale(normal, cage_extrusion)), scale(normal, -1.0))
}

/// UV differentials derived from a hit position's barycentrics.
pub fn barycentric_differentials(tri: &TriTessFace, bary: [f32; 3])
                                 -> (f32, f32, f32, f32) {
    let _ = bary;
    bake_differentials(&tri.uvs)
}

#[derive(Clone, Debug)]
pub struct HighPolyObject {
    pub tris: Vec<TriTessFace>,
    pub obmat: [[f32; 4]; 4],
    pub imat: [[f32; 4]; 4],
    pub is_flip_object: bool,
}

/// For each low-poly bake pixel, cast into the high-poly objects and
/// produce the corresponding high-poly pixel (closest hit wins; a
/// flipped object reverses ray direction). Returns false when there is
/// nothing to cast against.
pub fn bake_pixels_populate_from_objects(
    low_tris: &[TriTessFace], pixels_from: &[BakePixel],
    highpoly: &[HighPolyObject], cage_tris: Option<&[TriTessFace]>,
    cage_extrusion: f32, max_ray_distance: f32,
    mat_low: &[[f32; 4]; 4], mat_cage: &[[f32; 4]; 4],
) -> Option<Vec<BakePixel>> {
    if highpoly.is_empty() || low_tris.is_empty() { return None; }
    let mut out = vec![BakePixel::default(); pixels_from.len()];
    for (i, px) in pixels_from.iter().enumerate() {
        if px.primitive_id < 0 { continue; }
        let Some(low) = low_tris.get(px.primitive_id as usize) else { continue };
        let bary = [px.uv[0], px.uv[1], 1.0 - px.uv[0] - px.uv[1]];
        let (origin, dir) = match cage_tris
            .and_then(|c| c.get(px.primitive_id as usize)) {
            Some(cage) => calc_point_from_barycentric_cage(
                low, cage, bary, mat_low, mat_cage),
            None => calc_point_from_barycentric_extrusion(
                low, bary, cage_extrusion, mat_low),
        };
        let mut best: Option<(usize, RayHit)> = None;
        for (obj_id, obj) in highpoly.iter().enumerate() {
            let ray_dir = if obj.is_flip_object { scale(dir, -1.0) } else { dir };
            // Transform ray into object space (affine stand-in: imat).
            let o_local = mat4_mul_point(&obj.imat, origin);
            let d_local = normalize(mat3_mul(&obj.imat, ray_dir));
            if let Some(hit) = cast_ray(&obj.tris, o_local, d_local,
                                        max_ray_distance) {
                if best.map(|(_, b)| hit.distance < b.distance).unwrap_or(true) {
                    best = Some((obj_id, hit));
                }
            }
        }
        if let Some((obj_id, hit)) = best {
            let tri = &highpoly[obj_id].tris[hit.primitive_id as usize];
            let (du_dx, du_dy, dv_dx, dv_dy) =
                barycentric_differentials(tri, hit.bary);
            out[i] = BakePixel {
                primitive_id: hit.primitive_id,
                object_id: obj_id as i32,
                seed: px.seed,
                uv: [hit.bary[0], hit.bary[1]],
                du_dx, du_dy, dv_dx, dv_dy,
                is_margin: px.is_margin,
            };
        }
    }
    Some(out)
}

// ---- normal conversion -------------------------------------------------
pub fn normal_compress(n: [f32; 3], swizzle: [BakeNormalSwizzle; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for i in 0..3 {
        let (idx, sign) = swizzle[i].index_sign();
        out[i] = sign * n[idx] / 2.0 + 0.5 + 1e-5;
    }
    out
}

fn write_normal(result: &mut [f32], offset: usize, depth: usize, rgb: [f32; 3]) {
    for i in 0..3.min(depth) {
        if let Some(v) = result.get_mut(offset + i) { *v = rgb[i]; }
    }
}

pub fn bake_normal_world_to_world(pixels: &[BakePixel], depth: usize,
                                  result: &mut [f32],
                                  swizzle: [BakeNormalSwizzle; 3]) {
    for (i, px) in pixels.iter().enumerate() {
        if px.primitive_id == -1 { continue; }
        let offset = i * depth;
        let nor = [result[offset], result[offset + 1], result[offset + 2]];
        write_normal(result, offset, depth, normal_compress(nor, swizzle));
    }
}

/// World -> object space via the inverse object matrix (rotation only).
pub fn bake_normal_world_to_object(pixels: &[BakePixel], depth: usize,
                                   result: &mut [f32],
                                   inverse_obmat: &[[f32; 4]; 4],
                                   swizzle: [BakeNormalSwizzle; 3]) {
    for (i, px) in pixels.iter().enumerate() {
        if px.primitive_id == -1 { continue; }
        let offset = i * depth;
        let nor = [result[offset], result[offset + 1], result[offset + 2]];
        let nor = normalize(mat3_mul(inverse_obmat, nor));
        write_normal(result, offset, depth, normal_compress(nor, swizzle));
    }
}

fn invert3(m: [[f32; 3]; 3]) -> Option<[[f32; 3]; 3]> {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if det.abs() < 1e-12 { return None; }
    let inv = 1.0 / det;
    Some([
        [(m[1][1] * m[2][2] - m[1][2] * m[2][1]) * inv,
         (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * inv,
         (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * inv],
        [(m[1][2] * m[2][0] - m[1][0] * m[2][2]) * inv,
         (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * inv,
         (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * inv],
        [(m[1][0] * m[2][1] - m[1][1] * m[2][0]) * inv,
         (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * inv,
         (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * inv],
    ])
}

/// World -> tangent space. Blank pixels get the flat normal colour.
pub fn bake_normal_world_to_tangent(pixels: &[BakePixel], depth: usize,
                                    result: &mut [f32], tris: &[TriTessFace],
                                    swizzle: [BakeNormalSwizzle; 3],
                                    mat: &[[f32; 4]; 4]) {
    for (i, px) in pixels.iter().enumerate() {
        let offset = i * depth;
        if px.primitive_id == -1 {
            write_normal(result, offset, depth, [0.5, 0.5, 1.0]);
            if depth == 4 {
                if let Some(a) = result.get_mut(offset + 3) { *a = 1.0; }
            }
            continue;
        }
        let Some(tri) = tris.get(px.primitive_id as usize) else { continue };
        let (u, v) = (px.uv[0], px.uv[1]);
        let w = 1.0 - u - v;
        let bary = [u, v, w];
        let normal = tri.interp_normal(bary);
        let tangents = [tri.tspace[0], tri.tspace[1], tri.tspace[2]];
        let tangent = normalize([
            tangents[0][0] * u + tangents[1][0] * v + tangents[2][0] * w,
            tangents[0][1] * u + tangents[1][1] * v + tangents[2][1] * w,
            tangents[0][2] * u + tangents[1][2] * v + tangents[2][2] * w,
        ]);
        let sign = if tangents[0][3] * u + tangents[1][3] * v
            + tangents[2][3] * w < 0.0 { -1.0 } else { 1.0 };
        let binormal = scale(cross(normal, tangent), sign);
        // Tangent-space matrix rows: T, B, N.
        let tsm = [tangent, binormal, normal];
        let Some(itsm) = invert3(tsm) else { continue };
        let nor = [result[offset], result[offset + 1], result[offset + 2]];
        let nor = mat3_transposed_mul(mat, nor);
        let nor = normalize([
            itsm[0][0] * nor[0] + itsm[0][1] * nor[1] + itsm[0][2] * nor[2],
            itsm[1][0] * nor[0] + itsm[1][1] * nor[1] + itsm[1][2] * nor[2],
            itsm[2][0] * nor[0] + itsm[2][1] * nor[1] + itsm[2][2] * nor[2],
        ]);
        write_normal(result, offset, depth, normal_compress(nor, swizzle));
    }
}

/// Clear a bake image to flat normal or black, alpha per image type.
pub fn bake_ibuf_clear(ibuf: &mut ImBufStandIn, is_tangent: bool) {
    let color = match (is_tangent, ibuf.can_contain_alpha) {
        (true, true) => [0.5, 0.5, 1.0, 0.0],
        (true, false) => [0.5, 0.5, 1.0, 1.0],
        (false, true) => [0.0, 0.0, 0.0, 0.0],
        (false, false) => [0.0, 0.0, 0.0, 1.0],
    };
    ibuf.rectfill(color);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScenePassType {
    Combined, Depth, Ao, Mist, Uv, Normal, Position, Vector, Shadow,
    Emit, Environment, IndexOb, IndexMa, DiffuseColor, GlossyColor,
}
/// Always 4 upstream (byte conversion assumes RGBA); intended depth in
/// `pass_depth_intended`.
pub fn pass_depth(_pass: ScenePassType) -> usize { 4 }
pub fn pass_depth_intended(pass: ScenePassType) -> usize {
    use ScenePassType::*;
    match pass {
        Depth | Ao | Mist => 1,
        Uv => 2,
        _ => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad_tris() -> Vec<TriTessFace> {
        vec![
            TriTessFace::flat([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
                              [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]]),
            TriTessFace::flat([[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
                              [[0.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
        ]
    }
    fn targets(w: i32, h: i32) -> BakeTargets {
        BakeTargets { images: vec![BakeImage { width: w, height: h,
            offset: 0, uv_offset: [0.0, 0.0] }],
            material_to_image: vec![Some(0)], is_noncolor: false }
    }
    #[test]
    fn populate_covers_uv_quad_and_margin() {
        let pixels = bake_pixels_populate(&quad_tris(), &targets(8, 8), 0, false);
        assert!(pixels.iter().all(|p| p.primitive_id >= 0));
        // Half-quad UV leaves the rest blank, margin fills neighbours.
        let half = vec![quad_tris()[0]];
        let pixels = bake_pixels_populate(&half, &targets(8, 8), 2, false);
        assert!(pixels.iter().any(|p| p.is_margin));
        assert!(pixels.iter().any(|p| p.primitive_id == -1));
    }
    #[test]
    fn ray_cast_and_highpoly_populate() {
        let low = quad_tris();
        let pixels = bake_pixels_populate(&low, &targets(4, 4), 0, false);
        let high = vec![HighPolyObject { tris: quad_tris(),
            obmat: IDENTITY4, imat: IDENTITY4, is_flip_object: false }];
        let out = bake_pixels_populate_from_objects(
            &low, &pixels, &high, None, 0.1, 0.0, &IDENTITY4, &IDENTITY4)
            .unwrap();
        assert!(out.iter().all(|p| p.primitive_id >= 0 && p.object_id == 0));
        let hit = cast_ray(&low, [0.25, 0.25, 1.0], [0.0, 0.0, -1.0], 0.0).unwrap();
        assert!((hit.distance - 1.0).abs() < 1e-6);
        assert!(cast_ray(&low, [2.0, 2.0, 1.0], [0.0, 0.0, -1.0], 0.0).is_none());
    }
    #[test]
    fn normal_conversions() {
        let swizzle = [BakeNormalSwizzle::PosX, BakeNormalSwizzle::PosY,
                       BakeNormalSwizzle::PosZ];
        let px = [BakePixel { primitive_id: 0, uv: [0.25, 0.25],
                              ..Default::default() },
                  BakePixel::default()];
        let mut result = vec![0.0, 0.0, 1.0, 1.0, 9.0, 9.0, 9.0, 9.0];
        bake_normal_world_to_tangent(&px, 4, &mut result, &quad_tris(),
                                     swizzle, &IDENTITY4);
        // Flat quad, normal +Z => flat tangent colour.
        assert!((result[0] - 0.50001).abs() < 1e-4);
        assert!((result[2] - 1.00001).abs() < 1e-4);
        // Blank pixel also flat, alpha forced.
        assert_eq!(result[4..8], [0.5, 0.5, 1.0, 1.0]);
        let mut result = vec![1.0, 0.0, 0.0, 1.0];
        bake_normal_world_to_world(&px[..1], 4, &mut result, swizzle);
        assert!((result[0] - 1.00001).abs() < 1e-4);
        let mut ibuf = ImBufStandIn::new(2, 2, 4);
        bake_ibuf_clear(&mut ibuf, true);
        assert_eq!(ibuf.float_data[..4], [0.5, 0.5, 1.0, 0.0]);
        assert_eq!(pass_depth(ScenePassType::Depth), 4);
        assert_eq!(pass_depth_intended(ScenePassType::Depth), 1);
    }
    #[test]
    fn margin_extend_and_alpha() {
        let mut ibuf = ImBufStandIn::new(4, 4, 4);
        ibuf.can_contain_alpha = false;
        ibuf.float_data[0..4].copy_from_slice(&[1.0, 0.0, 0.0, 0.5]);
        let mut mask = vec![0u8; 16];
        mask[0] = FILTER_MASK_USED;
        bake_margin(&mut ibuf, &mut mask, 1, BakeMarginType::Extend,
                    |_, _, _| panic!("adjacent not called"));
        assert_eq!(ibuf.float_data[4..7], [1.0, 0.0, 0.0]);
        assert!(ibuf.float_data.chunks(4).all(|p| p[3] == 1.0));
    }
}
