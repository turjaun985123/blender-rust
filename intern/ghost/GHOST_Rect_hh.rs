//! Conversion of upstream Blender file `intern/ghost/GHOST_Rect.hh`.
//!
//! Axis-aligned integer rectangle (left/top/right/bottom, inclusive edges).
//! Inline methods are converted directly; the out-of-line methods declared
//! here (`inset`, `getVisibility`, `setCenter`, `clip`, defined upstream in
//! `intern/GHOST_Rect.cc`) are implemented with the same arithmetic so this
//! file is self-contained. Ghost convention: pure logic, no OS calls.

pub const ORIGINAL_PATH: &str = "intern/ghost/GHOST_Rect.hh";
pub const ORIGINAL_LINES: u32 = 273;
pub const STATUS: &str = "written";

/// `GHOST_TAxisFlag` values (verified in `GHOST_Types.hh`).
pub mod axis_flag {
    pub const NONE: i32 = 0;
    pub const X: i32 = 1 << 0;
    pub const Y: i32 = 1 << 1;
}

/// `GHOST_TVisibility` values (verified in `GHOST_Types.hh`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Visibility {
    NotVisible = 0,
    PartiallyVisible = 1,
    FullyVisible = 2,
}

/// `GHOST_Rect`: edges are public upstream (`l_`, `t_`, `r_`, `b_`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

