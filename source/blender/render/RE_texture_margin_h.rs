//! Conversion of `source/blender/render/RE_texture_margin.h`: adjacent-
//! faces texture margin generation — extend UV islands into empty
//! pixels by copying from pixels of neighbouring polygons, so mip
//! filtering does not bleed background colour across seams.

pub const ORIGINAL_PATH: &str = "source/blender/render/RE_texture_margin.h";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str =
    "written-partial: mesh/ImBuf are stand-ins; margin propagation logic is real";

#[derive(Clone, Debug)]
pub struct ImBufStandIn {
    pub x: usize, pub y: usize, pub channels: usize,
    pub float_data: Vec<f32>,
}
impl ImBufStandIn {
    pub fn new(x: usize, y: usize, channels: usize) -> Self {
        ImBufStandIn { x, y, channels, float_data: vec![0.0; x * y * channels] }
    }
    pub fn pixel(&self, px: usize, py: usize) -> &[f32] {
        let i = (py * self.x + px) * self.channels;
        &self.float_data[i..i + self.channels]
    }
    pub fn pixel_mut(&mut self, px: usize, py: usize) -> &mut [f32] {
        let i = (py * self.x + px) * self.channels;
        &mut self.float_data[i..i + self.channels]
    }
}

/// One mesh triangle in UV space (already offset by uv_offset upstream).
#[derive(Clone, Copy, Debug)]
pub struct UvTriangle {
    pub uv: [[f32; 2]; 3],
    pub verts: [u32; 3],
}
impl UvTriangle {
    fn barycentric(&self, p: [f32; 2]) -> Option<[f32; 3]> {
        let [a, b, c] = self.uv;
        let det = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if det.abs() < 1e-12 { return None; }
        let w0 = ((b[1] - c[1]) * (p[0] - c[0]) + (c[0] - b[0]) * (p[1] - c[1])) / det;
        let w1 = ((c[1] - a[1]) * (p[0] - c[0]) + (a[0] - c[0]) * (p[1] - c[1])) / det;
        let w2 = 1.0 - w0 - w1;
        Some([w0, w1, w2])
    }
    pub fn covers(&self, p: [f32; 2], conservative: bool) -> bool {
        let eps = if conservative { -0.02 } else { 0.0 };
        self.barycentric(p)
            .map(|w| w.iter().all(|v| *v >= eps))
            .unwrap_or(false)
    }
}

/// Face adjacency through shared mesh vertices (edge neighbours in
/// practice share two; vertex sharing is the conservative superset).
pub fn face_adjacency(tris: &[UvTriangle]) -> Vec<Vec<usize>> {
    let mut adj = vec![Vec::new(); tris.len()];
    for i in 0..tris.len() {
        for j in (i + 1)..tris.len() {
            if tris[i].verts.iter().any(|v| tris[j].verts.contains(v)) {
                adj[i].push(j);
                adj[j].push(i);
            }
        }
    }
    adj
}

