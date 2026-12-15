//! `gpu.types.Buffer`: typed multi-dimensional buffer for GPU calls.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and live GPU backend are named omissions in `STATUS`; no
//! upstream C++ is copied. The buffer protocol is enabled upstream.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_buffer.cc";
pub const ORIGINAL_LINES: u32 = 824;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPU_texture_dataformat_size)";

pub const TYPE_NAME: &str = "Buffer";
pub const METHODS: &[&str] = &["to_list"];
pub const ATTRIBUTES: &[&str] = &["dimensions"];
pub const MAX_DIMENSIONS: usize = 64;
pub const BUFFER_PROTOCOL: bool = true;
// eGPUDataFormat values exposed to Python.
pub const DATA_FLOAT: i32 = 0;
pub const DATA_INT: i32 = 2;
pub const DATA_UINT: i32 = 3;
pub const DATA_UBYTE: i32 = 4;
pub const DATA_UINT_24_8: i32 = 5;
pub const DATA_10_11_11_REV: i32 = 6;
pub fn dataformat_value(id: &str) -> Option<i32> {
    [("FLOAT", DATA_FLOAT), ("INT", DATA_INT), ("UINT", DATA_UINT),
     ("UBYTE", DATA_UBYTE), ("UINT_24_8", DATA_UINT_24_8),
     ("10_11_11_REV", DATA_10_11_11_REV)]
        .iter().find(|(n, _)| *n == id).map(|(_, v)| *v)
}
pub fn dataformat_id(value: i32) -> Option<&'static str> {
    [(DATA_FLOAT, "FLOAT"), (DATA_INT, "INT"), (DATA_UINT, "UINT"),
     (DATA_UBYTE, "UBYTE"), (DATA_UINT_24_8, "UINT_24_8"),
     (DATA_10_11_11_REV, "10_11_11_REV")]
        .iter().find(|(v, _)| *v == value).map(|(_, n)| *n)
}
/// `struct`-style format character for the buffer protocol.
pub fn format_str(format: i32) -> Option<&'static str> {
    match format {
        DATA_FLOAT => Some("f"),
        DATA_INT => Some("i"),
        DATA_UINT | DATA_UINT_24_8 | DATA_10_11_11_REV => Some("I"),
        DATA_UBYTE => Some("B"),
        _ => None,
    }
}
pub fn dataformat_size(format: i32) -> usize {
    match format { DATA_UBYTE => 1, _ => 4 }
}

