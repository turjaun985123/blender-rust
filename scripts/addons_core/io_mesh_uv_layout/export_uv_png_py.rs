//! Export UV layout as PNG, software-rasterized.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::path::Path;
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_mesh_uv_layout/export_uv_png.py";
pub const ORIGINAL_LINES: u32 = 127;
pub const STATUS: &str = "written-partial: bpy/gpu offscreen rendering and OpenImageIO/bpy image saving replaced by a software rasterizer and PNG encoder; mathutils tessellate_polygon replaced by ear clipping";
pub type Uv = (f64, f64);
pub type Color = (f64, f64, f64);
pub type FaceData = Vec<(Vec<Uv>, Color)>;

/// Row-major 4x4 matrix mapping UV [0,1] to NDC [-1,1] for `tile`.
/// `oiio` flips Y because OIIO writes from the top-left corner.
pub fn get_normalize_uvs_matrix(tile: (i32, i32), oiio: bool) -> [[f64; 4]; 4] {
    let mut m = [[0.0; 4]; 4];
    m[0][0] = 2.0;
    m[1][1] = 2.0;
    m[2][2] = 1.0;
    m[3][3] = 1.0;
    m[0][3] = -1.0 - tile.0 as f64 * 2.0;
    m[1][3] = -1.0 - tile.1 as f64 * 2.0;
    if oiio {
        m[1][3] *= -1.0;
        m[1][1] *= -1.0;
    }
    m
}

fn signed_area(uvs: &[Uv]) -> f64 {
    let mut a = 0.0;
    for i in 0..uvs.len() {
        let (x1, y1) = uvs[i];
        let (x2, y2) = uvs[(i + 1) % uvs.len()];
        a += x1 * y2 - x2 * y1;
    }
    a * 0.5
}
fn cross(a: Uv, b: Uv, c: Uv) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}
fn in_triangle(p: Uv, a: Uv, b: Uv, c: Uv) -> bool {
    let (d1, d2, d3) = (cross(a, b, p), cross(b, c, p), cross(c, a, p));
    !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
}

/// Ear-clipping triangulation; returns index triples into `uvs`.
pub fn tessellate_uvs(uvs: &[Uv]) -> Vec<[usize; 3]> {
    let n = uvs.len();
    if n < 3 {
        return Vec::new();
    }
    let mut idx: Vec<usize> = (0..n).collect();
    if signed_area(uvs) < 0.0 {
        idx.reverse();
    }
    let mut tris = Vec::new();
    let mut guard = 0;
    while idx.len() > 3 && guard < n * n * 4 {
        guard += 1;
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            let (a, b, c) = (uvs[ia], uvs[ib], uvs[ic]);
            if cross(a, b, c) <= 0.0 {
                continue;
            }
            if idx.iter().any(|&j| j != ia && j != ib && j != ic && in_triangle(uvs[j], a, b, c)) {
                continue;
            }
            tris.push([ia, ib, ic]);
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        tris.push([idx[0], idx[1], idx[2]]);
    } else if idx.len() > 3 {
        // Degenerate/self-intersecting fallback: fan.
        for i in 1..idx.len() - 1 {
            tris.push([idx[0], idx[i], idx[i + 1]]);
        }
    }
    tris
}

/// Flattened vertex coords + per-vertex RGBA + triangle indices (original
/// `draw_background_colors` batch construction).
pub fn background_batch(face_data: &FaceData, opacity: f64) -> (Vec<Uv>, Vec<[f64; 4]>, Vec<[usize; 3]>) {
    let mut coords = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    for (uvs, color) in face_data {
        let offset = coords.len();
        coords.extend(uvs.iter().copied());
        colors.extend(uvs.iter().map(|_| [color.0, color.1, color.2, opacity]));
        indices.extend(tessellate_uvs(uvs).iter().map(|t| [t[0] + offset, t[1] + offset, t[2] + offset]));
    }
    (coords, colors, indices)
}

/// Line segment endpoints (original `draw_lines` batch construction).
pub fn line_coords(face_data: &FaceData) -> Vec<Uv> {
    let mut coords = Vec::new();
    for (uvs, _) in face_data {
        for i in 0..uvs.len() {
            coords.push(uvs[i]);
            coords.push(uvs[(i + 1) % uvs.len()]);
        }
    }
    coords
}

