//! Rust port of upstream Blender file `source/blender/blenlib/BLI_cpp_type.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_cpp_type.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 821;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Run-time type descriptor (`CPPType`): one registered instance per
//! type, identified by `TypeId`, carrying size/alignment, capability
//! flags, and function pointers for generic construction, copying,
//! moving, relocation, filling, printing, equality and hashing over
//! raw buffers. Index-mask variants take `&[i64]` indices (the
//! `IndexMask` port is a separate file); compressed variants gather
//! into a gap-free destination. Registration/get live here; building a
//! descriptor for a concrete type is the `BLI_cpp_type_make` port.
//! Omissions: `base_type`/`generic_type` links (no Rust equivalent of
//! the C++ nested-type convention) and `to_static_type`'s callback
//! array (replaced by `TypeId` matching in `is`/`is_any`).

use std::any::TypeId;
use std::collections::HashMap;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CppTypeFlags(pub u64);
impl CppTypeFlags {
    pub const NONE: Self = Self(0);
    pub const HASHABLE: Self = Self(1 << 0);
    pub const PRINTABLE: Self = Self(1 << 1);
    pub const EQUALITY_COMPARABLE: Self = Self(1 << 2);
    pub const IDENTITY_DEFAULT_VALUE: Self = Self(1 << 3);
    pub const BASIC_TYPE: Self = Self(
        Self::HASHABLE.0 | Self::PRINTABLE.0 | Self::EQUALITY_COMPARABLE.0,
    );
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for CppTypeFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitAnd for CppTypeFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}

/// Raw-buffer operation signatures. All are `unsafe`: callers must pass
/// pointers valid for this type, suitably aligned, with the
/// initialisation state each operation implies (documented per method).
pub type UnaryFn = unsafe fn(*mut u8);
pub type UnaryNFn = unsafe fn(*mut u8, i64);
pub type UnaryIndicesFn = unsafe fn(*mut u8, &[i64]);
pub type BinaryFn = unsafe fn(*const u8, *mut u8);
pub type BinaryNFn = unsafe fn(*const u8, *mut u8, i64);
pub type BinaryIndicesFn = unsafe fn(*const u8, *mut u8, &[i64]);

