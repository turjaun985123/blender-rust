//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_mesh_vert_cdata.cc`.
//! Write-only; local stand-ins replace BMesh/island machinery.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/transform/transform_convert_mesh_vert_cdata.cc";
pub const ORIGINAL_LINES: u32 = 234;
pub const STATUS: &str =
    "written-partial: island calculation and depsgraph tagging are stand-ins";
pub mod t_flag { pub const T_EDIT: u32 = 1 << 0; pub const T_POINTS: u32 = 1 << 1;
    pub const T_PROP_EDIT: u32 = 1 << 4; pub const T_PROP_CONNECTED: u32 = 1 << 5;
    pub const T_PROP_EDIT_ALL: u32 = T_PROP_EDIT | T_PROP_CONNECTED; }
pub const TD_SELECTED: u32 = 1 << 0;
pub const ID_RECALC_GEOMETRY: u32 = 1 << 1;
pub const BEVEL_WEIGHT_VERT_LAYER: &str = "bevel_weight_vert";
pub const CREASE_VERT_LAYER: &str = "crease_vert";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransMode { BWeight, VertCrease, Other }
impl TransMode { pub fn layer_name(self) -> &'static str {
    match self { TransMode::BWeight => BEVEL_WEIGHT_VERT_LAYER, _ => CREASE_VERT_LAYER } } }
pub type Vec3 = [f32; 3];
#[derive(Clone, Debug)]
pub struct BMVert { pub co: Vec3, pub hidden: bool, pub selected: bool,
    pub layers: Vec<(String, f32)> }
impl BMVert {
    pub fn new(co: Vec3, selected: bool) -> Self {
        Self { co, hidden:false, selected, layers: Vec::new() } }
    pub fn layer(&self, name: &str) -> f32 {
        self.layers.iter().find(|(n,_)| n == name).map(|(_,v)| *v).unwrap_or(0.0) }
    pub fn set_layer(&mut self, name: &str, value: f32) {
        if let Some(s) = self.layers.iter_mut().find(|(n,_)| n == name) { s.1 = value; }
        else { self.layers.push((name.to_string(), value)); } }
}
#[derive(Clone, Debug, Default)]
pub struct BMesh { pub verts: Vec<BMVert>, pub layer_names: Vec<String> }
impl BMesh {
    pub fn totvertsel(&self) -> usize {
        self.verts.iter().filter(|v| v.selected && !v.hidden).count() }
    pub fn ensure_layer(&mut self, name: &str) {
        if !self.layer_names.iter().any(|n| n == name) {
            self.layer_names.push(name.to_string());
            for v in &mut self.verts { let x = v.layer(name); v.set_layer(name, x); } } }
}
#[derive(Clone, Debug, Default)]
pub struct TransIslandData { pub centers: Vec<Vec3>, pub island_vert_map: Vec<i32> }
pub fn mesh_cdata_transdata_center(islands: &TransIslandData, island_index: i32,
                                   vert: &BMVert) -> Vec3 {
    if island_index >= 0 {
        if let Some(c) = islands.centers.get(island_index as usize) { return *c; } }
    vert.co
}
#[derive(Clone, Debug)]
pub struct TransDataBasic { pub vert_index: usize, pub center: Vec3, pub flag: u32,
    pub ival: f32 }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransDataBasic>,
    pub layer_name: &'static str }
#[derive(Clone, Debug)]
pub struct TransInfo { pub flag: u32, pub mode: TransMode,
    pub around_local_origins: bool }
impl Default for TransInfo { fn default() -> Self { Self { flag:0,
    mode:TransMode::VertCrease, around_local_origins:false } } }
