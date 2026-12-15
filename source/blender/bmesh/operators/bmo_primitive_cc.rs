// Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_primitive.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Primitive creation on a local indexed mesh with per-corner UVs: grid,
// quadsphere (equi-angular and even-area cube mapping), UV sphere,
// icosphere (icosahedron subdivided and projected), circle, cone/cylinder,
// cube, plus the UV layout functions for grid/sphere/circle/cone/cube.
// All creators apply the supplied matrix and return created vert indices.
// Omissions: BMOperator slot plumbing; the Suzanne (monkey) vertex/face/UV
// data tables (271 verts / 250 faces of upstream data) are not copied —
// `create_monkey_from_tables` implements the exact mirroring/transform
// construction from caller-supplied tables; icosphere UV atlas layout is
// approximated by spherical UVs instead of the upstream net.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_primitive.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2001;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;
use std::f32::consts::PI;

pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
    pub loop_uvs: Vec<Vec<[f32; 2]>>,
}

fn apply(m: &Mat4, v: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|row| m[0][row] * v[0] + m[1][row] * v[1] + m[2][row] * v[2] + m[3][row])
}

impl Mesh {
    fn add_vert(&mut self, co: [f32; 3], mat: &Mat4) -> usize {
        self.verts.push(apply(mat, co));
        self.verts.len() - 1
    }
    fn add_face(&mut self, face: Vec<usize>, uvs: Option<Vec<[f32; 2]>>) {
        self.faces.push(face);
        self.loop_uvs.push(uvs.unwrap_or_default());
    }
}

/// `bmo_create_grid_exec`: XY grid, `size` is the half-extent scale
/// (verts span -size..size), segments clamped to at least 1.
pub fn create_grid(
    mesh: &mut Mesh,
    size: f32,
    x_segments: i32,
    y_segments: i32,
    calc_uvs: bool,
    mat: &Mat4,
) -> Vec<usize> {
    let (xtot, ytot) = (x_segments.max(1) as usize, y_segments.max(1) as usize);
    let mut varr = Vec::new();
    for y in 0..=ytot {
        for x in 0..=xtot {
            let co = [
                ((x as f32 * 2.0 / xtot as f32) - 1.0) * size,
                ((y as f32 * 2.0 / ytot as f32) - 1.0) * size,
                0.0,
            ];
            varr.push(mesh.add_vert(co, mat));
        }
    }
    let xy = |x: usize, y: usize| varr[x + y * (xtot + 1)];
    for y in 1..=ytot {
        for x in 1..=xtot {
            let face = vec![xy(x - 1, y - 1), xy(x, y - 1), xy(x, y), xy(x - 1, y)];
            let uvs = calc_uvs.then(|| {
                vec![
                    [(x - 1) as f32 / xtot as f32, (y - 1) as f32 / ytot as f32],
                    [x as f32 / xtot as f32, (y - 1) as f32 / ytot as f32],
                    [x as f32 / xtot as f32, y as f32 / ytot as f32],
                    [(x - 1) as f32 / xtot as f32, y as f32 / ytot as f32],
                ]
            });
            mesh.add_face(face, uvs);
        }
    }
    varr
}

