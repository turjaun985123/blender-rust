//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_mesh_skin.cc`.
//! Write-only; local stand-ins replace BMesh/island/mirror machinery.
pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_mesh_skin.cc";
pub const ORIGINAL_LINES: u32 = 365;
pub const STATUS: &str =
    "written-partial: island/mirror calculation and depsgraph tagging are stand-ins";
pub mod t_flag { pub const T_EDIT: u32 = 1 << 0; pub const T_POINTS: u32 = 1 << 1;
    pub const T_PROP_EDIT: u32 = 1 << 4; pub const T_PROP_CONNECTED: u32 = 1 << 5;
    pub const T_PROP_EDIT_ALL: u32 = T_PROP_EDIT | T_PROP_CONNECTED;
    pub const T_NO_MIRROR: u32 = 1 << 11; }
pub const TD_SELECTED: u32 = 1 << 0;
pub const ID_RECALC_GEOMETRY: u32 = 1 << 1;
pub const SKIN_RADIUS_LAYER: &str = "skin_modifier_radius";
pub type Vec3 = [f32; 3];
#[derive(Clone, Debug)]
pub struct BMVert { pub co: Vec3, pub hidden: bool, pub selected: bool,
    pub skin_radius: Option<[f32;2]> }
impl BMVert { pub fn new(co: Vec3, selected: bool, radius: [f32;2]) -> Self {
    Self { co, hidden:false, selected, skin_radius: Some(radius) } } }
#[derive(Clone, Debug, Default)]
pub struct BMesh { pub verts: Vec<BMVert> }
impl BMesh { pub fn totvertsel(&self) -> usize {
    self.verts.iter().filter(|v| v.selected && !v.hidden).count() } }
/// Island centres for local-origins pivot; index -1 falls back to vertex co.
#[derive(Clone, Debug, Default)]
pub struct TransIslandData { pub centers: Vec<Vec3>, pub island_vert_map: Vec<i32> }
pub fn mesh_skin_transdata_center(islands: &TransIslandData, island_index: i32,
                                  vert: &BMVert) -> Vec3 {
    if island_index >= 0 {
        if let Some(c) = islands.centers.get(island_index as usize) { return *c; } }
    vert.co
}
#[derive(Clone, Debug)]
pub struct TransDataBasic { pub vert_index: usize, pub iloc: Vec3, pub loc: Vec3,
    pub center: Vec3, pub flag: u32 }
#[derive(Clone, Debug)]
pub struct TransDataMirror { pub basic: TransDataBasic, pub loc_src: [f32;2],
    pub mirror_flag: u32 }
/// Custom data: radii stored as float3 (z=0) because generic transform
/// code reads/writes three components; main data first, then mirror data.
#[derive(Clone, Debug, Default)]
pub struct SkinTransformData { pub radii: Vec<Vec3>, pub verts: Vec<usize>,
    pub has_skin_layer: bool }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransDataBasic>,
    pub data_mirror: Vec<TransDataMirror>, pub custom: SkinTransformData,
    pub use_mirror_axis: [bool;3] }
