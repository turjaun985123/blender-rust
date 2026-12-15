//! Rust port of `intern/cycles/device/memory.h`: memory kinds, data
//! types and their traits, and the device-memory containers
//! (device-only memory, host/device vector, sub-pointer, image) over
//! CPU stand-ins with the same sizing and modified/realloc tracking.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/memory.h";
pub const ORIGINAL_LINES: u32 = 696;
pub const STATUS: &str = "written";

/// Device classes that are friends of `device_memory`.
pub const FRIEND_DEVICES: [&str; 8] = [
    "Device", "GPUDevice", "CUDADevice", "OptiXDevice", "HIPDevice", "HIPRTDevice",
    "MetalDevice", "OneapiDevice",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryType {
    ReadOnly,
    ReadWrite,
    DeviceOnly,
    Global,
    ImageTexture,
}

/// Memory flags: never fall back to mapped host memory, and allocate a
/// copy per device instead of distributing across peers.
pub mod memory_flag {
    pub const NONE: u32 = 0;
    pub const NO_HOST_FALLBACK: u32 = 1 << 0;
    pub const PER_DEVICE: u32 = 1 << 1;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataType {
    Unknown,
    Uchar,
    Uint16,
    Uint,
    Int,
    Int8,
    Float,
    Half,
    Uint64,
}

/// Byte size of one element; unknown counts as one byte.
pub const fn datatype_size(datatype: DataType) -> usize {
    match datatype {
        DataType::Unknown | DataType::Uchar | DataType::Int8 => 1,
        DataType::Uint16 | DataType::Half => 2,
        DataType::Uint | DataType::Int | DataType::Float => 4,
        DataType::Uint64 => 8,
    }
}

/// Type traits: (data type, element count) per kernel value type, as
/// the header's specialisations declare them.
pub const TYPE_TRAITS: &[(&str, DataType, usize)] = &[
    ("uchar", DataType::Uchar, 1),
    ("uchar2", DataType::Uchar, 2),
    ("uchar3", DataType::Uchar, 3),
    ("uchar4", DataType::Uchar, 4),
    ("uint", DataType::Uint, 1),
    ("uint2", DataType::Uint, 2),
    ("uint3", DataType::Uint, 3),
    ("uint4", DataType::Uint, 4),
    ("int", DataType::Int, 1),
    ("int2", DataType::Int, 2),
    ("int3", DataType::Int, 3),
    ("int4", DataType::Int, 4),
    ("float", DataType::Float, 1),
    ("float2", DataType::Float, 2),
    ("float3", DataType::Float, 3),
    ("packed_float3", DataType::Float, 3),
    ("float4", DataType::Float, 4),
    ("half", DataType::Half, 1),
    ("ushort4", DataType::Uint16, 4),
    ("uint16_t", DataType::Uint16, 1),
    ("packed_half3", DataType::Half, 3),
    ("half4", DataType::Half, 4),
    ("uint64_t", DataType::Uint64, 1),
    ("Quaternion", DataType::Float, 4),
    ("PackedSphericalHarmonicsRest", DataType::Int8, 0),
];

pub fn type_traits(name: &str) -> Option<(DataType, usize)> {
    TYPE_TRAITS.iter().find(|(n, _, _)| *n == name).map(|(_, t, e)| (*t, *e))
}

/// Base device-memory bookkeeping. Pointers are stand-in ids; the
/// host buffer itself lives in the typed containers below.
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
    pub device_pointer: u64,
    pub has_host_pointer: bool,
    pub shared_pointer: u64,
    pub shared_counter: i32,
    pub move_to_host: bool,
    pub flags: u32,
    pub need_realloc: bool,
    pub modified: bool,
    original_device_id: i32,
    original_device_size: usize,
    original_device_pointer: u64,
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
            device_pointer: 0,
            has_host_pointer: false,
            shared_pointer: 0,
            shared_counter: 0,
            move_to_host: false,
            flags,
            need_realloc: false,
            modified: false,
            original_device_id: 0,
            original_device_size: 0,
            original_device_pointer: 0,
        }
    }

    pub fn memory_size(&self) -> usize {
        self.data_size * self.data_elements * datatype_size(self.data_type)
    }
    pub fn memory_elements_size(&self, elements: usize) -> usize {
        elements * self.data_elements * datatype_size(self.data_type)
    }
    pub fn global_name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub fn log_name(&self) -> &str {
        self.name.as_deref().unwrap_or("unknown")
    }

    /// Point the memory at a sub-device allocation, remembering the
    /// original so it can be restored.
    pub fn swap_device(&mut self, new_device_id: i32, new_device_size: usize, new_ptr: u64) {
        self.original_device_id = self.device_id;
        self.original_device_size = self.device_size;
        self.original_device_pointer = self.device_pointer;
        self.device_id = new_device_id;
        self.device_size = new_device_size;
        self.device_pointer = new_ptr;
    }
    pub fn restore_device(&mut self) {
        self.device_id = self.original_device_id;
        self.device_size = self.original_device_size;
        self.device_pointer = self.original_device_pointer;
    }
    /// Resident when the (sub-)device allocation is the current one.
    pub fn is_resident(&self, sub_device_id: i32) -> bool {
        self.device_pointer != 0 && self.device_id == sub_device_id
    }
    pub fn is_shared(&self, _sub_device_id: i32) -> bool {
        self.shared_pointer != 0
    }
}