#[derive(Debug)]
pub struct CppType {
    pub size: i64,
    pub alignment: i64,
    pub is_trivial: bool,
    pub is_trivially_destructible: bool,
    pub has_special_member_functions: bool,
    pub is_default_constructible: bool,
    pub is_copy_constructible: bool,
    pub is_move_constructible: bool,
    pub is_destructible: bool,
    pub is_copy_assignable: bool,
    pub is_move_assignable: bool,
    pub type_index: i32,
    pub flags: CppTypeFlags,
    type_id: TypeId,
    debug_name: String,
    pub default_construct_fn: Option<UnaryFn>,
    pub default_construct_n_fn: Option<UnaryNFn>,
    pub default_construct_indices_fn: Option<UnaryIndicesFn>,
    pub value_initialize_fn: Option<UnaryFn>,
    pub value_initialize_n_fn: Option<UnaryNFn>,
    pub value_initialize_indices_fn: Option<UnaryIndicesFn>,
    pub destruct_fn_ptr: Option<UnaryFn>,
    pub destruct_n_fn: Option<UnaryNFn>,
    pub destruct_indices_fn: Option<UnaryIndicesFn>,
    pub copy_assign_fn: Option<BinaryFn>,
    pub copy_assign_n_fn: Option<BinaryNFn>,
    pub copy_assign_indices_fn: Option<BinaryIndicesFn>,
    pub copy_assign_compressed_fn: Option<BinaryIndicesFn>,
    pub copy_construct_fn: Option<BinaryFn>,
    pub copy_construct_n_fn: Option<BinaryNFn>,
    pub copy_construct_indices_fn: Option<BinaryIndicesFn>,
    pub copy_construct_compressed_fn: Option<BinaryIndicesFn>,
    pub move_assign_fn: Option<BinaryFn>,
    pub move_assign_n_fn: Option<BinaryNFn>,
    pub move_assign_indices_fn: Option<BinaryIndicesFn>,
    pub move_construct_fn: Option<BinaryFn>,
    pub move_construct_n_fn: Option<BinaryNFn>,
    pub move_construct_indices_fn: Option<BinaryIndicesFn>,
    pub relocate_assign_fn: Option<BinaryFn>,
    pub relocate_assign_n_fn: Option<BinaryNFn>,
    pub relocate_assign_indices_fn: Option<BinaryIndicesFn>,
    pub relocate_construct_fn: Option<BinaryFn>,
    pub relocate_construct_n_fn: Option<BinaryNFn>,
    pub relocate_construct_indices_fn: Option<BinaryIndicesFn>,
    pub fill_assign_n_fn: Option<BinaryNFn>,
    pub fill_assign_indices_fn: Option<BinaryIndicesFn>,
    pub fill_construct_n_fn: Option<BinaryNFn>,
    pub fill_construct_indices_fn: Option<BinaryIndicesFn>,
    pub print_fn: Option<unsafe fn(*const u8, &mut String)>,
    pub is_equal_fn: Option<unsafe fn(*const u8, *const u8) -> bool>,
    pub hash_fn: Option<unsafe fn(*const u8) -> u64>,
    pub hash_unique_fn: Option<unsafe fn(*const u8, &mut Vec<u8>)>,
    pub default_value_ptr: *const u8,
}
// SAFETY: descriptors are immutable after registration; the only raw
// pointer is to a leaked, never-mutated default value.
unsafe impl Sync for CppType {}
unsafe impl Send for CppType {}

static TYPE_INDEX_COUNTER: AtomicI32 = AtomicI32::new(0);
pub fn next_type_index() -> i32 {
    TYPE_INDEX_COUNTER.fetch_add(1, Ordering::Relaxed)
}