impl TransDataContainer {
    pub fn use_mirror_axis_any(&self) -> bool { self.use_mirror_axis.iter().any(|b| *b) } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransMode { SkinResize, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState { Running, Cancel }
#[derive(Clone, Debug)]
pub struct TransInfo { pub flag: u32, pub mode: TransMode, pub state: TransState,
    pub around_local_origins: bool }
impl Default for TransInfo { fn default() -> Self { Self { flag:0,
    mode:TransMode::SkinResize, state:TransState::Running, around_local_origins:false } } }
fn make_basic(vert_index: usize, v: &BMVert, islands: &TransIslandData,
              island_index: i32) -> TransDataBasic {
    let r = v.skin_radius.unwrap_or([0.0,0.0]);
    let loc = [r[0], r[1], 0.0];
    TransDataBasic { vert_index, iloc: loc, loc,
        center: mesh_skin_transdata_center(islands, island_index, v),
        flag: if v.selected { TD_SELECTED } else { 0 } }
}
/// Create skin-radius transform data. `mirror_map[i]` is the source vertex
/// index mirrored onto vertex i, or -1. Returns empty when the skin layer
/// is absent, or when nothing is selected outside unconnected prop edit.
pub fn create_trans_mesh_skin(t: &TransInfo, bm: &BMesh, islands: &TransIslandData,
                              mirror_map: &[i32], mirror_flags: &[u32],
                              use_mirror_axis: [bool;3]) -> TransDataContainer {
    let mut tc = TransDataContainer { use_mirror_axis, ..Default::default() };
    debug_assert_eq!(t.mode, TransMode::SkinResize);
    if !bm.verts.iter().any(|v| v.skin_radius.is_some()) { return tc; }
    tc.custom.has_skin_layer = true;
    let prop_mode = if t.flag & t_flag::T_PROP_EDIT != 0 {
        t.flag & t_flag::T_PROP_EDIT_ALL } else { 0 };
    if (prop_mode == 0 || prop_mode & t_flag::T_PROP_CONNECTED != 0)
        && bm.totvertsel() == 0 { return tc; }
    let island_of = |i: usize| -> i32 {
        if t.around_local_origins {
            islands.island_vert_map.get(i).copied().unwrap_or(-1) } else { -1 } };
    for (i, v) in bm.verts.iter().enumerate() {
        if v.hidden { continue; }
        if prop_mode != 0 || v.selected {
            tc.data.push(make_basic(i, v, islands, island_of(i))); }
    }
    if tc.use_mirror_axis_any() {
        for (i, v) in bm.verts.iter().enumerate() {
            if v.hidden { continue; }
            let src = mirror_map.get(i).copied().unwrap_or(-1);
            if src < 0 { continue; }
            if prop_mode == 0 && !v.selected { continue; }
            if let Some(src_v) = bm.verts.get(src as usize) {
                let mut basic = make_basic(i, v, islands, island_of(i));
                let mf = mirror_flags.get(i).copied().unwrap_or(0);
                basic.flag |= mf;
                tc.data_mirror.push(TransDataMirror { basic,
                    loc_src: src_v.skin_radius.unwrap_or([0.0,0.0]), mirror_flag: mf });
            }
        }
    }
    let total = tc.data.len() + tc.data_mirror.len();
    tc.custom.radii = Vec::with_capacity(total);
    tc.custom.verts = Vec::with_capacity(total);
    for td in &tc.data { tc.custom.radii.push(td.loc); tc.custom.verts.push(td.vert_index); }
    for td in &tc.data_mirror {
        tc.custom.radii.push(td.basic.loc); tc.custom.verts.push(td.basic.vert_index); }
    tc
}
/// Write radii back to BMesh (two components; z discarded).
pub fn skin_radius_write_bmesh(tc: &TransDataContainer, bm: &mut BMesh) {
    for (i, &vi) in tc.custom.verts.iter().enumerate() {
        if let (Some(v), Some(r)) = (bm.verts.get_mut(vi), tc.custom.radii.get(i)) {
            v.skin_radius = Some([r[0], r[1]]); } }
}
/// Mirror entries take the radius of their source vertex.
pub fn mesh_skin_apply_to_mirror(tc: &mut TransDataContainer, bm: &BMesh) {
    let offset = tc.data.len();
    for (j, td) in tc.data_mirror.iter().enumerate() {
        if let Some(slot) = tc.custom.radii.get_mut(offset + j) {
            *slot = [td.loc_src[0], td.loc_src[1], 0.0]; }
        let _ = bm;
    }
}
/// Recalc: on cancel restore initial radii; otherwise apply mirror, then
/// write back and tag geometry.
pub fn recalc_data_mesh_skin(t: &TransInfo, tc: &mut TransDataContainer,
                             bm: &mut BMesh) -> Option<u32> {
    if t.state == TransState::Cancel {
        for (i, td) in tc.data.iter().enumerate() {
            if let Some(r) = tc.custom.radii.get_mut(i) { *r = td.iloc; } }
        let offset = tc.data.len();
        for (j, td) in tc.data_mirror.iter().enumerate() {
            if let Some(r) = tc.custom.radii.get_mut(offset + j) { *r = td.basic.iloc; } }
    } else {
        mesh_skin_apply_to_mirror(tc, bm);
    }
    skin_radius_write_bmesh(tc, bm);
    if tc.data.is_empty() && tc.data_mirror.is_empty() { None }
    else { Some(ID_RECALC_GEOMETRY) }
}
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_MESH_SKIN: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: t_flag::T_EDIT | t_flag::T_POINTS, create_trans_data: "createTransMeshSkin",
    recalc_data: "recalcData_mesh_skin", special_aftertrans_update: None };
#[cfg(test)]
mod tests { use super::*;
    fn bm() -> BMesh { BMesh { verts: vec![
        BMVert::new([0.0;3], true, [0.5,0.25]),
        BMVert::new([1.0,0.0,0.0], false, [1.0,1.0]),
        { let mut v = BMVert::new([2.0,0.0,0.0], true, [2.0,2.0]); v.hidden = true; v } ] } }
    #[test] fn selected_only_radius_as_float3() {
        let tc = create_trans_mesh_skin(&TransInfo::default(), &bm(),
            &TransIslandData::default(), &[-1,-1,-1], &[0;3], [false;3]);
        assert_eq!(tc.data.len(), 1);
        assert_eq!(tc.data[0].loc, [0.5,0.25,0.0]);
        assert_eq!(tc.data[0].flag, TD_SELECTED); }
    #[test] fn prop_includes_unselected_visible() {
        let t = TransInfo { flag: t_flag::T_PROP_EDIT, ..Default::default() };
        let tc = create_trans_mesh_skin(&t, &bm(), &TransIslandData::default(),
            &[-1;3], &[0;3], [false;3]);
        assert_eq!(tc.data.len(), 2); }
    #[test] fn missing_layer_is_empty() {
        let mut m = bm(); for v in &mut m.verts { v.skin_radius = None; }
        let tc = create_trans_mesh_skin(&TransInfo::default(), &m,
            &TransIslandData::default(), &[-1;3], &[0;3], [false;3]);
        assert!(tc.data.is_empty() && !tc.custom.has_skin_layer); }
    #[test] fn mirror_and_write_back() {
        let mut m = bm();
        let mut tc = create_trans_mesh_skin(&TransInfo::default(), &m,
            &TransIslandData::default(), &[-1,0,-1], &[0,4,0], [true,false,false]);
        // Mirror only for selected/prop verts: vert 1 unselected, no prop.
        assert!(tc.data_mirror.is_empty());
        let t = TransInfo { flag: t_flag::T_PROP_EDIT, ..Default::default() };
        tc = create_trans_mesh_skin(&t, &m, &TransIslandData::default(),
            &[-1,0,-1], &[0,4,0], [true,false,false]);
        assert_eq!(tc.data_mirror.len(), 1);
        assert_eq!(tc.data_mirror[0].loc_src, [0.5,0.25]);
        assert_eq!(recalc_data_mesh_skin(&t, &mut tc, &mut m), Some(ID_RECALC_GEOMETRY));
        assert_eq!(m.verts[1].skin_radius, Some([0.5,0.25])); }
    #[test] fn island_center_fallback() {
        let islands = TransIslandData { centers: vec![[9.0;3]],
                                        island_vert_map: vec![0,-1,-1] };
        let t = TransInfo { around_local_origins:true, ..Default::default() };
        let tc = create_trans_mesh_skin(&t, &bm(), &islands, &[-1;3], &[0;3], [false;3]);
        assert_eq!(tc.data[0].center, [9.0;3]); }
}
