//! Instance ("dupli") generation for objects.
//!
//! Generators cover collection instances, vertex/face instancing of
//! child objects, font family objects, geometry-set instances and
//! particle instances, all recursing through a shared context that
//! tracks space transform, persistent IDs, instance attributes and
//! the generator-type stack. Scene/object/geometry data is duplicated
//! locally in index-based form; evaluated particle states and font
//! character transforms arrive precomputed.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/object_dupli.cc";
pub const ORIGINAL_LINES: usize = 2130;
pub const STATUS: &str = "written-partial: depsgraph evaluation/visibility iteration, evaluated mesh/BMesh and geometry-set storage, font shaping (vfont), particle simulation/path-cache state generation, RNA path resolution, and nodes viewer-log access omitted (generation logic over supplied evaluated data implemented)";

pub const MAX_DUPLI_RECUR: usize = 8;
pub const GEOMETRY_SET_DUPLI_GENERATOR_TYPE: i16 = 1;

// Object types / flags (DNA_object_types.h).
pub const OB_EMPTY: i16 = 0;
pub const OB_MESH: i16 = 1;
pub const OB_CURVES_LEGACY: i16 = 2;
pub const OB_FONT: i16 = 4;
pub const OB_MBALL: i16 = 5;
pub const OB_CURVES: i16 = 27;
pub const OB_VOLUME: i16 = 29;
pub const OB_POINTCLOUD: i16 = 28;
pub const OB_GREASE_PENCIL: i16 = 30;
pub const OB_DUPLIVERTS: i32 = 1 << 4;
pub const OB_DUPLIROT: i32 = 1 << 5;
pub const OB_DUPLICOLLECTION: i32 = 1 << 8;
pub const OB_DUPLIFACES: i32 = 1 << 9;
pub const OB_DUPLIFACES_SCALE: i32 = 1 << 10;
pub const OB_DUPLIPARTS: i32 = 1 << 11;
pub const OB_DUPLI: i32 = OB_DUPLIVERTS | OB_DUPLICOLLECTION | OB_DUPLIFACES | OB_DUPLIPARTS;
pub const OB_HIDE_VIEWPORT: i32 = 1 << 0;
pub const OB_HIDE_RENDER: i32 = 1 << 2;
pub const OB_DONE: i32 = 1 << 10;

// Particle constants (DNA_particle_types.h).
pub const PART_DRAW_OB: i32 = 7;
pub const PART_DRAW_GR: i32 = 8;
pub const PART_DRAW_REND: i32 = 10;
pub const PART_DRAW_GLOBAL_OB: i32 = 1 << 1;
pub const PART_DRAW_ROTATE_OB: i32 = 1 << 7;
pub const PART_DRAW_PARENT: i32 = 1 << 8;
pub const PART_DRAW_RAND_GR: i32 = 1 << 10;
pub const PART_DRAW_WHOLE_GR: i32 = 1 << 14;
pub const PART_DRAW_NO_SCALE_OB: i32 = 1 << 16;
pub const PART_HAIR: i32 = 2;
pub const PSYS_HAIR_DONE: i32 = 1 << 9;
pub const PARS_UNEXIST: i32 = 1 << 0;
pub const PARS_NO_DISP: i32 = 1 << 1;

pub const DAG_EVAL_VIEWPORT: i32 = 0;
pub const DAG_EVAL_RENDER: i32 = 1;

/// Column-major 4x4 matrix.
pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

pub fn mat4_translation(loc: [f32; 3]) -> Mat4 {
    let mut m = MAT4_IDENTITY;
    m[3] = [loc[0], loc[1], loc[2], 1.0];
    m
}

pub fn mat4_invert(m: &Mat4) -> Mat4 {
    let mut a = [[0.0f32; 8]; 4];
    for row in 0..4 {
        for col in 0..4 {
            a[row][col] = m[col][row];
        }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&r1, &r2| {
            a[r1][col].abs().partial_cmp(&a[r2][col].abs()).unwrap_or(std::cmp::Ordering::Equal)
        });
        let Some(pivot) = pivot.filter(|&p| a[p][col].abs() > 1e-12) else {
            return MAT4_IDENTITY;
        };
        a.swap(col, pivot);
        let inv = 1.0 / a[col][col];
        for v in &mut a[col] {
            *v *= inv;
        }
        for row in 0..4 {
            if row != col && a[row][col] != 0.0 {
                let factor = a[row][col];
                for k in 0..8 {
                    let pv = a[col][k];
                    a[row][k] -= factor * pv;
                }
            }
        }
    }
    let mut out = MAT4_IDENTITY;
    for row in 0..4 {
        for col in 0..4 {
            out[col][row] = a[row][4 + col];
        }
    }
    out
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale_v(v: [f32; 3], s: f32) -> [f32; 3] {
    v.map(|x| x * s)
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = dot(v, v).sqrt();
    if len == 0.0 {
        [0.0, 0.0, 1.0]
    } else {
        scale_v(v, 1.0 / len)
    }
}
fn transform_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2],
    ]
}
fn transform_direction3(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2],
    ]
}

fn mat4_from_basis(loc: [f32; 3], basis: [[f32; 3]; 3], scale: f32) -> Mat4 {
    let mut m = MAT4_IDENTITY;
    for col in 0..3 {
        m[col] = [basis[col][0] * scale, basis[col][1] * scale, basis[col][2] * scale, 0.0];
    }
    m[3] = [loc[0], loc[1], loc[2], 1.0];
    m
}

/// Rotation whose track axis points along `direction`, keeping the up
/// axis as close to its rest direction as possible. Axis codes:
/// 0..2 positive X/Y/Z, 3..5 negative.
pub fn track_basis(direction: [f32; 3], track_axis: i16, up_axis: i16) -> [[f32; 3]; 3] {
    let track_index = (track_axis % 3) as usize;
    let up_index = (up_axis % 3) as usize;
    let track_sign = if track_axis >= 3 { -1.0 } else { 1.0 };
    let up_sign = if up_axis >= 3 { -1.0 } else { 1.0 };
    let mut basis = [[0.0f32; 3]; 3];
    basis[track_index] = scale_v(normalize(direction), track_sign);
    let mut up_rest = [0.0f32; 3];
    up_rest[up_index] = up_sign;
    let up = sub(up_rest, scale_v(basis[track_index], dot(up_rest, basis[track_index])));
    if dot(up, up) < 1e-12 {
        // Direction parallel to up: pick any orthogonal rest axis.
        let fallback = (0..3).find(|&i| i != track_index && i != up_index).unwrap_or(0);
        let mut rest = [0.0f32; 3];
        rest[fallback] = 1.0;
        basis[up_index] = normalize(sub(rest, scale_v(basis[track_index], dot(rest, basis[track_index]))));
    } else {
        basis[up_index] = normalize(up);
    }
    let remaining = (0..3).find(|&i| i != track_index && i != up_index).unwrap_or(0);
    // Right-handed completion: e_r = sign * (e_a x e_b) for cyclic a,b,r.
    let (a, b) = if (track_index + 1) % 3 == up_index {
        (track_index, up_index)
    } else {
        (up_index, track_index)
    };
    let sign = if (a + 1) % 3 == b && (b + 1) % 3 == remaining { 1.0 } else { -1.0 };
    basis[remaining] = scale_v(cross(basis[a], basis[b]), sign);
    basis
}

pub fn get_duplivert_transform(
    co: [f32; 3],
    normal: [f32; 3],
    use_rotation: bool,
    track_axis: i16,
    up_axis: i16,
) -> Mat4 {
    if use_rotation {
        let flipped = scale_v(normal, -1.0);
        mat4_from_basis(co, track_basis(flipped, track_axis, up_axis), 1.0)
    } else {
        mat4_translation(co)
    }
}

