//! Rust port of `source/blender/blenlib/BLI_generic_virtual_array.hh`
//! (commit 7d892b4e). `blender::GVArray`/`GVMutableArray`: type-erased
//! virtual arrays (span-backed, single-value, or computed per index) where
//! the element type is known only at runtime via `CPPType`. Here the runtime
//! type is described by `TypeInfo` (name, size, alignment, `TypeId`) and
//! elements travel as byte chunks; typed accessors reinterpret via
//! `bytemuck`-free `read_unaligned` for `Copy` types.
//! Omitted: `CPPType` integration, `VArray<T>` interop templates
//! (`GVArrayImpl_For_VArray` etc.), `AnyDerived` small-buffer impl storage
//! (boxed instead), implicit-sharing ownership.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_generic_virtual_array.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 988;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::any::TypeId;
use std::ops::Range;
use std::sync::Arc;

/// Runtime element-type descriptor (stand-in for `blender::CPPType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeInfo {
    pub name: &'static str,
    pub size: usize,
    pub alignment: usize,
    pub type_id: Option<TypeId>,
}
impl TypeInfo {
    pub fn of<T: 'static>(name: &'static str) -> Self {
        Self { name, size: std::mem::size_of::<T>(),
               alignment: std::mem::align_of::<T>(), type_id: Some(TypeId::of::<T>()) }
    }
    pub fn bytes(name: &'static str, size: usize) -> Self {
        Self { name, size, alignment: 1, type_id: None }
    }
}

/// `blender::CommonVArrayInfo` classification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommonVArrayInfo {
    Span,
    Single,
    Other,
}

enum Backing {
    Span { data: Arc<[u8]> },
    Single { value: Arc<[u8]> },
    Func(Arc<dyn Fn(usize, &mut [u8]) + Send + Sync>),
    Mutable { data: Arc<std::sync::Mutex<Vec<u8>>> },
}

/// Shared core of `GVArrayCommon`.
pub struct GVArrayCommon {
    ty: TypeInfo,
    size: usize,
    backing: Backing,
}

/// `blender::GVArray`.
pub struct GVArray {
    common: GVArrayCommon,
}
/// `blender::GVMutableArray`.
pub struct GVMutableArray {
    common: GVArrayCommon,
}

impl GVArrayCommon {
    pub fn type_info(&self) -> TypeInfo { self.ty }
    pub fn size(&self) -> usize { self.size }
    pub fn is_empty(&self) -> bool { self.size == 0 }
    pub fn index_range(&self) -> Range<usize> { 0..self.size }
    pub fn is_span(&self) -> bool { matches!(self.backing, Backing::Span { .. } | Backing::Mutable { .. }) }
    pub fn is_single(&self) -> bool { matches!(self.backing, Backing::Single { .. }) }
    pub fn common_info(&self) -> CommonVArrayInfo {
        match self.backing {
            Backing::Span { .. } | Backing::Mutable { .. } => CommonVArrayInfo::Span,
            Backing::Single { .. } => CommonVArrayInfo::Single,
            Backing::Func(_) => CommonVArrayInfo::Other,
        }
    }
    /// `GVArrayCommon::get(index, r_value)` (byte form).
    pub fn get_bytes(&self, index: usize, out: &mut [u8]) {
        assert!(index < self.size);
        assert_eq!(out.len(), self.ty.size);
        match &self.backing {
            Backing::Span { data } => {
                out.copy_from_slice(&data[index * self.ty.size..(index + 1) * self.ty.size]);
            }
            Backing::Single { value } => out.copy_from_slice(value),
            Backing::Func(f) => f(index, out),
            Backing::Mutable { data } => {
                let data = data.lock().expect("mutex");
                out.copy_from_slice(&data[index * self.ty.size..(index + 1) * self.ty.size]);
            }
        }
    }
    /// Typed `GVArrayCommon::get<T>(index)`.
    pub fn get<T: Copy + 'static>(&self, index: usize) -> T {
        assert_eq!(self.ty.type_id, Some(TypeId::of::<T>()));
        let mut buf = vec![0u8; self.ty.size];
        self.get_bytes(index, &mut buf);
        // SAFETY: buf holds a valid T written by the backing store and has
        // exactly size_of::<T>() bytes; read_unaligned handles alignment.
        unsafe { std::ptr::read_unaligned(buf.as_ptr().cast::<T>()) }
    }
    /// `GVArrayCommon::materialize(dst)`.
    pub fn materialize(&self, dst: &mut [u8]) {
        assert_eq!(dst.len(), self.size * self.ty.size);
        match &self.backing {
            Backing::Span { data } => dst.copy_from_slice(data),
            Backing::Mutable { data } => {
                dst.copy_from_slice(&data.lock().expect("mutex"));
            }
            Backing::Single { value } => {
                for chunk in dst.chunks_exact_mut(self.ty.size.max(1)) {
                    chunk.copy_from_slice(value);
                }
            }
            Backing::Func(_) => {
                for i in 0..self.size {
                    let (lo, hi) = (i * self.ty.size, (i + 1) * self.ty.size);
                    self.get_bytes(i, &mut dst[lo..hi]);
                }
            }
        }
    }
    /// `materialize(mask, dst)`: masked elements at their own indices.
    pub fn materialize_masked(&self, mask: &[i32], dst: &mut [u8]) {
        for &i in mask {
            let i = i as usize;
            self.get_bytes(i, &mut dst[i * self.ty.size..(i + 1) * self.ty.size]);
        }
    }
    /// `materialize_compressed(mask, dst)`: masked elements packed.
    pub fn materialize_compressed(&self, mask: &[i32], dst: &mut [u8]) {
        assert_eq!(dst.len(), mask.len() * self.ty.size);
        for (pos, &i) in mask.iter().enumerate() {
            self.get_bytes(i as usize,
                           &mut dst[pos * self.ty.size..(pos + 1) * self.ty.size]);
        }
    }
    pub fn materialize_to_vec(&self) -> Vec<u8> {
        let mut v = vec![0u8; self.size * self.ty.size];
        self.materialize(&mut v);
        v
    }
    /// Internal span bytes when span-backed (`get_internal_span`).
    pub fn internal_span_bytes(&self) -> Option<Vec<u8>> {
        match &self.backing {
            Backing::Span { data } => Some(data.to_vec()),
            Backing::Mutable { data } => Some(data.lock().expect("mutex").clone()),
            _ => None,
        }
    }
    /// Internal single value bytes (`get_internal_single`).
    pub fn internal_single_bytes(&self) -> Option<Vec<u8>> {
        match &self.backing {
            Backing::Single { value } => Some(value.to_vec()),
            _ => None,
        }
    }
}

