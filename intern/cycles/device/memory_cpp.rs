//! Rust port of `intern/cycles/device/memory.cpp`: device-memory
//! construction/free/copy dispatch, sub-pointers, and image memory
//! with its data-type mapping and log naming. Device operations are
//! recorded as actions over stand-in pointers.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/memory.cpp";
pub const ORIGINAL_LINES: u32 = 318;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryType {
    ReadOnly,
    ReadWrite,
    DeviceOnly,
    Global,
    ImageTexture,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataType {
    Uchar,
    Uint16,
    Float,
    Half,
}

pub const fn datatype_size(datatype: DataType) -> usize {
    match datatype {
        DataType::Uchar => 1,
        DataType::Uint16 | DataType::Half => 2,
        DataType::Float => 4,
    }
}

/// Image pixel formats, in the original's enumeration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageDataType {
    Float4,
    Byte4,
    Half4,
    Float,
    Byte,
    Half,
    Ushort4,
    Ushort,
    NanovdbFloat,
    NanovdbFloat3,
    NanovdbFloat4,
    NanovdbFpn,
    NanovdbFp16,
    NanovdbEmpty,
}

/// Short format name used in image log names.
pub fn name_from_type(kind: ImageDataType) -> &'static str {
    match kind {
        ImageDataType::Float4 => "float4",
        ImageDataType::Byte4 => "byte4",
        ImageDataType::Half4 => "half4",
        ImageDataType::Float => "float",
        ImageDataType::Byte => "byte",
        ImageDataType::Half => "half",
        ImageDataType::Ushort4 => "ushort4",
        ImageDataType::Ushort => "ushort",
        ImageDataType::NanovdbFloat => "nanovdb_float",
        ImageDataType::NanovdbFloat3 => "nanovdb_float3",
        ImageDataType::NanovdbFloat4 => "nanovdb_float4",
        ImageDataType::NanovdbFpn => "nanovdb_fpn",
        ImageDataType::NanovdbFp16 => "nanovdb_fp16",
        ImageDataType::NanovdbEmpty => "nanovdb_empty",
    }
}

