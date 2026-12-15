//! C API implementation: `DualConInputReader` adapts a `DualConInput`
//! mesh to the `ModelReader` stream, and `dualcon(...)` wires reader +
//! settings into the octree scan converter.
//!
//! Dual-contouring conversion (write-only batch DUA2): upstream reads
//! through byte-strided raw pointers (`GET_TRI`/`GET_CO`/
//! `GET_CORNER_VERT` macros); here the input is typed slices and the
//! same index chain `co[corner_verts[corner_tris[t][i]]]` is followed.
//! Bounds computation in `reset` is replicated step-for-step,
//! including upstream's sequential min/max update. The `Octree`
//! scan-convert/output body lives in `octree_cpp.rs`; here it is a
//! stand-in closure so the wiring (reader construction, settings
//! pass-through, output return) is exact. `MEM_CXX_CLASS_ALLOC_FUNCS`
//! is omitted.

pub const ORIGINAL_PATH: &str = "intern/dualcon/intern/dualcon_c_api.cpp";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written-partial: Octree scanConvert/getOutputMesh is a stand-in closure (body in octree_cpp); byte-stride macros replaced by typed slices; MEM alloc funcs omitted";

/// Triangle stand-in (full type in `GeoCommon_h.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Triangle {
    pub vt: [[f32; 3]; 3],
}

/// Input mesh stand-in (full type in `dualcon_h.rs`): typed slices
/// instead of strided pointers.
#[derive(Clone, Copy, Debug)]
pub struct DualConInput<'a> {
    pub corner_verts: &'a [u32],
    pub co: &'a [[f32; 3]],
    pub totco: i32,
    pub corner_tris: &'a [[u32; 3]],
    pub tottri: i32,
    pub min: [f32; 3],
    pub max: [f32; 3],
}

/// `ModelReader` stand-in (full trait in `ModelReader_h.rs`).
pub trait ModelReader {
    fn get_next_triangle(&mut self) -> Option<Triangle>;
    fn get_next_triangle_indices(&mut self) -> Option<[i32; 3]>;
    fn get_bounding_box(&mut self) -> ([f32; 3], f32);
    fn get_num_triangles(&self) -> i32;
    fn get_memory(&self) -> i32;
    fn reset(&mut self);
    fn get_num_vertices(&self) -> i32;
    fn get_next_vertex(&mut self) -> Option<[f32; 3]>;
    fn print_info(&self) {}
}

/// Vertex placement mode stand-in (values as `dualcon_h.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DualConMode {
    Centroid = 0,
    MassPoint = 1,
    SharpFeatures = 2,
}

/// Flood-fill flag bit.
pub const DUALCON_FLOOD_FILL: u32 = 1;

fn veccopy(dst: &mut [f32; 3], src: [f32; 3]) {
    *dst = src;
}

/// Reader over a [`DualConInput`]: streams triangles in order,
/// skipping any with NaN coordinates, and reports a cubic bounding
/// box scaled by `1/scale`.
pub struct DualConInputReader<'a> {
    input_mesh: &'a DualConInput<'a>,
    tottri: i32,
    curtri: i32,
    min: [f32; 3],
    max: [f32; 3],
    maxsize: f32,
    scale: f32,
}

impl<'a> DualConInputReader<'a> {
    pub fn new(mesh: &'a DualConInput<'a>, scale: f32) -> Self {
        let mut reader = Self {
            input_mesh: mesh,
            tottri: 0,
            curtri: 0,
            min: [0.0; 3],
            max: [0.0; 3],
            maxsize: 0.0,
            scale,
        };
        reader.reset();
        reader
    }

    /// Current cubic bounds `(min, max, maxsize)` after `reset`.
    pub fn bounds(&self) -> ([f32; 3], [f32; 3], f32) {
        (self.min, self.max, self.maxsize)
    }

    fn corner_co(&self, corner: u32) -> [f32; 3] {
        let vert = self.input_mesh.corner_verts[corner as usize];
        self.input_mesh.co[vert as usize]
    }
}

impl ModelReader for DualConInputReader<'_> {
    fn reset(&mut self) {
        self.curtri = 0;
        self.maxsize = 0.0;
        self.tottri = self.input_mesh.tottri;

        veccopy(&mut self.min, self.input_mesh.min);
        veccopy(&mut self.max, self.input_mesh.max);

        // Initialize maxsize: largest per-axis extent.
        for i in 0..3 {
            let d = self.max[i] - self.min[i];
            self.maxsize = self.maxsize.max(d);
        }

        // Redo the bounds as a cube. Replicated sequentially as
        // upstream: `max[i]` is recomputed from the already-updated
        // `min[i]`.
        for i in 0..3 {
            self.min[i] = (self.max[i] + self.min[i]) / 2.0 - self.maxsize / 2.0;
            self.max[i] = (self.max[i] + self.min[i]) / 2.0 + self.maxsize / 2.0;
        }

        for i in 0..3 {
            self.min[i] -= self.maxsize * (1.0 / self.scale - 1.0) / 2.0;
        }
        self.maxsize *= 1.0 / self.scale;
    }

    fn get_next_triangle(&mut self) -> Option<Triangle> {
        // Loop form of upstream's recursion past NaN triangles.
        loop {
            if self.curtri == self.input_mesh.tottri {
                return None;
            }
            let tr = self.input_mesh.corner_tris[self.curtri as usize];
            let t = Triangle {
                vt: [
                    self.corner_co(tr[0]),
                    self.corner_co(tr[1]),
                    self.corner_co(tr[2]),
                ],
            };
            self.curtri += 1;
            if t.vt.iter().flatten().any(|c| c.is_nan()) {
                continue;
            }
            return Some(t);
        }
    }

    fn get_next_triangle_indices(&mut self) -> Option<[i32; 3]> {
        if self.curtri == self.input_mesh.tottri {
            return None;
        }
        // Corner indices, exactly as upstream returns them.
        let tr = self.input_mesh.corner_tris[self.curtri as usize];
        self.curtri += 1;
        Some([tr[0] as i32, tr[1] as i32, tr[2] as i32])
    }

    fn get_num_triangles(&self) -> i32 {
        self.tottri
    }

    fn get_num_vertices(&self) -> i32 {
        self.input_mesh.totco
    }

    fn get_bounding_box(&mut self) -> ([f32; 3], f32) {
        (self.min, self.maxsize)
    }

    fn get_next_vertex(&mut self) -> Option<[f32; 3]> {
        None // not used upstream
    }

    fn get_memory(&self) -> i32 {
        core::mem::size_of::<Self>() as i32
    }
}

