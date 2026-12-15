//! Rust mirror of `source/blender/draw/DRW_select_buffer.hh` (selection ids).
//! CPU-mirror: element ranges, selection context, and pure CPU sampling
//! queries over a stand-in id buffer (original draws ids to a frame-buffer).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/DRW_select_buffer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 123;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Object(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Base(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Depsgraph(pub u64);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IndexRange { pub start: u32, pub size: u32 }

impl IndexRange {
    pub fn new(start: u32, size: u32) -> Self { Self { start, size } }
    pub fn end(&self) -> u32 { self.start + self.size }
    pub fn contains(&self, i: u32) -> bool { i >= self.start && i < self.end() }
    pub fn is_empty(&self) -> bool { self.size == 0 }
}

pub mod elem_type {
    pub const FACE: u8 = b'f';
    pub const EDGE: u8 = b'e';
    pub const VERT: u8 = b'v';
}

/// Frame-buffer index ranges for one mesh's elements.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ElemIndexRanges {
    pub face: IndexRange,
    pub edge: IndexRange,
    pub vert: IndexRange,
    pub total: IndexRange,
}

impl ElemIndexRanges {
    pub fn layout(offset: u32, faces: u32, edges: u32, verts: u32) -> Self {
        let face = IndexRange::new(offset, faces);
        let edge = IndexRange::new(face.end(), edges);
        let vert = IndexRange::new(edge.end(), verts);
        Self { face, edge, vert, total: IndexRange::new(offset, faces + edges + verts) }
    }
    pub fn range_for(&self, kind: u8) -> Option<IndexRange> {
        match kind {
            elem_type::FACE => Some(self.face),
            elem_type::EDGE => Some(self.edge),
            elem_type::VERT => Some(self.vert),
            _ => None,
        }
    }
    pub fn resolve(&self, sel_id: u32) -> Option<(u32, u8)> {
        for (range, kind) in [(self.face, elem_type::FACE),
            (self.edge, elem_type::EDGE), (self.vert, elem_type::VERT)] {
            if range.contains(sel_id) { return Some((sel_id - range.start, kind)); }
        }
        None
    }
}

/// `SELECTID_Context`.
#[derive(Debug, Clone, Default)]
pub struct SelectIdContext {
    pub objects: Vec<Object>,
    pub elem_ranges: HashMap<Object, ElemIndexRanges>,
    pub max_index_drawn_len: u32,
    pub select_mode: i16,
    pub persmat: [f32; 16],
    pub depsgraph_last_update: u64,
}

impl SelectIdContext {
    pub fn is_dirty(&self, depsgraph_update: u64, persmat: &[f32; 16]) -> bool {
        depsgraph_update != self.depsgraph_last_update || *persmat != self.persmat
    }
    /// `DRW_select_buffer_elem_get` -> (element, base index, type).
    pub fn elem_get(&self, sel_id: u32) -> Option<(u32, u32, u8)> {
        if sel_id >= self.max_index_drawn_len { return None; }
        for (base_index, object) in self.objects.iter().enumerate() {
            if let Some(ranges) = self.elem_ranges.get(object) {
                if ranges.total.contains(sel_id) {
                    let (elem, kind) = ranges.resolve(sel_id)?;
                    return Some((elem, base_index as u32, kind));
                }
            }
        }
        None
    }
    pub fn offset_for_object_elem(&self, object: Object, kind: u8) -> u32 {
        self.elem_ranges.get(&object)
            .and_then(|r| r.range_for(kind))
            .map(|r| r.start).unwrap_or(0)
    }
}

/// `DRW_select_buffer_context_create` from bases + (face, edge, vert) counts.
pub fn context_create(bases: &[Base], counts: &[(u32, u32, u32)],
    select_mode: i16) -> SelectIdContext {
    let mut ctx = SelectIdContext { select_mode, ..Default::default() };
    let mut offset = 0u32;
    for (i, base) in bases.iter().enumerate() {
        let object = Object(base.0);
        let (f, e, v) = counts.get(i).copied().unwrap_or((0, 0, 0));
        let ranges = ElemIndexRanges::layout(offset, f, e, v);
        offset = ranges.total.end();
        ctx.objects.push(object);
        ctx.elem_ranges.insert(object, ranges);
    }
    ctx.max_index_drawn_len = offset;
    ctx
}

/// Stand-in id buffer, row-major; stored value is sel_id+1, 0 = background.
#[derive(Debug, Clone, Default)]
pub struct SelectBuffer { pub width: u32, pub height: u32, pub ids: Vec<u32> }

/// Inclusive rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }

