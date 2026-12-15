//! Rasterising vector icon geometry (`Icon_Geom`: triangles of
//! byte coordinates in a 256-space with a colour per corner) into a
//! byte image, plus lightness inversion for dark/light themes.
//!
//! Self-contained: the image is a plain RGBA byte buffer; triangle
//! filling is a scanline walk with barycentric interpolation for
//! smooth (per-corner colour) triangles, matching the original's
//! flat-vs-smooth split and its 2x supersample-then-box-downscale.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/icons_rasterize.cc";
pub const ORIGINAL_LINES: usize = 145;
pub const STATUS: &str = "written";

/// Coordinate space the geometry is authored in.
pub const GEOM_SPACE: i32 = 256;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IconGeom {
    /// Triangle count. `coords`/`colors` hold 3 entries per triangle.
    pub coords_len: usize,
    pub coords: Vec<[u8; 2]>,
    pub colors: Vec<[u8; 4]>,
    pub coords_range: [i32; 2],
    pub icon_id: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByteImage {
    pub width: u32,
    pub height: u32,
    /// RGBA bytes, row-major, `width * height * 4` long.
    pub data: Vec<u8>,
}
impl ByteImage {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height, data: vec![0; width as usize * height as usize * 4] }
    }
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = (y as usize * self.width as usize + x as usize) * 4;
        [self.data[i], self.data[i + 1], self.data[i + 2], self.data[i + 3]]
    }
    fn set_pixel(&mut self, x: i32, y: i32, color: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let i = (y as usize * self.width as usize + x as usize) * 4;
        self.data[i..i + 4].copy_from_slice(&color);
    }
}

/// Barycentric weights of `p` in triangle `tri`, clamped to [0, 1]
/// per weight (the clamped variant the original uses, so pixels on
/// an edge never extrapolate colours).
pub fn barycentric_weights_clamped(tri: [[f32; 2]; 3], p: [f32; 2]) -> [f32; 3] {
    let [a, b, c] = tri;
    let v0 = [b[0] - a[0], b[1] - a[1]];
    let v1 = [c[0] - a[0], c[1] - a[1]];
    let v2 = [p[0] - a[0], p[1] - a[1]];
    let denom = v0[0] * v1[1] - v1[0] * v0[1];
    if denom.abs() < f32::EPSILON {
        return [1.0, 0.0, 0.0];
    }
    let w1 = (v2[0] * v1[1] - v1[0] * v2[1]) / denom;
    let w2 = (v0[0] * v2[1] - v2[0] * v0[1]) / denom;
    let w0 = 1.0 - w1 - w2;
    [w0.clamp(0.0, 1.0), w1.clamp(0.0, 1.0), w2.clamp(0.0, 1.0)]
}

/// Per-triangle raster state, the original's `UserRasterInfo`.
struct RasterInfo<'a> {
    pt: [[i32; 2]; 3],
    colors: [[u8; 4]; 3],
    image: &'a mut ByteImage,
}

impl RasterInfo<'_> {
    fn fill_span_flat(&mut self, x: i32, x_end: i32, y: i32) {
        for px in x..x_end {
            self.image.set_pixel(px, y, self.colors[0]);
        }
    }
    fn fill_span_smooth(&mut self, x: i32, x_end: i32, y: i32) {
        let tri = [
            [self.pt[0][0] as f32, self.pt[0][1] as f32],
            [self.pt[1][0] as f32, self.pt[1][1] as f32],
            [self.pt[2][0] as f32, self.pt[2][1] as f32],
        ];
        for px in x..x_end {
            let w = barycentric_weights_clamped(tri, [px as f32, y as f32]);
            // Same fixed-point blend as upstream: channel sums of
            // colour * (weight * 255), divided back by 255.
            let mut col = [0u32; 4];
            for corner in 0..3 {
                for chan in 0..4 {
                    col[chan] += self.colors[corner][chan] as u32 * (w[corner] * 255.0) as u32;
                }
            }
            let out = [
                (col[0] / 255) as u8,
                (col[1] / 255) as u8,
                (col[2] / 255) as u8,
                (col[3] / 255) as u8,
            ];
            self.image.set_pixel(px, y, out);
        }
    }
    /// Scanline triangle fill: for each row between the extreme
    /// vertices, intersect the row with the three edges and fill
    /// between the leftmost and rightmost crossings.
    fn draw_triangle(&mut self, smooth: bool) {
        let ys: Vec<i32> = self.pt.iter().map(|p| p[1]).collect();
        let (y_min, y_max) = (*ys.iter().min().unwrap(), *ys.iter().max().unwrap());
        for y in y_min..=y_max {
            let mut xs: Vec<f32> = Vec::new();
            for i in 0..3 {
                let a = self.pt[i];
                let b = self.pt[(i + 1) % 3];
                if a[1] == b[1] {
                    continue;
                }
                let (lo, hi) = if a[1] < b[1] { (a, b) } else { (b, a) };
                if y >= lo[1] && y < hi[1] {
                    let t = (y - lo[1]) as f32 / (hi[1] - lo[1]) as f32;
                    xs.push(lo[0] as f32 + t * (hi[0] - lo[0]) as f32);
                }
            }
            if xs.len() < 2 {
                // Degenerate row (apex): fill the single vertex span.
                if y == y_max {
                    let x = self.pt.iter().find(|p| p[1] == y).map(|p| p[0]).unwrap_or(0);
                    if smooth {
                        self.fill_span_smooth(x, x + 1, y);
                    } else {
                        self.fill_span_flat(x, x + 1, y);
                    }
                }
                continue;
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let x_start = xs.first().unwrap().ceil() as i32;
            let x_end = xs.last().unwrap().ceil() as i32;
            if smooth {
                self.fill_span_smooth(x_start, x_end.max(x_start), y);
            } else {
                self.fill_span_flat(x_start, x_end.max(x_start), y);
            }
        }
    }
}

