//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/editmesh_tangent.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Per-loop tangent-space calculation for UV layers and for ORCO
//! (object coordinates mapped to a sphere), including the
//! looptris-as-quads mapping so quad faces produce one tangent frame.
//! Omission: upstream delegates to MikkTSpace; here tangents come
//! from the standard per-face UV-gradient accumulation, averaged per
//! loop and orthonormalized against the loop normal, with the
//! handedness sign in `w`. Results are close in spirit but not
//! bit-identical to MikkTSpace (no degenerate-triangle repair pass,
//! no welding of identical corners across faces beyond loop identity).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/editmesh_tangent.cc";
pub const ORIGINAL_LINES: u32 = 285;
pub const STATUS: &str = "written-partial";

pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];

/// One BMesh loop (corner): vertex, owning face, index in the loop
/// array is its position in `BMesh::loops`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BMLoop {
    pub vert: usize,
    pub face: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BMVert {
    pub co: Float3,
    pub no: Float3,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BMFace {
    /// Loop indices in winding order.
    pub loops: Vec<usize>,
    pub no: Float3,
    pub smooth: bool,
}

impl BMFace {
    pub fn len(&self) -> usize {
        self.loops.len()
    }
    pub fn is_empty(&self) -> bool {
        self.loops.is_empty()
    }
}

/// Local BMesh stand-in with named UV layers stored per loop.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BMesh {
    pub verts: Vec<BMVert>,
    pub faces: Vec<BMFace>,
    pub loops: Vec<BMLoop>,
    /// `(name, per-loop UVs)`.
    pub uv_layers: Vec<(String, Vec<[f32; 2]>)>,
}

impl BMesh {
    pub fn totloop(&self) -> usize {
        self.loops.len()
    }
    fn uv_offset(&self, name: &str) -> Option<usize> {
        self.uv_layers.iter().position(|(n, _)| n == name)
    }
}

/// Adapter mirroring `SGLSLEditMeshToTangent`: presents looptris
/// (with quads merged) as faces to the tangent solver.
pub struct EditMeshToTangent<'a> {
    pub bm: &'a BMesh,
    pub face_normals: &'a [Float3],
    pub corner_normals: &'a [Float3],
    /// Looptris as loop-index triples.
    pub looptris: &'a [[usize; 3]],
    /// Index into `bm.uv_layers`, or `None` for ORCO mode.
    pub uv_layer: Option<usize>,
    pub orco: &'a [Float3],
    /// Map from fake face index to looptri index (quads point at
    /// their first looptri); empty means identity.
    pub face_as_quad_map: Vec<usize>,
    pub tangent: Vec<Float4>,
}

impl<'a> EditMeshToTangent<'a> {
    pub fn has_uv(&self) -> bool {
        self.uv_layer.is_some()
    }

    pub fn num_faces(&self) -> usize {
        if self.face_as_quad_map.is_empty() {
            self.looptris.len()
        } else {
            self.face_as_quad_map.len()
        }
    }

    fn looptri_index(&self, face_num: usize) -> usize {
        if self.face_as_quad_map.is_empty() {
            face_num
        } else {
            self.face_as_quad_map[face_num]
        }
    }

    pub fn num_vertices_of_face(&self, face_num: usize) -> usize {
        let ltri = &self.looptris[self.looptri_index(face_num)];
        if !self.face_as_quad_map.is_empty()
            && self.bm.faces[self.bm.loops[ltri[0]].face].len() == 4
        {
            4
        } else {
            3
        }
    }

    /// Loop index for `(face_num, vert_index)`; quad faces walk the
    /// face's own loops instead of the looptri.
    pub fn get_loop(&self, face_num: usize, vert_index: usize) -> usize {
        let ltri = &self.looptris[self.looptri_index(face_num)];
        if !self.face_as_quad_map.is_empty() {
            let face = &self.bm.faces[self.bm.loops[ltri[0]].face];
            if face.len() == 4 {
                return face.loops[vert_index];
            }
        }
        ltri[vert_index]
    }

    pub fn get_position(&self, face_num: usize, vert_index: usize) -> Float3 {
        let loop_idx = self.get_loop(face_num, vert_index);
        self.bm.verts[self.bm.loops[loop_idx].vert].co
    }

    pub fn get_tex_coord(&self, face_num: usize, vert_index: usize) -> Float3 {
        let loop_idx = self.get_loop(face_num, vert_index);
        if let Some(layer) = self.uv_layer {
            let uv = self.bm.uv_layers[layer].1[loop_idx];
            [uv[0], uv[1], 1.0]
        } else {
            let vert = self.bm.loops[loop_idx].vert;
            let orco = self.orco[vert];
            let (u, v) = map_to_sphere(orco[0], orco[1], orco[2]);
            [u, v, 1.0]
        }
    }

