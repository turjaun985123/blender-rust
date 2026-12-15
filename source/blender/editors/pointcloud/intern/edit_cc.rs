//! Rust port of `source/blender/editors/pointcloud/intern/edit.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/pointcloud/intern/edit.cc";
pub const ORIGINAL_LINES: u32 = 48;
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

/// Copy only `mask` points (all attributes gather; parameters carried over).
pub fn copy_selection(src: &PointCloud, mask: &[usize]) -> PointCloud {
    if mask.len() == src.totpoint() { return src.clone(); }
    src.gather(mask)
}
/// Remove selected points in place; false when nothing would remain changed
/// (i.e. selection empty / attribute absent meaning all-selected is removed
/// only if inverse is non-empty — upstream returns false when inverse == all).
pub fn remove_selection(pc: &mut PointCloud) -> bool {
    let keep: Vec<usize> = match &pc.selection {
        None => Vec::new(), // all selected -> keep none
        Some(s) => s.iter().enumerate().filter(|(_, &v)| !v).map(|(i, _)| i).collect() };
    if keep.len() == pc.totpoint() { return false; }
    *pc = copy_selection(pc, &keep);
    true
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn remove() { let mut pc = PointCloud { positions: vec![[0.0;3],[1.0;3]],
        selection: Some(vec![true,false]), ..Default::default() };
        assert!(remove_selection(&mut pc)); assert_eq!(pc.totpoint(), 1);
        let mut pc2 = PointCloud { positions: vec![[0.0;3]], selection: Some(vec![false]), ..Default::default() };
        assert!(!remove_selection(&mut pc2)); } }
