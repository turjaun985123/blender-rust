//! Rust port of `source/blender/editors/pointcloud/intern/duplicate.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/pointcloud/intern/duplicate.cc";
pub const ORIGINAL_LINES: u32 = 86;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointCloud {
    pub positions: Vec<[f32; 3]>,
    /// `.selection` attribute; `None` means everything selected.
    pub selection: Option<Vec<bool>>,
    pub radius: Vec<f32>,
    pub name: String,
}
impl PointCloud {
    pub fn totpoint(&self) -> usize { self.positions.len() }
    pub fn selected_mask(&self) -> Vec<usize> {
        match &self.selection { None => (0..self.totpoint()).collect(),
            Some(s) => s.iter().enumerate().filter(|(_, &v)| v).map(|(i, _)| i).collect() } }
    fn gather(&self, mask: &[usize]) -> PointCloud {
        PointCloud { positions: mask.iter().map(|&i| self.positions[i]).collect(),
            selection: self.selection.as_ref().map(|s| mask.iter().map(|&i| s[i]).collect()),
            radius: if self.radius.len() == self.totpoint() { mask.iter().map(|&i| self.radius[i]).collect() } else { Vec::new() },
            name: self.name.clone() } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub poll: &'static str, pub flags: &'static [&'static str] }
pub const POINTCLOUD_OT_DUPLICATE: OperatorDef = OperatorDef {
    idname: "POINTCLOUD_OT_duplicate", name: "Duplicate", description: "Copy selected points",
    poll: "editable_pointcloud_in_edit_mode_poll", flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"] };
/// Append copies of masked points; originals keep attributes, copies gathered.
pub fn duplicate_points(pc: &mut PointCloud, mask: &[usize]) {
    let copies = pc.gather(mask);
    pc.positions.extend(copies.positions);
    if pc.radius.len() + mask.len() == pc.positions.len() { pc.radius.extend(copies.radius); }
}
/// Exec over each editable cloud: drop old selection, duplicate, select copies.
pub fn duplicate_exec(clouds: &mut [PointCloud]) -> &'static str {
    for pc in clouds {
        let mask = pc.selected_mask();
        if mask.is_empty() { continue; }
        pc.selection = None;
        duplicate_points(pc, &mask);
        let mut sel = vec![false; pc.totpoint()];
        for v in sel.iter_mut().skip(pc.totpoint() - mask.len()) { *v = true; }
        pc.selection = Some(sel);
    }
    "OPERATOR_FINISHED"
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn dup_selects_copies() { let mut v = vec![PointCloud { positions: vec![[0.0;3],[2.0;3]],
        selection: Some(vec![false,true]), ..Default::default() }];
        duplicate_exec(&mut v); assert_eq!(v[0].totpoint(), 3);
        assert_eq!(v[0].selection, Some(vec![false,false,true])); } }
