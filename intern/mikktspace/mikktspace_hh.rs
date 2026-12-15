//! MikkTSpace tangent-space generation.
//!
//! Own-word Rust mirror of `intern/mikktspace/mikktspace.hh`
//! (SPDX: Apache-2.0; 2011 Morten S. Mikkelsen, 2022 Blender
//! Authors) — the common standard for tangent space used by baking
//! tools to produce normal maps (mikktspace.com).
//!
//! Self-contained: local stand-ins for `mikk_float3.hh`,
//! `mikk_util.hh` and `mikk_atomic_hash_set.hh` are included below
//! until module wiring exists. The mesh is a trait object by
//! generics; the generator owns it (C++ holds a reference) and
//! hands it back via [`Mikktspace::into_mesh`].

use std::collections::HashMap;
use std::ops::{Add, Mul, Sub};
use std::sync::atomic::{AtomicU32, Ordering};

pub const ORIGINAL_PATH: &str = "intern/mikktspace/mikktspace.hh";
pub const ORIGINAL_LINES: u32 = 848;
pub const STATUS: &str = "written-partial: TBB parallel execution replaced by sequential run_parallel (thread-count threshold and atomic accumulation paths preserved, results identical up to accumulation order)";

pub const UNSET_ENTRY: u32 = 0xffff_ffff;

