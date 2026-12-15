// Rust port of upstream Blender file `source/blender/blenlib/BLI_offset_span.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_offset_span.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 113;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// A span whose elements are widened and shifted by a constant offset on
// access, e.g. `i16` storage read back as `i64` indices.

/// Conversion from a stored base value to the widened value type.
pub trait OffsetValue<Base>: Copy {
    fn from_base(v: Base) -> Self;
}
macro_rules! widen { ($($b:ty => $t:ty),* $(,)?) => {$(
    impl OffsetValue<$b> for $t { fn from_base(v: $b) -> Self { v as $t } }
)*}}
widen!(i8=>i16, i8=>i32, i8=>i64, i16=>i32, i16=>i64, i32=>i64,
       u8=>u16, u8=>u32, u8=>u64, u8=>i64, u16=>u32, u16=>u64, u16=>i64,
       u32=>u64, u32=>i64, i16=>i16, i32=>i32, i64=>i64, u32=>u32, f32=>f64);

/// View over `data` where element `i` reads as `offset + T::from_base(data[i])`.
/// Upstream `operator[]` returns by value; here that is [`OffsetSpan::get`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OffsetSpan<'a, T, Base> {
    offset: T,
    data: &'a [Base],
}
impl<'a, T: Default, Base> Default for OffsetSpan<'a, T, Base> {
    fn default() -> Self { Self { offset: T::default(), data: &[] } }
}

impl<'a, T, Base> OffsetSpan<'a, T, Base>
where
    T: OffsetValue<Base> + std::ops::Add<Output = T>,
    Base: Copy,
{
    pub fn new(offset: T, data: &'a [Base]) -> Self { Self { offset, data } }
    /// Underlying span without the offset applied.
    pub fn base_span(&self) -> &'a [Base] { self.data }
    pub fn offset(&self) -> T { self.offset }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
    pub fn size(&self) -> i64 { self.data.len() as i64 }
    pub fn len(&self) -> usize { self.data.len() }
    /// `n`-th element from the end (`last(0)` is the final element).
    pub fn last(&self, n: i64) -> T {
        assert!(n >= 0 && (n as usize) < self.data.len());
        self.get(self.data.len() - 1 - n as usize)
    }
    pub fn index_range(&self) -> std::ops::Range<i64> { 0..self.size() }
    pub fn get(&self, i: usize) -> T { T::from_base(self.data[i]) + self.offset }
    pub fn slice(&self, start: i64, size: i64) -> Self {
        assert!(start >= 0 && size >= 0);
        Self::new(self.offset, &self.data[start as usize..(start + size) as usize])
    }
    pub fn slice_range(&self, range: std::ops::Range<i64>) -> Self {
        self.slice(range.start, range.end - range.start)
    }
    pub fn iter(&self) -> impl Iterator<Item = T> + 'a
    where
        T: 'a,
        Base: 'a,
    {
        let offset = self.offset;
        self.data.iter().map(move |&v| T::from_base(v) + offset)
    }
}
impl<'a, T, Base> IntoIterator for OffsetSpan<'a, T, Base>
where T: OffsetValue<Base> + std::ops::Add<Output = T> + 'a, Base: Copy + 'a {
    type Item = T;
    type IntoIter = std::iter::Map<std::slice::Iter<'a, Base>, Box<dyn FnMut(&Base) -> T + 'a>>;
    fn into_iter(self) -> Self::IntoIter {
        let offset = self.offset;
        self.data.iter().map(Box::new(move |&v: &Base| T::from_base(v) + offset) as Box<dyn FnMut(&Base) -> T + 'a>)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offset_access() {
        let data: [i16; 3] = [1, -2, 30];
        let span = OffsetSpan::<i64, i16>::new(100, &data);
        assert_eq!(span.size(), 3);
        assert_eq!(span.get(1), 98);
        assert_eq!(span.last(0), 130);
        assert_eq!(span.last(2), 101);
        assert_eq!(span.slice(1, 2).iter().collect::<Vec<_>>(), vec![98, 130]);
        assert_eq!(span.base_span(), &data);
        assert!(OffsetSpan::<i64, i16>::default().is_empty());
    }
}
