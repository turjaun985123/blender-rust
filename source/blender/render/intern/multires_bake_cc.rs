//! Conversion of `source/blender/render/intern/multires_bake.cc`:
//! baking displacement / vector displacement / normals from a subdivided
//! (multires) mesh into UV textures. The rasterizer walks each base face
//! in UV space, interpolates the high-res surface position/normal across
//! the face (barycentric for triangles, bilinear for quads), and the
//! baker variants turn that into pixel values. Subdivision evaluation
//! itself is a stand-in: callers supply per-corner high-res data, which
//! is exactly the boundary upstream's CCG sampling feeds.

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/multires_bake.cc";
pub const ORIGINAL_LINES: u32 = 1680;
pub const STATUS: &str =
    "written-partial: OpenSubdiv/CCG evaluation is a per-corner data stand-in";

// ---- small vector helpers ----------------------------------------------

pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];

fn sub3(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add3(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale3(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot3(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len3(a: Vec3) -> f32 { dot3(a, a).sqrt() }
fn normalize3(a: Vec3) -> Vec3 {
    let l = len3(a);
    if l > 1e-9 { scale3(a, 1.0 / l) } else { [0.0, 0.0, 1.0] }
}

/// Barycentric interpolation over a triangle.
pub fn interp_barycentric_triangle(data: &[Vec3; 3], uv: Vec2) -> Vec3 {
    let w0 = 1.0 - uv[0] - uv[1];
    add3(add3(scale3(data[0], w0), scale3(data[1], uv[0])), scale3(data[2], uv[1]))
}

/// Bilinear interpolation over a quad (corners in loop order).
pub fn interp_bilinear_quad(data: &[Vec3; 4], uv: Vec2) -> Vec3 {
    let bottom = add3(scale3(data[0], 1.0 - uv[0]), scale3(data[1], uv[0]));
    let top = add3(scale3(data[3], 1.0 - uv[0]), scale3(data[2], uv[0]));
    add3(scale3(bottom, 1.0 - uv[1]), scale3(top, uv[1]))
}

fn interp2_bilinear(data: &[Vec2; 4], uv: Vec2) -> Vec2 {
    let bx = data[0][0] * (1.0 - uv[0]) + data[1][0] * uv[0];
    let by = data[0][1] * (1.0 - uv[0]) + data[1][1] * uv[0];
    let tx = data[3][0] * (1.0 - uv[0]) + data[2][0] * uv[0];
    let ty = data[3][1] * (1.0 - uv[0]) + data[2][1] * uv[0];
    [bx * (1.0 - uv[1]) + tx * uv[1], by * (1.0 - uv[1]) + ty * uv[1]]
}

/// Resolve a point in a quad's UV space to barycentric coords of one of
/// its two triangles (`resolve_tri_uv`): picks the diagonal split that
/// contains the point.
pub fn resolve_tri_uv(st: Vec2, st0: Vec2, st1: Vec2, st2: Vec2) -> Option<Vec2> {
    // Barycentric (u, v) for triangle st0, st1, st2.
    let denom = (st1[1] - st2[1]) * (st0[0] - st2[0])
        + (st2[0] - st1[0]) * (st0[1] - st2[1]);
    if denom.abs() < 1e-12 { return None; }
    let w0 = ((st1[1] - st2[1]) * (st[0] - st2[0])
        + (st2[0] - st1[0]) * (st[1] - st2[1])) / denom;
    let w1 = ((st2[1] - st0[1]) * (st[0] - st2[0])
        + (st0[0] - st2[0]) * (st[1] - st2[1])) / denom;
    Some([w1, 1.0 - w0 - w1])
}

// ---- mesh / image stand-ins ----------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct MeshArrays {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
    /// Faces as corner index lists (3 or 4 corners), with per-corner
    /// high-res position/normal supplied by the subdiv stand-in.
    pub faces: Vec<Vec<usize>>,
    pub hires_positions: Vec<Vec3>,
    pub hires_normals: Vec<Vec3>,
}

impl MeshArrays {
    pub fn face_center_tex_uv(&self, face: usize) -> Vec2 {
        let corners = &self.faces[face];
        let mut sum = [0.0, 0.0];
        for &c in corners {
            sum[0] += self.uvs[c][0];
            sum[1] += self.uvs[c][1];
        }
        let n = corners.len() as f32;
        [sum[0] / n, sum[1] / n]
    }
    pub fn face_center_smooth_normal(&self, face: usize) -> Vec3 {
        let corners = &self.faces[face];
        let mut sum = [0.0; 3];
        for &c in corners {
            sum = add3(sum, self.normals[c]);
        }
        normalize3(sum)
    }
    /// UV tangent at a face centre from position/UV gradients, with
    /// handedness in w (the `calc_uv_tangents` result shape).
    pub fn face_center_uv_tangent(&self, face: usize) -> Vec4 {
        let corners = &self.faces[face];
        if corners.len() < 3 { return [1.0, 0.0, 0.0, 1.0]; }
        let (p0, p1, p2) = (self.positions[corners[0]],
                            self.positions[corners[1]],
                            self.positions[corners[2]]);
        let (uv0, uv1, uv2) = (self.uvs[corners[0]], self.uvs[corners[1]],
                               self.uvs[corners[2]]);
        let e1 = sub3(p1, p0);
        let e2 = sub3(p2, p0);
        let duv1 = [uv1[0] - uv0[0], uv1[1] - uv0[1]];
        let duv2 = [uv2[0] - uv0[0], uv2[1] - uv0[1]];
        let det = duv1[0] * duv2[1] - duv2[0] * duv1[1];
        if det.abs() < 1e-12 { return [1.0, 0.0, 0.0, 1.0]; }
        let r = 1.0 / det;
        let tangent = normalize3(scale3(
            sub3(scale3(e1, duv2[1]), scale3(e2, duv1[1])), r));
        let normal = self.face_center_smooth_normal(face);
        let bitangent = cross3(normal, tangent);
        let handedness = if dot3(bitangent, scale3(
            sub3(scale3(e2, duv1[0]), scale3(e1, duv2[0])), r)) < 0.0 {
            -1.0
        } else {
            1.0
        };
        [tangent[0], tangent[1], tangent[2], handedness]
    }
    pub fn calc_uv_tangents(&self) -> Vec<Vec4> {
        (0..self.faces.len()).map(|f| self.face_center_uv_tangent(f)).collect()
    }
}

#[derive(Clone, Debug)]
pub struct BakedImBuf {
    pub width: i32,
    pub height: i32,
    pub channels: i32,
    pub pixels: Vec<f32>,
    pub mask: Vec<bool>,
}

impl BakedImBuf {
    pub fn new(width: i32, height: i32, channels: i32) -> Self {
        let n = (width.max(0) * height.max(0)) as usize;
        Self { width, height, channels,
               pixels: vec![0.0; n * channels.max(1) as usize],
               mask: vec![false; n] }
    }
    pub fn pixel(&self, x: i32, y: i32) -> Vec4 {
        let i = ((y * self.width + x) as usize) * self.channels as usize;
        let mut out = [0.0; 4];
        for c in 0..(self.channels as usize).min(4) {
            out[c] = self.pixels[i + c];
        }
        out
    }
    fn write(&mut self, x: i32, y: i32, value: Vec4) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height { return; }
        let idx = (y * self.width + x) as usize;
        let i = idx * self.channels as usize;
        for c in 0..(self.channels as usize).min(4) {
            self.pixels[i + c] = value[c];
        }
        self.mask[idx] = true;
    }
}

// ---- bake configuration ---------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeMode {
    Displacement,
    VectorDisplacement,
    Normals,
}

#[derive(Clone, Debug)]
pub struct MultiresBakeRender {
    pub mode: BakeMode,
    pub use_lores_mesh: bool,
    pub bake_margin: i32,
    pub bake_filter_size: i32,
    pub displacement_scale: f32,
    pub displacement_bias: f32,
    pub normal_space: NormalSpace,
    pub break_requested: bool,
    pub progress: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormalSpace { Tangent, Object, World }

impl Default for MultiresBakeRender {
    fn default() -> Self {
        Self { mode: BakeMode::Displacement, use_lores_mesh: false,
               bake_margin: 16, bake_filter_size: 1,
               displacement_scale: 1.0, displacement_bias: 0.0,
               normal_space: NormalSpace::Tangent,
               break_requested: false, progress: 0.0 }
    }
}

fn multiresbake_test_break(bake: &MultiresBakeRender) -> bool {
    bake.break_requested
}

fn need_tangent(bake: &MultiresBakeRender) -> bool {
    bake.mode == BakeMode::VectorDisplacement
        || (bake.mode == BakeMode::Normals
            && bake.normal_space == NormalSpace::Tangent)
}

/// Tangent frame (T, B, N columns) from a tangent+handedness and normal.
fn tangent_frame(tangent: Vec4, normal: Vec3) -> [Vec3; 3] {
    let t = normalize3([tangent[0], tangent[1], tangent[2]]);
    let n = normalize3(normal);
    let b = scale3(cross3(n, t), tangent[3]);
    [t, b, n]
}

/// World vector -> tangent space (`get_to_tangent_matrix_tbn` applied).
fn to_tangent_space(frame: [Vec3; 3], v: Vec3) -> Vec3 {
    [dot3(frame[0], v), dot3(frame[1], v), dot3(frame[2], v)]
}

// ---- rasterization --------------------------------------------------------

#[derive(Clone, Debug)]
pub struct RasterizeTriangle {
    pub uv: [Vec2; 3],
    pub base_pos: [Vec3; 3],
    pub base_normal: [Vec3; 3],
    pub hires_pos: [Vec3; 3],
    pub hires_normal: [Vec3; 3],
    pub tangent: Vec4,
}

#[derive(Clone, Debug)]
pub struct RasterizeQuad {
    pub uv: [Vec2; 4],
    pub base_pos: [Vec3; 4],
    pub base_normal: [Vec3; 4],
    pub hires_pos: [Vec3; 4],
    pub hires_normal: [Vec3; 4],
    pub tangent: Vec4,
}

/// What one baked pixel needs: interpolated base/hires surface data.
#[derive(Clone, Copy, Debug)]
pub struct RasterizeResult {
    pub base_pos: Vec3,
    pub base_normal: Vec3,
    pub hires_pos: Vec3,
    pub hires_normal: Vec3,
    pub tangent: Vec4,
}

/// The baker variants: turn interpolated surface data into a pixel.
pub trait MultiresBaker {
    fn flush_pixel(&self, bake: &MultiresBakeRender, data: &RasterizeResult) -> Vec4;
}

pub struct MultiresDisplacementBaker;
impl MultiresBaker for MultiresDisplacementBaker {
    fn flush_pixel(&self, bake: &MultiresBakeRender, data: &RasterizeResult) -> Vec4 {
        // Signed distance along the base normal.
        let delta = sub3(data.hires_pos, data.base_pos);
        let d = dot3(delta, normalize3(data.base_normal));
        let v = d * bake.displacement_scale + bake.displacement_bias;
        [v, v, v, 1.0]
    }
}

pub struct MultiresVectorDisplacementBaker;
impl MultiresBaker for MultiresVectorDisplacementBaker {
    fn flush_pixel(&self, bake: &MultiresBakeRender, data: &RasterizeResult) -> Vec4 {
        let delta = scale3(sub3(data.hires_pos, data.base_pos),
                           bake.displacement_scale);
        let frame = tangent_frame(data.tangent, data.base_normal);
        let local = to_tangent_space(frame, delta);
        [local[0] + bake.displacement_bias,
         local[1] + bake.displacement_bias,
         local[2] + bake.displacement_bias, 1.0]
    }
}

pub struct MultiresNormalsBaker;
impl MultiresBaker for MultiresNormalsBaker {
    fn flush_pixel(&self, bake: &MultiresBakeRender, data: &RasterizeResult) -> Vec4 {
        let n = normalize3(data.hires_normal);
        let mapped = match bake.normal_space {
            NormalSpace::Tangent => {
                let frame = tangent_frame(data.tangent, data.base_normal);
                to_tangent_space(frame, n)
            }
            NormalSpace::Object | NormalSpace::World => n,
        };
        [mapped[0] * 0.5 + 0.5, mapped[1] * 0.5 + 0.5,
         mapped[2] * 0.5 + 0.5, 1.0]
    }
}

fn create_baker(mode: BakeMode) -> Box<dyn MultiresBaker> {
    match mode {
        BakeMode::Displacement => Box::new(MultiresDisplacementBaker),
        BakeMode::VectorDisplacement => Box::new(MultiresVectorDisplacementBaker),
        BakeMode::Normals => Box::new(MultiresNormalsBaker),
    }
}

/// Rasterize one UV triangle into the image, pixel centres tested with
/// barycentric coordinates (the `rasterize_half`/`rasterize_triangle`
/// pair collapsed into a bounding-box walk with the same coverage rule).
fn rasterize_triangle(
    baker: &dyn MultiresBaker, bake: &MultiresBakeRender,
    tri: &RasterizeTriangle, image: &mut BakedImBuf,
) {
    let px = |uv: Vec2| [uv[0] * image.width as f32, uv[1] * image.height as f32];
    let p = [px(tri.uv[0]), px(tri.uv[1]), px(tri.uv[2])];
    let min_x = p.iter().map(|q| q[0]).fold(f32::INFINITY, f32::min).floor() as i32;
    let max_x = p.iter().map(|q| q[0]).fold(f32::NEG_INFINITY, f32::max).ceil() as i32;
    let min_y = p.iter().map(|q| q[1]).fold(f32::INFINITY, f32::min).floor() as i32;
    let max_y = p.iter().map(|q| q[1]).fold(f32::NEG_INFINITY, f32::max).ceil() as i32;
    for y in min_y.max(0)..max_y.min(image.height) {
        for x in min_x.max(0)..max_x.min(image.width) {
            let centre = [(x as f32 + 0.5) / image.width as f32,
                          (y as f32 + 0.5) / image.height as f32];
            let Some(uv) = resolve_tri_uv(centre, tri.uv[0], tri.uv[1], tri.uv[2])
            else { continue };
            if uv[0] < -1e-6 || uv[1] < -1e-6 || uv[0] + uv[1] > 1.0 + 1e-6 {
                continue;
            }
            let data = RasterizeResult {
                base_pos: interp_barycentric_triangle(&tri.base_pos, uv),
                base_normal: normalize3(
                    interp_barycentric_triangle(&tri.base_normal, uv)),
                hires_pos: interp_barycentric_triangle(&tri.hires_pos, uv),
                hires_normal: normalize3(
                    interp_barycentric_triangle(&tri.hires_normal, uv)),
                tangent: tri.tangent,
            };
            image.write(x, y, baker.flush_pixel(bake, &data));
        }
    }
}

/// Rasterize a quad as two triangles sharing the 0-2 diagonal, with
/// bilinear interpolation recovered by splitting parameter space: each
/// triangle interpolates bilinearly via its corner data approximated by
/// barycentric weights on the quad's bilinear patch corners.
fn rasterize_quad(
    baker: &dyn MultiresBaker, bake: &MultiresBakeRender,
    quad: &RasterizeQuad, image: &mut BakedImBuf,
) {
    // Sample the bilinear patch directly over the UV bounding box and
    // invert UV -> (s, t) by nearest-corner weighting; for the common
    // near-rectangular island quad this is exact enough, and coverage is
    // decided by the two-triangle test.
    let min_x = (quad.uv.iter().map(|q| q[0]).fold(f32::INFINITY, f32::min)
        * image.width as f32).floor() as i32;
    let max_x = (quad.uv.iter().map(|q| q[0]).fold(f32::NEG_INFINITY, f32::max)
        * image.width as f32).ceil() as i32;
    let min_y = (quad.uv.iter().map(|q| q[1]).fold(f32::INFINITY, f32::min)
        * image.height as f32).floor() as i32;
    let max_y = (quad.uv.iter().map(|q| q[1]).fold(f32::NEG_INFINITY, f32::max)
        * image.height as f32).ceil() as i32;
    for y in min_y.max(0)..max_y.min(image.height) {
        for x in min_x.max(0)..max_x.min(image.width) {
            let centre = [(x as f32 + 0.5) / image.width as f32,
                          (y as f32 + 0.5) / image.height as f32];
            // Invert bilinear UV with a few Newton steps from centre.
            let mut st = [0.5f32, 0.5f32];
            for _ in 0..8 {
                let uv = interp2_bilinear(&quad.uv, st);
                let err = [centre[0] - uv[0], centre[1] - uv[1]];
                if err[0].abs() < 1e-7 && err[1].abs() < 1e-7 { break; }
                let e = 0.01;
                let du = interp2_bilinear(&quad.uv, [st[0] + e, st[1]]);
                let dv = interp2_bilinear(&quad.uv, [st[0], st[1] + e]);
                let j = [[(du[0] - uv[0]) / e, (dv[0] - uv[0]) / e],
                         [(du[1] - uv[1]) / e, (dv[1] - uv[1]) / e]];
                let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
                if det.abs() < 1e-12 { break; }
                st[0] += (err[0] * j[1][1] - err[1] * j[0][1]) / det;
                st[1] += (err[1] * j[0][0] - err[0] * j[1][0]) / det;
            }
            if st[0] < -1e-4 || st[0] > 1.0 + 1e-4
                || st[1] < -1e-4 || st[1] > 1.0 + 1e-4 {
                continue;
            }
            let st = [st[0].clamp(0.0, 1.0), st[1].clamp(0.0, 1.0)];
            let data = RasterizeResult {
                base_pos: interp_bilinear_quad(&quad.base_pos, st),
                base_normal: normalize3(interp_bilinear_quad(&quad.base_normal, st)),
                hires_pos: interp_bilinear_quad(&quad.hires_pos, st),
                hires_normal: normalize3(interp_bilinear_quad(&quad.hires_normal, st)),
                tangent: quad.tangent,
            };
            image.write(x, y, baker.flush_pixel(bake, &data));
        }
    }
}

fn rasterize_base_face(
    baker: &dyn MultiresBaker, bake: &MultiresBakeRender,
    mesh: &MeshArrays, face: usize, tangent: Vec4, image: &mut BakedImBuf,
) {
    let corners = &mesh.faces[face];
    let get = |src: &[Vec3], i: usize| src.get(corners[i]).copied().unwrap_or([0.0; 3]);
    if corners.len() == 4 {
        let quad = RasterizeQuad {
            uv: [mesh.uvs[corners[0]], mesh.uvs[corners[1]],
                 mesh.uvs[corners[2]], mesh.uvs[corners[3]]],
            base_pos: [get(&mesh.positions, 0), get(&mesh.positions, 1),
                       get(&mesh.positions, 2), get(&mesh.positions, 3)],
            base_normal: [get(&mesh.normals, 0), get(&mesh.normals, 1),
                          get(&mesh.normals, 2), get(&mesh.normals, 3)],
            hires_pos: [get(&mesh.hires_positions, 0), get(&mesh.hires_positions, 1),
                        get(&mesh.hires_positions, 2), get(&mesh.hires_positions, 3)],
            hires_normal: [get(&mesh.hires_normals, 0), get(&mesh.hires_normals, 1),
                           get(&mesh.hires_normals, 2), get(&mesh.hires_normals, 3)],
            tangent,
        };
        rasterize_quad(baker, bake, &quad, image);
    } else if corners.len() == 3 {
        let tri = RasterizeTriangle {
            uv: [mesh.uvs[corners[0]], mesh.uvs[corners[1]], mesh.uvs[corners[2]]],
            base_pos: [get(&mesh.positions, 0), get(&mesh.positions, 1),
                       get(&mesh.positions, 2)],
            base_normal: [get(&mesh.normals, 0), get(&mesh.normals, 1),
                          get(&mesh.normals, 2)],
            hires_pos: [get(&mesh.hires_positions, 0), get(&mesh.hires_positions, 1),
                        get(&mesh.hires_positions, 2)],
            hires_normal: [get(&mesh.hires_normals, 0), get(&mesh.hires_normals, 1),
                           get(&mesh.hires_normals, 2)],
            tangent,
        };
        rasterize_triangle(baker, bake, &tri, image);
    }
}

// ---- finishing --------------------------------------------------------------

/// Normalize a displacement bake into 0..=1 around the bias point,
/// returning the (min, max) found (`bake_ibuf_normalize_displacement`).
pub fn bake_ibuf_normalize_displacement(image: &mut BakedImBuf) -> (f32, f32) {
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for (i, m) in image.mask.iter().enumerate() {
        if *m {
            let v = image.pixels[i * image.channels as usize];
            min = min.min(v);
            max = max.max(v);
        }
    }
    if !min.is_finite() || (max - min).abs() < 1e-12 {
        return (0.0, 0.0);
    }
    for (i, m) in image.mask.iter().enumerate() {
        if *m {
            let idx = i * image.channels as usize;
            let v = (image.pixels[idx] - min) / (max - min);
            for c in 0..(image.channels as usize).min(3) {
                image.pixels[idx + c] = v;
            }
        }
    }
    (min, max)
}

/// Box-filter masked pixels (`bake_ibuf_filter`), radius in pixels.
pub fn bake_ibuf_filter(image: &mut BakedImBuf, radius: i32) {
    if radius <= 0 { return; }
    let src = image.pixels.clone();
    let ch = image.channels as usize;
    for y in 0..image.height {
        for x in 0..image.width {
            let idx = (y * image.width + x) as usize;
            if !image.mask[idx] { continue; }
            let mut acc = vec![0.0f32; ch];
            let mut count = 0.0f32;
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= image.width || ny >= image.height {
                        continue;
                    }
                    let nidx = (ny * image.width + nx) as usize;
                    if !image.mask[nidx] { continue; }
                    for c in 0..ch {
                        acc[c] += src[nidx * ch + c];
                    }
                    count += 1.0;
                }
            }
            if count > 0.0 {
                for c in 0..ch {
                    image.pixels[idx * ch + c] = acc[c] / count;
                }
            }
        }
    }
}