/// Working memory only needed on the device. With host fallback
/// allowed it is read/write, otherwise device-only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceOnlyMemory {
    pub base: DeviceMemory,
}

impl DeviceOnlyMemory {
    pub fn new(
        device_id: i32,
        name: &str,
        type_name: &str,
        allow_host_memory_fallback: bool,
    ) -> Self {
        let kind = if allow_host_memory_fallback {
            MemoryType::ReadWrite
        } else {
            MemoryType::DeviceOnly
        };
        let mut base = DeviceMemory::new(device_id, Some(name), kind, memory_flag::NONE);
        if let Some((data_type, elements)) = type_traits(type_name) {
            base.data_type = data_type;
            base.data_elements = elements.max(1);
        }
        Self { base }
    }

    /// Allocate `num` elements on the device. With shrink-to-fit any
    /// size change reallocates; otherwise only growth does. Returns
    /// whether a reallocation happened.
    pub fn alloc_to_device(&mut self, num: usize, shrink_to_fit: bool) -> bool {
        let reallocate = if shrink_to_fit {
            self.base.data_size != num
        } else {
            self.base.data_size < num
        };
        if reallocate {
            self.base.data_size = num;
            self.base.device_pointer = if num == 0 { 0 } else { 1 };
        }
        reallocate
    }
    pub fn free(&mut self) {
        self.base.data_size = 0;
        self.base.device_pointer = 0;
    }
    pub fn zero_to_device(&mut self) -> bool {
        self.base.data_size != 0
    }
}

fn size_of(width: usize, height: usize) -> usize {
    width * if height == 0 { 1 } else { height }
}

/// Host/device exchange vector. The host buffer is a real `Vec`; the
/// device side is tracked by pointer id and the modified/realloc
/// flags, exactly the state the original maintains.
#[derive(Clone, Debug, PartialEq)]
pub struct DeviceVector<T: Clone + Default> {
    pub base: DeviceMemory,
    pub host: Vec<T>,
}

impl<T: Clone + Default> DeviceVector<T> {
    pub fn new(device_id: i32, name: &str, memory_type: MemoryType, flags: u32) -> Self {
        let mut base = DeviceMemory::new(device_id, Some(name), memory_type, flags);
        base.modified = true;
        base.need_realloc = true;
        Self { base, host: Vec::new() }
    }

