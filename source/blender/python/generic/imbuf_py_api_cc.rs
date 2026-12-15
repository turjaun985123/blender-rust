//! The `imbuf` image manipulation module and its types.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and the live image backend (codecs, file IO, scaling) are
//! named omissions in `STATUS`; no upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/imbuf_py_api.cc";
pub const ORIGINAL_LINES: u32 = 1888;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live image backend (IMB codecs, file IO, scaling/conversion)";

pub const MODULE_NAME: &str = "imbuf";
pub const TYPES_MODULE_NAME: &str = "imbuf.types";
pub const MODULE_METHODS: &[&str] = &[
    "new", "load", "load_from_buffer", "write", "write_to_buffer",
    "file_type_from_buffer",
];
pub const TYPE_NAME: &str = "ImBuf";
pub const BUFFER_TYPE_NAME: &str = "ImBufBuffer";
pub const FILE_TYPE_NAME: &str = "ImBufFileType";
pub const METHODS: &[&str] = &[
    "resize", "crop", "with_buffer", "convert_buffer_type", "free",
    "copy", "__copy__", "__deepcopy__",
];
pub const ATTRIBUTES: &[&str] = &[
    "size", "ppm", "filepath", "planes", "channels", "file_type",
    "quality", "compress", "buffer_type",
];
/// `ImBufFlags` bits: byte data is 1<<0, float data is 1<<5.
pub const FLAG_BYTE_DATA: i32 = 1 << 0;
pub const FLAG_FLOAT_DATA: i32 = 1 << 5;
pub const BUFFER_MODE_ITEMS: &[(i32, &str)] = &[
    (FLAG_BYTE_DATA, "BYTE"), (FLAG_FLOAT_DATA, "FLOAT"),
];
pub const FTYPE_NONE: i32 = 0;
pub const FTYPE_PNG: i32 = 1;
/// Default file type when writing to a buffer with none set.
pub const FTYPE_DEFAULT: i32 = FTYPE_PNG;
pub const TYPE_NONE_ID: &str = "NONE";
pub const FILE_MAX: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferType { Byte, Float }
impl BufferType {
    pub fn flag(&self) -> i32 {
        match self { BufferType::Byte => FLAG_BYTE_DATA,
                     BufferType::Float => FLAG_FLOAT_DATA }
    }
    pub fn id(&self) -> &'static str {
        match self { BufferType::Byte => "BYTE", BufferType::Float => "FLOAT" }
    }
    pub fn from_id(id: &str) -> Option<Self> {
        match id { "BYTE" => Some(BufferType::Byte),
                   "FLOAT" => Some(BufferType::Float), _ => None }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeMethod { Fast, Bilinear }
impl ResizeMethod {
    /// FAST is nearest-neighbour, BILINEAR is box filtering upstream.
    pub fn from_id(id: &str) -> Option<Self> {
        match id { "FAST" => Some(ResizeMethod::Fast),
                   "BILINEAR" => Some(ResizeMethod::Bilinear), _ => None }
    }
    pub fn scale_filter(&self) -> &'static str {
        match self { ResizeMethod::Fast => "Nearest",
                     ResizeMethod::Bilinear => "Box" }
    }
}

/// Stand-in image.
#[derive(Debug, Clone, PartialEq)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub color_mode_channels: i32,
    pub has_byte_data: bool,
    pub has_float_data: bool,
    pub flags: i32,
    pub ftype: i32,
    pub filepath: String,
    pub ppm: [f64; 2],
    pub quality: i32,
    pub compress: i32,
}
impl Default for ImBuf {
    fn default() -> Self {
        Self { x: 0, y: 0, channels: 4, color_mode_channels: 4,
               has_byte_data: true, has_float_data: false, flags: 0,
               ftype: FTYPE_NONE, filepath: String::new(),
               ppm: [0.0, 0.0], quality: 0, compress: 0 }
    }
}
impl ImBuf {
    /// Float takes precedence when both buffers are present.
    pub fn buffer_type(&self) -> Option<BufferType> {
        if self.has_float_data { Some(BufferType::Float) }
        else if self.has_byte_data { Some(BufferType::Byte) }
        else { None }
    }
    pub fn buffer_type_or_error(&self) -> Result<BufferType, &'static str> {
        self.buffer_type().ok_or("ImBuf has no pixel data")
    }
    /// Existing flags plus the bit matching the allocated buffer.
    pub fn write_flags(&self) -> i32 {
        self.flags | if self.has_float_data { FLAG_FLOAT_DATA }
                     else { FLAG_BYTE_DATA }
    }
    pub fn planes(&self) -> i32 { self.color_mode_channels * 8 }
}