// ---------------------------------------------------------------------
// Stand-ins for mikk_float3.hh / mikk_util.hh / mikk_atomic_hash_set.hh
// ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Float3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub const fn splat(v: f32) -> Self {
        Self::new(v, v, v)
    }
    pub fn length_squared(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }
    pub fn normalize(self) -> Self {
        let len = self.length();
        if len != 0.0 {
            self * (1.0 / len)
        } else {
            self
        }
    }
}
impl Add for Float3 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self::new(self.x + b.x, self.y + b.y, self.z + b.z)
    }
}
impl Sub for Float3 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self::new(self.x - b.x, self.y - b.y, self.z - b.z)
    }
}
impl Mul<f32> for Float3 {
    type Output = Self;
    fn mul(self, b: f32) -> Self {
        Self::new(self.x * b, self.y * b, self.z * b)
    }
}
pub fn dot(a: Float3, b: Float3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
/// Projects `v` onto the surface with (unit) normal `n`, normalized.
pub fn project(n: Float3, v: Float3) -> Float3 {
    (v - n * dot(n, v)).normalize()
}

fn not_zero(f: f32) -> bool {
    f.abs() > f32::MIN_POSITIVE
}
fn pack_index(face: u32, vert: u32) -> u32 {
    debug_assert_eq!(vert & 0x3, vert);
    (face << 2) | (vert & 0x3)
}
fn unpack_index(index: u32) -> (u32, u32) {
    (index >> 2, index & 0x3)
}
fn fast_acosf(x: f32) -> f32 {
    let f = x.abs();
    let m = if f < 1.0 { 1.0 - (1.0 - f) } else { 1.0 };
    let a = (1.0 - m).sqrt()
        * (1.5707963267 + m * (-0.213300989 + m * (0.077980478 + m * -0.02164095)));
    if x < 0.0 {
        std::f32::consts::PI - a
    } else {
        a
    }
}
fn rotl(x: u32, k: u32) -> u32 {
    x.rotate_left(k)
}
fn hash_uint3(kx: u32, ky: u32, kz: u32) -> u32 {
    let seed = 0xdeadbeefu32.wrapping_add((2 << 2) + 13);
    let (mut a, mut b, mut c) = (seed, seed, seed);
    c = c.wrapping_add(kz);
    b = b.wrapping_add(ky);
    a = a.wrapping_add(kx);
    c = (c ^ b).wrapping_sub(rotl(b, 14));
    a = (a ^ c).wrapping_sub(rotl(c, 11));
    b = (b ^ a).wrapping_sub(rotl(a, 25));
    c = (c ^ b).wrapping_sub(rotl(b, 16));
    c
}
fn hash_uint3_fast(x: u32, y: u32, z: u32) -> u32 {
    x.wrapping_mul(73856093) ^ y.wrapping_mul(19349663) ^ z.wrapping_mul(83492791)
}
fn hash_float3_fast(v: Float3) -> u32 {
    hash_uint3_fast(v.x.to_bits(), v.y.to_bits(), v.z.to_bits())
}
fn hash_float3x3(x: Float3, y: Float3, z: Float3) -> u32 {
    hash_uint3(hash_float3_fast(x), hash_float3_fast(y), hash_float3_fast(z))
}
/// Stable LSD radix sort by u32 key (see `mikk_util.hh`).
fn radixsort<T: Clone>(data: &mut Vec<T>, data2: &mut Vec<T>, get_key: impl Fn(&T) -> u32) {
    let mut bins = [[0usize; 257]; 4];
    for item in data.iter() {
        let k = get_key(item);
        for (pass, bin) in bins.iter_mut().enumerate() {
            bin[(((k >> (8 * pass)) & 0xff) as usize) + 1] += 1;
        }
    }
    for bin in bins.iter_mut() {
        for i in 2..256 {
            bin[i] += bin[i - 1];
        }
    }
    for pass in 0..4 {
        let shift = 8 * pass;
        for item in data.iter() {
            let pos = &mut bins[pass][((get_key(item) >> shift) & 0xff) as usize];
            data2[*pos] = item.clone();
            *pos += 1;
        }
        std::mem::swap(data, data2);
    }
}
fn float_add_atomic(val: &AtomicU32, add: f32) {
    loop {
        let old = val.load(Ordering::SeqCst);
        let new = (f32::from_bits(old) + add).to_bits();
        if val
            .compare_exchange_weak(old, new, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            return;
        }
    }
}

// ---------------------------------------------------------------------
// Mesh interface (the C++ template parameter's implicit contract)
// ---------------------------------------------------------------------

/// What the generator needs from a mesh. Faces with other than 3
/// or 4 vertices are skipped entirely. `tex_coord` returns a
/// `Float3` whose z is unused, as in the original.
pub trait Mesh {
    fn num_faces(&self) -> u32;
    fn num_vertices_of_face(&self, face: u32) -> u32;
    fn position(&self, face: u32, vert: u32) -> Float3;
    fn normal(&self, face: u32, vert: u32) -> Float3;
    fn tex_coord(&self, face: u32, vert: u32) -> Float3;
    fn has_uv(&self) -> bool;
    fn set_tangent_space(&mut self, face: u32, vert: u32, tangent: Float3, orient_preserving: bool);
}

// ---------------------------------------------------------------------
// Internal records
// ---------------------------------------------------------------------

#[derive(Clone)]
struct Triangle {
    neighbor: [u32; 3],
    group: [u32; 3],
    vertices: [u32; 3],
    tangent: Float3,
    face_idx: u32,
    t_space_idx: u32,
    face_vertex: [u8; 3],
    mark_degenerate: bool,
    quad_one_degen_tri: bool,
    group_with_any: bool,
    orient_preserving: bool,
}

impl Triangle {
    fn new(face_idx: u32, t_space_idx: u32) -> Self {
        Self {
            neighbor: [UNSET_ENTRY; 3],
            group: [UNSET_ENTRY; 3],
            vertices: [0; 3],
            tangent: Float3::splat(0.0),
            face_idx,
            t_space_idx,
            face_vertex: [0; 3],
            mark_degenerate: false,
            quad_one_degen_tri: false,
            group_with_any: true,
            orient_preserving: false,
        }
    }
    fn set_vertices(&mut self, i0: u8, i1: u8, i2: u8) {
        self.face_vertex = [i0, i1, i2];
        self.vertices = [
            pack_index(self.face_idx, u32::from(i0)),
            pack_index(self.face_idx, u32::from(i1)),
            pack_index(self.face_idx, u32::from(i2)),
        ];
    }
}

/// A 4-rule group: triangles sharing one welded vertex and one
/// orientation accumulate their face tangents here. The tangent is
/// stored as atomic bit patterns so the parallel accumulation path
/// needs no lock, as in the original.
struct Group {
    tangent: [AtomicU32; 3],
    vertex_representative: u32,
    orient_preserving: bool,
}

impl Group {
    fn new(vertex_representative: u32, orient_preserving: bool) -> Self {
        Self {
            tangent: [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)],
            vertex_representative,
            orient_preserving,
        }
    }
    fn tangent(&self) -> Float3 {
        Float3::new(
            f32::from_bits(self.tangent[0].load(Ordering::SeqCst)),
            f32::from_bits(self.tangent[1].load(Ordering::SeqCst)),
            f32::from_bits(self.tangent[2].load(Ordering::SeqCst)),
        )
    }
    fn set_tangent(&self, v: Float3) {
        self.tangent[0].store(v.x.to_bits(), Ordering::SeqCst);
        self.tangent[1].store(v.y.to_bits(), Ordering::SeqCst);
        self.tangent[2].store(v.z.to_bits(), Ordering::SeqCst);
    }
    fn normalize_t_space(&self) {
        self.set_tangent(self.tangent().normalize());
    }
    fn accumulate_t_space_atomic(&self, v: Float3) {
        float_add_atomic(&self.tangent[0], v.x);
        float_add_atomic(&self.tangent[1], v.y);
        float_add_atomic(&self.tangent[2], v.z);
    }
    fn accumulate_t_space(&self, v: Float3) {
        self.set_tangent(self.tangent() + v);
    }
}