/// Box-filter downscale (area average), the filter the original
/// applies after supersampling.
pub fn scale_box(src: &ByteImage, width: u32, height: u32) -> ByteImage {
    if width == 0 || height == 0 {
        return ByteImage::new(width, height);
    }
    let mut dst = ByteImage::new(width, height);
    for dy in 0..height {
        let y0 = dy as f32 * src.height as f32 / height as f32;
        let y1 = (dy + 1) as f32 * src.height as f32 / height as f32;
        for dx in 0..width {
            let x0 = dx as f32 * src.width as f32 / width as f32;
            let x1 = (dx + 1) as f32 * src.width as f32 / width as f32;
            let mut sum = [0f32; 4];
            let mut area = 0f32;
            let mut sy = y0.floor() as i32;
            while (sy as f32) < y1 {
                let wy = (y1.min(sy as f32 + 1.0) - y0.max(sy as f32)).max(0.0);
                let mut sx = x0.floor() as i32;
                while (sx as f32) < x1 {
                    let wx = (x1.min(sx as f32 + 1.0) - x0.max(sx as f32)).max(0.0);
                    let w = wx * wy;
                    if w > 0.0
                        && sx >= 0
                        && sy >= 0
                        && sx < src.width as i32
                        && sy < src.height as i32
                    {
                        let p = src.pixel(sx as u32, sy as u32);
                        for c in 0..4 {
                            sum[c] += p[c] as f32 * w;
                        }
                        area += w;
                    }
                    sx += 1;
                }
                sy += 1;
            }
            let out = if area > 0.0 {
                [
                    (sum[0] / area).round() as u8,
                    (sum[1] / area).round() as u8,
                    (sum[2] / area).round() as u8,
                    (sum[3] / area).round() as u8,
                ]
            } else {
                [0; 4]
            };
            dst.set_pixel(dx as i32, dy as i32, out);
        }
    }
    dst
}

/// Rasterise at max(256, 2*size) per axis, then box-scale to the
/// requested size — the original's fixed supersampling scheme.
pub fn icon_geom_rasterize(geom: &IconGeom, size_x: u32, size_y: u32) -> ByteImage {
    let rect = [
        GEOM_SPACE.max(size_x as i32 * 2),
        GEOM_SPACE.max(size_y as i32 * 2),
    ];
    let mut image = ByteImage::new(rect[0] as u32, rect[1] as u32);
    let scale = [rect[0] as f32 / GEOM_SPACE as f32, rect[1] as f32 / GEOM_SPACE as f32];
    let use_scale = rect[0] != GEOM_SPACE || rect[1] != GEOM_SPACE;
    for t in 0..geom.coords_len {
        let base = t * 3;
        if base + 2 >= geom.coords.len() || base + 2 >= geom.colors.len() {
            break;
        }
        let mut pt = [[0i32; 2]; 3];
        for corner in 0..3 {
            let pos = geom.coords[base + corner];
            pt[corner] = if use_scale {
                [(pos[0] as f32 * scale[0]) as i32, (pos[1] as f32 * scale[1]) as i32]
            } else {
                [pos[0] as i32, pos[1] as i32]
            };
        }
        let colors = [geom.colors[base], geom.colors[base + 1], geom.colors[base + 2]];
        let smooth = !(colors[0] == colors[1] && colors[0] == colors[2]);
        let mut info = RasterInfo { pt, colors, image: &mut image };
        info.draw_triangle(smooth);
    }
    scale_box(&image, size_x, size_y)
}

