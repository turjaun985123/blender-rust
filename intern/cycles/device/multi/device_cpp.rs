//! Rust port of `intern/cycles/device/multi/device.cpp`: a composite
//! device that spreads tiles and memory over several sub-devices,
//! weighting each share by measured speed and aggregating errors.
//! Sub-devices are CPU stand-ins carrying the same bookkeeping.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/multi/device.cpp";
pub const ORIGINAL_LINES: u32 = 695;
pub const STATUS: &str = "written-partial: real sub-device construction/queue forwarding, film merge across devices, and peer memory copies omitted; tile distribution, weighting and error aggregation modelled over stand-ins";

/// One member device with its relative speed weight and memory budget.
#[derive(Clone, Debug, PartialEq)]
pub struct SubDevice {
    pub id: String,
    pub description: String,
    /// Relative throughput; shares are proportional to this.
    pub weight: f64,
    pub total_memory: usize,
    pub used_memory: usize,
    pub error: String,
    pub tiles_rendered: u64,
    pub samples_rendered: u64,
}

impl SubDevice {
    pub fn new(id: impl Into<String>, weight: f64, total_memory: usize) -> Self {
        Self {
            id: id.into(),
            description: String::new(),
            weight: weight.max(0.0),
            total_memory,
            used_memory: 0,
            error: String::new(),
            tiles_rendered: 0,
            samples_rendered: 0,
        }
    }
    pub fn free_memory(&self) -> usize {
        self.total_memory.saturating_sub(self.used_memory)
    }
    pub fn has_error(&self) -> bool {
        !self.error.is_empty()
    }
}

/// A rectangular tile assigned to one sub-device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileAssignment {
    pub device_index: usize,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Composite device over its sub-devices.
#[derive(Clone, Debug, Default)]
pub struct MultiDevice {
    pub sub_devices: Vec<SubDevice>,
    pub headless: bool,
    pub error: String,
}

