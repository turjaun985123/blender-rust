//! Rust port of upstream Blender file `source/blender/blenlib/BLI_boxpack_2d.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_boxpack_2d.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 74;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! 2D box packing: unbounded packing toward the lower-left origin, and
//! packing into a fixed area (used for image tiles in GPU textures).
//!
//! Omissions: exact placement differs from upstream (skyline bottom-left
//! here vs. upstream's vertex-based algorithm; guillotine free-rect
//! splitting for the fixed-area variant vs. its rectpack2D-derived one),
//! and `BoxPack::v` vertex pointers are not modeled.

/// A box to pack (`BoxPack`); `x`/`y` are outputs, `w`/`h` inputs,
/// `index` lets callers map back after sorting.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoxPack {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub index: i32,
}

/// Pack boxes tightly toward (0, 0) with no size limit
/// (`BLI_box_pack_2d`). Returns total `(width, height)` for
/// normalization. When `sort_boxes` is set the slice is sorted by area
/// (largest first) before packing, as upstream.
pub fn bli_box_pack_2d(boxes: &mut [BoxPack], sort_boxes: bool) -> (f32, f32) {
    if boxes.is_empty() {
        return (0.0, 0.0);
    }
    if sort_boxes {
        boxes.sort_by(|a, b| (b.w * b.h).total_cmp(&(a.w * a.h)));
    }
    // Skyline: segments of (x_start, x_end, height) covering [0, width).
    // Width grows as needed; start from the widest box.
    let mut skyline: Vec<(f32, f32, f32)> = vec![(0.0, f32::INFINITY, 0.0)];
    let (mut tot_x, mut tot_y) = (0.0f32, 0.0f32);
    for b in boxes.iter_mut() {
        // Find placement minimizing y, then x.
        let mut best: Option<(f32, f32)> = None; // (y, x)
        for i in 0..skyline.len() {
            let x = skyline[i].0;
            // Height over [x, x + w).
            let mut y = 0.0f32;
            let mut covered = x;
            for &(sx, ex, h) in &skyline[i..] {
                if sx >= x + b.w {
                    break;
                }
                y = y.max(h);
                covered = covered.max(ex.min(x + b.w));
            }
            if covered < x + b.w {
                continue;
            }
            let candidate = (y, x);
            if best.map(|cur| candidate < cur).unwrap_or(true) {
                best = Some(candidate);
            }
        }
        let (y, x) = best.unwrap_or((0.0, 0.0));
        b.x = x;
        b.y = y;
        tot_x = tot_x.max(x + b.w);
        tot_y = tot_y.max(y + b.h);
        // Raise the skyline over [x, x + w) to y + h, merging segments.
        let mut new_skyline: Vec<(f32, f32, f32)> = Vec::new();
        for &(sx, ex, h) in &skyline {
            if ex <= x || sx >= x + b.w {
                new_skyline.push((sx, ex, h));
            } else {
                if sx < x {
                    new_skyline.push((sx, x, h));
                }
                if ex > x + b.w {
                    new_skyline.push((x + b.w, ex, h));
                }
            }
        }
        new_skyline.push((x, x + b.w, y + b.h));
        new_skyline.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Merge adjacent equal-height segments.
        skyline.clear();
        for seg in new_skyline {
            match skyline.last_mut() {
                Some(last) if last.1 == seg.0 && last.2 == seg.2 => last.1 = seg.1,
                _ => skyline.push(seg),
            }
        }
    }
    (tot_x, tot_y)
}

/// Integer box for fixed-area packing (`FixedSizeBoxPack`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FixedSizeBoxPack {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// Pack boxes into a `width` x `height` area (`BLI_box_pack_2d_fixedarea`).
/// Successfully packed boxes (with x/y set) are moved to `packed` and
/// removed from `boxes`. Order matters: larger boxes first packs better.
pub fn bli_box_pack_2d_fixedarea(
    boxes: &mut Vec<FixedSizeBoxPack>,
    width: i32,
    height: i32,
    packed: &mut Vec<FixedSizeBoxPack>,
) {
    // Free rectangles (x, y, w, h), guillotine-split on placement.
    let mut free: Vec<(i32, i32, i32, i32)> = vec![(0, 0, width, height)];
    let mut i = 0;
    while i < boxes.len() {
        let b = boxes[i];
        // Best-area-fit free rect.
        let mut best: Option<usize> = None;
        let mut best_area = i64::MAX;
        for (fi, &(_, _, fw, fh)) in free.iter().enumerate() {
            if b.w <= fw && b.h <= fh {
                let area = fw as i64 * fh as i64;
                if area < best_area {
                    best_area = area;
                    best = Some(fi);
                }
            }
        }
        match best {
            None => i += 1, // stays unpacked
            Some(fi) => {
                let (fx, fy, fw, fh) = free.remove(fi);
                let mut placed = boxes.remove(i);
                placed.x = fx;
                placed.y = fy;
                packed.push(placed);
                // Split remainder: right strip and bottom strip.
                if fw > b.w {
                    free.push((fx + b.w, fy, fw - b.w, b.h));
                }
                if fh > b.h {
                    free.push((fx, fy + b.h, fw, fh - b.h));
                }
                // Prune free rects contained in others.
                let mut pruned: Vec<(i32, i32, i32, i32)> = Vec::new();
                'outer: for r in free.drain(..) {
                    for q in &pruned {
                        if r.0 >= q.0 && r.1 >= q.1 && r.0 + r.2 <= q.0 + q.2
                            && r.1 + r.3 <= q.1 + q.3
                        {
                            continue 'outer;
                        }
                    }
                    pruned.retain(|q| {
                        !(q.0 >= r.0 && q.1 >= r.1 && q.0 + q.2 <= r.0 + r.2
                            && q.1 + q.3 <= r.1 + r.3)
                    });
                    pruned.push(r);
                }
                free = pruned;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn overlaps(a: &BoxPack, b: &BoxPack) -> bool {
        a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
    }
    #[test]
    fn unbounded_pack_no_overlap() {
        let mut boxes: Vec<BoxPack> = (0..20)
            .map(|i| BoxPack {
                x: 0.0,
                y: 0.0,
                w: 1.0 + (i % 5) as f32,
                h: 1.0 + (i % 3) as f32,
                index: i,
            })
            .collect();
        let (tot_x, tot_y) = bli_box_pack_2d(&mut boxes, true);
        assert!(tot_x > 0.0 && tot_y > 0.0);
        for i in 0..boxes.len() {
            assert!(boxes[i].x >= 0.0 && boxes[i].y >= 0.0);
            for j in i + 1..boxes.len() {
                assert!(!overlaps(&boxes[i], &boxes[j]), "{i} vs {j}");
            }
        }
    }
    #[test]
    fn fixed_area_pack() {
        let mut boxes = vec![
            FixedSizeBoxPack { x: 0, y: 0, w: 8, h: 8 },
            FixedSizeBoxPack { x: 0, y: 0, w: 8, h: 8 },
            FixedSizeBoxPack { x: 0, y: 0, w: 8, h: 8 },
            FixedSizeBoxPack { x: 0, y: 0, w: 8, h: 8 },
            FixedSizeBoxPack { x: 0, y: 0, w: 4, h: 4 },
        ];
        let mut packed = Vec::new();
        bli_box_pack_2d_fixedarea(&mut boxes, 16, 16, &mut packed);
        assert_eq!(packed.len(), 4); // four 8x8 fill 16x16; 4x4 left over
        assert_eq!(boxes.len(), 1);
        for p in &packed {
            assert!(p.x + p.w <= 16 && p.y + p.h <= 16);
        }
    }
}
