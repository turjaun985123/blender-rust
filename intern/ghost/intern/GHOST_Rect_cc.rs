//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_Rect.cc`.
//!
//! Rectangle geometry: inset, visibility classification, centering and
//! clipping. Coordinates are `l_/t_/r_/b_` exactly as upstream, including
//! the inset sign behaviour (see `inset`).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_Rect.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 112;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Mirrors `GHOST_TVisibility`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Visibility {
    NotVisible = 0,
    PartiallyVisible = 1,
    FullyVisible = 2,
}

/// `GHOST_Rect` stand-in with the upstream field layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}
impl Rect {
    pub fn new(l: i32, t: i32, r: i32, b: i32) -> Self {
        Self { l, t, r, b }
    }
    pub fn width(&self) -> i32 {
        self.r - self.l
    }
    pub fn height(&self) -> i32 {
        self.b - self.t
    }
    /// Inclusive on all edges, matching the header's `isInside`.
    pub fn is_inside(&self, x: i32, y: i32) -> bool {
        x >= self.l && x <= self.r && y >= self.t && y <= self.b
    }

    /// `inset(i)`: positive `i` grows by `i` per side. Negative `i` is
    /// documented as shrinking, but upstream compares `width > 2*i`
    /// (always true for positive width when `i < 0`) and then applies
    /// `l += i; r -= i`, which also grows. The collapse-to-centre branch
    /// only triggers for degenerate sizes. Reproduced faithfully.
    pub fn inset(&mut self, i: i32) {
        if i > 0 {
            self.l -= i;
            self.r += i;
            self.t -= i;
            self.b += i;
        } else if i < 0 {
            let i2 = i * 2;
            if self.width() > i2 {
                self.l += i;
                self.r -= i;
            } else {
                self.l += (self.r - self.l) / 2;
                self.r = self.l;
            }
            if self.height() > i2 {
                self.t += i;
                self.b -= i;
            } else {
                self.t += (self.b - self.t) / 2;
                self.b = self.t;
            }
        }
    }

    /// `getVisibility(r)`: classify `r` against `self` by its corners.
    /// Larger on every side counts as partial with no corner inside;
    /// cross-shaped overlap with no corner inside reads not-visible.
    pub fn visibility(&self, r: &Rect) -> Visibility {
        let lt = self.is_inside(r.l, r.t);
        let rt = self.is_inside(r.r, r.t);
        let lb = self.is_inside(r.l, r.b);
        let rb = self.is_inside(r.r, r.b);
        if lt && rt && lb && rb {
            Visibility::FullyVisible
        } else if !(lt || rt || lb || rb) {
            if r.l < self.l && r.t < self.t && r.r > self.r && r.b > self.b {
                Visibility::PartiallyVisible
            } else {
                Visibility::NotVisible
            }
        } else {
            Visibility::PartiallyVisible
        }
    }

    /// `setCenter(cx, cy)`: move, keeping size.
    pub fn set_center(&mut self, cx: i32, cy: i32) {
        let offset = cx - (self.l + (self.r - self.l) / 2);
        self.l += offset;
        self.r += offset;
        let offset = cy - (self.t + (self.b - self.t) / 2);
        self.t += offset;
        self.b += offset;
    }

    /// `setCenter(cx, cy, w, h)`: odd sizes put the extra pixel on the
    /// right/bottom (`w >> 1` truncation).
    pub fn set_center_sized(&mut self, cx: i32, cy: i32, w: i32, h: i32) {
        self.l = cx - (w >> 1);
        self.t = cy - (h >> 1);
        self.r = self.l + w;
        self.b = self.t + h;
    }

    /// `clip(r)`: shrink `r` into `self`; reports whether an edge moved.
    /// A rectangle wholly outside can end up inverted.
    pub fn clip(&self, r: &mut Rect) -> bool {
        let mut clipped = false;
        if r.l < self.l {
            r.l = self.l;
            clipped = true;
        }
        if r.t < self.t {
            r.t = self.t;
            clipped = true;
        }
        if r.r > self.r {
            r.r = self.r;
            clipped = true;
        }
        if r.b > self.b {
            r.b = self.b;
            clipped = true;
        }
        clipped
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry() {
        let mut r = Rect::new(10, 10, 30, 40);
        r.inset(5);
        assert_eq!(r, Rect::new(5, 5, 35, 45));
        r.inset(-5);
        assert_eq!(r, Rect::new(0, 0, 40, 50));
        let outer = Rect::new(0, 0, 100, 100);
        assert_eq!(outer.visibility(&Rect::new(10, 10, 20, 20)), Visibility::FullyVisible);
        assert_eq!(outer.visibility(&Rect::new(90, 90, 120, 120)), Visibility::PartiallyVisible);
        assert_eq!(outer.visibility(&Rect::new(200, 200, 220, 220)), Visibility::NotVisible);
        assert_eq!(
            Rect::new(10, 10, 20, 20).visibility(&Rect::new(0, 0, 100, 100)),
            Visibility::PartiallyVisible
        );
        let mut c = Rect::new(0, 0, 10, 10);
        c.set_center(50, 50);
        assert_eq!(c, Rect::new(45, 45, 55, 55));
        c.set_center_sized(50, 50, 11, 9);
        assert_eq!(c, Rect::new(45, 46, 56, 55));
        let mut d = Rect::new(-5, -5, 200, 200);
        assert!(outer.clip(&mut d));
        assert_eq!(d, outer);
        assert!(!outer.clip(&mut d));
    }
}