fn registry() -> &'static Mutex<HashMap<TypeId, &'static CppType>> {
    static REGISTRY: std::sync::OnceLock<Mutex<HashMap<TypeId, &'static CppType>>> =
        std::sync::OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Register a descriptor (leaked to `'static`, as upstream's are).
/// Panics if the type was already registered.
pub fn register_cpp_type<T: 'static>(descriptor: CppType) -> &'static CppType {
    let leaked: &'static CppType = Box::leak(Box::new(descriptor));
    let mut map = registry().lock().expect("cpp type registry poisoned");
    assert!(
        map.insert(TypeId::of::<T>(), leaked).is_none(),
        "type registered twice: {}",
        leaked.name()
    );
    leaked
}
pub fn is_cpp_type_registered<T: 'static>() -> bool {
    registry().lock().expect("cpp type registry poisoned")
        .contains_key(&TypeId::of::<T>())
}

impl CppType {
    pub fn new<T: 'static>(debug_name: &str, flags: CppTypeFlags) -> Self {
        Self {
            size: core::mem::size_of::<T>() as i64,
            alignment: core::mem::align_of::<T>() as i64,
            is_trivial: false,
            is_trivially_destructible: !core::mem::needs_drop::<T>(),
            has_special_member_functions: false,
            is_default_constructible: false,
            is_copy_constructible: false,
            is_move_constructible: false,
            is_destructible: false,
            is_copy_assignable: false,
            is_move_assignable: false,
            type_index: next_type_index(),
            flags,
            type_id: TypeId::of::<T>(),
            debug_name: debug_name.to_string(),
            default_construct_fn: None,
            default_construct_n_fn: None,
            default_construct_indices_fn: None,
            value_initialize_fn: None,
            value_initialize_n_fn: None,
            value_initialize_indices_fn: None,
            destruct_fn_ptr: None,
            destruct_n_fn: None,
            destruct_indices_fn: None,
            copy_assign_fn: None,
            copy_assign_n_fn: None,
            copy_assign_indices_fn: None,
            copy_assign_compressed_fn: None,
            copy_construct_fn: None,
            copy_construct_n_fn: None,
            copy_construct_indices_fn: None,
            copy_construct_compressed_fn: None,
            move_assign_fn: None,
            move_assign_n_fn: None,
            move_assign_indices_fn: None,
            move_construct_fn: None,
            move_construct_n_fn: None,
            move_construct_indices_fn: None,
            relocate_assign_fn: None,
            relocate_assign_n_fn: None,
            relocate_assign_indices_fn: None,
            relocate_construct_fn: None,
            relocate_construct_n_fn: None,
            relocate_construct_indices_fn: None,
            fill_assign_n_fn: None,
            fill_assign_indices_fn: None,
            fill_construct_n_fn: None,
            fill_construct_indices_fn: None,
            print_fn: None,
            is_equal_fn: None,
            hash_fn: None,
            hash_unique_fn: None,
            default_value_ptr: core::ptr::null(),
        }
    }

    /// `CPPType::get<T>()`: panics if `T` was not registered.
    pub fn get<T: 'static>() -> &'static CppType {
        registry().lock().expect("cpp type registry poisoned")
            .get(&TypeId::of::<T>())
            .copied()
            .expect("cpp type not registered")
    }
    /// `CPPType::get_pre_register<T>()`.
    pub fn get_pre_register<T: 'static>() -> Option<&'static CppType> {
        registry().lock().expect("cpp type registry poisoned")
            .get(&TypeId::of::<T>())
            .copied()
    }

    pub fn name(&self) -> &str { &self.debug_name }
    pub fn is_printable(&self) -> bool { self.print_fn.is_some() }
    pub fn is_equality_comparable(&self) -> bool { self.is_equal_fn.is_some() }
    pub fn is_hashable(&self) -> bool { self.hash_fn.is_some() }
    pub fn pointer_has_valid_alignment(&self, ptr: *const u8) -> bool {
        (ptr as usize) & (self.alignment as usize - 1) == 0
    }
    pub fn pointer_can_point_to_instance(&self, ptr: *const u8) -> bool {
        !ptr.is_null() && self.pointer_has_valid_alignment(ptr)
    }
    pub fn can_exist_in_buffer(&self, buffer_size: i64, buffer_alignment: i64) -> bool {
        self.size <= buffer_size && self.alignment <= buffer_alignment
    }
    pub fn is<T: 'static>(&self) -> bool { self.type_id == TypeId::of::<T>() }
    pub fn is_any(&self, candidates: &[TypeId]) -> bool {
        candidates.contains(&self.type_id)
    }
    /// Hash of the descriptor itself (upstream `CPPType::hash()`).
    pub fn hash(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.type_id.hash(&mut hasher);
        hasher.finish()
    }
    pub fn default_value(&self) -> *const u8 { self.default_value_ptr }
    pub fn destruct_fn(&self) -> Option<UnaryFn> { self.destruct_fn_ptr }

    /// # Safety
    /// `ptr` must be valid, aligned storage for one value of this type
    /// in the state the named operation expects (uninitialised for
    /// construct/fill-construct, initialised for assign/destruct).
    pub unsafe fn default_construct(&self, ptr: *mut u8) {
        // SAFETY: forwarded caller contract.
        unsafe { (self.default_construct_fn.expect("not default constructible"))(ptr) }
    }
    /// # Safety
    /// See `default_construct`; storage for `n` values.
    pub unsafe fn default_construct_n(&self, ptr: *mut u8, n: i64) {
        // SAFETY: forwarded caller contract.
        unsafe { (self.default_construct_n_fn.expect("not default constructible"))(ptr, n) }
    }
    /// # Safety
    /// See `default_construct`; indices within the array.
    pub unsafe fn default_construct_indices(&self, ptr: *mut u8, indices: &[i64]) {
        // SAFETY: forwarded caller contract.
        unsafe {
            (self.default_construct_indices_fn.expect("not default constructible"))(ptr, indices)
        }
    }
    /// # Safety
    /// See `default_construct`.
    pub unsafe fn value_initialize(&self, ptr: *mut u8) {
        // SAFETY: forwarded caller contract.
        unsafe { (self.value_initialize_fn.expect("not default constructible"))(ptr) }
    }
    /// # Safety
    /// See `default_construct`.
    pub unsafe fn value_initialize_n(&self, ptr: *mut u8, n: i64) {
        // SAFETY: forwarded caller contract.
        unsafe { (self.value_initialize_n_fn.expect("not default constructible"))(ptr, n) }
    }
    /// # Safety
    /// See `default_construct`.
    pub unsafe fn value_initialize_indices(&self, ptr: *mut u8, indices: &[i64]) {
        // SAFETY: forwarded caller contract.
        unsafe {
            (self.value_initialize_indices_fn.expect("not default constructible"))(ptr, indices)
        }
    }
    /// # Safety
    /// `ptr` must hold a live value; it is uninitialised afterwards.
    pub unsafe fn destruct(&self, ptr: *mut u8) {
        // SAFETY: forwarded caller contract.
        unsafe { (self.destruct_fn_ptr.expect("not destructible"))(ptr) }
    }
    /// # Safety
    /// See `destruct`; `n` live values.
    pub unsafe fn destruct_n(&self, ptr: *mut u8, n: i64) {
        // SAFETY: forwarded caller contract.
        unsafe { (self.destruct_n_fn.expect("not destructible"))(ptr, n) }
    }
    /// # Safety
    /// See `destruct`; indices of live values.
    pub unsafe fn destruct_indices(&self, ptr: *mut u8, indices: &[i64]) {
        // SAFETY: forwarded caller contract.
        unsafe { (self.destruct_indices_fn.expect("not destructible"))(ptr, indices) }
    }
}

