//! NumPy array container declaration for Mantaflow grids.
//! Third-party: Mantaflow (Steffen Wiewel, Moritz Baecher, Rachel Chu),
//! Apache License 2.0. Reimplemented in Rust; no verbatim C++.
//!
//! The header is only active when included after `pconvert.h`
//! (`#ifdef _PCONVERT_H`); it declares the NumPy type-code enum (a copy of
//! NumPy's `NPY_TYPES` numbering) and `PyArrayContainer`, a non-owning view
//! over a Python array's data pointer, dtype, total size and dimensions,
//! kept alive by holding a reference to the parent array object.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/pwrapper/numpyWrap.h";
pub const ORIGINAL_LINES: u32 = 86;
pub const STATUS: &str =
    "written-partial: PyObject* parent reference and fromPy<PyArrayContainer> CPython binding unported (modelled as owned bytes + descriptor)";

/// NumPy type codes, discriminants exactly as in the original enum
/// (which mirrors NumPy's `NPY_TYPES`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum NumpyTypes {
    Bool = 0,
    Byte,
    UByte,
    Short,
    UShort,
    Int,
    UInt,
    Long,
    ULong,
    LongLong,
    ULongLong,
    Float,
    Double,
    LongDouble,
    CFloat,
    CDouble,
    CLongDouble,
    Object = 17,
    String,
    Unicode,
    Void,
    // New 1.6 types appended.
    DateTime,
    TimeDelta,
    Half,
    NTypes,
    NoType,
    Char, // special flag
    UserDef = 256, // leave room for characters
}

impl NumpyTypes {
    /// Number of types not including the 1.6 additions (ABI-compatible set).
    pub const N_TYPES_ABI_COMPATIBLE: i32 = 21;

    pub fn from_code(code: i32) -> Option<Self> {
        use NumpyTypes::*;
        Some(match code {
            0 => Bool, 1 => Byte, 2 => UByte, 3 => Short, 4 => UShort,
            5 => Int, 6 => UInt, 7 => Long, 8 => ULong, 9 => LongLong,
            10 => ULongLong, 11 => Float, 12 => Double, 13 => LongDouble,
            14 => CFloat, 15 => CDouble, 16 => CLongDouble, 17 => Object,
            18 => String, 19 => Unicode, 20 => Void, 21 => DateTime,
            22 => TimeDelta, 23 => Half, 24 => NTypes, 25 => NoType,
            26 => Char, 256 => UserDef,
            _ => return None,
        })
    }

    pub fn code(self) -> i32 {
        self as i32
    }

    /// Element size in bytes for the fixed-width numeric types on the
    /// platforms Blender ships (LP64/LLP64 agree except `long`); `None`
    /// for object/string/void and other variable-size types.
    pub fn element_size(self) -> Option<usize> {
        use NumpyTypes::*;
        Some(match self {
            Bool | Byte | UByte | Char => 1,
            Short | UShort | Half => 2,
            Int | UInt | Float => 4,
            Long | ULong | LongLong | ULongLong | Double | CFloat
            | DateTime | TimeDelta => 8,
            CDouble => 16,
            // x87 80-bit stored in 16 bytes on x86-64 SysV; 8 on MSVC.
            LongDouble | CLongDouble => 16,
            Object | String | Unicode | Void | NTypes | NoType | UserDef => return None,
        })
    }

    /// The only three dtypes `ExtractData` in the .cpp accepts; everything
    /// else raises "unknown type of Numpy array".
    pub fn is_supported_by_manta(self) -> bool {
        matches!(self, NumpyTypes::Float | NumpyTypes::Double | NumpyTypes::Int)
    }
}

/// View over a NumPy array: data, dtype, total element count and shape.
/// In the original `pData` borrows the parent array's buffer and
/// `pParentPyArray` keeps it alive via refcounting; here the bytes are
/// owned, which is the safe equivalent for a standalone port.
#[derive(Clone, Debug, PartialEq)]
pub struct PyArrayContainer {
    pub data: Vec<u8>,
    pub data_type: NumpyTypes,
    pub total_size: u32,
    pub dims: Vec<i64>,
}

impl PyArrayContainer {
    /// Build from a descriptor, validating that the byte length matches
    /// `product(dims) * element_size` (the original trusts NumPy for this).
    pub fn new(data: Vec<u8>, data_type: NumpyTypes, dims: Vec<i64>) -> Result<Self, String> {
        if dims.iter().any(|&d| d < 0) {
            return Err("negative dimension in Numpy array".into());
        }
        let total: i64 = dims.iter().product();
        let elem = data_type.element_size()
            .ok_or_else(|| "unknown type of Numpy array".to_string())?;
        if data.len() != total as usize * elem {
            return Err(format!(
                "Numpy array byte length {} does not match shape {:?} of {:?}",
                data.len(), dims, data_type));
        }
        Ok(Self { data, data_type, total_size: total as u32, dims })
    }

    pub fn ndim(&self) -> usize {
        self.dims.len()
    }

    /// C-order (row-major) strides in elements; the .cpp forces
    /// `NPY_ARRAY_C_CONTIGUOUS`, so this is the layout consumers assume.
    pub fn strides(&self) -> Vec<i64> {
        let mut out = vec![1i64; self.dims.len()];
        for i in (0..self.dims.len().saturating_sub(1)).rev() {
            out[i] = out[i + 1] * self.dims[i + 1];
        }
        out
    }

    fn element_bytes(&self, flat: usize) -> Option<&[u8]> {
        let elem = self.data_type.element_size()?;
        self.data.get(flat * elem..(flat + 1) * elem)
    }

    /// Typed reads for the three supported dtypes (native-endian, as the
    /// original requires `NPY_ARRAY_NOTSWAPPED`).
    pub fn get_f32(&self, flat: usize) -> Option<f32> {
        if self.data_type != NumpyTypes::Float { return None; }
        Some(f32::from_ne_bytes(self.element_bytes(flat)?.try_into().ok()?))
    }
    pub fn get_f64(&self, flat: usize) -> Option<f64> {
        if self.data_type != NumpyTypes::Double { return None; }
        Some(f64::from_ne_bytes(self.element_bytes(flat)?.try_into().ok()?))
    }
    pub fn get_i32(&self, flat: usize) -> Option<i32> {
        if self.data_type != NumpyTypes::Int { return None; }
        Some(i32::from_ne_bytes(self.element_bytes(flat)?.try_into().ok()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn type_codes() {
        assert_eq!(NumpyTypes::Float.code(), 11);
        assert_eq!(NumpyTypes::Object.code(), 17);
        assert_eq!(NumpyTypes::UserDef.code(), 256);
        assert_eq!(NumpyTypes::from_code(12), Some(NumpyTypes::Double));
        assert_eq!(NumpyTypes::from_code(99), None);
        assert!(NumpyTypes::Int.is_supported_by_manta());
        assert!(!NumpyTypes::Long.is_supported_by_manta());
    }
    #[test]
    fn container_validation_and_strides() {
        let bytes: Vec<u8> = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0]
            .iter().flat_map(|v| v.to_ne_bytes()).collect();
        let c = PyArrayContainer::new(bytes, NumpyTypes::Float, vec![2, 3]).unwrap();
        assert_eq!(c.total_size, 6);
        assert_eq!(c.strides(), [3, 1]);
        assert_eq!(c.get_f32(4), Some(5.0));
        assert_eq!(c.get_f64(0), None);
        assert!(PyArrayContainer::new(vec![0; 3], NumpyTypes::Float, vec![2]).is_err());
    }
}
