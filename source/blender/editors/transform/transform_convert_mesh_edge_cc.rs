//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_mesh_edge.cc`.
//! Write-only; local stand-ins replace BMesh/custom-data types.
pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_mesh_edge.cc";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written-partial: BMesh iteration and depsgraph tagging are stand-ins";
pub mod t_flag { pub const T_EDIT: u32 = 1 << 0;
    pub const T_PROP_EDIT: u32 = 1 << 4; pub const T_PROP_CONNECTED: u32 = 1 << 5; }
pub const TD_SELECTED: u32 = 1 << 0;
pub const ID_RECALC_GEOMETRY: u32 = 1 << 1;
pub const PSEUDOINVERSE_EPSILON: f32 = 1e-6;
pub const BEVEL_WEIGHT_EDGE_LAYER: &str = "bevel_weight_edge";
pub const CREASE_EDGE_LAYER: &str = "crease_edge";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransMode { BWeight, EdgeCrease, Other }
impl TransMode { pub fn layer_name(self) -> &'static str {
    match self { TransMode::BWeight => BEVEL_WEIGHT_EDGE_LAYER, _ => CREASE_EDGE_LAYER } } }
pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY3: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
pub fn pseudoinverse_m3(m: &Mat3, eps: f32) -> Mat3 {
    let (a,b,c,d,e,f,g,h,i) = (m[0][0],m[0][1],m[0][2],m[1][0],m[1][1],m[1][2],m[2][0],m[2][1],m[2][2]);
    let det = a*(e*i-f*h) - b*(d*i-f*g) + c*(d*h-e*g);
    if det.abs() <= eps { return [[0.0;3];3]; }
    let s = 1.0/det;
    [[(e*i-f*h)*s,(c*h-b*i)*s,(b*f-c*e)*s],[(f*g-d*i)*s,(a*i-c*g)*s,(c*d-a*f)*s],
     [(d*h-e*g)*s,(b*g-a*h)*s,(a*e-b*d)*s]]
}
#[derive(Clone, Debug)]
pub struct BMEdge { pub v1_co: Vec3, pub v2_co: Vec3, pub hidden: bool,
    pub selected: bool, pub layers: Vec<(String, f32)> }
impl BMEdge {
    pub fn layer(&self, name: &str) -> f32 {
        self.layers.iter().find(|(n,_)| n == name).map(|(_,v)| *v).unwrap_or(0.0) }
    pub fn set_layer(&mut self, name: &str, value: f32) {
        if let Some(slot) = self.layers.iter_mut().find(|(n,_)| n == name) { slot.1 = value; }
        else { self.layers.push((name.to_string(), value)); } }
    pub fn center(&self) -> Vec3 {
        [(self.v1_co[0]+self.v2_co[0])*0.5, (self.v1_co[1]+self.v2_co[1])*0.5,
         (self.v1_co[2]+self.v2_co[2])*0.5] }
}
#[derive(Clone, Debug, Default)]
pub struct BMesh { pub edges: Vec<BMEdge>, pub layer_names: Vec<String> }
impl BMesh { pub fn ensure_layer(&mut self, name: &str) {
    if !self.layer_names.iter().any(|n| n == name) {
        self.layer_names.push(name.to_string());
        for e in &mut self.edges { let v = e.layer(name); e.set_layer(name, v); } } } }
#[derive(Clone, Debug)]
pub struct TransData { pub edge_index: usize, pub center: Vec3, pub flag: u32,
    pub mtx: Mat3, pub smtx: Mat3, pub ival: f32 }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData>, pub layer_name: &'static str }
#[derive(Clone, Debug)]
pub struct TransInfo { pub flag: u32, pub mode: TransMode }
impl Default for TransInfo { fn default() -> Self {
    Self { flag:0, mode:TransMode::EdgeCrease } } }