/// (data type, elements per pixel) for an image format. NanoVDB
/// volumes are opaque byte streams.
pub fn image_data_layout(kind: ImageDataType) -> (DataType, usize) {
    match kind {
        ImageDataType::Float4 => (DataType::Float, 4),
        ImageDataType::Float => (DataType::Float, 1),
        ImageDataType::Byte4 => (DataType::Uchar, 4),
        ImageDataType::Half4 => (DataType::Half, 4),
        ImageDataType::Half => (DataType::Half, 1),
        ImageDataType::Ushort4 => (DataType::Uint16, 4),
        ImageDataType::Ushort => (DataType::Uint16, 1),
        _ => (DataType::Uchar, 1),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceMemory {
    pub name: Option<String>,
    pub data_type: DataType,
    pub data_elements: usize,
    pub data_size: usize,
    pub device_size: usize,
    pub data_width: usize,
    pub data_height: usize,
    pub memory_type: MemoryType,
    pub device_id: i32,
    pub device_is_cpu: bool,
    pub device_pointer: u64,
    pub host_pointer: u64,
    pub shared_pointer: u64,
    pub shared_counter: i32,
    pub flags: u32,
    pub actions: Vec<String>,
    original: (i32, usize, u64),
}

impl DeviceMemory {
    pub fn new(device_id: i32, name: Option<&str>, memory_type: MemoryType, flags: u32) -> Self {
        Self {
            name: name.map(str::to_string),
            data_type: DataType::Uchar,
            data_elements: 1,
            data_size: 0,
            device_size: 0,
            data_width: 0,
            data_height: 0,
            memory_type,
            device_id,
            device_is_cpu: false,
            device_pointer: 0,
            host_pointer: 0,
            shared_pointer: 0,
            shared_counter: 0,
            flags,
            actions: Vec::new(),
            original: (0, 0, 0),
        }
    }

    pub fn memory_size(&self) -> usize {
        self.data_size * self.data_elements * datatype_size(self.data_type)
    }
    pub fn global_name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub fn log_name(&self) -> String {
        self.name.clone().unwrap_or_else(|| "unknown".to_string())
    }

    /// Host allocation through the device; zero size allocates
    /// nothing, failure is an allocation error.
    pub fn host_alloc(&mut self, size: usize, device_allocates: bool) -> Result<u64, &'static str> {
        if size == 0 {
            return Ok(0);
        }
        if !device_allocates {
            return Err("bad_alloc");
        }
        self.actions.push(format!("host_alloc({size})"));
        self.host_pointer = 0xA000;
        Ok(self.host_pointer)
    }

    /// Free host and device together. A host pointer that is the
    /// shared pointer is not freed separately.
    pub fn host_and_device_free(&mut self) {
        if self.host_pointer != 0 {
            if self.host_pointer != self.shared_pointer {
                self.actions.push(format!("host_free({})", self.memory_size()));
            }
            self.host_pointer = 0;
        }
        if self.device_pointer != 0 {
            self.actions.push("mem_free".into());
            self.device_pointer = 0;
        }
        self.data_size = 0;
        self.data_width = 0;
        self.data_height = 0;
    }

    /// Free only the host buffer, leaving the device allocation.
    pub fn host_only_free(&mut self) {
        if self.host_pointer != 0 && self.host_pointer != self.shared_pointer {
            self.actions.push(format!("host_free({})", self.memory_size()));
            self.host_pointer = 0;
        }
    }

    pub fn device_alloc(&mut self) {
        assert!(self.device_pointer == 0);
        assert!(self.memory_type != MemoryType::ImageTexture);
        assert!(self.memory_type != MemoryType::Global);
        self.actions.push("mem_alloc".into());
        self.device_pointer = 0xD000;
    }
    /// Copies only happen when there is host data to copy.
    pub fn device_copy_to(&mut self) {
        if self.host_pointer != 0 {
            self.actions.push("mem_copy_to".into());
        }
    }
    pub fn device_move_to_host(&mut self) {
        if self.host_pointer != 0 {
            self.actions.push("mem_move_to_host".into());
        }
    }
    pub fn device_copy_from(&mut self, y: usize, w: usize, h: usize, elem: usize) {
        assert!(self.memory_type != MemoryType::ImageTexture);
        assert!(self.memory_type != MemoryType::ReadOnly);
        self.actions.push(format!("mem_copy_from(y={y}, w={w}, h={h}, elem={elem})"));
    }
    pub fn device_copy_merged_bitmap_from(&mut self, y: usize, w: usize, h: usize) {
        self.actions.push(format!("mem_or_from_device(y={y}, w={w}, h={h})"));
    }
    pub fn device_zero(&mut self) {
        if self.data_size != 0 {
            self.actions.push("mem_zero".into());
        }
    }
    pub fn device_is_cpu(&self) -> bool {
        self.device_is_cpu
    }

    pub fn swap_device(&mut self, new_device_id: i32, new_size: usize, new_ptr: u64) {
        self.original = (self.device_id, self.device_size, self.device_pointer);
        self.device_id = new_device_id;
        self.device_size = new_size;
        self.device_pointer = new_ptr;
    }
    pub fn restore_device(&mut self) {
        (self.device_id, self.device_size, self.device_pointer) = self.original;
    }
    pub fn is_resident(&self, sub_device_id: i32) -> bool {
        self.device_pointer != 0 && self.device_id == sub_device_id
    }
    pub fn is_shared(&self, _sub_device_id: i32) -> bool {
        self.shared_pointer != 0
    }

    /// Destruction requires shared memory already released.
    pub fn check_destroyable(&self) -> bool {
        self.shared_pointer == 0 && self.shared_counter == 0
    }
}

/// Sub-pointer into existing memory; dropping frees it on the device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceSubPtr {
    pub device_id: i32,
    pub ptr: u64,
    pub freed: bool,
}