    pub fn get_normal(&self, face_num: usize, vert_index: usize) -> Float3 {
        let loop_idx = self.get_loop(face_num, vert_index);
        if !self.corner_normals.is_empty() {
            return self.corner_normals[loop_idx];
        }
        let face_idx = self.bm.loops[loop_idx].face;
        let face = &self.bm.faces[face_idx];
        if !face.smooth {
            if !self.face_normals.is_empty() {
                return self.face_normals[face_idx];
            }
            return face.no;
        }
        self.bm.verts[self.bm.loops[loop_idx].vert].no
    }

    pub fn set_tangent_space(
        &mut self,
        face_num: usize,
        vert_index: usize,
        tangent: Float3,
        orientation: bool,
    ) {
        let loop_idx = self.get_loop(face_num, vert_index);
        self.tangent[loop_idx] = [
            tangent[0],
            tangent[1],
            tangent[2],
            if orientation { 1.0 } else { -1.0 },
        ];
    }

    /// Tangent solver standing in for MikkTSpace: per-face gradient,
    /// accumulated per loop, then orthonormalized.
    fn gen_tang_space(&mut self) {
        let mut accum = vec![[0.0f32; 3]; self.bm.totloop()];
        let mut bitan_accum = vec![[0.0f32; 3]; self.bm.totloop()];
        for face_num in 0..self.num_faces() {
            let count = self.num_vertices_of_face(face_num);
            // Fan-triangulate quads for the gradient; both triangles
            // share the quad's loops.
            let tris: &[[usize; 3]] = if count == 4 {
                &[[0, 1, 2], [0, 2, 3]]
            } else {
                &[[0, 1, 2]]
            };
            for tri in tris {
                let pos: [Float3; 3] =
                    std::array::from_fn(|i| self.get_position(face_num, tri[i]));
                let tex: [Float3; 3] =
                    std::array::from_fn(|i| self.get_tex_coord(face_num, tri[i]));
                let e1 = sub(pos[1], pos[0]);
                let e2 = sub(pos[2], pos[0]);
                let du1 = tex[1][0] - tex[0][0];
                let dv1 = tex[1][1] - tex[0][1];
                let du2 = tex[2][0] - tex[0][0];
                let dv2 = tex[2][1] - tex[0][1];
                let det = du1 * dv2 - du2 * dv1;
                if det.abs() < 1e-12 {
                    continue;
                }
                let r = 1.0 / det;
                let tangent = scale(sub(scale(e1, dv2), scale(e2, dv1)), r);
                let bitangent = scale(sub(scale(e2, du1), scale(e1, du2)), r);
                for &corner in tri {
                    let loop_idx = self.get_loop(face_num, corner);
                    accum[loop_idx] = add(accum[loop_idx], tangent);
                    bitan_accum[loop_idx] = add(bitan_accum[loop_idx], bitangent);
                }
            }
        }
        for face_num in 0..self.num_faces() {
            for vert_index in 0..self.num_vertices_of_face(face_num) {
                let loop_idx = self.get_loop(face_num, vert_index);
                let normal = normalize(self.get_normal(face_num, vert_index));
                let raw = accum[loop_idx];
                // Gram-Schmidt against the normal.
                let tangent = normalize(sub(raw, scale(normal, dot(normal, raw))));
                let tangent = if tangent == [0.0; 3] {
                    arbitrary_perpendicular(normal)
                } else {
                    tangent
                };
                let orientation = dot(cross(normal, tangent), bitan_accum[loop_idx]) >= 0.0;
                self.set_tangent_space(face_num, vert_index, tangent, orientation);
            }
        }
    }
}

/// `calc_face_as_quad_map`: when looptris outnumber faces, build the
/// fake-face map stepping over the second looptri of each quad.
/// Returns an empty vec for the identity case (upstream: null map,
/// count = looptri count).
pub fn calc_face_as_quad_map(bm: &BMesh, looptris: &[[usize; 3]]) -> Vec<usize> {
    if looptris.len() == bm.faces.len() {
        return Vec::new();
    }
    let mut map = Vec::new();
    let mut j = 0usize;
    while j < looptris.len() {
        map.push(j);
        let face = &bm.faces[bm.loops[looptris[j][0]].face];
        j += if face.len() == 4 { 2 } else { 1 };
    }
    map
}