/// Per-face-vertex result. A quad vertex can receive two groups
/// (one per triangle); they are averaged, unless identical —
/// averaging equal tangents would perturb them in floating point
/// and split tangent spaces later.
#[derive(Clone, Copy)]
struct TSpace {
    tangent: Float3,
    counter: u32,
    orient_preserving: bool,
}

impl Default for TSpace {
    fn default() -> Self {
        Self {
            tangent: Float3::new(1.0, 0.0, 0.0),
            counter: 0,
            orient_preserving: false,
        }
    }
}

impl TSpace {
    fn accumulate_group(&mut self, group: &Group) {
        debug_assert!(self.counter < 2);
        let group_tangent = group.tangent();
        if self.counter == 0 {
            self.tangent = group_tangent;
        } else if self.tangent == group_tangent {
            // Do nothing, see struct comment.
        } else {
            self.tangent = (self.tangent + group_tangent).normalize();
        }
        self.counter += 1;
        self.orient_preserving = group.orient_preserving;
    }
}

// ---------------------------------------------------------------------
// Generator
// ---------------------------------------------------------------------

pub struct Mikktspace<M: Mesh> {
    mesh: M,
    triangles: Vec<Triangle>,
    t_spaces: Vec<TSpace>,
    groups: Vec<Group>,
    nr_t_spaces: u32,
    nr_faces: u32,
    nr_triangles: u32,
    total_triangles: u32,
    nr_threads: i32,
    is_parallel: bool,
}

impl<M: Mesh> Mikktspace<M> {
    pub fn new(mesh: M) -> Self {
        Self {
            mesh,
            triangles: Vec::new(),
            t_spaces: Vec::new(),
            groups: Vec::new(),
            nr_t_spaces: 0,
            nr_faces: 0,
            nr_triangles: 0,
            total_triangles: 0,
            nr_threads: 1,
            is_parallel: false,
        }
    }

    /// Simulates TBB's `max_concurrency` (default 1, i.e. no TBB).
    /// Parallel mode engages only above 10000 faces, as upstream;
    /// execution itself is sequential in this mirror.
    pub fn set_thread_count(&mut self, threads: i32) {
        self.nr_threads = threads;
    }

    pub fn mesh(&self) -> &M {
        &self.mesh
    }
    pub fn into_mesh(self) -> M {
        self.mesh
    }

    pub fn gen_tang_space(&mut self) {
        self.nr_faces = self.mesh.num_faces();
        self.is_parallel = self.nr_threads > 1 && self.nr_faces > 10000;

        self.generate_initial_vertices_index_list();
        if self.nr_triangles == 0 {
            return;
        }
        // Weld identical (position, normal, texcoord) vertices.
        self.generate_shared_vertices_index_list();
        // Mark one-good-triangle quads; move degenerate triangles
        // to the end, preserving order of the good ones.
        self.degen_prologue();

        if self.nr_triangles == 0 {
            // No good triangles: default (1,0,0) tangents.
            self.t_spaces = vec![TSpace::default(); self.nr_t_spaces as usize];
        } else {
            self.init_triangle();
            self.build_neighbors();
            self.build_4_rule_groups();
            self.generate_t_spaces();
            self.degen_epilogue();
        }

        let mut index = 0usize;
        for f in 0..self.nr_faces {
            let verts = self.mesh.num_vertices_of_face(f);
            if verts != 3 && verts != 4 {
                continue;
            }
            for i in 0..verts {
                let t_space = self.t_spaces[index];
                index += 1;
                self.mesh
                    .set_tangent_space(f, i, t_space.tangent, t_space.orient_preserving);
            }
        }
    }

    /// Sequential stand-in for the TBB `parallel_for` dispatch.
    fn run_parallel(&mut self, start: u32, end: u32, mut func: impl FnMut(&mut Self, u32)) {
        for i in start..end {
            func(self, i);
        }
    }

    fn get_position(&self, vertex_id: u32) -> Float3 {
        let (f, v) = unpack_index(vertex_id);
        self.mesh.position(f, v)
    }
    fn get_normal(&self, vertex_id: u32) -> Float3 {
        let (f, v) = unpack_index(vertex_id);
        self.mesh.normal(f, v)
    }
    fn get_tex_coord(&self, vertex_id: u32) -> Float3 {
        let (f, v) = unpack_index(vertex_id);
        self.mesh.tex_coord(f, v)
    }

