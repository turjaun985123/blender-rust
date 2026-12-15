//! Rust mirror of upstream `intern/cycles/scene/stats.h`.
//!
//! Declaration surface for render statistics: named size/time entries,
//! nested sample counters, sample-count pairs, mesh/image statistics,
//! the aggregate render report holder, and per-subsystem update timing.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/stats.h";
pub const ORIGINAL_LINES: u32 = 248;
pub const STATUS: &str = "written";

/// Named entry carrying a size; units are the caller's convention.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NamedSizeEntry {
    pub name: String,
    pub size: usize,
}
impl NamedSizeEntry {
    pub fn new(name: &str, size: usize) -> Self {
        Self { name: name.to_string(), size }
    }
}

/// Named entry carrying a duration in seconds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NamedTimeEntry {
    pub name: String,
    pub time: f64,
}
impl NamedTimeEntry {
    pub fn new(name: &str, time: f64) -> Self {
        Self { name: name.to_string(), time }
    }
}

/// Container of named size entries with a running total.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NamedSizeStats {
    pub total_size: usize,
    pub entries: Vec<NamedSizeEntry>,
}
impl NamedSizeStats {
    pub fn new() -> Self { Self::default() }
    pub fn add_entry(&mut self, entry: NamedSizeEntry) {
        self.total_size += entry.size;
        self.entries.push(entry);
    }
}

/// Container of named time entries with a running total.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NamedTimeStats {
    pub total_time: f64,
    pub entries: Vec<NamedTimeEntry>,
}
impl NamedTimeStats {
    pub fn new() -> Self { Self::default() }
    pub fn add_entry(&mut self, entry: NamedTimeEntry) {
        self.total_time += entry.time;
        self.entries.push(entry);
    }
    pub fn clear(&mut self) {
        self.total_time = 0.0;
        self.entries.clear();
    }
}

/// Tree node of nested sample counters. `self_samples` counts only this
/// event; `sum_samples` also includes all descendants after `update_sum`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NamedNestedSampleStats {
    pub name: String,
    pub self_samples: u64,
    pub sum_samples: u64,
    pub entries: Vec<NamedNestedSampleStats>,
}
impl NamedNestedSampleStats {
    pub fn new(name: &str, samples: u64) -> Self {
        Self {
            name: name.to_string(),
            self_samples: samples,
            sum_samples: samples,
            entries: Vec::new(),
        }
    }
    pub fn add_entry(&mut self, name: &str, samples: u64) -> &mut Self {
        self.entries.push(Self::new(name, samples));
        let last = self.entries.len() - 1;
        &mut self.entries[last]
    }
    pub fn update_sum(&mut self) {
        self.sum_samples = self.self_samples;
        for entry in &mut self.entries {
            entry.update_sum();
            self.sum_samples += entry.sum_samples;
        }
    }
}

/// Sample count paired with a processed-item count for one named thing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NamedSampleCountPair {
    pub name: String,
    pub samples: u64,
    pub hits: u64,
}
impl NamedSampleCountPair {
    pub fn new(name: &str, samples: u64, hits: u64) -> Self {
        Self { name: name.to_string(), samples, hits }
    }
}

/// Map of sample-count pairs keyed by name.
#[derive(Clone, Debug, Default)]
pub struct NamedSampleCountStats {
    pub entries: HashMap<String, NamedSampleCountPair>,
}
impl NamedSampleCountStats {
    pub fn new() -> Self { Self::default() }
    pub fn add(&mut self, name: &str, samples: u64, hits: u64) {
        match self.entries.get_mut(name) {
            Some(pair) => {
                pair.samples += samples;
                pair.hits += hits;
            }
            None => {
                self.entries.insert(
                    name.to_string(),
                    NamedSampleCountPair::new(name, samples, hits),
                );
            }
        }
    }
}

/// Mesh memory statistics (geometry only; BVH lives elsewhere upstream).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MeshStats {
    pub geometry: NamedSizeStats,
}

/// Cumulative texture-cache eviction counters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageEvictionStats {
    pub tiles_loaded: i64,
    pub tiles_evicted: i64,
    pub tiles_reloaded: i64,
    pub peak_loaded: i64,
}

/// Per-mip-level tile statistics for a tiled image.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageMipLevelStats {
    pub width: i32,
    pub height: i32,
    pub tiles_loaded: i32,
    pub tiles_total: i32,
}
impl ImageMipLevelStats {
    pub fn loaded_percent(&self) -> f64 {
        if self.tiles_total > 0 {
            100.0 * self.tiles_loaded as f64 / self.tiles_total as f64
        } else {
            0.0
        }
    }
}

