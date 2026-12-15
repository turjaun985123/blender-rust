//! Rust port of upstream Blender file `source/blender/blenlib/BLI_cpp_type_make.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_cpp_type_make.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 514;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Building a run-time type descriptor for a concrete type: the
//! per-operation callbacks (`cpp_type_util::*_cb` upstream) plus
//! `make_cpp_type`, which fills size/alignment/capability fields and
//! installs callbacks according to the requested flags.
//! Deviations: Rust has no copy/move distinction for `Clone` types, so
//! copy and move callbacks both clone (move then drops the source for
//! relocate); triviality is approximated by `needs_drop`. The
//! descriptor type is defined here so the file is self-contained; it
//! mirrors the `BLI_cpp_type` port's fields for later unification.

use std::any::TypeId;
use std::fmt::Debug;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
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

pub type UnaryFn = unsafe fn(*mut u8);
pub type UnaryNFn = unsafe fn(*mut u8, i64);
pub type UnaryIndicesFn = unsafe fn(*mut u8, &[i64]);
pub type BinaryFn = unsafe fn(*const u8, *mut u8);
pub type BinaryNFn = unsafe fn(*const u8, *mut u8, i64);
pub type BinaryIndicesFn = unsafe fn(*const u8, *mut u8, &[i64]);

pub fn pointer_has_valid_alignment<T>(ptr: *const u8) -> bool {
    (ptr as usize) % core::mem::align_of::<T>() == 0
}
pub fn pointer_can_point_to_instance<T>(ptr: *const u8) -> bool {
    !ptr.is_null() && pointer_has_valid_alignment::<T>(ptr)
}

// Callback contract (all): pointers are valid/aligned for `T`, with
// the initialisation state the operation name implies; indices are
// in range; `src != dst` for construct/relocate forms.

