//! Rust port of `source/blender/editors/pointcloud/intern/join.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/pointcloud/intern/join.cc";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written-partial: instance realization/attribute merging and object unlinking over stand-ins";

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

pub type Mat4 = [[f32; 4]; 4];
pub fn transform_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [0,1,2].map(|r| m[r][0]*p[0] + m[r][1]*p[1] + m[r][2]*p[2] + m[r][3]) }
#[derive(Clone, Debug)]
pub struct JoinObject { pub name: String, pub is_pointcloud: bool, pub selected: bool,
    pub editable: bool, pub cloud: PointCloud, pub world_to_active: Mat4 }
#[derive(Debug, PartialEq, Eq)]
pub enum JoinError { ActiveNotSelected, NoPointCloudData }
impl JoinError { pub fn report(&self) -> &'static str { match self {
    JoinError::ActiveNotSelected => "Active object is not a selected point cloud object",
    JoinError::NoPointCloudData => "No point cloud data to join" } } }
/// Join selected editable point-cloud objects into the active one, applying
/// each object's world-to-active transform; returns names to unlink.
pub fn join_objects_exec(active: &mut JoinObject, others: &[JoinObject]) -> Result<Vec<String>, JoinError> {
    if !active.selected { return Err(JoinError::ActiveNotSelected); }
    let mut joined = active.cloud.clone();
    let mut unlink = Vec::new();
    for ob in others.iter().filter(|o| o.selected && o.editable && o.is_pointcloud) {
        for p in &ob.cloud.positions { joined.positions.push(transform_point(&ob.world_to_active, *p)); }
        if joined.radius.len() == active.cloud.totpoint() && ob.cloud.radius.len() == ob.cloud.totpoint() {
            joined.radius.extend(&ob.cloud.radius); }
        unlink.push(ob.name.clone());
    }
    if joined.totpoint() == 0 { return Err(JoinError::NoPointCloudData); }
    joined.selection = None;
    active.cloud = joined;
    Ok(unlink)
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn join_translates() { let ident = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
        let mut shift = ident; shift[0][3] = 10.0;
        let mut a = JoinObject { name:"A".into(), is_pointcloud:true, selected:true, editable:true,
            cloud: PointCloud{positions:vec![[0.0;3]],..Default::default()}, world_to_active: ident };
        let b = JoinObject { name:"B".into(), is_pointcloud:true, selected:true, editable:true,
            cloud: PointCloud{positions:vec![[1.0,0.0,0.0]],..Default::default()}, world_to_active: shift };
        assert_eq!(join_objects_exec(&mut a,&[b]).unwrap(), vec!["B".to_string()]);
        assert_eq!(a.cloud.positions[1], [11.0,0.0,0.0]); } }