    fn generate_initial_vertices_index_list(&mut self) {
        self.nr_triangles = 0;
        for f in 0..self.nr_faces {
            match self.mesh.num_vertices_of_face(f) {
                3 => self.nr_triangles += 1,
                4 => self.nr_triangles += 2,
                _ => {}
            }
        }
        self.triangles.reserve(self.nr_triangles as usize);

        self.nr_t_spaces = 0;
        for f in 0..self.nr_faces {
            let verts = self.mesh.num_vertices_of_face(f);
            if verts != 3 && verts != 4 {
                continue;
            }
            let t_a = self.triangles.len();
            self.triangles.push(Triangle::new(f, self.nr_t_spaces));
            if verts == 3 {
                self.triangles[t_a].set_vertices(0, 1, 2);
            } else {
                let t_b = self.triangles.len();
                self.triangles.push(Triangle::new(f, self.nr_t_spaces));
                // Split the quad along the shorter diagonal, in UV
                // space first, position space on a tie, so the
                // result is independent of vertex order.
                let mut dist_sq_02 =
                    (self.mesh.tex_coord(f, 2) - self.mesh.tex_coord(f, 0)).length_squared();
                let mut dist_sq_13 =
                    (self.mesh.tex_coord(f, 3) - self.mesh.tex_coord(f, 1)).length_squared();
                let quad_diag_is_02 = if dist_sq_02 != dist_sq_13 {
                    dist_sq_02 < dist_sq_13
                } else {
                    dist_sq_02 =
                        (self.mesh.position(f, 2) - self.mesh.position(f, 0)).length_squared();
                    dist_sq_13 =
                        (self.mesh.position(f, 3) - self.mesh.position(f, 1)).length_squared();
                    !(dist_sq_13 < dist_sq_02)
                };
                if quad_diag_is_02 {
                    self.triangles[t_a].set_vertices(0, 1, 2);
                    self.triangles[t_b].set_vertices(0, 2, 3);
                } else {
                    self.triangles[t_a].set_vertices(0, 1, 3);
                    self.triangles[t_b].set_vertices(1, 2, 3);
                }
            }
            self.nr_t_spaces += verts;
        }
    }

    /// Welds vertices identical in position, normal and texcoord
    /// using the atomic-hash-set algorithm (open addressing, linear
    /// probing, capacity `n / 0.8 + 1`, empty key `u32::MAX`); the
    /// first inserted representative wins. Sequential here; the
    /// parallel variant differs only in which representative wins.
    fn generate_shared_vertices_index_list(&mut self) {
        let num_vertices = (self.nr_triangles * 3) as usize;
        let capacity = (num_vertices as f64 / 0.8) as usize + 1;
        let mut anchor_mask = 1usize;
        while anchor_mask < capacity {
            anchor_mask *= 2;
        }
        anchor_mask -= 1;
        let mut cells = vec![UNSET_ENTRY; capacity];

        for t in 0..self.nr_triangles as usize {
            for i in 0..3 {
                let key = self.triangles[t].vertices[i];
                let hash = hash_float3x3(
                    self.get_position(key),
                    self.get_normal(key),
                    self.get_tex_coord(key),
                ) as usize;
                let probe = hash & anchor_mask;
                let mut idx = if probe < capacity { probe } else { hash % capacity };
                let mut num_probes = 0usize;
                loop {
                    let existing = cells[idx];
                    if existing == UNSET_ENTRY {
                        cells[idx] = key;
                        break;
                    }
                    if self.get_tex_coord(existing) == self.get_tex_coord(key)
                        && self.get_normal(existing) == self.get_normal(key)
                        && self.get_position(existing) == self.get_position(key)
                    {
                        self.triangles[t].vertices[i] = existing;
                        break;
                    }
                    num_probes += 1;
                    debug_assert!(num_probes < capacity);
                    idx += 1;
                    if idx >= capacity {
                        idx -= capacity;
                    }
                }
            }
        }
    }

    fn degen_prologue(&mut self) {
        self.total_triangles = self.nr_triangles;
        let mut degen_triangles = 0u32;
        let total = self.total_triangles;
        self.run_parallel(0, total, |this, t| {
            let tri = &this.triangles[t as usize];
            let (p0, p1, p2) = (
                this.get_position(tri.vertices[0]),
                this.get_position(tri.vertices[1]),
                this.get_position(tri.vertices[2]),
            );
            if p0 == p1 || p0 == p2 || p1 == p2 {
                this.triangles[t as usize].mark_degenerate = true;
                degen_triangles += 1;
            }
        });
        self.nr_triangles -= degen_triangles;
        if self.total_triangles == self.nr_triangles {
            return;
        }
        // Locate quads with only one good triangle (adjacent pair,
        // same face, differing degeneracy).
        if total > 0 {
            self.run_parallel(0, total - 1, |this, t| {
                let (a, b) = (t as usize, t as usize + 1);
                if this.triangles[a].face_idx != this.triangles[b].face_idx {
                    return;
                }
                if this.triangles[a].mark_degenerate != this.triangles[b].mark_degenerate {
                    this.triangles[a].quad_one_degen_tri = true;
                    this.triangles[b].quad_one_degen_tri = true;
                }
            });
        }
        // Stable partition: good triangles first, order preserved.
        let mut good: Vec<Triangle> = Vec::with_capacity(self.triangles.len());
        let mut bad: Vec<Triangle> = Vec::new();
        for tri in self.triangles.drain(..) {
            if tri.mark_degenerate {
                bad.push(tri);
            } else {
                good.push(tri);
            }
        }
        good.extend(bad);
        self.triangles = good;
    }

