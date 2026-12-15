//! MetaBall data-block logic: element creation with upstream defaults,
//! display radius, basis/group queries, bounds/centers, transforms and
//! selection operations. Object/Main/depsgraph interaction is represented
//! by small local stand-ins (name + data reference).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mball.cc";
pub const ORIGINAL_LINES: usize = 686;
pub const STATUS: &str = "written-partial: ID/Main allocation, blend file IO, depsgraph \
    evaluation (BKE_mball_data_update) and edit-mode flush omitted; element/group/bounds/\
    transform/selection logic implemented";

// DNA_meta_types.h constants (verified against the header).
pub const MB_UPDATE_ALWAYS: i8 = 0;
pub const MB_UPDATE_HALFRES: i8 = 1;
pub const MB_UPDATE_FAST: i8 = 2;
pub const MB_UPDATE_NEVER: i8 = 3;
pub const MB_TEXSPACE_FLAG_AUTO: i8 = 1 << 0;
pub const MB_DS_EXPAND: i8 = 1 << 0;

pub const MB_BALL: i16 = 0;
pub const MB_TUBEX: i16 = 1; // deprecated
pub const MB_TUBEY: i16 = 2; // deprecated
pub const MB_TUBEZ: i16 = 3; // deprecated
pub const MB_TUBE: i16 = 4;
pub const MB_PLANE: i16 = 5;
pub const MB_ELLIPSOID: i16 = 6;
pub const MB_CUBE: i16 = 7;

pub const MB_SELECT: i16 = 1 << 0;
pub const MB_NEGATIVE: i16 = 1 << 1;
pub const MB_HIDE: i16 = 1 << 3;
pub const MB_SCALE_RAD: i16 = 1 << 4;

#[derive(Clone, Debug)]
pub struct MetaElem {
    pub elem_type: i16,
    pub flag: i16,
    pub pos: [f32; 3],
    /// Rotation quaternion (w, x, y, z), kept normalised.
    pub quat: [f32; 4],
    /// Dimension parameters (half-extents / ellipsoid radii).
    pub exp: [f32; 3],
    pub rad: f32,
    /// Stiffness; negated at polygonize time for negative elements.
    pub s: f32,
    /// Legacy length for deprecated tube types.
    pub len: f32,
}

impl Default for MetaElem {
    fn default() -> Self {
        Self {
            elem_type: MB_BALL, flag: 0, pos: [0.0; 3],
            quat: [1.0, 0.0, 0.0, 0.0], exp: [0.0; 3],
            rad: 0.0, s: 0.0, len: 0.0,
        }
    }
}

impl MetaElem {
    pub fn is_selected(&self) -> bool { self.flag & MB_SELECT != 0 }
    pub fn is_negative(&self) -> bool { self.flag & MB_NEGATIVE != 0 }
    pub fn is_hidden(&self) -> bool { self.flag & MB_HIDE != 0 }
    /// Influence radius including dimension extents, for bounds.
    pub fn influence_radius(&self) -> f32 {
        let extra = match self.elem_type {
            MB_CUBE | MB_PLANE | MB_TUBE => {
                self.exp.iter().fold(0.0f32, |a, &b| a.max(b.abs()))
            }
            MB_ELLIPSOID => self.exp.iter().fold(0.0f32, |a, &b| a.max(b.abs())) * self.rad,
            _ => 0.0,
        };
        self.rad + extra
    }
}

#[derive(Clone, Debug)]
pub struct MetaBall {
    pub name: String,
    pub elems: Vec<MetaElem>,
    pub materials: Vec<Option<String>>,
    pub flag: i8,
    pub flag2: i8,
    pub texspace_flag: i8,
    pub texspace_location: [f32; 3],
    pub texspace_size: [f32; 3],
    pub wiresize: f32,
    pub rendersize: f32,
    pub thresh: f32,
    pub active_elem: Option<usize>,
}

impl MetaBall {
    /// DNA defaults.
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(), elems: Vec::new(), materials: Vec::new(),
            flag: MB_UPDATE_ALWAYS, flag2: 0, texspace_flag: MB_TEXSPACE_FLAG_AUTO,
            texspace_location: [0.0; 3], texspace_size: [1.0; 3],
            wiresize: 0.4, rendersize: 0.2, thresh: 0.6, active_elem: None,
        }
    }
    pub fn copy_data(&self) -> Self { self.clone() }
}