impl DeviceSubPtr {
    pub fn new(mem: &DeviceMemory, offset: usize, _size: usize) -> Self {
        Self { device_id: mem.device_id, ptr: mem.device_pointer + offset as u64, freed: false }
    }
    pub fn get(&self) -> u64 {
        self.ptr
    }
    pub fn destroy(&mut self) -> &'static str {
        self.freed = true;
        "mem_free_sub_ptr"
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceImage {
    pub base: DeviceMemory,
    pub image_info_id: u32,
    pub image_data_type: ImageDataType,
    pub interpolation: i32,
    pub extension: i32,
    pub inv_width: f32,
    pub inv_height: f32,
}

impl DeviceImage {
    pub fn new(
        device_id: i32,
        name: &str,
        image_info_id: u32,
        image_data_type: ImageDataType,
        interpolation: i32,
        extension: i32,
    ) -> Self {
        let mut base = DeviceMemory::new(device_id, Some(name), MemoryType::ImageTexture, 0);
        let (data_type, elements) = image_data_layout(image_data_type);
        base.data_type = data_type;
        base.data_elements = elements;
        Self {
            base,
            image_info_id,
            image_data_type,
            interpolation,
            extension,
            inv_width: 0.0,
            inv_height: 0.0,
        }
    }

    /// `name_format_id` with a zero-padded three-digit id.
    pub fn log_name(&self) -> String {
        let name = self.base.name.as_deref().unwrap_or("unknown");
        format!("{name}_{}_{:03}", name_from_type(self.image_data_type), self.image_info_id)
    }

    /// Allocate host image storage; returns the host byte size.
    pub fn alloc(&mut self, width: usize, height: usize) -> usize {
        let new_size = width * if height == 0 { 1 } else { height };
        if new_size != self.base.data_size {
            self.base.host_and_device_free();
            let bytes = self.base.data_elements * datatype_size(self.base.data_type) * new_size;
            let _ = self.base.host_alloc(bytes, true);
        }
        self.base.data_size = new_size;
        self.base.data_width = width;
        self.base.data_height = height;
        self.inv_width = if width > 0 { 1.0 / width as f32 } else { 0.0 };
        self.inv_height = if height > 0 { 1.0 / height as f32 } else { 0.0 };
        self.base.memory_size()
    }

    pub fn copy_to_device(&mut self) {
        self.base.device_copy_to();
    }
    pub fn destroy(&mut self) {
        self.base.host_and_device_free();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn image_layout_and_names() {
        assert_eq!(name_from_type(ImageDataType::NanovdbFp16), "nanovdb_fp16");
        assert_eq!(image_data_layout(ImageDataType::Float4), (DataType::Float, 4));
        assert_eq!(image_data_layout(ImageDataType::NanovdbFloat3), (DataType::Uchar, 1));
        let mut image = DeviceImage::new(0, "tex", 7, ImageDataType::Half4, 0, 0);
        assert_eq!(image.log_name(), "tex_half4_007");
        assert_eq!(image.alloc(10, 5), 10 * 5 * 4 * 2);
        assert_eq!(image.inv_width, 0.1);
        image.copy_to_device();
        assert!(image.base.actions.iter().any(|a| a == "mem_copy_to"));
    }
    #[test]
    fn free_semantics() {
        let mut mem = DeviceMemory::new(0, None, MemoryType::ReadWrite, 0);
        assert_eq!(mem.log_name(), "unknown");
        mem.data_size = 16;
        mem.host_pointer = 5;
        mem.shared_pointer = 5;
        mem.host_only_free();
        // Shared host pointer is not freed separately.
        assert_eq!(mem.host_pointer, 5);
        mem.shared_pointer = 0;
        mem.device_pointer = 9;
        mem.host_and_device_free();
        assert_eq!(mem.data_size, 0);
        assert_eq!(mem.device_pointer, 0);
        assert!(mem.check_destroyable());
        assert_eq!(mem.host_alloc(0, false), Ok(0));
        assert_eq!(mem.host_alloc(8, false), Err("bad_alloc"));
    }
    #[test]
    fn swap_and_sub_ptr() {
        let mut mem = DeviceMemory::new(0, Some("buf"), MemoryType::Global, 0);
        mem.device_pointer = 100;
        mem.device_size = 64;
        let mut sub = DeviceSubPtr::new(&mem, 16, 8);
        assert_eq!(sub.get(), 116);
        assert_eq!(sub.destroy(), "mem_free_sub_ptr");
        mem.swap_device(1, 32, 200);
        assert!(mem.is_resident(1));
        mem.restore_device();
        assert_eq!((mem.device_id, mem.device_pointer), (0, 100));
    }
}