/// Generate the margin. `mask` marks pixels that must not be written
/// (1 = island pixel). Each empty pixel within `margin` steps of an
/// island receives the colour of the nearest island pixel; when several
/// islands compete, the one whose face is adjacent (through the mesh)
/// to the pixel's own covering face wins, which is the point of the
/// adjacent-faces method over plain extension.
pub fn generate_texturemargin_adjacentfaces(
    ibuf: &mut ImBufStandIn, mask: &mut [u8], margin: i32,
    tris: &[UvTriangle], uv_offset: [f32; 2], conservative: bool,
) -> usize {
    if margin <= 0 || ibuf.x == 0 || ibuf.y == 0 { return 0; }
    let (w, h) = (ibuf.x, ibuf.y);
    // Which face covers each pixel centre (for adjacency preference).
    let mut face_of = vec![usize::MAX; w * h];
    for py in 0..h {
        for px in 0..w {
            let uv = [(px as f32 + 0.5) / w as f32 - uv_offset[0],
                      (py as f32 + 0.5) / h as f32 - uv_offset[1]];
            if let Some(f) = tris.iter().position(|t| t.covers(uv, conservative)) {
                face_of[py * w + px] = f;
            }
        }
    }
    let adj = face_adjacency(tris);
    // Multi-source BFS from island pixels, remembering the source pixel
    // and its face; adjacency breaks ties at equal distance.
    let mut source: Vec<Option<usize>> = vec![None; w * h];
    let mut dist = vec![i32::MAX; w * h];
    let mut frontier: Vec<usize> = Vec::new();
    for i in 0..w * h {
        if mask.get(i).copied().unwrap_or(0) == 1 {
            source[i] = Some(i);
            dist[i] = 0;
            frontier.push(i);
        }
    }
    let mut written = 0usize;
    for step in 1..=margin {
        let mut next = Vec::new();
        for &i in &frontier {
            let (px, py) = (i % w, i / w);
            for (nx, ny) in [(px.wrapping_sub(1), py), (px + 1, py),
                             (px, py.wrapping_sub(1)), (px, py + 1)] {
                if nx >= w || ny >= h { continue; }
                let n = ny * w + nx;
                if dist[n] <= step { continue; }
                // Prefer a source whose face neighbours this pixel's face.
                let better = match source[n] {
                    None => true,
                    Some(cur) => {
                        let f_here = face_of[n];
                        let adjacent = |src: usize| {
                            let f_src = face_of[src];
                            f_here != usize::MAX && f_src != usize::MAX
                                && (f_src == f_here || adj[f_here].contains(&f_src))
                        };
                        adjacent(source[i].unwrap()) && !adjacent(cur)
                    }
                };
                if better {
                    if dist[n] == i32::MAX { next.push(n); }
                    dist[n] = step;
                    source[n] = source[i];
                }
            }
        }
        frontier = next;
        if frontier.is_empty() { break; }
    }
    let snapshot = ibuf.float_data.clone();
    let ch = ibuf.channels;
    for i in 0..w * h {
        if mask.get(i).copied().unwrap_or(0) == 1 { continue; }
        if let Some(src) = source[i] {
            if dist[i] > 0 && dist[i] <= margin {
                ibuf.float_data[i * ch..(i + 1) * ch]
                    .copy_from_slice(&snapshot[src * ch..(src + 1) * ch]);
                if let Some(m) = mask.get_mut(i) { *m = 2; }
                written += 1;
            }
        }
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn margin_extends_island_colour() {
        let mut ibuf = ImBufStandIn::new(8, 8, 4);
        let mut mask = vec![0u8; 64];
        // Island: single pixel at (4,4).
        ibuf.pixel_mut(4, 4).copy_from_slice(&[1.0, 0.0, 0.0, 1.0]);
        mask[4 * 8 + 4] = 1;
        let written = generate_texturemargin_adjacentfaces(
            &mut ibuf, &mut mask, 2, &[], [0.0, 0.0], true);
        assert!(written > 0);
        assert_eq!(ibuf.pixel(4, 6), [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(ibuf.pixel(0, 0), [0.0, 0.0, 0.0, 0.0]); // beyond margin
        assert_eq!(mask[4 * 8 + 4], 1); // island untouched
    }
    #[test]
    fn adjacency_through_shared_verts() {
        let tris = [
            UvTriangle { uv: [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], verts: [0, 1, 2] },
            UvTriangle { uv: [[1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], verts: [1, 3, 2] },
            UvTriangle { uv: [[0.0, 0.0], [0.1, 0.0], [0.0, 0.1]], verts: [9, 10, 11] },
        ];
        let adj = face_adjacency(&tris);
        assert_eq!(adj[0], [1]);
        assert!(adj[2].is_empty());
        assert!(tris[0].covers([0.1, 0.1], false));
        assert!(!tris[0].covers([0.9, 0.9], false));
    }
}