/// # Safety
/// See module callback contract.
pub unsafe fn default_construct_cb<T: Default>(ptr: *mut u8) {
    debug_assert!(pointer_can_point_to_instance::<T>(ptr));
    // SAFETY: uninitialised aligned storage per contract.
    unsafe { ptr.cast::<T>().write(T::default()) }
}
/// # Safety
/// See module callback contract.
pub unsafe fn default_construct_indices_cb<T: Default>(ptr: *mut u8, indices: &[i64]) {
    // SAFETY: each indexed slot is uninitialised storage per contract.
    unsafe {
        for &i in indices {
            ptr.cast::<T>().offset(i as isize).write(T::default());
        }
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn default_construct_n_cb<T: Default>(ptr: *mut u8, n: i64) {
    // SAFETY: `n` uninitialised slots per contract.
    unsafe {
        for i in 0..n {
            ptr.cast::<T>().offset(i as isize).write(T::default());
        }
    }
}
/// Value-initialisation equals default construction in Rust.
/// # Safety
/// See module callback contract.
pub unsafe fn value_initialize_cb<T: Default>(ptr: *mut u8) {
    // SAFETY: forwarded contract.
    unsafe { default_construct_cb::<T>(ptr) }
}
/// # Safety
/// See module callback contract.
pub unsafe fn value_initialize_n_cb<T: Default>(ptr: *mut u8, n: i64) {
    // SAFETY: forwarded contract.
    unsafe { default_construct_n_cb::<T>(ptr, n) }
}
/// # Safety
/// See module callback contract.
pub unsafe fn value_initialize_indices_cb<T: Default>(ptr: *mut u8, indices: &[i64]) {
    // SAFETY: forwarded contract.
    unsafe { default_construct_indices_cb::<T>(ptr, indices) }
}
/// # Safety
/// See module callback contract.
pub unsafe fn destruct_cb<T>(ptr: *mut u8) {
    debug_assert!(pointer_can_point_to_instance::<T>(ptr));
    // SAFETY: live value per contract; uninitialised afterwards.
    unsafe { ptr.cast::<T>().drop_in_place() }
}
/// # Safety
/// See module callback contract.
pub unsafe fn destruct_indices_cb<T>(ptr: *mut u8, indices: &[i64]) {
    if !core::mem::needs_drop::<T>() {
        return;
    }
    // SAFETY: indexed slots hold live values per contract.
    unsafe {
        for &i in indices {
            ptr.cast::<T>().offset(i as isize).drop_in_place();
        }
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn destruct_n_cb<T>(ptr: *mut u8, n: i64) {
    // SAFETY: `n` live values per contract.
    unsafe {
        for i in 0..n {
            ptr.cast::<T>().offset(i as isize).drop_in_place();
        }
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn copy_assign_cb<T: Clone>(src: *const u8, dst: *mut u8) {
    // SAFETY: both live values per contract.
    unsafe { *dst.cast::<T>() = (*src.cast::<T>()).clone() }
}
/// # Safety
/// See module callback contract.
pub unsafe fn copy_assign_indices_cb<T: Clone>(src: *const u8, dst: *mut u8, indices: &[i64]) {
    // SAFETY: indexed slots live on both sides per contract.
    unsafe {
        for &i in indices {
            *dst.cast::<T>().offset(i as isize) =
                (*src.cast::<T>().offset(i as isize)).clone();
        }
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn copy_assign_n_cb<T: Clone>(src: *const u8, dst: *mut u8, n: i64) {
    // SAFETY: `n` live values on both sides per contract.
    unsafe {
        for i in 0..n {
            *dst.cast::<T>().offset(i as isize) =
                (*src.cast::<T>().offset(i as isize)).clone();
        }
    }
}
/// Gather: `dst[pos] = src[indices[pos]]`.
/// # Safety
/// See module callback contract.
pub unsafe fn copy_assign_compressed_cb<T: Clone>(src: *const u8, dst: *mut u8, indices: &[i64]) {
    // SAFETY: destination slots live, source indices live, per contract.
    unsafe {
        for (pos, &i) in indices.iter().enumerate() {
            *dst.cast::<T>().add(pos) = (*src.cast::<T>().offset(i as isize)).clone();
        }
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn copy_construct_cb<T: Clone>(src: *const u8, dst: *mut u8) {
    // SAFETY: source live, destination uninitialised, per contract.
    unsafe { dst.cast::<T>().write((*src.cast::<T>()).clone()) }
}
/// # Safety
/// See module callback contract.
pub unsafe fn copy_construct_indices_cb<T: Clone>(src: *const u8, dst: *mut u8, indices: &[i64]) {
    // SAFETY: source slots live, destination slots uninitialised.
    unsafe {
        for &i in indices {
            dst.cast::<T>().offset(i as isize)
                .write((*src.cast::<T>().offset(i as isize)).clone());
        }
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn copy_construct_n_cb<T: Clone>(src: *const u8, dst: *mut u8, n: i64) {
    // SAFETY: `n` live sources, uninitialised destinations.
    unsafe {
        for i in 0..n {
            dst.cast::<T>().offset(i as isize)
                .write((*src.cast::<T>().offset(i as isize)).clone());
        }
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn copy_construct_compressed_cb<T: Clone>(src: *const u8, dst: *mut u8, indices: &[i64]) {
    // SAFETY: gap-free uninitialised destination per contract.
    unsafe {
        for (pos, &i) in indices.iter().enumerate() {
            dst.cast::<T>().add(pos)
                .write((*src.cast::<T>().offset(i as isize)).clone());
        }
    }
}
/// Move-assign: clone over the destination (Rust moves are bitwise;
/// the source stays live, matching C++ moved-from validity).
/// # Safety
/// See module callback contract.
pub unsafe fn move_assign_cb<T: Clone>(src: *const u8, dst: *mut u8) {
    // SAFETY: forwarded contract.
    unsafe { copy_assign_cb::<T>(src, dst) }
}
/// # Safety
/// See module callback contract.
pub unsafe fn move_assign_indices_cb<T: Clone>(src: *const u8, dst: *mut u8, indices: &[i64]) {
    // SAFETY: forwarded contract.
    unsafe { copy_assign_indices_cb::<T>(src, dst, indices) }
}
/// # Safety
/// See module callback contract.
pub unsafe fn move_assign_n_cb<T: Clone>(src: *const u8, dst: *mut u8, n: i64) {
    // SAFETY: forwarded contract.
    unsafe { copy_assign_n_cb::<T>(src, dst, n) }
}
/// # Safety
/// See module callback contract.
pub unsafe fn move_construct_cb<T: Clone>(src: *const u8, dst: *mut u8) {
    // SAFETY: forwarded contract.
    unsafe { copy_construct_cb::<T>(src, dst) }
}
/// # Safety
/// See module callback contract.
pub unsafe fn move_construct_indices_cb<T: Clone>(src: *const u8, dst: *mut u8, indices: &[i64]) {
    // SAFETY: forwarded contract.
    unsafe { copy_construct_indices_cb::<T>(src, dst, indices) }
}
/// # Safety
/// See module callback contract.
pub unsafe fn move_construct_n_cb<T: Clone>(src: *const u8, dst: *mut u8, n: i64) {
    // SAFETY: forwarded contract.
    unsafe { copy_construct_n_cb::<T>(src, dst, n) }
}
/// Relocate-assign: move over destination, then destroy source.
/// # Safety
/// See module callback contract.
pub unsafe fn relocate_assign_cb<T: Clone>(src: *const u8, dst: *mut u8) {
    // SAFETY: both live, distinct, per contract.
    unsafe {
        copy_assign_cb::<T>(src, dst);
        destruct_cb::<T>(src as *mut u8);
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn relocate_assign_indices_cb<T: Clone>(src: *const u8, dst: *mut u8, indices: &[i64]) {
    // SAFETY: indexed slots live on both sides per contract.
    unsafe {
        copy_assign_indices_cb::<T>(src, dst, indices);
        destruct_indices_cb::<T>(src as *mut u8, indices);
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn relocate_assign_n_cb<T: Clone>(src: *const u8, dst: *mut u8, n: i64) {
    // SAFETY: `n` live values on both sides per contract.
    unsafe {
        copy_assign_n_cb::<T>(src, dst, n);
        destruct_n_cb::<T>(src as *mut u8, n);
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn relocate_construct_cb<T: Clone>(src: *const u8, dst: *mut u8) {
    // SAFETY: source live, destination uninitialised, per contract.
    unsafe {
        copy_construct_cb::<T>(src, dst);
        destruct_cb::<T>(src as *mut u8);
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn relocate_construct_indices_cb<T: Clone>(src: *const u8, dst: *mut u8, indices: &[i64]) {
    // SAFETY: indexed sources live, destinations uninitialised.
    unsafe {
        copy_construct_indices_cb::<T>(src, dst, indices);
        destruct_indices_cb::<T>(src as *mut u8, indices);
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn relocate_construct_n_cb<T: Clone>(src: *const u8, dst: *mut u8, n: i64) {
    // SAFETY: `n` live sources, uninitialised destinations.
    unsafe {
        copy_construct_n_cb::<T>(src, dst, n);
        destruct_n_cb::<T>(src as *mut u8, n);
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn fill_assign_indices_cb<T: Clone>(value: *const u8, dst: *mut u8, indices: &[i64]) {
    // SAFETY: value live, indexed destination slots live.
    unsafe {
        for &i in indices {
            *dst.cast::<T>().offset(i as isize) = (*value.cast::<T>()).clone();
        }
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn fill_assign_n_cb<T: Clone>(value: *const u8, dst: *mut u8, n: i64) {
    // SAFETY: value live, `n` live destination slots.
    unsafe {
        for i in 0..n {
            *dst.cast::<T>().offset(i as isize) = (*value.cast::<T>()).clone();
        }
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn fill_construct_n_cb<T: Clone>(value: *const u8, dst: *mut u8, n: i64) {
    // SAFETY: value live, `n` uninitialised destination slots.
    unsafe {
        for i in 0..n {
            dst.cast::<T>().offset(i as isize).write((*value.cast::<T>()).clone());
        }
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn fill_construct_indices_cb<T: Clone>(value: *const u8, dst: *mut u8, indices: &[i64]) {
    // SAFETY: value live, indexed destination slots uninitialised.
    unsafe {
        for &i in indices {
            dst.cast::<T>().offset(i as isize).write((*value.cast::<T>()).clone());
        }
    }
}
/// # Safety
/// See module callback contract.
pub unsafe fn print_cb<T: Debug>(value: *const u8, out: &mut String) {
    use core::fmt::Write as _;
    // SAFETY: live value per contract.
    let _ = write!(out, "{:?}", unsafe { &*value.cast::<T>() });
}
/// # Safety
/// See module callback contract.
pub unsafe fn is_equal_cb<T: PartialEq>(a: *const u8, b: *const u8) -> bool {
    // SAFETY: live values per contract.
    unsafe { *a.cast::<T>() == *b.cast::<T>() }
}
/// # Safety
/// See module callback contract.
pub unsafe fn hash_cb<T: Hash>(value: *const u8) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    // SAFETY: live value per contract.
    unsafe { (*value.cast::<T>()).hash(&mut hasher) };
    hasher.finish()
}
/// # Safety
/// See module callback contract.
pub unsafe fn hash_unique_cb<T: Hash>(value: *const u8, hash: &mut Vec<u8>) {
    // SAFETY: live value per contract; appends its hash bytes.
    let h = unsafe { hash_cb::<T>(value) };
    hash.extend_from_slice(&h.to_le_bytes());
}

static TYPE_INDEX_COUNTER: std::sync::atomic::AtomicI32 =
    std::sync::atomic::AtomicI32::new(0);

/// Descriptor produced by `make_cpp_type` (field mirror of `CppType`).
#[derive(Debug)]
pub struct CppTypeDescriptor {
    pub size: i64,
    pub alignment: i64,
    pub is_trivially_destructible: bool,
    pub type_index: i32,
    pub flags: CppTypeFlags,
    pub type_id: TypeId,
    pub debug_name: String,
    pub default_construct: UnaryFn,
    pub default_construct_n: UnaryNFn,
    pub default_construct_indices: UnaryIndicesFn,
    pub destruct: UnaryFn,
    pub destruct_n: UnaryNFn,
    pub destruct_indices: UnaryIndicesFn,
    pub copy_assign: BinaryFn,
    pub copy_assign_n: BinaryNFn,
    pub copy_assign_indices: BinaryIndicesFn,
    pub copy_assign_compressed: BinaryIndicesFn,
    pub copy_construct: BinaryFn,
    pub copy_construct_n: BinaryNFn,
    pub copy_construct_indices: BinaryIndicesFn,
    pub copy_construct_compressed: BinaryIndicesFn,
    pub move_assign: BinaryFn,
    pub move_assign_n: BinaryNFn,
    pub move_assign_indices: BinaryIndicesFn,
    pub move_construct: BinaryFn,
    pub move_construct_n: BinaryNFn,
    pub move_construct_indices: BinaryIndicesFn,
    pub relocate_assign: BinaryFn,
    pub relocate_assign_n: BinaryNFn,
    pub relocate_assign_indices: BinaryIndicesFn,
    pub relocate_construct: BinaryFn,
    pub relocate_construct_n: BinaryNFn,
    pub relocate_construct_indices: BinaryIndicesFn,
    pub fill_assign_n: BinaryNFn,
    pub fill_assign_indices: BinaryIndicesFn,
    pub fill_construct_n: BinaryNFn,
    pub fill_construct_indices: BinaryIndicesFn,
    pub print: Option<unsafe fn(*const u8, &mut String)>,
    pub is_equal: Option<unsafe fn(*const u8, *const u8) -> bool>,
    pub hash: Option<unsafe fn(*const u8) -> u64>,
    pub hash_unique: Option<unsafe fn(*const u8, &mut Vec<u8>)>,
    pub default_value: *const u8,
}
// SAFETY: immutable after construction; default value is leaked.
unsafe impl Sync for CppTypeDescriptor {}
unsafe impl Send for CppTypeDescriptor {}

/// Build the descriptor for `T` (upstream `CPPType` constructor).
/// `identity` supplies the default value when
/// `IDENTITY_DEFAULT_VALUE` is set (upstream `T::identity()`).
pub fn make_cpp_type<T>(debug_name: &str, flags: CppTypeFlags, identity: Option<fn() -> T>)
    -> CppTypeDescriptor
where
    T: Default + Clone + Debug + PartialEq + Hash + 'static,
{
    let default_value: &'static T = Box::leak(Box::new(match identity {
        Some(f) if flags.contains(CppTypeFlags::IDENTITY_DEFAULT_VALUE) => f(),
        _ => T::default(),
    }));
    CppTypeDescriptor {
        size: core::mem::size_of::<T>() as i64,
        alignment: core::mem::align_of::<T>() as i64,
        is_trivially_destructible: !core::mem::needs_drop::<T>(),
        type_index: TYPE_INDEX_COUNTER
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        flags,
        type_id: TypeId::of::<T>(),
        debug_name: debug_name.to_string(),
        default_construct: default_construct_cb::<T>,
        default_construct_n: default_construct_n_cb::<T>,
        default_construct_indices: default_construct_indices_cb::<T>,
        destruct: destruct_cb::<T>,
        destruct_n: destruct_n_cb::<T>,
        destruct_indices: destruct_indices_cb::<T>,
        copy_assign: copy_assign_cb::<T>,
        copy_assign_n: copy_assign_n_cb::<T>,
        copy_assign_indices: copy_assign_indices_cb::<T>,
        copy_assign_compressed: copy_assign_compressed_cb::<T>,
        copy_construct: copy_construct_cb::<T>,
        copy_construct_n: copy_construct_n_cb::<T>,
        copy_construct_indices: copy_construct_indices_cb::<T>,
        copy_construct_compressed: copy_construct_compressed_cb::<T>,
        move_assign: move_assign_cb::<T>,
        move_assign_n: move_assign_n_cb::<T>,
        move_assign_indices: move_assign_indices_cb::<T>,
        move_construct: move_construct_cb::<T>,
        move_construct_n: move_construct_n_cb::<T>,
        move_construct_indices: move_construct_indices_cb::<T>,
        relocate_assign: relocate_assign_cb::<T>,
        relocate_assign_n: relocate_assign_n_cb::<T>,
        relocate_assign_indices: relocate_assign_indices_cb::<T>,
        relocate_construct: relocate_construct_cb::<T>,
        relocate_construct_n: relocate_construct_n_cb::<T>,
        relocate_construct_indices: relocate_construct_indices_cb::<T>,
        fill_assign_n: fill_assign_n_cb::<T>,
        fill_assign_indices: fill_assign_indices_cb::<T>,
        fill_construct_n: fill_construct_n_cb::<T>,
        fill_construct_indices: fill_construct_indices_cb::<T>,
        print: flags.contains(CppTypeFlags::PRINTABLE).then_some(print_cb::<T> as _),
        is_equal: flags.contains(CppTypeFlags::EQUALITY_COMPARABLE)
            .then_some(is_equal_cb::<T> as _),
        hash: flags.contains(CppTypeFlags::HASHABLE).then_some(hash_cb::<T> as _),
        hash_unique: flags.contains(CppTypeFlags::HASHABLE)
            .then_some(hash_unique_cb::<T> as _),
        default_value: default_value as *const T as *const u8,
    }
}

/// `BLI_CPP_TYPE_REGISTER(TYPE, FLAGS)` as an expression producing the
/// descriptor with the type name stringified.
#[macro_export]
macro_rules! bli_cpp_type_register {
    ($t:ty, $flags:expr) => {
        $crate::make_cpp_type::<$t>(stringify!($t), $flags, None)
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor_round_trip() {
        let desc = make_cpp_type::<String>("String", CppTypeFlags::BASIC_TYPE, None);
        assert_eq!(desc.size, core::mem::size_of::<String>() as i64);
        let mut buf = vec![0u8; desc.size as usize * 2];
        // SAFETY: buf holds two uninitialised String slots.
        unsafe {
            (desc.default_construct_n)(buf.as_mut_ptr(), 2);
            let slots = buf.as_mut_ptr().cast::<String>();
            *slots = "hello".to_string();
            (desc.copy_assign)(slots.cast::<u8>(), slots.add(1).cast::<u8>());
            assert_eq!(&*slots.add(1), "hello");
            let mut out = String::new();
            (desc.print.unwrap())(slots.cast::<u8>(), &mut out);
            assert!(out.contains("hello"));
            assert!((desc.is_equal.unwrap())(
                slots.cast::<u8>(), slots.add(1).cast::<u8>()));
            (desc.destruct_n)(buf.as_mut_ptr(), 2);
        }
    }
}
