// Conversion of `source/blender/blenlib/BLI_virtual_array.hh`.
// Original: `blender::VArray<T>` / `VMutableArray<T>` over polymorphic
// `VArrayImpl<T>`/`VMutableArrayImpl<T>`: span, single-value, function,
// derived-span and container implementations; `CommonVArrayInfo` fast-path
// tag; `materialize(_compressed)` into spans (optionally masked);
// `VArraySpan`/`MutableVArraySpan` materializing views; `SingleAsSpan`,
// `VArrayRef`, devirtualization helpers.
// Rust: trait objects (`Arc<dyn VArrayImpl>`) with lifetimes for borrowed
// spans; interior mutability (`Mutex`) for mutable impls so `set` takes
// `&self` like upstream const-ness. Masked materialize takes `&[i64]`
// indices (the `IndexMask` of `BLI_index_mask.hh` is not importable here).
// Omissions (written-partial): `GVArray`/`GVMutableArray` conversion
// (`try_assign_GVArray`), raw-pointer `CommonVArrayInfo::data` (replaced by
// typed accessors), `single_ref` tag, parallel materialization,
// uninitialized-destination materialize (safe slices only),
// `print_mutable_varray_span_warning` diagnostic.

use std::sync::Mutex;
use std::sync::Arc;

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_virtual_array.hh";
pub const ORIGINAL_LINES: u32 = 1252;
pub const STATUS: &str = "written-partial";

/// Original: `CommonVArrayInfo::Type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommonVArrayType {
    Span,
    Single,
    Other,
}
/// Original: `blender::CommonVArrayInfo` (minus raw `data` pointer).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommonVArrayInfo {
    pub ty: CommonVArrayType,
    pub may_have_ownership: bool,
}
impl Default for CommonVArrayInfo {
    fn default() -> Self {
        Self { ty: CommonVArrayType::Other, may_have_ownership: false }
    }
}

/// Original: `blender::VArrayImpl<T>`.
pub trait VArrayImpl<T>: Send + Sync {
    fn size(&self) -> i64;
    fn get(&self, index: i64) -> T;
    fn common_info(&self) -> CommonVArrayInfo {
        CommonVArrayInfo::default()
    }
    /// Borrowed span if `common_info().ty == Span`.
    fn as_span(&self) -> Option<&[T]> {
        None
    }
    /// Original: `materialize(mask, dst, dst_is_uninitialized)`; `dst` is
    /// indexed by the mask indices themselves.
    fn materialize_masked(&self, mask: &[i64], dst: &mut [T])
    where
        T: Clone,
    {
        for &i in mask {
            dst[i as usize] = self.get(i);
        }
    }
    /// Original: `materialize_compressed(mask, dst, ...)`.
    fn materialize_compressed(&self, mask: &[i64], dst: &mut [T])
    where
        T: Clone,
    {
        for (pos, &i) in mask.iter().enumerate() {
            dst[pos] = self.get(i);
        }
    }
}

/// Original: `blender::VMutableArrayImpl<T>`.
pub trait VMutableArrayImpl<T>: VArrayImpl<T> {
    fn set(&self, index: i64, value: T);
    /// Original: `set_all(Span<T>)`.
    fn set_all(&self, src: &[T])
    where
        T: Clone,
    {
        assert_eq!(src.len() as i64, self.size());
        for (i, v) in src.iter().enumerate() {
            self.set(i as i64, v.clone());
        }
    }
}

/// Original: `VArrayImpl_For_Span_final<T>` (borrowed span, no ownership).
pub struct VArrayImplForSpan<'a, T> {
    data: &'a [T],
}
impl<'a, T: Clone + Send + Sync> VArrayImpl<T> for VArrayImplForSpan<'a, T> {
    fn size(&self) -> i64 {
        self.data.len() as i64
    }
    fn get(&self, index: i64) -> T {
        self.data[index as usize].clone()
    }
    fn common_info(&self) -> CommonVArrayInfo {
        CommonVArrayInfo { ty: CommonVArrayType::Span, may_have_ownership: false }
    }
    fn as_span(&self) -> Option<&[T]> {
        Some(self.data)
    }
}

