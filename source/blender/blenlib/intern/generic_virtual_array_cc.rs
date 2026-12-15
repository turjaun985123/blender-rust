//! Rust port of `source/blender/blenlib/intern/generic_virtual_array.cc`
//! (commit 7d892b4e). Implementation side of `GVArray`: the `GVArrayImpl`
//! virtual interface with default `get`/`materialize` behaviour, span and
//! single-value impls, sliced impl, and `GVArraySpan`/`GMutableVArraySpan`
//! materialisation. Elements are byte chunks with a runtime `TypeInfo`
//! (see the header port for the `CPPType` stand-in rationale).
//! Omitted: small-trivial single-value inline storage optimisation
//! (`GVArrayImpl_For_SmallTrivialSingleValue`), `GArray` ownership impl
//! (`GVArrayImpl_For_GArray`, folded into span impl), uninitialised-dst
//! materialise variants (dst is always initialised in safe Rust).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/generic_virtual_array.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 725;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::ops::Range;
use std::sync::{Arc, Mutex};

/// Runtime element type (name + size); `CPPType` stand-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeInfo {
    pub name: &'static str,
    pub size: usize,
}
impl TypeInfo {
    pub fn of<T>(name: &'static str) -> Self {
        Self { name, size: std::mem::size_of::<T>() }
    }
}

/// `blender::CommonVArrayInfo`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommonVArrayInfo { Span, Single, Other }

/// `blender::GVArrayImpl` virtual interface. Only `get_to_uninitialized`
/// (here `get_bytes`) is required; the rest have upstream defaults.
pub trait GVArrayImpl: Send + Sync {
    fn type_info(&self) -> TypeInfo;
    fn size(&self) -> usize;
    fn get_bytes(&self, index: usize, out: &mut [u8]);
    fn common_info(&self) -> CommonVArrayInfo { CommonVArrayInfo::Other }
    /// Default `GVArrayImpl::materialize(mask, dst)`.
    fn materialize_masked(&self, mask: &[i32], dst: &mut [u8]) {
        let ts = self.type_info().size;
        for &i in mask {
            let i = i as usize;
            self.get_bytes(i, &mut dst[i * ts..(i + 1) * ts]);
        }
    }
    /// Default `GVArrayImpl::materialize_compressed(mask, dst)`.
    fn materialize_compressed(&self, mask: &[i32], dst: &mut [u8]) {
        let ts = self.type_info().size;
        for (pos, &i) in mask.iter().enumerate() {
            self.get_bytes(i as usize, &mut dst[pos * ts..(pos + 1) * ts]);
        }
    }
    fn materialize(&self, dst: &mut [u8]) {
        let ts = self.type_info().size;
        for i in 0..self.size() {
            self.get_bytes(i, &mut dst[i * ts..(i + 1) * ts]);
        }
    }
}

/// `blender::GVMutableArrayImpl` additions.
pub trait GVMutableArrayImpl: GVArrayImpl {
    fn set_by_copy(&self, index: usize, value: &[u8]);
    fn set_by_move(&self, index: usize, value: &[u8]) { self.set_by_copy(index, value); }
    fn set_by_relocate(&self, index: usize, value: &[u8]) { self.set_by_copy(index, value); }
    /// Default `GVMutableArrayImpl::set_all`.
    fn set_all(&self, src: &[u8]) {
        let ts = self.type_info().size;
        for i in 0..self.size() {
            self.set_by_copy(i, &src[i * ts..(i + 1) * ts]);
        }
    }
    /// `GVMutableArray::fill`.
    fn fill(&self, value: &[u8]) {
        for i in 0..self.size() { self.set_by_copy(i, value); }
    }
}