/// Face transform: centroid location, normal-aligned rotation (first
/// edge as tangent), optional sqrt(area) scaling.
pub fn get_dupliface_transform(coords: &[[f32; 3]], use_scale: bool, scale_fac: f32) -> Mat4 {
    if coords.is_empty() {
        return MAT4_IDENTITY;
    }
    let mut location = [0.0f32; 3];
    for coord in coords {
        location = add(location, *coord);
    }
    location = scale_v(location, 1.0 / coords.len() as f32);
    // Newell normal.
    let mut normal = [0.0f32; 3];
    for i in 0..coords.len() {
        let a = coords[i];
        let b = coords[(i + 1) % coords.len()];
        normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
        normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
        normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    let z_axis = normalize(normal);
    let edge = if coords.len() > 1 { sub(coords[1], coords[0]) } else { [1.0, 0.0, 0.0] };
    let x_axis = normalize(sub(edge, scale_v(z_axis, dot(edge, z_axis))));
    let y_axis = cross(z_axis, x_axis);
    let scale = if use_scale {
        let mut area2 = 0.0f32;
        for i in 1..coords.len().saturating_sub(1) {
            let tri = cross(sub(coords[i], coords[0]), sub(coords[i + 1], coords[0]));
            area2 += dot(tri, tri).sqrt();
        }
        (area2 * 0.5).sqrt() * scale_fac
    } else {
        1.0
    };
    mat4_from_basis(location, [x_axis, y_axis, z_axis], scale)
}

// Jenkins lookup3 final mix, as used by the upstream hash helpers.
fn hash_final(mut a: u32, mut b: u32, mut c: u32) -> u32 {
    c ^= b;
    c = c.wrapping_sub(b.rotate_left(14));
    a ^= c;
    a = a.wrapping_sub(c.rotate_left(11));
    b ^= a;
    b = b.wrapping_sub(a.rotate_left(25));
    c ^= b;
    c = c.wrapping_sub(b.rotate_left(16));
    a ^= c;
    a = a.wrapping_sub(c.rotate_left(4));
    b ^= a;
    b = b.wrapping_sub(a.rotate_left(14));
    c ^= b;
    c = c.wrapping_sub(b.rotate_left(24));
    c
}

pub fn hash_int_2d(kx: u32, ky: u32) -> u32 {
    let seed = 0xdead_beefu32.wrapping_add((2 << 2) + 13);
    hash_final(seed.wrapping_add(kx), seed.wrapping_add(ky), seed)
}
pub fn hash_int(k: u32) -> u32 {
    hash_int_2d(k, 0)
}
pub fn hash_string(text: &str) -> u32 {
    text.bytes().fold(0u32, |acc, byte| acc.wrapping_mul(37).wrapping_add(u32::from(byte)))
}

#[derive(Clone, Debug, PartialEq)]
pub enum PropertyValue {
    Float(f32),
    Int(i32),
    Bool(bool),
    FloatArray(Vec<f32>),
    IntArray(Vec<i32>),
    Other,
}

pub type PropertyMap = HashMap<String, PropertyValue>;

fn property_to_rgba(value: &PropertyValue) -> Option<[f32; 4]> {
    match value {
        PropertyValue::Float(v) => Some([*v, *v, *v, 1.0]),
        PropertyValue::Int(v) => Some([*v as f32, *v as f32, *v as f32, 1.0]),
        PropertyValue::Bool(v) => {
            let f = if *v { 1.0 } else { 0.0 };
            Some([f, f, f, 1.0])
        }
        PropertyValue::FloatArray(values) if values.len() <= 4 => {
            let mut out = [0.0, 0.0, 0.0, 1.0];
            out[..values.len()].copy_from_slice(values);
            Some(out)
        }
        PropertyValue::IntArray(values) if values.len() <= 4 => {
            let mut out = [0.0, 0.0, 0.0, 1.0];
            for (slot, value) in out.iter_mut().zip(values) {
                *slot = *value as f32;
            }
            Some(out)
        }
        _ => None,
    }
}

fn find_property_rgba(properties: &PropertyMap, name: &str) -> Option<[f32; 4]> {
    property_to_rgba(properties.get(name)?)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
    pub orco: Option<Vec<[f32; 3]>>,
    /// Per-corner UVs, flattened in face order.
    pub corner_uvs: Option<Vec<[f32; 2]>>,
    /// Edit-mesh deformed positions/normals when in edit mode.
    pub edit_positions: Option<Vec<[f32; 3]>>,
    pub edit_normals: Option<Vec<[f32; 3]>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharTrans {
    pub offset: [f32; 2],
    pub rotate: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FontData {
    pub family: String,
    pub text: Vec<char>,
    pub char_trans: Vec<CharTrans>,
    pub fsize: f32,
    pub offset: [f32; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub enum InstanceReference {
    Object(usize),
    Collection(usize),
    Geometry(Box<GeometrySet>),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Instances {
    pub transforms: Vec<Mat4>,
    pub reference_handles: Vec<i32>,
    pub references: Vec<InstanceReference>,
    pub unique_ids: Vec<i32>,
    pub attributes: HashMap<String, Vec<[f32; 4]>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentKind {
    Mesh,
    Volume,
    Curves,
    LegacyCurve,
    PointCloud,
    GreasePencil,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometrySet {
    pub name: String,
    pub components: Vec<ComponentKind>,
    pub instances: Option<Instances>,
}

impl GeometrySet {
    pub fn has_instances(&self) -> bool {
        self.instances.as_ref().map_or(false, |i| !i.transforms.is_empty())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParticleInstance {
    pub mat: Mat4,
    pub size: f32,
    pub scale: f32,
    pub flag: i32,
    pub is_child: bool,
    pub uv: [f32; 2],
    pub orco: [f32; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParticleSystemData {
    pub enabled: bool,
    pub flag: i32,
    pub seed: i32,
    pub particle_type: i32,
    pub draw_as: i32,
    pub render_as: i32,
    pub draw_flags: i32,
    pub instance_object: Option<usize>,
    pub instance_collection: Option<usize>,
    /// (object, count) weights for collection picking.
    pub instance_weights: Vec<(usize, i32)>,
    pub use_collection_count: bool,
    pub particles: Vec<ParticleInstance>,
    pub settings_properties: PropertyMap,
}

impl Default for ParticleSystemData {
    fn default() -> Self {
        Self {
            enabled: true,
            flag: 0,
            seed: 0,
            particle_type: 0,
            draw_as: PART_DRAW_REND,
            render_as: PART_DRAW_OB,
            draw_flags: 0,
            instance_object: None,
            instance_collection: None,
            instance_weights: Vec::new(),
            use_collection_count: false,
            particles: Vec::new(),
            settings_properties: HashMap::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Object {
    pub name: String,
    pub object_type: i16,
    pub transflag: i32,
    pub visibility_flag: i32,
    pub flag: i32,
    pub parent: Option<usize>,
    pub parentinv: Mat4,
    pub object_to_world: Mat4,
    pub track_axis: i16,
    pub up_axis: i16,
    pub instance_collection: Option<usize>,
    pub instance_faces_scale: f32,
    pub data_is_metaball: bool,
    pub mesh: Option<MeshData>,
    pub font: Option<FontData>,
    pub geometry_set: Option<GeometrySet>,
    pub particle_systems: Vec<ParticleSystemData>,
    pub properties: PropertyMap,
    pub data_properties: PropertyMap,
}

impl Object {
    pub fn new(name: &str, object_type: i16) -> Self {
        Self {
            name: name.to_owned(),
            object_type,
            transflag: 0,
            visibility_flag: 0,
            flag: 0,
            parent: None,
            parentinv: MAT4_IDENTITY,
            object_to_world: MAT4_IDENTITY,
            track_axis: 1,
            up_axis: 2,
            instance_collection: None,
            instance_faces_scale: 1.0,
            data_is_metaball: false,
            mesh: None,
            font: None,
            geometry_set: None,
            particle_systems: Vec::new(),
            properties: HashMap::new(),
            data_properties: HashMap::new(),
        }
    }
    pub fn world_to_object(&self) -> Mat4 {
        mat4_invert(&self.object_to_world)
    }
}

#[derive(Clone, Debug)]
pub struct Collection {
    pub name: String,
    pub instance_offset: [f32; 3],
    pub objects: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub objects: Vec<Object>,
    pub collections: Vec<Collection>,
    pub edit_object: Option<usize>,
    pub properties: PropertyMap,
    pub view_layer_properties: Option<PropertyMap>,
    pub world_properties: Option<PropertyMap>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DupliObject {
    pub object: usize,
    pub component: Option<ComponentKind>,
    pub mat: Mat4,
    pub dupli_type: i16,
    pub level: usize,
    pub persistent_id: [i32; MAX_DUPLI_RECUR],
    pub random_id: u32,
    pub no_draw: bool,
    pub orco: [f32; 3],
    pub uv: [f32; 2],
    pub particle_system: Option<usize>,
    pub preview_instance_index: i64,
    /// Innermost-first instance attribute sources: (attributes, index).
    pub instance_attributes: Vec<(HashMap<String, Vec<[f32; 4]>>, usize)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GeneratorKind {
    Collection,
    Verts,
    VertsFont,
    Faces,
    Particles,
    GeometrySet,
}

impl GeneratorKind {
    fn type_code(self) -> i16 {
        match self {
            GeneratorKind::Collection => OB_DUPLICOLLECTION as i16,
            GeneratorKind::Verts | GeneratorKind::VertsFont => OB_DUPLIVERTS as i16,
            GeneratorKind::Faces => OB_DUPLIFACES as i16,
            GeneratorKind::Particles => OB_DUPLIPARTS as i16,
            GeneratorKind::GeometrySet => GEOMETRY_SET_DUPLI_GENERATOR_TYPE,
        }
    }
}

#[derive(Clone)]
struct DupliContext {
    root_object: usize,
    object: usize,
    collection: Option<usize>,
    space_mat: Mat4,
    level: usize,
    persistent_id: [i32; MAX_DUPLI_RECUR],
    instance_idx: [i64; MAX_DUPLI_RECUR],
    instance_attributes: [Option<(HashMap<String, Vec<[f32; 4]>>, usize)>; MAX_DUPLI_RECUR],
    generator: Option<GeneratorKind>,
    preview_instance_index: i64,
}

struct DupliState {
    eval_mode: i32,
    instance_stack: Vec<usize>,
    gen_type_stack: Vec<i16>,
    include_objects: Option<HashSet<usize>>,
    duplilist: Vec<DupliObject>,
    warnings: Vec<String>,
    no_render_objects: HashSet<usize>,
}

fn get_dupli_generator(scene: &Scene, ctx: &DupliContext, eval_mode: i32) -> Option<GeneratorKind> {
    let object = &scene.objects[ctx.object];
    let has_geometry_instances = object
        .geometry_set
        .as_ref()
        .map_or(false, |g| g.has_instances());
    if object.transflag & OB_DUPLI == 0 && object.geometry_set.is_none() {
        return None;
    }
    if object.object_type == OB_MBALL && ctx.level > 0 {
        return None;
    }
    let hide_flag = if eval_mode == DAG_EVAL_RENDER { OB_HIDE_RENDER } else { OB_HIDE_VIEWPORT };
    if object.visibility_flag & hide_flag != 0 {
        return None;
    }
    if object.transflag & OB_DUPLIVERTS != 0 && object.object_type == OB_FONT {
        return Some(GeneratorKind::VertsFont);
    }
    if object.object_type == OB_EMPTY
        && object.transflag & OB_DUPLICOLLECTION != 0
        && object.instance_collection.is_some()
    {
        return Some(GeneratorKind::Collection);
    }
    if has_geometry_instances {
        return Some(GeneratorKind::GeometrySet);
    }
    if object.transflag & OB_DUPLIPARTS != 0 {
        return Some(GeneratorKind::Particles);
    }
    if object.transflag & OB_DUPLIVERTS != 0 {
        if object.object_type == OB_MESH {
            return Some(GeneratorKind::Verts);
        }
    } else if object.transflag & OB_DUPLIFACES != 0 {
        if object.object_type == OB_MESH {
            return Some(GeneratorKind::Faces);
        }
    } else if object.transflag & OB_DUPLICOLLECTION != 0 {
        return Some(GeneratorKind::Collection);
    }
    None
}

fn init_context(
    scene: &Scene,
    state: &mut DupliState,
    object: usize,
    space_mat: Option<Mat4>,
) -> DupliContext {
    let mut ctx = DupliContext {
        root_object: object,
        object,
        collection: None,
        space_mat: space_mat.unwrap_or(MAT4_IDENTITY),
        level: 0,
        persistent_id: [0; MAX_DUPLI_RECUR],
        instance_idx: [0; MAX_DUPLI_RECUR],
        instance_attributes: Default::default(),
        generator: None,
        preview_instance_index: -1,
    };
    ctx.generator = get_dupli_generator(scene, &ctx, state.eval_mode);
    if let Some(generator) = ctx.generator {
        if generator != GeneratorKind::GeometrySet {
            state.gen_type_stack.push(generator.type_code());
        }
    }
    ctx
}

/// Sub-context for recursion; `None` at the recursion ceiling.
fn copy_dupli_context(
    scene: &Scene,
    state: &mut DupliState,
    ctx: &DupliContext,
    object: usize,
    mat: Option<&Mat4>,
    index: i32,
    attributes: Option<(HashMap<String, Vec<[f32; 4]>>, usize)>,
    instance_index: i64,
) -> Option<DupliContext> {
    let mut sub = ctx.clone();
    if ctx.generator == Some(GeneratorKind::Collection) {
        sub.collection = scene.objects[ctx.object].instance_collection;
    }
    sub.object = object;
    if let Some(mat) = mat {
        sub.space_mat = mat4_mul(&ctx.space_mat, mat);
    }
    if sub.level < MAX_DUPLI_RECUR {
        sub.persistent_id[sub.level] = index;
        sub.instance_idx[sub.level] = instance_index;
        sub.instance_attributes[sub.level] = attributes;
    }
    sub.level += 1;
    if sub.level == MAX_DUPLI_RECUR - 1 {
        state.warnings.push(format!(
            "Maximum instance recursion level reached in \"{}\" object.",
            scene.objects[object].name
        ));
        return None;
    }
    sub.generator = get_dupli_generator(scene, &sub, state.eval_mode);
    if let Some(generator) = sub.generator {
        if generator != GeneratorKind::GeometrySet {
            state.gen_type_stack.push(generator.type_code());
        }
    }
    Some(sub)
}

fn pop_gen_type(state: &mut DupliState, generator: Option<GeneratorKind>) {
    if let Some(generator) = generator {
        if generator != GeneratorKind::GeometrySet && !state.gen_type_stack.is_empty() {
            state.gen_type_stack.pop();
        }
    }
}

fn make_dupli(
    scene: &Scene,
    state: &mut DupliState,
    ctx: &DupliContext,
    object: usize,
    mat: &Mat4,
    index: i32,
    attributes: Option<(HashMap<String, Vec<[f32; 4]>>, usize)>,
) -> usize {
    let mut persistent_id = [i32::MAX; MAX_DUPLI_RECUR];
    persistent_id[0] = index;
    for i in 1..=ctx.level.min(MAX_DUPLI_RECUR - 1) {
        persistent_id[i] = ctx.persistent_id[ctx.level - i];
    }
    let mut instance_attributes = Vec::new();
    if let Some(source) = attributes {
        instance_attributes.push(source);
    }
    for i in (0..ctx.level.min(MAX_DUPLI_RECUR)).rev() {
        if let Some(source) = &ctx.instance_attributes[i] {
            instance_attributes.push(source.clone());
        }
    }
    let mut random_id = hash_string(&scene.objects[object].name);
    if persistent_id[0] != i32::MAX {
        for i in 0..=ctx.level.min(MAX_DUPLI_RECUR - 1) {
            random_id = hash_int_2d(random_id, persistent_id[i] as u32);
        }
    } else {
        random_id = hash_int_2d(random_id, 0);
    }
    if ctx.root_object != object {
        random_id ^= hash_int(hash_string(&scene.objects[ctx.root_object].name));
    }
    state.duplilist.push(DupliObject {
        object,
        component: None,
        mat: mat4_mul(&ctx.space_mat, mat),
        dupli_type: if ctx.generator.is_none() {
            0
        } else {
            state.gen_type_stack.last().copied().unwrap_or(0)
        },
        level: ctx.level,
        persistent_id,
        random_id,
        no_draw: scene.objects[object].data_is_metaball,
        orco: [0.0; 3],
        uv: [0.0; 2],
        particle_system: None,
        preview_instance_index: ctx.preview_instance_index,
        instance_attributes,
    });
    state.duplilist.len() - 1
}

fn make_recursive_duplis(
    scene: &Scene,
    state: &mut DupliState,
    ctx: &DupliContext,
    object: usize,
    space_mat: &Mat4,
    index: i32,
    attributes: Option<(HashMap<String, Vec<[f32; 4]>>, usize)>,
    instance_index: i64,
) {
    if state.instance_stack.contains(&object) {
        state.warnings.push(format!(
            "'{}' object is trying to instance itself.",
            scene.objects[object].name
        ));
        return;
    }
    if ctx.level >= MAX_DUPLI_RECUR {
        return;
    }
    let Some(sub) = copy_dupli_context(
        scene,
        state,
        ctx,
        object,
        Some(space_mat),
        index,
        attributes,
        instance_index,
    ) else {
        return;
    };
    if sub.generator.is_some() {
        state.instance_stack.push(object);
        run_generator(scene, state, &sub);
        state.instance_stack.pop();
        pop_gen_type(state, sub.generator);
    }
}

fn is_child(scene: &Scene, object: usize, parent: usize) -> bool {
    let mut current = scene.objects[object].parent;
    while let Some(candidate) = current {
        if candidate == parent {
            return true;
        }
        current = scene.objects[candidate].parent;
    }
    false
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ChildKind {
    Verts,
    Faces,
}

/// Invoke `kind` generation for every child of the context object.
fn make_child_duplis(scene: &Scene, state: &mut DupliState, ctx: &DupliContext, kind: ChildKind) {
    let candidates: Vec<usize> = match ctx.collection {
        Some(collection) => scene.collections[collection].objects.clone(),
        None => (0..scene.objects.len()).collect(),
    };
    for (persistent_id, child) in candidates.into_iter().enumerate() {
        if Some(child) == scene.edit_object || !is_child(scene, child, ctx.object) {
            continue;
        }
        let Some(sub) = copy_dupli_context(
            scene,
            state,
            ctx,
            ctx.object,
            None,
            persistent_id as i32,
            None,
            0,
        ) else {
            continue;
        };
        if scene.objects[child].object_type != OB_MBALL {
            state.no_render_objects.insert(child);
        }
        match kind {
            ChildKind::Verts => make_child_duplis_verts(scene, state, &sub, child),
            ChildKind::Faces => make_child_duplis_faces(scene, state, &sub, child),
        }
        pop_gen_type(state, sub.generator);
    }
}

fn child_inverse(scene: &Scene, ctx: &DupliContext, child: usize) -> Mat4 {
    mat4_mul(
        &scene.objects[child].world_to_object(),
        &scene.objects[ctx.object].object_to_world,
    )
}

fn vertex_dupli(
    scene: &Scene,
    state: &mut DupliState,
    ctx: &DupliContext,
    child: usize,
    child_imat: &Mat4,
    index: i32,
    co: [f32; 3],
    normal: [f32; 3],
    use_rotation: bool,
) -> usize {
    let child_object = &scene.objects[child];
    let mut obmat = get_duplivert_transform(
        co,
        normal,
        use_rotation,
        child_object.track_axis,
        child_object.up_axis,
    );
    let offset = transform_direction3(child_imat, [obmat[3][0], obmat[3][1], obmat[3][2]]);
    obmat[3] = [offset[0], offset[1], offset[2], 1.0];
    obmat = mat4_mul(&child_object.object_to_world, &obmat);
    let space_mat = mat4_mul(&obmat, &child_object.world_to_object());
    let dob = make_dupli(scene, state, ctx, child, &obmat, index, None);
    make_recursive_duplis(scene, state, ctx, child, &space_mat, index, None, 0);
    dob
}

fn make_child_duplis_verts(scene: &Scene, state: &mut DupliState, ctx: &DupliContext, child: usize) {
    let parent = &scene.objects[ctx.object];
    let Some(mesh) = &parent.mesh else { return };
    let use_rotation = parent.transflag & OB_DUPLIROT != 0;
    let child_imat = child_inverse(scene, ctx, child);
    let positions = mesh.edit_positions.as_ref().unwrap_or(&mesh.positions);
    let normals = mesh.edit_normals.as_ref().unwrap_or(&mesh.normals);
    for (i, co) in positions.iter().enumerate() {
        let normal = normals.get(i).copied().unwrap_or([0.0; 3]);
        let dob = vertex_dupli(scene, state, ctx, child, &child_imat, i as i32, *co, normal, use_rotation);
        if let Some(orco) = &mesh.orco {
            if let Some(value) = orco.get(i) {
                state.duplilist[dob].orco = *value;
            }
        } else if mesh.edit_positions.is_some() {
            if let Some(value) = mesh.positions.get(i) {
                state.duplilist[dob].orco = *value;
            }
        }
    }
}

fn make_duplis_verts(scene: &Scene, state: &mut DupliState, ctx: &DupliContext) {
    if scene.objects[ctx.object].mesh.is_none() {
        return;
    }
    make_child_duplis(scene, state, ctx, ChildKind::Verts);
}

fn face_dupli(
    scene: &Scene,
    state: &mut DupliState,
    ctx: &DupliContext,
    child: usize,
    child_imat: &Mat4,
    index: i32,
    coords: &[[f32; 3]],
) -> usize {
    let parent = &scene.objects[ctx.object];
    let use_scale = parent.transflag & OB_DUPLIFACES_SCALE != 0;
    let child_object = &scene.objects[child];
    let mut obmat = get_dupliface_transform(coords, use_scale, parent.instance_faces_scale);
    let offset = transform_direction3(child_imat, [obmat[3][0], obmat[3][1], obmat[3][2]]);
    obmat[3] = [offset[0], offset[1], offset[2], 1.0];
    // Parent-inverse rotation correction, as upstream.
    let mut parentinv_rotation = child_object.parentinv;
    parentinv_rotation[3] = [0.0, 0.0, 0.0, 1.0];
    obmat = mat4_mul(&parentinv_rotation, &obmat);
    obmat = mat4_mul(&child_object.object_to_world, &obmat);
    let space_mat = mat4_mul(&obmat, &child_object.world_to_object());
    let dob = make_dupli(scene, state, ctx, child, &obmat, index, None);
    make_recursive_duplis(scene, state, ctx, child, &space_mat, index, None, 0);
    dob
}

fn make_child_duplis_faces(scene: &Scene, state: &mut DupliState, ctx: &DupliContext, child: usize) {
    let parent = &scene.objects[ctx.object];
    let Some(mesh) = &parent.mesh else { return };
    let child_imat = child_inverse(scene, ctx, child);
    let positions = mesh.edit_positions.as_ref().unwrap_or(&mesh.positions);
    let mut corner = 0usize;
    for (face_i, face) in mesh.faces.iter().enumerate() {
        let coords: Vec<[f32; 3]> = face
            .iter()
            .filter_map(|&v| positions.get(v).copied())
            .collect();
        if coords.len() == face.len() && !coords.is_empty() {
            let dob = face_dupli(scene, state, ctx, child, &child_imat, face_i as i32, &coords);
            let weight = 1.0 / face.len() as f32;
            if let Some(orco) = &mesh.orco {
                let mut sum = [0.0f32; 3];
                for &v in face {
                    if let Some(value) = orco.get(v) {
                        sum = add(sum, scale_v(*value, weight));
                    }
                }
                state.duplilist[dob].orco = sum;
            }
            if let Some(uvs) = &mesh.corner_uvs {
                let mut sum = [0.0f32; 2];
                for k in 0..face.len() {
                    if let Some(uv) = uvs.get(corner + k) {
                        sum[0] += uv[0] * weight;
                        sum[1] += uv[1] * weight;
                    }
                }
                state.duplilist[dob].uv = sum;
            }
        }
        corner += face.len();
    }
}

fn make_duplis_faces(scene: &Scene, state: &mut DupliState, ctx: &DupliContext) {
    if scene.objects[ctx.object].mesh.is_none() {
        return;
    }
    make_child_duplis(scene, state, ctx, ChildKind::Faces);
}

fn make_duplis_collection(scene: &Scene, state: &mut DupliState, ctx: &DupliContext) {
    let object = &scene.objects[ctx.object];
    let Some(collection_index) = object.instance_collection else {
        return;
    };
    let collection = &scene.collections[collection_index];
    let mut collection_mat = mat4_translation(scale_v(collection.instance_offset, -1.0));
    collection_mat = mat4_mul(&object.object_to_world, &collection_mat);
    for (base_id, &member) in collection.objects.iter().enumerate() {
        if member == ctx.object {
            continue;
        }
        if let Some(include) = &state.include_objects {
            if !include.contains(&member) {
                continue;
            }
        }
        let mat = mat4_mul(&collection_mat, &scene.objects[member].object_to_world);
        make_dupli(scene, state, ctx, member, &mat, base_id as i32, None);
        make_recursive_duplis(scene, state, ctx, member, &collection_mat, base_id as i32, None, 0);
    }
}

/// Find the family object for a character: name is family + character.
pub fn find_family_object(scene: &Scene, family: &str, ch: char) -> Option<usize> {
    let suffix: String = std::iter::once(ch).collect();
    scene.objects.iter().position(|object| {
        object.name.len() == family.len() + suffix.len()
            && object.name.starts_with(family)
            && object.name[family.len()..] == suffix
    })
}

fn make_duplis_font(scene: &Scene, state: &mut DupliState, ctx: &DupliContext) {
    if ctx.collection.is_some() {
        return;
    }
    let parent = &scene.objects[ctx.object];
    let Some(font) = &parent.font else { return };
    let mut cache: HashMap<char, Option<usize>> = HashMap::new();
    for (i, ch) in font.text.iter().enumerate() {
        let Some(char_trans) = font.char_trans.get(i) else { break };
        let member = *cache
            .entry(*ch)
            .or_insert_with(|| find_family_object(scene, &font.family, *ch));
        let Some(member) = member else { continue };
        let mut vec = [
            font.fsize * (char_trans.offset[0] - font.offset[0]),
            font.fsize * (char_trans.offset[1] - font.offset[1]),
            0.0,
        ];
        vec = transform_point(&parent.object_to_world, vec);
        let mut obmat = parent.object_to_world;
        if char_trans.rotate != 0.0 {
            obmat[3] = [0.0, 0.0, 0.0, 1.0];
            let (sin, cos) = (-char_trans.rotate).sin_cos();
            let rotation: Mat4 = [
                [cos, sin, 0.0, 0.0],
                [-sin, cos, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ];
            obmat = mat4_mul(&obmat, &rotation);
        }
        obmat[3] = [vec[0], vec[1], vec[2], 1.0];
        make_dupli(scene, state, ctx, member, &obmat, i as i32, None);
    }
}

fn component_is_suppressed(object_type: i16, component: ComponentKind, is_instance: bool) -> bool {
    if is_instance {
        return false;
    }
    match component {
        ComponentKind::Mesh => object_type == OB_MESH,
        ComponentKind::Volume => object_type == OB_VOLUME,
        ComponentKind::Curves | ComponentKind::LegacyCurve => {
            matches!(object_type, OB_CURVES_LEGACY | OB_FONT | OB_CURVES)
        }
        ComponentKind::PointCloud => object_type == OB_POINTCLOUD,
        ComponentKind::GreasePencil => object_type == OB_GREASE_PENCIL,
    }
}

fn make_duplis_geometry_set_impl(
    scene: &Scene,
    state: &mut DupliState,
    ctx: &DupliContext,
    geometry_set: &GeometrySet,
    is_instance: bool,
) {
    let object = &scene.objects[ctx.object];
    let mut component_index = 0i32;
    for &component in &geometry_set.components {
        if !component_is_suppressed(object.object_type, component, is_instance) {
            let dob = make_dupli(
                scene,
                state,
                ctx,
                ctx.object,
                &object.object_to_world,
                component_index,
                None,
            );
            state.duplilist[dob].component = Some(component);
        }
        component_index += 1;
    }
    let Some(instances) = &geometry_set.instances else {
        return;
    };
    // When components also produced duplis, instances live one level deeper.
    let owned_ctx;
    let instances_ctx = if component_index > 0
        && geometry_set
            .components
            .iter()
            .any(|&c| !component_is_suppressed(object.object_type, c, is_instance))
    {
        match copy_dupli_context(scene, state, ctx, ctx.object, None, component_index, None, 0) {
            Some(sub) => {
                owned_ctx = sub;
                &owned_ctx
            }
            None => return,
        }
    } else {
        ctx
    };
    for (i, transform) in instances.transforms.iter().enumerate() {
        let handle = instances.reference_handles.get(i).copied().unwrap_or(-1);
        let Some(reference) = usize::try_from(handle)
            .ok()
            .and_then(|h| instances.references.get(h))
        else {
            continue;
        };
        let id = instances.unique_ids.get(i).copied().unwrap_or(i as i32);
        let attributes = Some((instances.attributes.clone(), i));
        match reference {
            InstanceReference::Object(member) => {
                let member = *member;
                let matrix = mat4_mul(&object.object_to_world, transform);
                make_dupli(scene, state, instances_ctx, member, &matrix, id, attributes.clone());
                let space = mat4_mul(transform, &scene.objects[member].world_to_object());
                make_recursive_duplis(
                    scene,
                    state,
                    instances_ctx,
                    member,
                    &space,
                    id,
                    attributes,
                    i as i64,
                );
            }
            InstanceReference::Collection(collection_index) => {
                let collection = &scene.collections[*collection_index];
                let mut collection_matrix =
                    mat4_translation(scale_v(collection.instance_offset, -1.0));
                collection_matrix = mat4_mul(transform, &collection_matrix);
                collection_matrix = mat4_mul(&object.object_to_world, &collection_matrix);
                let Some(sub) = copy_dupli_context(
                    scene,
                    state,
                    instances_ctx,
                    instances_ctx.object,
                    None,
                    id,
                    attributes,
                    i as i64,
                ) else {
                    continue;
                };
                let mut object_id = 0i32;
                for &member in &collection.objects {
                    if member == ctx.object {
                        continue;
                    }
                    let matrix = mat4_mul(&collection_matrix, &scene.objects[member].object_to_world);
                    make_dupli(scene, state, &sub, member, &matrix, object_id, None);
                    object_id += 1;
                }
                pop_gen_type(state, sub.generator);
            }
            InstanceReference::Geometry(inner) => {
                let Some(mut sub) = copy_dupli_context(
                    scene,
                    state,
                    instances_ctx,
                    instances_ctx.object,
                    Some(transform),
                    id,
                    attributes,
                    i as i64,
                ) else {
                    continue;
                };
                sub.space_mat = mat4_mul(&instances_ctx.space_mat, &object.object_to_world);
                sub.space_mat = mat4_mul(&sub.space_mat, transform);
                make_duplis_geometry_set_impl(scene, state, &sub, inner, true);
                pop_gen_type(state, sub.generator);
            }
        }
    }
    if !std::ptr::eq(instances_ctx, ctx) {
        pop_gen_type(state, instances_ctx.generator);
    }
}

fn make_duplis_geometry_set(scene: &Scene, state: &mut DupliState, ctx: &DupliContext) {
    if let Some(geometry_set) = &scene.objects[ctx.object].geometry_set {
        let geometry_set = geometry_set.clone();
        make_duplis_geometry_set_impl(scene, state, ctx, &geometry_set, false);
    }
}

struct SimpleRng(u32);
impl SimpleRng {
    fn next_u32(&mut self) -> u32 {
        // xorshift32; deterministic per particle-system seed.
        let mut x = if self.0 == 0 { 0x9e37_79b9 } else { self.0 };
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    fn next_below(&mut self, bound: usize) -> usize {
        if bound == 0 {
            0
        } else {
            (self.next_u32() as usize) % bound
        }
    }
}

fn make_duplis_particle_system(
    scene: &Scene,
    state: &mut DupliState,
    ctx: &DupliContext,
    psys_index: usize,
) {
    let parent = &scene.objects[ctx.object];
    let Some(psys) = parent.particle_systems.get(psys_index) else {
        return;
    };
    if !psys.enabled {
        return;
    }
    let for_render = state.eval_mode == DAG_EVAL_RENDER;
    let mut no_draw_flag = PARS_UNEXIST;
    if !for_render {
        no_draw_flag |= PARS_NO_DISP;
    }
    if !(for_render || psys.draw_as == PART_DRAW_REND) {
        return;
    }
    if psys.particle_type == PART_HAIR && psys.flag & PSYS_HAIR_DONE == 0 {
        return;
    }
    // Resolve the instanced object list.
    let mut collection_objects: Vec<usize> = Vec::new();
    if psys.render_as == PART_DRAW_OB {
        match psys.instance_object {
            None => return,
            Some(member) if member == ctx.object => return,
            Some(member) => collection_objects.push(member),
        }
    } else if psys.render_as == PART_DRAW_GR {
        let Some(collection_index) = psys.instance_collection else {
            return;
        };
        let members = &scene.collections[collection_index].objects;
        if members.contains(&ctx.object) {
            return;
        }
        if psys.use_collection_count {
            for &(member, count) in &psys.instance_weights {
                for _ in 0..count.max(0) {
                    collection_objects.push(member);
                }
            }
        } else {
            collection_objects = members.clone();
        }
        if collection_objects.is_empty() {
            return;
        }
    } else {
        return;
    }
    let use_whole_collection =
        psys.render_as == PART_DRAW_GR && psys.draw_flags & PART_DRAW_WHOLE_GR != 0;
    let mut rng = SimpleRng(31_415_926u32.wrapping_add(psys.seed as u32));
    let has_children = psys.particles.iter().any(|p| p.is_child);

    for (particle_i, particle) in psys.particles.iter().enumerate() {
        if particle.is_child {
            if particle.flag & no_draw_flag != 0 {
                continue;
            }
        } else if has_children && psys.draw_flags & PART_DRAW_PARENT == 0 {
            continue;
        } else if particle.flag & no_draw_flag != 0 {
            continue;
        }
        let size_scale = particle.size * particle.scale;
        if use_whole_collection {
            let collection_index = psys.instance_collection.unwrap();
            let offset = scene.collections[collection_index].instance_offset;
            for &member in &scene.collections[collection_index].objects {
                let mut tmat = scene.objects[member].object_to_world;
                tmat[3][0] -= offset[0];
                tmat[3][1] -= offset[1];
                tmat[3][2] -= offset[2];
                for col in 0..3 {
                    for row in 0..3 {
                        tmat[col][row] *= size_scale;
                    }
                }
                tmat[3][0] *= size_scale;
                tmat[3][1] *= size_scale;
                tmat[3][2] *= size_scale;
                tmat = mat4_mul(&particle.mat, &tmat);
                let dob = make_dupli(scene, state, ctx, member, &tmat, particle_i as i32, None);
                state.duplilist[dob].particle_system = Some(psys_index);
                state.duplilist[dob].uv = particle.uv;
                state.duplilist[dob].orco = particle.orco;
            }
            continue;
        }
        let member = if collection_objects.len() == 1 {
            collection_objects[0]
        } else if psys.draw_flags & PART_DRAW_RAND_GR != 0 {
            collection_objects[rng.next_below(collection_objects.len())]
        } else {
            collection_objects[particle_i % collection_objects.len()]
        };
        let mut tmat = particle.mat;
        if psys.draw_flags & PART_DRAW_ROTATE_OB == 0 {
            // Keep only translation from the particle transform.
            let loc = [tmat[3][0], tmat[3][1], tmat[3][2]];
            tmat = mat4_translation(loc);
        }
        if psys.draw_flags & PART_DRAW_NO_SCALE_OB == 0 {
            for col in 0..3 {
                for row in 0..3 {
                    tmat[col][row] *= size_scale;
                }
            }
        }
        if psys.draw_flags & PART_DRAW_GLOBAL_OB == 0 {
            tmat = mat4_mul(&tmat, &scene.objects[member].object_to_world);
        }
        let dob = make_dupli(scene, state, ctx, member, &tmat, particle_i as i32, None);
        state.duplilist[dob].particle_system = Some(psys_index);
        state.duplilist[dob].uv = particle.uv;
        state.duplilist[dob].orco = particle.orco;
    }
}

fn make_duplis_particles(scene: &Scene, state: &mut DupliState, ctx: &DupliContext) {
    for psys_index in 0..scene.objects[ctx.object].particle_systems.len() {
        let Some(sub) = copy_dupli_context(
            scene,
            state,
            ctx,
            ctx.object,
            None,
            psys_index as i32,
            None,
            0,
        ) else {
            continue;
        };
        make_duplis_particle_system(scene, state, &sub, psys_index);
        pop_gen_type(state, sub.generator);
    }
}

fn run_generator(scene: &Scene, state: &mut DupliState, ctx: &DupliContext) {
    match ctx.generator {
        Some(GeneratorKind::Collection) => make_duplis_collection(scene, state, ctx),
        Some(GeneratorKind::Verts) => make_duplis_verts(scene, state, ctx),
        Some(GeneratorKind::VertsFont) => make_duplis_font(scene, state, ctx),
        Some(GeneratorKind::Faces) => make_duplis_faces(scene, state, ctx),
        Some(GeneratorKind::Particles) => make_duplis_particles(scene, state, ctx),
        Some(GeneratorKind::GeometrySet) => make_duplis_geometry_set(scene, state, ctx),
        None => {}
    }
}

pub struct DupliResult {
    pub duplis: Vec<DupliObject>,
    pub warnings: Vec<String>,
    pub no_render_objects: HashSet<usize>,
}

fn run_duplilist(
    scene: &Scene,
    object: usize,
    eval_mode: i32,
    space_mat: Option<Mat4>,
    include_objects: Option<HashSet<usize>>,
    preview_geometry: Option<&GeometrySet>,
) -> DupliResult {
    let mut state = DupliState {
        eval_mode,
        instance_stack: vec![object],
        gen_type_stack: vec![0],
        include_objects,
        duplilist: Vec::new(),
        warnings: Vec::new(),
        no_render_objects: HashSet::new(),
    };
    let ctx = init_context(scene, &mut state, object, space_mat);
    if let Some(geometry) = preview_geometry {
        make_duplis_geometry_set_impl(scene, &mut state, &ctx, geometry, false);
    } else if ctx.generator.is_some() {
        run_generator(scene, &mut state, &ctx);
    }
    DupliResult {
        duplis: state.duplilist,
        warnings: state.warnings,
        no_render_objects: state.no_render_objects,
    }
}

pub fn object_duplilist(scene: &Scene, object: usize, eval_mode: i32) -> DupliResult {
    run_duplilist(scene, object, eval_mode, None, None, None)
}

pub fn object_duplilist_preview(
    scene: &Scene,
    object: usize,
    eval_mode: i32,
    viewer_geometry: Option<&GeometrySet>,
) -> DupliResult {
    run_duplilist(scene, object, eval_mode, None, None, viewer_geometry)
}

/// Legacy instances: top-level duplis converted to reference handles,
/// object-relative transforms and packed IDs. Empty for geometry-set
/// generators, which are not legacy instances.
pub struct LegacyInstances {
    pub transforms: Vec<Mat4>,
    pub reference_handles: Vec<i32>,
    pub referenced_objects: Vec<usize>,
    pub ids: Vec<i32>,
}

pub fn object_duplilist_legacy_instances(
    scene: &Scene,
    object: usize,
    eval_mode: i32,
) -> LegacyInstances {
    let empty = LegacyInstances {
        transforms: Vec::new(),
        reference_handles: Vec::new(),
        referenced_objects: Vec::new(),
        ids: Vec::new(),
    };
    let probe_ctx = DupliContext {
        root_object: object,
        object,
        collection: None,
        space_mat: MAT4_IDENTITY,
        level: 0,
        persistent_id: [0; MAX_DUPLI_RECUR],
        instance_idx: [0; MAX_DUPLI_RECUR],
        instance_attributes: Default::default(),
        generator: None,
        preview_instance_index: -1,
    };
    let generator = get_dupli_generator(scene, &probe_ctx, eval_mode);
    if generator == Some(GeneratorKind::GeometrySet) {
        return empty;
    }
    let result = object_duplilist(scene, object, eval_mode);
    let is_particle = generator == Some(GeneratorKind::Particles);
    let level_to_use = if is_particle { 1 } else { 0 };
    let world_to_object = scene.objects[object].world_to_object();
    let mut legacy = empty;
    for dob in result.duplis.iter().filter(|d| d.level == level_to_use) {
        let handle = match legacy.referenced_objects.iter().position(|&o| o == dob.object) {
            Some(i) => i,
            None => {
                legacy.referenced_objects.push(dob.object);
                legacy.referenced_objects.len() - 1
            }
        };
        legacy.transforms.push(mat4_mul(&world_to_object, &dob.mat));
        legacy.reference_handles.push(handle as i32);
        // Upstream packs the two persistent-ID slots as
        // (system slot << 26) + particle slot.
        let id = if is_particle {
            (dob.persistent_id[0] << 26) + dob.persistent_id[1]
        } else {
            dob.persistent_id[0]
        };
        legacy.ids.push(id);
    }
    legacy
}

fn find_geonode_attribute_rgba(dupli: &DupliObject, name: &str) -> Option<[f32; 4]> {
    for (attributes, index) in &dupli.instance_attributes {
        if let Some(values) = attributes.get(name) {
            if let Some(value) = values.get(*index) {
                return Some(*value);
            }
        }
    }
    None
}

/// RGBA attribute lookup order: particle settings, instance
/// attributes, dupli parent, object, object data.
pub fn object_dupli_find_rgba_attribute(
    scene: &Scene,
    object: Option<usize>,
    dupli: Option<&DupliObject>,
    dupli_parent: Option<usize>,
    name: &str,
) -> Option<[f32; 4]> {
    if let Some(dupli) = dupli {
        if let Some(psys_index) = dupli.particle_system {
            if let Some(parent) = dupli_parent.or(object) {
                if let Some(psys) = scene.objects[parent].particle_systems.get(psys_index) {
                    if let Some(value) = find_property_rgba(&psys.settings_properties, name) {
                        return Some(value);
                    }
                }
            }
        }
        if let Some(value) = find_geonode_attribute_rgba(dupli, name) {
            return Some(value);
        }
    }
    if let Some(parent) = dupli_parent {
        if let Some(value) = find_property_rgba(&scene.objects[parent].properties, name) {
            return Some(value);
        }
    }
    if let Some(object) = object {
        if let Some(value) = find_property_rgba(&scene.objects[object].properties, name) {
            return Some(value);
        }
        if let Some(value) = find_property_rgba(&scene.objects[object].data_properties, name) {
            return Some(value);
        }
    }
    None
}

pub fn view_layer_find_rgba_attribute(scene: &Scene, name: &str) -> Option<[f32; 4]> {
    if let Some(layer) = &scene.view_layer_properties {
        if let Some(value) = find_property_rgba(layer, name) {
            return Some(value);
        }
    }
    if let Some(value) = find_property_rgba(&scene.properties, name) {
        return Some(value);
    }
    if let Some(world) = &scene.world_properties {
        if let Some(value) = find_property_rgba(world, name) {
            return Some(value);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene_with_collection() -> Scene {
        let mut scene = Scene::default();
        let mut empty = Object::new("Empty", OB_EMPTY);
        empty.transflag = OB_DUPLICOLLECTION;
        empty.instance_collection = Some(0);
        empty.object_to_world = mat4_translation([10.0, 0.0, 0.0]);
        let mut member = Object::new("Member", OB_MESH);
        member.object_to_world = mat4_translation([1.0, 2.0, 0.0]);
        scene.objects = vec![empty, member];
        scene.collections = vec![Collection {
            name: "Col".to_owned(),
            instance_offset: [1.0, 0.0, 0.0],
            objects: vec![1],
        }];
        scene
    }

    #[test]
    fn collection_instances_apply_offset() {
        let scene = scene_with_collection();
        let result = object_duplilist(&scene, 0, DAG_EVAL_VIEWPORT);
        assert_eq!(result.duplis.len(), 1);
        assert_eq!(result.duplis[0].object, 1);
        // 10 (empty) - 1 (offset) + 1 (member) = 10 on X, 2 on Y.
        assert_eq!(result.duplis[0].mat[3], [10.0, 2.0, 0.0, 1.0]);
        assert_eq!(result.duplis[0].dupli_type, OB_DUPLICOLLECTION as i16);
        assert_eq!(result.duplis[0].persistent_id[0], 0);
        assert_eq!(result.duplis[0].persistent_id[1], i32::MAX);
    }

    #[test]
    fn vertex_instances_place_children() {
        let mut scene = Scene::default();
        let mut parent = Object::new("Parent", OB_MESH);
        parent.transflag = OB_DUPLIVERTS;
        parent.mesh = Some(MeshData {
            positions: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
            normals: vec![[0.0, 0.0, 1.0]; 2],
            ..Default::default()
        });
        let mut child = Object::new("Child", OB_MESH);
        child.parent = Some(0);
        scene.objects = vec![parent, child];
        let result = object_duplilist(&scene, 0, DAG_EVAL_VIEWPORT);
        assert_eq!(result.duplis.len(), 2);
        assert_eq!(result.duplis[1].mat[3][0], 2.0);
        assert!(result.no_render_objects.contains(&1));
    }

    #[test]
    fn face_instance_centroid_and_scale() {
        let coords = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0], [0.0, 2.0, 0.0]];
        let mat = get_dupliface_transform(&coords, true, 0.5);
        assert_eq!(mat[3], [1.0, 1.0, 0.0, 1.0]);
        // sqrt(area=4) * 0.5 = 1 scale on X axis.
        assert!((mat[0][0] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn geometry_set_instances_and_attribute_lookup() {
        let mut scene = Scene::default();
        let mut parent = Object::new("Parent", OB_MESH);
        let mut attributes = HashMap::new();
        attributes.insert("tint".to_owned(), vec![[1.0, 0.0, 0.0, 1.0]]);
        parent.geometry_set = Some(GeometrySet {
            name: "Geo".to_owned(),
            components: vec![ComponentKind::Mesh],
            instances: Some(Instances {
                transforms: vec![mat4_translation([3.0, 0.0, 0.0])],
                reference_handles: vec![0],
                references: vec![InstanceReference::Object(1)],
                unique_ids: vec![7],
                attributes,
            }),
        });
        scene.objects = vec![parent, Object::new("Instanced", OB_MESH)];
        let result = object_duplilist(&scene, 0, DAG_EVAL_VIEWPORT);
        // Mesh component suppressed for mesh object; one instance remains.
        assert_eq!(result.duplis.len(), 1);
        assert_eq!(result.duplis[0].mat[3][0], 3.0);
        assert_eq!(result.duplis[0].persistent_id[0], 7);
        let rgba = object_dupli_find_rgba_attribute(&scene, Some(0), Some(&result.duplis[0]), None, "tint");
        assert_eq!(rgba, Some([1.0, 0.0, 0.0, 1.0]));
        // Geometry-set generators produce no legacy instances.
        let legacy = object_duplilist_legacy_instances(&scene, 0, DAG_EVAL_VIEWPORT);
        assert!(legacy.transforms.is_empty());
    }

    #[test]
    fn particle_instances_and_legacy_ids() {
        let mut scene = Scene::default();
        let mut emitter = Object::new("Emitter", OB_MESH);
        emitter.transflag = OB_DUPLIPARTS;
        emitter.particle_systems = vec![ParticleSystemData {
            instance_object: Some(1),
            particles: vec![
                ParticleInstance {
                    mat: mat4_translation([0.0, 0.0, 1.0]),
                    size: 2.0,
                    scale: 1.0,
                    flag: 0,
                    is_child: false,
                    uv: [0.5, 0.5],
                    orco: [0.0; 3],
                },
                ParticleInstance {
                    mat: MAT4_IDENTITY,
                    size: 1.0,
                    scale: 1.0,
                    flag: PARS_UNEXIST,
                    is_child: false,
                    uv: [0.0; 2],
                    orco: [0.0; 3],
                },
            ],
            ..Default::default()
        }];
        scene.objects = vec![emitter, Object::new("Pebble", OB_MESH)];
        let result = object_duplilist(&scene, 0, DAG_EVAL_VIEWPORT);
        assert_eq!(result.duplis.len(), 1);
        assert_eq!(result.duplis[0].mat[3][2], 1.0);
        assert_eq!(result.duplis[0].uv, [0.5, 0.5]);
        let legacy = object_duplilist_legacy_instances(&scene, 0, DAG_EVAL_VIEWPORT);
        assert_eq!(legacy.ids, vec![0]);
        assert_eq!(legacy.referenced_objects, vec![1]);
    }

    #[test]
    fn font_family_instances() {
        let mut scene = Scene::default();
        let mut text = Object::new("Text", OB_FONT);
        text.transflag = OB_DUPLIVERTS;
        text.font = Some(FontData {
            family: "Fam".to_owned(),
            text: vec!['A', 'B', 'A'],
            char_trans: vec![
                CharTrans { offset: [0.0, 0.0], rotate: 0.0 },
                CharTrans { offset: [1.0, 0.0], rotate: 0.0 },
                CharTrans { offset: [2.0, 0.0], rotate: 0.0 },
            ],
            fsize: 1.0,
            offset: [0.0, 0.0],
        });
        scene.objects = vec![
            text,
            Object::new("FamA", OB_MESH),
            Object::new("FamB", OB_MESH),
        ];
        let result = object_duplilist(&scene, 0, DAG_EVAL_VIEWPORT);
        assert_eq!(result.duplis.len(), 3);
        assert_eq!(result.duplis[1].object, 2);
        assert_eq!(result.duplis[2].mat[3][0], 2.0);
    }

    #[test]
    fn self_instancing_is_rejected_with_warning() {
        let mut scene = scene_with_collection();
        scene.collections[0].objects = vec![0, 1];
        // Member instances the collection containing itself via empty:
        // make member a collection instancer of the same collection.
        scene.objects[1].object_type = OB_EMPTY;
        scene.objects[1].transflag = OB_DUPLICOLLECTION;
        scene.objects[1].instance_collection = Some(0);
        let result = object_duplilist(&scene, 0, DAG_EVAL_VIEWPORT);
        assert!(result.warnings.iter().any(|w| w.contains("instance itself")));
    }

    #[test]
    fn property_rgba_conversions() {
        let mut scene = Scene::default();
        let mut object = Object::new("Ob", OB_MESH);
        object.properties.insert("gain".to_owned(), PropertyValue::Float(0.5));
        object
            .data_properties
            .insert("rgb".to_owned(), PropertyValue::FloatArray(vec![0.1, 0.2, 0.3]));
        scene.objects = vec![object];
        assert_eq!(
            object_dupli_find_rgba_attribute(&scene, Some(0), None, None, "gain"),
            Some([0.5, 0.5, 0.5, 1.0])
        );
        assert_eq!(
            object_dupli_find_rgba_attribute(&scene, Some(0), None, None, "rgb"),
            Some([0.1, 0.2, 0.3, 1.0])
        );
        assert!(object_dupli_find_rgba_attribute(&scene, Some(0), None, None, "nope").is_none());
    }

    #[test]
    fn hash_helpers_are_deterministic() {
        assert_eq!(hash_string("Cube"), hash_string("Cube"));
        assert_ne!(hash_string("Cube"), hash_string("Sphere"));
        assert_ne!(hash_int_2d(1, 2), hash_int_2d(2, 1));
    }
}