/// Original: `VArrayImpl_For_ArrayContainer<Container>` (owning container).
pub struct VArrayImplForContainer<T> {
    container: Vec<T>,
}
impl<T: Clone + Send + Sync> VArrayImpl<T> for VArrayImplForContainer<T> {
    fn size(&self) -> i64 {
        self.container.len() as i64
    }
    fn get(&self, index: i64) -> T {
        self.container[index as usize].clone()
    }
    fn common_info(&self) -> CommonVArrayInfo {
        CommonVArrayInfo { ty: CommonVArrayType::Span, may_have_ownership: true }
    }
    fn as_span(&self) -> Option<&[T]> {
        Some(&self.container)
    }
}

/// Original: `VArrayImpl_For_Single<T>`.
pub struct VArrayImplForSingle<T> {
    value: T,
    size: i64,
}
impl<T: Clone + Send + Sync> VArrayImpl<T> for VArrayImplForSingle<T> {
    fn size(&self) -> i64 {
        self.size
    }
    fn get(&self, _index: i64) -> T {
        self.value.clone()
    }
    fn common_info(&self) -> CommonVArrayInfo {
        CommonVArrayInfo { ty: CommonVArrayType::Single, may_have_ownership: true }
    }
}

/// Original: `VArrayImpl_For_Func<T, GetFunc>`.
pub struct VArrayImplForFunc<T, F: Fn(i64) -> T + Send + Sync> {
    size: i64,
    get_func: F,
    _marker: std::marker::PhantomData<fn() -> T>,
}
impl<T, F: Fn(i64) -> T + Send + Sync> VArrayImpl<T> for VArrayImplForFunc<T, F> {
    fn size(&self) -> i64 {
        self.size
    }
    fn get(&self, index: i64) -> T {
        (self.get_func)(index)
    }
}

/// Original: `VArrayImpl_For_DerivedSpan<StructT, ElemT, GetFunc, SetFunc>`
/// (read-only here; mutable variant below).
pub struct VArrayImplForDerivedSpan<'a, S, T, G: Fn(&S) -> T + Send + Sync> {
    data: &'a [S],
    get_func: G,
    _marker: std::marker::PhantomData<fn() -> T>,
}
impl<'a, S: Send + Sync, T, G: Fn(&S) -> T + Send + Sync> VArrayImpl<T>
    for VArrayImplForDerivedSpan<'a, S, T, G>
{
    fn size(&self) -> i64 {
        self.data.len() as i64
    }
    fn get(&self, index: i64) -> T {
        (self.get_func)(&self.data[index as usize])
    }
}

/// Mutable span impl (original `VArrayImpl_For_Span<T>` as mutable).
pub struct VMutableArrayImplForSpan<'a, T> {
    data: Mutex<&'a mut [T]>,
}
impl<'a, T: Clone + Send + Sync> VArrayImpl<T> for VMutableArrayImplForSpan<'a, T> {
    fn size(&self) -> i64 {
        self.data.lock().unwrap_or_else(|e| e.into_inner()).len() as i64
    }
    fn get(&self, index: i64) -> T {
        self.data.lock().unwrap_or_else(|e| e.into_inner())[index as usize].clone()
    }
    fn common_info(&self) -> CommonVArrayInfo {
        CommonVArrayInfo { ty: CommonVArrayType::Span, may_have_ownership: false }
    }
    // No `as_span`: the Mutex guard cannot escape.
}
impl<'a, T: Clone + Send + Sync> VMutableArrayImpl<T> for VMutableArrayImplForSpan<'a, T> {
    fn set(&self, index: i64, value: T) {
        self.data.lock().unwrap_or_else(|e| e.into_inner())[index as usize] = value;
    }
    fn set_all(&self, src: &[T]) {
        self.data.lock().unwrap_or_else(|e| e.into_inner()).clone_from_slice(src);
    }
}

