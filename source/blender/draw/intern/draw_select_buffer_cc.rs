//! Rust port of selection ID buffer reading.
//!
//! The select engine renders element IDs into a texture; these
//! helpers read rectangles back, build hit bitmaps (rect/circle/
//! polygon), sample single points, find the nearest hit in a spiral
//! search, and map IDs back to object elements. The framebuffer
//! source and redraw hook are supplied by the caller.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_select_buffer.cc";
pub const ORIGINAL_LINES: u32 = 465;
pub const STATUS: &str = "written";

pub const SCE_SELECT_VERTEX: i32 = 1 << 0;
pub const SCE_SELECT_EDGE: i32 = 1 << 1;
pub const SCE_SELECT_FACE: i32 = 1 << 2;

pub type Float4x4 = [[f32; 4]; 4];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}

impl RectI {
    pub fn size_x(&self) -> i32 {
        self.xmax - self.xmin
    }
    pub fn size_y(&self) -> i32 {
        self.ymax - self.ymin
    }
    pub fn is_empty(&self) -> bool {
        self.xmin >= self.xmax || self.ymin >= self.ymax
    }
    /// Intersection; `None` when disjoint.
    pub fn intersect(&self, other: &RectI) -> Option<RectI> {
        let out = RectI {
            xmin: self.xmin.max(other.xmin),
            xmax: self.xmax.min(other.xmax),
            ymin: self.ymin.max(other.ymin),
            ymax: self.ymax.min(other.ymax),
        };
        if out.xmin > out.xmax || out.ymin > out.ymax {
            None
        } else {
            Some(out)
        }
    }
    pub fn from_point_radius(center: [i32; 2], radius: i32) -> RectI {
        RectI {
            xmin: center[0] - radius,
            xmax: center[0] + radius,
            ymin: center[1] - radius,
            ymax: center[1] + radius,
        }
    }
}

/// Packed bit vector, one bit per select index.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BitVector {
    words: Vec<u64>,
    len: usize,
}

impl BitVector {
    pub fn new(len: usize) -> Self {
        Self { words: vec![0; len.div_ceil(64)], len }
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn set(&mut self, index: usize) {
        if index < self.len {
            self.words[index / 64] |= 1 << (index % 64);
        }
    }
    pub fn get(&self, index: usize) -> bool {
        index < self.len && self.words[index / 64] >> (index % 64) & 1 != 0
    }
    pub fn count_set(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }
}

/// Half-open ID range for one element type of one object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexRange {
    pub start: u32,
    pub size: u32,
}