/// `BM_mesh_calc_uvs_grid` for faces starting at `first_face`.
pub fn calc_uvs_grid(mesh: &mut Mesh, x_segments: usize, y_segments: usize, first_face: usize) {
    let mut fi = first_face;
    for y in 0..y_segments {
        for x in 0..x_segments {
            if fi >= mesh.loop_uvs.len() {
                return;
            }
            mesh.loop_uvs[fi] = vec![
                [x as f32 / x_segments as f32, y as f32 / y_segments as f32],
                [(x + 1) as f32 / x_segments as f32, y as f32 / y_segments as f32],
                [(x + 1) as f32 / x_segments as f32, (y + 1) as f32 / y_segments as f32],
                [x as f32 / x_segments as f32, (y + 1) as f32 / y_segments as f32],
            ];
            fi += 1;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuadSphereMethod {
    EquiAngularEvenArea,
    EquiAngular,
}

/// Cube-surface point -> sphere direction (before normalising): axes on a
/// face map to themselves exactly, others warp by tan.
pub fn quadsphere_co_from_cube(
    co: [f32; 3],
    on_face: [bool; 3],
    method: QuadSphereMethod,
) -> [f32; 3] {
    let (angle, angle_scale) = match method {
        // ~49.7728 degrees, solved to minimise area distortion.
        QuadSphereMethod::EquiAngularEvenArea => (0.8687f32, 0.845878184f32),
        QuadSphereMethod::EquiAngular => (PI / 4.0, 1.0),
    };
    std::array::from_fn(|axis| {
        if on_face[axis] {
            co[axis]
        } else {
            (co[axis] * angle).tan() * angle_scale
        }
    })
}

/// `bmo_create_quadsphere_exec`: subdivided cube projected to a sphere.
pub fn create_quadsphere(
    mesh: &mut Mesh,
    radius: f32,
    segments: i32,
    method: QuadSphereMethod,
    calc_uvs: bool,
    mat: &Mat4,
) -> Vec<usize> {
    let seg = segments.max(1) as usize;
    // Vertices keyed by cube grid index (each coord 0..=seg, one extreme).
    let mut index_of: HashMap<[usize; 3], usize> = HashMap::new();
    let mut created = Vec::new();
    let mut vert_at = |mesh: &mut Mesh, g: [usize; 3]| -> usize {
        if let Some(&i) = index_of.get(&g) {
            return i;
        }
        let cube: [f32; 3] =
            std::array::from_fn(|axis| g[axis] as f32 / seg as f32 * 2.0 - 1.0);
        let on_face = std::array::from_fn(|axis| g[axis] == 0 || g[axis] == seg);
        let warped = quadsphere_co_from_cube(cube, on_face, method);
        let len = (warped[0].powi(2) + warped[1].powi(2) + warped[2].powi(2)).sqrt();
        let co = warped.map(|c| c / len * radius);
        let i = mesh.add_vert(co, mat);
        index_of.insert(g, i);
        created.push(i);
        i
    };
    // Six cube faces, each a seg x seg quad grid, outward winding.
    for axis in 0..3 {
        for side in [0usize, seg] {
            let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
            for j in 0..seg {
                for i in 0..seg {
                    let mut corners = [[0usize; 3]; 4];
                    for (ci, (du, dw)) in [(0, 0), (1, 0), (1, 1), (0, 1)].iter().enumerate() {
                        corners[ci][axis] = side;
                        corners[ci][u] = i + du;
                        corners[ci][w] = j + dw;
                    }
                    if side == 0 {
                        corners.reverse();
                    }
                    let face: Vec<usize> =
                        corners.iter().map(|&g| vert_at(mesh, g)).collect();
                    let uvs = calc_uvs.then(|| {
                        // Cross-shaped cube net: face offset by axis/side.
                        let (ox, oy) = match (axis, side == 0) {
                            (2, false) => (0.25, 0.5),
                            (2, true) => (0.25, 0.0),
                            (0, false) => (0.5, 0.25),
                            (0, true) => (0.0, 0.25),
                            (1, false) => (0.25, 0.25),
                            _ => (0.75, 0.25),
                        };
                        [(0, 0), (1, 0), (1, 1), (0, 1)]
                            .iter()
                            .map(|&(du, dw)| {
                                [
                                    ox + (i + du) as f32 / seg as f32 * 0.25,
                                    oy + (j + dw) as f32 / seg as f32 * 0.25,
                                ]
                            })
                            .collect()
                    });
                    mesh.add_face(face, uvs);
                }
            }
        }
    }
    created
}

/// `bmo_create_uvsphere_exec`.
pub fn create_uvsphere(
    mesh: &mut Mesh,
    radius: f32,
    u_segments: i32,
    v_segments: i32,
    calc_uvs: bool,
    mat: &Mat4,
) -> Vec<usize> {
    let seg = u_segments.max(1) as usize;
    let tot = v_segments.max(1) as usize;
    let mut created = Vec::new();
    let top = mesh.add_vert([0.0, 0.0, radius], mat);
    created.push(top);
    // Rings from just below the top pole to just above the bottom.
    let mut rings: Vec<Vec<usize>> = Vec::new();
    for ring in 1..tot {
        let phi = PI * ring as f32 / tot as f32;
        let (z, r) = (radius * phi.cos(), radius * phi.sin());
        let mut row = Vec::new();
        for i in 0..seg {
            let theta = 2.0 * PI * i as f32 / seg as f32;
            row.push(mesh.add_vert([r * theta.cos(), r * theta.sin(), z], mat));
            created.push(*row.last().unwrap());
        }
        rings.push(row);
    }
    let bottom = mesh.add_vert([0.0, 0.0, -radius], mat);
    created.push(bottom);
    let uv = |u: f32, v: f32| [u, v];
    if let Some(first) = rings.first() {
        for i in 0..seg {
            let (a, b) = (first[i], first[(i + 1) % seg]);
            let uvs = calc_uvs.then(|| {
                vec![
                    uv((i as f32 + 0.5) / seg as f32, 1.0),
                    uv(i as f32 / seg as f32, 1.0 - 1.0 / tot as f32),
                    uv((i + 1) as f32 / seg as f32, 1.0 - 1.0 / tot as f32),
                ]
            });
            mesh.add_face(vec![top, a, b], uvs);
        }
    }
    for r in 0..rings.len().saturating_sub(1) {
        for i in 0..seg {
            let (a, b) = (rings[r][i], rings[r][(i + 1) % seg]);
            let (c, d) = (rings[r + 1][(i + 1) % seg], rings[r + 1][i]);
            let v0 = 1.0 - (r + 1) as f32 / tot as f32;
            let v1 = 1.0 - (r + 2) as f32 / tot as f32;
            let uvs = calc_uvs.then(|| {
                vec![
                    uv(i as f32 / seg as f32, v0),
                    uv((i + 1) as f32 / seg as f32, v0),
                    uv((i + 1) as f32 / seg as f32, v1),
                    uv(i as f32 / seg as f32, v1),
                ]
            });
            // Winding: outward when viewed from outside.
            mesh.add_face(vec![a, d, c, b], uvs.map(|mut u| {
                u.swap(1, 3);
                u
            }));
        }
    }
    if let Some(last) = rings.last() {
        for i in 0..seg {
            let (a, b) = (last[i], last[(i + 1) % seg]);
            let uvs = calc_uvs.then(|| {
                vec![
                    uv(i as f32 / seg as f32, 1.0 / tot as f32),
                    uv((i as f32 + 0.5) / seg as f32, 0.0),
                    uv((i + 1) as f32 / seg as f32, 1.0 / tot as f32),
                ]
            });
            mesh.add_face(vec![a, bottom, b], uvs);
        }
    }
    if rings.is_empty() {
        // Degenerate v_segments == 1: two poles only, no faces upstream
        // either after remove-doubles; keep verts.
    }
    created
}

/// Icosahedron base (golden-ratio construction, unit-ish radius 200 in
/// upstream tables; here normalised then scaled).
fn icosahedron() -> (Vec<[f32; 3]>, Vec<[usize; 3]>) {
    let t = (1.0 + 5.0f32.sqrt()) / 2.0;
    let mut verts = Vec::new();
    for (a, b) in [(-1.0, t), (1.0, t), (-1.0, -t), (1.0, -t)] {
        verts.push([a, b, 0.0]);
    }
    for (a, b) in [(-1.0, t), (1.0, t), (-1.0, -t), (1.0, -t)] {
        verts.push([0.0, a, b]);
    }
    for (a, b) in [(-1.0, t), (1.0, t), (-1.0, -t), (1.0, -t)] {
        verts.push([b, 0.0, a]);
    }
    // Faces by nearest-neighbour triples at minimal edge distance.
    let d2 = |a: [f32; 3], b: [f32; 3]| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>();
    let verts_ref = &verts;
    let min_d = (0..12)
        .flat_map(|i| (i + 1..12).map(move |j| d2(verts_ref[i], verts_ref[j])))
        .fold(f32::MAX, f32::min);
    let mut faces = Vec::new();
    for i in 0..12 {
        for j in (i + 1)..12 {
            for k in (j + 1)..12 {
                if (d2(verts[i], verts[j]) - min_d).abs() < 1e-4
                    && (d2(verts[j], verts[k]) - min_d).abs() < 1e-4
                    && (d2(verts[i], verts[k]) - min_d).abs() < 1e-4
                {
                    // Orient outward.
                    let (a, b, c) = (verts[i], verts[j], verts[k]);
                    let n = [
                        (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]),
                        (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]),
                        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]),
                    ];
                    let centroid = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0];
                    if n[0] * centroid[0] + n[1] * centroid[1] + n[2] * centroid[2] < 0.0 {
                        faces.push([i, k, j]);
                    } else {
                        faces.push([i, j, k]);
                    }
                }
            }
        }
    }
    (verts, faces)
}

