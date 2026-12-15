//! Rust mirror of Blender's `GPU_batch_utils.hh`: small geometry builders
//! that produce ready-to-draw batches — decoding the byte-packed 2D icon
//! polygons into triangles or wire segments, the unit cube, and the
//! latitude/longitude sphere. Upstream these return backend batches; here
//! each builder returns the CPU-side geometry (positions plus indices)
//! a backend batch would be created from, so the decoding and mapping
//! arithmetic is exercised directly.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_batch_utils.hh";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written";

/// Float rectangle (`rctf` upstream): the region byte coordinates map to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectF {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}

impl RectF {
    /// The default mapping region when no rectangle is supplied: -1..1.
    pub const UNIT: Self = Self {
        xmin: -1.0,
        xmax: 1.0,
        ymin: -1.0,
        ymax: 1.0,
    };

    fn map_byte(&self, x: u8, y: u8) -> [f32; 2] {
        let fx = f32::from(x) / 255.0;
        let fy = f32::from(y) / 255.0;
        [
            self.xmin + fx * (self.xmax - self.xmin),
            self.ymin + fy * (self.ymax - self.ymin),
        ]
    }
}

/// Primitive topology of a built geometry, matching the batch it feeds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topology {
    Triangles,
    Lines,
}

/// CPU geometry standing in for a `gpu::Batch`: interleaved-free position
/// attribute plus an index list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BatchGeometry {
    pub topology: Topology,
    pub positions: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

impl Default for Topology {
    fn default() -> Self {
        Self::Triangles
    }
}

impl BatchGeometry {
    pub fn vertex_count(&self) -> usize {
        self.positions.len()
    }

    pub fn index_count(&self) -> usize {
        self.indices.len()
    }
}

/// Split the encoded byte stream into polygons. Points are (x, y) byte
/// pairs; a point repeating the polygon's first point closes it, and the
/// next point starts a new polygon. A trailing unclosed run is kept as a
/// final polygon so malformed data degrades instead of vanishing.
fn decode_polygons(polys_flat: &[u8]) -> Vec<Vec<(u8, u8)>> {
    assert!(
        polys_flat.len() % 2 == 0,
        "encoded polygon data must contain whole (x, y) pairs"
    );
    let mut polygons = Vec::new();
    let mut current: Vec<(u8, u8)> = Vec::new();
    for pair in polys_flat.chunks_exact(2) {
        let point = (pair[0], pair[1]);
        if !current.is_empty() && point == current[0] {
            polygons.push(std::mem::take(&mut current));
        } else {
            current.push(point);
        }
    }
    if !current.is_empty() {
        polygons.push(current);
    }
    polygons
}

fn push_polygon_vertices(
    geometry: &mut BatchGeometry,
    polygon: &[(u8, u8)],
    rect: RectF,
) -> u32 {
    let base = geometry.positions.len() as u32;
    for &(x, y) in polygon {
        let [px, py] = rect.map_byte(x, y);
        geometry.positions.push([px, py, 0.0]);
    }
    base
}

/// `GPU_batch_tris_from_poly_2d_encoded`: triangulate each encoded polygon
/// as a fan around its first vertex (the encoded shapes are convex icon
/// outlines, which is what makes a fan sufficient upstream).
pub fn batch_tris_from_poly_2d_encoded(
    polys_flat: &[u8],
    rect: Option<RectF>,
) -> BatchGeometry {
    let rect = rect.unwrap_or(RectF::UNIT);
    let mut geometry = BatchGeometry {
        topology: Topology::Triangles,
        ..Default::default()
    };
    for polygon in decode_polygons(polys_flat) {
        if polygon.len() < 3 {
            continue;
        }
        let base = push_polygon_vertices(&mut geometry, &polygon, rect);
        for i in 1..polygon.len() as u32 - 1 {
            geometry
                .indices
                .extend_from_slice(&[base, base + i, base + i + 1]);
        }
    }
    geometry
}

/// `GPU_batch_wire_from_poly_2d_encoded`: the same polygons as closed
/// line loops, emitted as independent segments.
pub fn batch_wire_from_poly_2d_encoded(
    polys_flat: &[u8],
    rect: Option<RectF>,
) -> BatchGeometry {
    let rect = rect.unwrap_or(RectF::UNIT);
    let mut geometry = BatchGeometry {
        topology: Topology::Lines,
        ..Default::default()
    };
    for polygon in decode_polygons(polys_flat) {
        if polygon.len() < 2 {
            continue;
        }
        let base = push_polygon_vertices(&mut geometry, &polygon, rect);
        let n = polygon.len() as u32;
        for i in 0..n {
            geometry
                .indices
                .extend_from_slice(&[base + i, base + (i + 1) % n]);
        }
    }
    geometry
}