pub fn dimensions_tot_elem(shape: &[isize]) -> isize {
    shape.iter().product()
}
pub fn dimensions_tot_len_compare(a: &[isize], b: &[isize])
    -> Result<(), &'static str>
{
    if dimensions_tot_elem(a) != dimensions_tot_elem(b) {
        Err("array size does not match")
    } else { Ok(()) }
}
/// Shape from an int or a sequence of ints, each at least 1, at most
/// `MAX_DIMENSIONS` of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShapeInput { Int(isize), Seq(Vec<Option<isize>>), Other(String) }
pub fn pyobj_as_shape(input: &ShapeInput) -> Result<Vec<isize>, String> {
    match input {
        ShapeInput::Int(v) => {
            if *v < 1 {
                Err("dimension must be greater than or equal to 1".to_string())
            } else { Ok(vec![*v]) }
        }
        ShapeInput::Seq(items) => {
            if items.len() > MAX_DIMENSIONS {
                return Err(format!("too many dimensions, max is {MAX_DIMENSIONS}"));
            }
            if items.is_empty() {
                return Err("sequence must have at least one dimension".to_string());
            }
            let mut shape = Vec::with_capacity(items.len());
            for (i, item) in items.iter().enumerate() {
                let v = item.ok_or_else(|| format!(
                    "invalid dimension {i}, expected an int, not a float"))?;
                if v < 1 {
                    return Err(
                        "dimension must be greater than or equal to 1".to_string());
                }
                shape.push(v);
            }
            Ok(shape)
        }
        ShapeInput::Other(t) => Err(format!(
            "invalid second argument expected a sequence or an int, not a {t}")),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scalar { Float(f32), Int(i32), UInt(u32), Byte(u8) }
/// Stand-in buffer. `parent` set means the storage is borrowed from a
/// parent object (sub-buffer or buffer-protocol source) and not freed
/// here; otherwise owned and zero-initialized on creation.
#[derive(Debug, Clone, PartialEq)]
pub struct GpuBuffer {
    pub parent: Option<String>,
    pub format: i32,
    pub shape: Vec<isize>,
    pub data: Vec<Scalar>,
}
impl GpuBuffer {
    fn zero(format: i32) -> Scalar {
        match format {
            DATA_FLOAT => Scalar::Float(0.0),
            DATA_INT => Scalar::Int(0),
            DATA_UBYTE => Scalar::Byte(0),
            _ => Scalar::UInt(0),
        }
    }
    pub fn create(format: i32, shape: &[isize], parent: Option<String>,
                  data: Option<Vec<Scalar>>) -> Self {
        let len = dimensions_tot_elem(shape).max(0) as usize;
        Self { parent, format, shape: shape.to_vec(),
               data: data.unwrap_or_else(|| vec![Self::zero(format); len]) }
    }
    pub fn size_bytes(&self) -> usize {
        dimensions_tot_elem(&self.shape).max(0) as usize
            * dataformat_size(self.format)
    }
    pub fn len(&self) -> isize { self.shape[0] }
    pub fn is_gc(&self) -> bool { self.parent.is_some() }
    fn row_len(&self) -> usize {
        dimensions_tot_elem(&self.shape[1..]).max(0) as usize
    }
    /// Sequence item: a scalar for 1D, a sub-buffer view otherwise.
    pub fn item(&self, i: isize) -> Result<BufferItem, &'static str> {
        if i >= self.shape[0] || i < 0 {
            return Err("array index out of range");
        }
        if self.shape.len() == 1 {
            Ok(BufferItem::Scalar(self.data[i as usize]))
        } else {
            let row = self.row_len();
            Ok(BufferItem::Sub(GpuBuffer {
                parent: Some("parent".to_string()),
                format: self.format,
                shape: self.shape[1..].to_vec(),
                data: self.data[i as usize * row..(i as usize + 1) * row].to_vec(),
            }))
        }
    }
    pub fn to_list(&self) -> Vec<BufferItem> {
        (0..self.shape[0]).map(|i| self.item(i).unwrap()).collect()
    }
    pub fn to_list_recursive(&self) -> NestedList {
        if self.shape.len() > 1 {
            NestedList::List((0..self.shape[0]).map(|i| {
                match self.item(i).unwrap() {
                    BufferItem::Sub(sub) => sub.to_list_recursive(),
                    BufferItem::Scalar(s) => NestedList::Scalar(s),
                }
            }).collect())
        } else {
            NestedList::List(self.data.iter()
                .map(|s| NestedList::Scalar(*s)).collect())
        }
    }
    pub fn dimensions(&self) -> &[isize] { &self.shape }
    /// Reshape is allowed only when the total element count is unchanged.
    pub fn set_dimensions(&mut self, input: &ShapeInput) -> Result<(), String> {
        let shape = pyobj_as_shape(input)?;
        dimensions_tot_len_compare(&shape, &self.shape)
            .map_err(str::to_string)?;
        self.shape = shape;
        Ok(())
    }
    pub fn repr(&self) -> String {
        format!("Buffer({}, {:?})",
                dataformat_id(self.format).unwrap_or("FLOAT"),
                self.to_list_recursive())
    }
    /// Slice assignment with clamped bounds; exact size match required.
    /// Note the upstream size-mismatch message swaps expected/given.
    pub fn assign_slice(&mut self, begin: isize, end: isize,
                        values: &AssignInput) -> Result<(), String> {
        let begin = begin.max(0).min(end.min(self.shape[0]));
        let end = end.min(self.shape[0]).max(begin);
        let items = match values {
            AssignInput::Seq(items) => items,
            AssignInput::Other(t) => return Err(format!(
                "buffer[:] = value, invalid assignment. Expected a \
                 sequence, not an {t} type")),
        };
        if items.len() as isize != end - begin {
            return Err(format!(
                "buffer[:] = value, size mismatch in assignment. \
                 Expected: {} (given: {})", items.len(), end - begin));
        }
        for (offset, item) in items.iter().enumerate() {
            self.assign_item(begin + offset as isize, item)?;
        }
        Ok(())
    }
    pub fn assign_item(&mut self, i: isize, value: &AssignInput)
        -> Result<(), String>
    {
        if i >= self.shape[0] || i < 0 {
            return Err("array assignment index out of range".to_string());
        }
        if self.shape.len() != 1 {
            // Assign into the row via a temporary sub-buffer, then copy back.
            let row_len = self.row_len();
            let mut row = match self.item(i).map_err(str::to_string)? {
                BufferItem::Sub(sub) => sub,
                BufferItem::Scalar(_) => unreachable!(),
            };
            row.assign_slice(0, self.shape[1], value)?;
            self.data[i as usize * row_len..(i as usize + 1) * row_len]
                .copy_from_slice(&row.data);
            return Ok(());
        }
        let scalar = match (self.format, value) {
            (DATA_FLOAT, AssignInput::Float(v)) => Scalar::Float(*v as f32),
            (DATA_INT, AssignInput::Int(v)) => Scalar::Int(*v as i32),
            (DATA_UBYTE, AssignInput::Int(v)) => Scalar::Byte(*v as u8),
            (_, AssignInput::Int(v)) => Scalar::UInt(*v as u32),
            _ => return Err(match self.format {
                DATA_FLOAT => "Expected floats".to_string(),
                DATA_UINT | DATA_UINT_24_8 | DATA_10_11_11_REV =>
                    "Expected unsigned ints".to_string(),
                _ => "Expected ints".to_string(),
            }),
        };
        self.data[i as usize] = scalar;
        Ok(())
    }
    /// Mapping subscript: negative indices wrap; slices need step 1 and
    /// return a list (empty tuple upstream when length is not positive).
    pub fn subscript(&self, key: &SubscriptKey)
        -> Result<SubscriptResult, String>
    {
        match key {
            SubscriptKey::Index(i) => {
                let i = if *i < 0 { i + self.shape[0] } else { *i };
                self.item(i).map(SubscriptResult::Item)
                    .map_err(str::to_string)
            }
            SubscriptKey::Slice { start, stop, step } => {
                if *step != 1 {
                    return Err("slice steps not supported with vectors"
                               .to_string());
                }
                let begin = (*start).max(0).min(self.shape[0]);
                let end = (*stop).min(self.shape[0]).max(begin);
                Ok(SubscriptResult::List(
                    (begin..end).map(|i| self.item(i).unwrap()).collect()))
            }
            SubscriptKey::Other(t) => Err(format!(
                "buffer indices must be integers, not {t}")),
        }
    }
    pub fn assign_subscript(&mut self, key: &SubscriptKey,
                            value: &AssignInput) -> Result<(), String> {
        match key {
            SubscriptKey::Index(i) => {
                let i = if *i < 0 { i + self.shape[0] } else { *i };
                self.assign_item(i, value)
            }
            SubscriptKey::Slice { start, stop, step } => {
                if *step != 1 {
                    return Err("slice steps not supported with vectors"
                               .to_string());
                }
                self.assign_slice(*start, *stop, value)
            }
            SubscriptKey::Other(t) => Err(format!(
                "buffer indices must be integers, not {t}")),
        }
    }
    /// Buffer-protocol view: writable, format/shape/strides on request.
    pub fn get_buffer(&self, want_format: bool, want_nd: bool,
                      want_strides: bool) -> BufferView {
        BufferView {
            len: self.size_bytes(),
            readonly: false,
            itemsize: dataformat_size(self.format),
            format: if want_format { format_str(self.format) } else { None },
            shape: if want_nd { Some(self.shape.clone()) } else { None },
            strides: if want_strides {
                Some(strides_calc(self.format, &self.shape))
            } else { None },
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum BufferItem { Scalar(Scalar), Sub(GpuBuffer) }
#[derive(Debug, Clone, PartialEq)]
pub enum NestedList { Scalar(Scalar), List(Vec<NestedList>) }
#[derive(Debug, Clone, PartialEq)]
pub enum AssignInput {
    Float(f64), Int(i64), Seq(Vec<AssignInput>), Other(String),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubscriptKey {
    Index(isize),
    Slice { start: isize, stop: isize, step: isize },
    Other(String),
}
#[derive(Debug, Clone, PartialEq)]
pub enum SubscriptResult { Item(BufferItem), List(Vec<BufferItem>) }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferView {
    pub len: usize,
    pub readonly: bool,
    pub itemsize: usize,
    pub format: Option<&'static str>,
    pub shape: Option<Vec<isize>>,
    pub strides: Option<Vec<isize>>,
}
pub fn strides_calc(format: i32, shape: &[isize]) -> Vec<isize> {
    let mut strides = vec![0; shape.len()];
    let mut stride = dataformat_size(format) as isize;
    for i in (0..shape.len()).rev() {
        strides[i] = stride;
        stride *= shape[i];
    }
    strides
}
/// `Buffer(format, dimensions, data=None)`: no keyword arguments;
/// `UINT_24_8` warns deprecated. Buffer-protocol data is borrowed after
/// a total-size check; sequence data is assigned element-wise.
pub fn new_buffer(gpu_is_init: bool, format_id: &str,
                  dimensions: &ShapeInput, has_keywords: bool,
                  init: Option<&AssignInput>, init_is_buffer: bool,
                  init_shape: Option<&[isize]>)
    -> Result<(GpuBuffer, Option<&'static str>), String>
{
    if !gpu_is_init {
        return Err("GPU functions for drawing requires the gpu module to be \
                    initialized. See gpu.init.".to_string());
    }
    if has_keywords {
        return Err("Buffer(): takes no keyword args".to_string());
    }
    let format = dataformat_value(format_id).ok_or_else(||
        format!("expected a string in ['FLOAT', 'INT', 'UINT', 'UBYTE', \
                 'UINT_24_8', '10_11_11_REV'], got '{format_id}'"))?;
    let warning = if format == DATA_UINT_24_8 {
        Some("`UINT_24_8` is deprecated, use `FLOAT` instead")
    } else { None };
    let shape = pyobj_as_shape(dimensions)?;
    if init_is_buffer {
        if let Some(init_shape) = init_shape {
            dimensions_tot_len_compare(&shape, init_shape)
                .map_err(str::to_string)?;
        }
        return Ok((GpuBuffer::create(format, &shape,
                                     Some("init".to_string()), None),
                   warning));
    }
    let mut buffer = GpuBuffer::create(format, &shape, None, None);
    if let Some(init) = init {
        buffer.assign_slice(0, shape[0], init)?;
    }
    Ok((buffer, warning))
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn shapes() {
        assert_eq!(pyobj_as_shape(&ShapeInput::Int(3)), Ok(vec![3]));
        assert!(pyobj_as_shape(&ShapeInput::Int(0)).is_err());
        assert!(pyobj_as_shape(&ShapeInput::Seq(vec![])).is_err());
        assert_eq!(format_str(DATA_UBYTE), Some("B"));
        assert_eq!(strides_calc(DATA_FLOAT, &[2, 3]), vec![12, 4]);
    }
    #[test] fn buffer_ops() {
        let (mut buf, warn) = new_buffer(
            true, "FLOAT", &ShapeInput::Seq(vec![Some(2), Some(2)]), false,
            Some(&AssignInput::Seq(vec![
                AssignInput::Seq(vec![AssignInput::Float(1.0),
                                      AssignInput::Float(2.0)]),
                AssignInput::Seq(vec![AssignInput::Float(3.0),
                                      AssignInput::Float(4.0)])])),
            false, None).unwrap();
        assert!(warn.is_none());
        assert_eq!(buf.size_bytes(), 16);
        assert_eq!(buf.len(), 2);
        buf.set_dimensions(&ShapeInput::Int(4)).unwrap();
        assert_eq!(buf.dimensions(), [4]);
        assert!(buf.set_dimensions(&ShapeInput::Int(5)).is_err());
        match buf.subscript(&SubscriptKey::Index(-1)).unwrap() {
            SubscriptResult::Item(BufferItem::Scalar(Scalar::Float(v))) =>
                assert_eq!(v, 4.0),
            other => panic!("unexpected {other:?}"),
        }
        assert!(buf.subscript(&SubscriptKey::Slice {
            start: 0, stop: 2, step: 2 }).is_err());
    }
    #[test] fn deprecated_format() {
        let (_, warn) = new_buffer(true, "UINT_24_8", &ShapeInput::Int(1),
                                   false, None, false, None).unwrap();
        assert!(warn.is_some());
        assert!(new_buffer(true, "FLOAT", &ShapeInput::Int(1), true,
                           None, false, None).is_err());
    }
}