impl SelectBuffer {
    pub fn sample(&self, x: i32, y: i32) -> u32 {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return 0;
        }
        self.ids[(y as u32 * self.width + x as u32) as usize]
    }
    pub fn read_rect(&self, rect: Rect) -> Vec<u32> {
        let mut out = Vec::new();
        for y in rect.ymin..=rect.ymax {
            for x in rect.xmin..=rect.xmax { out.push(self.sample(x, y)); }
        }
        out
    }
    fn bitmap_where<F: Fn(i32, i32) -> bool>(&self, rect: Rect, drawn_len: u32,
        inside: F) -> Vec<bool> {
        let mut bits = vec![false; drawn_len as usize];
        for y in rect.ymin..=rect.ymax {
            for x in rect.xmin..=rect.xmax {
                if !inside(x, y) { continue; }
                let id = self.sample(x, y);
                if id > 0 && id - 1 < drawn_len { bits[(id - 1) as usize] = true; }
            }
        }
        bits
    }
    pub fn bitmap_from_rect(&self, rect: Rect, drawn_len: u32) -> Vec<bool> {
        if self.ids.is_empty() { return Vec::new(); }
        self.bitmap_where(rect, drawn_len, |_, _| true)
    }
    pub fn bitmap_from_circle(&self, center: [i32; 2], radius: i32,
        drawn_len: u32) -> Vec<bool> {
        if self.ids.is_empty() { return Vec::new(); }
        let rect = Rect { xmin: center[0] - radius, xmax: center[0] + radius,
            ymin: center[1] - radius, ymax: center[1] + radius };
        let r2 = radius * radius;
        self.bitmap_where(rect, drawn_len, |x, y| {
            let dx = x - center[0];
            let dy = y - center[1];
            dx * dx + dy * dy <= r2
        })
    }
    pub fn bitmap_from_poly(&self, poly: &[[i32; 2]], rect: Rect,
        drawn_len: u32) -> Vec<bool> {
        if self.ids.is_empty() || poly.len() < 3 { return Vec::new(); }
        self.bitmap_where(rect, drawn_len, |x, y| point_in_polygon(x, y, poly))
    }
    pub fn sample_point(&self, center: [i32; 2]) -> u32 {
        self.sample(center[0], center[1])
    }
    /// Closest id in [id_min, id_max]; `dist` in/out search bound.
    pub fn find_nearest_to_point(&self, center: [i32; 2], id_min: u32,
        id_max: u32, dist: &mut u32) -> u32 {
        let mut best_id = 0u32;
        let mut best_d2 = (*dist as i64) * (*dist as i64);
        for y in 0..self.height as i32 {
            for x in 0..self.width as i32 {
                let id = self.sample(x, y);
                if id == 0 || id - 1 < id_min || id - 1 > id_max { continue; }
                let dx = (x - center[0]) as i64;
                let dy = (y - center[1]) as i64;
                let d2 = dx * dx + dy * dy;
                if d2 < best_d2 || (best_id == 0 && d2 <= best_d2) {
                    best_d2 = d2;
                    best_id = id;
                }
            }
        }
        if best_id != 0 { *dist = (best_d2 as f64).sqrt() as u32; }
        best_id
    }
}

fn point_in_polygon(x: i32, y: i32, poly: &[[i32; 2]]) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let [xi, yi] = poly[i];
        let [xj, yj] = poly[j];
        if (yi > y) != (yj > y) {
            let x_hit = xi as f64 + (y - yi) as f64 * (xj - xi) as f64 / (yj - yi) as f64;
            if (x as f64) < x_hit { inside = !inside; }
        }
        j = i;
    }
    inside
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn context_and_elem_get() {
        let ctx = context_create(&[Base(10), Base(11)], &[(2, 3, 4), (1, 0, 0)], 0);
        assert_eq!(ctx.max_index_drawn_len, 10);
        assert_eq!(ctx.elem_get(0), Some((0, 0, elem_type::FACE)));
        assert_eq!(ctx.elem_get(3), Some((1, 0, elem_type::EDGE)));
        assert_eq!(ctx.elem_get(9), Some((0, 1, elem_type::FACE)));
        assert_eq!(ctx.elem_get(10), None);
        assert_eq!(ctx.offset_for_object_elem(Object(11), elem_type::FACE), 9);
    }
    #[test]
    fn bitmap_queries() {
        let buf = SelectBuffer { width: 3, height: 3,
            ids: vec![0, 0, 0, 0, 5, 0, 0, 0, 2] };
        let rect = Rect { xmin: 0, xmax: 2, ymin: 0, ymax: 2 };
        let bits = buf.bitmap_from_rect(rect, 8);
        assert!(bits[4] && bits[1]);
        let circle = buf.bitmap_from_circle([1, 1], 0, 8);
        assert!(circle[4] && !circle[1]);
        let mut dist = 10u32;
        assert_eq!(buf.find_nearest_to_point([1, 1], 0, 7, &mut dist), 5);
        assert_eq!(dist, 0);
    }
}