impl GVArray {
    fn from_common(common: GVArrayCommon) -> Self { Self { common } }
    pub fn is_valid(&self) -> bool { true }
    /// `GVArray::from_span` (copies bytes into shared storage).
    pub fn from_span(ty: TypeInfo, data: &[u8]) -> Self {
        assert_eq!(data.len() % ty.size.max(1), 0);
        Self::from_common(GVArrayCommon {
            size: data.len() / ty.size.max(1), ty,
            backing: Backing::Span { data: Arc::from(data) },
        })
    }
    pub fn from_typed_span<T: Copy + 'static>(name: &'static str, data: &[T]) -> Self {
        // SAFETY: reinterpreting &[T] as bytes for copying only; T: Copy.
        let bytes = unsafe {
            std::slice::from_raw_parts(data.as_ptr().cast::<u8>(),
                                       std::mem::size_of_val(data))
        };
        Self::from_span(TypeInfo::of::<T>(name), bytes)
    }
    /// `GVArray::from_single` / `from_single_ref` / `from_single_default`.
    pub fn from_single(ty: TypeInfo, size: usize, value: &[u8]) -> Self {
        assert_eq!(value.len(), ty.size);
        Self::from_common(GVArrayCommon {
            ty, size, backing: Backing::Single { value: Arc::from(value) },
        })
    }
    pub fn from_single_default(ty: TypeInfo, size: usize) -> Self {
        Self::from_single(ty, size, &vec![0u8; ty.size])
    }
    /// `GVArray::from_empty`.
    pub fn from_empty(ty: TypeInfo) -> Self { Self::from_span(ty, &[]) }
    /// `GVArray::from_func` / `from_std_func`.
    pub fn from_func(
        ty: TypeInfo, size: usize,
        get: impl Fn(usize, &mut [u8]) + Send + Sync + 'static,
    ) -> Self {
        Self::from_common(GVArrayCommon { ty, size, backing: Backing::Func(Arc::new(get)) })
    }
    /// `GVArray::slice`.
    pub fn slice(&self, range: Range<usize>) -> Self {
        assert!(range.end <= self.common.size);
        let ty = self.common.ty;
        match &self.common.backing {
            Backing::Span { data } => Self::from_span(
                ty, &data[range.start * ty.size..range.end * ty.size]),
            Backing::Single { value } => {
                Self::from_single(ty, range.end - range.start, value)
            }
            _ => {
                let bytes = self.common.materialize_to_vec();
                Self::from_span(ty, &bytes[range.start * ty.size..range.end * ty.size])
            }
        }
    }
    pub fn common(&self) -> &GVArrayCommon { &self.common }
}
impl std::ops::Deref for GVArray {
    type Target = GVArrayCommon;
    fn deref(&self) -> &GVArrayCommon { &self.common }
}

