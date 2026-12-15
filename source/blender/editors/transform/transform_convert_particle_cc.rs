//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_particle.cc`.
//! Write-only; local stand-ins replace particle-cache/DNA types.
pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_particle.cc";
pub const ORIGINAL_LINES: u32 = 226;
pub const STATUS: &str =
    "written-partial: depsgraph tagging and batch dirty flags are stand-in effects";
pub mod t_flag { pub const T_POINTS: u32 = 1 << 1; pub const T_PROP_EDIT: u32 = 1 << 4; }
pub const TD_SELECTED: u32 = 1 << 0;
pub const TD_SKIP: u32 = 1 << 7;
pub const ID_RECALC_PSYS_REDO: u32 = 1 << 0;
pub const OB_LOCK_LOC: u32 = 0b111;
pub mod pek { pub const PEK_SELECT: u32 = 1 << 0; pub const PEK_HIDE: u32 = 1 << 1;
    pub const PEK_USE_WCO: u32 = 1 << 2; }
pub mod pep { pub const PEP_HIDE: u32 = 1 << 0; pub const PEP_TRANSFORM: u32 = 1 << 1;
    pub const PEP_EDIT_RECALC: u32 = 1 << 2; }
pub const PSYS_GLOBAL_HAIR: u32 = 1 << 0;
pub const PE_LOCK_FIRST: u32 = 1 << 0;
pub type Vec3 = [f32; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY4: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
                             [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub fn mul_m4_v3(m: &Mat4, v: Vec3) -> Vec3 {
    [m[0][0]*v[0]+m[0][1]*v[1]+m[0][2]*v[2]+m[0][3],
     m[1][0]*v[0]+m[1][1]*v[1]+m[1][2]*v[2]+m[1][3],
     m[2][0]*v[0]+m[2][1]*v[1]+m[2][2]*v[2]+m[2][3]]
}
pub fn invert_m4(m: &Mat4) -> Mat4 {
    // Gauss-Jordan on an augmented matrix; identity on singularity.
    let mut a = [[0.0f32;8];4];
    for r in 0..4 { for c in 0..4 { a[r][c] = m[r][c]; }
        a[r][4+r] = 1.0; }
    for col in 0..4 {
        let mut piv = col;
        for r in col..4 { if a[r][col].abs() > a[piv][col].abs() { piv = r; } }
        if a[piv][col].abs() <= 1e-12 { return IDENTITY4; }
        a.swap(col, piv);
        let d = a[col][col];
        for c in 0..8 { a[col][c] /= d; }
        for r in 0..4 { if r != col { let f = a[r][col];
            for c in 0..8 { a[r][c] -= f * a[col][c]; } } }
    }
    let mut out = IDENTITY4;
    for r in 0..4 { for c in 0..4 { out[r][c] = a[r][4+c]; } }
    out
}
#[derive(Clone, Debug)]
pub struct PTCacheEditKey { pub co: Vec3, pub world_co: Vec3, pub flag: u32 }
impl PTCacheEditKey { pub fn new(co: Vec3, selected: bool) -> Self { Self { co,
    world_co: co, flag: if selected { pek::PEK_SELECT } else { 0 } } } }
#[derive(Clone, Debug, Default)]
pub struct PTCacheEditPoint { pub keys: Vec<PTCacheEditKey>, pub flag: u32 }
#[derive(Clone, Debug)]
pub struct ParticleEditSettings { pub flag: u32, pub select_mode_path: bool }
impl Default for ParticleEditSettings { fn default() -> Self {
    Self { flag:0, select_mode_path:true } } }
#[derive(Clone, Debug)]
pub struct TransData { pub point_index: usize, pub key_index: usize,
    pub iloc: Vec3, pub center: Vec3, pub flag: u32, pub protectflag: u32,
    pub use_world_co: bool }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState { Running, Cancel }
#[derive(Clone, Debug)]
pub struct TransInfo { pub flag: u32, pub state: TransState }
impl Default for TransInfo { fn default() -> Self {
    Self { flag:0, state:TransState::Running } } }
/// Mark points that participate: a visible point with any visible selected
/// key, or every visible point under proportional editing.
pub fn mark_transform_points(t: &TransInfo, points: &mut [PTCacheEditPoint]) -> usize {
    let prop = t.flag & t_flag::T_PROP_EDIT != 0;
    let mut count = 0;
    for point in points.iter_mut() {
        point.flag &= !pep::PEP_TRANSFORM;
        if point.flag & pep::PEP_HIDE != 0 { continue; }
        let any_sel = point.keys.iter().any(|k|
            k.flag & pek::PEK_HIDE == 0 && k.flag & pek::PEK_SELECT != 0);
        if any_sel || prop {
            point.flag |= pep::PEP_TRANSFORM;
            count += point.keys.len();
        }
    }
    count
}
/// Create entries for keys of marked points. Hair in object space uses
/// world coordinates; unselected keys are skipped unless prop editing.
/// The first key can be location-locked.
pub fn create_trans_particle_verts(t: &TransInfo, points: &mut [PTCacheEditPoint],
                                   pset: &ParticleEditSettings,
                                   psys_flag: Option<u32>,
                                   object_to_world: &Mat4) -> TransDataContainer {
    let prop = t.flag & t_flag::T_PROP_EDIT != 0;
    mark_transform_points(t, points);
    let local_hair = psys_flag.map(|f| f & PSYS_GLOBAL_HAIR == 0).unwrap_or(false);
    let mut tc = TransDataContainer::default();
    for (pi, point) in points.iter_mut().enumerate() {
        if point.flag & pep::PEP_TRANSFORM == 0 { continue; }
        for (ki, key) in point.keys.iter_mut().enumerate() {
            let use_wco = local_hair;
            let loc = if use_wco {
                key.flag |= pek::PEK_USE_WCO;
                key.world_co = mul_m4_v3(object_to_world, key.co);
                key.world_co
            } else { key.co };
            let selected = key.flag & pek::PEK_SELECT != 0;
            let mut flag = 0;
            if selected { flag |= TD_SELECTED; }
            else if !prop { flag |= TD_SKIP; }
            let protectflag = if ki == 0 && pset.flag & PE_LOCK_FIRST != 0
                && (psys_flag.is_none() || local_hair) { OB_LOCK_LOC } else { 0 };
            tc.data.push(TransData { point_index: pi, key_index: ki,
                iloc: loc, center: loc, flag, protectflag, use_world_co: use_wco });
        }
    }
    tc
}
/// Flush: convert world-space edits back to object space for local hair;
/// mark points needing recalc when a key actually moved (or always when
/// not prop editing).
pub fn flush_trans_particles(t: &TransInfo, tc: &TransDataContainer,
                             points: &mut [PTCacheEditPoint], edited: &[Vec3],
                             object_to_world: &Mat4) {
    let prop = t.flag & t_flag::T_PROP_EDIT != 0;
    let inv = invert_m4(object_to_world);
    for (i, td) in tc.data.iter().enumerate() {
        let Some(loc) = edited.get(i).copied() else { continue };
        let Some(point) = points.get_mut(td.point_index) else { continue };
        let Some(key) = point.keys.get_mut(td.key_index) else { continue };
        if td.use_world_co {
            key.world_co = loc;
            let co = mul_m4_v3(&inv, loc);
            let moved = (0..3).any(|a| (key.co[a]-co[a]).abs() > 0.0001);
            if !prop || moved { key.co = co; point.flag |= pep::PEP_EDIT_RECALC; }
        } else {
            key.co = loc;
            point.flag |= pep::PEP_EDIT_RECALC;
        }
    }
}
pub fn recalc_data_particles(tc: &TransDataContainer) -> Option<u32> {
    if tc.data.is_empty() { None } else { Some(ID_RECALC_PSYS_REDO) }
}
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_PARTICLE: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: t_flag::T_POINTS, create_trans_data: "createTransParticleVerts",
    recalc_data: "recalcData_particles", special_aftertrans_update: None };
#[cfg(test)]
mod tests { use super::*;
    fn points() -> Vec<PTCacheEditPoint> { vec![
        PTCacheEditPoint { flag:0, keys: vec![
            PTCacheEditKey::new([0.0;3], true),
            PTCacheEditKey::new([0.0,0.0,1.0], false) ] },
        PTCacheEditPoint { flag: pep::PEP_HIDE, keys: vec![
            PTCacheEditKey::new([5.0;3], true) ] },
        PTCacheEditPoint { flag:0, keys: vec![
            PTCacheEditKey::new([9.0;3], false) ] } ] }
    #[test] fn marked_points_and_skip_flags() {
        let mut pts = points();
        let tc = create_trans_particle_verts(&TransInfo::default(), &mut pts,
            &ParticleEditSettings::default(), None, &IDENTITY4);
        assert_eq!(tc.data.len(), 2);
        assert_eq!(tc.data[0].flag, TD_SELECTED);
        assert_eq!(tc.data[1].flag, TD_SKIP); }
    #[test] fn prop_includes_unselected_points() {
        let mut pts = points();
        let t = TransInfo { flag: t_flag::T_PROP_EDIT, ..Default::default() };
        let tc = create_trans_particle_verts(&t, &mut pts,
            &ParticleEditSettings::default(), None, &IDENTITY4);
        assert_eq!(tc.data.len(), 3);
        assert!(tc.data.iter().all(|d| d.flag & TD_SKIP == 0)); }
    #[test] fn local_hair_world_roundtrip() {
        let mut pts = points();
        let mut m = IDENTITY4; m[0][3] = 10.0;
        let tc = create_trans_particle_verts(&TransInfo::default(), &mut pts,
            &ParticleEditSettings::default(), Some(0), &m);
        assert_eq!(tc.data[0].iloc[0], 10.0);
        flush_trans_particles(&TransInfo::default(), &tc, &mut pts,
                              &[[12.0,0.0,0.0],[10.0,0.0,1.0]], &m);
        assert_eq!(pts[0].keys[0].co[0], 2.0);
        assert_ne!(pts[0].flag & pep::PEP_EDIT_RECALC, 0); }
    #[test] fn lock_first_key() {
        let mut pts = points();
        let pset = ParticleEditSettings { flag: PE_LOCK_FIRST, select_mode_path:true };
        let tc = create_trans_particle_verts(&TransInfo::default(), &mut pts,
            &pset, None, &IDENTITY4);
        assert_eq!(tc.data[0].protectflag, OB_LOCK_LOC);
        assert_eq!(tc.data[1].protectflag, 0); }
}