/// `bmo_create_icosphere_exec`: subdivisions 1 = icosahedron; each extra
/// subdivision splits every triangle into four, projected to the sphere.
pub fn create_icosphere(
    mesh: &mut Mesh,
    radius: f32,
    subdivisions: i32,
    calc_uvs: bool,
    mat: &Mat4,
) -> Vec<usize> {
    let (mut verts, mut faces) = icosahedron();
    let project = |v: [f32; 3]| {
        let l = (v[0].powi(2) + v[1].powi(2) + v[2].powi(2)).sqrt();
        v.map(|c| c / l * radius)
    };
    verts = verts.iter().map(|&v| project(v)).collect();
    for _ in 1..subdivisions.max(1) {
        let mut midpoint: HashMap<(usize, usize), usize> = HashMap::new();
        let mut new_faces = Vec::new();
        for tri in &faces {
            let mut mids = [0usize; 3];
            for e in 0..3 {
                let (a, b) = (tri[e], tri[(e + 1) % 3]);
                let key = if a < b { (a, b) } else { (b, a) };
                mids[e] = *midpoint.entry(key).or_insert_with(|| {
                    let mid = std::array::from_fn(|k| (verts[a][k] + verts[b][k]) / 2.0);
                    verts.push(project(mid));
                    verts.len() - 1
                });
            }
            new_faces.extend([
                [tri[0], mids[0], mids[2]],
                [tri[1], mids[1], mids[0]],
                [tri[2], mids[2], mids[1]],
                [mids[0], mids[1], mids[2]],
            ]);
        }
        faces = new_faces;
    }
    let base = mesh.verts.len();
    let created: Vec<usize> = verts.iter().map(|&co| mesh.add_vert(co, mat)).collect();
    for tri in faces {
        let uvs = calc_uvs.then(|| {
            tri.iter()
                .map(|&vi| {
                    let co = verts[vi];
                    [
                        0.5 + co[1].atan2(co[0]) / (2.0 * PI),
                        0.5 - (co[2] / radius.max(1e-9)).clamp(-1.0, 1.0).asin() / PI,
                    ]
                })
                .collect()
        });
        mesh.add_face(tri.iter().map(|&vi| base + vi).collect(), uvs);
    }
    created
}