fn rgb_to_hsl(rgb: [f32; 3]) -> [f32; 3] {
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    let min = rgb[0].min(rgb[1]).min(rgb[2]);
    let lightness = (max + min) * 0.5;
    if (max - min).abs() < f32::EPSILON {
        return [0.0, 0.0, lightness];
    }
    let delta = max - min;
    let saturation = if lightness > 0.5 {
        delta / (2.0 - max - min)
    } else {
        delta / (max + min)
    };
    let hue = if max == rgb[0] {
        let mut h = (rgb[1] - rgb[2]) / delta;
        if rgb[1] < rgb[2] {
            h += 6.0;
        }
        h
    } else if max == rgb[1] {
        (rgb[2] - rgb[0]) / delta + 2.0
    } else {
        (rgb[0] - rgb[1]) / delta + 4.0
    } / 6.0;
    [hue, saturation, lightness]
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> [f32; 3] {
    if s.abs() < f32::EPSILON {
        return [l, l, l];
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let channel = |mut t: f32| {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    [channel(h + 1.0 / 3.0), channel(h), channel(h - 1.0 / 3.0)]
}

/// Flip HSL lightness of every corner colour (alpha untouched), so
/// the same geometry reads on the opposite theme.
pub fn icon_geom_invert_lightness(geom: &mut IconGeom) {
    let length = (3 * geom.coords_len).min(geom.colors.len());
    for color in geom.colors.iter_mut().take(length) {
        let rgb = [color[0] as f32 / 255.0, color[1] as f32 / 255.0, color[2] as f32 / 255.0];
        let hsl = rgb_to_hsl(rgb);
        let out = hsl_to_rgb(hsl[0], hsl[1], 1.0 - hsl[2]);
        for c in 0..3 {
            color[c] = (out[c].clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tri_geom(colors: [[u8; 4]; 3]) -> IconGeom {
        IconGeom {
            coords_len: 1,
            coords: vec![[0, 0], [255, 0], [0, 255]],
            colors: colors.to_vec(),
            coords_range: [0, 255],
            icon_id: 0,
        }
    }

    #[test]
    fn flat_triangle_fills_corner_not_far_corner() {
        let geom = tri_geom([[255, 0, 0, 255]; 3]);
        let img = icon_geom_rasterize(&geom, 16, 16);
        assert_eq!(img.pixel(0, 0), [255, 0, 0, 255]);
        assert_eq!(img.pixel(15, 15), [0, 0, 0, 0]);
    }

    #[test]
    fn smooth_triangle_blends() {
        let geom = tri_geom([[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255]]);
        let img = icon_geom_rasterize(&geom, 32, 32);
        let near_red = img.pixel(1, 1);
        assert!(near_red[0] > near_red[1] && near_red[0] > near_red[2]);
        assert_eq!(near_red[3], 255);
    }

    #[test]
    fn barycentric_centroid_and_clamp() {
        let tri = [[0.0, 0.0], [10.0, 0.0], [0.0, 10.0]];
        let w = barycentric_weights_clamped(tri, [10.0 / 3.0, 10.0 / 3.0]);
        for v in w {
            assert!((v - 1.0 / 3.0).abs() < 0.01);
        }
        let outside = barycentric_weights_clamped(tri, [20.0, 20.0]);
        assert!(outside.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn invert_lightness_black_white_and_alpha() {
        let mut geom = tri_geom([[0, 0, 0, 128], [255, 255, 255, 255], [255, 0, 0, 255]]);
        icon_geom_invert_lightness(&mut geom);
        assert_eq!(geom.colors[0], [255, 255, 255, 128]);
        assert_eq!(geom.colors[1], [0, 0, 0, 255]);
        // Pure red has lightness 0.5: inverting keeps it red.
        assert_eq!(geom.colors[2], [255, 0, 0, 255]);
        // Inverting twice round-trips.
        icon_geom_invert_lightness(&mut geom);
        assert_eq!(geom.colors[0], [0, 0, 0, 128]);
    }

    #[test]
    fn box_scale_averages() {
        let mut src = ByteImage::new(2, 2);
        src.data = vec![0, 0, 0, 255, 100, 0, 0, 255, 200, 0, 0, 255, 255, 0, 0, 255];
        let dst = scale_box(&src, 1, 1);
        assert_eq!(dst.pixel(0, 0)[0], 139); // (0+100+200+255)/4 = 138.75
    }
}
