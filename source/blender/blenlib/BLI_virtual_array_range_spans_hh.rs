//! Rust port of upstream Blender file `source/blender/blenlib/BLI_virtual_array_range_spans.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_virtual_array_range_spans.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 66;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Access a virtual array through bounded spans without materialising a
//! single-value array in full. Omission: resource-scope ownership is
//! modelled by owning the materialised/chunk buffers directly.

/// Minimal virtual-array input: span, single value, or computed values.
pub enum VArrayInput<T> { Span(Vec<T>), Single(T), Computed(Vec<T>) }

pub struct VArrayRangeSpans<T> {
    max_span_size: i64,
    full_span: Option<Vec<T>>,
    chunk_span: Option<Vec<T>>,
}
impl<T: Clone> Default for VArrayRangeSpans<T> {
    fn default() -> Self { Self { max_span_size: 0, full_span: None, chunk_span: None } }
}
impl<T: Clone> VArrayRangeSpans<T> {
    pub fn new(varray: VArrayInput<T>, max_range_size: i32) -> Self {
        let mut this = Self { max_span_size: max_range_size as i64, ..Self::default() };
        match varray {
            VArrayInput::Span(values) | VArrayInput::Computed(values) => {
                this.full_span = Some(values);
            }
            VArrayInput::Single(value) => {
                this.chunk_span = Some(vec![value; max_range_size.max(0) as usize]);
            }
        }
        this
    }
    /// Span for `range` (start, size); size must not exceed the max range.
    pub fn get_span_for_range(&self, range: std::ops::Range<i64>) -> &[T] {
        assert!(self.full_span.is_some() || self.chunk_span.is_some());
        let range_size = (range.end - range.start) as usize;
        assert!(range_size as i64 <= self.max_span_size);
        if let Some(full) = &self.full_span {
            &full[range.start as usize..range.end as usize]
        } else {
            &self.chunk_span.as_ref().expect("chunk")[..range_size]
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn spans() {
        let single = VArrayRangeSpans::new(VArrayInput::Single(7), 4);
        assert_eq!(single.get_span_for_range(100..103), &[7, 7, 7]);
        let full = VArrayRangeSpans::new(VArrayInput::Span(vec![1, 2, 3, 4]), 2);
        assert_eq!(full.get_span_for_range(1..3), &[2, 3]);
    }
}