    /// Allocate host memory, discarding previous contents on resize.
    pub fn alloc(&mut self, width: usize, height: usize) -> &mut [T] {
        let new_size = size_of(width, height);
        if new_size != self.base.data_size {
            self.host = vec![T::default(); new_size];
            self.base.modified = true;
            self.base.device_pointer = 0;
            self.base.has_host_pointer = new_size != 0;
        }
        self.base.data_size = new_size;
        self.base.data_width = width;
        self.base.data_height = height;
        &mut self.host
    }

    /// Resize preserving existing elements, default-filling growth.
    pub fn resize(&mut self, width: usize, height: usize) -> &mut [T] {
        let new_size = size_of(width, height);
        if new_size != self.base.data_size {
            self.host.resize(new_size, T::default());
            self.base.modified = true;
            self.base.device_pointer = 0;
            self.base.has_host_pointer = new_size != 0;
        }
        self.base.data_size = new_size;
        self.base.data_width = width;
        self.base.data_height = height;
        &mut self.host
    }

    /// Grow the host buffer only, leaving any device allocation
    /// untouched for a kernel that may still be reading it. Shrinking
    /// is not allowed.
    pub fn host_only_resize(&mut self, new_count: usize) -> &mut [T] {
        assert!(new_count >= self.base.data_size);
        if new_count != self.base.data_size {
            self.host.resize(new_count, T::default());
            self.base.modified = true;
            self.base.has_host_pointer = new_count != 0;
        }
        self.base.data_size = new_count;
        self.base.data_width = new_count;
        &mut self.host
    }

    /// Take over an existing host array.
    pub fn steal_data(&mut self, from: Vec<T>) {
        self.base.data_size = from.len();
        self.base.data_width = 0;
        self.base.data_height = 0;
        self.host = from;
        self.base.has_host_pointer = !self.host.is_empty();
        self.base.device_pointer = 0;
    }

    pub fn free(&mut self) {
        self.host.clear();
        self.base.data_size = 0;
        self.base.data_width = 0;
        self.base.data_height = 0;
        self.base.has_host_pointer = false;
        self.base.device_pointer = 0;
        self.base.modified = true;
        self.base.need_realloc = true;
    }
    pub fn free_if_need_realloc(&mut self, force_free: bool) {
        if self.base.need_realloc || force_free {
            self.free();
        }
    }
    pub fn is_modified(&self) -> bool {
        self.base.modified
    }
    pub fn need_realloc(&self) -> bool {
        self.base.need_realloc
    }
    pub fn tag_modified(&mut self) {
        self.base.modified = true;
    }
    pub fn tag_realloc(&mut self) {
        self.base.need_realloc = true;
        self.tag_modified();
    }
    pub fn size(&self) -> usize {
        self.base.data_size
    }
    pub fn data(&self) -> &[T] {
        &self.host
    }

    /// Copy to device (recorded by clearing the modified state);
    /// empty vectors copy nothing.
    pub fn copy_to_device(&mut self) -> bool {
        if self.base.data_size == 0 {
            return false;
        }
        self.base.device_pointer = 1;
        true
    }
    pub fn copy_to_device_if_modified(&mut self) -> bool {
        if !self.base.modified {
            return false;
        }
        self.copy_to_device()
    }
    pub fn clear_modified(&mut self) {
        self.base.modified = false;
        self.base.need_realloc = false;
    }
    /// Rows copied back: full width, height defaulting to one row.
    pub fn copy_from_device_rows(&self) -> (usize, usize) {
        (self.base.data_width, if self.base.data_height == 0 { 1 } else { self.base.data_height })
    }
    pub fn zero_to_device(&mut self) -> bool {
        self.base.data_size != 0
    }
}

impl<T: Clone + Default> std::ops::Index<usize> for DeviceVector<T> {
    type Output = T;
    fn index(&self, i: usize) -> &T {
        assert!(i < self.base.data_size);
        &self.host[i]
    }
}

