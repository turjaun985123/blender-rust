//! Rust port of `source/blender/bmesh/intern/bmesh_inline.hh` (commit 7d892b4e).
//! Inline header-flag and index accessors (`BM_elem_flag_*`,
//! `BM_elem_index_*`) over a local header type.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_inline.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 134;
/// Conversion status of this file.
pub const STATUS: &str = "written";


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMHeader { pub index: i32, pub htype: u8, pub hflag: u8, pub api_flag: u8 }
impl BMHeader { pub fn new(htype: u8) -> Self { Self { index: -1, htype, hflag: 0, api_flag: 0 } } }
pub fn bm_elem_flag_test(head: &BMHeader, hflag: u8) -> u8 { head.hflag & hflag }
pub fn bm_elem_flag_test_bool(head: &BMHeader, hflag: u8) -> bool { head.hflag & hflag != 0 }
pub fn bm_elem_flag_enable(head: &mut BMHeader, hflag: u8) { head.hflag |= hflag; }
pub fn bm_elem_flag_disable(head: &mut BMHeader, hflag: u8) { head.hflag &= !hflag; }
pub fn bm_elem_flag_set(head: &mut BMHeader, hflag: u8, val: i32) {
    if val != 0 { bm_elem_flag_enable(head, hflag); } else { bm_elem_flag_disable(head, hflag); }
}
pub fn bm_elem_flag_toggle(head: &mut BMHeader, hflag: u8) { head.hflag ^= hflag; }
/// Both heads end up with the union of their flags.
pub fn bm_elem_flag_merge(head_a: &mut BMHeader, head_b: &mut BMHeader) {
    let merged = head_a.hflag | head_b.hflag;
    head_a.hflag = merged; head_b.hflag = merged;
}
/// Like merge, but `hflag_and` bits survive only if set on both.
pub fn bm_elem_flag_merge_ex(head_a: &mut BMHeader, head_b: &mut BMHeader, hflag_and: u8) {
    if (head_a.hflag & head_b.hflag) & hflag_and == 0 {
        head_a.hflag &= !hflag_and;
        head_b.hflag &= !hflag_and;
    }
    bm_elem_flag_merge(head_a, head_b);
}
pub fn bm_elem_flag_merge_into(head: &mut BMHeader, head_a: &BMHeader, head_b: &BMHeader) {
    head.hflag = head_a.hflag | head_b.hflag;
}
pub fn bm_elem_index_set(head: &mut BMHeader, index: i32) { head.index = index; }
pub fn bm_elem_index_get(head: &BMHeader) -> i32 { head.index }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn flag_ops() {
        let mut a = BMHeader::new(1); let mut b = BMHeader::new(1);
        bm_elem_flag_enable(&mut a, 0b001); bm_elem_flag_enable(&mut b, 0b110);
        assert_eq!(bm_elem_flag_test(&a, 0b111), 0b001);
        assert!(bm_elem_flag_test_bool(&b, 0b010));
        bm_elem_flag_toggle(&mut a, 0b001); assert_eq!(a.hflag, 0);
        bm_elem_flag_set(&mut a, 0b100, 1); bm_elem_flag_set(&mut a, 0b100, 0);
        assert_eq!(a.hflag, 0);
        bm_elem_flag_enable(&mut a, 0b001);
        bm_elem_flag_merge(&mut a, &mut b);
        assert_eq!((a.hflag, b.hflag), (0b111, 0b111));
        let mut c = BMHeader::new(1); bm_elem_flag_merge_into(&mut c, &a, &b);
        assert_eq!(c.hflag, 0b111);
        // merge_ex: shared bit required for hflag_and to survive
        let mut d = BMHeader { hflag: 0b101, ..BMHeader::new(1) };
        let mut e = BMHeader { hflag: 0b010, ..BMHeader::new(1) };
        bm_elem_flag_merge_ex(&mut d, &mut e, 0b100);
        assert_eq!((d.hflag, e.hflag), (0b011, 0b011));
        bm_elem_index_set(&mut d, 42); assert_eq!(bm_elem_index_get(&d), 42);
    }
}
