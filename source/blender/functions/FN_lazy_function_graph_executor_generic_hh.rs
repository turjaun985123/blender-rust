//! Shared declarations for the generic lazy-function graph executor.
//! Executing a graph needs per-node state; instead of many small
//! allocations the executor reserves one buffer and records offsets into
//! it. [`PreprocessData`] holds those offsets for reuse across executions.

pub const ORIGINAL_PATH: &str =
    "source/blender/functions/FN_lazy_function_graph_executor_generic.hh";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";

/// Marker for the generic executor type, only forward-declared upstream;
/// its execution logic lives with the executor implementation.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GenericGraphExecutor;

/// Byte offsets into the single execution buffer, computed once per graph.
/// `node_states_offsets[i]` is node `i`'s state offset within the buffer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreprocessData {
    pub node_states_array_offset: i32,
    pub loaded_inputs_array_offset: i32,
    pub node_states_offsets: Vec<i32>,
    pub total_size: i32,
}

impl PreprocessData {
    /// Lay out: node-state pointer array, loaded-input flags (padded to
    /// pointer alignment), then each node's state block (likewise padded).
    pub fn layout(node_state_sizes: &[i32], loaded_inputs_count: i32) -> Self {
        let align = std::mem::size_of::<usize>() as i32;
        let pad = |v: i32| (v + align - 1) / align * align;
        let node_states_array_offset = 0;
        let loaded_inputs_array_offset = node_state_sizes.len() as i32 * align;
        let mut cursor = pad(loaded_inputs_array_offset + loaded_inputs_count.max(0));
        let mut node_states_offsets = Vec::with_capacity(node_state_sizes.len());
        for &size in node_state_sizes {
            node_states_offsets.push(cursor);
            cursor += pad(size.max(0));
        }
        Self { node_states_array_offset, loaded_inputs_array_offset,
               node_states_offsets, total_size: cursor }
    }

    pub fn node_count(&self) -> usize { self.node_states_offsets.len() }

    /// Byte range of node `index`'s state block, if inside the buffer.
    pub fn node_state_range(&self, index: usize, size: i32)
        -> Option<std::ops::Range<usize>>
    {
        let start = *self.node_states_offsets.get(index)?;
        let end = start.checked_add(size)?;
        if start < 0 || end > self.total_size { return None; }
        Some(start as usize..end as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_offsets_aligned_and_ordered() {
        let data = PreprocessData::layout(&[16, 0, 24], 5);
        let align = std::mem::size_of::<usize>() as i32;
        assert_eq!(data.node_states_array_offset, 0);
        assert_eq!(data.loaded_inputs_array_offset, 3 * align);
        assert_eq!(data.node_count(), 3);
        for &offset in &data.node_states_offsets {
            assert_eq!(offset % align, 0);
            assert!(offset >= data.loaded_inputs_array_offset);
        }
        assert_eq!(data.node_state_range(0, 16).map(|r| r.len()), Some(16));
        assert!(data.node_state_range(3, 16).is_none());
        assert!(data.node_state_range(2, data.total_size).is_none());
        assert_eq!(PreprocessData::layout(&[], 0).total_size, 0);
    }
}