    fn degen_epilogue(&mut self) {
        if self.nr_triangles == self.total_triangles {
            return;
        }
        // First good triangle vertex for each welded vertex.
        let mut good_triangle_map: HashMap<u32, u32> = HashMap::new();
        for t in 0..self.nr_triangles {
            for i in 0..3u32 {
                good_triangle_map
                    .entry(self.triangles[t as usize].vertices[i as usize])
                    .or_insert_with(|| pack_index(t, i));
            }
        }
        // Degenerate triangles (not in one-good quads) copy a space
        // from any good triangle sharing the welded vertex.
        for t in self.nr_triangles..self.total_triangles {
            if self.triangles[t as usize].quad_one_degen_tri {
                continue;
            }
            for i in 0..3usize {
                let vertex = self.triangles[t as usize].vertices[i];
                if let Some(&entry) = good_triangle_map.get(&vertex) {
                    let (t_src, i_src) = unpack_index(entry);
                    let src = (self.triangles[t_src as usize].t_space_idx
                        + u32::from(self.triangles[t_src as usize].face_vertex[i_src as usize]))
                        as usize;
                    let dst = (self.triangles[t as usize].t_space_idx
                        + u32::from(self.triangles[t as usize].face_vertex[i]))
                        as usize;
                    self.t_spaces[dst] = self.t_spaces[src];
                }
            }
        }
        // One-good quads: the missing face vertex copies the space
        // of the coincident vertex of the good triangle.
        for t in 0..self.nr_triangles {
            if !self.triangles[t as usize].quad_one_degen_tri {
                continue;
            }
            let tri = &self.triangles[t as usize];
            let vert_flag = (1u32 << tri.face_vertex[0])
                | (1u32 << tri.face_vertex[1])
                | (1u32 << tri.face_vertex[2]);
            let missing = if vert_flag & 2 == 0 {
                1
            } else if vert_flag & 4 == 0 {
                2
            } else if vert_flag & 8 == 0 {
                3
            } else {
                0
            };
            let face_idx = tri.face_idx;
            let offset = tri.t_space_idx as usize;
            let face_vertices = tri.face_vertex;
            let dst_p = self.mesh.position(face_idx, missing);
            let mut found = false;
            for &face_vertex in &face_vertices {
                if self.mesh.position(face_idx, u32::from(face_vertex)) == dst_p {
                    self.t_spaces[offset + missing as usize] =
                        self.t_spaces[offset + face_vertex as usize];
                    found = true;
                    break;
                }
            }
            debug_assert!(found);
        }
    }

    /// Twice the texture-space area of a triangle (absolute).
    fn calc_tex_area(&self, tri: u32) -> f32 {
        let t1 = self.get_tex_coord(self.triangles[tri as usize].vertices[0]);
        let t2 = self.get_tex_coord(self.triangles[tri as usize].vertices[1]);
        let t3 = self.get_tex_coord(self.triangles[tri as usize].vertices[2]);
        let signed = (t2.x - t1.x) * (t3.y - t1.y) - (t2.y - t1.y) * (t3.x - t1.x);
        signed.abs()
    }