macro_rules! binary_methods {
    ($($name:ident, $field:ident, $what:literal);* $(;)?) => {
        impl CppType {
            $(
                /// # Safety
                /// `src`/`dst` valid and aligned for this type, in the
                /// initialisation state the operation name implies.
                pub unsafe fn $name(&self, src: *const u8, dst: *mut u8) {
                    // SAFETY: forwarded caller contract.
                    unsafe { (self.$field.expect($what))(src, dst) }
                }
            )*
        }
    };
}
binary_methods!(
    copy_assign, copy_assign_fn, "not copy assignable";
    copy_construct, copy_construct_fn, "not copy constructible";
    move_assign, move_assign_fn, "not move assignable";
    move_construct, move_construct_fn, "not move constructible";
    relocate_assign, relocate_assign_fn, "not relocatable";
    relocate_construct, relocate_construct_fn, "not relocatable"
);
macro_rules! binary_n_methods {
    ($($name:ident, $field:ident, $what:literal);* $(;)?) => {
        impl CppType {
            $(
                /// # Safety
                /// See the single-value form; storage for `n` values.
                pub unsafe fn $name(&self, src: *const u8, dst: *mut u8, n: i64) {
                    // SAFETY: forwarded caller contract.
                    unsafe { (self.$field.expect($what))(src, dst, n) }
                }
            )*
        }
    };
}
binary_n_methods!(
    copy_assign_n, copy_assign_n_fn, "not copy assignable";
    copy_construct_n, copy_construct_n_fn, "not copy constructible";
    move_assign_n, move_assign_n_fn, "not move assignable";
    move_construct_n, move_construct_n_fn, "not move constructible";
    relocate_assign_n, relocate_assign_n_fn, "not relocatable";
    relocate_construct_n, relocate_construct_n_fn, "not relocatable";
    fill_assign_n, fill_assign_n_fn, "not copy assignable";
    fill_construct_n, fill_construct_n_fn, "not copy constructible"
);
macro_rules! binary_indices_methods {
    ($($name:ident, $field:ident, $what:literal);* $(;)?) => {
        impl CppType {
            $(
                /// # Safety
                /// See the single-value form; indices in range.
                pub unsafe fn $name(&self, src: *const u8, dst: *mut u8, indices: &[i64]) {
                    // SAFETY: forwarded caller contract.
                    unsafe { (self.$field.expect($what))(src, dst, indices) }
                }
            )*
        }
    };
}
binary_indices_methods!(
    copy_assign_indices, copy_assign_indices_fn, "not copy assignable";
    copy_assign_compressed, copy_assign_compressed_fn, "not copy assignable";
    copy_construct_indices, copy_construct_indices_fn, "not copy constructible";
    copy_construct_compressed, copy_construct_compressed_fn, "not copy constructible";
    move_assign_indices, move_assign_indices_fn, "not move assignable";
    move_construct_indices, move_construct_indices_fn, "not move constructible";
    relocate_assign_indices, relocate_assign_indices_fn, "not relocatable";
    relocate_construct_indices, relocate_construct_indices_fn, "not relocatable";
    fill_assign_indices, fill_assign_indices_fn, "not copy assignable";
    fill_construct_indices, fill_construct_indices_fn, "not copy constructible"
);

