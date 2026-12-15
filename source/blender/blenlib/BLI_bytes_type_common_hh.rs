//! Rust port of upstream Blender file `source/blender/blenlib/BLI_bytes_type_common.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_bytes_type_common.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 137;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Dispatch to code generated only for the common bytes-type layouts,
//! limiting binary size; other types need a fallback. The callback
//! receives the matched [`Layout`] (upstream: the bytes type itself).
//!
//! Omission: no compile-time type dispatch (Rust has no equivalent of
//! the templated callback over generated types here); `CPPType` is a
//! minimal descriptor and `typed` span reinterpretation is checked
//! against layout instead of type identity.

/// Size + alignment (see `BLI_bytes_type.hh` port).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Layout {
    pub size: i64,
    pub alignment: i64,
}
impl Layout {
    pub const fn new(size: i64, alignment: i64) -> Self {
        Self { size, alignment }
    }
    pub const fn of<T>() -> Self {
        Self { size: std::mem::size_of::<T>() as i64, alignment: std::mem::align_of::<T>() as i64 }
    }
}

/// Layouts code is generated for (`common_layouts`).
pub const COMMON_LAYOUTS: [Layout; 8] = [
    Layout::new(1, 1),   // bool, int8
    Layout::new(4, 1),   // ColorGeometry4b
    Layout::new(4, 2),   // short2
    Layout::new(4, 4),   // float, int
    Layout::new(8, 4),   // float2, int2
    Layout::new(12, 4),  // float3
    Layout::new(16, 4),  // float4, ColorGeometry4f, Quaternion
    Layout::new(64, 16), // float4x4
];

/// Minimal runtime type descriptor (subset of `CPPType` used here).
#[derive(Clone, Copy, Debug)]
pub struct CppType {
    pub size: i64,
    pub alignment: i64,
    pub is_trivial: bool,
    /// Identity token for exact-type fallback matching (`type.is<T>()`).
    pub type_id: u64,
}
impl CppType {
    pub fn of<T>(type_id: u64, is_trivial: bool) -> Self {
        Self {
            size: std::mem::size_of::<T>() as i64,
            alignment: std::mem::align_of::<T>() as i64,
            is_trivial,
            type_id,
        }
    }
}

/// Layout of a runtime type (`layout_of`).
pub fn layout_of(ty: &CppType) -> Layout {
    Layout::new(ty.size, ty.alignment)
}

pub const fn is_common(layout: Layout) -> bool {
    let mut i = 0;
    while i < COMMON_LAYOUTS.len() {
        if COMMON_LAYOUTS[i].size == layout.size
            && COMMON_LAYOUTS[i].alignment == layout.alignment
        {
            return true;
        }
        i += 1;
    }
    false
}

/// True if `T` is trivial (assumed for `Copy` types here) with a common
/// layout (`is_common_v`).
pub const fn is_common_v<T: Copy>() -> bool {
    is_common(Layout::of::<T>())
}

/// Call `f` with the common layout matching `layout`; false when the
/// layout is not common (`layout_to_common_bytes_type_try`).
pub fn layout_to_common_bytes_type_try<F: FnMut(Layout)>(layout: Layout, mut f: F) -> bool {
    for common in COMMON_LAYOUTS {
        if common == layout {
            f(common);
            return true;
        }
    }
    false
}

/// Call `f` for a trivial type with a common layout, or when the type id
/// is in `fallback_type_ids` (upstream's extra `Types...`).
/// False when neither applies (`to_common_bytes_type_try`).
pub fn to_common_bytes_type_try<F: FnMut(Layout)>(
    ty: &CppType,
    fallback_type_ids: &[u64],
    mut f: F,
) -> bool {
    if ty.is_trivial && layout_to_common_bytes_type_try(layout_of(ty), &mut f) {
        return true;
    }
    if fallback_type_ids.contains(&ty.type_id) {
        f(layout_of(ty));
        return true;
    }
    false
}

/// Like [`to_common_bytes_type_try`] but panics when unsupported
/// (`to_common_bytes_type`, which asserts upstream).
pub fn to_common_bytes_type<F: FnMut(Layout)>(ty: &CppType, fallback_type_ids: &[u64], f: F) {
    if !to_common_bytes_type_try(ty, fallback_type_ids, f) {
        panic!("type with layout {:?} is not a common bytes type", layout_of(ty));
    }
}

/// True if a value of layout `layout` is what dispatch calls `f` with
/// for `ty` (`is_common_bytes_type_for`, layout-level).
pub fn is_common_bytes_type_for(layout: Layout, ty: &CppType) -> bool {
    if is_common(layout) {
        ty.is_trivial && layout_of(ty) == layout
    } else {
        layout_of(ty) == layout
    }
}

/// Reinterpret a byte span as elements of layout `layout`
/// (`typed<T>`), after checking the span type matches. Returns element
/// byte-slices; use the bytes-type storage types for typed access.
pub fn typed<'a>(data: &'a [u8], ty: &CppType, layout: Layout) -> Vec<&'a [u8]> {
    debug_assert!(data.is_empty() || is_common_bytes_type_for(layout, ty));
    let elem = layout.size as usize;
    if elem == 0 {
        return Vec::new();
    }
    data.chunks_exact(elem).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn common_dispatch() {
        assert!(is_common(Layout::new(12, 4)));
        assert!(!is_common(Layout::new(12, 8)));
        assert!(is_common_v::<f32>());
        assert!(is_common_v::<[f32; 3]>());
        let mut seen = None;
        assert!(layout_to_common_bytes_type_try(Layout::new(8, 4), |l| seen = Some(l)));
        assert_eq!(seen, Some(Layout::new(8, 4)));
        assert!(!layout_to_common_bytes_type_try(Layout::new(3, 1), |_| {}));
    }
    #[test]
    fn type_dispatch_with_fallback() {
        let float3 = CppType::of::<[f32; 3]>(1, true);
        let mut called = false;
        assert!(to_common_bytes_type_try(&float3, &[], |_| called = true));
        assert!(called);
        // Non-trivial types do not dispatch by layout.
        let non_trivial = CppType { is_trivial: false, ..float3 };
        assert!(!to_common_bytes_type_try(&non_trivial, &[], |_| {}));
        // ...unless listed as a fallback type.
        assert!(to_common_bytes_type_try(&non_trivial, &[1], |_| {}));
        let data = [0u8; 24];
        assert_eq!(typed(&data, &float3, Layout::new(12, 4)).len(), 2);
    }
}