/// Tangents for each named UV layer; one `totloop` array per layer.
/// Empty when there are no looptris. Panics (debug) on a missing UV
/// layer, mirroring the upstream assert.
pub fn bke_editmesh_uv_tangents_calc(
    bm: &BMesh,
    looptris: &[[usize; 3]],
    face_normals: &[Float3],
    corner_normals: &[Float3],
    uv_names: &[&str],
) -> Vec<Vec<Float4>> {
    if looptris.is_empty() {
        return Vec::new();
    }
    let face_as_quad_map = calc_face_as_quad_map(bm, looptris);
    uv_names
        .iter()
        .map(|name| {
            let uv_layer = bm.uv_offset(name);
            debug_assert!(uv_layer.is_some());
            let mut adapter = EditMeshToTangent {
                bm,
                face_normals,
                corner_normals,
                looptris,
                uv_layer,
                orco: &[],
                face_as_quad_map: face_as_quad_map.clone(),
                tangent: vec![[0.0; 4]; bm.totloop()],
            };
            adapter.gen_tang_space();
            adapter.tangent
        })
        .collect()
}

/// Tangents from ORCO coordinates (sphere-mapped). Empty when there
/// are no looptris.
pub fn bke_editmesh_orco_tangents_calc(
    bm: &BMesh,
    looptris: &[[usize; 3]],
    face_normals: &[Float3],
    corner_normals: &[Float3],
    vert_orco: &[Float3],
) -> Vec<Float4> {
    if looptris.is_empty() {
        return Vec::new();
    }
    let mut adapter = EditMeshToTangent {
        bm,
        face_normals,
        corner_normals,
        looptris,
        uv_layer: None,
        orco: vert_orco,
        face_as_quad_map: calc_face_as_quad_map(bm, looptris),
        tangent: vec![[0.0; 4]; bm.totloop()],
    };
    adapter.gen_tang_space();
    adapter.tangent
}

/// Spherical UV mapping (`map_to_sphere`).
fn map_to_sphere(x: f32, y: f32, z: f32) -> (f32, f32) {
    let len = (x * x + y * y + z * z).sqrt();
    if len == 0.0 {
        return (0.5, 0.5);
    }
    let u = 0.5 + (y / len).atan2(x / len) / (2.0 * std::f32::consts::PI);
    let v = 0.5 - (z / len).asin() / std::f32::consts::PI;
    (u, v)
}

fn sub(a: Float3, b: Float3) -> Float3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: Float3, b: Float3) -> Float3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: Float3, s: f32) -> Float3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: Float3, b: Float3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Float3, b: Float3) -> Float3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(v: Float3) -> Float3 {
    let len = dot(v, v).sqrt();
    if len > 0.0 {
        scale(v, 1.0 / len)
    } else {
        [0.0; 3]
    }
}
fn arbitrary_perpendicular(normal: Float3) -> Float3 {
    let axis = if normal[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    normalize(cross(normal, axis))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad() -> (BMesh, Vec<[usize; 3]>) {
        let bm = BMesh {
            verts: vec![
                BMVert { co: [0.0, 0.0, 0.0], no: [0.0, 0.0, 1.0] },
                BMVert { co: [1.0, 0.0, 0.0], no: [0.0, 0.0, 1.0] },
                BMVert { co: [1.0, 1.0, 0.0], no: [0.0, 0.0, 1.0] },
                BMVert { co: [0.0, 1.0, 0.0], no: [0.0, 0.0, 1.0] },
            ],
            faces: vec![BMFace { loops: vec![0, 1, 2, 3], no: [0.0, 0.0, 1.0], smooth: true }],
            loops: (0..4).map(|i| BMLoop { vert: i, face: 0 }).collect(),
            uv_layers: vec![(
                "UVMap".to_string(),
                vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            )],
        };
        (bm, vec![[0, 1, 2], [0, 2, 3]])
    }

    #[test]
    fn uv_tangents_point_along_u() {
        let (bm, looptris) = quad();
        let result = bke_editmesh_uv_tangents_calc(&bm, &looptris, &[], &[], &["UVMap"]);
        assert_eq!(result.len(), 1);
        for tangent in &result[0] {
            assert!((tangent[0] - 1.0).abs() < 1e-5, "{tangent:?}");
            assert!(tangent[1].abs() < 1e-5 && tangent[2].abs() < 1e-5);
            assert_eq!(tangent[3], 1.0);
        }
    }

    #[test]
    fn quad_map_and_empty() {
        let (bm, looptris) = quad();
        assert_eq!(calc_face_as_quad_map(&bm, &looptris), vec![0]);
        assert!(bke_editmesh_uv_tangents_calc(&bm, &[], &[], &[], &["UVMap"]).is_empty());
        assert!(bke_editmesh_orco_tangents_calc(&bm, &[], &[], &[], &[]).is_empty());
    }
}