impl CppType {
    /// # Safety
    /// `value` must point to a live value of this type.
    pub unsafe fn print(&self, value: *const u8, out: &mut String) {
        debug_assert!(self.pointer_can_point_to_instance(value));
        // SAFETY: forwarded caller contract.
        unsafe { (self.print_fn.expect("not printable"))(value, out) }
    }
    /// # Safety
    /// Both pointers must hold live values of this type.
    pub unsafe fn is_equal(&self, a: *const u8, b: *const u8) -> bool {
        // SAFETY: forwarded caller contract.
        unsafe { (self.is_equal_fn.expect("not equality comparable"))(a, b) }
    }
    /// # Safety
    /// See `is_equal`.
    pub unsafe fn is_equal_or_false(&self, a: *const u8, b: *const u8) -> bool {
        // SAFETY: forwarded caller contract.
        unsafe { self.is_equality_comparable() && self.is_equal(a, b) }
    }
    /// # Safety
    /// `value` must point to a live value of this type.
    pub unsafe fn hash_value(&self, value: *const u8) -> u64 {
        // SAFETY: forwarded caller contract.
        unsafe { (self.hash_fn.expect("not hashable"))(value) }
    }
    /// # Safety
    /// See `hash_value`.
    pub unsafe fn hash_or_fallback(&self, value: *const u8, fallback: u64) -> u64 {
        // SAFETY: forwarded caller contract.
        unsafe { if self.is_hashable() { self.hash_value(value) } else { fallback } }
    }
    /// # Safety
    /// See `hash_value`.
    pub unsafe fn hash_unique(&self, value: *const u8, hash: &mut Vec<u8>) {
        // SAFETY: forwarded caller contract.
        unsafe { (self.hash_unique_fn.expect("not hashable"))(value, hash) }
    }
}

impl PartialEq for CppType {
    fn eq(&self, other: &Self) -> bool { core::ptr::eq(self, other) }
}
impl Eq for CppType {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn register_and_get() {
        // Unique local type so parallel tests cannot collide.
        #[derive(Debug)]
        struct Widget;
        let ty = register_cpp_type::<Widget>(
            CppType::new::<Widget>("Widget", CppTypeFlags::BASIC_TYPE),
        );
        assert!(is_cpp_type_registered::<Widget>());
        assert!(core::ptr::eq(CppType::get::<Widget>(), ty));
        assert!(ty.is::<Widget>());
        assert!(!ty.is::<i32>());
        assert_eq!(ty.name(), "Widget");
        assert!(ty.can_exist_in_buffer(64, 64));
    }
}