/// File-type identifier lookup with the `"NONE"` fallback for unknown or
/// corrupt values (which also warns upstream).
pub fn ftype_to_id_with_fallback(ftype: i32,
                                 lookup: &dyn Fn(i32) -> Option<&'static str>)
    -> &'static str
{
    if ftype == FTYPE_NONE { return TYPE_NONE_ID; }
    lookup(ftype).unwrap_or(TYPE_NONE_ID)
}
pub fn ftype_from_string(s: &str,
                         lookup: &dyn Fn(&str) -> i32) -> Option<i32> {
    let ftype = lookup(s);
    if ftype == FTYPE_NONE && s != TYPE_NONE_ID { None } else { Some(ftype) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RectI { pub xmin: i32, pub ymin: i32, pub xmax: i32, pub ymax: i32 }
/// Clamp a region to image bounds (inverted ranges become zero area).
/// Returns false when the region covers the entire image.
pub fn region_sanitize(x: i32, y: i32, region: &mut RectI) -> bool {
    if region.xmin > region.xmax { std::mem::swap(&mut region.xmin, &mut region.xmax); }
    if region.ymin > region.ymax { std::mem::swap(&mut region.ymin, &mut region.ymax); }
    region.xmin = region.xmin.clamp(0, x);
    region.xmax = region.xmax.clamp(0, x);
    region.ymin = region.ymin.clamp(0, y);
    region.ymax = region.ymax.clamp(0, y);
    !((region.xmin == 0 && region.ymin == 0)
      && (region.xmax == x && region.ymax == y))
}

/// The Python wrapper: image plus exported-buffer count.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PyImBuf {
    pub ibuf: Option<ImBuf>,
    pub buffer_users: i32,
}
impl PyImBuf {
    pub fn valid_check(&self) -> Result<&ImBuf, String> {
        self.ibuf.as_ref().ok_or_else(||
            format!("ImBuf data of type {TYPE_NAME} has been freed"))
    }
    fn check_buffer_users(&self) -> Result<(), &'static str> {
        if self.buffer_users > 0 {
            Err("ImBuf cannot be modified while pixel buffers are exported")
        } else { Ok(()) }
    }
    pub fn resize(&mut self, size: (i32, i32), method: ResizeMethod)
        -> Result<ResizeMethod, String>
    {
        self.valid_check()?;
        self.check_buffer_users().map_err(str::to_string)?;
        if size.0 <= 0 || size.1 <= 0 {
            return Err(format!("resize: Image size cannot be below 1 ({}, {})",
                               size.0, size.1));
        }
        let ibuf = self.ibuf.as_mut().unwrap();
        ibuf.x = size.0;
        ibuf.y = size.1;
        Ok(method)
    }
    /// Crop bounds are inclusive; result size is `max - min + 1`.
    pub fn crop(&mut self, min: (i32, i32), max: (i32, i32))
        -> Result<(), String>
    {
        let ibuf = self.valid_check()?.clone();
        self.check_buffer_users().map_err(str::to_string)?;
        let ok = min.0 >= 0 && max.0 < ibuf.x && min.1 >= 0 && max.1 < ibuf.y
            && min.0 <= max.0 && min.1 <= max.1;
        if !ok { return Err("ImBuf crop min/max not in range".to_string()); }
        let ibuf = self.ibuf.as_mut().unwrap();
        ibuf.x = max.0 - min.0 + 1;
        ibuf.y = max.1 - min.1 + 1;
        Ok(())
    }
    pub fn copy(&self) -> Result<PyImBuf, String> {
        Ok(PyImBuf { ibuf: Some(self.valid_check()?.clone()),
                     buffer_users: 0 })
    }
    /// `__deepcopy__` accepts only an optional memo dict.
    pub fn deepcopy(&self, memo_is_dict_or_absent: bool)
        -> Result<PyImBuf, String>
    {
        if !memo_is_dict_or_absent {
            return Err("__deepcopy__: expected a dict memo".to_string());
        }
        self.copy()
    }
    pub fn with_buffer(&self, write: bool, region: Option<RectI>)
        -> Result<ImBufBuffer, String>
    {
        let ibuf = self.valid_check()?;
        let region = region.and_then(|mut r| {
            if region_sanitize(ibuf.x, ibuf.y, &mut r) { Some(r) } else { None }
        });
        Ok(ImBufBuffer { is_entered: false, writable: write, region })
    }
    /// Convert pixel buffer type; same type is a no-op, the previous
    /// buffer is freed.
    pub fn convert_buffer_type(&mut self, target: BufferType)
        -> Result<(), String>
    {
        self.check_buffer_users().map_err(str::to_string)?;
        let source = self.valid_check()?.buffer_type_or_error()
            .map_err(str::to_string)?;
        if source == target { return Ok(()); }
        let ibuf = self.ibuf.as_mut().unwrap();
        ibuf.has_byte_data = target == BufferType::Byte;
        ibuf.has_float_data = target == BufferType::Float;
        Ok(())
    }
    pub fn free(&mut self) -> Result<(), String> {
        self.check_buffer_users().map_err(str::to_string)?;
        self.ibuf = None;
        Ok(())
    }
    pub fn size(&self) -> Result<(i32, i32), String> {
        let i = self.valid_check()?;
        Ok((i.x, i.y))
    }
    pub fn set_ppm(&mut self, ppm: [f64; 2]) -> Result<(), String> {
        self.valid_check()?;
        if ppm[0] <= 0.0 || ppm[1] <= 0.0 {
            return Err("invalid ppm value".to_string());
        }
        self.ibuf.as_mut().unwrap().ppm = ppm;
        Ok(())
    }
    pub fn set_filepath(&mut self, filepath: &str) -> Result<(), String> {
        self.valid_check()?;
        if filepath.len() >= FILE_MAX {
            return Err(format!("filepath length over {}", FILE_MAX - 1));
        }
        self.ibuf.as_mut().unwrap().filepath = filepath.to_string();
        Ok(())
    }
    /// Quality/compress are clamped to 0..=100.
    pub fn set_quality(&mut self, quality: i32) -> Result<(), String> {
        self.valid_check()?;
        self.ibuf.as_mut().unwrap().quality = quality.clamp(0, 100);
        Ok(())
    }
    pub fn set_compress(&mut self, compress: i32) -> Result<(), String> {
        self.valid_check()?;
        self.ibuf.as_mut().unwrap().compress = compress.clamp(0, 100);
        Ok(())
    }
    pub fn set_file_type(&mut self, id: &str,
                         lookup: &dyn Fn(&str) -> i32) -> Result<(), String> {
        self.valid_check()?;
        let ftype = ftype_from_string(id, lookup)
            .ok_or_else(|| format!("unknown file type: '{id:.200}'"))?;
        self.ibuf.as_mut().unwrap().ftype = ftype;
        Ok(())
    }
    pub fn repr(&self, address: usize) -> String {
        match &self.ibuf {
            Some(i) => format!(
                "<imbuf: address={address:#x}, filepath='{}', size=({}, {})>",
                i.filepath, i.x, i.y),
            None => "<imbuf: address=0x0>".to_string(),
        }
    }
}

/// Buffer context manager state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ImBufBuffer {
    pub is_entered: bool,
    pub writable: bool,
    pub region: Option<RectI>,
}
/// Memoryview description yielded on enter: `(height, width, channels)`,
/// byte buffers always 4 channels of `"B"`, float buffers the image
/// channel count (or 4) of `"f"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BufferView {
    pub shape: [isize; 3],
    pub strides: [isize; 3],
    pub offset: isize,
    pub itemsize: isize,
    pub format: &'static str,
    pub readonly: bool,
    pub len: isize,
}
impl ImBufBuffer {
    pub fn enter(&mut self, py_ibuf: &mut PyImBuf)
        -> Result<BufferView, String>
    {
        if self.is_entered {
            return Err("ImBufBuffer context is already entered".to_string());
        }
        let ibuf = py_ibuf.valid_check()?.clone();
        let buffer_type = ibuf.buffer_type_or_error().map_err(str::to_string)?;
        let is_byte = buffer_type == BufferType::Byte;
        let channels: isize = if is_byte { 4 }
            else if ibuf.channels != 0 { ibuf.channels as isize } else { 4 };
        let itemsize: isize = if is_byte { 1 } else { 4 };
        // The image may have been resized/cropped since creation.
        let region = self.region.and_then(|mut r| {
            if region_sanitize(ibuf.x, ibuf.y, &mut r) { Some(r) } else { None }
        });
        let (mut shape, mut offset) = ([ibuf.y as isize, ibuf.x as isize, channels], 0);
        if let Some(r) = region {
            shape[0] = (r.ymax - r.ymin) as isize;
            shape[1] = (r.xmax - r.xmin) as isize;
            offset = (r.ymin as isize * ibuf.x as isize + r.xmin as isize)
                * channels * itemsize;
        }
        let strides = [ibuf.x as isize * channels * itemsize,
                       channels * itemsize, itemsize];
        self.is_entered = true;
        py_ibuf.buffer_users += 1;
        Ok(BufferView {
            shape, strides, offset, itemsize,
            format: if is_byte { "B" } else { "f" },
            readonly: !self.writable,
            len: shape[0] * shape[1] * shape[2] * itemsize,
        })
    }
    pub fn exit(&mut self, py_ibuf: &mut PyImBuf) {
        if self.is_entered {
            self.is_entered = false;
            py_ibuf.buffer_users -= 1;
            debug_assert!(py_ibuf.buffer_users >= 0);
        }
    }
    pub fn repr(&self, ibuf: Option<&ImBuf>) -> String {
        match ibuf {
            Some(i) => format!("<ImBufBuffer: size=({}, {}), entered={}>",
                               i.x, i.y, self.is_entered as i32),
            None => "<ImBufBuffer: invalid>".to_string(),
        }
    }
}

