//! Legacy texture data-block handling: Tex/MTex defaults, texture
//! mapping matrix construction, colour mapping defaults, MTex slot
//! management on linestyle/particle/brush owners, and texture value
//! evaluation dispatch.
//!
//! Constants verified against DNA_texture_types.h,
//! DNA_material_types.h and DNA_linestyle_types.h.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/texture.cc";
pub const ORIGINAL_LINES: u32 = 677;
pub const STATUS: &str = "written-partial: blend IO, ID library/user-count, node-tree copy/localize, preview/icon and multitex_ext_safe sampling injected or reduced to ids; image pool fetch reduced to image-id collection";

pub const MAX_MTEX: usize = 18;
pub const TEX_NOISE: i16 = 7;
pub const TEX_IMAGE: i16 = 8;
pub const TEX_RGB: i32 = 1;
pub const PROJ_N: i8 = 0;
pub const PROJ_X: i8 = 1;
pub const PROJ_Y: i8 = 2;
pub const PROJ_Z: i8 = 3;
pub const MTEX_FLAT: i8 = 0;
pub const MTEX_BLEND: i16 = 0;
pub const MTEX_MUL: i16 = 1;
pub const TEXCO_ORCO: i16 = 1 << 0;
pub const TEXCO_UV: i16 = 1 << 4;
pub const TEXCO_STROKE: i16 = 16;
pub const MAP_COL: i16 = 1 << 0;
pub const MA_RAMP_BLEND: i32 = 0;
pub const TEXMAP_UNIT_MATRIX: i32 = 1 << 2;
pub const TEXMAP_TYPE_POINT: i8 = 0;
pub const TEXMAP_TYPE_TEXTURE: i8 = 1;
pub const TEXMAP_TYPE_VECTOR: i8 = 2;
pub const TEXMAP_TYPE_NORMAL: i8 = 3;

// --- 4x4 matrix, column-major like Blender's float[4][4] ---

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4(pub [[f32; 4]; 4]); // [column][row]
impl Mat4 {
    pub fn identity() -> Self {
        let mut m = [[0.0; 4]; 4];
        for i in 0..4 {
            m[i][i] = 1.0;
        }
        Self(m)
    }
    pub fn zero() -> Self {
        Self([[0.0; 4]; 4])
    }
    pub fn mul(&self, other: &Mat4) -> Mat4 {
        // self * other (apply other first)
        let mut r = [[0.0; 4]; 4];
        for c in 0..4 {
            for row in 0..4 {
                r[c][row] = (0..4).map(|k| self.0[k][row] * other.0[c][k]).sum();
            }
        }
        Mat4(r)
    }
    pub fn transpose(&self) -> Mat4 {
        let mut r = [[0.0; 4]; 4];
        for c in 0..4 {
            for row in 0..4 {
                r[c][row] = self.0[row][c];
            }
        }
        Mat4(r)
    }
    pub fn inverse(&self) -> Mat4 {
        // Gauss-Jordan on augmented matrix (row-major view).
        let mut a = [[0.0f64; 8]; 4];
        for row in 0..4 {
            for c in 0..4 {
                a[row][c] = self.0[c][row] as f64;
            }
            a[row][4 + row] = 1.0;
        }
        for col in 0..4 {
            let pivot = (col..4)
                .max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())
                .unwrap();
            a.swap(col, pivot);
            let d = a[col][col];
            if d == 0.0 {
                return Mat4::identity();
            }
            for j in 0..8 {
                a[col][j] /= d;
            }
            for row in 0..4 {
                if row != col {
                    let f = a[row][col];
                    for j in 0..8 {
                        a[row][j] -= f * a[col][j];
                    }
                }
            }
        }
        let mut r = [[0.0; 4]; 4];
        for row in 0..4 {
            for c in 0..4 {
                r[c][row] = a[row][4 + c] as f32;
            }
        }
        Mat4(r)
    }
    pub fn transform_point(&self, p: [f32; 3]) -> [f32; 3] {
        let mut out = [0.0; 3];
        for row in 0..3 {
            out[row] = self.0[0][row] * p[0]
                + self.0[1][row] * p[1]
                + self.0[2][row] * p[2]
                + self.0[3][row];
        }
        out
    }
}