    fn init_triangle(&mut self) {
        let nr = self.nr_triangles;
        let has_uv = self.mesh.has_uv();
        self.run_parallel(0, nr, |this, t| {
            let tri = this.triangles[t as usize].clone();
            let (v1, v2, v3) = (
                this.get_position(tri.vertices[0]),
                this.get_position(tri.vertices[1]),
                this.get_position(tri.vertices[2]),
            );
            let (t1, t2, t3) = (
                this.get_tex_coord(tri.vertices[0]),
                this.get_tex_coord(tri.vertices[1]),
                this.get_tex_coord(tri.vertices[2]),
            );
            let (mut t21x, mut t31x) = (t2.x - t1.x, t3.x - t1.x);
            if !has_uv {
                // Toroidal edge length: generated u may cross the
                // sphere-mapping seam.
                t21x -= (t21x + 0.5).floor();
                t31x -= (t31x + 0.5).floor();
            }
            let (t21y, t31y) = (t2.y - t1.y, t3.y - t1.y);
            let (d1, d2) = (v2 - v1, v3 - v1);
            let signed_area_st_x2 = t21x * t31y - t21y * t31x;
            let v_os = d1 * t31y - d2 * t21y; // eq. 18
            let v_ot = d2 * t21x - d1 * t31x; // eq. 19

            let triangle = &mut this.triangles[t as usize];
            triangle.orient_preserving = signed_area_st_x2 > 0.0;
            if not_zero(signed_area_st_x2) {
                let len_os2 = v_os.length_squared();
                let len_ot2 = v_ot.length_squared();
                let f_s = if triangle.orient_preserving { 1.0 } else { -1.0 };
                if not_zero(len_os2) {
                    triangle.tangent = v_os * (f_s / len_os2.sqrt());
                }
                if not_zero(len_os2) && not_zero(len_ot2) {
                    triangle.group_with_any = false;
                }
            }
        });

        // Force otherwise healthy quads to a fixed orientation:
        // the triangle with the larger texture area (or the good
        // one, when the other groups with anything) wins.
        if nr > 0 {
            self.run_parallel(0, nr - 1, |this, t| {
                let (a, b) = (t as usize, t as usize + 1);
                if this.triangles[a].face_idx != this.triangles[b].face_idx {
                    return;
                }
                if this.triangles[a].mark_degenerate || this.triangles[b].mark_degenerate {
                    return;
                }
                if this.triangles[a].orient_preserving != this.triangles[b].orient_preserving {
                    let choose_first = this.triangles[b].group_with_any
                        || this.calc_tex_area(t) >= this.calc_tex_area(t + 1);
                    let (src, dst) = if choose_first { (a, b) } else { (b, a) };
                    this.triangles[dst].orient_preserving = this.triangles[src].orient_preserving;
                }
            });
        }
    }

    fn build_neighbors(&mut self) {
        // Shard edges by hash so shards could be processed in
        // parallel; only equal keys can match, and equal keys land
        // in the same shard.
        let target_nr_shards = if self.is_parallel {
            (4 * self.nr_threads) as u32
        } else {
            1
        };
        let (mut nr_shards, mut hash_shift) = (1u32, 32u32);
        while nr_shards < target_nr_shards {
            nr_shards *= 2;
            hash_shift -= 1;
        }
        // Reserve 25% extra for hash variation.
        let reserve_size = (3.0 * f64::from(self.nr_triangles) * 1.25 / f64::from(nr_shards)) as usize;
        let mut shards: Vec<NeighborShard> = (0..nr_shards)
            .map(|_| NeighborShard::with_capacity(reserve_size))
            .collect();
        for t in 0..self.nr_triangles {
            for i in 0..3usize {
                let tri = &self.triangles[t as usize];
                let i0 = tri.vertices[i];
                let i1 = tri.vertices[if i != 2 { i + 1 } else { 0 }];
                let hash = hash_uint3(i0.max(i1), i0.min(i1), 0);
                let shard = if self.is_parallel { hash >> hash_shift } else { 0 };
                shards[shard as usize]
                    .entries
                    .push(NeighborEntry { key: hash, data: pack_index(t, i as u32) });
            }
        }
        for shard in shards.iter_mut() {
            shard.build_neighbors(&mut self.triangles);
        }
    }

    /// Recursive flood fill assigning `group_id` around the group's
    /// representative vertex across matched edges, stopping at
    /// orientation flips. Recursion depth follows mesh connectivity,
    /// as in the original.
    fn assign_recur(&mut self, t: u32, group_id: u32) {
        if t == UNSET_ENTRY {
            return;
        }
        let vert_rep = self.groups[group_id as usize].vertex_representative;
        let group_orient = self.groups[group_id as usize].orient_preserving;
        let triangle = &mut self.triangles[t as usize];
        let i = if triangle.vertices[0] == vert_rep {
            0
        } else if triangle.vertices[1] == vert_rep {
            1
        } else if triangle.vertices[2] == vert_rep {
            2
        } else {
            debug_assert!(false, "representative vertex not in triangle");
            return;
        };
        if triangle.group[i] != UNSET_ENTRY {
            return;
        }
        if triangle.group_with_any
            && triangle.group.iter().all(|&g| g == UNSET_ENTRY)
        {
            // First group to reach a group-with-anything triangle
            // determines its orientation — the one order dependency
            // in the algorithm.
            triangle.orient_preserving = group_orient;
        }
        if triangle.orient_preserving != group_orient {
            return;
        }
        triangle.group[i] = group_id;
        let t_l = triangle.neighbor[i];
        let t_r = triangle.neighbor[if i > 0 { i - 1 } else { 2 }];
        self.assign_recur(t_l, group_id);
        self.assign_recur(t_r, group_id);
    }