/// File-type info object (`imbuf.file_types` values).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImBufFileType {
    pub ftype: i32,
    pub id: String,
    pub file_extensions: Vec<String>,
    pub read_capabilities: i32,
    pub write_capabilities: i32,
}
pub const CAPABILITY_FILE: i32 = 1;
pub const CAPABILITY_MEMORY: i32 = 2;
impl ImBufFileType {
    pub fn has_read_file(&self) -> bool {
        self.read_capabilities & CAPABILITY_FILE != 0
    }
    pub fn has_write_file(&self) -> bool {
        self.write_capabilities & CAPABILITY_FILE != 0
    }
    pub fn has_read_memory(&self) -> bool {
        self.read_capabilities & CAPABILITY_MEMORY != 0
    }
    pub fn has_write_memory(&self) -> bool {
        self.write_capabilities & CAPABILITY_MEMORY != 0
    }
    pub fn repr(&self) -> String {
        format!("<ImBufFileType: id='{}'>", self.id)
    }
    pub fn hash(&self) -> i32 { self.ftype }
}

/// `new(size, *, planes=32, buffer_type='BYTE')`.
pub fn new_image(size: (i32, i32), planes: i32, buffer_type: BufferType)
    -> Result<PyImBuf, String>
{
    if size.0 <= 0 || size.1 <= 0 {
        return Err(format!("new: Image size cannot be below 1 ({}, {})",
                           size.0, size.1));
    }
    let color_mode_channels = match planes {
        8 => 1, 16 => 2, 24 => 3, 32 => 4,
        _ => return Err(format!(
            "new: planes must be 8, 16, 24 or 32, got {planes}")),
    };
    Ok(PyImBuf {
        ibuf: Some(ImBuf {
            x: size.0, y: size.1, color_mode_channels,
            channels: color_mode_channels,
            has_byte_data: buffer_type == BufferType::Byte,
            has_float_data: buffer_type == BufferType::Float,
            flags: buffer_type.flag(),
            ..ImBuf::default()
        }),
        buffer_users: 0,
    })
}
/// Load flags request both byte and float data.
pub const LOAD_FLAGS: i32 = FLAG_BYTE_DATA | FLAG_FLOAT_DATA;
pub fn load_error_open(filepath: &str, os_error: &str) -> String {
    format!("load: {os_error}, failed to open file '{filepath}'")
}
pub fn load_error_format(filepath: &str) -> String {
    format!("load: Unable to recognize image format for file '{filepath}'")
}
/// Write capability checks and filepath fallback.
pub fn write_target<'a>(image: &'a PyImBuf, filepath: Option<&'a str>,
                        can_write_file: bool, ftype_id: &str)
    -> Result<&'a str, String>
{
    let ibuf = image.valid_check()?;
    if !can_write_file {
        return Err(format!(
            "write: file type '{ftype_id:.200}' does not support writing to a file"));
    }
    Ok(filepath.unwrap_or(&ibuf.filepath))
}
/// `write_to_buffer` works on a copy so the original ftype is not
/// mutated; a missing ftype defaults to PNG on the copy.
pub fn write_to_buffer_ftype(image: &PyImBuf, can_write_memory: bool,
                             ftype_id: &str) -> Result<i32, String> {
    let ibuf = image.valid_check()?;
    if !can_write_memory {
        return Err(format!(
            "write_to_buffer: file type '{ftype_id:.200}' does not support \
             writing to memory"));
    }
    Ok(if ibuf.ftype == FTYPE_NONE { FTYPE_DEFAULT } else { ibuf.ftype })
}
/// `file_type_from_buffer`: `None` when unrecognized.
pub fn file_type_from_buffer(detected: i32) -> Option<i32> {
    if detected == FTYPE_NONE { None } else { Some(detected) }
}
/// Module init: `types` submodule plus a read-only `file_types` dict
/// covering every ftype id that has a name.
pub fn file_types_dict(ids: &[(i32, Option<&str>)]) -> Vec<(String, i32)> {
    ids.iter().filter_map(|(ftype, id)| {
        let id = if *ftype == FTYPE_NONE { Some(TYPE_NONE_ID) } else { *id };
        id.map(|id| (id.to_string(), *ftype))
    }).collect()
}
pub fn types_module_types() -> [&'static str; 3] {
    [TYPE_NAME, BUFFER_TYPE_NAME, FILE_TYPE_NAME]
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn new_and_attrs() {
        let mut img = new_image((4, 2), 24, BufferType::Float).unwrap();
        assert_eq!(img.size(), Ok((4, 2)));
        assert_eq!(img.ibuf.as_ref().unwrap().planes(), 24);
        assert!(new_image((0, 2), 32, BufferType::Byte).is_err());
        assert!(new_image((4, 2), 12, BufferType::Byte).is_err());
        img.set_quality(250).unwrap();
        assert_eq!(img.ibuf.as_ref().unwrap().quality, 100);
        assert!(img.set_ppm([0.0, 1.0]).is_err());
    }
    #[test] fn buffer_context() {
        let mut img = new_image((4, 2), 32, BufferType::Byte).unwrap();
        let mut ctx = img.with_buffer(true, None).unwrap();
        let view = ctx.enter(&mut img).unwrap();
        assert_eq!(view.shape, [2, 4, 4]);
        assert_eq!(view.format, "B");
        assert!(img.resize((2, 2), ResizeMethod::Fast).is_err());
        ctx.exit(&mut img);
        assert!(img.resize((2, 2), ResizeMethod::Bilinear).is_ok());
    }
    #[test] fn region_and_ftype() {
        let mut r = RectI { xmin: -1, ymin: 0, xmax: 99, ymax: 2 };
        assert!(!region_sanitize(4, 2, &mut r));
        assert_eq!((r.xmin, r.xmax), (0, 4));
        assert_eq!(ftype_from_string("NONE", &|_| 0), Some(0));
        assert_eq!(ftype_from_string("XYZ", &|_| 0), None);
        assert_eq!(file_type_from_buffer(0), None);
    }
}
