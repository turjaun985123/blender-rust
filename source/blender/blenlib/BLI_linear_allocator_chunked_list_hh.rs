// Rust port of upstream Blender file `source/blender/blenlib/BLI_linear_allocator_chunked_list.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_linear_allocator_chunked_list.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 209;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Chunked list for gathering many elements into many small lists with a
// shared bump allocator. Iteration is in inverse insertion order.
// Empty lists cost one pointer.

use std::mem::MaybeUninit;

/// Segment of a chunked list: link, element count, inline storage.
pub struct ChunkedListSegment<T, const CAPACITY: usize> {
    next: Option<Box<ChunkedListSegment<T, CAPACITY>>>,
    size: i64,
    values: [MaybeUninit<T>; CAPACITY],
}
impl<T, const CAPACITY: usize> ChunkedListSegment<T, CAPACITY> {
    fn new(next: Option<Box<Self>>) -> Self {
        Self { next, size: 0, values: [const { MaybeUninit::uninit() }; CAPACITY] }
    }
}

/// Bump allocator interface needed by `append` (see
/// `BLI_linear_allocator.hh`); segments are allocated from it upstream.
/// Here segments are boxed, but the allocator argument is kept so call
/// sites match and many lists can share one allocator object.
pub struct LinearAllocator {
    pub segments_allocated: i64,
}
impl LinearAllocator {
    pub fn new() -> Self { Self { segments_allocated: 0 } }
}
impl Default for LinearAllocator { fn default() -> Self { Self::new() } }

pub struct ChunkedList<T, const SEGMENT_CAPACITY: usize = 4> {
    current_segment: Option<Box<ChunkedListSegment<T, SEGMENT_CAPACITY>>>,
}
impl<T, const N: usize> Default for ChunkedList<T, N> { fn default() -> Self { Self::new() } }

impl<T, const SEGMENT_CAPACITY: usize> ChunkedList<T, SEGMENT_CAPACITY> {
    pub fn new() -> Self { Self { current_segment: None } }
    pub fn is_empty(&self) -> bool { self.current_segment.is_none() }
    pub fn append(&mut self, allocator: &mut LinearAllocator, value: T) {
        self.append_as(allocator, value);
    }
    pub fn append_as(&mut self, allocator: &mut LinearAllocator, value: T) {
        let needs_segment = match &self.current_segment {
            None => true,
            Some(segment) => segment.size as usize == SEGMENT_CAPACITY,
        };
        if needs_segment {
            allocator.segments_allocated += 1;
            let next = self.current_segment.take();
            self.current_segment = Some(Box::new(ChunkedListSegment::new(next)));
        }
        let segment = self.current_segment.as_mut().unwrap();
        segment.values[segment.size as usize].write(value);
        segment.size += 1;
    }
    /// Iterate in inverse insertion order.
    pub fn iter(&self) -> ChunkedListIter<'_, T, SEGMENT_CAPACITY> {
        ChunkedListIter {
            segment: self.current_segment.as_deref(),
            index: self.current_segment.as_ref().map_or(-1, |s| s.size - 1),
        }
    }
    pub fn iter_mut(&mut self) -> ChunkedListIterMut<'_, T, SEGMENT_CAPACITY> {
        let index = self.current_segment.as_ref().map_or(-1, |s| s.size - 1);
        ChunkedListIterMut { segment: self.current_segment.as_deref_mut(), index }
    }
}
impl<T, const N: usize> Drop for ChunkedList<T, N> {
    fn drop(&mut self) {
        // Destruct elements segment by segment (trivial types skip via
        // needs_drop check inside drop_in_place cost only).
        let mut segment = self.current_segment.take();
        while let Some(mut seg) = segment {
            for slot in &mut seg.values[..seg.size as usize] {
                // SAFETY: first `size` slots are initialized.
                unsafe { slot.assume_init_drop() }
            }
            segment = seg.next.take();
        }
    }
}

pub struct ChunkedListIter<'a, T, const N: usize> {
    segment: Option<&'a ChunkedListSegment<T, N>>,
    index: i64,
}
impl<'a, T, const N: usize> Iterator for ChunkedListIter<'a, T, N> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        let segment = self.segment?;
        if self.index < 0 { return None; }
        // SAFETY: index < segment.size, slot initialized.
        let value = unsafe { segment.values[self.index as usize].assume_init_ref() };
        self.index -= 1;
        if self.index == -1 {
            self.segment = segment.next.as_deref();
            self.index = self.segment.map_or(-1, |s| s.size - 1);
        }
        Some(value)
    }
}

pub struct ChunkedListIterMut<'a, T, const N: usize> {
    segment: Option<&'a mut ChunkedListSegment<T, N>>,
    index: i64,
}
impl<'a, T, const N: usize> Iterator for ChunkedListIterMut<'a, T, N> {
    type Item = &'a mut T;
    fn next(&mut self) -> Option<&'a mut T> {
        if self.index < 0 { return None; }
        // Take the segment out of `self`: borrowing it via `as_mut()`
        // ties the reference to this `&mut self` call, so the next
        // segment could not be stored back into `self.segment` ('a)
        // and `self.segment` could not be assigned while borrowed.
        // Owning the `&'a mut` locally lets it be split/put back.
        let segment = self.segment.take()?;
        let index = self.index as usize;
        self.index -= 1;
        let value_ptr = segment.values[index].as_mut_ptr();
        if self.index == -1 {
            // Segment exhausted: advance to the next segment for the
            // following call; this segment is not touched again, so
            // the returned element cannot alias the remaining list.
            self.index = segment.next.as_ref().map_or(-1, |s| s.size - 1);
            self.segment = segment.next.as_deref_mut();
        } else {
            self.segment = Some(segment);
        }
        // SAFETY: index < segment.size, so the slot is initialized;
        // each slot is yielded once and the iterator holds the only
        // mutable borrow of the list, so the reference is unique.
        Some(unsafe { &mut *value_ptr })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inverse_iteration() {
        let mut allocator = LinearAllocator::new();
        let mut list: ChunkedList<i32, 4> = ChunkedList::new();
        for i in 0..10 {
            list.append(&mut allocator, i);
        }
        assert_eq!(allocator.segments_allocated, 3);
        let values: Vec<i32> = list.iter().copied().collect();
        assert_eq!(values, (0..10).rev().collect::<Vec<_>>());
        for value in list.iter_mut() {
            *value += 100;
        }
        assert_eq!(list.iter().next(), Some(&109));
        let empty: ChunkedList<String> = ChunkedList::new();
        assert!(empty.is_empty());
        assert_eq!(empty.iter().count(), 0);
    }
}