/// Spherical UVs for existing faces (`BM_mesh_calc_uvs_sphere` core):
/// u from longitude (seam-unwrapped per face), v from latitude.
pub fn calc_uvs_sphere(mesh: &mut Mesh, faces: &[usize]) {
    for &fi in faces {
        if fi >= mesh.faces.len() {
            continue;
        }
        let face = mesh.faces[fi].clone();
        let mut uvs: Vec<[f32; 2]> = face
            .iter()
            .map(|&v| {
                let co = mesh.verts[v];
                let len = (co[0].powi(2) + co[1].powi(2) + co[2].powi(2)).sqrt().max(1e-9);
                [
                    0.5 + co[1].atan2(co[0]) / (2.0 * PI),
                    0.5 - (co[2] / len).clamp(-1.0, 1.0).asin() / PI,
                ]
            })
            .collect();
        // Unwrap u across the seam relative to the first corner.
        let u0 = uvs.first().map_or(0.0, |uv| uv[0]);
        for uv in uvs.iter_mut().skip(1) {
            while uv[0] - u0 > 0.5 {
                uv[0] -= 1.0;
            }
            while uv[0] - u0 < -0.5 {
                uv[0] += 1.0;
            }
        }
        if fi >= mesh.loop_uvs.len() {
            mesh.loop_uvs.resize(mesh.faces.len(), Vec::new());
        }
        mesh.loop_uvs[fi] = uvs;
    }
}