/// Rasterize: alpha-blended filled faces, then opaque black 1px edges.
/// Row 0 is the top of the image (v = tile.1 + 1).
pub fn draw_image(tile: (i32, i32), face_data: &FaceData, opacity: f64, width: u32, height: u32) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let mut px = vec![0u8; w * h * 4];
    let to_px = |uv: Uv| ((uv.0 - tile.0 as f64) * width as f64,
                           (1.0 - (uv.1 - tile.1 as f64)) * height as f64);
    // Filled background colors.
    for (uvs, color) in face_data {
        for tri in tessellate_uvs(uvs) {
            let p: Vec<(f64, f64)> = tri.iter().map(|&i| to_px(uvs[i])).collect();
            let min_x = p.iter().map(|q| q.0).fold(f64::MAX, f64::min).floor().max(0.0) as i32;
            let max_x = p.iter().map(|q| q.0).fold(f64::MIN, f64::max).ceil().min(width as f64) as i32;
            let min_y = p.iter().map(|q| q.1).fold(f64::MAX, f64::min).floor().max(0.0) as i32;
            let max_y = p.iter().map(|q| q.1).fold(f64::MIN, f64::max).ceil().min(height as f64) as i32;
            let denom = cross(p[0], p[1], p[2]);
            if denom == 0.0 { continue; }
            for y in min_y..max_y {
                for x in min_x..max_x {
                    let c = (x as f64 + 0.5, y as f64 + 0.5);
                    let w0 = cross(c, p[1], p[2]) / denom;
                    let w1 = cross(p[0], c, p[2]) / denom;
                    let w2 = cross(p[0], p[1], c) / denom;
                    if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                        blend(&mut px, w, x as usize, y as usize,
                              [color.0, color.1, color.2, opacity]);
                    }
                }
            }
        }
    }
    // Black polyline edges.
    for seg in line_coords(face_data).chunks_exact(2) {
        let (mut x0, mut y0) = { let p = to_px(seg[0]); (p.0.round() as i32, p.1.round() as i32) };
        let (x1, y1) = { let p = to_px(seg[1]); (p.0.round() as i32, p.1.round() as i32) };
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
        let mut err = dx + dy;
        loop {
            if x0 >= 0 && y0 >= 0 && (x0 as usize) < w && (y0 as usize) < h {
                let i = (y0 as usize * w + x0 as usize) * 4;
                px[i..i + 4].copy_from_slice(&[0, 0, 0, 255]);
            }
            if x0 == x1 && y0 == y1 { break; }
            let e2 = 2 * err;
            if e2 >= dy { err += dy; x0 += sx; }
            if e2 <= dx { err += dx; y0 += sy; }
        }
    }
    px
}

fn blend(px: &mut [u8], w: usize, x: usize, y: usize, rgba: [f64; 4]) {
    let i = (y * w + x) * 4;
    let a = rgba[3].clamp(0.0, 1.0);
    for c in 0..3 {
        let dst = px[i + c] as f64 / 255.0;
        px[i + c] = ((rgba[c] * a + dst * (1.0 - a)) * 255.0).round() as u8;
    }
    let dst_a = px[i + 3] as f64 / 255.0;
    px[i + 3] = ((a + dst_a * (1.0 - a)) * 255.0).round() as u8;
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}
fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}
/// zlib stream of stored (uncompressed) DEFLATE blocks.
fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    for (i, chunk) in data.chunks(65535).enumerate() {
        let last = (i + 1) * 65535 >= data.len();
        out.push(if last { 1 } else { 0 });
        out.extend_from_slice(&(chunk.len() as u16).to_le_bytes());
        out.extend_from_slice(&(!(chunk.len() as u16)).to_le_bytes());
        out.extend_from_slice(chunk);
    }
    if data.is_empty() {
        out.extend_from_slice(&[1, 0, 0, 0xFF, 0xFF]);
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}
fn png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc_data = kind.to_vec();
    crc_data.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_data).to_be_bytes());
}

/// Encode RGBA8 pixels as PNG and write to `filepath`.
pub fn save_pixels(filepath: &Path, pixel_data: &[u8], width: u32, height: u32) -> std::io::Result<()> {
    let mut raw = Vec::with_capacity((width as usize * 4 + 1) * height as usize);
    for y in 0..height as usize {
        raw.push(0); // filter: none
        raw.extend_from_slice(&pixel_data[y * width as usize * 4..(y + 1) * width as usize * 4]);
    }
    let mut png = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA
    png_chunk(&mut png, b"IHDR", &ihdr);
    png_chunk(&mut png, b"IDAT", &zlib_stored(&raw));
    png_chunk(&mut png, b"IEND", &[]);
    std::fs::write(filepath, png)
}

pub fn export(filepath: &Path, tile: (i32, i32), face_data: &FaceData, _colors: &[Color],
              width: u32, height: u32, opacity: f64) -> std::io::Result<()> {
    let pixels = draw_image(tile, face_data, opacity, width, height);
    save_pixels(filepath, &pixels, width, height)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raster_and_png() {
        let faces = vec![(vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], (1.0, 0.0, 0.0))];
        assert_eq!(tessellate_uvs(&faces[0].0).len(), 2);
        let px = draw_image((0, 0), &faces, 1.0, 8, 8);
        let center = (4 * 8 + 4) * 4;
        assert_eq!(&px[center..center + 4], &[255, 0, 0, 255]);
        assert_eq!(get_normalize_uvs_matrix((1, 2), false)[0][3], -3.0);
        assert_eq!(get_normalize_uvs_matrix((0, 0), true)[1][1], -2.0);
    }
}
