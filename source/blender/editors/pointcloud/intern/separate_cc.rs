//! Rust port of `source/blender/editors/pointcloud/intern/separate.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/pointcloud/intern/separate.cc";
pub const ORIGINAL_LINES: u32 = 116;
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
pub const POINTCLOUD_OT_SEPARATE: OperatorDef = OperatorDef {
    idname: "POINTCLOUD_OT_separate", name: "Separate",
    description: "Separate selected geometry into a new point cloud",
    poll: "editable_pointcloud_in_edit_mode_poll", flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"] };
fn copy_selection(src: &PointCloud, mask: &[usize]) -> PointCloud { src.gather(mask) }
/// For each source, split selected points into a new cloud (returned paired
/// with source index); sources keep the complement. Empty selection skipped.
/// Cancelled when no source produced a new cloud.
pub fn separate_exec(sources: &mut [PointCloud]) -> Result<Vec<(usize, PointCloud)>, &'static str> {
    let mut created = Vec::new();
    for (i, pc) in sources.iter_mut().enumerate() {
        let mask = pc.selected_mask();
        if mask.is_empty() { continue; }
        let dst = copy_selection(pc, &mask);
        let inverse: Vec<usize> = (0..pc.totpoint()).filter(|j| !mask.contains(j)).collect();
        *pc = copy_selection(pc, &inverse);
        created.push((i, dst));
    }
    if created.is_empty() { Err("OPERATOR_CANCELLED") } else { Ok(created) }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn split() { let mut v = vec![PointCloud { positions: vec![[0.0;3],[1.0;3],[2.0;3]],
        selection: Some(vec![true,false,true]), name: "P".into(), ..Default::default() }];
        let out = separate_exec(&mut v).unwrap();
        assert_eq!(out[0].1.totpoint(), 2); assert_eq!(v[0].totpoint(), 1); } }
