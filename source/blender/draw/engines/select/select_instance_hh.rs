//! Rust equivalent of upstream `source/blender/draw/engines/select/select_instance.hh` (write-only conversion, commit 7d892b4e).
//! SelectBuf/SelectMap: contiguous select ids, output buffer modes, result readback.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/select/select_instance.hh";
pub const ORIGINAL_LINES: u32 = 341;
pub const STATUS: &str = "written-partial";
pub const OMISSIONS: &str = "GPU buffers/barriers/readback recorded as state + CPU conversion logic; debug name map omitted";

pub const SELECT_DATA: i32 = 4;
pub const SELECT_ID_IN: i32 = 5;
pub const SELECT_ID_OUT: i32 = 6;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionType { Disabled = 0, Enabled = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Id(pub u32);
impl Id { pub fn get(&self) -> u32 { self.0 } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum SelectType { SelectAll = 0, SelectPickAll = 1, SelectPickNearest = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SelectInfoData { pub cursor: [i32;2], pub mode: u32, pub radius: i32 }
#[derive(Clone, Debug)]
pub struct SelectBuf {
    pub selection_type: SelectionType,
    pub select_buf: Vec<u32>,
}
impl SelectBuf {
    pub fn new(t: SelectionType) -> Self { Self { selection_type: t, select_buf: Vec::new() } }
    pub fn select_clear(&mut self) {
        if self.selection_type != SelectionType::Disabled { self.select_buf.clear(); }
    }
    pub fn select_append(&mut self, id: Id) {
        if self.selection_type != SelectionType::Disabled { self.select_buf.push(id.get()); }
    }
    /// SSBO slot bound on the sub-pass, if enabled.
    pub fn bind_slot(&self) -> Option<i32> {
        (self.selection_type != SelectionType::Disabled).then_some(SELECT_ID_IN)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HitResult { pub id: u32, pub depth: u32 }
#[derive(Clone, Debug)]
pub struct SelectMap {
    pub selection_type: SelectionType,
    pub select_id_map: Vec<u32>,
    pub in_front_map: Vec<bool>,
    pub select_output_buf: Vec<u32>,
    pub dummy_select_buf: [u32; 4],
    pub info_buf: SelectInfoData,
    pub clipping_plane_count: i32,
}
impl SelectMap {
    pub fn new(t: SelectionType) -> Self {
        Self { selection_type: t, select_id_map: Vec::new(), in_front_map: Vec::new(),
               select_output_buf: Vec::new(), dummy_select_buf: [0;4],
               info_buf: SelectInfoData::default(), clipping_plane_count: 0 }
    }
    pub fn select_invalid_id() -> Id { Id(u32::MAX) }
    /// Contiguous internal id for object runtime select id | sub-object id.
    /// sub_object_id == u32::MAX (armature workaround) becomes 0.
    pub fn select_id(&mut self, object_select_id: u32, sub_object_id: u32,
                     draw_in_front: bool) -> Id {
        if self.selection_type == SelectionType::Disabled { return Id(0); }
        let sub = if sub_object_id == u32::MAX { 0 } else { sub_object_id };
        let id = self.select_id_map.len() as u32;
        self.select_id_map.push(object_select_id | sub);
        self.in_front_map.push(draw_in_front);
        Id(id)
    }
    pub fn begin_sync(&mut self, clipping_plane_count: i32) {
        if self.selection_type == SelectionType::Disabled { return; }
        self.clipping_plane_count = clipping_plane_count;
        self.select_id_map.clear();
        self.in_front_map.clear();
    }
    /// Output buffer size: ceil to multiple of 4, at least 4.
    pub fn end_sync(&mut self) {
        if self.selection_type == SelectionType::Disabled { return; }
        let n = ((self.select_id_map.len() + 3) / 4 * 4).max(4);
        self.select_output_buf.resize(n, 0);
    }
    /// Clear value per mode: bitmap 0, pick modes UINT_MAX (atomicMin).
    pub fn pre_draw_clear(&mut self, mode: SelectType, cursor: [i32;2], radius: i32) {
        if self.selection_type == SelectionType::Disabled { return; }
        self.info_buf = SelectInfoData { cursor, mode: mode as u32, radius };
        let v = if mode == SelectType::SelectAll { 0 } else { u32::MAX };
        for x in &mut self.select_output_buf { *x = v; }
    }
    pub fn read_result(&self) -> Vec<HitResult> {
        if self.selection_type == SelectionType::Disabled { return Vec::new(); }
        let mut hits = Vec::new();
        match self.info_buf.mode {
            0 => for i in 0..self.select_id_map.len() {
                if (self.select_output_buf[i/32] >> (i%32)) & 1 != 0 {
                    hits.push(HitResult { id: self.select_id_map[i], depth: 0xFFFF });
                }
            },
            1 => for i in 0..self.select_id_map.len() {
                if self.select_output_buf[i] != u32::MAX {
                    let mut depth = self.select_output_buf[i];
                    if self.in_front_map[i] {
                        depth = (f32::from_bits(depth) / 100.0).to_bits();
                    }
                    hits.push(HitResult { id: self.select_id_map[i], depth });
                }
            },
            _ => for i in 0..self.select_id_map.len() {
                if self.select_output_buf[i] != u32::MAX {
                    let mut depth = self.select_output_buf[i];
                    if self.in_front_map[i] {
                        let mask = 0x00FF_FFFFu32 << 8;
                        let off = ((depth & mask) >> 8) / 100;
                        depth = (depth & !mask) | (off << 8);
                    }
                    if hits.is_empty() || depth < hits[0].depth {
                        hits = vec![HitResult { id: self.select_id_map[i], depth }];
                    }
                }
            },
        }
        hits
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn map_flow() {
        let mut m = SelectMap::new(SelectionType::Enabled);
        m.begin_sync(0);
        assert_eq!(m.select_id(10, u32::MAX, false).get(), 0);
        assert_eq!(m.select_id(20, 1, true).get(), 1);
        m.end_sync();
        assert_eq!(m.select_output_buf.len(), 4);
        m.pre_draw_clear(SelectType::SelectAll, [0,0], 0);
        m.select_output_buf[0] = 0b10;
        assert_eq!(m.read_result(), vec![HitResult{id:21, depth:0xFFFF}]);
        m.pre_draw_clear(SelectType::SelectPickNearest, [0,0], 0);
        m.select_output_buf[0] = (500<<8)|3;
        m.select_output_buf[1] = (400<<8)|9;
        let hits = m.read_result();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].depth, (4<<8)|9); // in-front depth divided by 100
        assert_eq!(SelectMap::select_invalid_id().get(), u32::MAX);
    }
    #[test] fn disabled() {
        let mut m = SelectMap::new(SelectionType::Disabled);
        assert_eq!(m.select_id(5,0,false).get(), 0);
        assert!(m.read_result().is_empty());
    }
}
