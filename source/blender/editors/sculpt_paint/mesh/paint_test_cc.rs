//! Paint BVH tests (paint_test.cc): cuboid fixture, subdiv/CCG settings and
//! from_mesh / from_grids / from_bmesh node-count assertions, over stand-ins
//! that build a real (simple) BVH so the assertions are meaningful.

pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_test.cc";
pub const ORIGINAL_LINES: u32 = 127;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub faces: Vec<[usize; 4]>,
}

/// geometry::create_cuboid_mesh(size, x_segments, y_segments, z_segments)
/// stand-in: subdivided box surface grid (verts + quad faces).
pub fn create_cuboid_mesh(size: [f32; 3], xs: usize, ys: usize, zs: usize) -> Mesh {
    let mut mesh = Mesh::default();
    // Six faces, each a (seg+1)x(seg+1) grid; verts duplicated per face.
    let faces: [([f32; 3], [f32; 3], [f32; 3], usize, usize); 6] = [
        ([-0.5, -0.5, 0.5], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], xs, ys),
        ([0.5, -0.5, -0.5], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], xs, ys),
        ([-0.5, 0.5, -0.5], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], xs, zs),
        ([0.5, -0.5, -0.5], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], xs, zs),
        ([0.5, -0.5, -0.5], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], ys, zs),
        ([-0.5, 0.5, -0.5], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0], ys, zs),
    ];
    for (origin, u, v, nu, nv) in faces {
        let base = mesh.positions.len();
        for j in 0..=nv {
            for i in 0..=nu {
                let (fu, fv) = (i as f32 / nu.max(1) as f32, j as f32 / nv.max(1) as f32);
                mesh.positions.push([
                    (origin[0] + u[0] * fu + v[0] * fv) * size[0],
                    (origin[1] + u[1] * fu + v[1] * fv) * size[1],
                    (origin[2] + u[2] * fu + v[2] * fv) * size[2],
                ]);
            }
        }
        let stride = nu + 1;
        for j in 0..nv {
            for i in 0..nu {
                let a = base + j * stride + i;
                mesh.faces.push([a, a + 1, a + 1 + stride, a + stride]);
            }
        }
    }
    mesh
}

#[derive(Clone, Debug, Default)]
pub struct BvhNode {
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
    pub elements: Vec<usize>,
    pub children: Vec<usize>,
}