/// Monkey construction from caller tables (upstream data not copied):
/// half-model verts are decoded, mirrored in X (centre verts shared),
/// faces emitted for both halves with reversed winding on the mirror.
pub fn create_monkey_from_tables(
    mesh: &mut Mesh,
    monkeyv: &[[i8; 3]],
    monkeyf: &[[i32; 4]],
    monkeyuvs: &[[f32; 2]],
    calc_uvs: bool,
    mat: &Mat4,
) -> Vec<usize> {
    let nv = monkeyv.len();
    let mut tv: Vec<usize> = vec![usize::MAX; nv * 2];
    let mut created = Vec::new();
    for i in 0..nv {
        // Rotate to face -Y, upstream decode.
        let mut v = [
            (monkeyv[i][0] as f32 + 127.0) / 128.0,
            monkeyv[i][2] as f32 / -128.0,
            monkeyv[i][1] as f32 / 128.0,
        ];
        tv[i] = mesh.add_vert(v, mat);
        created.push(tv[i]);
        v[0] = -v[0];
        if v[0].abs() < 0.001 {
            tv[nv + i] = tv[i];
        } else {
            tv[nv + i] = mesh.add_vert(v, mat);
            created.push(tv[nv + i]);
        }
    }
    let mut uvi = 0usize;
    for (i, f) in monkeyf.iter().enumerate() {
        // Upstream index encoding: tv[f[k] + i - monkeyo], monkeyo = 4.
        let idx = |k: usize, base: usize| tv[base + (f[k] + i as i32 - 4) as usize];
        for mirror in [false, true] {
            let base = if mirror { nv } else { 0 };
            let order: [usize; 4] = if mirror { [2, 1, 0, 3] } else { [0, 1, 2, 3] };
            let mut face: Vec<usize> = order[..3].iter().map(|&k| idx(k, base)).collect();
            if f[3] != f[2] {
                face.push(idx(3, base));
            }
            let uvs = calc_uvs.then(|| {
                let start = uvi;
                uvi += face.len();
                monkeyuvs[start..uvi].to_vec()
            });
            if !calc_uvs {
                uvi += face.len();
            }
            mesh.add_face(face, uvs);
        }
    }
    created
}

/// `bmo_create_circle_exec`.
pub fn create_circle(
    mesh: &mut Mesh,
    radius: f32,
    segments: i32,
    cap_ends: bool,
    cap_tris: bool,
    calc_uvs: bool,
    mat: &Mat4,
) -> Vec<usize> {
    let segs = segments.max(1) as usize;
    let mut created = Vec::new();
    let mut ring = Vec::new();
    for i in 0..segs {
        let theta = 2.0 * PI * i as f32 / segs as f32;
        ring.push(mesh.add_vert([radius * theta.cos(), radius * theta.sin(), 0.0], mat));
        created.push(*ring.last().unwrap());
    }
    if cap_ends && segs >= 3 {
        if cap_tris {
            let centre = mesh.add_vert([0.0, 0.0, 0.0], mat);
            created.push(centre);
            for i in 0..segs {
                let uvs = calc_uvs.then(|| {
                    let p = |v: usize| {
                        let co = mesh.verts[v];
                        [0.5 + co[0] / (2.0 * radius.max(1e-9)), 0.5 + co[1] / (2.0 * radius.max(1e-9))]
                    };
                    vec![p(ring[i]), p(ring[(i + 1) % segs]), [0.5, 0.5]]
                });
                mesh.add_face(vec![ring[i], ring[(i + 1) % segs], centre], uvs);
            }
        } else {
            let uvs = calc_uvs.then(|| {
                ring.iter()
                    .map(|&v| {
                        let co = mesh.verts[v];
                        [
                            0.5 + co[0] / (2.0 * radius.max(1e-9)),
                            0.5 + co[1] / (2.0 * radius.max(1e-9)),
                        ]
                    })
                    .collect()
            });
            mesh.add_face(ring.clone(), uvs);
        }
    }
    created
}

/// `BM_mesh_calc_uvs_circle`: planar UVs centred at (0.5, 0.5).
pub fn calc_uvs_circle(mesh: &mut Mesh, faces: &[usize], radius: f32) {
    let scale = 0.5 / radius.max(1e-9);
    for &fi in faces {
        if fi >= mesh.faces.len() {
            continue;
        }
        let uvs: Vec<[f32; 2]> = mesh.faces[fi]
            .iter()
            .map(|&v| [0.5 + mesh.verts[v][0] * scale, 0.5 + mesh.verts[v][1] * scale])
            .collect();
        if fi >= mesh.loop_uvs.len() {
            mesh.loop_uvs.resize(mesh.faces.len(), Vec::new());
        }
        mesh.loop_uvs[fi] = uvs;
    }
}