/// Create vertex custom-data transform entries (bevel weight or crease).
/// The layer is created on demand; hidden verts never participate;
/// proportional editing adds unselected visible verts, but connected
/// proportional editing still needs a selection to start from.
pub fn create_trans_mesh_vert_cdata(t: &TransInfo, bm: &mut BMesh,
                                    islands: &TransIslandData) -> TransDataContainer {
    debug_assert!(matches!(t.mode, TransMode::BWeight | TransMode::VertCrease));
    let prop_mode = if t.flag & t_flag::T_PROP_EDIT != 0 {
        t.flag & t_flag::T_PROP_EDIT_ALL } else { 0 };
    let layer_name = t.mode.layer_name();
    let mut tc = TransDataContainer { data: Vec::new(), layer_name };
    if (prop_mode == 0 || prop_mode & t_flag::T_PROP_CONNECTED != 0)
        && bm.totvertsel() == 0 { return tc; }
    bm.ensure_layer(layer_name);
    for (i, v) in bm.verts.iter().enumerate() {
        if v.hidden { continue; }
        if prop_mode == 0 && !v.selected { continue; }
        let island_index = if t.around_local_origins {
            islands.island_vert_map.get(i).copied().unwrap_or(-1) } else { -1 };
        tc.data.push(TransDataBasic { vert_index: i,
            center: mesh_cdata_transdata_center(islands, island_index, v),
            flag: if v.selected { TD_SELECTED } else { 0 },
            ival: v.layer(layer_name) });
    }
    tc
}
pub fn flush_trans_mesh_vert_cdata(tc: &TransDataContainer, bm: &mut BMesh, vals: &[f32]) {
    for (i, td) in tc.data.iter().enumerate() {
        if let (Some(v), Some(x)) = (bm.verts.get_mut(td.vert_index), vals.get(i)) {
            v.set_layer(tc.layer_name, *x); } }
}
pub fn recalc_data_mesh_cdata() -> u32 { ID_RECALC_GEOMETRY }
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_MESH_VERT_C_DATA: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: t_flag::T_EDIT | t_flag::T_POINTS,
    create_trans_data: "createTransMeshVertCData",
    recalc_data: "recalcData_mesh_cdata", special_aftertrans_update: None };
#[cfg(test)]
mod tests { use super::*;
    fn bm() -> BMesh { let mut a = BMVert::new([0.0;3], true);
        a.set_layer(CREASE_VERT_LAYER, 0.3);
        let b = BMVert::new([1.0,0.0,0.0], false);
        let mut c = BMVert::new([2.0,0.0,0.0], true); c.hidden = true;
        BMesh { verts: vec![a,b,c], layer_names: vec![] } }
    #[test] fn crease_selected_only() {
        let mut m = bm();
        let tc = create_trans_mesh_vert_cdata(&TransInfo::default(), &mut m,
                                              &TransIslandData::default());
        assert_eq!(tc.data.len(), 1); assert_eq!(tc.data[0].ival, 0.3);
        assert_eq!(tc.layer_name, CREASE_VERT_LAYER); }
    #[test] fn bweight_layer_created_and_flushed() {
        let mut m = bm();
        let t = TransInfo { mode: TransMode::BWeight, ..Default::default() };
        let tc = create_trans_mesh_vert_cdata(&t, &mut m, &TransIslandData::default());
        assert!(m.layer_names.iter().any(|n| n == BEVEL_WEIGHT_VERT_LAYER));
        flush_trans_mesh_vert_cdata(&tc, &mut m, &[0.9]);
        assert_eq!(m.verts[0].layer(BEVEL_WEIGHT_VERT_LAYER), 0.9); }
    #[test] fn prop_and_connected_gate() {
        let mut m = bm();
        let t = TransInfo { flag: t_flag::T_PROP_EDIT, ..Default::default() };
        assert_eq!(create_trans_mesh_vert_cdata(&t, &mut m,
            &TransIslandData::default()).data.len(), 2);
        m.verts[0].selected = false;
        let t = TransInfo { flag: t_flag::T_PROP_EDIT | t_flag::T_PROP_CONNECTED,
                            ..Default::default() };
        assert!(create_trans_mesh_vert_cdata(&t, &mut m,
            &TransIslandData::default()).data.is_empty()); }
    #[test] fn island_center_used_for_local_origins() {
        let mut m = bm();
        let islands = TransIslandData { centers: vec![[5.0;3]],
                                        island_vert_map: vec![0,-1,-1] };
        let t = TransInfo { around_local_origins:true, ..Default::default() };
        let tc = create_trans_mesh_vert_cdata(&t, &mut m, &islands);
        assert_eq!(tc.data[0].center, [5.0;3]); }
}