fn size_to_mat4(size: [f32; 3]) -> Mat4 {
    let mut m = Mat4::identity();
    m.0[0][0] = size[0];
    m.0[1][1] = size[1];
    m.0[2][2] = size[2];
    m
}
fn euler_to_mat4(rot: [f32; 3]) -> Mat4 {
    // XYZ euler: R = Rz * Ry * Rx applied to column vectors is the
    // usual Blender convention for texture mapping purposes here.
    let (sx, cx) = rot[0].sin_cos();
    let (sy, cy) = rot[1].sin_cos();
    let (sz, cz) = rot[2].sin_cos();
    let rx = Mat4([
        [1.0, 0.0, 0.0, 0.0],
        [0.0, cx, sx, 0.0],
        [0.0, -sx, cx, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]);
    let ry = Mat4([
        [cy, 0.0, -sy, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [sy, 0.0, cy, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]);
    let rz = Mat4([
        [cz, sz, 0.0, 0.0],
        [-sz, cz, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]);
    rz.mul(&ry).mul(&rx)
}

// --- TexMapping ---

#[derive(Clone, Debug)]
pub struct TexMapping {
    pub loc: [f32; 3],
    pub rot: [f32; 3],
    pub size: [f32; 3],
    pub flag: i32,
    pub projx: i8,
    pub projy: i8,
    pub projz: i8,
    pub mapping: i8,
    pub kind: i8,
    pub mat: Mat4,
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub ob: Option<usize>,
}

pub fn bke_texture_mapping_default(texmap: &mut TexMapping, kind: i8) {
    *texmap = TexMapping {
        loc: [0.0; 3],
        rot: [0.0; 3],
        size: [1.0; 3],
        flag: 0,
        projx: PROJ_X,
        projy: PROJ_Y,
        projz: PROJ_Z,
        mapping: MTEX_FLAT,
        kind,
        mat: Mat4::identity(),
        min: [0.0; 3],
        max: [1.0; 3],
        ob: None,
    };
}
pub fn bke_texture_mapping_add(kind: i8) -> TexMapping {
    let mut m = TexMapping {
        loc: [0.0; 3],
        rot: [0.0; 3],
        size: [0.0; 3],
        flag: 0,
        projx: 0,
        projy: 0,
        projz: 0,
        mapping: 0,
        kind: 0,
        mat: Mat4::zero(),
        min: [0.0; 3],
        max: [0.0; 3],
        ob: None,
    };
    bke_texture_mapping_default(&mut m, kind);
    m
}

fn is_zero_v3(v: [f32; 3]) -> bool {
    v == [0.0; 3]
}
fn is_one_v3(v: [f32; 3]) -> bool {
    v == [1.0; 3]
}
fn signf(v: f32) -> f32 {
    if v < 0.0 {
        -1.0
    } else if v > 0.0 {
        1.0
    } else {
        0.0
    }
}

/// Build the mapping matrix. Faithful to the original, including its
/// quirk: the clamped `size` copy is computed but the unclamped
/// `texmap.size` is what feeds the scale matrix.
pub fn bke_texture_mapping_init(texmap: &mut TexMapping) {
    if texmap.projx == PROJ_X
        && texmap.projy == PROJ_Y
        && texmap.projz == PROJ_Z
        && is_zero_v3(texmap.loc)
        && is_zero_v3(texmap.rot)
        && is_one_v3(texmap.size)
    {
        texmap.mat = Mat4::identity();
        texmap.flag |= TEXMAP_UNIT_MATRIX;
        return;
    }
    let mut proj = Mat4::zero();
    proj.0[3][3] = 1.0;
    if texmap.projx != PROJ_N {
        proj.0[0][(texmap.projx - 1) as usize] = 1.0;
    }
    if texmap.projy != PROJ_N {
        proj.0[1][(texmap.projy - 1) as usize] = 1.0;
    }
    if texmap.projz != PROJ_N {
        proj.0[2][(texmap.projz - 1) as usize] = 1.0;
    }
    let mut size = texmap.size;
    if texmap.kind == TEXMAP_TYPE_TEXTURE || texmap.kind == TEXMAP_TYPE_NORMAL {
        for s in size.iter_mut() {
            if s.abs() < 1e-5 {
                *s = signf(*s) * 1e-5;
            }
        }
    }
    let _ = size; // see quirk note above
    let smat = size_to_mat4(texmap.size);
    let rmat = euler_to_mat4(texmap.rot);
    let mut tmat = Mat4::identity();
    tmat.0[3][0] = texmap.loc[0];
    tmat.0[3][1] = texmap.loc[1];
    tmat.0[3][2] = texmap.loc[2];

    let mat = if texmap.kind == TEXMAP_TYPE_TEXTURE {
        // Inverse transform applied to texture coordinates.
        tmat.mul(&rmat).mul(&smat).inverse()
    } else if texmap.kind == TEXMAP_TYPE_POINT {
        tmat.mul(&rmat).mul(&smat)
    } else if texmap.kind == TEXMAP_TYPE_VECTOR {
        rmat.mul(&smat)
    } else if texmap.kind == TEXMAP_TYPE_NORMAL {
        rmat.mul(&smat).inverse().transpose()
    } else {
        Mat4::identity()
    };
    // Projection last: mat = mat * proj in Blender's mul_m4_m4m4
    // convention (result applies proj first to the coordinate).
    texmap.mat = mat.mul(&proj);
    texmap.flag &= !TEXMAP_UNIT_MATRIX;
}

// --- ColorMapping / ColorBand ---

#[derive(Clone, Debug, Default)]
pub struct ColorBand {
    /// (position, rgba) stops.
    pub stops: Vec<(f32, [f32; 4])>,
}
impl ColorBand {
    /// BKE_colorband_init(coba, true): black-to-white ramp.
    pub fn init_default() -> Self {
        Self {
            stops: vec![
                (0.0, [0.0, 0.0, 0.0, 1.0]),
                (1.0, [1.0, 1.0, 1.0, 1.0]),
            ],
        }
    }
    pub fn evaluate(&self, t: f32) -> [f32; 4] {
        if self.stops.is_empty() {
            return [0.0; 4];
        }
        if t <= self.stops[0].0 {
            return self.stops[0].1;
        }
        for w in self.stops.windows(2) {
            let (p0, c0) = w[0];
            let (p1, c1) = w[1];
            if t <= p1 {
                let f = if p1 > p0 { (t - p0) / (p1 - p0) } else { 0.0 };
                let mut out = [0.0; 4];
                for i in 0..4 {
                    out[i] = c0[i] * (1.0 - f) + c1[i] * f;
                }
                return out;
            }
        }
        self.stops.last().unwrap().1
    }
}

#[derive(Clone, Debug)]
pub struct ColorMapping {
    pub coba: ColorBand,
    pub bright: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub flag: i32,
    pub blend_color: [f32; 3],
    pub blend_factor: f32,
    pub blend_type: i32,
}
pub fn bke_texture_colormapping_default(colormap: &mut ColorMapping) {
    *colormap = ColorMapping {
        coba: ColorBand::init_default(),
        bright: 1.0,
        contrast: 1.0,
        saturation: 1.0,
        flag: 0,
        blend_color: [0.8, 0.8, 0.8],
        blend_factor: 0.0,
        blend_type: MA_RAMP_BLEND,
    };
}
pub fn bke_texture_colormapping_add() -> ColorMapping {
    let mut c = ColorMapping {
        coba: ColorBand::default(),
        bright: 0.0,
        contrast: 0.0,
        saturation: 0.0,
        flag: 0,
        blend_color: [0.0; 3],
        blend_factor: 0.0,
        blend_type: 0,
    };
    bke_texture_colormapping_default(&mut c);
    c
}

// --- Tex / MTex ---

#[derive(Clone, Debug)]
pub struct Tex {
    pub name: String,
    pub kind: i16,
    pub noisesize: f32,
    pub turbul: f32,
    pub bright: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub ima: Option<usize>,
    pub ima_is_animated: bool,
    pub has_anim_data: bool,
    pub has_nodetree: bool,
    /// Image ids referenced by image nodes in the nodetree (recursive
    /// groups flattened by caller), for pool fetching.
    pub nodetree_image_ids: Vec<usize>,
    pub coba: Option<ColorBand>,
    pub has_preview: bool,
    pub last_update: u64,
}
impl Tex {
    pub fn new(name: &str) -> Self {
        let mut t = Self {
            name: name.to_string(),
            kind: TEX_IMAGE,
            noisesize: 0.25,
            turbul: 5.0,
            bright: 1.0,
            contrast: 1.0,
            saturation: 1.0,
            ima: None,
            ima_is_animated: false,
            has_anim_data: false,
            has_nodetree: false,
            nodetree_image_ids: Vec::new(),
            coba: None,
            has_preview: false,
            last_update: 0,
        };
        bke_texture_default(&mut t);
        t
    }
    /// texture_copy_data: image dropped unless image-user type, coba
    /// deep-copied, preview copied unless suppressed.
    pub fn copy_data(&self, copy_preview: bool) -> Tex {
        let mut dst = self.clone();
        if !bke_texture_is_image_user(self) {
            dst.ima = None;
        }
        dst.coba = self.coba.clone();
        if !copy_preview {
            dst.has_preview = false;
        }
        dst
    }
    pub fn free_data(&mut self) {
        self.has_nodetree = false;
        self.nodetree_image_ids.clear();
        self.coba = None;
        self.has_preview = false;
    }
    /// IDs referenced: nodetree (embedded) + image (user).
    pub fn foreach_id(&self) -> Vec<ForeachId> {
        let mut out = Vec::new();
        if self.has_nodetree {
            out.push(ForeachId::EmbeddedNodeTree);
        }
        if let Some(ima) = self.ima {
            out.push(ForeachId::ImageUser(ima));
        }
        out
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForeachId {
    EmbeddedNodeTree,
    ImageUser(usize),
    ObjectNoop(usize),
    TextureUser(usize),
}

pub fn bke_texture_default(tex: &mut Tex) {
    // texture_init_data: DNA defaults already in struct; iuser default
    // and runtime reset are the observable parts here.
    tex.last_update = 0;
}
pub fn bke_texture_type_set(tex: &mut Tex, kind: i16) {
    tex.kind = kind;
}
pub fn bke_texture_add(name: &str) -> Tex {
    Tex::new(name)
}
pub fn bke_texture_is_image_user(tex: &Tex) -> bool {
    tex.kind == TEX_IMAGE
}
pub fn bke_texture_depends_on_time(tex: &Tex) -> bool {
    (tex.ima.is_some() && tex.ima_is_animated) || tex.has_anim_data || tex.kind == TEX_NOISE
}

#[derive(Clone, Debug)]
pub struct MTex {
    pub texco: i16,
    pub mapto: i16,
    pub blendtype: i16,
    pub object: Option<usize>,
    pub tex: Option<usize>,
    pub uvname: String,
    pub projx: i8,
    pub projy: i8,
    pub projz: i8,
    pub mapping: i8,
    pub ofs: [f32; 3],
    pub size: [f32; 3],
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub k: f32,
    pub def_var: f32,
    pub colfac: f32,
    pub alphafac: f32,
}
impl Default for MTex {
    fn default() -> Self {
        Self {
            texco: TEXCO_UV,
            mapto: MAP_COL,
            blendtype: MTEX_BLEND,
            object: None,
            tex: None,
            uvname: String::new(),
            projx: PROJ_X,
            projy: PROJ_Y,
            projz: PROJ_Z,
            mapping: MTEX_FLAT,
            ofs: [0.0; 3],
            size: [1.0; 3],
            r: 1.0,
            g: 0.0,
            b: 1.0,
            k: 1.0,
            def_var: 1.0,
            colfac: 1.0,
            alphafac: 1.0,
        }
    }
}
pub fn bke_texture_mtex_default(mtex: &mut MTex) {
    *mtex = MTex::default();
}
pub fn bke_texture_mtex_add() -> MTex {
    MTex::default()
}
pub fn bke_texture_mtex_foreach_id(mtex: &MTex) -> Vec<ForeachId> {
    let mut out = Vec::new();
    if let Some(ob) = mtex.object {
        out.push(ForeachId::ObjectNoop(ob));
    }
    if let Some(tex) = mtex.tex {
        out.push(ForeachId::TextureUser(tex));
    }
    out
}

/// Owner kinds that carry an MTex slot array (ID_LS / ID_PA).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MTexOwnerKind {
    FreestyleLineStyle,
    ParticleSettings,
    Other,
}

#[derive(Clone, Debug)]
pub struct MTexSlots {
    pub kind: MTexOwnerKind,
    pub slots: Vec<Option<MTex>>,
    pub texact: i16,
}
impl MTexSlots {
    pub fn new(kind: MTexOwnerKind) -> Self {
        Self {
            kind,
            slots: (0..MAX_MTEX).map(|_| None).collect(),
            texact: 0,
        }
    }
    fn supported(&self) -> bool {
        self.kind != MTexOwnerKind::Other
    }
}

pub fn give_active_mtex(owner: &MTexSlots) -> Option<i16> {
    if owner.supported() {
        Some(owner.texact)
    } else {
        None
    }
}
pub fn set_active_mtex(owner: &mut MTexSlots, act: i16) {
    let act = act.clamp(0, MAX_MTEX as i16 - 1);
    if owner.supported() {
        owner.texact = act;
    }
}

/// Add/replace an MTex in a slot; slot -1 picks first free.
pub fn bke_texture_mtex_add_id(owner: &mut MTexSlots, slot: i32) -> Option<usize> {
    if !owner.supported() {
        return None;
    }
    let slot = if slot == -1 {
        owner.slots.iter().position(|s| s.is_none())?
    } else if slot < 0 || slot as usize >= MAX_MTEX {
        return None;
    } else {
        slot as usize
    };
    owner.slots[slot] = Some(bke_texture_mtex_add());
    Some(slot)
}

pub fn give_current_linestyle_texture(owner: &MTexSlots) -> Option<usize> {
    owner.slots.get(owner.texact as usize)?.as_ref()?.tex
}
pub fn set_current_linestyle_texture(owner: &mut MTexSlots, new_tex: Option<usize>) {
    let act = owner.texact as usize;
    if let Some(tex) = new_tex {
        if owner.slots[act].is_none() {
            let mut m = bke_texture_mtex_add();
            m.texco = TEXCO_STROKE;
            owner.slots[act] = Some(m);
        }
        owner.slots[act].as_mut().unwrap().tex = Some(tex);
    } else {
        owner.slots[act] = None;
    }
}
pub fn give_current_particle_texture(owner: Option<&MTexSlots>) -> Option<usize> {
    let owner = owner?;
    owner.slots.get(owner.texact as usize)?.as_ref()?.tex
}
pub fn set_current_particle_texture(owner: &mut MTexSlots, new_tex: Option<usize>) {
    let act = owner.texact as usize;
    if let Some(tex) = new_tex {
        if owner.slots[act].is_none() {
            let mut m = bke_texture_mtex_add();
            m.texco = TEXCO_ORCO;
            m.blendtype = MTEX_MUL;
            owner.slots[act] = Some(m);
        }
        owner.slots[act].as_mut().unwrap().tex = Some(tex);
    } else {
        owner.slots[act] = None;
    }
}

/// Brush carries a single embedded MTex.
#[derive(Clone, Debug, Default)]
pub struct Brush {
    pub mtex: MTex,
    pub unsaved_changes_tagged: bool,
}
pub fn give_current_brush_texture(brush: &Brush) -> Option<usize> {
    brush.mtex.tex
}
pub fn set_current_brush_texture(brush: &mut Brush, new_tex: Option<usize>) {
    if new_tex.is_some() {
        brush.mtex.tex = new_tex;
    }
    brush.unsaved_changes_tagged = true;
}

// --- Evaluation ---

#[derive(Clone, Copy, Debug, Default)]
pub struct TexResult {
    pub tin: f32,
    pub trgba: [f32; 4],
}

/// Sampler standing in for multitex_ext_safe; returns result-type flags.
pub trait TextureSampler {
    fn sample(
        &self,
        tex: &Tex,
        tex_co: [f32; 3],
        use_color_management: bool,
    ) -> (i32, TexResult);
}

pub fn bke_texture_get_value_ex<S: TextureSampler>(
    sampler: &S,
    tex: &Tex,
    tex_co: [f32; 3],
    use_color_management: bool,
) -> TexResult {
    let (result_type, mut res) = sampler.sample(tex, tex_co, use_color_management);
    if result_type & TEX_RGB != 0 {
        res.tin = (res.trgba[0] + res.trgba[1] + res.trgba[2]) / 3.0;
    } else {
        res.trgba[0] = res.tin;
        res.trgba[1] = res.tin;
        res.trgba[2] = res.tin;
    }
    res
}
pub fn bke_texture_get_value<S: TextureSampler>(
    sampler: &S,
    tex: &Tex,
    tex_co: [f32; 3],
    use_color_management: bool,
) -> TexResult {
    bke_texture_get_value_ex(sampler, tex, tex_co, use_color_management)
}

/// Image ids whose buffers should be acquired into the pool.
pub fn bke_texture_fetch_images_for_pool(tex: &Tex) -> Vec<usize> {
    if tex.has_nodetree {
        tex.nodetree_image_ids.clone()
    } else if tex.kind == TEX_IMAGE {
        tex.ima.into_iter().collect()
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mapping_unit_and_point() {
        let mut m = bke_texture_mapping_add(TEXMAP_TYPE_POINT);
        bke_texture_mapping_init(&mut m);
        assert!(m.flag & TEXMAP_UNIT_MATRIX != 0);
        m.loc = [1.0, 2.0, 3.0];
        bke_texture_mapping_init(&mut m);
        assert_eq!(m.flag & TEXMAP_UNIT_MATRIX, 0);
        assert_eq!(m.mat.transform_point([0.0, 0.0, 0.0]), [1.0, 2.0, 3.0]);
        // Projection swap: projx=Y means output x comes from input y.
        let mut m2 = bke_texture_mapping_add(TEXMAP_TYPE_POINT);
        m2.projx = PROJ_Y;
        m2.projy = PROJ_X;
        bke_texture_mapping_init(&mut m2);
        assert_eq!(m2.mat.transform_point([1.0, 2.0, 3.0]), [2.0, 1.0, 3.0]);
    }
    #[test]
    fn mapping_texture_inverse() {
        let mut m = bke_texture_mapping_add(TEXMAP_TYPE_TEXTURE);
        m.size = [2.0, 2.0, 2.0];
        bke_texture_mapping_init(&mut m);
        assert_eq!(m.mat.transform_point([2.0, 0.0, 0.0]), [1.0, 0.0, 0.0]);
    }
    #[test]
    fn slots() {
        let mut owner = MTexSlots::new(MTexOwnerKind::ParticleSettings);
        assert_eq!(bke_texture_mtex_add_id(&mut owner, -1), Some(0));
        assert_eq!(bke_texture_mtex_add_id(&mut owner, -1), Some(1));
        assert_eq!(bke_texture_mtex_add_id(&mut owner, 99), None);
        set_active_mtex(&mut owner, 100);
        assert_eq!(owner.texact, (MAX_MTEX - 1) as i16);
        set_current_particle_texture(&mut owner, Some(7));
        assert_eq!(give_current_particle_texture(Some(&owner)), Some(7));
        let slot = &owner.slots[owner.texact as usize];
        assert_eq!(slot.as_ref().unwrap().texco, TEXCO_ORCO);
        set_current_particle_texture(&mut owner, None);
        assert_eq!(give_current_particle_texture(Some(&owner)), None);
    }
    #[test]
    fn tex_queries_and_value() {
        let mut tex = bke_texture_add("T");
        assert!(bke_texture_is_image_user(&tex));
        assert!(!bke_texture_depends_on_time(&tex));
        bke_texture_type_set(&mut tex, TEX_NOISE);
        assert!(bke_texture_depends_on_time(&tex));
        struct S;
        impl TextureSampler for S {
            fn sample(&self, _t: &Tex, _c: [f32; 3], _cm: bool) -> (i32, TexResult) {
                (
                    TEX_RGB,
                    TexResult {
                        tin: 0.0,
                        trgba: [0.3, 0.6, 0.9, 1.0],
                    },
                )
            }
        }
        let r = bke_texture_get_value(&S, &tex, [0.0; 3], false);
        assert!((r.tin - 0.6).abs() < 1e-6);
    }
    #[test]
    fn colormapping_defaults() {
        let c = bke_texture_colormapping_add();
        assert_eq!(c.bright, 1.0);
        assert_eq!(c.blend_color, [0.8, 0.8, 0.8]);
        assert_eq!(c.coba.evaluate(0.5), [0.5, 0.5, 0.5, 1.0]);
    }
}
