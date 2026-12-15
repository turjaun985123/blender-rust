//! Rust port of `source/blender/editors/space_clip/tracking_ops_stabilize.cc` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/tracking_ops_stabilize.cc";
pub const ORIGINAL_LINES: u32 = 299;
pub const STATUS: &str = "written";

// DNA_tracking_types.h, verified.
pub const TRACK_SELECT: i32 = 1 << 0;
pub const TRACK_USE_2D_STAB: i32 = 1 << 8;
pub const TRACK_USE_2D_STAB_ROT: i32 = 1 << 12;
#[derive(Clone, Debug, Default)]
pub struct Track { pub name: String, pub flag: i32 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StabKind { Location, Rotation }
impl StabKind { pub fn flag(self) -> i32 { match self {
    StabKind::Location => TRACK_USE_2D_STAB, StabKind::Rotation => TRACK_USE_2D_STAB_ROT } } }
pub const OPERATORS: &[(&str, &str)] = &[
    ("CLIP_OT_stabilize_2d_add", "Add Stabilization Tracks"),
    ("CLIP_OT_stabilize_2d_remove", "Remove Stabilization Track"),
    ("CLIP_OT_stabilize_2d_select", "Select Stabilization Tracks"),
    ("CLIP_OT_stabilize_2d_rotation_add", "Add Stabilization Rotation Tracks"),
    ("CLIP_OT_stabilize_2d_rotation_remove", "Remove Stabilization Rotation Track"),
    ("CLIP_OT_stabilize_2d_rotation_select", "Select Stabilization Rotation Tracks")];
/// Poll: clip editor in tracking mode with a clip present.
pub fn stabilize_2d_poll(has_clip: bool, tracking_mode: bool) -> bool { has_clip && tracking_mode }
fn add(tracks: &mut [Track], kind: StabKind) -> usize {
    let mut n = 0;
    for t in tracks.iter_mut() {
        if t.flag & TRACK_SELECT != 0 && t.flag & kind.flag() == 0 { t.flag |= kind.flag(); n += 1; }
    } n
}
fn remove_active(tracks: &mut [Track], active: Option<usize>, kind: StabKind) -> bool {
    match active.and_then(|i| tracks.get_mut(i)) {
        Some(t) if t.flag & kind.flag() != 0 => { t.flag &= !kind.flag(); true }
        _ => false,
    }
}
fn select(tracks: &mut [Track], kind: StabKind) -> usize {
    // Upstream replaces the selection with the stabilization set.
    let mut n = 0;
    for t in tracks.iter_mut() {
        if t.flag & kind.flag() != 0 { t.flag |= TRACK_SELECT; n += 1; }
        else { t.flag &= !TRACK_SELECT; }
    } n
}
pub fn stabilize_2d_add_exec(t: &mut [Track]) -> usize { add(t, StabKind::Location) }
pub fn stabilize_2d_rotation_add_exec(t: &mut [Track]) -> usize { add(t, StabKind::Rotation) }
pub fn stabilize_2d_remove_exec(t: &mut [Track], a: Option<usize>) -> bool { remove_active(t, a, StabKind::Location) }
pub fn stabilize_2d_rotation_remove_exec(t: &mut [Track], a: Option<usize>) -> bool { remove_active(t, a, StabKind::Rotation) }
pub fn stabilize_2d_select_exec(t: &mut [Track]) -> usize { select(t, StabKind::Location) }
pub fn stabilize_2d_rotation_select_exec(t: &mut [Track]) -> usize { select(t, StabKind::Rotation) }
/// Anchor for stabilization is the first location track, if any.
pub fn stabilization_anchor(tracks: &[Track]) -> Option<usize> {
    tracks.iter().position(|t| t.flag & TRACK_USE_2D_STAB != 0) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn add_select_remove() {
        let mut ts = vec![Track{name:"a".into(),flag:TRACK_SELECT},
                          Track{name:"b".into(),flag:0}, Track{name:"c".into(),flag:TRACK_SELECT}];
        assert_eq!(stabilize_2d_add_exec(&mut ts), 2);
        assert_eq!(stabilize_2d_rotation_add_exec(&mut ts), 2);
        ts[1].flag |= TRACK_SELECT;
        assert_eq!(stabilize_2d_select_exec(&mut ts), 2);
        assert_eq!(ts[1].flag & TRACK_SELECT, 0);
        assert!(stabilize_2d_remove_exec(&mut ts, Some(0)));
        assert!(!stabilize_2d_remove_exec(&mut ts, Some(0)));
        assert_eq!(stabilization_anchor(&ts), Some(2));
    }
}