/// Settings tail of the upstream `dualcon(...)` signature, plus the
/// output-callback stand-in: `scan_convert` receives the reader and
/// settings and returns the output mesh (upstream: `Octree` built
/// with alloc/add callbacks, `scanConvert()`, `getOutputMesh()`).
#[derive(Clone, Copy, Debug)]
pub struct DualConSettings {
    pub flags: u32,
    pub mode: DualConMode,
    pub threshold: f32,
    pub hermite_num: f32,
    pub scale: f32,
    pub depth: i32,
}

/// Entry point: build the reader, run scan conversion, return output.
pub fn dualcon<O>(
    input_mesh: &DualConInput<'_>,
    settings: DualConSettings,
    scan_convert: impl FnOnce(&mut DualConInputReader<'_>, &DualConSettings) -> O,
) -> O {
    let mut reader = DualConInputReader::new(input_mesh, settings.scale);
    scan_convert(&mut reader, &settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample<'a>(
        co: &'a [[f32; 3]],
        corner_verts: &'a [u32],
        corner_tris: &'a [[u32; 3]],
    ) -> DualConInput<'a> {
        DualConInput {
            corner_verts,
            co,
            totco: co.len() as i32,
            corner_tris,
            tottri: corner_tris.len() as i32,
            min: [0.0, 0.0, 0.0],
            max: [2.0, 4.0, 6.0],
        }
    }

    #[test]
    fn bounds_cube_and_scale() {
        let co = [[0.0; 3]];
        let cv = [0u32];
        let tris = [[0u32, 0, 0]];
        let input = sample(&co, &cv, &tris);
        // maxsize 6; sequential update: min [-2,-1,0], max [3, 4.5, 6].
        let mut r = DualConInputReader::new(&input, 1.0);
        assert_eq!(r.bounds(), ([-2.0, -1.0, 0.0], [3.0, 4.5, 6.0], 6.0));
        assert_eq!(r.get_bounding_box(), ([-2.0, -1.0, 0.0], 6.0));
        // scale 0.5: min shifted by -3, size doubled.
        let r2 = DualConInputReader::new(&input, 0.5);
        assert_eq!(r2.bounds().0, [-5.0, -4.0, -3.0]);
        assert_eq!(r2.bounds().2, 12.0);
    }

    #[test]
    fn triangle_stream_skips_nan_and_indices() {
        let co = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [f32::NAN, 0.0, 0.0],
        ];
        let cv = [0u32, 1, 2, 3, 1, 2];
        let tris = [[3u32, 4, 5], [0, 1, 2]];
        let input = sample(&co, &cv, &tris);
        let mut r = DualConInputReader::new(&input, 1.0);
        assert_eq!(r.get_num_triangles(), 2);
        assert_eq!(r.get_num_vertices(), 4);
        // First triangle has a NaN vertex and is skipped.
        let t = r.get_next_triangle().unwrap();
        assert_eq!(t.vt[1], [1.0, 0.0, 0.0]);
        assert!(r.get_next_triangle().is_none());
        r.reset();
        assert_eq!(r.get_next_triangle_indices(), Some([3, 4, 5]));
        assert_eq!(r.get_next_triangle_indices(), Some([0, 1, 2]));
        assert_eq!(r.get_next_triangle_indices(), None);
        assert!(r.get_next_vertex().is_none());
    }

    #[test]
    fn dualcon_wiring() {
        let co = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let cv = [0u32, 1, 2];
        let tris = [[0u32, 1, 2]];
        let input = sample(&co, &cv, &tris);
        let settings = DualConSettings {
            flags: DUALCON_FLOOD_FILL,
            mode: DualConMode::SharpFeatures,
            threshold: 0.1,
            hermite_num: 1.0,
            scale: 1.0,
            depth: 8,
        };
        let count = dualcon(&input, settings, |reader, s| {
            assert_eq!(s.depth, 8);
            let mut n = 0;
            while reader.get_next_triangle().is_some() {
                n += 1;
            }
            n
        });
        assert_eq!(count, 1);
    }
}
