//! Rust port of `source/blender/bmesh/intern/bmesh_callback_generic.hh` (commit 7d892b4e).
//! Generic element-filter callbacks: declarations plus the `*_simple`
//! macro packings expressed as typed constructors.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_callback_generic.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 30;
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

pub type ElemCallback = fn(&ElemHeads, BMElemRef, u32) -> bool;
/// Packing used by `BM_elem_cb_check_hflag_ex_simple`: positive flag in the
/// low byte, negative flag shifted by 8.
pub fn pack_hflag_pair(hflag_p: u8, hflag_n: u8) -> u32 { hflag_p as u32 | ((hflag_n as u32) << 8) }
pub fn unpack_hflag_pair(pair: u32) -> (u8, u8) { ((pair & 0xff) as u8, (pair >> 8) as u8) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HFlagCheck { Enabled(u8), Disabled(u8), Ex { positive: u8, negative: u8 } }
impl HFlagCheck {
    pub fn user_data(&self) -> u32 {
        match *self { Self::Enabled(f) | Self::Disabled(f) => f as u32,
            Self::Ex { positive, negative } => pack_hflag_pair(positive, negative) }
    }
    pub fn test(&self, heads: &ElemHeads, ele: BMElemRef) -> bool {
        match *self {
            Self::Enabled(f) => heads.flag_test(ele, f) != 0,
            Self::Disabled(f) => heads.flag_test(ele, f) == 0,
            Self::Ex { positive, negative } =>
                heads.flag_test(ele, positive) != 0 && heads.flag_test(ele, negative) == 0,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn packing_roundtrip() {
        assert_eq!(unpack_hflag_pair(pack_hflag_pair(0x05, 0x80)), (0x05, 0x80));
        let heads = ElemHeads { heads: vec![(BMElemRef::Vert(0), BMHeaderLite { htype: 1, hflag: 0x05 })] };
        assert!(HFlagCheck::Enabled(0x01).test(&heads, BMElemRef::Vert(0)));
        assert!(HFlagCheck::Disabled(0x02).test(&heads, BMElemRef::Vert(0)));
        assert!(HFlagCheck::Ex { positive: 0x01, negative: 0x02 }.test(&heads, BMElemRef::Vert(0)));
        assert!(!HFlagCheck::Ex { positive: 0x01, negative: 0x04 }.test(&heads, BMElemRef::Vert(0)));
    }
}