/// Per-image tile statistics for the texture cache.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImageTileStats {
    pub name: String,
    pub mip_levels: Vec<ImageMipLevelStats>,
    pub size: usize,
}

/// Image memory statistics: full images, tiled images, overhead, eviction.
#[derive(Clone, Debug, Default)]
pub struct ImageStats {
    pub full_images: NamedSizeStats,
    pub tiled_images: Vec<ImageTileStats>,
    pub tiled_images_size: usize,
    pub tiled_images_peak_size: usize,
    pub overhead_size: usize,
    pub eviction: ImageEvictionStats,
}
impl ImageStats {
    pub fn total_memory(&self) -> usize {
        self.full_images.total_size + self.tiled_images_size + self.overhead_size
    }
    pub fn peak_total_memory(&self) -> usize {
        self.full_images.total_size + self.tiled_images_peak_size + self.overhead_size
    }
}

/// Aggregate render statistics holder.
#[derive(Clone, Debug, Default)]
pub struct RenderStats {
    pub has_profiling: bool,
    pub mesh: MeshStats,
    pub image: ImageStats,
    pub kernel: NamedNestedSampleStats,
    pub shaders: NamedSampleCountStats,
    pub objects: NamedSampleCountStats,
}

/// Timing for one scene-update subsystem.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateTimeStats {
    pub times: NamedTimeStats,
}

/// Per-subsystem scene update timing, in upstream report order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneUpdateStats {
    pub geometry: UpdateTimeStats,
    pub image: UpdateTimeStats,
    pub light: UpdateTimeStats,
    pub object: UpdateTimeStats,
    pub background: UpdateTimeStats,
    pub bake: UpdateTimeStats,
    pub camera: UpdateTimeStats,
    pub film: UpdateTimeStats,
    pub integrator: UpdateTimeStats,
    pub osl: UpdateTimeStats,
    pub particles: UpdateTimeStats,
    pub scene: UpdateTimeStats,
    pub svm: UpdateTimeStats,
    pub tables: UpdateTimeStats,
    pub procedurals: UpdateTimeStats,
}
impl SceneUpdateStats {
    /// Subsystem names in report order.
    pub const SUBSYSTEMS: &[&str] = &[
        "scene", "geometry", "light", "object", "image", "background", "bake",
        "camera", "film", "integrator", "osl", "particles", "svm", "tables",
        "procedurals",
    ];
    pub fn clear(&mut self) {
        for stats in [
            &mut self.geometry, &mut self.image, &mut self.light,
            &mut self.object, &mut self.background, &mut self.bake,
            &mut self.camera, &mut self.film, &mut self.integrator,
            &mut self.osl, &mut self.particles, &mut self.scene,
            &mut self.svm, &mut self.tables, &mut self.procedurals,
        ] {
            stats.times.clear();
        }
    }
    pub fn total_time(&self) -> f64 {
        [
            &self.geometry, &self.image, &self.light, &self.object,
            &self.background, &self.bake, &self.camera, &self.film,
            &self.integrator, &self.osl, &self.particles, &self.scene,
            &self.svm, &self.tables, &self.procedurals,
        ]
        .iter()
        .map(|s| s.times.total_time)
        .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn totals_accumulate() {
        let mut sizes = NamedSizeStats::new();
        sizes.add_entry(NamedSizeEntry::new("a", 10));
        sizes.add_entry(NamedSizeEntry::new("b", 5));
        assert_eq!(sizes.total_size, 15);
        let mut nested = NamedNestedSampleStats::new("root", 100);
        nested.add_entry("child", 50);
        nested.update_sum();
        assert_eq!(nested.sum_samples, 150);
    }
    #[test]
    fn sample_counts_merge_by_name() {
        let mut stats = NamedSampleCountStats::new();
        stats.add("shader", 10, 2);
        stats.add("shader", 5, 1);
        let pair = &stats.entries["shader"];
        assert_eq!((pair.samples, pair.hits), (15, 3));
    }
    #[test]
    fn update_stats_clear() {
        let mut stats = SceneUpdateStats::default();
        stats.scene.times.add_entry(NamedTimeEntry::new("sync", 1.5));
        assert_eq!(stats.total_time(), 1.5);
        stats.clear();
        assert_eq!(stats.total_time(), 0.0);
        assert_eq!(SceneUpdateStats::SUBSYSTEMS.len(), 15);
    }
}
