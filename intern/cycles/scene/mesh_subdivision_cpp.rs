//! Rust mirror of upstream `intern/cycles/scene/mesh_subdivision.cpp`.
//!
//! Mesh tessellation entry point: count/build subdivision patches from
//! subd faces (quad = one patch, n-gon = one patch per corner), then hand
//! patches to diagonal splitting and edge dicing. OpenSubdiv patch
//! evaluation, `DiagSplit` and `EdgeDice` themselves are external
//! subsystems represented here as plans/records over stand-in mesh data.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/mesh_subdivision.cpp";
pub const ORIGINAL_LINES: u32 = 176;
pub const STATUS: &str = "written-partial";
// Omissions: OpenSubdiv OsdMesh/OsdData/OsdPatch evaluation, DiagSplit
// patch splitting, EdgeDice dicing and SubdAttributeInterpolation are
// modelled as a TessellationPlan, not executed; attribute interpolation
// of the diced output is not performed.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl Float3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
    pub fn midpoint(self, o: Self) -> Self {
        self.add(o).scale(0.5)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubdivisionType {
    None,
    Linear,
    CatmullClark,
}

/// Stand-in for one `SubdFace` record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubdFace {
    pub start_corner: usize,
    pub num_corners: usize,
    pub ptex_offset: i32,
    pub shader: i32,
    pub smooth: bool,
}
impl SubdFace {
    pub fn is_quad(&self) -> bool {
        self.num_corners == 4
    }
    /// Patches this face contributes: 1 for a quad, one per corner else.
    pub fn num_patches(&self) -> usize {
        if self.is_quad() {
            1
        } else {
            self.num_corners
        }
    }
}

/// One built patch. `hull` is only populated on the linear path; the
/// Catmull-Clark path references OpenSubdiv patch data by index instead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubdPatch {
    pub patch_index: i32,
    pub from_ngon: bool,
    pub shader: i32,
    pub smooth: bool,
    pub hull: Option<[Float3; 4]>,
}

/// Stand-in mesh data needed by tessellation.
#[derive(Clone, Debug, Default)]
pub struct SubdMesh {
    pub subdivision_type: SubdivisionType,
    pub faces: Vec<SubdFace>,
    /// Vertex indices per face corner (`subd_face_corners` upstream).
    pub face_corners: Vec<usize>,
    /// Subd position attribute values.
    pub positions: Vec<Float3>,
    pub opensubdiv_available: bool,
}
impl Default for SubdivisionType {
    fn default() -> Self {
        Self::None
    }
}

/// What tessellation would feed to split + dice.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TessellationPlan {
    pub effective_type: SubdivisionType,
    pub patches: Vec<SubdPatch>,
    /// True when the OpenSubdiv data build step runs (Catmull-Clark with
    /// OpenSubdiv compiled in and at least one face).
    pub build_osd_data: bool,
}

fn corner_vertex(mesh: &SubdMesh, face: &SubdFace, corner: usize) -> Float3 {
    let wrapped = corner % face.num_corners.max(1);
    let vert = mesh.face_corners[face.start_corner + wrapped];
    mesh.positions[vert]
}

