//! Rust conversion of Blender `outliner_context.cc`: Outliner main-region
//! context members (`id`, `selected_ids`). DNA flag/type values verified
//! against `DNA_outliner_types.h`.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/outliner_context.cc";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written";
pub const TSE_CLOSED: u16 = 1 << 0;
pub const TSE_SELECTED: u16 = 1 << 1;
pub const TSE_ACTIVE: u16 = 1 << 9;
pub const TSE_SOME_ID: i16 = 0;
pub const TSE_NLA: i16 = 1;
pub const TSE_ID_BASE: i16 = 36;
pub const TSE_LAYER_COLLECTION: i16 = 38;
pub const NON_ID_TYPES: &[i16] = &[TSE_NLA, TSE_ID_BASE];
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeStoreElem { pub flag: u16, pub elem_type: i16, pub id: Option<u64> }
impl TreeStoreElem {
    pub fn is_selected(&self) -> bool { self.flag & TSE_SELECTED != 0 }
    pub fn is_real_id(&self) -> bool { self.id.is_some() && !NON_ID_TYPES.contains(&self.elem_type) }
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpaceOutliner { pub elements: Vec<TreeStoreElem> }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextResult { Ok, NoData, MemberNotFound }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContextData { Directory(&'static [&'static str]), IdPointer(u64), IdList(Vec<u64>), None }
pub const OUTLINER_CONTEXT_DIR: &[&str] = &["id", "selected_ids"];
pub fn outliner_context_selected_ids(space: &SpaceOutliner) -> Vec<u64> {
    space.elements.iter()
        .filter(|e| e.is_selected() && (e.elem_type == TSE_SOME_ID || e.elem_type == TSE_LAYER_COLLECTION))
        .filter_map(|e| e.id).collect()
}
/// `member == None` models a directory query.
pub fn outliner_main_region_context(space: &SpaceOutliner, member: Option<&str>) -> (ContextResult, ContextData) {
    let Some(member) = member else { return (ContextResult::Ok, ContextData::Directory(OUTLINER_CONTEXT_DIR)); };
    match member {
        "id" => match space.elements.iter().find(|e| e.flag & TSE_ACTIVE != 0) {
            Some(e) if e.is_real_id() => (ContextResult::Ok, ContextData::IdPointer(e.id.unwrap())),
            _ => (ContextResult::NoData, ContextData::None),
        },
        "selected_ids" => (ContextResult::Ok, ContextData::IdList(outliner_context_selected_ids(space))),
        _ => (ContextResult::MemberNotFound, ContextData::None),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn elem(flag: u16, t: i16, id: Option<u64>) -> TreeStoreElem { TreeStoreElem { flag, elem_type: t, id } }
    #[test] fn directory() {
        let s = SpaceOutliner::default();
        assert_eq!(outliner_main_region_context(&s, None), (ContextResult::Ok, ContextData::Directory(&["id", "selected_ids"])));
    }
    #[test] fn selected_filter() {
        let s = SpaceOutliner { elements: vec![
            elem(TSE_SELECTED, TSE_SOME_ID, Some(1)), elem(0, TSE_SOME_ID, Some(2)),
            elem(TSE_SELECTED, TSE_LAYER_COLLECTION, Some(3)), elem(TSE_SELECTED, TSE_NLA, Some(4)),
            elem(TSE_SELECTED, TSE_SOME_ID, None)] };
        assert_eq!(outliner_context_selected_ids(&s), vec![1, 3]);
    }
    #[test] fn active_id() {
        let s = SpaceOutliner { elements: vec![elem(TSE_ACTIVE, TSE_SOME_ID, Some(7))] };
        assert_eq!(outliner_main_region_context(&s, Some("id")), (ContextResult::Ok, ContextData::IdPointer(7)));
        let f = SpaceOutliner { elements: vec![elem(TSE_ACTIVE, TSE_NLA, Some(7))] };
        assert_eq!(outliner_main_region_context(&f, Some("id")).0, ContextResult::NoData);
        assert_eq!(outliner_main_region_context(&SpaceOutliner::default(), Some("bogus")).0, ContextResult::MemberNotFound);
    }
}