/// Visible edges only; edited scalar is bevel-weight or crease layer by
/// mode, created on demand. Proportional editing adds unselected edges.
pub fn create_trans_edge(t: &TransInfo, bm: &mut BMesh, object_to_world: Mat3)
    -> TransDataContainer {
    let prop = t.flag & t_flag::T_PROP_EDIT != 0;
    let connected = t.flag & t_flag::T_PROP_CONNECTED != 0;
    let visible: Vec<usize> = bm.edges.iter().enumerate()
        .filter(|(_,e)| !e.hidden).map(|(i,_)| i).collect();
    let countsel = visible.iter().filter(|&&i| bm.edges[i].selected).count();
    let gate = if prop && !connected { visible.len() } else { countsel };
    let layer_name = t.mode.layer_name();
    let mut tc = TransDataContainer { data: Vec::new(), layer_name };
    if gate == 0 { return tc; }
    bm.ensure_layer(layer_name);
    let smtx = pseudoinverse_m3(&object_to_world, PSEUDOINVERSE_EPSILON);
    for &i in &visible { let e = &bm.edges[i];
        if !e.selected && !prop { continue; }
        tc.data.push(TransData { edge_index: i, center: e.center(),
            flag: if e.selected { TD_SELECTED } else { 0 },
            mtx: object_to_world, smtx, ival: e.layer(layer_name) }); }
    tc
}
pub fn flush_trans_edge(tc: &TransDataContainer, bm: &mut BMesh, vals: &[f32]) {
    for (i, td) in tc.data.iter().enumerate() {
        if let (Some(e), Some(v)) = (bm.edges.get_mut(td.edge_index), vals.get(i)) {
            e.set_layer(tc.layer_name, *v); } }
}
pub fn recalc_data_mesh_edge() -> u32 { ID_RECALC_GEOMETRY }
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_MESH_EDGE: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: t_flag::T_EDIT, create_trans_data: "createTransEdge",
    recalc_data: "recalcData_mesh_edge", special_aftertrans_update: None };
#[cfg(test)]
mod tests { use super::*;
    fn bm() -> BMesh { BMesh { layer_names: vec![], edges: vec![
        BMEdge { v1_co:[0.0;3], v2_co:[2.0,0.0,0.0], hidden:false, selected:true,
                 layers: vec![(CREASE_EDGE_LAYER.into(), 0.5)] },
        BMEdge { v1_co:[0.0;3], v2_co:[0.0,2.0,0.0], hidden:false, selected:false, layers: vec![] },
        BMEdge { v1_co:[0.0;3], v2_co:[0.0,0.0,2.0], hidden:true, selected:true, layers: vec![] } ] } }
    #[test] fn selected_visible_only_and_center() {
        let mut m = bm();
        let tc = create_trans_edge(&TransInfo::default(), &mut m, IDENTITY3);
        assert_eq!(tc.data.len(), 1); assert_eq!(tc.data[0].center, [1.0,0.0,0.0]);
        assert_eq!(tc.data[0].ival, 0.5); }
    #[test] fn bweight_creates_layer() {
        let mut m = bm();
        let t = TransInfo { mode: TransMode::BWeight, ..Default::default() };
        let tc = create_trans_edge(&t, &mut m, IDENTITY3);
        assert_eq!(tc.layer_name, BEVEL_WEIGHT_EDGE_LAYER);
        flush_trans_edge(&tc, &mut m, &[0.75]);
        assert_eq!(m.edges[0].layer(BEVEL_WEIGHT_EDGE_LAYER), 0.75); }
    #[test] fn prop_includes_unselected_not_hidden() {
        let mut m = bm();
        let t = TransInfo { flag: t_flag::T_PROP_EDIT, ..Default::default() };
        let tc = create_trans_edge(&t, &mut m, IDENTITY3);
        assert_eq!(tc.data.len(), 2); assert_eq!(tc.data[1].flag, 0); }
    #[test] fn connected_prop_no_selection_empty() {
        let mut m = bm(); m.edges[0].selected = false;
        let t = TransInfo { flag: t_flag::T_PROP_EDIT | t_flag::T_PROP_CONNECTED,
                            ..Default::default() };
        assert!(create_trans_edge(&t, &mut m, IDENTITY3).data.is_empty()); }
}