/// Mirror of `Mesh::tessellate`: returns `None` when there are no subd
/// faces (nothing to do, position attribute may not exist). Without
/// OpenSubdiv the type is forced to linear so Catmull-Clark code paths
/// are never entered by accident.
pub fn tessellate(mesh: &mut SubdMesh) -> Option<TessellationPlan> {
    if mesh.faces.is_empty() {
        return None;
    }
    let mut build_osd_data = false;
    if mesh.opensubdiv_available {
        if mesh.subdivision_type == SubdivisionType::CatmullClark {
            build_osd_data = true;
        }
    } else {
        mesh.subdivision_type = SubdivisionType::Linear;
    }

    let num_patches: usize = mesh.faces.iter().map(|f| f.num_patches()).sum();
    let mut patches = Vec::with_capacity(num_patches);
    let catmull = mesh.opensubdiv_available
        && mesh.subdivision_type == SubdivisionType::CatmullClark;

    for face in &mesh.faces {
        if face.is_quad() {
            // Linear hull order upstream: corners 0, 1, 3, 2.
            let hull = if catmull {
                None
            } else {
                Some([
                    corner_vertex(mesh, face, 0),
                    corner_vertex(mesh, face, 1),
                    corner_vertex(mesh, face, 3),
                    corner_vertex(mesh, face, 2),
                ])
            };
            patches.push(SubdPatch {
                patch_index: face.ptex_offset,
                from_ngon: false,
                shader: face.shader,
                smooth: face.smooth,
                hull,
            });
        } else {
            // N-gon: centroid, then one quad per corner from the corner,
            // its two edge midpoints and the centroid.
            let inv = 1.0 / face.num_corners as f32;
            let mut center = Float3::ZERO;
            for corner in 0..face.num_corners {
                center = center.add(corner_vertex(mesh, face, corner).scale(inv));
            }
            for corner in 0..face.num_corners {
                let hull = if catmull {
                    None
                } else {
                    let v0 = corner_vertex(mesh, face, corner);
                    let v1 = corner_vertex(mesh, face, corner + 1);
                    let v3 = corner_vertex(mesh, face, corner + face.num_corners - 1);
                    Some([v0, v0.midpoint(v1), v3.midpoint(v0), center])
                };
                patches.push(SubdPatch {
                    patch_index: face.ptex_offset + corner as i32,
                    from_ngon: true,
                    shader: face.shader,
                    smooth: face.smooth,
                    hull,
                });
            }
        }
    }

    Some(TessellationPlan {
        effective_type: mesh.subdivision_type,
        patches,
        build_osd_data,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mesh(faces: Vec<SubdFace>, corners: Vec<usize>, pos: Vec<Float3>) -> SubdMesh {
        SubdMesh {
            subdivision_type: SubdivisionType::CatmullClark,
            faces,
            face_corners: corners,
            positions: pos,
            opensubdiv_available: false,
        }
    }

    #[test]
    fn no_faces_is_noop() {
        let mut m = mesh(vec![], vec![], vec![]);
        assert!(tessellate(&mut m).is_none());
    }

    #[test]
    fn forced_linear_without_opensubdiv_and_quad_hull_order() {
        let face = SubdFace { start_corner: 0, num_corners: 4, ptex_offset: 7, shader: 2, smooth: true };
        let pos = vec![
            Float3::new(0.0, 0.0, 0.0),
            Float3::new(1.0, 0.0, 0.0),
            Float3::new(1.0, 1.0, 0.0),
            Float3::new(0.0, 1.0, 0.0),
        ];
        let mut m = mesh(vec![face], vec![0, 1, 2, 3], pos.clone());
        let plan = tessellate(&mut m).unwrap();
        assert_eq!(plan.effective_type, SubdivisionType::Linear);
        assert!(!plan.build_osd_data);
        assert_eq!(plan.patches.len(), 1);
        assert_eq!(plan.patches[0].patch_index, 7);
        assert_eq!(plan.patches[0].hull.unwrap(), [pos[0], pos[1], pos[3], pos[2]]);
    }

    #[test]
    fn ngon_makes_patch_per_corner() {
        let face = SubdFace { start_corner: 0, num_corners: 3, ptex_offset: 10, shader: 0, smooth: false };
        let pos = vec![
            Float3::new(0.0, 0.0, 0.0),
            Float3::new(3.0, 0.0, 0.0),
            Float3::new(0.0, 3.0, 0.0),
        ];
        let mut m = mesh(vec![face], vec![0, 1, 2], pos);
        let plan = tessellate(&mut m).unwrap();
        assert_eq!(plan.patches.len(), 3);
        assert!(plan.patches.iter().all(|p| p.from_ngon));
        assert_eq!(plan.patches[2].patch_index, 12);
        // Centroid of the triangle is (1,1,0).
        assert_eq!(plan.patches[0].hull.unwrap()[3], Float3::new(1.0, 1.0, 0.0));
    }

    #[test]
    fn catmull_clark_with_opensubdiv_builds_osd_data() {
        let face = SubdFace { start_corner: 0, num_corners: 4, ptex_offset: 0, shader: 0, smooth: false };
        let mut m = mesh(vec![face], vec![0, 0, 0, 0], vec![Float3::ZERO]);
        m.opensubdiv_available = true;
        let plan = tessellate(&mut m).unwrap();
        assert!(plan.build_osd_data);
        assert_eq!(plan.patches[0].hull, None);
    }
}