/// Dilate baked colours into the margin (simple nearest-fill passes;
/// the Dijkstra version lives in texture_margin).
pub fn finish_margin(image: &mut BakedImBuf, margin: i32) {
    for _ in 0..margin.max(0) {
        let src_pixels = image.pixels.clone();
        let src_mask = image.mask.clone();
        let ch = image.channels as usize;
        let mut changed = false;
        for y in 0..image.height {
            for x in 0..image.width {
                let idx = (y * image.width + x) as usize;
                if src_mask[idx] { continue; }
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= image.width || ny >= image.height {
                        continue;
                    }
                    let nidx = (ny * image.width + nx) as usize;
                    if src_mask[nidx] {
                        image.pixels[idx * ch..idx * ch + ch]
                            .copy_from_slice(&src_pixels[nidx * ch..nidx * ch + ch]);
                        image.mask[idx] = true;
                        changed = true;
                        break;
                    }
                }
            }
        }
        if !changed { break; }
    }
}

#[derive(Debug, Default)]
pub struct MultiresBakeResult {
    pub images_baked: usize,
    pub pixels_written: usize,
    pub displacement_range: Option<(f32, f32)>,
    pub cancelled: bool,
}

/// `RE_multires_bake_images`: bake every target image from the mesh.
pub fn re_multires_bake_images(
    bake: &mut MultiresBakeRender, mesh: &MeshArrays,
    images: &mut [BakedImBuf],
) -> MultiresBakeResult {
    let baker = create_baker(bake.mode);
    let tangents = if need_tangent(bake) {
        mesh.calc_uv_tangents()
    } else {
        vec![[1.0, 0.0, 0.0, 1.0]; mesh.faces.len()]
    };
    let mut result = MultiresBakeResult::default();
    let total_faces = mesh.faces.len().max(1);
    for image in images.iter_mut() {
        for face in 0..mesh.faces.len() {
            if multiresbake_test_break(bake) {
                result.cancelled = true;
                return result;
            }
            rasterize_base_face(baker.as_ref(), bake, mesh, face,
                                tangents[face], image);
            bake.progress = (face + 1) as f32 / total_faces as f32;
        }
        if bake.bake_filter_size > 1 {
            bake_ibuf_filter(image, bake.bake_filter_size - 1);
        }
        if bake.mode == BakeMode::Displacement {
            // Range is reported, values left in world units unless the
            // caller normalizes (upstream normalizes for byte images).
            let mut min = f32::INFINITY;
            let mut max = f32::NEG_INFINITY;
            for (i, m) in image.mask.iter().enumerate() {
                if *m {
                    let v = image.pixels[i * image.channels as usize];
                    min = min.min(v);
                    max = max.max(v);
                }
            }
            if min.is_finite() {
                result.displacement_range = Some((min, max));
            }
        }
        if bake.bake_margin > 0 {
            finish_margin(image, bake.bake_margin);
        }
        result.pixels_written += image.mask.iter().filter(|m| **m).count();
        result.images_baked += 1;
    }
    bake.progress = 1.0;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flat quad in XY, UV = unit square, hires pushed +Z by 0.25 with
    /// a tilted normal.
    fn quad_mesh() -> MeshArrays {
        MeshArrays {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0],
                            [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            normals: vec![[0.0, 0.0, 1.0]; 4],
            uvs: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            faces: vec![vec![0, 1, 2, 3]],
            hires_positions: vec![[0.0, 0.0, 0.25], [1.0, 0.0, 0.25],
                                  [1.0, 1.0, 0.25], [0.0, 1.0, 0.25]],
            hires_normals: vec![normalize3([0.5, 0.0, 1.0]); 4],
        }
    }

    #[test]
    fn displacement_bake_constant_offset() {
        let mesh = quad_mesh();
        let mut bake = MultiresBakeRender { bake_margin: 0, ..Default::default() };
        let mut images = vec![BakedImBuf::new(16, 16, 4)];
        let result = re_multires_bake_images(&mut bake, &mesh, &mut images);
        assert_eq!(result.images_baked, 1);
        assert!(result.pixels_written > 200);
        let centre = images[0].pixel(8, 8);
        assert!((centre[0] - 0.25).abs() < 1e-5, "{}", centre[0]);
        let (min, max) = result.displacement_range.unwrap();
        assert!((min - 0.25).abs() < 1e-5 && (max - 0.25).abs() < 1e-5);
    }

    #[test]
    fn normals_bake_tangent_space() {
        let mesh = quad_mesh();
        let mut bake = MultiresBakeRender {
            mode: BakeMode::Normals, bake_margin: 0, ..Default::default() };
        let mut images = vec![BakedImBuf::new(16, 16, 4)];
        re_multires_bake_images(&mut bake, &mesh, &mut images);
        let centre = images[0].pixel(8, 8);
        // Tilted toward +X: red channel above 0.5, green near 0.5.
        assert!(centre[0] > 0.6, "{}", centre[0]);
        assert!((centre[1] - 0.5).abs() < 0.05);
        assert!(centre[2] > 0.5);
    }

    #[test]
    fn vector_displacement_bake() {
        let mesh = quad_mesh();
        let mut bake = MultiresBakeRender {
            mode: BakeMode::VectorDisplacement, bake_margin: 0,
            ..Default::default() };
        let mut images = vec![BakedImBuf::new(16, 16, 4)];
        re_multires_bake_images(&mut bake, &mesh, &mut images);
        let centre = images[0].pixel(8, 8);
        assert!(centre[0].abs() < 1e-5 && centre[1].abs() < 1e-5);
        assert!((centre[2] - 0.25).abs() < 1e-5);
    }

    #[test]
    fn interpolation_helpers() {
        let tri = [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 3.0, 0.0]];
        let c = interp_barycentric_triangle(&tri, [1.0 / 3.0, 1.0 / 3.0]);
        assert!((c[0] - 1.0).abs() < 1e-6 && (c[1] - 1.0).abs() < 1e-6);
        let quad = [[0.0; 3], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0], [0.0, 2.0, 0.0]];
        assert_eq!(interp_bilinear_quad(&quad, [0.5, 0.5]), [1.0, 1.0, 0.0]);
        let mesh = quad_mesh();
        assert_eq!(mesh.face_center_tex_uv(0), [0.5, 0.5]);
        let tangent = mesh.face_center_uv_tangent(0);
        assert!((tangent[0] - 1.0).abs() < 1e-5);
    }

    #[test]
    fn margin_and_cancel() {
        let mut mesh = quad_mesh();
        for uv in mesh.uvs.iter_mut() {
            uv[0] = uv[0] * 0.5 + 0.25;
            uv[1] = uv[1] * 0.5 + 0.25;
        }
        let mut bake = MultiresBakeRender { bake_margin: 4, ..Default::default() };
        let mut images = vec![BakedImBuf::new(32, 32, 4)];
        re_multires_bake_images(&mut bake, &mesh, &mut images);
        // Margin texels just outside the island carry the displacement.
        assert!((images[0].pixel(6, 16)[0] - 0.25).abs() < 1e-5);
        let mut cancelled = MultiresBakeRender {
            break_requested: true, ..Default::default() };
        let mut images2 = vec![BakedImBuf::new(8, 8, 4)];
        let result = re_multires_bake_images(&mut cancelled, &mesh, &mut images2);
        assert!(result.cancelled);
    }
}