/// Mutable derived-span impl with get/set closures.
pub struct VMutableArrayImplForDerivedSpan<'a, S, T, G, F>
where
    G: Fn(&S) -> T + Send + Sync,
    F: Fn(&mut S, T) + Send + Sync,
{
    data: Mutex<&'a mut [S]>,
    get_func: G,
    set_func: F,
    _marker: std::marker::PhantomData<fn() -> T>,
}
impl<'a, S: Send + Sync, T, G, F> VArrayImpl<T> for VMutableArrayImplForDerivedSpan<'a, S, T, G, F>
where
    G: Fn(&S) -> T + Send + Sync,
    F: Fn(&mut S, T) + Send + Sync,
{
    fn size(&self) -> i64 {
        self.data.lock().unwrap_or_else(|e| e.into_inner()).len() as i64
    }
    fn get(&self, index: i64) -> T {
        (self.get_func)(&self.data.lock().unwrap_or_else(|e| e.into_inner())[index as usize])
    }
}
impl<'a, S: Send + Sync, T: Clone, G, F> VMutableArrayImpl<T>
    for VMutableArrayImplForDerivedSpan<'a, S, T, G, F>
where
    G: Fn(&S) -> T + Send + Sync,
    F: Fn(&mut S, T) + Send + Sync,
{
    fn set(&self, index: i64, value: T) {
        (self.set_func)(&mut self.data.lock().unwrap_or_else(|e| e.into_inner())[index as usize], value);
    }
}

/// Shared read API (original: `VArrayCommon<T>`).
pub trait VArrayCommon<'a, T: Clone> {
    fn impl_ref(&self) -> Option<&(dyn VArrayImpl<T> + 'a)>;
    fn is_valid(&self) -> bool {
        self.impl_ref().is_some()
    }
    fn size(&self) -> i64 {
        self.impl_ref().map_or(0, |i| i.size())
    }
    fn is_empty(&self) -> bool {
        self.size() == 0
    }
    /// Original: `operator[](index)` / `get(index)`.
    fn get(&self, index: i64) -> T {
        let imp = self.impl_ref().expect("VArray: empty");
        assert!(index >= 0 && index < imp.size());
        imp.get(index)
    }
    fn first(&self) -> T {
        self.get(0)
    }
    /// Original: `last(n = 0)`.
    fn last(&self, n: i64) -> T {
        self.get(self.size() - 1 - n)
    }
    fn common_info(&self) -> CommonVArrayInfo {
        self.impl_ref().expect("VArray: empty").common_info()
    }
    fn is_span(&self) -> bool {
        self.common_info().ty == CommonVArrayType::Span
    }
    fn is_single(&self) -> bool {
        self.common_info().ty == CommonVArrayType::Single
    }
    /// Original: `get_internal_span()` — `None` if not span-backed or the
    /// span is behind interior mutability. The returned span borrows
    /// through the `dyn VArrayImpl<T> + 'a` trait object, so the
    /// borrow of `self` must not outlive `'a`.
    fn get_internal_span<'s>(&'s self) -> Option<&'s [T]>
    where
        'a: 's,
    {
        self.impl_ref().and_then(|i| i.as_span())
    }
    /// Original: `get_internal_single()` — asserts single.
    fn get_internal_single(&self) -> T {
        assert!(self.is_single());
        self.get(0)
    }
    /// Original: `get_if_single()`.
    fn get_if_single(&self) -> Option<T> {
        self.is_single().then(|| self.get(0))
    }
    /// Original: `materialize(MutableSpan<T>)`.
    fn materialize(&self, dst: &mut [T]) {
        assert_eq!(dst.len() as i64, self.size());
        if let Some(span) = self.get_internal_span() {
            dst.clone_from_slice(span);
        } else if let Some(single) = self.get_if_single() {
            dst.fill(single);
        } else {
            for (i, slot) in dst.iter_mut().enumerate() {
                *slot = self.get(i as i64);
            }
        }
    }
    /// Original: `materialize(IndexMask, MutableSpan<T>)`.
    fn materialize_masked(&self, mask: &[i64], dst: &mut [T]) {
        self.impl_ref().expect("VArray: empty").materialize_masked(mask, dst);
    }
    /// Original: `materialize_compressed(IndexMask, MutableSpan<T>)`.
    fn materialize_compressed(&self, mask: &[i64], dst: &mut [T]) {
        self.impl_ref().expect("VArray: empty").materialize_compressed(mask, dst);
    }
    /// Convenience: materialize into a new `Vec`.
    fn to_vec(&self) -> Vec<T> {
        if self.size() == 0 {
            return Vec::new();
        }
        let mut out = vec![self.get(0); self.size() as usize];
        self.materialize(&mut out);
        out
    }
}

