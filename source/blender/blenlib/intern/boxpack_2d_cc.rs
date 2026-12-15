//! Rust port of upstream Blender file `source/blender/blenlib/intern/boxpack_2d.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! 2D rectangle packing. Fixed-area packing is a faithful port. The
//! unbounded packer keeps upstream's contract and scoring (largest first,
//! minimise max(x+w, y+h) with a small bias, epsilon intersection test)
//! but searches candidate corners of placed boxes instead of maintaining
//! the free-quadrant vertex graph, so exact placements may differ.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/boxpack_2d.cc";
pub const ORIGINAL_LINES: u32 = 748;
pub const STATUS: &str = "written-partial";

const EPSILON: f32 = 0.000_000_1;
const EPSILON_BIAS: f32 = 0.000_001;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoxPack {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// Caller bookkeeping (array may be sorted by area).
    pub index: i32,
}
impl BoxPack {
    pub fn new(w: f32, h: f32, index: i32) -> Self {
        Self { x: 0.0, y: 0.0, w, h, index }
    }
    fn area(&self) -> f32 { self.w * self.h }
    fn intersects(&self, other: &BoxPack) -> bool {
        !(self.x + EPSILON >= other.x + other.w
            || self.y + EPSILON >= other.y + other.h
            || self.x + self.w - EPSILON <= other.x
            || self.y + self.h - EPSILON <= other.y)
    }
}

/// Pack boxes tightly into the lower-left corner; returns (total_x, total_y)
/// for normalisation. Sets each box's x/y.
pub fn box_pack_2d(boxes: &mut [BoxPack], sort_boxes: bool) -> (f32, f32) {
    if boxes.is_empty() {
        return (0.0, 0.0);
    }
    if sort_boxes {
        // Largest first (stable, matching qsort outcome for distinct areas).
        boxes.sort_by(|a, b| b.area().partial_cmp(&a.area()).unwrap());
    }
    boxes[0].x = 0.0;
    boxes[0].y = 0.0;
    let (mut tot_x, mut tot_y) = (boxes[0].w, boxes[0].h);
    for i in 1..boxes.len() {
        let (w, h) = (boxes[i].w, boxes[i].h);
        // Candidate lower-left corners: every placed box corner, plus the
        // axis projections that upstream reaches via quadrant placements.
        let mut candidates: Vec<(f32, f32)> = Vec::new();
        for placed in &boxes[..i] {
            candidates.push((placed.x + placed.w, placed.y));
            candidates.push((placed.x, placed.y + placed.h));
            candidates.push((placed.x + placed.w, placed.y + placed.h));
            candidates.push((placed.x - w, placed.y));
            candidates.push((placed.x, placed.y - h));
            candidates.push((placed.x + placed.w - w, placed.y + placed.h));
            candidates.push((placed.x + placed.w, placed.y + placed.h - h));
        }
        candidates.push((0.0, tot_y));
        candidates.push((tot_x, 0.0));
        let mut best: Option<(f32, f32, f32)> = None; // (score, x, y)
        for (x, y) in candidates {
            if x < 0.0 || y < 0.0 {
                continue;
            }
            let trial = BoxPack { x, y, w, h, index: 0 };
            if boxes[..i].iter().any(|placed| trial.intersects(placed)) {
                continue;
            }
            // Upstream vertex score + pack bias.
            let score = (x + w).max(y + h) + (x * y) * EPSILON_BIAS;
            if best.is_none_or(|(s, _, _)| score < s) {
                best = Some((score, x, y));
            }
        }
        // (tot_x, 0) / (0, tot_y) always fit, so best exists.
        let (_, x, y) = best.unwrap();
        boxes[i].x = x;
        boxes[i].y = y;
        tot_x = tot_x.max(x + w);
        tot_y = tot_y.max(y + h);
    }
    (tot_x, tot_y)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FixedSizeBoxPack {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// Pack boxes into a fixed area. Packed boxes move from `boxes` to
/// `packed` (order preserved); unpackable boxes stay in `boxes`.
/// Free-space list algorithm: first fitting space wins, remainder split
/// to keep the largest remaining rectangle, smaller piece tried first.
pub fn box_pack_2d_fixedarea(boxes: &mut Vec<FixedSizeBoxPack>, width: i32, height: i32,
                             packed: &mut Vec<FixedSizeBoxPack>) {
    let mut spaces = vec![FixedSizeBoxPack { x: 0, y: 0, w: width, h: height }];
    let mut i = 0;
    while i < boxes.len() {
        let box_ = boxes[i];
        let mut placed = false;
        for s in 0..spaces.len() {
            let space = spaces[s];
            if box_.w > space.w || box_.h > space.h {
                continue;
            }
            let mut packed_box = box_;
            packed_box.x = space.x;
            packed_box.y = space.y;
            boxes.remove(i);
            packed.push(packed_box);
            placed = true;
            if box_.w == space.w && box_.h == space.h {
                spaces.remove(s);
            } else if box_.w == space.w {
                spaces[s].y += box_.h;
                spaces[s].h -= box_.h;
            } else if box_.h == space.h {
                spaces[s].x += box_.w;
                spaces[s].w -= box_.w;
            } else {
                let area_hsplit_large = space.w * (space.h - box_.h);
                let area_vsplit_large = (space.w - box_.w) * space.h;
                let new_space;
                if area_hsplit_large > area_vsplit_large {
                    new_space = FixedSizeBoxPack {
                        x: space.x + box_.w, y: space.y,
                        w: space.w - box_.w, h: box_.h,
                    };
                    spaces[s].y += box_.h;
                    spaces[s].h -= box_.h;
                } else {
                    new_space = FixedSizeBoxPack {
                        x: space.x, y: space.y + box_.h,
                        w: box_.w, h: space.h - box_.h,
                    };
                    spaces[s].x += box_.w;
                    spaces[s].w -= box_.w;
                }
                spaces.insert(0, new_space);
            }
            break;
        }
        if !placed {
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unbounded_pack_no_overlap() {
        let mut boxes: Vec<BoxPack> = (0..20)
            .map(|i| BoxPack::new(1.0 + (i % 5) as f32, 1.0 + (i % 3) as f32, i))
            .collect();
        let (tot_x, tot_y) = box_pack_2d(&mut boxes, true);
        for (i, a) in boxes.iter().enumerate() {
            assert!(a.x >= 0.0 && a.y >= 0.0);
            assert!(a.x + a.w <= tot_x + EPSILON && a.y + a.h <= tot_y + EPSILON);
            for b in &boxes[i + 1..] {
                assert!(!a.intersects(b), "{a:?} vs {b:?}");
            }
        }
        let mut one = [BoxPack::new(2.0, 3.0, 0)];
        assert_eq!(box_pack_2d(&mut one, false), (2.0, 3.0));
        assert_eq!(box_pack_2d(&mut [], false), (0.0, 0.0));
    }
    #[test]
    fn fixed_area() {
        let mut boxes = vec![
            FixedSizeBoxPack { x: 0, y: 0, w: 4, h: 4 },
            FixedSizeBoxPack { x: 0, y: 0, w: 4, h: 2 },
            FixedSizeBoxPack { x: 0, y: 0, w: 9, h: 9 },
        ];
        let mut packed = Vec::new();
        box_pack_2d_fixedarea(&mut boxes, 8, 4, &mut packed);
        assert_eq!(packed.len(), 2);
        assert_eq!(boxes.len(), 1);
        assert_eq!((packed[0].x, packed[0].y), (0, 0));
        assert_eq!((packed[1].x, packed[1].y), (4, 0));
    }
}