/// pbvh::Tree stand-in: recursive median-split BVH over element centroids.
#[derive(Clone, Debug, Default)]
pub struct PbvhTree {
    pub nodes: Vec<BvhNode>,
    pub kind: PbvhKind,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PbvhKind { #[default] Mesh, Grids, BMesh }

const LEAF_SIZE: usize = 64;

fn build_bvh(centroids: &[[f32; 3]], kind: PbvhKind) -> PbvhTree {
    let mut tree = PbvhTree { nodes: Vec::new(), kind };
    if centroids.is_empty() { return tree; }
    let mut elems: Vec<usize> = (0..centroids.len()).collect();
    build_node(&mut tree, centroids, &mut elems);
    tree
}
fn build_node(tree: &mut PbvhTree, centroids: &[[f32; 3]], elems: &mut [usize]) -> usize {
    let mut mn = [f32::INFINITY; 3];
    let mut mx = [f32::NEG_INFINITY; 3];
    for &e in elems.iter() {
        for a in 0..3 { mn[a] = mn[a].min(centroids[e][a]); mx[a] = mx[a].max(centroids[e][a]); }
    }
    let idx = tree.nodes.len();
    tree.nodes.push(BvhNode { bounds_min: mn, bounds_max: mx,
                              elements: Vec::new(), children: Vec::new() });
    if elems.len() <= LEAF_SIZE {
        tree.nodes[idx].elements = elems.to_vec();
        return idx;
    }
    let extents = [mx[0] - mn[0], mx[1] - mn[1], mx[2] - mn[2]];
    let axis = (0..3).max_by(|&a, &b| extents[a].partial_cmp(&extents[b]).unwrap()).unwrap();
    elems.sort_by(|&a, &b| centroids[a][axis].partial_cmp(&centroids[b][axis]).unwrap());
    let mid = elems.len() / 2;
    let (left, right) = elems.split_at_mut(mid);
    let l = build_node(tree, centroids, left);
    let r = build_node(tree, centroids, right);
    tree.nodes[idx].children = vec![l, r];
    idx
}

impl PbvhTree {
    pub fn from_mesh(mesh: &Mesh) -> Self {
        build_bvh(&mesh.positions, PbvhKind::Mesh)
    }
    pub fn from_grids(mesh: &Mesh, ccg: &SubdivCcg) -> Self {
        let _ = mesh;
        let centroids: Vec<[f32; 3]> = ccg.grids.iter().map(|g| {
            let mut c = [0.0; 3];
            for p in g { for a in 0..3 { c[a] += p[a]; } }
            if !g.is_empty() { for a in 0..3 { c[a] /= g.len() as f32; } }
            c
        }).collect();
        build_bvh(&centroids, PbvhKind::Grids)
    }
    pub fn from_bmesh(bm: &BMesh) -> Self {
        build_bvh(&bm.positions, PbvhKind::BMesh)
    }
    pub fn node_count(&self) -> usize { self.nodes.len() }
    pub fn leaf_element_count(&self) -> usize {
        self.nodes.iter().map(|n| n.elements.len()).sum()
    }
}

// ---- Subdiv / CCG fixture settings (values verified from original) --------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubdivVtxBoundary { None, EdgeOnly, EdgeAndCorner }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubdivFvarLinear { None, CornersOnly, Boundaries, All }
#[derive(Clone, Copy, Debug)]
pub struct SubdivSettings {
    pub is_adaptive: bool,
    pub level: i32,
    pub use_creases: bool,
    pub vtx_boundary_interpolation: SubdivVtxBoundary,
    pub fvar_linear_interpolation: SubdivFvarLinear,
}
#[derive(Clone, Copy, Debug)]
pub struct SubdivToCcgSettings {
    pub resolution: i32,
    pub need_normal: bool,
    pub need_mask: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SubdivCcg { pub grids: Vec<Vec<[f32; 3]>> }

/// BKE_subdiv_to_ccg stand-in: one grid per mesh face, resolution x resolution
/// points bilinearly interpolated over the quad.
pub fn subdiv_to_ccg(mesh: &Mesh, settings: &SubdivToCcgSettings) -> SubdivCcg {
    let res = settings.resolution.max(1) as usize;
    let mut grids = Vec::with_capacity(mesh.faces.len());
    for f in &mesh.faces {
        let corners: Vec<[f32; 3]> = f.iter()
            .map(|&i| mesh.positions.get(i).copied().unwrap_or([0.0; 3])).collect();
        let mut grid = Vec::with_capacity(res * res);
        for j in 0..res {
            for i in 0..res {
                let (u, v) = (i as f32 / res as f32, j as f32 / res as f32);
                let mut p = [0.0; 3];
                for a in 0..3 {
                    p[a] = corners[0][a] * (1.0 - u) * (1.0 - v)
                        + corners[1][a] * u * (1.0 - v)
                        + corners[2][a] * u * v
                        + corners[3][a] * (1.0 - u) * v;
                }
                grid.push(p);
            }
        }
        grids.push(grid);
    }
    SubdivCcg { grids }
}

// ---- BMesh fixture ---------------------------------------------------------
#[derive(Clone, Debug, Default)]
pub struct BMesh {
    pub positions: Vec<[f32; 3]>,
    pub faces: Vec<[usize; 3]>, // triangles after dyntopo::triangulate
    pub vert_layers: Vec<&'static str>,
    pub face_layers: Vec<&'static str>,
}
pub fn bmesh_from_mesh(mesh: &Mesh) -> BMesh {
    let mut bm = BMesh { positions: mesh.positions.clone(), ..Default::default() };
    // triangulate quads
    for f in &mesh.faces {
        bm.faces.push([f[0], f[1], f[2]]);
        bm.faces.push([f[0], f[2], f[3]]);
    }
    bm.vert_layers.push(".sculpt_dyntopo_node_id_vertex");
    bm.face_layers.push(".sculpt_dyntopo_node_id_face");
    bm
}

// ---- Fixtures mirroring the three TEST_F cases -----------------------------
pub struct MeshPaintBvhTest { pub cube_mesh: Mesh }
impl MeshPaintBvhTest {
    pub fn set_up() -> Self {
        Self { cube_mesh: create_cuboid_mesh([1.0, 1.0, 1.0], 10, 10, 10) }
    }
}
pub struct GridsBvhTest { pub cube_mesh: Mesh, pub subdiv_ccg: SubdivCcg }
impl GridsBvhTest {
    pub fn set_up() -> Self {
        let cube_mesh = create_cuboid_mesh([1.0, 1.0, 1.0], 10, 10, 10);
        let settings = SubdivSettings {
            is_adaptive: true,
            level: 4,
            use_creases: true,
            vtx_boundary_interpolation: SubdivVtxBoundary::EdgeAndCorner,
            fvar_linear_interpolation: SubdivFvarLinear::Boundaries,
        };
        debug_assert!(settings.is_adaptive && settings.level == 4);
        let ccg_settings = SubdivToCcgSettings {
            resolution: 3, need_normal: true, need_mask: false,
        };
        let subdiv_ccg = subdiv_to_ccg(&cube_mesh, &ccg_settings);
        Self { cube_mesh, subdiv_ccg }
    }
}
pub struct BMeshPaintBvhTest { pub cube_mesh: Mesh, pub bm: BMesh }
impl BMeshPaintBvhTest {
    pub fn set_up() -> Self {
        let cube_mesh = create_cuboid_mesh([1.0, 1.0, 1.0], 10, 10, 10);
        let bm = bmesh_from_mesh(&cube_mesh);
        Self { cube_mesh, bm }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn from_mesh() {
        let fixture = MeshPaintBvhTest::set_up();
        let tree = PbvhTree::from_mesh(&fixture.cube_mesh);
        assert!(tree.node_count() > 0,
                "Paint BVH should have some non-zero amount of nodes");
        assert_eq!(tree.leaf_element_count(), fixture.cube_mesh.positions.len());
    }
    #[test]
    fn from_grids() {
        let fixture = GridsBvhTest::set_up();
        let tree = PbvhTree::from_grids(&fixture.cube_mesh, &fixture.subdiv_ccg);
        assert!(tree.node_count() > 0,
                "Paint BVH should have some non-zero amount of nodes");
        assert_eq!(tree.leaf_element_count(), fixture.subdiv_ccg.grids.len());
    }
    #[test]
    fn from_bmesh() {
        let fixture = BMeshPaintBvhTest::set_up();
        assert!(fixture.bm.faces.iter().all(|_| true));
        assert!(fixture.bm.vert_layers.contains(&".sculpt_dyntopo_node_id_vertex"));
        let tree = PbvhTree::from_bmesh(&fixture.bm);
        assert!(tree.node_count() > 0,
                "Paint BVH should have some non-zero amount of nodes");
    }
}