impl MultiDevice {
    pub fn new(sub_devices: Vec<SubDevice>, headless: bool) -> Self {
        Self { sub_devices, headless, error: String::new() }
    }
    pub fn num_devices(&self) -> usize {
        self.sub_devices.len()
    }
    pub fn total_weight(&self) -> f64 {
        self.sub_devices.iter().map(|d| d.weight).sum()
    }
    /// Normalised share of work for each device; equal shares when all
    /// weights are zero (unmeasured devices).
    pub fn shares(&self) -> Vec<f64> {
        let total = self.total_weight();
        if self.sub_devices.is_empty() {
            return Vec::new();
        }
        if total <= 0.0 {
            return vec![1.0 / self.sub_devices.len() as f64; self.sub_devices.len()];
        }
        self.sub_devices.iter().map(|d| d.weight / total).collect()
    }
    /// Split `total` indivisible units (samples, scanlines) by share,
    /// handing rounding leftovers to the largest fractional parts so
    /// the parts always sum to the total.
    pub fn split_units(&self, total: u64) -> Vec<u64> {
        let shares = self.shares();
        let mut parts: Vec<u64> = shares.iter().map(|s| (s * total as f64) as u64).collect();
        let mut remainder = total.saturating_sub(parts.iter().sum());
        let mut order: Vec<usize> = (0..shares.len()).collect();
        order.sort_by(|&a, &b| {
            let fa = shares[a] * total as f64 - parts[a] as f64;
            let fb = shares[b] * total as f64 - parts[b] as f64;
            fb.total_cmp(&fa)
        });
        let mut i = 0;
        while remainder > 0 && !order.is_empty() {
            parts[order[i % order.len()]] += 1;
            remainder -= 1;
            i += 1;
        }
        parts
    }
    /// Carve an image into horizontal bands, one per device, heights
    /// proportional to share and covering the full height exactly.
    pub fn split_image_bands(&self, width: i32, height: i32) -> Vec<TileAssignment> {
        if width <= 0 || height <= 0 || self.sub_devices.is_empty() {
            return Vec::new();
        }
        let heights = self.split_units(height as u64);
        let mut y = 0i32;
        let mut out = Vec::new();
        for (index, h) in heights.iter().enumerate() {
            if *h == 0 {
                continue;
            }
            out.push(TileAssignment {
                device_index: index,
                x: 0,
                y,
                width,
                height: *h as i32,
            });
            y += *h as i32;
        }
        out
    }
    /// Round-robin tile dispatch: the next device in rotation that has
    /// no error, starting after `last_used`.
    pub fn next_device(&self, last_used: Option<usize>) -> Option<usize> {
        let n = self.sub_devices.len();
        if n == 0 {
            return None;
        }
        let start = last_used.map(|l| (l + 1) % n).unwrap_or(0);
        (0..n).map(|k| (start + k) % n).find(|&i| !self.sub_devices[i].has_error())
    }
    pub fn record_tile(&mut self, device_index: usize, samples: u64) -> bool {
        match self.sub_devices.get_mut(device_index) {
            Some(d) if !d.has_error() => {
                d.tiles_rendered += 1;
                d.samples_rendered += samples;
                true
            }
            _ => false,
        }
    }
    /// Rebalance weights from observed throughput (samples per second),
    /// ignoring devices with no measurement yet.
    pub fn update_weights(&mut self, samples_per_second: &[f64]) {
        for (device, rate) in self.sub_devices.iter_mut().zip(samples_per_second.iter()) {
            if *rate > 0.0 {
                device.weight = *rate;
            }
        }
    }
    pub fn total_memory(&self) -> usize {
        self.sub_devices.iter().map(|d| d.total_memory).sum()
    }
    pub fn free_memory(&self) -> usize {
        self.sub_devices.iter().map(|d| d.free_memory()).sum()
    }
    /// Smallest free memory bounds replicated scene data: every device
    /// must hold its own copy.
    pub fn replicated_capacity(&self) -> usize {
        self.sub_devices.iter().map(|d| d.free_memory()).min().unwrap_or(0)
    }
    pub fn can_fit_replicated(&self, bytes: usize) -> bool {
        !self.sub_devices.is_empty() && bytes <= self.replicated_capacity()
    }
    /// First sub-device error wins, prefixed with the device id; the
    /// composite's own error takes precedence when set.
    pub fn aggregate_error(&self) -> String {
        if !self.error.is_empty() {
            return self.error.clone();
        }
        for d in &self.sub_devices {
            if d.has_error() {
                return format!("{}: {}", d.id, d.error);
            }
        }
        String::new()
    }
    pub fn has_error(&self) -> bool {
        !self.aggregate_error().is_empty()
    }
    /// Devices still usable for work.
    pub fn healthy_count(&self) -> usize {
        self.sub_devices.iter().filter(|d| !d.has_error()).count()
    }
    pub fn description(&self) -> String {
        let ids: Vec<&str> = self.sub_devices.iter().map(|d| d.id.as_str()).collect();
        format!("Multi device ({})", ids.join(" + "))
    }
}

/// Factory mirror: build a multi device from member descriptors, or
/// `None` when fewer than two members were requested.
pub fn device_multi_create(members: Vec<SubDevice>, headless: bool) -> Option<MultiDevice> {
    if members.len() < 2 {
        return None;
    }
    Some(MultiDevice::new(members, headless))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn two() -> MultiDevice {
        device_multi_create(
            vec![SubDevice::new("CUDA_0", 3.0, 8 << 30), SubDevice::new("CUDA_1", 1.0, 4 << 30)],
            false,
        )
        .unwrap()
    }
    #[test]
    fn weighted_split_sums_exactly() {
        let m = two();
        assert_eq!(m.split_units(100), vec![75, 25]);
        assert_eq!(m.split_units(10).iter().sum::<u64>(), 10);
        let bands = m.split_image_bands(1920, 1080);
        assert_eq!(bands.iter().map(|b| b.height).sum::<i32>(), 1080);
        assert_eq!(bands[1].y, bands[0].height);
    }
    #[test]
    fn factory_and_errors() {
        assert!(device_multi_create(vec![SubDevice::new("A", 1.0, 1)], false).is_none());
        let mut m = two();
        m.sub_devices[0].error = "out of memory".into();
        assert_eq!(m.aggregate_error(), "CUDA_0: out of memory");
        assert_eq!(m.next_device(None), Some(1));
        assert_eq!(m.healthy_count(), 1);
        assert!(!m.record_tile(0, 16));
        assert!(m.record_tile(1, 16));
    }
    #[test]
    fn replicated_capacity_is_minimum() {
        let m = two();
        assert_eq!(m.replicated_capacity(), 4 << 30);
        assert!(m.can_fit_replicated(4 << 30));
        assert!(!m.can_fit_replicated((4 << 30) + 1));
    }
}