/// Original: `blender::VArray<T>`.
#[derive(Clone)]
pub struct VArray<'a, T> {
    imp: Option<Arc<dyn VArrayImpl<T> + 'a>>,
}
impl<'a, T> Default for VArray<'a, T> {
    fn default() -> Self {
        Self { imp: None }
    }
}
impl<'a, T: Clone + Send + Sync + 'a> VArray<'a, T> {
    /// Original: `VArray::from<ImplT>(args...)`.
    pub fn from_impl(imp: impl VArrayImpl<T> + 'a) -> Self {
        Self { imp: Some(Arc::new(imp)) }
    }
    /// Original: `VArray::from_single(value, size)`.
    pub fn from_single(value: T, size: i64) -> Self {
        assert!(size >= 0);
        Self::from_impl(VArrayImplForSingle { value, size })
    }
    /// Original: `VArray::from_span(Span<T>)` (non-owning).
    pub fn from_span(values: &'a [T]) -> Self {
        Self::from_impl(VArrayImplForSpan { data: values })
    }
    /// Original: `VArray::from_func(size, get_func)` /
    /// `from_std_func(size, std::function)`.
    pub fn from_func<F: Fn(i64) -> T + Send + Sync + 'a>(size: i64, get_func: F) -> Self {
        Self::from_impl(VArrayImplForFunc { size, get_func, _marker: std::marker::PhantomData })
    }
    /// Original: `VArray::from_derived_span<StructT, GetFunc>(Span<StructT>)`.
    pub fn from_derived_span<S: Send + Sync + 'a, G: Fn(&S) -> T + Send + Sync + 'a>(
        values: &'a [S],
        get_func: G,
    ) -> Self {
        Self::from_impl(VArrayImplForDerivedSpan {
            data: values,
            get_func,
            _marker: std::marker::PhantomData,
        })
    }
    /// Original: `VArray::from_container(ContainerT)` (owning).
    pub fn from_container(container: Vec<T>) -> Self {
        Self::from_impl(VArrayImplForContainer { container })
    }
}
impl<'a, T: Clone> VArrayCommon<'a, T> for VArray<'a, T> {
    fn impl_ref(&self) -> Option<&(dyn VArrayImpl<T> + 'a)> {
        self.imp.as_deref()
    }
}

