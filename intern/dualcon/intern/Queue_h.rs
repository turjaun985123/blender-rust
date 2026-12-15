//! `GridQueue`: FIFO queue of grid cells `(x, y, z, dir)` used by the
//! flood-fill sign generation.
//!
//! Dual-contouring conversion (write-only batch DUA2): upstream is a
//! hand-rolled singly linked list with per-element `new`/`delete`;
//! here a `VecDeque` backs the same push/pop/head/count semantics.
//! `MEM_CXX_CLASS_ALLOC_FUNCS` is omitted.

use std::collections::VecDeque;

pub const ORIGINAL_PATH: &str = "intern/dualcon/intern/Queue.h";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: linked list replaced by VecDeque; MEM alloc funcs omitted";

/// One queued grid cell (`gridQueueEle`; the upstream `next` pointer
/// is the deque's job here).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridQueueEle {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub dir: u8,
}

/// FIFO queue of grid cells.
#[derive(Clone, Debug, Default)]
pub struct GridQueue {
    eles: VecDeque<GridQueueEle>,
}

impl GridQueue {
    pub fn new() -> Self {
        Self::default()
    }

    /// Head element without removing it (`getHead`, null when empty).
    pub fn get_head(&self) -> Option<&GridQueueEle> {
        self.eles.front()
    }

    pub fn get_num_elements(&self) -> i32 {
        self.eles.len() as i32
    }

    pub fn is_empty(&self) -> bool {
        self.eles.is_empty()
    }

    /// Append cell `st` with direction `dir` (truncated to `u8`, as
    /// upstream casts to `UCHAR`).
    pub fn push_queue(&mut self, st: [i32; 3], dir: i32) {
        self.eles.push_back(GridQueueEle {
            x: st[0],
            y: st[1],
            z: st[2],
            dir: dir as u8,
        });
    }

    /// Remove the head into `st`/`dir`; returns false when empty
    /// (upstream returns 0/1).
    pub fn pop_queue(&mut self, st: &mut [i32; 3], dir: &mut i32) -> bool {
        match self.eles.pop_front() {
            Some(ele) => {
                *st = [ele.x, ele.y, ele.z];
                *dir = ele.dir as i32;
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fifo_order_and_empty_pop() {
        let mut q = GridQueue::new();
        let (mut st, mut dir) = ([0; 3], 0);
        assert!(!q.pop_queue(&mut st, &mut dir));
        q.push_queue([1, 2, 3], 4);
        q.push_queue([5, 6, 7], 300); // dir truncates to u8: 44
        assert_eq!(q.get_num_elements(), 2);
        assert_eq!(q.get_head().unwrap().x, 1);
        assert!(q.pop_queue(&mut st, &mut dir));
        assert_eq!((st, dir), ([1, 2, 3], 4));
        assert!(q.pop_queue(&mut st, &mut dir));
        assert_eq!((st, dir), ([5, 6, 7], 44));
        assert!(q.is_empty());
        assert_eq!(q.get_num_elements(), 0);
    }
}