impl GVMutableArray {
    /// `GVMutableArray::from_span` (owned mutable copy of the bytes).
    pub fn from_span(ty: TypeInfo, data: &[u8]) -> Self {
        assert_eq!(data.len() % ty.size.max(1), 0);
        Self { common: GVArrayCommon {
            size: data.len() / ty.size.max(1), ty,
            backing: Backing::Mutable {
                data: Arc::new(std::sync::Mutex::new(data.to_vec())),
            },
        } }
    }
    pub fn from_typed_span<T: Copy + 'static>(name: &'static str, data: &[T]) -> Self {
        // SAFETY: byte copy of a Copy slice, as in GVArray::from_typed_span.
        let bytes = unsafe {
            std::slice::from_raw_parts(data.as_ptr().cast::<u8>(),
                                       std::mem::size_of_val(data))
        };
        Self::from_span(TypeInfo::of::<T>(name), bytes)
    }
    /// `GVMutableArray::set_by_copy` (move/relocate are identical for bytes).
    pub fn set_by_copy(&self, index: usize, value: &[u8]) {
        assert!(index < self.common.size);
        assert_eq!(value.len(), self.common.ty.size);
        if let Backing::Mutable { data } = &self.common.backing {
            let mut data = data.lock().expect("mutex");
            let lo = index * self.common.ty.size;
            data[lo..lo + value.len()].copy_from_slice(value);
        } else {
            panic!("set_by_copy on non-mutable backing");
        }
    }
    pub fn set_by_move(&self, index: usize, value: &[u8]) { self.set_by_copy(index, value); }
    pub fn set_by_relocate(&self, index: usize, value: &[u8]) { self.set_by_copy(index, value); }
    /// `GVMutableArray::fill` / `set_all`.
    pub fn fill(&self, value: &[u8]) {
        for i in 0..self.common.size { self.set_by_copy(i, value); }
    }
    pub fn set_all(&self, src: &[u8]) {
        assert_eq!(src.len(), self.common.size * self.common.ty.size);
        if let Backing::Mutable { data } = &self.common.backing {
            data.lock().expect("mutex").copy_from_slice(src);
        }
    }
    /// Conversion to `GVArray` (shares the mutable backing).
    pub fn as_gvarray(&self) -> GVArray {
        // Materialise a snapshot; upstream shares the impl.
        GVArray::from_span(self.common.ty, &self.common.materialize_to_vec())
    }
    pub fn common(&self) -> &GVArrayCommon { &self.common }
}
impl std::ops::Deref for GVMutableArray {
    type Target = GVArrayCommon;
    fn deref(&self) -> &GVArrayCommon { &self.common }
}

/// `blender::GVArraySpan`: materialised span view of a `GVArray`.
pub struct GVArraySpan {
    ty: TypeInfo,
    data: Vec<u8>,
}
impl GVArraySpan {
    pub fn new(varray: &GVArray) -> Self {
        Self { ty: varray.type_info(), data: varray.materialize_to_vec() }
    }
    pub fn as_bytes(&self) -> &[u8] { &self.data }
    pub fn size(&self) -> usize { self.data.len() / self.ty.size.max(1) }
    pub fn type_info(&self) -> TypeInfo { self.ty }
}

/// `blender::GMutableVArraySpan`: mutable materialised view; `save` writes
/// back into the source `GVMutableArray`.
pub struct GMutableVArraySpan<'a> {
    varray: &'a GVMutableArray,
    data: Vec<u8>,
    saved: bool,
}
impl<'a> GMutableVArraySpan<'a> {
    pub fn new(varray: &'a GVMutableArray, copy_values_to_span: bool) -> Self {
        let data = if copy_values_to_span {
            varray.materialize_to_vec()
        } else {
            vec![0u8; varray.size() * varray.type_info().size]
        };
        Self { varray, data, saved: false }
    }
    pub fn as_bytes(&self) -> &[u8] { &self.data }
    pub fn as_bytes_mut(&mut self) -> &mut [u8] { &mut self.data }
    pub fn varray(&self) -> &GVMutableArray { self.varray }
    /// `GMutableVArraySpan::save`.
    pub fn save(&mut self) {
        self.varray.set_all(&self.data);
        self.saved = true;
    }
    pub fn disable_not_applied_warning(&mut self) { self.saved = true; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn span_single_func() {
        let a = GVArray::from_typed_span("int", &[10i32, 20, 30]);
        assert_eq!(a.get::<i32>(1), 20);
        assert!(a.is_span());
        let s = GVArray::from_single(TypeInfo::of::<i32>("int"), 3, &7i32.to_ne_bytes());
        assert!(s.is_single());
        assert_eq!(s.get::<i32>(2), 7);
        let f = GVArray::from_func(TypeInfo::of::<i32>("int"), 4, |i, out| {
            out.copy_from_slice(&((i * i) as i32).to_ne_bytes());
        });
        assert_eq!(f.get::<i32>(3), 9);
        let mut buf = [0u8; 8];
        a.materialize_compressed(&[2, 0], &mut buf);
        assert_eq!(i32::from_ne_bytes(buf[0..4].try_into().unwrap()), 30);
    }
    #[test]
    fn mutable_roundtrip() {
        let m = GVMutableArray::from_typed_span("int", &[1i32, 2]);
        let mut span = GMutableVArraySpan::new(&m, true);
        span.as_bytes_mut()[0..4].copy_from_slice(&42i32.to_ne_bytes());
        span.save();
        assert_eq!(m.get::<i32>(0), 42);
    }
}