/// `GVArrayImpl_For_GSpan` (+ `_final`): span-backed, mutable.
pub struct GVArrayImplForGSpan {
    ty: TypeInfo,
    data: Arc<Mutex<Vec<u8>>>,
}
impl GVArrayImplForGSpan {
    pub fn new(ty: TypeInfo, data: Vec<u8>) -> Self {
        assert_eq!(data.len() % ty.size.max(1), 0);
        Self { ty, data: Arc::new(Mutex::new(data)) }
    }
    pub fn internal_span_bytes(&self) -> Vec<u8> {
        self.data.lock().expect("mutex").clone()
    }
}
impl GVArrayImpl for GVArrayImplForGSpan {
    fn type_info(&self) -> TypeInfo { self.ty }
    fn size(&self) -> usize {
        self.data.lock().expect("mutex").len() / self.ty.size.max(1)
    }
    fn get_bytes(&self, index: usize, out: &mut [u8]) {
        let data = self.data.lock().expect("mutex");
        out.copy_from_slice(&data[index * self.ty.size..(index + 1) * self.ty.size]);
    }
    fn common_info(&self) -> CommonVArrayInfo { CommonVArrayInfo::Span }
    fn materialize(&self, dst: &mut [u8]) {
        dst.copy_from_slice(&self.data.lock().expect("mutex"));
    }
}
impl GVMutableArrayImpl for GVArrayImplForGSpan {
    fn set_by_copy(&self, index: usize, value: &[u8]) {
        let mut data = self.data.lock().expect("mutex");
        let lo = index * self.ty.size;
        data[lo..lo + value.len()].copy_from_slice(value);
    }
    fn set_all(&self, src: &[u8]) {
        self.data.lock().expect("mutex").copy_from_slice(src);
    }
}

/// `GVArrayImpl_For_SingleValueRef` / `GVArrayImpl_For_SingleValue`:
/// one value repeated `size` times (owned copy here).
pub struct GVArrayImplForSingleValue {
    ty: TypeInfo,
    size: usize,
    value: Vec<u8>,
}
impl GVArrayImplForSingleValue {
    pub fn new(ty: TypeInfo, size: usize, value: &[u8]) -> Self {
        assert_eq!(value.len(), ty.size);
        Self { ty, size, value: value.to_vec() }
    }
    pub fn internal_single_bytes(&self) -> &[u8] { &self.value }
}
impl GVArrayImpl for GVArrayImplForSingleValue {
    fn type_info(&self) -> TypeInfo { self.ty }
    fn size(&self) -> usize { self.size }
    fn get_bytes(&self, _index: usize, out: &mut [u8]) { out.copy_from_slice(&self.value); }
    fn common_info(&self) -> CommonVArrayInfo { CommonVArrayInfo::Single }
    fn materialize(&self, dst: &mut [u8]) {
        for chunk in dst.chunks_exact_mut(self.ty.size.max(1)) {
            chunk.copy_from_slice(&self.value);
        }
    }
    fn materialize_compressed(&self, mask: &[i32], dst: &mut [u8]) {
        let _ = mask;
        self.materialize(dst);
    }
}

/// `GVArrayImpl_For_SlicedGVArray`: view over a sub-range of another impl.
pub struct GVArrayImplForSliced {
    inner: Arc<dyn GVArrayImpl>,
    range: Range<usize>,
}
impl GVArrayImplForSliced {
    pub fn new(inner: Arc<dyn GVArrayImpl>, range: Range<usize>) -> Self {
        assert!(range.end <= inner.size());
        Self { inner, range }
    }
}
impl GVArrayImpl for GVArrayImplForSliced {
    fn type_info(&self) -> TypeInfo { self.inner.type_info() }
    fn size(&self) -> usize { self.range.end - self.range.start }
    fn get_bytes(&self, index: usize, out: &mut [u8]) {
        self.inner.get_bytes(self.range.start + index, out);
    }
}

