//! Rust port of `blender/exp/accessors.py`: building glTF accessors from
//! flat attribute arrays, including the sparse-accessor size heuristic
//! and meshopt byte-stride selection.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/accessors.py";
pub const ORIGINAL_LINES: u32 = 251;
pub const STATUS: &str = "written-partial: meshopt encoder (stride/extension data modelled, compression omitted)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentType {
    Byte = 5120,
    UnsignedByte = 5121,
    Short = 5122,
    UnsignedShort = 5123,
    UnsignedInt = 5125,
    Float = 5126,
}

impl ComponentType {
    pub fn byte_size(self) -> usize {
        match self {
            ComponentType::Byte | ComponentType::UnsignedByte => 1,
            ComponentType::Short | ComponentType::UnsignedShort => 2,
            ComponentType::UnsignedInt | ComponentType::Float => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataType {
    Scalar,
    Vec2,
    Vec3,
    Vec4,
    Mat4,
}

impl DataType {
    pub fn num_elements(self) -> usize {
        match self {
            DataType::Scalar => 1,
            DataType::Vec2 => 2,
            DataType::Vec3 => 3,
            DataType::Vec4 => 4,
            DataType::Mat4 => 16,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BufferView {
    pub data: Vec<u8>,
    pub target: Option<&'static str>, // "ARRAY_BUFFER"
    pub meshopt: Option<MeshoptExtension>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MeshoptExtension {
    pub byte_stride: usize,
    pub byte_length: usize,
    pub count: usize,
    pub mode: &'static str, // "ATTRIBUTES"
    pub filter: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AccessorSparse {
    pub count: usize,
    pub indices: Vec<u8>,
    pub indices_component_type: ComponentType,
    pub values: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Accessor {
    pub buffer_view: Option<BufferView>,
    pub component_type: ComponentType,
    pub count: usize,
    pub max: Option<Vec<f64>>,
    pub min: Option<Vec<f64>>,
    pub normalized: Option<bool>,
    pub sparse: Option<AccessorSparse>,
    pub data_type: DataType,
}

/// `gather_accessor` (cached in the original by its arguments).
pub fn gather_accessor(
    buffer_view: Option<BufferView>,
    component_type: ComponentType,
    count: usize,
    max: Option<Vec<f64>>,
    min: Option<Vec<f64>>,
    data_type: DataType,
    normalized: Option<bool>,
) -> Accessor {
    Accessor {
        buffer_view,
        component_type,
        count,
        max,
        min,
        normalized,
        sparse: None,
        data_type,
    }
}

/// A flat attribute array: `count` elements of `components` f32 values
/// (the shape every caller passes; integer attributes arrive widened).
#[derive(Clone, Debug)]
pub struct AttributeArray {
    pub values: Vec<f32>,
    pub components: usize,
}

impl AttributeArray {
    pub fn count(&self) -> usize {
        if self.components == 0 { 0 } else { self.values.len() / self.components }
    }
    pub fn to_bytes(&self) -> Vec<u8> {
        self.values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }
    fn elem_bytes(&self) -> usize {
        self.components * 4
    }
    fn min_max(&self) -> (Vec<f64>, Vec<f64>) {
        let mut min = vec![f64::INFINITY; self.components];
        let mut max = vec![f64::NEG_INFINITY; self.components];
        for elem in self.values.chunks_exact(self.components.max(1)) {
            for (i, v) in elem.iter().enumerate() {
                min[i] = min[i].min(*v as f64);
                max[i] = max[i].max(*v as f64);
            }
        }
        (min, max)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AccessorSettings {
    pub meshopt_compression: bool,
    pub try_sparse_sk: bool,
    pub try_omit_sparse_sk: bool,
}

/// Byte stride meshopt needs for a named attribute.
pub fn meshopt_byte_stride(
    attribute_name: &str,
    component_type: ComponentType,
    array: &AttributeArray,
) -> usize {
    match attribute_name {
        "POSITION" | "NORMAL" | "SK_POSITION" | "SK_NORMAL" | "SK_TANGENT" => 12,
        "TANGENT" => 16,
        "JOINTS" => {
            if component_type == ComponentType::UnsignedShort { 8 } else { 4 }
        }
        "WEIGHTS" => {
            if component_type == ComponentType::UnsignedByte { 4 } else { 16 }
        }
        name if name.starts_with("TEXCOORD_") => 8,
        _ => array.elem_bytes(),
    }
}

fn buffer_view_for(
    attribute_name: Option<&str>,
    array: &AttributeArray,
    component_type: ComponentType,
    settings: &AccessorSettings,
) -> BufferView {
    let meshopt = if settings.meshopt_compression {
        attribute_name.map(|name| MeshoptExtension {
            byte_stride: meshopt_byte_stride(name, component_type, array),
            // Placeholder: the encoder fills compressed length/filter.
            byte_length: array.to_bytes().len(),
            count: array.count(),
            mode: "ATTRIBUTES",
            filter: None,
        })
    } else {
        None
    };
    BufferView { data: array.to_bytes(), target: Some("ARRAY_BUFFER"), meshopt }
}

/// `__try_sparse_accessor`: returns (sparse, omit_sparse). Sparse wins
/// only when indices+values+JSON overhead+penalty beat the dense size.
pub fn try_sparse_accessor(array: &AttributeArray) -> (Option<AccessorSparse>, bool) {
    let components = array.components.max(1);
    let mut nonzero: Vec<usize> = array
        .values
        .chunks_exact(components)
        .enumerate()
        .filter(|(_, elem)| elem.iter().any(|v| *v != 0.0))
        .map(|(i, _)| i)
        .collect();
    let mut omit_sparse = false;
    if nonzero.is_empty() {
        // All-zero: omitting is legal but poorly supported; force index 0.
        omit_sparse = true;
        nonzero = vec![0];
    }
    let last = *nonzero.last().unwrap();
    let indices_type = if last <= 255 {
        ComponentType::UnsignedByte
    } else if last <= 65535 {
        ComponentType::UnsignedShort
    } else {
        ComponentType::UnsignedInt
    };
    let one_elem_size = array.elem_bytes();
    let dense_size = array.count() * one_elem_size;
    let indices_size = nonzero.len() * indices_type.byte_size();
    let values_size = nonzero.len() * one_elem_size;
    let json_increase = 170;
    let penalty = 64;
    let sparse_size = indices_size + values_size + json_increase + penalty;
    if sparse_size >= dense_size {
        return (None, omit_sparse);
    }
    let indices: Vec<u8> = nonzero
        .iter()
        .flat_map(|i| match indices_type {
            ComponentType::UnsignedByte => vec![*i as u8],
            ComponentType::UnsignedShort => (*i as u16).to_le_bytes().to_vec(),
            _ => (*i as u32).to_le_bytes().to_vec(),
        })
        .collect();
    let values: Vec<u8> = nonzero
        .iter()
        .flat_map(|i| {
            array.values[i * components..(i + 1) * components]
                .iter()
                .flat_map(|v| v.to_le_bytes())
                .collect::<Vec<u8>>()
        })
        .collect();
    (
        Some(AccessorSparse {
            count: nonzero.len(),
            indices,
            indices_component_type: indices_type,
            values,
        }),
        omit_sparse,
    )
}

/// `array_to_accessor`.
pub fn array_to_accessor(
    attribute_name: Option<&str>,
    array: &AttributeArray,
    settings: &AccessorSettings,
    component_type: ComponentType,
    data_type: DataType,
    include_max_and_min: bool,
    sparse_type: Option<&str>,
    normalized: Option<bool>,
) -> Accessor {
    let (min, max) = if include_max_and_min {
        let (min, max) = array.min_max();
        (Some(min), Some(max))
    } else {
        (None, None)
    };
    if sparse_type.is_none() {
        return Accessor {
            buffer_view: Some(buffer_view_for(attribute_name, array, component_type, settings)),
            component_type,
            count: array.count(),
            max,
            min,
            normalized,
            sparse: None,
            data_type,
        };
    }
    let try_sparse = sparse_type == Some("SK") && settings.try_sparse_sk;
    let (mut sparse, omit_sparse) = if try_sparse {
        try_sparse_accessor(array)
    } else {
        (None, false)
    };
    let mut buffer_view = None;
    if sparse.is_none() && !omit_sparse {
        buffer_view = Some(buffer_view_for(attribute_name, array, component_type, settings));
    } else if omit_sparse && sparse_type == Some("SK") && settings.try_omit_sparse_sk {
        sparse = None; // both sparse and buffer_view omitted
    }
    Accessor {
        buffer_view,
        component_type,
        count: array.count(),
        max,
        min,
        normalized,
        sparse,
        data_type,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sparse_wins_for_mostly_zero() {
        let mut values = vec![0.0f32; 1000 * 3];
        values[500 * 3] = 1.0;
        let array = AttributeArray { values, components: 3 };
        let (sparse, omit) = try_sparse_accessor(&array);
        assert!(!omit);
        let sparse = sparse.unwrap();
        assert_eq!(sparse.count, 1);
        assert_eq!(sparse.indices_component_type, ComponentType::UnsignedShort);
    }
    #[test]
    fn dense_and_min_max() {
        let array = AttributeArray { values: vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0], components: 3 };
        let acc = array_to_accessor(
            Some("POSITION"),
            &array,
            &AccessorSettings::default(),
            ComponentType::Float,
            DataType::Vec3,
            true,
            None,
            None,
        );
        assert_eq!(acc.count, 2);
        assert_eq!(acc.min.unwrap(), vec![0.0, 1.0, 2.0]);
        assert_eq!(acc.max.unwrap(), vec![3.0, 4.0, 5.0]);
        assert_eq!(meshopt_byte_stride("TEXCOORD_0", ComponentType::Float, &array), 8);
    }
    #[test]
    fn all_zero_omit() {
        let array = AttributeArray { values: vec![0.0; 30], components: 3 };
        let (_, omit) = try_sparse_accessor(&array);
        assert!(omit);
    }
}