/// Pointer into existing device memory; freed when it goes out of
/// scope, before the base memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeviceSubPtr {
    pub device_id: i32,
    pub ptr: u64,
}

impl DeviceSubPtr {
    pub fn new(base: &DeviceMemory, offset: usize, _size: usize) -> Self {
        Self { device_id: base.device_id, ptr: base.device_pointer + offset as u64 }
    }
    pub fn get(&self) -> u64 {
        self.ptr
    }
}

/// Image texture memory descriptor.
#[derive(Clone, Debug, PartialEq)]
pub struct DeviceImage {
    pub base: DeviceMemory,
    pub image_info_id: u32,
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
        interpolation: i32,
        extension: i32,
    ) -> Self {
        Self {
            base: DeviceMemory::new(device_id, Some(name), MemoryType::ImageTexture, 0),
            image_info_id,
            interpolation,
            extension,
            inv_width: 0.0,
            inv_height: 0.0,
        }
    }
    /// Allocate host image storage; returns byte size. Inverse
    /// dimensions are zero for empty extents.
    pub fn alloc(&mut self, width: usize, height: usize) -> usize {
        let new_size = size_of(width, height);
        if new_size != self.base.data_size {
            self.base.device_pointer = 0;
            self.base.has_host_pointer = new_size != 0;
        }
        self.base.data_size = new_size;
        self.base.data_width = width;
        self.base.data_height = height;
        self.inv_width = if width > 0 { 1.0 / width as f32 } else { 0.0 };
        self.inv_height = if height > 0 { 1.0 / height as f32 } else { 0.0 };
        self.base.memory_size()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn types_and_traits() {
        assert_eq!(datatype_size(DataType::Unknown), 1);
        assert_eq!(datatype_size(DataType::Float), 4);
        assert_eq!(datatype_size(DataType::Uint64), 8);
        assert_eq!(type_traits("float4"), Some((DataType::Float, 4)));
        assert_eq!(type_traits("half"), Some((DataType::Half, 1)));
        assert_eq!(type_traits("nope"), None);
        assert_eq!(memory_flag::NO_HOST_FALLBACK, 1);
        assert_eq!(memory_flag::PER_DEVICE, 2);
    }
    #[test]
    fn vector_lifecycle() {
        let mut v: DeviceVector<f32> =
            DeviceVector::new(0, "data", MemoryType::Global, memory_flag::PER_DEVICE);
        assert!(v.is_modified() && v.need_realloc());
        v.alloc(4, 0)[0] = 1.5;
        assert_eq!(v.size(), 4);
        assert_eq!(v[0], 1.5);
        v.resize(6, 0);
        assert_eq!(v[0], 1.5);
        assert_eq!(v[5], 0.0);
        assert!(v.copy_to_device_if_modified());
        v.clear_modified();
        assert!(!v.copy_to_device_if_modified());
        v.host_only_resize(8);
        assert_eq!(v.base.device_pointer, 1);
        v.free_if_need_realloc(true);
        assert_eq!(v.size(), 0);
        assert!(!v.copy_to_device());
    }
    #[test]
    fn only_memory_and_swap() {
        let mut m = DeviceOnlyMemory::new(0, "scratch", "float4", false);
        assert_eq!(m.base.memory_type, MemoryType::DeviceOnly);
        assert!(m.alloc_to_device(10, true));
        assert!(!m.alloc_to_device(10, true));
        assert!(!m.alloc_to_device(5, false));
        assert!(m.alloc_to_device(5, true));
        m.base.device_pointer = 100;
        m.base.swap_device(1, 40, 200);
        assert!(m.base.is_resident(1));
        m.base.restore_device();
        assert_eq!(m.base.device_pointer, 100);
        let sub = DeviceSubPtr::new(&m.base, 16, 8);
        assert_eq!(sub.get(), 116);
    }
}