impl IndexRange {
    pub fn contains(&self, id: u32) -> bool {
        id >= self.start && id < self.start + self.size
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ElemIndexRanges {
    pub total: IndexRange,
    pub vert: IndexRange,
    pub edge: IndexRange,
    pub face: IndexRange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectObject {
    pub id: u64,
    pub last_update_transform: u64,
}

/// Selection context state shared across reads.
#[derive(Clone, Debug, Default)]
pub struct SelectIdContext {
    pub objects: Vec<SelectObject>,
    /// (object id, element ranges) in insertion order.
    pub elem_ranges: Vec<(u64, ElemIndexRanges)>,
    pub max_index_drawn_len: u32,
    pub persmat: Float4x4,
    pub depsgraph_last_update: u64,
    pub select_mode: i16,
}

impl SelectIdContext {
    /// Dirty when the viewport matrix changed or any drawn object was
    /// transformed since the last read. Updates the stored counter
    /// either way, as upstream does.
    pub fn is_dirty(&mut self, depsgraph_update_count: u64, persmat: &Float4x4) -> bool {
        let last_update = self.depsgraph_last_update;
        self.depsgraph_last_update = depsgraph_update_count;
        if !matrices_equal(&self.persmat, persmat, f32::EPSILON) {
            return true;
        }
        self.objects.iter().any(|object| object.last_update_transform > last_update)
    }

    pub fn elem_ranges_for(&self, object_id: u64) -> ElemIndexRanges {
        self.elem_ranges
            .iter()
            .find(|(id, _)| *id == object_id)
            .map(|(_, ranges)| *ranges)
            .unwrap_or_default()
    }
}

pub fn matrices_equal(a: &Float4x4, b: &Float4x4, epsilon: f32) -> bool {
    a.iter()
        .zip(b)
        .all(|(ca, cb)| ca.iter().zip(cb).all(|(x, y)| (x - y).abs() <= epsilon))
}

/// Region the select texture covers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelectRegion {
    pub win_x: i32,
    pub win_y: i32,
    pub persmat: Float4x4,
}

/// Source of select IDs plus the redraw hook. `read_rect` returns
/// row-major IDs for the clamped rectangle; `redraw` re-renders the
/// ID buffer when the context is dirty.
pub trait SelectFramebuffer {
    fn texture_size(&self) -> (i32, i32);
    fn read_rect(&mut self, rect: &RectI) -> Vec<u32>;
    fn redraw(&mut self);
}

/// Read IDs for `rect` (exclusive max), clamped to the region.
/// Returns `None` when the rect misses the region or nothing was
/// drawn. The buffer always has the unclamped rect's size, with
/// out-of-region pixels zero-filled.
pub fn drw_select_buffer_read<F: SelectFramebuffer>(
    context: &mut SelectIdContext,
    depsgraph_update_count: u64,
    region: &SelectRegion,
    rect: &RectI,
    framebuffer: &mut F,
) -> Option<Vec<u32>> {
    let bounds = RectI { xmin: 0, xmax: region.win_x, ymin: 0, ymax: region.win_y };
    let rect_clamp = bounds.intersect(rect)?;
    if rect_clamp.is_empty() {
        return None;
    }
    if context.is_dirty(depsgraph_update_count, &region.persmat) {
        framebuffer.redraw();
    }
    if context.max_index_drawn_len <= 1 {
        return None;
    }
    debug_assert_eq!(framebuffer.texture_size(), (region.win_x, region.win_y));

    let clamped = framebuffer.read_rect(&rect_clamp);
    if rect == &rect_clamp {
        return Some(clamped);
    }
    // Realign: place the clamped rows into the full-size buffer.
    let mut buf = vec![0u32; (rect.size_x() * rect.size_y()).max(0) as usize];
    let clamp_w = rect_clamp.size_x() as usize;
    for row in 0..rect_clamp.size_y() {
        let dst_y = (rect_clamp.ymin - rect.ymin + row) as usize;
        let dst_x = (rect_clamp.xmin - rect.xmin) as usize;
        let src = &clamped[row as usize * clamp_w..(row as usize + 1) * clamp_w];
        let dst_start = dst_y * rect.size_x() as usize + dst_x;
        buf[dst_start..dst_start + clamp_w].copy_from_slice(src);
    }
    Some(buf)
}

fn bitmap_from_ids(context: &SelectIdContext, ids: impl Iterator<Item = u32>) -> BitVector {
    debug_assert!(context.max_index_drawn_len > 0);
    let bitmap_len = (context.max_index_drawn_len - 1) as usize;
    let mut bitmap = BitVector::new(bitmap_len);
    for id in ids {
        // ID 0 wraps to a huge index and is filtered by the bound.
        let index = id.wrapping_sub(1) as usize;
        if index < bitmap_len {
            bitmap.set(index);
        }
    }
    bitmap
}

/// Hit bitmap for an inclusive rectangle.
pub fn drw_select_buffer_bitmap_from_rect<F: SelectFramebuffer>(
    context: &mut SelectIdContext,
    depsgraph_update_count: u64,
    region: &SelectRegion,
    rect: &RectI,
    framebuffer: &mut F,
) -> BitVector {
    let mut rect_px = *rect;
    rect_px.xmax += 1;
    rect_px.ymax += 1;
    match drw_select_buffer_read(context, depsgraph_update_count, region, &rect_px, framebuffer) {
        Some(buf) => bitmap_from_ids(context, buf.into_iter()),
        None => BitVector::default(),
    }
}

/// Hit bitmap for a circle; pixels strictly inside the radius count.
pub fn drw_select_buffer_bitmap_from_circle<F: SelectFramebuffer>(
    context: &mut SelectIdContext,
    depsgraph_update_count: u64,
    region: &SelectRegion,
    center: [i32; 2],
    radius: i32,
    framebuffer: &mut F,
) -> BitVector {
    let rect = RectI {
        xmin: center[0] - radius,
        xmax: center[0] + radius + 1,
        ymin: center[1] - radius,
        ymax: center[1] + radius + 1,
    };
    let Some(buf) = drw_select_buffer_read(context, depsgraph_update_count, region, &rect, framebuffer)
    else {
        return BitVector::default();
    };
    let radius_sq = radius * radius;
    let mut ids = Vec::new();
    let mut iter = buf.iter();
    for yc in -radius..=radius {
        for xc in -radius..=radius {
            let id = iter.next().copied().unwrap_or(0);
            if xc * xc + yc * yc < radius_sq {
                ids.push(id);
            }
        }
    }
    bitmap_from_ids(context, ids.into_iter())
}

/// Polygon mask callback data: pixel mask plus row width.
pub struct PolyMaskData {
    pub px: BitVector,
    pub width: i32,
}

pub fn drw_select_mask_px_cb(x: i32, x_end: i32, y: i32, data: &mut PolyMaskData) {
    let mut i = y * data.width + x;
    let mut x = x;
    loop {
        if i >= 0 {
            data.px.set(i as usize);
        }
        i += 1;
        x += 1;
        if x == x_end {
            break;
        }
    }
}

/// Scanline polygon fill over the inclusive rect, reporting spans in
/// rect-local coordinates through the mask callback.
pub fn bitmap_draw_2d_poly(rect: &RectI, poly: &[[i32; 2]], data: &mut PolyMaskData) {
    if poly.len() < 3 {
        return;
    }
    for y in rect.ymin..=rect.ymax {
        // Intersections of polygon edges with this scanline (pixel
        // centers at y + 0.5 in continuous terms; integer scanline
        // with half-open edge rule is the usual approximation).
        let mut nodes: Vec<i32> = Vec::new();
        for i in 0..poly.len() {
            let a = poly[i];
            let b = poly[(i + 1) % poly.len()];
            if (a[1] <= y && b[1] > y) || (b[1] <= y && a[1] > y) {
                let t = (y - a[1]) as f32 / (b[1] - a[1]) as f32;
                nodes.push((a[0] as f32 + t * (b[0] - a[0]) as f32).round() as i32);
            }
        }
        nodes.sort_unstable();
        for pair in nodes.chunks_exact(2) {
            let x_start = pair[0].max(rect.xmin);
            let x_end = pair[1].min(rect.xmax + 1);
            if x_start < x_end {
                drw_select_mask_px_cb(
                    x_start - rect.xmin,
                    x_end - rect.xmin,
                    y - rect.ymin,
                    data,
                );
            }
        }
    }
}

/// Hit bitmap for a polygon inside an inclusive rectangle.
pub fn drw_select_buffer_bitmap_from_poly<F: SelectFramebuffer>(
    context: &mut SelectIdContext,
    depsgraph_update_count: u64,
    region: &SelectRegion,
    poly: &[[i32; 2]],
    rect: &RectI,
    framebuffer: &mut F,
) -> BitVector {
    let mut rect_px = *rect;
    rect_px.xmax += 1;
    rect_px.ymax += 1;
    let Some(buf) =
        drw_select_buffer_read(context, depsgraph_update_count, region, &rect_px, framebuffer)
    else {
        return BitVector::default();
    };
    let mut mask = PolyMaskData {
        px: BitVector::new(buf.len()),
        width: rect.xmax - rect.xmin + 1,
    };
    bitmap_draw_2d_poly(&rect_px, poly, &mut mask);
    let ids = buf
        .iter()
        .enumerate()
        .filter(|(i, _)| mask.px.get(*i))
        .map(|(_, id)| *id);
    bitmap_from_ids(context, ids)
}

/// Single ID at a point, 0 for no hit.
pub fn drw_select_buffer_sample_point<F: SelectFramebuffer>(
    context: &mut SelectIdContext,
    depsgraph_update_count: u64,
    region: &SelectRegion,
    center: [i32; 2],
    framebuffer: &mut F,
) -> u32 {
    let rect = RectI {
        xmin: center[0],
        xmax: center[0] + 1,
        ymin: center[1],
        ymax: center[1] + 1,
    };
    drw_select_buffer_read(context, depsgraph_update_count, region, &rect, framebuffer)
        .and_then(|buf| buf.first().copied())
        .unwrap_or(0)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelectReadData {
    pub hit_offset: Option<usize>,
    pub id_min: u32,
    pub id_max: u32,
    pub r_index: u32,
}

pub fn select_buffer_test_fn(value: u32, offset: usize, data: &mut SelectReadData) -> bool {
    if value != 0 && value >= data.id_min && value < data.id_max {
        data.hit_offset = Some(offset);
        // Start at 1 to confirm a hit.
        data.r_index = (value - data.id_min) + 1;
        return true;
    }
    false
}

/// Spiral-square search order around the center of a square buffer:
/// center first, then expanding square rings.
pub fn spiral_square_offsets(width: usize, height: usize) -> Vec<(usize, usize)> {
    let center = ((height - 1) / 2, (width - 1) / 2);
    let mut out = vec![center];
    let max_radius = width.max(height) as i32;
    for radius in 1..=max_radius {
        let (cy, cx) = (center.0 as i32, center.1 as i32);
        // Walk the ring perimeter.
        let mut ring = Vec::new();
        for x in (cx - radius)..=(cx + radius) {
            ring.push((cy - radius, x));
        }
        for y in (cy - radius + 1)..=(cy + radius) {
            ring.push((y, cx + radius));
        }
        for x in ((cx - radius)..(cx + radius)).rev() {
            ring.push((cy + radius, x));
        }
        for y in ((cy - radius + 1)..(cy + radius)).rev() {
            ring.push((y, cx - radius));
        }
        for (y, x) in ring {
            if y >= 0 && x >= 0 && (y as usize) < height && (x as usize) < width {
                out.push((y as usize, x as usize));
            }
        }
        if out.len() >= width * height {
            break;
        }
    }
    out
}

/// Find the nearest ID in `[id_min, id_max)` to a point, searching a
/// square of radius `dist`. On a hit, `dist` becomes the Manhattan
/// distance and the return is the 1-based index within the range.
pub fn drw_select_buffer_find_nearest_to_point<F: SelectFramebuffer>(
    context: &mut SelectIdContext,
    depsgraph_update_count: u64,
    region: &SelectRegion,
    center: [i32; 2],
    id_min: u32,
    id_max: u32,
    dist: &mut u32,
    framebuffer: &mut F,
) -> u32 {
    let mut rect = RectI::from_point_radius(center, *dist as i32);
    rect.xmax += 1;
    rect.ymax += 1;
    let width = rect.size_x() as usize;
    let height = width;
    let Some(buf) =
        drw_select_buffer_read(context, depsgraph_update_count, region, &rect, framebuffer)
    else {
        return 0;
    };
    let mut data = SelectReadData { hit_offset: None, id_min, id_max, r_index: 0 };
    for (y, x) in spiral_square_offsets(width, height) {
        let offset = y * width + x;
        if select_buffer_test_fn(buf[offset], offset, &mut data) {
            break;
        }
    }
    if let Some(offset) = data.hit_offset {
        let hit_x = (offset % width) as i32;
        let hit_y = (offset / width) as i32;
        let center_yx = [((height - 1) / 2) as i32, ((width - 1) / 2) as i32];
        *dist = (hit_y - center_yx[0]).unsigned_abs() + (hit_x - center_yx[1]).unsigned_abs();
    }
    data.r_index
}

/// Map a select ID to (element index, base index, element type).
/// Face ranges win over edge, edge over vertex, as upstream checks.
pub fn drw_select_buffer_elem_get(
    context: &SelectIdContext,
    sel_id: u32,
) -> Option<(u32, u32, i32)> {
    for (object_id, ranges) in &context.elem_ranges {
        if !ranges.total.contains(sel_id) {
            continue;
        }
        let base_index = context.objects.iter().position(|o| o.id == *object_id)? as u32;
        if ranges.face.contains(sel_id) {
            return Some((sel_id - ranges.face.start, base_index, SCE_SELECT_FACE));
        }
        if ranges.edge.contains(sel_id) {
            return Some((sel_id - ranges.edge.start, base_index, SCE_SELECT_EDGE));
        }
        if ranges.vert.contains(sel_id) {
            return Some((sel_id - ranges.vert.start, base_index, SCE_SELECT_VERTEX));
        }
    }
    None
}

/// ID offset where an object's elements of one type start.
pub fn drw_select_buffer_context_offset_for_object_elem(
    context: &SelectIdContext,
    evaluated_object_id: u64,
    elem_type: i32,
) -> u32 {
    let ranges = context.elem_ranges_for(evaluated_object_id);
    match elem_type {
        SCE_SELECT_VERTEX => ranges.vert.start,
        SCE_SELECT_EDGE => ranges.edge.start,
        SCE_SELECT_FACE => ranges.face.start,
        _ => {
            debug_assert!(false, "unknown element type");
            0
        }
    }
}

/// (Re)build the context from evaluated objects and a select mode.
/// The perspective matrix resets to zero so the first read redraws.
pub fn drw_select_buffer_context_create(
    context: &mut SelectIdContext,
    evaluated_objects: Vec<SelectObject>,
    select_mode: i16,
) {
    context.objects = evaluated_objects;
    context.select_mode = select_mode;
    context.persmat = [[0.0; 4]; 4];
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeFb {
        width: i32,
        height: i32,
        ids: Vec<u32>,
        redraws: u32,
    }
    impl SelectFramebuffer for FakeFb {
        fn texture_size(&self) -> (i32, i32) {
            (self.width, self.height)
        }
        fn read_rect(&mut self, rect: &RectI) -> Vec<u32> {
            let mut out = Vec::new();
            for y in rect.ymin..rect.ymax {
                for x in rect.xmin..rect.xmax {
                    out.push(self.ids[(y * self.width + x) as usize]);
                }
            }
            out
        }
        fn redraw(&mut self) {
            self.redraws += 1;
        }
    }

    fn setup() -> (SelectIdContext, SelectRegion, FakeFb) {
        // 4x4 texture, IDs 1..=16 row-major.
        let fb = FakeFb { width: 4, height: 4, ids: (1..=16).collect(), redraws: 0 };
        let region = SelectRegion { win_x: 4, win_y: 4, persmat: [[0.0; 4]; 4] };
        let mut context = SelectIdContext::default();
        context.max_index_drawn_len = 17;
        (context, region, fb)
    }

    #[test]
    fn read_clamps_and_realigns() {
        let (mut ctx, region, mut fb) = setup();
        let rect = RectI { xmin: -1, xmax: 2, ymin: 0, ymax: 2 };
        let buf = drw_select_buffer_read(&mut ctx, 1, &region, &rect, &mut fb).unwrap();
        assert_eq!(buf, vec![0, 1, 2, 0, 5, 6]);
        let outside = RectI { xmin: 10, xmax: 12, ymin: 0, ymax: 2 };
        assert!(drw_select_buffer_read(&mut ctx, 1, &region, &outside, &mut fb).is_none());
    }

    #[test]
    fn dirty_triggers_redraw() {
        let (mut ctx, mut region, mut fb) = setup();
        region.persmat[0][0] = 1.0;
        let rect = RectI { xmin: 0, xmax: 1, ymin: 0, ymax: 1 };
        drw_select_buffer_read(&mut ctx, 5, &region, &rect, &mut fb);
        assert_eq!(fb.redraws, 1);
        // Same matrix and no object transforms: clean now. Note the
        // stored persmat is only updated by context creation upstream,
        // so emulate that here.
        ctx.persmat = region.persmat;
        drw_select_buffer_read(&mut ctx, 6, &region, &rect, &mut fb);
        assert_eq!(fb.redraws, 1);
    }

    #[test]
    fn bitmaps_rect_circle_poly() {
        let (mut ctx, region, mut fb) = setup();
        let rect = RectI { xmin: 0, xmax: 1, ymin: 0, ymax: 0 };
        let bitmap = drw_select_buffer_bitmap_from_rect(&mut ctx, 1, &region, &rect, &mut fb);
        assert!(bitmap.get(0) && bitmap.get(1) && !bitmap.get(2));

        // Radius 1: only the center pixel is strictly inside.
        let bitmap = drw_select_buffer_bitmap_from_circle(&mut ctx, 1, &region, [1, 1], 1, &mut fb);
        assert_eq!(bitmap.count_set(), 1);
        assert!(bitmap.get(5)); // ID 6 -> index 5

        let poly = [[0, 0], [3, 0], [3, 3], [0, 3]];
        let rect = RectI { xmin: 0, xmax: 3, ymin: 0, ymax: 3 };
        let bitmap = drw_select_buffer_bitmap_from_poly(&mut ctx, 1, &region, &poly, &rect, &mut fb);
        assert!(bitmap.count_set() >= 9);
    }

    #[test]
    fn sample_and_nearest() {
        let (mut ctx, region, mut fb) = setup();
        assert_eq!(drw_select_buffer_sample_point(&mut ctx, 1, &region, [2, 1], &mut fb), 7);
        let mut dist = 1u32;
        // Center (1,1) is ID 6; search range starting at 7 finds a
        // neighbor at Manhattan distance 1.
        let index = drw_select_buffer_find_nearest_to_point(
            &mut ctx, 1, &region, [1, 1], 7, 17, &mut dist, &mut fb,
        );
        assert!(index >= 1);
        assert_eq!(dist, 1);
    }

    #[test]
    fn elem_mapping_and_offsets() {
        let mut ctx = SelectIdContext::default();
        drw_select_buffer_context_create(
            &mut ctx,
            vec![SelectObject { id: 42, last_update_transform: 0 }],
            SCE_SELECT_FACE as i16,
        );
        ctx.elem_ranges.push((
            42,
            ElemIndexRanges {
                total: IndexRange { start: 1, size: 10 },
                vert: IndexRange { start: 1, size: 4 },
                edge: IndexRange { start: 5, size: 3 },
                face: IndexRange { start: 8, size: 3 },
            },
        ));
        assert_eq!(drw_select_buffer_elem_get(&ctx, 9), Some((1, 0, SCE_SELECT_FACE)));
        assert_eq!(drw_select_buffer_elem_get(&ctx, 6), Some((1, 0, SCE_SELECT_EDGE)));
        assert_eq!(drw_select_buffer_elem_get(&ctx, 2), Some((1, 0, SCE_SELECT_VERTEX)));
        assert_eq!(drw_select_buffer_elem_get(&ctx, 99), None);
        assert_eq!(
            drw_select_buffer_context_offset_for_object_elem(&ctx, 42, SCE_SELECT_EDGE),
            5
        );
        assert_eq!(ctx.persmat, [[0.0; 4]; 4]);
    }
}