    fn build_4_rule_groups(&mut self) {
        for t in 0..self.nr_triangles {
            for i in 0..3usize {
                let tri = &self.triangles[t as usize];
                if tri.group_with_any || tri.group[i] != UNSET_ENTRY {
                    continue;
                }
                let new_group_id = self.groups.len() as u32;
                let (vertex, orient) = (tri.vertices[i], tri.orient_preserving);
                self.triangles[t as usize].group[i] = new_group_id;
                self.groups.push(Group::new(vertex, orient));
                let tri = &self.triangles[t as usize];
                let t_l = tri.neighbor[i];
                let t_r = tri.neighbor[if i > 0 { i - 1 } else { 2 }];
                self.assign_recur(t_l, new_group_id);
                self.assign_recur(t_r, new_group_id);
            }
        }
    }

    fn accumulate_t_spaces(&mut self, t: u32, atomic: bool) {
        let triangle = self.triangles[t as usize].clone();
        if triangle.group_with_any {
            return;
        }
        let mut n = [Float3::default(); 3];
        let mut p = [Float3::default(); 3];
        for i in 0..3 {
            n[i] = self.get_normal(triangle.vertices[i]);
            p[i] = self.get_position(triangle.vertices[i]);
        }
        // Corner angles via projected edge directions; weighting by
        // angle makes the result tessellation-independent.
        let f_cos = [
            dot(project(n[0], p[1] - p[0]), project(n[0], p[2] - p[0])),
            dot(project(n[1], p[2] - p[1]), project(n[1], p[0] - p[1])),
            dot(project(n[2], p[0] - p[2]), project(n[2], p[1] - p[2])),
        ];
        for i in 0..3 {
            let group_id = triangle.group[i];
            if group_id != UNSET_ENTRY {
                let tangent = project(n[i], triangle.tangent)
                    * fast_acosf(f_cos[i].clamp(-1.0, 1.0));
                if atomic {
                    self.groups[group_id as usize].accumulate_t_space_atomic(tangent);
                } else {
                    self.groups[group_id as usize].accumulate_t_space(tangent);
                }
            }
        }
    }

    fn generate_t_spaces(&mut self) {
        let atomic = self.is_parallel;
        for t in 0..self.nr_triangles {
            self.accumulate_t_spaces(t, atomic);
        }
        for group in &self.groups {
            group.normalize_t_space();
        }
        self.t_spaces = vec![TSpace::default(); self.nr_t_spaces as usize];
        for t in 0..self.nr_triangles {
            let triangle = self.triangles[t as usize].clone();
            for i in 0..3usize {
                let group_id = triangle.group[i];
                if group_id == UNSET_ENTRY {
                    continue;
                }
                let group = &self.groups[group_id as usize];
                debug_assert_eq!(triangle.orient_preserving, group.orient_preserving);
                let offset = triangle.t_space_idx as usize;
                let face_vertex = triangle.face_vertex[i] as usize;
                // Copy out to end the borrow before mutating.
                let (tangent, orient) = (group.tangent(), group.orient_preserving);
                let proxy = Group::new(0, orient);
                proxy.set_tangent(tangent);
                self.t_spaces[offset + face_vertex].accumulate_group(&proxy);
            }
        }
    }
}

#[derive(Clone, Copy)]
struct NeighborEntry {
    key: u32,
    data: u32,
}

struct NeighborShard {
    entries: Vec<NeighborEntry>,
}

impl NeighborShard {
    fn with_capacity(capacity: usize) -> Self {
        Self {
            entries: Vec::with_capacity(capacity),
        }
    }

