//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_pointcloud.cc`.
//! Write-only; local stand-ins replace attribute/index-mask machinery.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/transform/transform_convert_pointcloud.cc";
pub const ORIGINAL_LINES: u32 = 164;
pub const STATUS: &str =
    "written-partial: attribute access, threading and depsgraph tagging are stand-ins";
pub mod t_flag { pub const T_EDIT: u32 = 1 << 0; pub const T_POINTS: u32 = 1 << 1;
    pub const T_PROP_EDIT: u32 = 1 << 4; pub const T_PROP_CONNECTED: u32 = 1 << 5;
    pub const T_PROP_EDIT_ALL: u32 = T_PROP_EDIT | T_PROP_CONNECTED; }
pub const TD_SELECTED: u32 = 1 << 0;
pub const ID_RECALC_GEOMETRY: u32 = 1 << 1;
pub const SELECTION_ATTRIBUTE: &str = ".selection";
pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY3: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
pub fn pseudo_invert_m3(m: &Mat3) -> Mat3 {
    let (a,b,c,d,e,f,g,h,i) = (m[0][0],m[0][1],m[0][2],m[1][0],m[1][1],m[1][2],m[2][0],m[2][1],m[2][2]);
    let det = a*(e*i-f*h) - b*(d*i-f*g) + c*(d*h-e*g);
    if det.abs() <= 1e-12 { return [[0.0;3];3]; }
    let s = 1.0/det;
    [[(e*i-f*h)*s,(c*h-b*i)*s,(b*f-c*e)*s],[(f*g-d*i)*s,(a*i-c*g)*s,(c*d-a*f)*s],
     [(d*h-e*g)*s,(b*g-a*h)*s,(a*e-b*d)*s]]
}
#[derive(Clone, Debug, Default)]
pub struct PointCloud { pub positions: Vec<Vec3>, pub radii: Vec<f32>,
    /// `.selection` attribute; absent means every point is selected.
    pub selection: Option<Vec<bool>>, pub positions_changed: bool }
impl PointCloud {
    pub fn totpoint(&self) -> usize { self.positions.len() }
    pub fn is_selected(&self, i: usize) -> bool {
        self.selection.as_ref().map(|s| s.get(i).copied().unwrap_or(true))
            .unwrap_or(true) }
    pub fn radius(&self, i: usize) -> f32 { self.radii.get(i).copied().unwrap_or(0.0) }
}
#[derive(Clone, Debug, Default)]
pub struct PointCloudTransformData { pub selection: Vec<usize>,
    pub positions: Vec<Vec3>, pub radii: Vec<f32> }