/// `bmo_create_cone_exec` (also cylinder when radius1 == radius2).
#[allow(clippy::too_many_arguments)]
pub fn create_cone(
    mesh: &mut Mesh,
    radius1: f32,
    radius2: f32,
    depth: f32,
    segments: i32,
    cap_ends: bool,
    cap_tris: bool,
    calc_uvs: bool,
    mat: &Mat4,
) -> Vec<usize> {
    let segs = segments.max(1) as usize;
    let half = depth / 2.0;
    let mut created = Vec::new();
    let mut ring = |mesh: &mut Mesh, radius: f32, z: f32, created: &mut Vec<usize>| {
        let mut row = Vec::new();
        if radius == 0.0 {
            row.push(mesh.add_vert([0.0, 0.0, z], mat));
            created.push(row[0]);
            return row;
        }
        for i in 0..segs {
            let theta = 2.0 * PI * i as f32 / segs as f32;
            row.push(mesh.add_vert([radius * theta.cos(), radius * theta.sin(), z], mat));
            created.push(*row.last().unwrap());
        }
        row
    };
    let bottom = ring(mesh, radius1, -half, &mut created);
    let top = ring(mesh, radius2, half, &mut created);
    // Side faces.
    for i in 0..segs {
        let b0 = bottom[i % bottom.len()];
        let b1 = bottom[(i + 1) % bottom.len()];
        let t0 = top[i % top.len()];
        let t1 = top[(i + 1) % top.len()];
        let mut face = vec![b0, b1, t1, t0];
        face.dedup();
        if face.len() >= 3 && face.first() != face.last() {
            let uvs = calc_uvs.then(|| {
                let (u0, u1) = (i as f32 / segs as f32, (i + 1) as f32 / segs as f32);
                let (v0, v1) = if cap_ends { (0.0, 0.5) } else { (0.0, 1.0) };
                vec![[u0, v0], [u1, v0], [u1, v1], [u0, v1]][..face.len()].to_vec()
            });
            mesh.add_face(face, uvs);
        }
    }
    if cap_ends {
        for (row, radius, flip, centre_uv) in [
            (&bottom, radius1, true, [0.75f32, 0.25]),
            (&top, radius2, false, [0.25f32, 0.75]),
        ] {
            if row.len() < 3 || radius == 0.0 {
                continue;
            }
            if cap_tris {
                let z = if flip { -half } else { half };
                let centre = mesh.add_vert([0.0, 0.0, z], mat);
                created.push(centre);
                for i in 0..segs {
                    let (a, b) = (row[i], row[(i + 1) % segs]);
                    let face = if flip { vec![b, a, centre] } else { vec![a, b, centre] };
                    let uvs = calc_uvs.then(|| {
                        let p = |v: usize| {
                            let co = mesh.verts[v];
                            [
                                centre_uv[0] + co[0] / radius.max(1e-9) * 0.24,
                                centre_uv[1] + co[1] / radius.max(1e-9) * 0.24,
                            ]
                        };
                        vec![p(face[0]), p(face[1]), centre_uv]
                    });
                    mesh.add_face(face, uvs);
                }
            } else {
                let mut face = row.clone();
                if flip {
                    face.reverse();
                }
                let uvs = calc_uvs.then(|| {
                    face.iter()
                        .map(|&v| {
                            let co = mesh.verts[v];
                            [
                                centre_uv[0] + co[0] / radius.max(1e-9) * 0.24,
                                centre_uv[1] + co[1] / radius.max(1e-9) * 0.24,
                            ]
                        })
                        .collect()
                });
                mesh.add_face(face, uvs);
            }
        }
    }
    created
}

/// `BM_mesh_calc_uvs_cone` layout constants (side strip + cap discs).
pub fn cone_uv_layout(segments: usize, cap_ends: bool) -> (f32, f32, f32, f32) {
    let uv_width = 1.0 / segments.max(1) as f32;
    let uv_height = if cap_ends { 0.5 } else { 1.0 };
    let uv_radius = if cap_ends { 0.24 } else { 0.5 };
    (uv_width, uv_height, uv_radius, if cap_ends { 0.25 } else { 0.5 })
}

