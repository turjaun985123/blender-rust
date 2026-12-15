//! Rust counterpart of upstream Blender file
//! `intern/draco_bridge/intern/common.h`.
//!
//! Shared declarations for the Draco bridge: the `API` export macro
//! (an `extern "C"` function, `__declspec(dllexport)` + `__cdecl`
//! under MSVC) and the glTF `ComponentType` enumeration whose values
//! are the glTF accessor component-type codes, plus the three
//! stride helpers implemented in `common.cpp`. The bridge exists so
//! the glTF-Blender-IO Python script can open the shared library
//! with ctypes and pass raw buffers to the encoder/decoder.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/draco_bridge/intern/common.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 39;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// How a bridge function is exported, per the `API` macro: always
/// `extern "C"`; under MSVC additionally `__declspec(dllexport)`
/// with the `__cdecl` calling convention.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApiExport {
    /// Non-MSVC: plain `extern "C"`.
    ExternC,
    /// MSVC: `extern "C" __declspec(dllexport) __cdecl`.
    ExternCDllExportCdecl,
}

/// The export form for a compiler: MSVC gets the dllexport/cdecl
/// form, everything else plain `extern "C"`.
pub fn api_export(msvc: bool) -> ApiExport {
    if msvc {
        ApiExport::ExternCDllExportCdecl
    } else {
        ApiExport::ExternC
    }
}

/// glTF accessor component types. Discriminants are the glTF
/// specification codes the Python side passes across the bridge;
/// note 5124 (INT) is absent, as in the original — glTF does not
/// use it for accessors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(usize)]
pub enum ComponentType {
    Byte = 5120,
    UnsignedByte = 5121,
    Short = 5122,
    UnsignedShort = 5123,
    UnsignedInt = 5125,
    Float = 5126,
}

impl ComponentType {
    /// All component types, in declaration order.
    pub const ALL: [ComponentType; 6] = [
        ComponentType::Byte,
        ComponentType::UnsignedByte,
        ComponentType::Short,
        ComponentType::UnsignedShort,
        ComponentType::UnsignedInt,
        ComponentType::Float,
    ];

    /// The glTF code for this type (its discriminant).
    pub fn code(self) -> usize {
        self as usize
    }

    /// The component type for a glTF code, or `None` for codes the
    /// bridge does not handle (including 5124).
    pub fn from_code(code: usize) -> Option<ComponentType> {
        ComponentType::ALL
            .into_iter()
            .find(|component_type| component_type.code() == code)
    }
}

/// Signatures of the helpers declared here and implemented in
/// `common.cpp`, as a trait so the declaration surface stands
/// alone. `data_type` is a glTF accessor type string (`"SCALAR"`,
/// `"VEC3"`, ...); `component_type` is a [`ComponentType`] code.
pub trait CommonHelpers {
    /// Number of components in a glTF data type; 0 if unknown.
    fn get_number_of_components(&self, data_type: &str) -> usize;

    /// Byte length of one component of the given type; 0 if unknown.
    fn get_component_byte_length(&self, component_type: usize) -> usize;

    /// Bytes per attribute value: component byte length times the
    /// number of components.
    fn get_attribute_stride(&self, component_type: usize, data_type: &str) -> usize;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_type_codes() {
        assert_eq!(ComponentType::Byte.code(), 5120);
        assert_eq!(ComponentType::UnsignedByte.code(), 5121);
        assert_eq!(ComponentType::Short.code(), 5122);
        assert_eq!(ComponentType::UnsignedShort.code(), 5123);
        assert_eq!(ComponentType::UnsignedInt.code(), 5125);
        assert_eq!(ComponentType::Float.code(), 5126);
        for component_type in ComponentType::ALL {
            assert_eq!(
                ComponentType::from_code(component_type.code()),
                Some(component_type)
            );
        }
        assert_eq!(ComponentType::from_code(5124), None);
        assert_eq!(ComponentType::from_code(0), None);
    }

    #[test]
    fn api_export_per_compiler() {
        assert_eq!(api_export(true), ApiExport::ExternCDllExportCdecl);
        assert_eq!(api_export(false), ApiExport::ExternC);
    }
}
