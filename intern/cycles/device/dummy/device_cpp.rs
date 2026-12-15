//! Rust port of `intern/cycles/device/dummy/device.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/dummy/device.cpp";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceInfoStandIn {
    pub device_type: &'static str,
    pub description: String,
    pub id: String,
    pub num: i32,
    pub has_osl: bool,
    pub has_nanovdb: bool,
    pub has_profiling: bool,
    pub has_guiding: bool,
    pub denoisers: u32,
    pub cpu_threads: i32,
    pub error_msg: String,
}

impl Default for DeviceInfoStandIn {
    fn default() -> Self {
        Self {
            device_type: "CPU",
            description: String::new(),
            id: "CPU".to_string(),
            num: 0,
            has_osl: false,
            has_nanovdb: false,
            has_profiling: false,
            has_guiding: false,
            denoisers: 0,
            cpu_threads: 0,
            error_msg: String::new(),
        }
    }
}

/// Dummy device: every memory operation is a no-op and it supports no
/// BVH layout; it exists so failures surface as an error message
/// instead of a null device.
#[derive(Clone, Debug, PartialEq)]
pub struct DummyDevice {
    pub info: DeviceInfoStandIn,
    pub headless: bool,
    pub error_msg: String,
    pub ops_recorded: usize,
}

impl DummyDevice {
    pub fn new(info: &DeviceInfoStandIn, headless: bool) -> Self {
        Self {
            info: info.clone(),
            headless,
            error_msg: info.error_msg.clone(),
            ops_recorded: 0,
        }
    }
    pub fn get_bvh_layout_mask(&self, _kernel_features: u64) -> i32 {
        0
    }
    pub fn mem_alloc(&mut self) {
        self.ops_recorded += 1;
    }
    pub fn mem_copy_to(&mut self) {
        self.ops_recorded += 1;
    }
    pub fn mem_move_to_host(&mut self) {
        self.ops_recorded += 1;
    }
    pub fn mem_copy_from(&mut self, _y: usize, _w: usize, _h: usize, _elem: usize) {
        self.ops_recorded += 1;
    }
    pub fn mem_zero(&mut self) {
        self.ops_recorded += 1;
    }
    pub fn mem_free(&mut self) {
        self.ops_recorded += 1;
    }
    pub fn const_copy_to(&mut self, _name: &str, _size: usize) {
        self.ops_recorded += 1;
    }
}

pub fn device_dummy_create(info: &DeviceInfoStandIn, headless: bool) -> DummyDevice {
    DummyDevice::new(info, headless)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dummy_is_inert_but_carries_error() {
        let mut info = DeviceInfoStandIn::default();
        info.error_msg = "driver missing".to_string();
        let mut device = device_dummy_create(&info, false);
        assert_eq!(device.error_msg, "driver missing");
        assert_eq!(device.get_bvh_layout_mask(0), 0);
        device.mem_alloc();
        device.mem_copy_from(0, 1, 1, 4);
        device.const_copy_to("data", 8);
        assert_eq!(device.ops_recorded, 3);
    }
}