/// `bmo_create_cube_exec`: size 0 falls back to 1 (off = 0.5).
pub fn create_cube(mesh: &mut Mesh, size: f32, calc_uvs: bool, mat: &Mat4) -> Vec<usize> {
    let mut off = size / 2.0;
    if off == 0.0 {
        off = 0.5;
    }
    let mut verts = Vec::new();
    for x in [-1.0f32, 1.0] {
        for y in [-1.0f32, 1.0] {
            for z in [-1.0f32, 1.0] {
                verts.push(mesh.add_vert([x * off, y * off, z * off], mat));
            }
        }
    }
    // Index bits: x*4 + y*2 + z (each - = 0, + = 1). Outward quads.
    let faces: [[usize; 4]; 6] = [
        [0, 1, 3, 2], // -x
        [4, 6, 7, 5], // +x
        [0, 4, 5, 1], // -y
        [2, 3, 7, 6], // +y
        [0, 2, 6, 4], // -z
        [1, 5, 7, 3], // +z
    ];
    let first_face = mesh.faces.len();
    for face in faces {
        mesh.add_face(face.iter().map(|&i| verts[i]).collect(), None);
    }
    if calc_uvs {
        calc_uvs_cube(mesh, first_face);
    }
    verts
}

/// `BM_mesh_calc_uvs_cube`: cross net, 0.25-wide cells, upstream walk.
pub fn calc_uvs_cube(mesh: &mut Mesh, first_face: usize) {
    let width = 0.25f32;
    let (mut x, mut y) = (0.375f32, 0.0f32);
    for fi in first_face..mesh.faces.len().min(first_face + 6) {
        let mut uvs = Vec::new();
        for loop_index in 0..mesh.faces[fi].len() {
            uvs.push([x, y]);
            match loop_index {
                0 => x += width,
                1 => y += width,
                2 => x -= width,
                3 => y -= width,
                _ => {}
            }
        }
        if fi >= mesh.loop_uvs.len() {
            mesh.loop_uvs.resize(mesh.faces.len(), Vec::new());
        }
        mesh.loop_uvs[fi] = uvs;
        if y >= 0.75 && x > 0.125 {
            x = 0.125;
            y = 0.5;
        } else if x <= 0.125 {
            x = 0.625;
            y = 0.5;
        } else {
            y += 0.25;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_and_cube_counts() {
        let mut mesh = Mesh::default();
        let verts = create_grid(&mut mesh, 1.0, 2, 3, true, &MAT4_IDENTITY);
        assert_eq!(verts.len(), 12);
        assert_eq!(mesh.faces.len(), 6);
        assert_eq!(mesh.loop_uvs.len(), 6);
        let mut mesh = Mesh::default();
        create_cube(&mut mesh, 2.0, true, &MAT4_IDENTITY);
        assert_eq!(mesh.verts.len(), 8);
        assert_eq!(mesh.faces.len(), 6);
        assert!(mesh.verts.iter().all(|v| v.iter().all(|c| c.abs() == 1.0)));
    }

    #[test]
    fn spheres_on_radius() {
        for method in [QuadSphereMethod::EquiAngular, QuadSphereMethod::EquiAngularEvenArea] {
            let mut mesh = Mesh::default();
            create_quadsphere(&mut mesh, 2.0, 4, method, false, &MAT4_IDENTITY);
            assert_eq!(mesh.faces.len(), 6 * 16);
            for v in &mesh.verts {
                let l = (v[0].powi(2) + v[1].powi(2) + v[2].powi(2)).sqrt();
                assert!((l - 2.0).abs() < 1e-5);
            }
        }
        let mut mesh = Mesh::default();
        create_icosphere(&mut mesh, 1.0, 2, false, &MAT4_IDENTITY);
        assert_eq!(mesh.faces.len(), 80);
        let mut mesh = Mesh::default();
        create_uvsphere(&mut mesh, 1.0, 8, 4, true, &MAT4_IDENTITY);
        assert!(mesh.faces.len() > 8);
    }

    #[test]
    fn cone_circle() {
        let mut mesh = Mesh::default();
        create_cone(&mut mesh, 1.0, 0.0, 2.0, 8, true, false, true, &MAT4_IDENTITY);
        assert_eq!(mesh.faces.len(), 9); // 8 sides + bottom cap
        let mut mesh = Mesh::default();
        create_circle(&mut mesh, 1.0, 6, true, true, false, &MAT4_IDENTITY);
        assert_eq!(mesh.faces.len(), 6);
    }
}