/// Owning handle mirroring `GVArrayCommon` operations used by the `.cc`
/// (`materialize`, `is_span`, `is_single`, internal span/single access).
pub struct GVArrayHandle {
    imp: Arc<dyn GVArrayImpl>,
}
impl GVArrayHandle {
    pub fn new(imp: Arc<dyn GVArrayImpl>) -> Self { Self { imp } }
    pub fn from_span(ty: TypeInfo, data: Vec<u8>) -> Self {
        Self::new(Arc::new(GVArrayImplForGSpan::new(ty, data)))
    }
    pub fn from_single(ty: TypeInfo, size: usize, value: &[u8]) -> Self {
        Self::new(Arc::new(GVArrayImplForSingleValue::new(ty, size, value)))
    }
    pub fn size(&self) -> usize { self.imp.size() }
    pub fn type_info(&self) -> TypeInfo { self.imp.type_info() }
    pub fn is_span(&self) -> bool { self.imp.common_info() == CommonVArrayInfo::Span }
    pub fn is_single(&self) -> bool { self.imp.common_info() == CommonVArrayInfo::Single }
    pub fn index_range(&self) -> Range<usize> { 0..self.size() }
    pub fn materialize(&self, dst: &mut [u8]) { self.imp.materialize(dst); }
    pub fn materialize_masked(&self, mask: &[i32], dst: &mut [u8]) {
        self.imp.materialize_masked(mask, dst);
    }
    pub fn materialize_compressed(&self, mask: &[i32], dst: &mut [u8]) {
        self.imp.materialize_compressed(mask, dst);
    }
    pub fn get_bytes(&self, index: usize, out: &mut [u8]) {
        self.imp.get_bytes(index, out);
    }
    /// `GVArray::slice`.
    pub fn slice(&self, range: Range<usize>) -> Self {
        Self::new(Arc::new(GVArrayImplForSliced::new(self.imp.clone(), range)))
    }
    pub fn implementation(&self) -> &Arc<dyn GVArrayImpl> { &self.imp }
}

/// `blender::GVArraySpan`: materialises the varray if it is not a span.
pub struct GVArraySpan {
    ty: TypeInfo,
    data: Vec<u8>,
}
impl GVArraySpan {
    pub fn new(varray: &GVArrayHandle) -> Self {
        let mut data = vec![0u8; varray.size() * varray.type_info().size];
        varray.materialize(&mut data);
        Self { ty: varray.type_info(), data }
    }
    pub fn as_bytes(&self) -> &[u8] { &self.data }
    pub fn size(&self) -> usize { self.data.len() / self.ty.size.max(1) }
}

/// `blender::GMutableVArraySpan` with `save()` write-back.
pub struct GMutableVArraySpan {
    imp: Arc<GVArrayImplForGSpan>,
    data: Vec<u8>,
    saved: bool,
}
impl GMutableVArraySpan {
    pub fn new(imp: Arc<GVArrayImplForGSpan>, copy_values_to_span: bool) -> Self {
        let data = if copy_values_to_span {
            imp.internal_span_bytes()
        } else {
            vec![0u8; imp.size() * imp.type_info().size]
        };
        Self { imp, data, saved: false }
    }
    pub fn as_bytes_mut(&mut self) -> &mut [u8] { &mut self.data }
    pub fn save(&mut self) {
        self.imp.set_all(&self.data);
        self.saved = true;
    }
    pub fn disable_not_applied_warning(&mut self) { self.saved = true; }
    pub fn is_saved(&self) -> bool { self.saved }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn span_single_slice() {
        let ty = TypeInfo::of::<i32>("int");
        let a = GVArrayHandle::from_span(
            ty, [1i32, 2, 3].iter().flat_map(|v| v.to_ne_bytes()).collect());
        assert!(a.is_span());
        let s = a.slice(1..3);
        let mut out = [0u8; 4];
        s.get_bytes(0, &mut out);
        assert_eq!(i32::from_ne_bytes(out), 2);
        let single = GVArrayHandle::from_single(ty, 3, &9i32.to_ne_bytes());
        assert!(single.is_single());
        let span = GVArraySpan::new(&single);
        assert_eq!(span.size(), 3);
        assert_eq!(i32::from_ne_bytes(span.as_bytes()[4..8].try_into().unwrap()), 9);
    }
    #[test]
    fn mutable_span_save() {
        let ty = TypeInfo::of::<i32>("int");
        let imp = Arc::new(GVArrayImplForGSpan::new(ty, 0i32.to_ne_bytes().to_vec()));
        let mut span = GMutableVArraySpan::new(imp.clone(), true);
        span.as_bytes_mut().copy_from_slice(&5i32.to_ne_bytes());
        span.save();
        let mut out = [0u8; 4];
        imp.get_bytes(0, &mut out);
        assert_eq!(i32::from_ne_bytes(out), 5);
    }
}