/// Original: `blender::VMutableArray<T>`.
#[derive(Clone)]
pub struct VMutableArray<'a, T> {
    imp: Option<Arc<dyn VMutableArrayImpl<T> + 'a>>,
}
impl<'a, T> Default for VMutableArray<'a, T> {
    fn default() -> Self {
        Self { imp: None }
    }
}
impl<'a, T: Clone + Send + Sync + 'a> VMutableArray<'a, T> {
    /// Original: `VMutableArray::from<ImplT>(args...)`.
    pub fn from_impl(imp: impl VMutableArrayImpl<T> + 'a) -> Self {
        Self { imp: Some(Arc::new(imp)) }
    }
    /// Original: `VMutableArray::from_span(MutableSpan<T>)` (non-owning).
    pub fn from_span(values: &'a mut [T]) -> Self {
        Self::from_impl(VMutableArrayImplForSpan { data: Mutex::new(values) })
    }
    /// Original: `VMutableArray::from_derived_span<...>(MutableSpan<StructT>)`.
    pub fn from_derived_span<S, G, F>(values: &'a mut [S], get_func: G, set_func: F) -> Self
    where
        S: Send + Sync + 'a,
        G: Fn(&S) -> T + Send + Sync + 'a,
        F: Fn(&mut S, T) + Send + Sync + 'a,
    {
        Self::from_impl(VMutableArrayImplForDerivedSpan {
            data: Mutex::new(values),
            get_func,
            set_func,
            _marker: std::marker::PhantomData,
        })
    }
    /// Original: `VMutableArray::from_container(ContainerT)` — owning,
    /// interior-mutable container.
    pub fn from_container(container: Vec<T>) -> Self {
        struct Container<T>(Mutex<Vec<T>>);
        impl<T: Clone + Send + Sync> VArrayImpl<T> for Container<T> {
            fn size(&self) -> i64 {
                self.0.lock().unwrap_or_else(|e| e.into_inner()).len() as i64
            }
            fn get(&self, index: i64) -> T {
                self.0.lock().unwrap_or_else(|e| e.into_inner())[index as usize].clone()
            }
            fn common_info(&self) -> CommonVArrayInfo {
                CommonVArrayInfo { ty: CommonVArrayType::Span, may_have_ownership: true }
            }
        }
        impl<T: Clone + Send + Sync> VMutableArrayImpl<T> for Container<T> {
            fn set(&self, index: i64, value: T) {
                self.0.lock().unwrap_or_else(|e| e.into_inner())[index as usize] = value;
            }
            fn set_all(&self, src: &[T]) {
                self.0.lock().unwrap_or_else(|e| e.into_inner()).clone_from_slice(src);
            }
        }
        Self::from_impl(Container(Mutex::new(container)))
    }
    /// Original: `set(index, value)`.
    pub fn set(&self, index: i64, value: T) {
        let imp = self.imp.as_ref().expect("VMutableArray: empty");
        assert!(index >= 0 && index < imp.size());
        imp.set(index, value);
    }
    /// Original: `set_all(Span<T>)`.
    pub fn set_all(&self, src: &[T]) {
        self.imp.as_ref().expect("VMutableArray: empty").set_all(src);
    }
    /// Original: `operator VArray<T>()`.
    pub fn as_varray(&self) -> VArray<'a, T> {
        // Wrap rather than upcast the trait object (stable Rust).
        struct Wrap<'a, T>(Arc<dyn VMutableArrayImpl<T> + 'a>);
        impl<'a, T: Clone> VArrayImpl<T> for Wrap<'a, T> {
            fn size(&self) -> i64 {
                self.0.size()
            }
            fn get(&self, index: i64) -> T {
                self.0.get(index)
            }
            fn common_info(&self) -> CommonVArrayInfo {
                self.0.common_info()
            }
        }
        VArray { imp: self.imp.clone().map(|i| Arc::new(Wrap(i)) as Arc<dyn VArrayImpl<T> + 'a>) }
    }
}
impl<'a, T: Clone> VArrayCommon<'a, T> for VMutableArray<'a, T> {
    fn impl_ref(&self) -> Option<&(dyn VArrayImpl<T> + 'a)> {
        self.imp.as_deref().map(|i| i as &(dyn VArrayImpl<T> + 'a))
    }
}

/// Original: `blender::VArraySpan<T>` — span view, materializing if needed.
/// Here it always owns the materialized copy unless span-backed data can be
/// borrowed for `'a` (kept simple: owns; `is_borrowed` reports upstream case).
pub struct VArraySpan<'a, T: Clone> {
    data: std::borrow::Cow<'a, [T]>,
}
impl<'a, T: Clone + Send + Sync + 'a> VArraySpan<'a, T> {
    pub fn new(varray: &VArray<'a, T>) -> Self {
        if !varray.is_valid() {
            return Self { data: std::borrow::Cow::Borrowed(&[]) };
        }
        match varray.get_internal_span() {
            // SAFETY-free: span borrows from `varray`'s impl, whose lifetime
            // is `'a`; but the borrow checker ties it to `&varray`, so copy
            // unless empty. Documented deviation from upstream zero-copy.
            _ => Self { data: std::borrow::Cow::Owned(varray.to_vec()) },
        }
    }
    pub fn as_slice(&self) -> &[T] {
        &self.data
    }
    pub fn size(&self) -> i64 {
        self.data.len() as i64
    }
}
impl<'a, T: Clone> std::ops::Deref for VArraySpan<'a, T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.data
    }
}