impl Rect {
    pub const fn new(l: i32, t: i32, r: i32, b: i32) -> Self {
        Self { l, t, r, b }
    }
    /// Upstream default constructor: all edges zero.
    pub const fn zero() -> Self {
        Self::new(0, 0, 0, 0)
    }
    pub const fn width(&self) -> i32 {
        self.r - self.l
    }
    pub const fn height(&self) -> i32 {
        self.b - self.t
    }
    pub fn set(&mut self, l: i32, t: i32, r: i32, b: i32) {
        *self = Self::new(l, t, r, b);
    }
    pub const fn is_empty(&self) -> bool {
        self.width() == 0 || self.height() == 0
    }
    pub const fn is_valid(&self) -> bool {
        self.l <= self.r && self.t <= self.b
    }
    /// Grow/shrink by `i` on every side, upstream arithmetic preserved
    /// exactly (including its asymmetric shrink guard).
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
    pub fn union_rect(&mut self, other: &Rect) {
        self.l = self.l.min(other.l);
        self.r = self.r.max(other.r);
        self.t = self.t.min(other.t);
        self.b = self.b.max(other.b);
    }
    pub fn union_point(&mut self, x: i32, y: i32) {
        self.l = self.l.min(x);
        self.r = self.r.max(x);
        self.t = self.t.min(y);
        self.b = self.b.max(y);
    }
    /// Wrap a point inside the rect (cursor-grab wrapping), keeping an
    /// `ofs` margin from the edges on the flagged axes. No-op when the
    /// margin leaves no room.
    pub fn wrap_point(&self, x: &mut i32, y: &mut i32, ofs: i32, axis: i32) {
        let (w, h) = (self.width(), self.height());
        if w - ofs * 2 <= 0 || h - ofs * 2 <= 0 {
            return;
        }
        if axis & axis_flag::X != 0 {
            while *x - ofs < self.l {
                *x += w - ofs * 2;
            }
            while *x + ofs > self.r {
                *x -= w - ofs * 2;
            }
        }
        if axis & axis_flag::Y != 0 {
            while *y - ofs < self.t {
                *y += h - ofs * 2;
            }
            while *y + ofs > self.b {
                *y -= h - ofs * 2;
            }
        }
    }
    pub fn clamp_point(&self, x: &mut i32, y: &mut i32) {
        *x = (*x).clamp(self.l, self.r);
        *y = (*y).clamp(self.t, self.b);
    }
    /// Inclusive on all edges, as upstream.
    pub const fn is_inside(&self, x: i32, y: i32) -> bool {
        x >= self.l && x <= self.r && y >= self.t && y <= self.b
    }
    /// Visibility of `other`'s corners relative to `self`, including the
    /// "other fully contains self" partial case.
    pub fn visibility(&self, other: &Rect) -> Visibility {
        let lt = self.is_inside(other.l, other.t);
        let rt = self.is_inside(other.r, other.t);
        let lb = self.is_inside(other.l, other.b);
        let rb = self.is_inside(other.r, other.b);
        if lt && rt && lb && rb {
            Visibility::FullyVisible
        } else if !(lt || rt || lb || rb) {
            if other.l < self.l && other.t < self.t && other.r > self.r && other.b > self.b {
                Visibility::PartiallyVisible
            } else {
                Visibility::NotVisible
            }
        } else {
            Visibility::PartiallyVisible
        }
    }
    /// Move so the center sits at (`cx`, `cy`), size unchanged.
    pub fn set_center(&mut self, cx: i32, cy: i32) {
        let offset = cx - (self.l + (self.r - self.l) / 2);
        self.l += offset;
        self.r += offset;
        let offset = cy - (self.t + (self.b - self.t) / 2);
        self.t += offset;
        self.b += offset;
    }
    /// Resize to `w`x`h` centered at (`cx`, `cy`); odd sizes bias right/down.
    pub fn set_center_size(&mut self, cx: i32, cy: i32, w: i32, h: i32) {
        self.l = cx - (w >> 1);
        self.t = cy - (h >> 1);
        self.r = self.l + w;
        self.b = self.t + h;
    }
    /// Clip `other` to `self` in place; returns whether anything changed.
    pub fn clip(&self, other: &mut Rect) -> bool {
        let mut clipped = false;
        if other.l < self.l {
            other.l = self.l;
            clipped = true;
        }
        if other.t < self.t {
            other.t = self.t;
            clipped = true;
        }
        if other.r > self.r {
            other.r = self.r;
            clipped = true;
        }
        if other.b > self.b {
            other.b = self.b;
            clipped = true;
        }
        clipped
    }
    pub const fn center(&self) -> (i32, i32) {
        (self.l + self.width() / 2, self.t + self.height() / 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basics() {
        let mut r = Rect::new(10, 20, 110, 70);
        assert_eq!((r.width(), r.height()), (100, 50));
        assert!(r.is_valid() && !r.is_empty());
        assert!(Rect::zero().is_empty());
        assert!(!Rect::new(5, 0, 4, 9).is_valid());
        r.set(0, 0, 4, 4);
        assert_eq!(r, Rect::new(0, 0, 4, 4));
        assert!(r.is_inside(4, 4) && !r.is_inside(5, 4));
    }
    #[test]
    fn union_wrap_clamp() {
        let mut r = Rect::new(0, 0, 10, 10);
        r.union_point(-5, 20);
        r.union_rect(&Rect::new(3, -2, 30, 5));
        assert_eq!(r, Rect::new(-5, -2, 30, 20));
        let bounds = Rect::new(0, 0, 100, 50);
        let (mut x, mut y) = (105, -3);
        bounds.wrap_point(&mut x, &mut y, 0, axis_flag::X | axis_flag::Y);
        assert_eq!((x, y), (5, 47));
        let (mut x, mut y) = (200, -9);
        bounds.clamp_point(&mut x, &mut y);
        assert_eq!((x, y), (100, 0));
        // Margin larger than rect: wrap is a no-op.
        let (mut x, mut y) = (500, 500);
        bounds.wrap_point(&mut x, &mut y, 60, axis_flag::X | axis_flag::Y);
        assert_eq!((x, y), (500, 500));
    }
    #[test]
    fn inset_center_clip_visibility() {
        let mut r = Rect::new(10, 10, 20, 20);
        r.inset(5);
        assert_eq!(r, Rect::new(5, 5, 25, 25));
        r.set_center(100, 100);
        assert_eq!(r.center(), (100, 100));
        assert_eq!((r.width(), r.height()), (20, 20));
        r.set_center_size(0, 0, 11, 7);
        assert_eq!(r, Rect::new(-5, -3, 6, 4));
        let outer = Rect::new(0, 0, 10, 10);
        assert_eq!(outer.visibility(&Rect::new(1, 1, 2, 2)), Visibility::FullyVisible);
        assert_eq!(outer.visibility(&Rect::new(20, 20, 30, 30)), Visibility::NotVisible);
        assert_eq!(outer.visibility(&Rect::new(-5, -5, 20, 20)), Visibility::PartiallyVisible);
        assert_eq!(outer.visibility(&Rect::new(5, 5, 20, 20)), Visibility::PartiallyVisible);
        let mut inner = Rect::new(-5, 2, 20, 8);
        assert!(outer.clip(&mut inner));
        assert_eq!(inner, Rect::new(0, 2, 10, 8));
        assert!(!outer.clip(&mut inner));
    }
}
