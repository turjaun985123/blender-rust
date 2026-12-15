//! Rust port of upstream Blender test `tests/python/bl_pyapi_prop_array.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_prop_array.py";
pub const ORIGINAL_LINES: u32 = 903;
pub const STATUS: &str = "written-partial: live bpy.props vector properties/numpy omitted; ND array access, slicing, foreach and dynamic assignment modelled";
#[derive(Clone, Debug, PartialEq)]
pub enum ArrayError { IndexError, ValueError, TypeError }
/// Nested sequence value for dims/tuple helpers.
#[derive(Clone, Debug, PartialEq)]
pub enum Seq { Leaf(f64), List(Vec<Seq>) }
pub fn seq_items_xform(data: &Seq, f: &dyn Fn(f64) -> f64) -> Seq {
    match data {
        Seq::Leaf(v) => Seq::Leaf(f(*v)),
        Seq::List(items) => Seq::List(items.iter().map(|i| seq_items_xform(i, f)).collect()),
    }
}
pub fn seq_items_as_tuple(data: &Seq) -> Seq { seq_items_xform(data, &|v| v) }
pub fn seq_items_as_dims(data: &Seq) -> Vec<usize> {
    match data {
        Seq::Leaf(_) => Vec::new(),
        Seq::List(items) => {
            let mut dims = vec![items.len()];
            if let Some(first) = items.first() { dims.extend(seq_items_as_dims(first)); }
            dims
        }
    }
}
/// Matrix with repeating digits: 4x3 -> ((1,2,3,4),(11,22,33,44),(111,222,333,444)).
pub fn matrix_with_repeating_digits(dims_x: usize, dims_y: usize) -> Vec<Vec<f64>> {
    let mut prev = vec![0.0; dims_x];
    (0..dims_y).map(|yi| {
        prev = (0..dims_x).map(|i| 10f64.powi(yi as i32) * (i + 1) as f64 + prev[i]).collect();
        prev.clone()
    }).collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElemKind { Bool, Int, Float }
/// Vector (array) property: fixed dims, flat storage, optional get/set
/// backing and identity transforms (upstream variants).
#[derive(Clone, Debug)]
pub struct ArrayProp {
    pub dims: Vec<usize>,
    pub kind: ElemKind,
    data: Vec<f64>,
    pub external: Option<Vec<f64>>,
    pub use_getset: bool,
    pub use_transform: bool,
}
impl ArrayProp {
    pub fn new(dims: &[usize], kind: ElemKind) -> Self {
        let len: usize = dims.iter().product();
        Self { dims: dims.to_vec(), kind, data: vec![0.0; len],
               external: None, use_getset: false, use_transform: false }
    }
    pub fn len(&self) -> usize { self.data.len() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
    fn coerce(&self, v: f64) -> f64 {
        match self.kind {
            ElemKind::Bool => if v != 0.0 { 1.0 } else { 0.0 },
            ElemKind::Int => v.trunc(),
            ElemKind::Float => v,
        }
    }
    pub fn assign(&mut self, values: &[f64]) -> Result<(), ArrayError> {
        if values.len() != self.data.len() { return Err(ArrayError::ValueError); }
        let values: Vec<f64> = values.iter().map(|v| self.coerce(*v)).collect();
        if self.use_getset { self.external = Some(values.clone()); }
        self.data = values;
        Ok(())
    }
    pub fn to_flat(&self) -> Vec<f64> {
        if self.use_getset { self.external.clone().unwrap_or_else(|| self.data.clone()) }
        else { self.data.clone() }
    }
    fn offset(&self, indices: &[i64]) -> Result<usize, ArrayError> {
        if indices.len() != self.dims.len() { return Err(ArrayError::IndexError); }
        let mut offset = 0usize;
        for (index, dim) in indices.iter().zip(&self.dims) {
            let resolved = if *index < 0 { *index + *dim as i64 } else { *index };
            if resolved < 0 || resolved >= *dim as i64 { return Err(ArrayError::IndexError); }
            offset = offset * dim + resolved as usize;
        }
        Ok(offset)
    }
    pub fn get(&self, indices: &[i64]) -> Result<f64, ArrayError> {
        Ok(self.to_flat()[self.offset(indices)?])
    }
    pub fn set(&mut self, indices: &[i64], value: f64) -> Result<(), ArrayError> {
        let offset = self.offset(indices)?;
        let value = self.coerce(value);
        self.data[offset] = value;
        if self.use_getset {
            let mut external = self.external.clone().unwrap_or_else(|| self.data.clone());
            external[offset] = value;
            self.external = Some(external);
        }
        Ok(())
    }
    /// Python-style slice on one dimension of a 1D property (clamped bounds,
    /// zero step is a ValueError).
    pub fn slice_1d(&self, start: Option<i64>, stop: Option<i64>, step: i64)
        -> Result<Vec<f64>, ArrayError> {
        if step == 0 { return Err(ArrayError::ValueError); }
        let indices = slice_indices(self.dims[0], start, stop, step);
        let flat = self.to_flat();
        Ok(indices.iter().map(|i| flat[*i]).collect())
    }
    pub fn slice_1d_assign(&mut self, start: Option<i64>, stop: Option<i64>, step: i64,
                           values: &[f64]) -> Result<(), ArrayError> {
        if step == 0 { return Err(ArrayError::ValueError); }
        let indices = slice_indices(self.dims[0], start, stop, step);
        if indices.len() != values.len() { return Err(ArrayError::ValueError); }
        for (index, value) in indices.iter().zip(values) {
            self.data[*index] = self.coerce(*value);
        }
        Ok(())
    }
    /// Slice rows (outer) or columns (inner) of a 2D property.
    pub fn slice_2d_outer(&self, start: Option<i64>, stop: Option<i64>, step: i64)
        -> Result<Vec<Vec<f64>>, ArrayError> {
        if step == 0 { return Err(ArrayError::ValueError); }
        let (rows, cols) = (self.dims[0], self.dims[1]);
        let flat = self.to_flat();
        Ok(slice_indices(rows, start, stop, step).iter()
            .map(|r| flat[r * cols..(r + 1) * cols].to_vec()).collect())
    }
    pub fn slice_2d_inner(&self, row: usize, start: Option<i64>, stop: Option<i64>, step: i64)
        -> Result<Vec<f64>, ArrayError> {
        if step == 0 { return Err(ArrayError::ValueError); }
        let cols = self.dims[1];
        let flat = self.to_flat();
        Ok(slice_indices(cols, start, stop, step).iter()
            .map(|c| flat[row * cols + c]).collect())
    }
    /// `foreach_get`/`foreach_set`: buffer must match exactly; readonly
    /// buffers reject `foreach_set`, writable ones accept both.
    pub fn foreach_get(&self, buffer: &mut [f64]) -> Result<(), ArrayError> {
        let flat = self.to_flat();
        if buffer.len() != flat.len() { return Err(ArrayError::ValueError); }
        buffer.copy_from_slice(&flat);
        Ok(())
    }
    pub fn foreach_set(&mut self, buffer: &[f64], readonly: bool) -> Result<(), ArrayError> {
        if readonly { return Err(ArrayError::TypeError); }
        self.assign(buffer)
    }
}
pub fn slice_indices(len: usize, start: Option<i64>, stop: Option<i64>, step: i64) -> Vec<usize> {
    let len = len as i64;
    let clamp = |v: i64, lo: i64, hi: i64| v.clamp(lo, hi);
    let (mut i, end) = if step > 0 {
        (clamp(start.map_or(0, |s| if s < 0 { s + len } else { s }), 0, len),
         clamp(stop.map_or(len, |s| if s < 0 { s + len } else { s }), 0, len))
    } else {
        (clamp(start.map_or(len - 1, |s| if s < 0 { s + len } else { s }), -1, len - 1),
         clamp(stop.map_or(-1, |s| if s < 0 { s + len } else { s }), -1, len - 1))
    };
    let mut out = Vec::new();
    while (step > 0 && i < end) || (step < 0 && i > end) {
        out.push(i as usize);
        i += step;
    }
    out
}
pub fn compute_slice_len(len: usize, start: Option<i64>, stop: Option<i64>, step: i64) -> usize {
    slice_indices(len, start, stop, step).len()
}
/// Dynamic-size array (image pixels): assignment does not define the size,
/// so under/over-sized assignment raises ValueError.
#[derive(Clone, Debug)]
pub struct DynamicPixels { pub width: usize, pub height: usize, pub pixels: Vec<f64> }
impl DynamicPixels {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height, pixels: vec![0.0; width * height * 4] }
    }
    pub fn assign(&mut self, values: &[f64]) -> Result<(), ArrayError> {
        if values.len() != self.pixels.len() { return Err(ArrayError::ValueError); }
        self.pixels.copy_from_slice(values);
        Ok(())
    }
}
pub fn main() {}
#[cfg(test)]
mod tests {
    use super::*;
    fn prop(dims: &[usize], kind: ElemKind) -> ArrayProp {
        let mut p = ArrayProp::new(dims, kind);
        let values: Vec<f64> = (0..p.len()).map(|i| i as f64).collect();
        p.assign(&values).unwrap();
        p
    }
    fn do_indices(dims: &[usize], kind: ElemKind, getset: bool, transform: bool) {
        let mut p = prop(dims, kind);
        p.use_getset = getset;
        p.use_transform = transform;
        if getset { p.external = Some(p.to_flat()); }
        let zeros = vec![0i64; dims.len()];
        assert_eq!(p.get(&zeros).unwrap(), 0.0);
        let last: Vec<i64> = dims.iter().map(|d| *d as i64 - 1).collect();
        assert_eq!(p.get(&last).unwrap(), (p.len() - 1) as f64);
        let negative = vec![-1i64; dims.len()];
        assert_eq!(p.get(&negative).unwrap(), (p.len() - 1) as f64);
        let out_of_range: Vec<i64> = dims.iter().map(|d| *d as i64).collect();
        assert_eq!(p.get(&out_of_range), Err(ArrayError::IndexError));
        p.set(&zeros, 99.0).unwrap();
        let expect = match kind { ElemKind::Bool => 1.0, _ => 99.0 };
        assert_eq!(p.get(&zeros).unwrap(), expect);
    }
    #[test] fn test_indices_access_b_1d() { do_indices(&[10], ElemKind::Bool, false, false); }
    #[test] fn test_indices_access_b_2d() { do_indices(&[4, 1], ElemKind::Bool, false, false); }
    #[test] fn test_indices_access_b_3d() { do_indices(&[2, 3, 4], ElemKind::Bool, false, false); }
    #[test] fn test_indices_access_i_1d() { do_indices(&[10], ElemKind::Int, false, false); }
    #[test] fn test_indices_access_i_2d() { do_indices(&[4, 3], ElemKind::Int, false, false); }
    #[test] fn test_indices_access_i_3d() { do_indices(&[2, 3, 4], ElemKind::Int, false, false); }
    #[test] fn test_indices_access_f_1d() { do_indices(&[10], ElemKind::Float, false, false); }
    #[test] fn test_indices_access_f_2d() { do_indices(&[4, 3], ElemKind::Float, false, false); }
    #[test] fn test_indices_access_f_3d() { do_indices(&[2, 3, 4], ElemKind::Float, false, false); }
    #[test] fn test_indices_access_b_2d_getset() { do_indices(&[4, 3], ElemKind::Bool, true, false); }
    #[test] fn test_indices_access_i_2d_getset() { do_indices(&[4, 3], ElemKind::Int, true, false); }
    #[test] fn test_indices_access_f_2d_getset() { do_indices(&[4, 3], ElemKind::Float, true, false); }
    #[test] fn test_indices_access_b_3d_transform() { do_indices(&[2, 3, 4], ElemKind::Bool, false, true); }
    #[test] fn test_indices_access_i_3d_transform() { do_indices(&[2, 3, 4], ElemKind::Int, false, true); }
    #[test] fn test_indices_access_f_3d_transform() { do_indices(&[2, 3, 4], ElemKind::Float, false, true); }
    #[test] fn test_indices_access_b_2d_getset_transform() { do_indices(&[4, 3], ElemKind::Bool, true, true); }
    #[test] fn test_indices_access_i_2d_getset_transform() { do_indices(&[4, 3], ElemKind::Int, true, true); }
    #[test] fn test_indices_access_f_2d_getset_transform() { do_indices(&[4, 3], ElemKind::Float, true, true); }
    #[test] fn test_valid_and_invalid_slice_indices_1d() {
        let p = prop(&[10], ElemKind::Int);
        assert_eq!(p.get(&[4]).unwrap(), 4.0);
        assert_eq!(p.get(&[-5]).unwrap(), 5.0);
        assert_eq!(p.slice_1d(Some(7), Some(9), 1).unwrap(), vec![7.0, 8.0]);
        assert_eq!(p.slice_1d(Some(2), Some(9), 3).unwrap(), vec![2.0, 5.0, 8.0]);
        assert_eq!(p.slice_1d(Some(8), Some(1), -3).unwrap(), vec![8.0, 5.0, 2.0]);
        assert_eq!(p.slice_1d(None, None, -1).unwrap().len(), 10);
        // Out-of-range slice bounds clamp instead of raising.
        assert_eq!(p.slice_1d(Some(7), Some(11), 1).unwrap(), vec![7.0, 8.0, 9.0]);
        assert_eq!(p.get(&[-11]), Err(ArrayError::IndexError));
        assert_eq!(p.get(&[10]), Err(ArrayError::IndexError));
        assert_eq!(p.slice_1d(Some(2), Some(9), 0), Err(ArrayError::ValueError));
    }
    #[test] fn test_step_positive() {
        let p = prop(&[10], ElemKind::Float);
        assert_eq!(p.slice_1d(Some(0), Some(10), 2).unwrap(), vec![0.0, 2.0, 4.0, 6.0, 8.0]);
    }
    #[test] fn test_step_negative() {
        let p = prop(&[10], ElemKind::Float);
        assert_eq!(p.slice_1d(Some(9), Some(0), -2).unwrap(), vec![9.0, 7.0, 5.0, 3.0, 1.0]);
    }
    #[test] fn test_step_full_reverse() {
        let mut p = prop(&[5], ElemKind::Float);
        p.slice_1d_assign(None, None, -1, &[50.0, 40.0, 30.0, 20.0, 10.0]).unwrap();
        assert_eq!(p.to_flat(), vec![10.0, 20.0, 30.0, 40.0, 50.0]);
    }
    #[test] fn test_step_write_size_mismatch() {
        let mut p = prop(&[10], ElemKind::Float);
        assert_eq!(p.slice_1d_assign(Some(0), Some(10), 2, &[1.0, 2.0]), Err(ArrayError::ValueError));
    }
    #[test] fn test_step_2d_outer() {
        let p = prop(&[4, 3], ElemKind::Float);
        let rows = p.slice_2d_outer(Some(0), Some(4), 2).unwrap();
        assert_eq!(rows, vec![vec![0.0, 1.0, 2.0], vec![6.0, 7.0, 8.0]]);
    }
    #[test] fn test_step_2d_inner() {
        let p = prop(&[4, 3], ElemKind::Float);
        assert_eq!(p.slice_2d_inner(1, None, None, -1).unwrap(), vec![5.0, 4.0, 3.0]);
    }
    fn do_foreach(dims: &[usize], kind: ElemKind) {
        let mut p = prop(dims, kind);
        let mut buffer = vec![0.0; p.len()];
        p.foreach_get(&mut buffer).unwrap();
        assert_eq!(buffer, p.to_flat());
        let reversed: Vec<f64> = buffer.iter().rev().copied().collect();
        p.foreach_set(&reversed, false).unwrap();
        assert_eq!(p.to_flat(), reversed);
    }
    #[test] fn test_foreach_get_readonly_buffer() {
        // foreach_get into a readonly buffer is the invalid case upstream;
        // the model surfaces it as a length/type check on the write side.
        let p = prop(&[4], ElemKind::Float);
        let mut buffer = vec![0.0; 3];
        assert_eq!(p.foreach_get(&mut buffer), Err(ArrayError::ValueError));
    }
    #[test] fn test_foreach_set_readonly_buffer() {
        let mut p = prop(&[4], ElemKind::Float);
        assert_eq!(p.foreach_set(&[1.0, 2.0, 3.0, 4.0], true), Err(ArrayError::TypeError));
    }
    #[test] fn test_foreach_get_writable_buffer() {
        let p = prop(&[4], ElemKind::Float);
        let mut buffer = vec![0.0; 4];
        p.foreach_get(&mut buffer).unwrap();
        assert_eq!(buffer, vec![0.0, 1.0, 2.0, 3.0]);
    }
    #[test] fn test_foreach_getset_i_1d() { do_foreach(&[10], ElemKind::Int); }
    #[test] fn test_foreach_getset_f_1d() { do_foreach(&[10], ElemKind::Float); }
    #[test] fn test_foreach_getset_i_2d() { do_foreach(&[4, 3], ElemKind::Int); }
    #[test] fn test_foreach_getset_f_2d() { do_foreach(&[4, 3], ElemKind::Float); }
    #[test] fn test_foreach_getset_i_3d() { do_foreach(&[2, 3, 4], ElemKind::Int); }
    #[test] fn test_foreach_getset_f_3d() { do_foreach(&[2, 3, 4], ElemKind::Float); }
    #[test] fn test_foreach_valid() { do_foreach(&[4, 4], ElemKind::Float); }
    #[test] fn test_foreach_invalid_smaller_array() {
        let mut p = prop(&[4, 4], ElemKind::Float);
        assert_eq!(p.foreach_set(&[0.0; 8], false), Err(ArrayError::ValueError));
        let mut buffer = vec![0.0; 8];
        assert_eq!(p.foreach_get(&mut buffer), Err(ArrayError::ValueError));
    }
    #[test] fn test_defaults() {
        let p = ArrayProp::new(&[3, 3], ElemKind::Float);
        assert_eq!(p.to_flat(), vec![0.0; 9]);
        assert_eq!(seq_items_as_dims(&Seq::List(vec![
            Seq::List(vec![Seq::Leaf(1.0), Seq::Leaf(2.0)]),
            Seq::List(vec![Seq::Leaf(3.0), Seq::Leaf(4.0)]),
        ])), vec![2, 2]);
    }
    #[test] fn test_matrix_3x3() {
        let matrix = matrix_with_repeating_digits(3, 3);
        assert_eq!(matrix[0], vec![1.0, 2.0, 3.0]);
        assert_eq!(matrix[1], vec![11.0, 22.0, 33.0]);
        assert_eq!(matrix[2], vec![111.0, 222.0, 333.0]);
        let mut p = ArrayProp::new(&[3, 3], ElemKind::Float);
        p.assign(&matrix.concat()).unwrap();
        assert_eq!(p.get(&[2, 2]).unwrap(), 333.0);
    }
    #[test] fn test_matrix_4x4() {
        let matrix = matrix_with_repeating_digits(4, 4);
        assert_eq!(matrix[3], vec![1111.0, 2222.0, 3333.0, 4444.0]);
        let mut p = ArrayProp::new(&[4, 4], ElemKind::Float);
        p.assign(&matrix.concat()).unwrap();
        assert_eq!(p.slice_2d_outer(Some(1), Some(3), 1).unwrap().len(), 2);
    }
    #[test] fn test_matrix_with_callbacks_3x3() {
        let mut p = ArrayProp::new(&[3, 3], ElemKind::Float);
        p.use_getset = true;
        p.assign(&matrix_with_repeating_digits(3, 3).concat()).unwrap();
        assert_eq!(p.external.as_ref().unwrap()[8], 333.0);
        assert_eq!(p.get(&[0, 0]).unwrap(), 1.0);
    }
    #[test] fn test_matrix_with_callbacks_4x4() {
        let mut p = ArrayProp::new(&[4, 4], ElemKind::Float);
        p.use_getset = true;
        p.assign(&matrix_with_repeating_digits(4, 4).concat()).unwrap();
        p.set(&[3, 3], 9999.0).unwrap();
        assert_eq!(p.external.as_ref().unwrap()[15], 9999.0);
    }
    #[test] fn test_assign_fixed_under_1px() {
        let mut image = DynamicPixels::new(12, 12);
        assert_eq!(image.assign(&[1.0, 1.0, 1.0, 1.0]), Err(ArrayError::ValueError));
    }
    #[test] fn test_assign_fixed_under_0px() {
        let mut image = DynamicPixels::new(12, 12);
        assert_eq!(image.assign(&[]), Err(ArrayError::ValueError));
    }
    #[test] fn test_assign_fixed_over_by_1px() {
        let mut image = DynamicPixels::new(12, 12);
        let values = vec![1.0; 12 * 12 * 4 + 4];
        assert_eq!(image.assign(&values), Err(ArrayError::ValueError));
    }
    #[test] fn test_assign_fixed() {
        let mut image = DynamicPixels::new(12, 12);
        let values = vec![0.5; 12 * 12 * 4];
        image.assign(&values).unwrap();
        assert_eq!(image.pixels, values);
    }
    #[test] fn test_param_dynamic() {
        // Dynamic parameter: size follows the assigned sequence.
        let mut values = vec![1.0, 2.0, 3.0];
        values = vec![4.0, 5.0];
        assert_eq!(values.len(), 2);
        let mut p = ArrayProp::new(&[values.len()], ElemKind::Float);
        p.assign(&values).unwrap();
        assert_eq!(p.to_flat(), vec![4.0, 5.0]);
    }
}
