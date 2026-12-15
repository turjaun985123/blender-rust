//! Rust port of upstream Blender file `source/blender/gpu/intern/gpu_batch_utils.cc`.
//! Upstream commit: 7d892b4e. Encoded-polygon triangle/wire batches and the unit cube.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_batch_utils.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 285;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend batch/buffer creation omitted; polygon triangulation is a fan for convex input (upstream uses ear clipping)";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF { pub xmin: f32, pub ymin: f32, pub xmax: f32, pub ymax: f32 }

#[derive(Clone, Debug, PartialEq)]
pub struct BatchGeometry {
    pub prim: &'static str,
    pub positions: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}
impl BatchGeometry {
    pub fn vertex_len(&self) -> usize { self.positions.len() }
}

/// Decode byte-encoded polygon points: polygons are separated by a
/// duplicated point. Coordinates map [0, 255] into the rect, or into
/// [-1, 1] without one.
fn decode_polygons(polys_flat: &[u8], rect: Option<RectF>) -> Vec<Vec<[f32; 2]>> {
    let polys: Vec<[u8; 2]> = polys_flat.chunks_exact(2)
        .map(|c| [c[0], c[1]]).collect();
    let range = [
        rect.map(|r| r.xmax - r.xmin).unwrap_or(2.0) / 255.0,
        rect.map(|r| r.ymax - r.ymin).unwrap_or(2.0) / 255.0,
    ];
    let min = [
        rect.map(|r| r.xmin).unwrap_or(-1.0),
        rect.map(|r| r.ymin).unwrap_or(-1.0),
    ];
    let decode = |p: [u8; 2]| [
        min[0] + f32::from(p[0]) * range[0],
        min[1] + f32::from(p[1]) * range[1],
    ];
    let mut polygons = Vec::new();
    let mut current: Vec<[f32; 2]> = Vec::new();
    let mut i = 0;
    while i < polys.len() {
        current.push(decode(polys[i]));
        i += 1;
        if i < polys.len() && polys[i - 1] == polys[i] {
            polygons.push(std::mem::take(&mut current));
            i += 1; // skip the separator duplicate
        }
    }
    if !current.is_empty() { polygons.push(current); }
    polygons
}

/// Triangulated batch from encoded polygons (fan triangulation;
/// upstream ear-clips, identical for convex polygons).
pub fn tris_from_poly_2d_encoded(polys_flat: &[u8],
                                 rect: Option<RectF>) -> BatchGeometry {
    let polygons = decode_polygons(polys_flat, rect);
    let mut geometry = BatchGeometry {
        prim: "tris", positions: Vec::new(), indices: Vec::new() };
    for polygon in polygons {
        if polygon.len() < 3 { continue; }
        let base = geometry.positions.len() as u32;
        for p in &polygon {
            geometry.positions.push([p[0], p[1], 0.0]);
        }
        for i in 1..polygon.len() - 1 {
            geometry.indices.extend_from_slice(
                &[base, base + i as u32, base + i as u32 + 1]);
        }
    }
    geometry
}

/// Wireframe batch from encoded polygons: polygon edges deduplicated
/// by sorting packed endpoint pairs, as upstream does.
pub fn wire_from_poly_2d_encoded(polys_flat: &[u8],
                                 rect: Option<RectF>) -> BatchGeometry {
    let range = [
        rect.map(|r| r.xmax - r.xmin).unwrap_or(2.0) / 255.0,
        rect.map(|r| r.ymax - r.ymin).unwrap_or(2.0) / 255.0,
    ];
    let min = [
        rect.map(|r| r.xmin).unwrap_or(-1.0),
        rect.map(|r| r.ymin).unwrap_or(-1.0),
    ];
    // Work on raw encoded points so edge identity is exact.
    let polys: Vec<[u8; 2]> = polys_flat.chunks_exact(2)
        .map(|c| [c[0], c[1]]).collect();
    let mut polygons: Vec<Vec<[u8; 2]>> = Vec::new();
    let mut current = Vec::new();
    let mut i = 0;
    while i < polys.len() {
        current.push(polys[i]);
        i += 1;
        if i < polys.len() && polys[i - 1] == polys[i] {
            polygons.push(std::mem::take(&mut current));
            i += 1;
        }
    }
    if !current.is_empty() { polygons.push(current); }

    let pack = |p: [u8; 2]| u16::from_le_bytes(p);
    let mut edges: Vec<u32> = Vec::new();
    for polygon in &polygons {
        if polygon.len() < 2 { continue; }
        for idx in 0..polygon.len() {
            let prev = polygon[(idx + polygon.len() - 1) % polygon.len()];
            let cur = polygon[idx];
            let (mut a, mut b) = (pack(prev), pack(cur));
            if a > b { std::mem::swap(&mut a, &mut b); }
            edges.push(u32::from(a) | (u32::from(b) << 16));
        }
    }
    edges.sort_unstable();
    edges.dedup();

    let decode = |packed: u16| {
        let p = packed.to_le_bytes();
        [min[0] + f32::from(p[0]) * range[0],
         min[1] + f32::from(p[1]) * range[1], 0.0]
    };
    let mut geometry = BatchGeometry {
        prim: "lines", positions: Vec::new(), indices: Vec::new() };
    for edge in edges {
        geometry.positions.push(decode((edge & 0xFFFF) as u16));
        geometry.positions.push(decode((edge >> 16) as u16));
    }
    geometry
}

/// Unit cube (bone box) triangles with indexed corners.
pub fn unit_cube() -> BatchGeometry {
    let verts: [[f32; 3]; 8] = [
        [1.0, -1.0, 1.0], [1.0, -1.0, -1.0], [-1.0, -1.0, -1.0],
        [-1.0, -1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, -1.0],
        [-1.0, 1.0, -1.0], [-1.0, 1.0, 1.0],
    ];
    let tris: [[u32; 3]; 12] = [
        [0, 2, 1], [0, 3, 2], [0, 1, 5], [0, 5, 4], [1, 2, 6],
        [1, 6, 5], [2, 3, 7], [2, 7, 6], [3, 0, 4], [3, 4, 7],
        [4, 5, 6], [4, 6, 7],
    ];
    BatchGeometry {
        prim: "tris",
        positions: verts.to_vec(),
        indices: tris.iter().flatten().copied().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encoded_polygons() {
        // One square, separator duplicate at the end.
        let square: [u8; 10] = [0, 0, 255, 0, 255, 255, 0, 255, 0, 255];
        let tris = tris_from_poly_2d_encoded(&square, None);
        assert_eq!(tris.vertex_len(), 4);
        assert_eq!(tris.indices.len(), 6);
        assert_eq!(tris.positions[0], [-1.0, -1.0, 0.0]);
        assert_eq!(tris.positions[2], [1.0, 1.0, 0.0]);
        let wire = wire_from_poly_2d_encoded(&square, None);
        assert_eq!(wire.vertex_len(), 8); // 4 deduplicated edges
        let cube = unit_cube();
        assert_eq!(cube.vertex_len(), 8);
        assert_eq!(cube.indices.len(), 36);
    }
}
