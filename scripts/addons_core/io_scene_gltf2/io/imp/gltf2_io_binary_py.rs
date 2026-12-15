//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Binary buffer/accessor reading on import.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/imp/gltf2_io_binary.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 244;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: numpy arrays, meshopt decoder and user-extension hooks delegated (accessor decoding incl. stride/sparse/normalisation modelled over plain data)";

use std::collections::HashMap;

pub const HOOK_BUFFER_VIEW_BEFORE: &str = "get_buffer_view_before_hook";
pub const HOOK_BUFFER_VIEW_AFTER: &str = "get_buffer_view_after_hook";
pub const HOOK_DECODE_BEFORE: &str = "decode_accessor_before_hook";
pub const HOOK_DECODE_AFTER: &str = "decode_accessor_after_hook";

pub const COMPONENT_BYTE: i64 = 5120;
pub const COMPONENT_UNSIGNED_BYTE: i64 = 5121;
pub const COMPONENT_SHORT: i64 = 5122;
pub const COMPONENT_UNSIGNED_SHORT: i64 = 5123;
pub const COMPONENT_UNSIGNED_INT: i64 = 5125;
pub const COMPONENT_FLOAT: i64 = 5126;

pub fn component_size(component_type: i64) -> Option<usize> {
    Some(match component_type {
        COMPONENT_BYTE | COMPONENT_UNSIGNED_BYTE => 1,
        COMPONENT_SHORT | COMPONENT_UNSIGNED_SHORT => 2,
        COMPONENT_UNSIGNED_INT | COMPONENT_FLOAT => 4,
        _ => return None,
    })
}
pub fn num_components(data_type: &str) -> Option<usize> {
    Some(match data_type {
        "SCALAR" => 1, "VEC2" => 2, "VEC3" => 3, "VEC4" => 4,
        "MAT2" => 4, "MAT3" => 9, "MAT4" => 16,
        _ => return None,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub enum DecodedValue { Int(i64), Float(f64) }
impl DecodedValue {
    pub fn as_f64(&self) -> f64 {
        match self { Self::Int(i) => *i as f64, Self::Float(f) => *f }
    }
}

fn read_component(data: &[u8], offset: usize, component_type: i64)
    -> Option<DecodedValue> {
    let slice = |n: usize| data.get(offset..offset + n);
    Some(match component_type {
        COMPONENT_BYTE => DecodedValue::Int(*slice(1)?[0] as i8 as i64),
        COMPONENT_UNSIGNED_BYTE => DecodedValue::Int(slice(1)?[0] as i64),
        COMPONENT_SHORT => DecodedValue::Int(
            i16::from_le_bytes(slice(2)?.try_into().ok()?) as i64),
        COMPONENT_UNSIGNED_SHORT => DecodedValue::Int(
            u16::from_le_bytes(slice(2)?.try_into().ok()?) as i64),
        COMPONENT_UNSIGNED_INT => DecodedValue::Int(
            u32::from_le_bytes(slice(4)?.try_into().ok()?) as i64),
        COMPONENT_FLOAT => DecodedValue::Float(
            f32::from_le_bytes(slice(4)?.try_into().ok()?) as f64),
        _ => return None,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sparse {
    pub count: usize,
    pub indices_buffer_view: usize,
    pub indices_byte_offset: usize,
    pub indices_component_type: i64,
    pub values_buffer_view: usize,
    pub values_byte_offset: usize,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accessor {
    pub buffer_view: Option<usize>,
    pub byte_offset: Option<usize>,
    pub component_type: i64,
    pub count: i64,
    pub data_type: String,
    pub normalized: bool,
    pub sparse: Option<Sparse>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferView {
    pub buffer: usize,
    pub byte_length: usize,
    pub byte_offset: Option<usize>,
    pub byte_stride: Option<usize>,
    pub meshopt_compressed: bool,
}

/// Buffer store: loaded buffers by index; loading itself (file/GLB/
/// data URI) is the importer's job.
#[derive(Debug, Default)]
pub struct Buffers {
    pub loaded: HashMap<usize, Vec<u8>>,
    pub accessor_cache: HashMap<usize, Vec<Vec<DecodedValue>>>,
}
impl Buffers {
    pub fn get_buffer_slice(&self, buffer_idx: usize, byte_offset: usize,
                            byte_length: usize) -> Option<&[u8]> {
        self.loaded.get(&buffer_idx)?
            .get(byte_offset..byte_offset + byte_length)
    }
    /// Meshopt-compressed views are delegated to the meshopt decoder;
    /// here they return None to signal that path.
    pub fn get_buffer_view(&self, view: &BufferView) -> Option<&[u8]> {
        if view.meshopt_compressed { return None; }
        self.get_buffer_slice(view.buffer, view.byte_offset.unwrap_or(0),
                              view.byte_length)
    }
    pub fn get_binary_from_accessor(&self, accessor: &Accessor,
                                    views: &[BufferView]) -> Option<&[u8]> {
        let view = views.get(accessor.buffer_view?)?;
        let data = self.get_buffer_view(view)?;
        data.get(accessor.byte_offset.unwrap_or(0)..)
    }
}

/// Decode an accessor to count x num_components values. Handles
/// interleaved stride, sparse substitution and integer normalisation.
/// MAT2/MAT3 alignment is not handled (asserted in the original).
pub fn decode_accessor(buffers: &Buffers, accessor: &Accessor,
                       views: &[BufferView])
    -> Result<Vec<Vec<DecodedValue>>, String> {
    if matches!(accessor.data_type.as_str(), "MAT2" | "MAT3") {
        return Err(format!("{} alignment not handled", accessor.data_type));
    }
    let component_nb = num_components(&accessor.data_type)
        .ok_or_else(|| format!("unknown accessor type {}", accessor.data_type))?;
    let bytes_per_elem = component_size(accessor.component_type)
        .ok_or_else(|| format!("unknown component type {}", accessor.component_type))?;
    if accessor.count < 0 {
        return Err(format!("Invalid accessor count {}", accessor.count));
    }
    let count = accessor.count as usize;
    let mut array: Vec<Vec<DecodedValue>> = match accessor.buffer_view {
        Some(view_idx) => {
            let view = views.get(view_idx)
                .ok_or_else(|| format!("buffer view {view_idx} out of range"))?;
            let buffer_data = buffers.get_buffer_view(view)
                .ok_or_else(|| "buffer view unavailable (meshopt?)".to_string())?;
            let data = buffer_data.get(accessor.byte_offset.unwrap_or(0)..)
                .ok_or_else(|| "accessor offset out of range".to_string())?;
            let default_stride = bytes_per_elem * component_nb;
            let stride = view.byte_stride.unwrap_or(default_stride);
            if stride < default_stride || stride % bytes_per_elem != 0 {
                return Err(format!("Invalid buffer view byte stride {stride}"));
            }
            let mut rows = Vec::with_capacity(count);
            for row in 0..count {
                let mut values = Vec::with_capacity(component_nb);
                for comp in 0..component_nb {
                    let offset = row * stride + comp * bytes_per_elem;
                    values.push(read_component(data, offset, accessor.component_type)
                        .ok_or_else(|| "accessor data out of range".to_string())?);
                }
                rows.push(values);
            }
            rows
        }
        None => vec![vec![DecodedValue::Int(0); component_nb]; count],
    };
    if let Some(sparse) = &accessor.sparse {
        let indices_accessor = Accessor {
            buffer_view: Some(sparse.indices_buffer_view),
            byte_offset: Some(sparse.indices_byte_offset),
            component_type: sparse.indices_component_type,
            count: sparse.count as i64, data_type: "SCALAR".into(),
            normalized: false, sparse: None,
        };
        let values_accessor = Accessor {
            buffer_view: Some(sparse.values_buffer_view),
            byte_offset: Some(sparse.values_byte_offset),
            component_type: accessor.component_type,
            count: sparse.count as i64,
            data_type: accessor.data_type.clone(),
            normalized: false, sparse: None,
        };
        let indices = decode_accessor(buffers, &indices_accessor, views)?;
        let values = decode_accessor(buffers, &values_accessor, views)?;
        for (index_row, value_row) in indices.iter().zip(values) {
            if let DecodedValue::Int(i) = index_row[0] {
                if let Some(slot) = array.get_mut(i as usize) {
                    *slot = value_row;
                }
            }
        }
    }
    if accessor.normalized {
        let divisor = match accessor.component_type {
            COMPONENT_BYTE => Some((127.0, true)),
            COMPONENT_UNSIGNED_BYTE => Some((255.0, false)),
            COMPONENT_SHORT => Some((32767.0, true)),
            COMPONENT_UNSIGNED_SHORT => Some((65535.0, false)),
            _ => None,
        };
        if let Some((divisor, clamp_low)) = divisor {
            for row in array.iter_mut() {
                for value in row.iter_mut() {
                    let mut v = value.as_f64() / divisor;
                    if clamp_low { v = v.max(-1.0); }
                    *value = DecodedValue::Float(v as f32 as f64);
                }
            }
        }
    }
    Ok(array)
}

/// Image bytes: URI wins, else buffer view, else None. Having both
/// URI and buffer view is asserted against in the original.
pub fn image_data_source(uri: Option<&str>, buffer_view: Option<usize>)
    -> Result<ImageSource, String> {
    match (uri, buffer_view) {
        (Some(_), Some(_)) => Err("image has both uri and bufferView".into()),
        (Some(u), None) => Ok(ImageSource::Uri(u.to_string())),
        (None, Some(v)) => Ok(ImageSource::BufferView(v)),
        (None, None) => Ok(ImageSource::None),
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageSource { Uri(String), BufferView(usize), None }

#[cfg(test)]
mod tests {
    use super::*;
    fn buffers_with(data: Vec<u8>) -> (Buffers, Vec<BufferView>) {
        let mut buffers = Buffers::default();
        buffers.loaded.insert(0, data);
        (buffers, vec![BufferView { buffer: 0, byte_length: 1024,
            byte_offset: Some(0), byte_stride: None,
            meshopt_compressed: false }])
    }
    #[test]
    fn decode_vec3_floats() {
        let mut data = Vec::new();
        for v in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0] {
            data.extend_from_slice(&v.to_le_bytes());
        }
        let (buffers, views) = buffers_with(data);
        let accessor = Accessor { buffer_view: Some(0), byte_offset: None,
            component_type: COMPONENT_FLOAT, count: 2,
            data_type: "VEC3".into(), normalized: false, sparse: None };
        let rows = decode_accessor(&buffers, &accessor, &views).unwrap();
        assert_eq!(rows[1][2], DecodedValue::Float(6.0));
    }
    #[test]
    fn decode_normalized_and_sparse() {
        // Base: two uint8 scalars 0,0 ; sparse index 1 -> 255.
        let (buffers, mut views) = buffers_with(vec![0, 0, 1, 255]);
        views[0].byte_length = 4;
        let accessor = Accessor { buffer_view: Some(0), byte_offset: None,
            component_type: COMPONENT_UNSIGNED_BYTE, count: 2,
            data_type: "SCALAR".into(), normalized: true,
            sparse: Some(Sparse { count: 1, indices_buffer_view: 0,
                indices_byte_offset: 2,
                indices_component_type: COMPONENT_UNSIGNED_BYTE,
                values_buffer_view: 0, values_byte_offset: 3 }) };
        let rows = decode_accessor(&buffers, &accessor, &views).unwrap();
        assert_eq!(rows[0][0].as_f64(), 0.0);
        assert_eq!(rows[1][0].as_f64(), 1.0);
    }
    #[test]
    fn invalid_stride_rejected() {
        let (buffers, mut views) = buffers_with(vec![0; 64]);
        views[0].byte_stride = Some(4);
        let accessor = Accessor { buffer_view: Some(0), byte_offset: None,
            component_type: COMPONENT_FLOAT, count: 1,
            data_type: "VEC3".into(), normalized: false, sparse: None };
        assert!(decode_accessor(&buffers, &accessor, &views).is_err());
    }
}
