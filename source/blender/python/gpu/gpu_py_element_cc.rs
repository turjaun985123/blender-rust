//! `GPUIndexBuf` type: index buffer construction from sequences.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and live GPU backend are named omissions in `STATUS`; no
//! upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_element.cc";
pub const ORIGINAL_LINES: u32 = 266;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPU_indexbuf_init/build/discard)";

pub const TYPE_NAME: &str = "GPUIndexBuf";
pub const KEYWORDS: &[&str] = &["type", "seq"];
pub const ERROR_PREFIX: &str = "IndexBuf.__new__";
/// Documented primitive types. Note upstream also accepts LINE_STRIP
/// and LINE_LOOP in practice (primitive length 1), despite the error
/// message and docs listing only these five.
pub const DOCUMENTED_TYPES: &[&str] = &[
    "POINTS", "LINES", "TRIS", "LINES_ADJ", "TRIS_ADJ",
];
/// Indices per primitive by `GPUPrimType` value (POINTS=0 .. NONE=10);
/// -1 for TRI_STRIP, TRI_FAN and NONE.
pub fn primitive_len(prim_type: i32) -> i32 {
    match prim_type {
        0 => 1,        // POINTS
        1 => 2,        // LINES
        2 => 3,        // TRIS
        3 | 4 => 1,    // LINE_STRIP, LINE_LOOP
        7 => 4,        // LINES_ADJ
        8 => 6,        // TRIS_ADJ
        _ => -1,
    }
}
pub fn prim_type_value(id: &str) -> Option<i32> {
    [("POINTS", 0), ("LINES", 1), ("TRIS", 2), ("LINE_STRIP", 3),
     ("LINE_LOOP", 4), ("TRI_STRIP", 5), ("TRI_FAN", 6),
     ("LINES_ADJ", 7), ("TRIS_ADJ", 8), ("LINE_STRIP_ADJ", 9)]
        .iter().find(|(n, _)| *n == id).map(|(_, v)| *v)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexBuf {
    pub prim_type: i32,
    pub indices: Vec<u32>,
}
impl IndexBuf {
    pub fn create(prim_type: i32, indices: Vec<u32>) -> Self {
        Self { prim_type, indices }
    }
}
fn check_prim(prim_type: i32) -> Result<usize, String> {
    let len = primitive_len(prim_type);
    if len == -1 {
        Err("The argument 'type' must be 'POINTS', 'LINES', 'TRIS', \
             'LINES_ADJ' or 'TRIS_ADJ'".to_string())
    } else { Ok(len as usize) }
}
/// Sequence input: flat ints for 1-index primitives, otherwise a
/// sequence of per-primitive sequences of exactly the primitive length.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeqInput {
    Flat(Vec<u32>),
    Nested(Vec<Vec<i32>>),
    NotSequence(String),
}
pub fn new_from_sequence(gpu_is_init: bool, prim_type: i32, seq: &SeqInput)
    -> Result<IndexBuf, String>
{
    if !gpu_is_init {
        return Err("GPU functions for drawing requires the gpu module to be \
                    initialized. See gpu.init.".to_string());
    }
    let verts_per_prim = check_prim(prim_type)?;
    let indices = match seq {
        SeqInput::NotSequence(t) =>
            return Err(format!("{ERROR_PREFIX}: expected a sequence, got {t}")),
        SeqInput::Flat(v) => {
            if verts_per_prim != 1 {
                return Err(format!("{ERROR_PREFIX}: expected a sequence, got int"));
            }
            v.clone()
        }
        SeqInput::Nested(rows) => {
            let mut out = Vec::with_capacity(rows.len() * verts_per_prim);
            for row in rows {
                if row.len() != verts_per_prim {
                    return Err(format!(
                        "{ERROR_PREFIX}: invalid sequence length. expected \
                         {verts_per_prim}, got {}", row.len()));
                }
                out.extend(row.iter().map(|v| *v as u32));
            }
            out
        }
    };
    Ok(IndexBuf::create(prim_type, indices))
}
/// Buffer-protocol input: 1D, or 2D with the primitive length as the
/// second dimension; items must be 4-byte integers (not floats).
pub fn new_from_buffer(gpu_is_init: bool, prim_type: i32, shape: &[usize],
                       itemsize: usize, format_is_float: bool,
                       data: &[u32]) -> Result<IndexBuf, String>
{
    if !gpu_is_init {
        return Err("GPU functions for drawing requires the gpu module to be \
                    initialized. See gpu.init.".to_string());
    }
    let verts_per_prim = check_prim(prim_type)?;
    // Upstream condition uses `&&`, so a 1D buffer skips the width check
    // and a 2D buffer is only rejected when its width mismatches.
    if shape.len() != 1 && shape.get(1).copied().unwrap_or(0) != verts_per_prim {
        return Err(format!("Each primitive must exactly {verts_per_prim} indices"));
    }
    if itemsize != 4 || format_is_float {
        return Err("Each index must be an 4-bytes integer value".to_string());
    }
    let index_len = if shape.len() == 1 { shape[0] }
                    else { shape[0] * shape[1] };
    Ok(IndexBuf::create(prim_type, data.iter().take(index_len).copied().collect()))
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn primitive_lengths() {
        assert_eq!(primitive_len(0), 1);
        assert_eq!(primitive_len(8), 6);
        assert_eq!(primitive_len(5), -1);
        assert_eq!(prim_type_value("TRIS_ADJ"), Some(8));
    }
    #[test] fn construction() {
        let tris = SeqInput::Nested(vec![vec![0, 1, 2], vec![2, 3, 0]]);
        let buf = new_from_sequence(true, 2, &tris).unwrap();
        assert_eq!(buf.indices.len(), 6);
        assert!(new_from_sequence(true, 5, &tris).is_err());
        assert!(new_from_sequence(false, 2, &tris).is_err());
        let buf = new_from_buffer(true, 2, &[2, 3], 4, false,
                                  &[0, 1, 2, 3, 4, 5]).unwrap();
        assert_eq!(buf.indices.len(), 6);
        assert!(new_from_buffer(true, 2, &[2, 3], 2, false, &[]).is_err());
        assert!(new_from_buffer(true, 2, &[2, 2], 4, false, &[]).is_err());
    }
}
