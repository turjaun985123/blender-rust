//! Port of upstream Blender `source/blender/draw/intern/attribute_convert.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/attribute_convert.cc";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written-partial: GPU vertex-format/buffer objects as recorded plans; conversion loops implemented over slices";

//! Vertex-format creation and direct attribute extraction into a VBO.

pub const PARALLEL_CHUNK: usize = 8192;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrType {
    Bool, Int8, Int32, Int32_2, Float, Float2, Float3, Float4,
    ColorByte, ColorFloat, Quaternion, Unsupported,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VertFormatAttr {
    pub name: String,
    pub comp_type: &'static str,
    pub comp_len: usize,
    pub fetch_mode: &'static str,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VertFormat { pub attrs: Vec<VertFormatAttr> }

/// Format for one attribute; unsupported types yield an empty format.
pub fn init_format_for_attribute(data_type: AttrType, vbo_name: &str) -> VertFormat {
    let spec = match data_type {
        AttrType::Bool | AttrType::Int8 | AttrType::Int32 | AttrType::Float =>
            Some(("GPU_COMP_F32", 3, "GPU_FETCH_FLOAT")),
        AttrType::Int32_2 | AttrType::Float2 => Some(("GPU_COMP_F32", 2, "GPU_FETCH_FLOAT")),
        AttrType::Float3 => Some(("GPU_COMP_F32", 3, "GPU_FETCH_FLOAT")),
        AttrType::Float4 | AttrType::ColorFloat | AttrType::Quaternion =>
            Some(("GPU_COMP_F32", 4, "GPU_FETCH_FLOAT")),
        AttrType::ColorByte => Some(("GPU_COMP_U16", 4, "GPU_FETCH_INT_TO_FLOAT_UNIT")),
        AttrType::Unsupported => None,
    };
    match spec {
        Some((comp_type, comp_len, fetch_mode)) => VertFormat { attrs: vec![VertFormatAttr {
            name: vbo_name.to_string(), comp_type, comp_len, fetch_mode }] },
        None => VertFormat::default(),
    }
}

/// Direct extraction: identity types copy; converting types map in
/// parallel-sized chunks (8192) as upstream's threading grain.
pub fn vertbuf_data_extract_direct<T, V>(src: &[T], dst: &mut [V], convert: impl Fn(&T) -> V) {
    debug_assert_eq!(src.len(), dst.len());
    for (src_chunk, dst_chunk) in src.chunks(PARALLEL_CHUNK).zip(dst.chunks_mut(PARALLEL_CHUNK)) {
        for (s, d) in src_chunk.iter().zip(dst_chunk.iter_mut()) {
            *d = convert(s);
        }
    }
}

pub fn vertbuf_copy_direct<T: Clone>(src: &[T], dst: &mut [T]) {
    dst.clone_from_slice(src);
}

/// Chunk count the parallel extraction would schedule.
pub fn extract_chunk_count(len: usize) -> usize { len.div_ceil(PARALLEL_CHUNK) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn formats() {
        let f = init_format_for_attribute(AttrType::Float, "pos");
        assert_eq!(f.attrs[0].comp_len, 3);
        assert!(init_format_for_attribute(AttrType::Unsupported, "x").attrs.is_empty());
        assert_eq!(init_format_for_attribute(AttrType::ColorByte, "c").attrs[0].comp_type,
                   "GPU_COMP_U16");
    }
    #[test] fn extract() {
        let src: Vec<i32> = (0..20000).collect();
        let mut dst = vec![[0.0f32; 3]; src.len()];
        vertbuf_data_extract_direct(&src, &mut dst, |v| [*v as f32; 3]);
        assert_eq!(dst[19999], [19999.0; 3]);
        assert_eq!(extract_chunk_count(20000), 3);
    }
}
