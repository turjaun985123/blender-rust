//! Rust port of `source/blender/bmesh/intern/bmesh_callback_generic.cc` (commit 7d892b4e).
//! Implementations of the generic hflag / identity filter callbacks.
//! `void *user_data` becomes a packed `u32` (flags) or an element ref.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_callback_generic.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 47;
/// Conversion status of this file.
pub const STATUS: &str = "written";


#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BMElemRef { Vert(u32), Edge(u32), Loop(u32), Face(u32) }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMHeaderLite { pub htype: u8, pub hflag: u8 }
#[derive(Clone, Debug, Default)]
pub struct ElemHeads { pub heads: Vec<(BMElemRef, BMHeaderLite)> }
impl ElemHeads {
    pub fn hflag(&self, ele: BMElemRef) -> u8 {
        self.heads.iter().find(|(e, _)| *e == ele).map(|(_, h)| h.hflag).unwrap_or(0)
    }
    pub fn flag_test(&self, ele: BMElemRef, hflag: u8) -> u8 { self.hflag(ele) & hflag }
}

pub fn bm_elem_cb_check_hflag_ex(heads: &ElemHeads, ele: BMElemRef, user_data: u32) -> bool {
    let hflag_p = (user_data & 0xff) as u8;
    let hflag_n = (user_data >> 8) as u8;
    heads.flag_test(ele, hflag_p) != 0 && heads.flag_test(ele, hflag_n) == 0
}
pub fn bm_elem_cb_check_hflag_enabled(heads: &ElemHeads, ele: BMElemRef, user_data: u32) -> bool {
    heads.flag_test(ele, user_data as u8) != 0
}
pub fn bm_elem_cb_check_hflag_disabled(heads: &ElemHeads, ele: BMElemRef, user_data: u32) -> bool {
    heads.flag_test(ele, user_data as u8) == 0
}
pub fn bm_elem_cb_check_elem_not_equal(ele: BMElemRef, user_data: BMElemRef) -> bool { ele != user_data }
/// Convenience: filter a slice of elements with any of the callbacks.
pub fn filter_elems(heads: &ElemHeads, elems: &[BMElemRef], cb: fn(&ElemHeads, BMElemRef, u32) -> bool, user_data: u32) -> Vec<BMElemRef> {
    elems.iter().copied().filter(|&e| cb(heads, e, user_data)).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn heads() -> ElemHeads { ElemHeads { heads: vec![
        (BMElemRef::Vert(0), BMHeaderLite { htype: 1, hflag: 0b101 }),
        (BMElemRef::Vert(1), BMHeaderLite { htype: 1, hflag: 0b010 }),
        (BMElemRef::Edge(0), BMHeaderLite { htype: 2, hflag: 0 }),
    ] } }
    #[test] fn callbacks() {
        let h = heads(); let v0 = BMElemRef::Vert(0);
        assert!(bm_elem_cb_check_hflag_enabled(&h, v0, 0b001));
        assert!(!bm_elem_cb_check_hflag_enabled(&h, v0, 0b010));
        assert!(bm_elem_cb_check_hflag_disabled(&h, v0, 0b010));
        assert!(bm_elem_cb_check_hflag_ex(&h, v0, 0b001 | (0b010 << 8)));
        assert!(!bm_elem_cb_check_hflag_ex(&h, v0, 0b001 | (0b100 << 8)));
        assert!(bm_elem_cb_check_elem_not_equal(v0, BMElemRef::Vert(1)));
        assert_eq!(filter_elems(&h, &[v0, BMElemRef::Vert(1)], bm_elem_cb_check_hflag_enabled, 0b001), vec![v0]);
    }
}