/// Append an element with upstream defaults: radius and stiffness 2,
/// scale-radius flag set, per-type dimension parameters.
pub fn mball_element_add(mb: &mut MetaBall, elem_type: i16) -> usize {
    let mut ml = MetaElem {
        rad: 2.0, s: 2.0, flag: MB_SCALE_RAD, ..Default::default()
    };
    match elem_type {
        MB_BALL | MB_TUBE | MB_PLANE | MB_CUBE => {
            ml.elem_type = elem_type;
            ml.exp = [1.0, 1.0, 1.0];
        }
        MB_ELLIPSOID => {
            ml.elem_type = MB_ELLIPSOID;
            ml.exp = [1.2, 0.8, 1.0];
        }
        _ => {}
    }
    mb.elems.push(ml);
    mb.elems.len() - 1
}

/// (display radius, stiffness radius). Cubes get extra size from their
/// smallest dimension so they remain selectable in solid mode.
pub fn mball_element_display_radius_calc_with_stiffness(ml: &MetaElem) -> [f32; 2] {
    let mut radius = ml.rad;
    let mut stiffness = ml.rad * ml.s.atan() * (2.0 / std::f32::consts::PI);
    if ml.elem_type == MB_CUBE {
        let offset = ml.exp.iter().fold(f32::INFINITY, |a, &b| a.min(b)) * std::f32::consts::SQRT_2;
        radius += offset;
        stiffness += offset;
    }
    [radius, stiffness]
}

pub fn mball_element_display_radius_calc(ml: &MetaElem) -> f32 {
    mball_element_display_radius_calc_with_stiffness(ml)[0]
}

// ---- Basis / group logic -------------------------------------------------
// A metaball "family" shares a name prefix: the basis object is the one
// whose name has no numeric suffix (e.g. "Meta" vs "Meta.001"); members
// of one group share the same data name root.

/// Strip a trailing `.NNN` numeric suffix, if present.
pub fn name_root(name: &str) -> &str {
    if let Some(dot) = name.rfind('.') {
        let suffix = &name[dot + 1..];
        if !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()) {
            return &name[..dot];
        }
    }
    name
}

#[derive(Clone, Debug)]
pub struct MetaObject {
    pub name: String,
    /// Name of the MetaBall data-block it references.
    pub data_name: String,
    pub location: [f32; 3],
}

/// The basis is the family member whose name equals the shared root.
pub fn mball_is_basis(ob: &MetaObject) -> bool {
    name_root(&ob.name) == ob.name
}

pub fn mball_is_same_group(ob1: &MetaObject, ob2: &MetaObject) -> bool {
    name_root(&ob1.name) == name_root(&ob2.name)
}

pub fn mball_is_basis_for(ob1: &MetaObject, ob2: &MetaObject) -> bool {
    mball_is_basis(ob1) && mball_is_same_group(ob1, ob2)
}

/// Find the basis object among `objects` for `object`'s family.
pub fn mball_basis_find<'a>(objects: &'a [MetaObject], object: &MetaObject) -> Option<&'a MetaObject> {
    objects.iter().find(|ob| mball_is_basis_for(ob, object))
        .or_else(|| objects.iter().find(|ob| mball_is_same_group(ob, object)))
}

// ---- Selection -----------------------------------------------------------

pub fn mball_is_any_selected(mb: &MetaBall) -> bool {
    mb.elems.iter().any(|e| e.is_selected())
}
pub fn mball_is_any_unselected(mb: &MetaBall) -> bool {
    mb.elems.iter().any(|e| !e.is_selected())
}
pub fn mball_select_count(mb: &MetaBall) -> usize {
    mb.elems.iter().filter(|e| e.is_selected()).count()
}
/// Returns true if anything changed.
pub fn mball_select_all(mb: &mut MetaBall) -> bool {
    let mut changed = false;
    for e in &mut mb.elems {
        if !e.is_selected() { e.flag |= MB_SELECT; changed = true; }
    }
    changed
}
pub fn mball_deselect_all(mb: &mut MetaBall) -> bool {
    let mut changed = false;
    for e in &mut mb.elems {
        if e.is_selected() { e.flag &= !MB_SELECT; changed = true; }
    }
    changed
}
pub fn mball_select_swap(mb: &mut MetaBall) -> bool {
    for e in &mut mb.elems { e.flag ^= MB_SELECT; }
    !mb.elems.is_empty()
}
pub fn mball_select_count_multi(mbs: &[&MetaBall]) -> usize {
    mbs.iter().map(|mb| mball_select_count(mb)).sum()
}
pub fn mball_is_any_selected_multi(mbs: &[&MetaBall]) -> bool {
    mbs.iter().any(|mb| mball_is_any_selected(mb))
}

// ---- Bounds and centers --------------------------------------------------

