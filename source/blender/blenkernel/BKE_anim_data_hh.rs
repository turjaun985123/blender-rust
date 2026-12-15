// Rust port of upstream Blender file `source/blender/blenkernel/BKE_anim_data.hh` (commit 7d892b4e).
// Animation data attached to data-blocks: actions, drivers, NLA.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_anim_data.hh";
pub const ORIGINAL_LINES: u32 = 220;
pub const STATUS: &str = "written-partial: AnimData/ID reduced to action+drivers+fcurves; library override and blend IO are placeholders, action slots cache is a flag";

/// One F-Curve (reduced: RNA path + array index + key count).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub key_count: usize,
    pub is_driver: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BAction {
    pub name: String,
    pub fcurves: Vec<FCurve>,
    pub users: i32,
    pub is_library: bool,
}
#[derive(Clone, Debug, Default)]
pub struct AnimData {
    pub action: Option<BAction>,
    pub drivers: Vec<FCurve>,
    pub nla_tracks: Vec<String>,
    pub flag: i32,
}
#[derive(Clone, Debug, Default)]
pub struct Id {
    pub name: String, // includes two-char type prefix
    pub anim_data: Option<Box<AnimData>>,
    pub is_library: bool,
}
impl Id {
    pub fn id_type(&self) -> i16 {
        let b = self.name.as_bytes();
        if b.len() >= 2 { ((b[0] as i16) << 8) | b[1] as i16 } else { 0 }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Main {
    pub ids: Vec<Id>,
    pub action_slots_user_cache_valid: bool,
}
#[derive(Clone, Debug, Default)]
pub struct ReportList { pub messages: Vec<String> }
/// AnimData together with its owner ID (indices into Main here).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnedAnimData { pub owner_id_index: usize }

/// ID types that can have animation data (two-char codes).
pub fn id_type_can_have_animdata(id_type: i16) -> bool {
    let code = [(id_type >> 8) as u8, id_type as u8];
    matches!(&code, b"OB" | b"ME" | b"CU" | b"CV" | b"CA" | b"LA" | b"MA" | b"TE"
        | b"WO" | b"SC" | b"AR" | b"KE" | b"NT" | b"GP" | b"PT" | b"VO" | b"LS")
}
pub fn id_can_have_animdata(id: &Id) -> bool { id_type_can_have_animdata(id.id_type()) }
pub fn bke_animdata_from_id(id: &Id) -> Option<&AnimData> { id.anim_data.as_deref() }
pub fn bke_animdata_ensure_id(id: &mut Id) -> Option<&mut AnimData> {
    if !id_can_have_animdata(id) { return None; }
    Some(id.anim_data.get_or_insert_with(|| Box::new(AnimData::default())))
}
pub fn bke_animdata_set_action(reports: &mut ReportList, id: &mut Id, act: Option<BAction>) -> bool {
    let Some(adt) = bke_animdata_ensure_id(id) else {
        reports.messages.push(format!("ID cannot have animation data: {}", id.name));
        return false;
    };
    adt.action = act;
    true
}
pub fn bke_animdata_action_editable(adt: &AnimData) -> bool {
    adt.action.as_ref().map(|a| !a.is_library).unwrap_or(false)
}
pub fn bke_animdata_free(id: &mut Id, _do_id_user: bool) { id.anim_data = None; }
pub fn bke_animdata_id_is_animated(id: &Id) -> bool {
    id.anim_data.as_ref().map(|adt| {
        adt.action.as_ref().map(|a| !a.fcurves.is_empty()).unwrap_or(false)
            || !adt.drivers.is_empty()
            || !adt.nla_tracks.is_empty()
    }).unwrap_or(false)
}
/// Visit IDs referenced by the AnimData (action here).
pub fn bke_animdata_foreach_id(adt: &AnimData, mut func: impl FnMut(&str)) {
    if let Some(action) = &adt.action { func(&action.name); }
}
pub fn bke_animdata_copy(_bmain: &Main, adt: &AnimData, _flag: i32) -> AnimData { adt.clone() }
pub fn bke_animdata_copy_in_lib(
    _bmain: &Main, _owner_library: Option<&str>, adt: &AnimData, _flag: i32,
) -> AnimData {
    adt.clone()
}
pub fn bke_animdata_copy_id(_bmain: &Main, id_to: &mut Id, id_from: &Id, _flag: i32) -> bool {
    if !id_can_have_animdata(id_to) { return false; }
    id_to.anim_data = id_from.anim_data.clone();
    true
}
/// Make the ID's action a single-user copy.
pub fn bke_animdata_copy_id_action(_bmain: &Main, id: &mut Id) {
    if let Some(adt) = &mut id.anim_data {
        if let Some(action) = &mut adt.action { action.users = 1; }
    }
}
pub fn bke_animdata_duplicate_id_action(_bmain: &Main, id: &mut Id, _duplicate_flags: u32) {
    bke_animdata_copy_id_action(_bmain, id);
}
/// How merge-copy treats the action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum AnimDataMergeCopyMode {
    /// Keep destination action.
    KeepDst = 0,
    /// Use src action (make a new copy).
    SrcCopy = 1,
    /// Use src action (reference the existing version).
    SrcRef = 2,
}
pub fn bke_animdata_merge_copy(
    _bmain: &Main, dst_id: &mut Id, src_id: &Id,
    action_mode: AnimDataMergeCopyMode, _fix_drivers: bool,
) {
    let Some(src_adt) = &src_id.anim_data else { return };
    let Some(dst_adt) = bke_animdata_ensure_id(dst_id) else { return };
    dst_adt.drivers = src_adt.drivers.clone();
    dst_adt.nla_tracks = src_adt.nla_tracks.clone();
    match action_mode {
        AnimDataMergeCopyMode::KeepDst => {}
        AnimDataMergeCopyMode::SrcCopy | AnimDataMergeCopyMode::SrcRef => {
            dst_adt.action = src_adt.action.clone();
        }
    }
}
/// Placeholder serialization of the action name + driver paths.
pub fn bke_animdata_blend_write(id: &Id) -> Vec<u8> {
    match &id.anim_data {
        Some(adt) => {
            let mut parts = vec![adt.action.as_ref().map(|a| a.name.clone()).unwrap_or_default()];
            parts.extend(adt.drivers.iter().map(|d| d.rna_path.clone()));
            parts.join("\0").into_bytes()
        }
        None => Vec::new(),
    }
}
pub fn bke_animdata_blend_read_data(data: &[u8], id: &mut Id) {
    if data.is_empty() { return; }
    let text = String::from_utf8_lossy(data);
    let mut parts = text.split('\0');
    let action_name = parts.next().unwrap_or_default().to_owned();
    if let Some(adt) = bke_animdata_ensure_id(id) {
        if !action_name.is_empty() {
            adt.action = Some(BAction { name: action_name, ..Default::default() });
        }
        adt.drivers = parts.map(|p| FCurve {
            rna_path: p.to_owned(), is_driver: true, ..Default::default()
        }).collect();
    }
}
pub fn bke_animdata_liboverride_post_process(_id: &mut Id) {}
pub fn bke_animdata_main_cb(bmain: &mut Main, mut func: impl FnMut(&mut Id, &mut AnimData)) {
    for id in &mut bmain.ids {
        // Take the AnimData out so the callback can hold `&mut Id` and
        // `&mut AnimData` at once; restore it unless the callback
        // installed a replacement.
        if let Some(mut adt) = id.anim_data.take() {
            func(id, &mut adt);
            if id.anim_data.is_none() {
                id.anim_data = Some(adt);
            }
        }
    }
}
pub fn bke_fcurves_main_cb(bmain: &Main, mut func: impl FnMut(&Id, &FCurve)) {
    for id in &bmain.ids { bke_fcurves_id_cb(id, &mut func); }
}
pub fn bke_fcurves_id_cb(id: &Id, func: &mut impl FnMut(&Id, &FCurve)) {
    if let Some(adt) = &id.anim_data {
        if let Some(action) = &adt.action {
            for fcurve in &action.fcurves { func(id, fcurve); }
        }
        for driver in &adt.drivers { func(id, driver); }
    }
}
pub mod animdata {
    use super::{AnimData, Main};
    pub fn action_slots_user_cache_invalidate(bmain: &mut Main) {
        bmain.action_slots_user_cache_valid = false;
    }
    pub fn prop_is_animated(adt: Option<&AnimData>, rna_path: &str, array_index: i32) -> bool {
        let Some(adt) = adt else { return false };
        let matches = |f: &super::FCurve| {
            f.rna_path == rna_path && (f.array_index == array_index || f.array_index < 0)
        };
        adt.action.as_ref().map(|a| a.fcurves.iter().any(matches)).unwrap_or(false)
            || adt.drivers.iter().any(matches)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn animdata_lifecycle() {
        let mut id = Id { name: "OBCube".into(), ..Default::default() };
        assert!(id_can_have_animdata(&id));
        assert!(!bke_animdata_id_is_animated(&id));
        let mut reports = ReportList::default();
        let action = BAction { name: "Walk".into(), fcurves: vec![FCurve {
            rna_path: "location".into(), array_index: 0, key_count: 2, is_driver: false,
        }], ..Default::default() };
        assert!(bke_animdata_set_action(&mut reports, &mut id, Some(action)));
        assert!(bke_animdata_id_is_animated(&id));
        assert!(animdata::prop_is_animated(bke_animdata_from_id(&id), "location", 0));
        assert!(!animdata::prop_is_animated(bke_animdata_from_id(&id), "scale", 0));
        bke_animdata_free(&mut id, true);
        assert!(bke_animdata_from_id(&id).is_none());
    }
}