/// Original: `blender::MutableVArraySpan<T>` — materialized mutable view;
/// call `save()` to write back (upstream warns if forgotten).
pub struct MutableVArraySpan<'a, T: Clone + Send + Sync + 'a> {
    varray: VMutableArray<'a, T>,
    owned: Vec<T>,
    save_called: bool,
}
impl<'a, T: Clone + Send + Sync + 'a> MutableVArraySpan<'a, T> {
    pub fn new(varray: VMutableArray<'a, T>, copy_values_to_span: bool) -> Self {
        let owned = if varray.is_valid() && copy_values_to_span {
            varray.to_vec()
        } else if varray.is_valid() && varray.size() > 0 {
            vec![varray.get(0); varray.size() as usize]
        } else {
            Vec::new()
        };
        Self { varray, owned, save_called: false }
    }
    pub fn as_slice(&self) -> &[T] {
        &self.owned
    }
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.owned
    }
    /// Original: `save()`.
    pub fn save(&mut self) {
        self.save_called = true;
        if self.varray.is_valid() {
            self.varray.set_all(&self.owned);
        }
    }
    pub fn save_has_been_called(&self) -> bool {
        self.save_called
    }
}

/// Original: `blender::SingleAsSpan<T>`.
#[derive(Debug, Clone)]
pub struct SingleAsSpan<T> {
    value: T,
    size: i64,
}
impl<T: Clone> SingleAsSpan<T> {
    pub fn new(value: T, size: i64) -> Self {
        assert!(size >= 0);
        Self { value, size }
    }
    pub fn get(&self, index: i64) -> &T {
        assert!(index >= 0 && index < self.size);
        &self.value
    }
    pub fn size(&self) -> i64 {
        self.size
    }
}

/// Original: `blender::VArrayRef<T>`.
pub struct VArrayRef<'b, 'a, T: Clone> {
    varray: &'b VArray<'a, T>,
}
impl<'b, 'a, T: Clone> VArrayRef<'b, 'a, T> {
    pub fn new(varray: &'b VArray<'a, T>) -> Self {
        Self { varray }
    }
    pub fn get(&self, index: i64) -> T {
        self.varray.get(index)
    }
    pub fn size(&self) -> i64 {
        self.varray.size()
    }
}

/// Devirtualized view (original: `VArrayDevirtualizer` / `devirtualize_varray`).
pub enum Devirtualized<'b, 'a, T: Clone> {
    Single(SingleAsSpan<T>),
    Span(&'b [T]),
    Ref(VArrayRef<'b, 'a, T>),
}
/// Original: `devirtualize_varray(varray, func)` dispatch.
pub fn devirtualize_varray<'a, 'b, T: Clone, R>(
    varray: &'b VArray<'a, T>,
    func: impl FnOnce(Devirtualized<'b, 'a, T>) -> R,
) -> R
where
    'a: 'b,
{
    if let Some(single) = varray.get_if_single() {
        func(Devirtualized::Single(SingleAsSpan::new(single, varray.size())))
    } else if let Some(span) = varray.get_internal_span() {
        func(Devirtualized::Span(span))
    } else {
        func(Devirtualized::Ref(VArrayRef::new(varray)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn span_single_func() {
        let data = [10, 20, 30];
        let v = VArray::from_span(&data);
        assert!(v.is_span() && v.size() == 3 && v.get(1) == 20 && v.last(0) == 30);
        let s = VArray::from_single(7, 4);
        assert!(s.is_single() && s.get_if_single() == Some(7));
        assert_eq!(s.to_vec(), vec![7, 7, 7, 7]);
        let f = VArray::from_func(3, |i| i * i);
        assert_eq!(f.to_vec(), vec![0, 1, 4]);
        let mut dst = [0i64; 5];
        f.materialize_compressed(&[2, 0], &mut dst[..2]);
        assert_eq!(&dst[..2], &[4, 0]);
        let empty: VArray<i32> = VArray::default();
        assert!(!empty.is_valid() && empty.size() == 0);
    }
    #[test]
    fn mutable_and_derived() {
        let mut data = [1, 2, 3];
        let m = VMutableArray::from_span(&mut data);
        m.set(1, 99);
        assert_eq!(m.get(1), 99);
        drop(m);
        assert_eq!(data, [1, 99, 3]);
        #[derive(Clone)]
        struct P {
            x: i32,
        }
        let pts = [P { x: 5 }, P { x: 6 }];
        let d = VArray::from_derived_span(&pts, |p: &P| p.x);
        assert_eq!(d.to_vec(), vec![5, 6]);
        let c = VMutableArray::from_container(vec![1, 2]);
        let mut span = MutableVArraySpan::new(c.clone(), true);
        span.as_mut_slice()[0] = 42;
        span.save();
        assert_eq!(c.get(0), 42);
    }
}