    /// Matches reversed edge pairs within equal-hash runs. Entries
    /// were added in triangle order and the radix sort is stable,
    /// so no secondary key is needed.
    fn build_neighbors(&mut self, triangles: &mut [Triangle]) {
        let mut temp = vec![NeighborEntry { key: 0, data: 0 }; self.entries.len()];
        radixsort(&mut self.entries, &mut temp, |e| e.key);

        for i in 0..self.entries.len() {
            let a = self.entries[i];
            let (t_a, i_a) = unpack_index(a.data);
            let (t_a, i_a) = (t_a as usize, i_a as usize);
            if triangles[t_a].neighbor[i_a] != UNSET_ENTRY {
                continue;
            }
            let i0_a = triangles[t_a].vertices[i_a];
            let i1_a = triangles[t_a].vertices[if i_a != 2 { i_a + 1 } else { 0 }];
            for j in (i + 1)..self.entries.len() {
                let b = self.entries[j];
                if b.key != a.key {
                    break;
                }
                let (t_b, i_b) = unpack_index(b.data);
                let (t_b, i_b) = (t_b as usize, i_b as usize);
                if triangles[t_b].neighbor[i_b] != UNSET_ENTRY {
                    continue;
                }
                let i1_b = triangles[t_b].vertices[i_b];
                let i0_b = triangles[t_b].vertices[if i_b != 2 { i_b + 1 } else { 0 }];
                if i0_a == i0_b && i1_a == i1_b {
                    triangles[t_a].neighbor[i_a] = t_b as u32;
                    triangles[t_b].neighbor[i_b] = t_a as u32;
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flat XY quad/triangle mesh, UV = XY, normal +Z.
    struct FlatMesh {
        faces: Vec<Vec<(Float3, Float3)>>, // (position, uv) per vertex
        tangents: Vec<Vec<(Float3, bool)>>,
        flip_uv: bool,
    }
    impl FlatMesh {
        fn quad() -> Self {
            let v = |x: f32, y: f32| (Float3::new(x, y, 0.0), Float3::new(x, y, 0.0));
            Self {
                faces: vec![vec![v(0.0, 0.0), v(1.0, 0.0), v(1.0, 1.0), v(0.0, 1.0)]],
                tangents: Vec::new(),
                flip_uv: false,
            }
        }
    }
    impl Mesh for FlatMesh {
        fn num_faces(&self) -> u32 {
            self.faces.len() as u32
        }
        fn num_vertices_of_face(&self, face: u32) -> u32 {
            self.faces[face as usize].len() as u32
        }
        fn position(&self, face: u32, vert: u32) -> Float3 {
            self.faces[face as usize][vert as usize].0
        }
        fn normal(&self, _face: u32, _vert: u32) -> Float3 {
            Float3::new(0.0, 0.0, 1.0)
        }
        fn tex_coord(&self, face: u32, vert: u32) -> Float3 {
            let uv = self.faces[face as usize][vert as usize].1;
            if self.flip_uv {
                Float3::new(1.0 - uv.x, uv.y, 0.0)
            } else {
                uv
            }
        }
        fn has_uv(&self) -> bool {
            true
        }
        fn set_tangent_space(&mut self, face: u32, vert: u32, tangent: Float3, orient: bool) {
            if self.tangents.len() <= face as usize {
                self.tangents.resize_with(face as usize + 1, Vec::new);
            }
            let row = &mut self.tangents[face as usize];
            if row.len() <= vert as usize {
                row.resize(vert as usize + 1, (Float3::default(), false));
            }
            row[vert as usize] = (tangent, orient);
        }
    }

    #[test]
    fn quad_tangent_is_plus_x() {
        let mut gen = Mikktspace::new(FlatMesh::quad());
        gen.gen_tang_space();
        let mesh = gen.into_mesh();
        for (tangent, orient) in &mesh.tangents[0] {
            assert!((tangent.x - 1.0).abs() < 1e-6, "{tangent:?}");
            assert!(tangent.y.abs() < 1e-6 && tangent.z.abs() < 1e-6);
            assert!(*orient);
        }
    }

    #[test]
    fn flipped_uv_flips_orientation_and_tangent() {
        let mut mesh = FlatMesh::quad();
        mesh.flip_uv = true;
        let mut gen = Mikktspace::new(mesh);
        gen.gen_tang_space();
        let mesh = gen.into_mesh();
        for (tangent, orient) in &mesh.tangents[0] {
            assert!((tangent.x + 1.0).abs() < 1e-6, "{tangent:?}");
            assert!(!*orient);
        }
    }

    #[test]
    fn degenerate_only_mesh_gets_default_tangent() {
        let mut mesh = FlatMesh::quad();
        // Collapse the quad to a segment: both triangles degenerate.
        for v in mesh.faces[0].iter_mut() {
            v.0 = Float3::new(0.0, 0.0, 0.0);
        }
        let mut gen = Mikktspace::new(mesh);
        gen.gen_tang_space();
        let mesh = gen.into_mesh();
        for (tangent, _) in &mesh.tangents[0] {
            assert_eq!(*tangent, Float3::new(1.0, 0.0, 0.0));
        }
    }

    #[test]
    fn empty_mesh_is_noop() {
        let mesh = FlatMesh { faces: Vec::new(), tangents: Vec::new(), flip_uv: false };
        let mut gen = Mikktspace::new(mesh);
        gen.gen_tang_space();
        assert!(gen.into_mesh().tangents.is_empty());
    }
}