#[derive(Clone, Debug)]
pub struct TransData { pub point_index: usize, pub iloc: Vec3, pub center: Vec3,
    pub flag: u32, pub mtx: Mat3, pub smtx: Mat3, pub ival: Option<f32> }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData>,
    pub custom: PointCloudTransformData }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransMode { CurveShrinkFatten, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState { Running, Cancel }
#[derive(Clone, Debug)]
pub struct TransInfo { pub flag: u32, pub mode: TransMode, pub state: TransState }
impl Default for TransInfo { fn default() -> Self { Self { flag:0,
    mode:TransMode::Other, state:TransState::Running } } }
/// Gather selected points (all points under proportional editing, with
/// unselected ones unflagged so falloff can move them). Shrink/fatten
/// additionally gathers radii as the edited scalar.
pub fn create_trans_pointcloud_verts(t: &TransInfo, pc: &PointCloud,
                                     object_to_world: Mat3) -> TransDataContainer {
    let prop = t.flag & t_flag::T_PROP_EDIT_ALL != 0;
    let shrink = t.mode == TransMode::CurveShrinkFatten;
    let selection: Vec<usize> = (0..pc.totpoint())
        .filter(|&i| prop || pc.is_selected(i)).collect();
    let mut custom = PointCloudTransformData { selection: selection.clone(),
        positions: selection.iter().map(|&i| pc.positions[i]).collect(),
        radii: if shrink { selection.iter().map(|&i| pc.radius(i)).collect() }
               else { Vec::new() } };
    let smtx = pseudo_invert_m3(&object_to_world);
    let data = selection.iter().enumerate().map(|(k, &i)| TransData {
        point_index: i, iloc: custom.positions[k], center: custom.positions[k],
        flag: if pc.is_selected(i) { TD_SELECTED } else { 0 },
        mtx: object_to_world, smtx,
        ival: if shrink { Some(custom.radii[k]) } else { None } }).collect();
    custom.selection = selection;
    TransDataContainer { data, custom }
}
/// Scatter edited positions (or radii for shrink/fatten) back; cancel
/// restores the gathered originals first.
pub fn recalc_data_pointcloud(t: &TransInfo, tc: &mut TransDataContainer,
                              pc: &mut PointCloud,
                              edited_positions: &[Vec3],
                              edited_radii: &[f32]) -> Option<u32> {
    if t.state == TransState::Cancel {
        // Originals are already in custom storage; scatter them unchanged.
    } else if t.mode == TransMode::CurveShrinkFatten {
        for (k, r) in edited_radii.iter().enumerate() {
            if let Some(slot) = tc.custom.radii.get_mut(k) { *slot = *r; } }
    } else {
        for (k, p) in edited_positions.iter().enumerate() {
            if let Some(slot) = tc.custom.positions.get_mut(k) { *slot = *p; } }
    }
    if tc.custom.selection.is_empty() { return None; }
    if t.mode == TransMode::CurveShrinkFatten {
        for (k, &i) in tc.custom.selection.iter().enumerate() {
            if i >= pc.radii.len() { pc.radii.resize(i + 1, 0.0); }
            pc.radii[i] = tc.custom.radii[k]; }
    } else {
        for (k, &i) in tc.custom.selection.iter().enumerate() {
            pc.positions[i] = tc.custom.positions[k]; }
        pc.positions_changed = true;
    }
    Some(ID_RECALC_GEOMETRY)
}
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_POINT_CLOUD: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: t_flag::T_EDIT | t_flag::T_POINTS,
    create_trans_data: "pointcloud::createTransPointCloudVerts",
    recalc_data: "pointcloud::recalcData_pointcloud", special_aftertrans_update: None };
#[cfg(test)]
mod tests { use super::*;
    fn pc() -> PointCloud { PointCloud {
        positions: vec![[0.0;3],[1.0,0.0,0.0],[2.0,0.0,0.0]],
        radii: vec![0.1,0.2,0.3], selection: Some(vec![true,false,true]),
        positions_changed:false } }
    #[test] fn selected_gathered() {
        let tc = create_trans_pointcloud_verts(&TransInfo::default(), &pc(), IDENTITY3);
        assert_eq!(tc.custom.selection, vec![0,2]);
        assert!(tc.data.iter().all(|d| d.flag == TD_SELECTED)); }
    #[test] fn prop_gathers_all_unselected_unflagged() {
        let t = TransInfo { flag: t_flag::T_PROP_EDIT, ..Default::default() };
        let tc = create_trans_pointcloud_verts(&t, &pc(), IDENTITY3);
        assert_eq!(tc.data.len(), 3); assert_eq!(tc.data[1].flag, 0); }
    #[test] fn absent_selection_means_all_selected() {
        let mut p = pc(); p.selection = None;
        let tc = create_trans_pointcloud_verts(&TransInfo::default(), &p, IDENTITY3);
        assert_eq!(tc.data.len(), 3); }
    #[test] fn shrink_fatten_edits_radii_not_positions() {
        let mut p = pc();
        let t = TransInfo { mode: TransMode::CurveShrinkFatten, ..Default::default() };
        let mut tc = create_trans_pointcloud_verts(&t, &p, IDENTITY3);
        assert_eq!(tc.data[0].ival, Some(0.1));
        assert_eq!(recalc_data_pointcloud(&t, &mut tc, &mut p, &[], &[1.0,3.0]),
                   Some(ID_RECALC_GEOMETRY));
        assert_eq!(p.radii, vec![1.0,0.2,3.0]);
        assert_eq!(p.positions[0], [0.0;3]); }
    #[test] fn cancel_scatters_originals() {
        let mut p = pc();
        let t = TransInfo { state: TransState::Cancel, ..Default::default() };
        let mut tc = create_trans_pointcloud_verts(&t, &p, IDENTITY3);
        recalc_data_pointcloud(&t, &mut tc, &mut p, &[[9.0;3],[9.0;3]], &[]);
        assert_eq!(p.positions[0], [0.0;3]); }
}