/// `GPU_batch_unit_cube`: cube spanning -1..+1 on every axis, position
/// attribute only. Eight shared corners, twelve triangles.
pub fn batch_unit_cube() -> BatchGeometry {
    let mut positions = Vec::with_capacity(8);
    for i in 0..8u32 {
        positions.push([
            if i & 1 == 0 { -1.0 } else { 1.0 },
            if i & 2 == 0 { -1.0 } else { 1.0 },
            if i & 4 == 0 { -1.0 } else { 1.0 },
        ]);
    }
    // One quad per face, wound outward; corner index bits are (x, y, z).
    let faces: [[u32; 4]; 6] = [
        [0, 1, 3, 2], // z = -1
        [5, 4, 6, 7], // z = +1
        [4, 0, 2, 6], // x = -1
        [1, 5, 7, 3], // x = +1
        [4, 5, 1, 0], // y = -1
        [2, 3, 7, 6], // y = +1
    ];
    let mut indices = Vec::with_capacity(36);
    for [a, b, c, d] in faces {
        indices.extend_from_slice(&[a, b, c, a, c, d]);
    }
    BatchGeometry {
        topology: Topology::Triangles,
        positions,
        indices,
    }
}

/// `gpu_batch_sphere`: unit sphere on a latitude/longitude grid (the
/// draw-manager-internal sphere; interface code uses the presets).
/// `lat_res` rings from pole to pole, `lon_res` segments around.
pub fn batch_sphere(lat_res: i32, lon_res: i32) -> BatchGeometry {
    let lat = lat_res.max(2);
    let lon = lon_res.max(3);
    let mut positions = Vec::new();
    for ring in 0..=lat {
        let theta = std::f32::consts::PI * ring as f32 / lat as f32;
        let (sin_theta, cos_theta) = theta.sin_cos();
        for seg in 0..lon {
            let phi = std::f32::consts::TAU * seg as f32 / lon as f32;
            let (sin_phi, cos_phi) = phi.sin_cos();
            positions.push([
                sin_theta * cos_phi,
                cos_theta,
                sin_theta * sin_phi,
            ]);
        }
    }
    let mut indices = Vec::new();
    for ring in 0..lat {
        for seg in 0..lon {
            let a = (ring * lon + seg) as u32;
            let b = (ring * lon + (seg + 1) % lon) as u32;
            let c = ((ring + 1) * lon + seg) as u32;
            let d = ((ring + 1) * lon + (seg + 1) % lon) as u32;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    BatchGeometry {
        topology: Topology::Triangles,
        positions,
        indices,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One square polygon, closed by repeating its first point.
    const SQUARE: &[u8] = &[0, 0, 255, 0, 255, 255, 0, 255, 0, 0];

    #[test]
    fn encoded_square_triangulates_to_two_triangles() {
        let geo = batch_tris_from_poly_2d_encoded(SQUARE, None);
        assert_eq!(geo.vertex_count(), 4);
        assert_eq!(geo.index_count(), 6);
        assert_eq!(geo.positions[0], [-1.0, -1.0, 0.0]);
        assert_eq!(geo.positions[2], [1.0, 1.0, 0.0]);
    }

    #[test]
    fn encoded_square_wire_is_a_closed_loop() {
        let geo = batch_wire_from_poly_2d_encoded(SQUARE, None);
        assert_eq!(geo.topology, Topology::Lines);
        assert_eq!(geo.index_count(), 8);
        // Last segment wraps back to vertex 0.
        assert_eq!(&geo.indices[6..], &[3, 0]);
    }

    #[test]
    fn rect_remaps_byte_coordinates() {
        let rect = RectF {
            xmin: 10.0,
            xmax: 20.0,
            ymin: 0.0,
            ymax: 5.0,
        };
        let geo = batch_tris_from_poly_2d_encoded(SQUARE, Some(rect));
        assert_eq!(geo.positions[0], [10.0, 0.0, 0.0]);
        assert_eq!(geo.positions[2], [20.0, 5.0, 0.0]);
    }

    #[test]
    fn two_polygons_decode_separately() {
        let mut data = SQUARE.to_vec();
        data.extend_from_slice(&[10, 10, 20, 10, 15, 20, 10, 10]);
        let geo = batch_tris_from_poly_2d_encoded(&data, None);
        assert_eq!(geo.vertex_count(), 7);
        assert_eq!(geo.index_count(), 6 + 3);
    }

    #[test]
    fn unit_cube_spans_minus_one_to_one() {
        let geo = batch_unit_cube();
        assert_eq!(geo.vertex_count(), 8);
        assert_eq!(geo.index_count(), 36);
        for p in &geo.positions {
            for c in p {
                assert!(c.abs() == 1.0);
            }
        }
    }

    #[test]
    fn sphere_vertices_lie_on_unit_sphere() {
        let geo = batch_sphere(8, 16);
        assert_eq!(geo.vertex_count(), 9 * 16);
        for p in &geo.positions {
            let len = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
            assert!((len - 1.0).abs() < 1e-5);
        }
    }
}
