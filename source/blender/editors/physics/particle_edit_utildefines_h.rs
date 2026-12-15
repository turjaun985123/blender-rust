//! Rust port of `source/blender/editors/physics/particle_edit_utildefines.h` (editors; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/physics/particle_edit_utildefines.h";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";

//! Iteration predicates replacing the upstream LOOP_* macros.
pub const PEP_HIDE: u32 = 1 << 0;
pub const PEP_EDIT_RECALC: u32 = 1 << 1;
pub const PEP_TAG: u32 = 1 << 2;
pub const PEK_HIDE: u32 = 1 << 0;
pub const PEK_SELECT: u32 = 1 << 1;
pub const PEK_TAG: u32 = 1 << 2;
pub const PEK_USE_WCO: u32 = 1 << 3;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditKey { pub co: [f32; 3], pub world_co: [f32; 3], pub flag: u32, pub time: f32, pub weight: f32 }
impl EditKey {
    pub fn key_wco(&self) -> [f32; 3] { if self.flag & PEK_USE_WCO != 0 { self.world_co } else { self.co } }
    pub fn visible(&self) -> bool { self.flag & PEK_HIDE == 0 }
    pub fn selected_visible(&self) -> bool { self.flag & PEK_SELECT != 0 && self.visible() }
    pub fn tagged(&self) -> bool { self.flag & PEK_TAG != 0 }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditPoint { pub keys: Vec<EditKey>, pub flag: u32 }
impl EditPoint {
    pub fn visible(&self) -> bool { self.flag & PEP_HIDE == 0 }
    pub fn edited(&self) -> bool { self.flag & PEP_EDIT_RECALC != 0 }
    pub fn tagged(&self) -> bool { self.flag & PEP_TAG != 0 }
    pub fn is_selected(&self) -> bool { self.keys.iter().any(|k| k.selected_visible()) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointFilter { All, Visible, Selected, Unselected, Edited, Tagged }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyFilter { All, Visible, Selected, Tagged }
pub fn point_matches(p: &EditPoint, f: PointFilter) -> bool {
    match f { PointFilter::All => true, PointFilter::Visible => p.visible(),
        PointFilter::Selected => p.is_selected(), PointFilter::Unselected => !p.is_selected(),
        PointFilter::Edited => p.edited(), PointFilter::Tagged => p.tagged() }
}
pub fn key_matches(k: &EditKey, f: KeyFilter) -> bool {
    match f { KeyFilter::All => true, KeyFilter::Visible => k.visible(),
        KeyFilter::Selected => k.selected_visible(), KeyFilter::Tagged => k.tagged() }
}
pub fn loop_points<'a>(points: &'a [EditPoint], f: PointFilter) -> impl Iterator<Item = (usize, &'a EditPoint)> + 'a {
    points.iter().enumerate().filter(move |(_, p)| point_matches(p, f))
}
pub fn loop_keys<'a>(point: &'a EditPoint, f: KeyFilter) -> impl Iterator<Item = (usize, &'a EditKey)> + 'a {
    point.keys.iter().enumerate().filter(move |(_, k)| key_matches(k, f))
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn filters() { let p = EditPoint { flag: 0, keys: vec![EditKey{flag:PEK_SELECT,..Default::default()}] };
        assert!(point_matches(&p, PointFilter::Selected)); assert_eq!(loop_keys(&p, KeyFilter::Selected).count(), 1); } }