/// Bounds over element influence spheres, optionally only selected ones.
/// Returns false (leaving outputs untouched) when nothing contributes.
pub fn mball_minmax_ex(mb: &MetaBall, use_select: bool,
                       min: &mut [f32; 3], max: &mut [f32; 3]) -> bool {
    let mut found = false;
    for e in &mb.elems {
        if use_select && !e.is_selected() { continue; }
        let r = e.influence_radius();
        for i in 0..3 {
            if !found {
                min[i] = e.pos[i] - r;
                max[i] = e.pos[i] + r;
            } else {
                min[i] = min[i].min(e.pos[i] - r);
                max[i] = max[i].max(e.pos[i] + r);
            }
        }
        found = true;
    }
    found
}

pub fn mball_minmax(mb: &MetaBall, min: &mut [f32; 3], max: &mut [f32; 3]) -> bool {
    mball_minmax_ex(mb, false, min, max)
}

/// Median of element centers (selected if any are selected, else all).
pub fn mball_center_median(mb: &MetaBall) -> Option<[f32; 3]> {
    let selected: Vec<&MetaElem> = mb.elems.iter().filter(|e| e.is_selected()).collect();
    let elems: Vec<&MetaElem> = if selected.is_empty() {
        mb.elems.iter().collect()
    } else { selected };
    if elems.is_empty() { return None; }
    let mut cent = [0.0f32; 3];
    for e in &elems {
        for i in 0..3 { cent[i] += e.pos[i]; }
    }
    let n = elems.len() as f32;
    Some([cent[0] / n, cent[1] / n, cent[2] / n])
}

pub fn mball_center_bounds(mb: &MetaBall) -> Option<[f32; 3]> {
    let (mut min, mut max) = ([0.0; 3], [0.0; 3]);
    if mball_minmax(mb, &mut min, &mut max) {
        Some([(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5, (min[2] + max[2]) * 0.5])
    } else { None }
}

// ---- Transforms ----------------------------------------------------------

/// Apply a 4x4 row-major matrix to element positions; with `do_props`
/// also scale radius/dimensions by the matrix's average axis scale and
/// rotate quaternions by its rotation part.
pub fn mball_transform(mb: &mut MetaBall, mat: &[[f32; 4]; 4], do_props: bool) {
    let axis_scale = |col: usize| {
        (mat[0][col] * mat[0][col] + mat[1][col] * mat[1][col] + mat[2][col] * mat[2][col]).sqrt()
    };
    let scales = [axis_scale(0), axis_scale(1), axis_scale(2)];
    let mean_scale = (scales[0] + scales[1] + scales[2]) / 3.0;
    for e in &mut mb.elems {
        let p = e.pos;
        e.pos = [
            mat[0][0] * p[0] + mat[0][1] * p[1] + mat[0][2] * p[2] + mat[0][3],
            mat[1][0] * p[0] + mat[1][1] * p[1] + mat[1][2] * p[2] + mat[1][3],
            mat[2][0] * p[0] + mat[2][1] * p[1] + mat[2][2] * p[2] + mat[2][3],
        ];
        if do_props {
            if e.flag & MB_SCALE_RAD != 0 { e.rad *= mean_scale; }
            for i in 0..3 { e.exp[i] *= scales[i]; }
            // Rotate quaternion by the normalised rotation part.
            let rot = mat_to_quat(mat, scales);
            e.quat = quat_mul(rot, e.quat);
            let len = e.quat.iter().map(|v| v * v).sum::<f32>().sqrt();
            if len > 0.0 { for v in &mut e.quat { *v /= len; } }
        }
    }
}

fn mat_to_quat(mat: &[[f32; 4]; 4], scales: [f32; 3]) -> [f32; 4] {
    let m = |r: usize, c: usize| mat[r][c] / if scales[c] > 0.0 { scales[c] } else { 1.0 };
    let trace = m(0, 0) + m(1, 1) + m(2, 2);
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [s / 4.0, (m(2, 1) - m(1, 2)) / s, (m(0, 2) - m(2, 0)) / s, (m(1, 0) - m(0, 1)) / s]
    } else if m(0, 0) > m(1, 1) && m(0, 0) > m(2, 2) {
        let s = (1.0 + m(0, 0) - m(1, 1) - m(2, 2)).sqrt() * 2.0;
        [(m(2, 1) - m(1, 2)) / s, s / 4.0, (m(0, 1) + m(1, 0)) / s, (m(0, 2) + m(2, 0)) / s]
    } else if m(1, 1) > m(2, 2) {
        let s = (1.0 + m(1, 1) - m(0, 0) - m(2, 2)).sqrt() * 2.0;
        [(m(0, 2) - m(2, 0)) / s, (m(0, 1) + m(1, 0)) / s, s / 4.0, (m(1, 2) + m(2, 1)) / s]
    } else {
        let s = (1.0 + m(2, 2) - m(0, 0) - m(1, 1)).sqrt() * 2.0;
        [(m(1, 0) - m(0, 1)) / s, (m(0, 2) + m(2, 0)) / s, (m(1, 2) + m(2, 1)) / s, s / 4.0]
    }
}

fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

pub fn mball_translate(mb: &mut MetaBall, offset: [f32; 3]) {
    for e in &mut mb.elems {
        for i in 0..3 { e.pos[i] += offset[i]; }
    }
}

/// Copy display/polygonize properties (not elements) from src to dst.
pub fn mball_data_properties_copy(dst: &mut MetaBall, src: &MetaBall) {
    dst.wiresize = src.wiresize;
    dst.rendersize = src.rendersize;
    dst.thresh = src.thresh;
    dst.flag = src.flag;
    dst.flag2 = src.flag2;
    dst.texspace_flag = src.texspace_flag;
    dst.texspace_location = src.texspace_location;
    dst.texspace_size = src.texspace_size;
}

/// Resolution used for polygonizing: render size in render mode.
pub fn mball_polygonize_resolution(mb: &MetaBall, render: bool) -> f32 {
    if render { mb.rendersize } else { mb.wiresize }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn element_defaults() {
        let mut mb = MetaBall::new("Meta");
        assert_eq!(mb.thresh, 0.6);
        let i = mball_element_add(&mut mb, MB_ELLIPSOID);
        assert_eq!(mb.elems[i].exp, [1.2, 0.8, 1.0]);
        assert_eq!(mb.elems[i].rad, 2.0);
        assert!(mb.elems[i].flag & MB_SCALE_RAD != 0);
        let j = mball_element_add(&mut mb, MB_BALL);
        assert_eq!(mb.elems[j].exp, [1.0; 3]);
    }
    #[test]
    fn display_radius() {
        let mut mb = MetaBall::new("M");
        let i = mball_element_add(&mut mb, MB_BALL);
        let [r, s] = mball_element_display_radius_calc_with_stiffness(&mb.elems[i]);
        assert_eq!(r, 2.0);
        assert!((s - 2.0 * 2.0f32.atan() * 2.0 / std::f32::consts::PI).abs() < 1e-6);
        let c = mball_element_add(&mut mb, MB_CUBE);
        assert!((mball_element_display_radius_calc(&mb.elems[c])
            - (2.0 + std::f32::consts::SQRT_2)).abs() < 1e-6);
    }
    #[test]
    fn basis_group() {
        let basis = MetaObject { name: "Meta".into(), data_name: "Meta".into(), location: [0.0; 3] };
        let member = MetaObject { name: "Meta.001".into(), data_name: "Meta.001".into(), location: [0.0; 3] };
        let other = MetaObject { name: "Ball".into(), data_name: "Ball".into(), location: [0.0; 3] };
        assert!(mball_is_basis(&basis) && !mball_is_basis(&member));
        assert!(mball_is_same_group(&basis, &member));
        assert!(!mball_is_same_group(&basis, &other));
        let objs = vec![member.clone(), basis.clone()];
        assert_eq!(mball_basis_find(&objs, &member).unwrap().name, "Meta");
    }
    #[test]
    fn selection_bounds_transform() {
        let mut mb = MetaBall::new("M");
        mball_element_add(&mut mb, MB_BALL);
        let j = mball_element_add(&mut mb, MB_BALL);
        mb.elems[j].pos = [4.0, 0.0, 0.0];
        assert!(mball_select_all(&mut mb));
        assert_eq!(mball_select_count(&mb), 2);
        assert!(!mball_is_any_unselected(&mb));
        let (mut min, mut max) = ([0.0; 3], [0.0; 3]);
        assert!(mball_minmax(&mb, &mut min, &mut max));
        assert_eq!(min[0], -2.0);
        assert_eq!(max[0], 6.0);
        assert_eq!(mball_center_median(&mb), Some([2.0, 0.0, 0.0]));
        assert_eq!(mball_center_bounds(&mb), Some([2.0, 0.0, 0.0]));
        mball_translate(&mut mb, [1.0, 2.0, 3.0]);
        assert_eq!(mb.elems[0].pos, [1.0, 2.0, 3.0]);
        let scale2 = [[2.0, 0.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0],
                      [0.0, 0.0, 2.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        mball_transform(&mut mb, &scale2, true);
        assert_eq!(mb.elems[0].pos, [2.0, 4.0, 6.0]);
        assert_eq!(mb.elems[0].rad, 4.0);
        assert!(mball_deselect_all(&mut mb));
        assert!(mball_select_swap(&mut mb));
        assert_eq!(mball_select_count(&mb), 2);
    }
}
