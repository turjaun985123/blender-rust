//! Rust mirror of upstream `intern/cycles/scene/stats.cpp`.
//!
//! Report generation for the statistics containers declared in the header
//! mirror, plus profiling collection over stand-in scene/profiler records.
//! Sorting is descending by the measured quantity, matching upstream.
//! Human-readable size/number formatting is reimplemented locally.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/stats.cpp";
pub const ORIGINAL_LINES: u32 = 459;
pub const STATUS: &str = "written-partial: Scene/Profiler are stand-in records; human-readable formatting reimplemented locally";

const INDENT_SPACES: usize = 2;

fn indent(level: usize) -> String {
    " ".repeat(level * INDENT_SPACES)
}

/// Human-readable byte size, e.g. `1.5 MiB`.
pub fn human_readable_size(size: usize) -> String {
    const UNITS: &[&str] = &["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = size as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", size, UNITS[0])
    } else {
        format!("{:.2} {}", value, UNITS[unit])
    }
}

/// Human-readable count with thousands separators.
pub fn human_readable_number(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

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
    pub fn full_report(&mut self, indent_level: usize) -> String {
        let ind = indent(indent_level);
        let double = indent(indent_level + 1);
        let mut result = format!(
            "{}Total memory: {} ({})\n",
            ind,
            human_readable_size(self.total_size),
            human_readable_number(self.total_size)
        );
        self.entries.sort_by(|a, b| b.size.cmp(&a.size));
        for entry in &self.entries {
            result += &format!(
                "{}{:<32} {} ({})\n",
                double,
                entry.name,
                human_readable_size(entry.size),
                human_readable_number(entry.size)
            );
        }
        result
    }
}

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
    pub fn full_report(&mut self, indent_level: usize) -> String {
        let ind = indent(indent_level);
        let double = indent(indent_level + 1);
        let mut result = format!("{}Total time: {}s\n", ind, self.total_time);
        self.entries
            .sort_by(|a, b| b.time.partial_cmp(&a.time).unwrap_or(std::cmp::Ordering::Equal));
        for entry in &self.entries {
            result += &format!("{}{:<40} {}s\n", double, entry.name, entry.time);
        }
        result
    }
}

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
    /// Samples are millisecond ticks upstream, hence the 0.001 factor.
    pub fn full_report(&mut self, indent_level: usize, total_samples: u64) -> String {
        self.update_sum();
        let total = if total_samples == 0 { self.sum_samples } else { total_samples };
        let denom = if total == 0 { 1 } else { total } as f64;
        let sum_percent = 100.0 * self.sum_samples as f64 / denom;
        let sum_seconds = self.sum_samples as f64 * 0.001;
        let self_percent = 100.0 * self.self_samples as f64 / denom;
        let self_seconds = self.self_samples as f64 * 0.001;
        let mut result = format!(
            "{}{:<32}: Total {:3.2}% ({:.2}s), Self {:3.2}% ({:.2}s)\n",
            indent(indent_level),
            self.name,
            sum_percent,
            sum_seconds,
            self_percent,
            self_seconds
        );
        self.entries.sort_by(|a, b| b.sum_samples.cmp(&a.sum_samples));
        for entry in &mut self.entries {
            result += &entry.full_report(indent_level + 1, total);
        }
        result
    }
}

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
    pub fn full_report(&self, indent_level: usize) -> String {
        let ind = indent(indent_level);
        let mut sorted: Vec<&NamedSampleCountPair> = self.entries.values().collect();
        let total_hits: u64 = sorted.iter().map(|p| p.hits).sum();
        let total_samples: u64 = sorted.iter().map(|p| p.samples).sum();
        let avg = if total_hits == 0 {
            0.0
        } else {
            total_samples as f64 / total_hits as f64
        };
        sorted.sort_by(|a, b| b.samples.cmp(&a.samples));
        let mut result = String::new();
        for pair in sorted {
            let seconds = pair.samples as f64 * 0.001;
            let relative = if pair.hits == 0 || avg == 0.0 {
                0.0
            } else {
                pair.samples as f64 / (pair.hits as f64 * avg)
            };
            result += &format!(
                "{}{:<32}: {:.2}s (Relative cost: {:.2})\n",
                ind, pair.name, seconds, relative
            );
        }
        result
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MeshStats {
    pub geometry: NamedSizeStats,
}
impl MeshStats {
    pub fn full_report(&mut self, indent_level: usize) -> String {
        format!(
            "{}Geometry:\n{}",
            indent(indent_level),
            self.geometry.full_report(indent_level + 1)
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageEvictionStats {
    pub tiles_loaded: i64,
    pub tiles_evicted: i64,
    pub tiles_reloaded: i64,
    pub peak_loaded: i64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageMipLevelStats {
    pub width: i32,
    pub height: i32,
    pub tiles_loaded: i32,
    pub tiles_total: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImageTileStats {
    pub name: String,
    pub mip_levels: Vec<ImageMipLevelStats>,
    pub size: usize,
}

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
    pub fn full_report(&mut self, indent_level: usize) -> String {
        let ind = indent(indent_level);
        let double = indent(indent_level + 1);
        let triple = indent(indent_level + 2);
        let mut result = String::new();
        if self.full_images.total_size > 0 {
            result += &format!("{}Full Images:\n", ind);
            let mut sorted = self.full_images.entries.clone();
            sorted.sort_by(|a, b| b.size.cmp(&a.size));
            for entry in &sorted {
                result += &format!(
                    "{}{:<32} {} ({})\n",
                    double,
                    entry.name,
                    human_readable_size(entry.size),
                    human_readable_number(entry.size)
                );
            }
        }
        if !self.tiled_images.is_empty() {
            result += &format!("{}Tiled Images:\n", ind);
            for img in &self.tiled_images {
                result += &format!(
                    "{}{:<32} {} ({})\n",
                    double,
                    img.name,
                    human_readable_size(img.size),
                    human_readable_number(img.size)
                );
                for mip in &img.mip_levels {
                    let percent = if mip.tiles_total > 0 {
                        100.0 * mip.tiles_loaded as f64 / mip.tiles_total as f64
                    } else {
                        0.0
                    };
                    result += &format!(
                        "{}{}x{}: {} / {} tiles ({:.1}%)\n",
                        triple, mip.width, mip.height,
                        mip.tiles_loaded, mip.tiles_total, percent
                    );
                }
            }
        }
        let summary = |label: &str, size: usize| {
            format!(
                "{}{}: {} ({})\n",
                ind, label, human_readable_size(size), human_readable_number(size)
            )
        };
        if self.full_images.total_size > 0 {
            result += &summary("Full image memory", self.full_images.total_size);
        }
        if self.tiled_images_size > 0 {
            result += &summary("Tiled image memory", self.tiled_images_size);
        }
        if self.tiled_images_peak_size > 0 {
            result += &summary("Peak tiled image memory", self.tiled_images_peak_size);
        }
        if self.overhead_size > 0 {
            result += &summary("Overhead image memory", self.overhead_size);
        }
        let total = self.full_images.total_size + self.tiled_images_size + self.overhead_size;
        result += &summary("Total image memory", total);
        if self.tiled_images_peak_size > 0 {
            let peak = self.full_images.total_size
                + self.tiled_images_peak_size
                + self.overhead_size;
            result += &summary("Peak total image memory", peak);
        }
        if self.eviction.tiles_loaded > 0 {
            let loaded = self.eviction.tiles_loaded as f64;
            result += &format!(
                "{}Tiles:\n{}Loaded: {}\n{}Peak: {} ({:.1}%)\n{}Evicted: {} ({:.1}%)\n{}Reloaded: {} ({:.1}%)\n",
                ind,
                double, self.eviction.tiles_loaded,
                double, self.eviction.peak_loaded,
                100.0 * self.eviction.peak_loaded as f64 / loaded,
                double, self.eviction.tiles_evicted,
                100.0 * self.eviction.tiles_evicted as f64 / loaded,
                double, self.eviction.tiles_reloaded,
                100.0 * self.eviction.tiles_reloaded as f64 / loaded,
            );
        }
        result
    }
}

/// Profiling event keys, in upstream collection order.
pub const PROFILING_EVENTS: &[&str] = &[
    "PROFILING_UNKNOWN", "PROFILING_RAY_SETUP", "PROFILING_INTERSECT_CLOSEST",
    "PROFILING_INTERSECT_SHADOW", "PROFILING_INTERSECT_SUBSURFACE",
    "PROFILING_INTERSECT_VOLUME_STACK", "PROFILING_INTERSECT_DEDICATED_LIGHT",
    "PROFILING_SHADE_SURFACE_SETUP", "PROFILING_SHADE_SURFACE_EVAL",
    "PROFILING_SHADE_SURFACE_PASSES", "PROFILING_SHADE_SURFACE_DIRECT_LIGHT",
    "PROFILING_SHADE_SURFACE_INDIRECT_LIGHT", "PROFILING_SHADE_SURFACE_AO",
    "PROFILING_SHADE_VOLUME_SETUP", "PROFILING_SHADE_VOLUME_INTEGRATE",
    "PROFILING_SHADE_VOLUME_DIRECT_LIGHT", "PROFILING_SHADE_VOLUME_INDIRECT_LIGHT",
    "PROFILING_SHADE_SHADOW_SETUP", "PROFILING_SHADE_SHADOW_SURFACE",
    "PROFILING_SHADE_SHADOW_VOLUME", "PROFILING_SHADE_DEDICATED_LIGHT",
    "PROFILING_SHADE_LIGHT_SETUP", "PROFILING_SHADE_LIGHT_EVAL",
];

/// Stand-in profiler: event samples plus per-shader/object counters.
#[derive(Clone, Debug, Default)]
pub struct ProfilerRecord {
    pub events: HashMap<String, u64>,
    pub shader_samples: HashMap<i64, (u64, u64)>,
    pub object_samples: HashMap<i64, (u64, u64)>,
}
impl ProfilerRecord {
    pub fn get_event(&self, event: &str) -> u64 {
        self.events.get(event).copied().unwrap_or(0)
    }
    pub fn get_shader(&self, id: i64) -> Option<(u64, u64)> {
        self.shader_samples.get(&id).copied()
    }
    pub fn get_object(&self, device_index: i64) -> Option<(u64, u64)> {
        self.object_samples.get(&device_index).copied()
    }
}

/// Stand-in scene listing for profiling collection.
#[derive(Clone, Debug, Default)]
pub struct SceneRecord {
    pub shaders: Vec<(i64, String)>,
    pub objects: Vec<(i64, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct RenderStats {
    pub has_profiling: bool,
    pub mesh: MeshStats,
    pub image: ImageStats,
    pub kernel: NamedNestedSampleStats,
    pub shaders: NamedSampleCountStats,
    pub objects: NamedSampleCountStats,
}
impl RenderStats {
    pub fn new() -> Self { Self::default() }

    pub fn collect_profiling(&mut self, scene: &SceneRecord, prof: &ProfilerRecord) {
        self.has_profiling = true;
        let ev = |name: &str| prof.get_event(name);
        let mut kernel = NamedNestedSampleStats::new("Total render time", ev("PROFILING_UNKNOWN"));
        kernel.add_entry("Ray setup", ev("PROFILING_RAY_SETUP"));
        kernel.add_entry("Intersect Closest", ev("PROFILING_INTERSECT_CLOSEST"));
        kernel.add_entry("Intersect Shadow", ev("PROFILING_INTERSECT_SHADOW"));
        kernel.add_entry("Intersect Subsurface", ev("PROFILING_INTERSECT_SUBSURFACE"));
        kernel.add_entry("Intersect Volume Stack", ev("PROFILING_INTERSECT_VOLUME_STACK"));
        kernel.add_entry("Intersect Blocked Light", ev("PROFILING_INTERSECT_DEDICATED_LIGHT"));
        {
            let surface = kernel.add_entry("Shade Surface", 0);
            surface.add_entry("Setup", ev("PROFILING_SHADE_SURFACE_SETUP"));
            surface.add_entry("Shader Evaluation", ev("PROFILING_SHADE_SURFACE_EVAL"));
            surface.add_entry("Render Passes", ev("PROFILING_SHADE_SURFACE_PASSES"));
            surface.add_entry("Direct Light", ev("PROFILING_SHADE_SURFACE_DIRECT_LIGHT"));
            surface.add_entry("Indirect Light", ev("PROFILING_SHADE_SURFACE_INDIRECT_LIGHT"));
            surface.add_entry("Ambient Occlusion", ev("PROFILING_SHADE_SURFACE_AO"));
        }
        {
            let volume = kernel.add_entry("Shade Volume", 0);
            volume.add_entry("Setup", ev("PROFILING_SHADE_VOLUME_SETUP"));
            volume.add_entry("Integrate", ev("PROFILING_SHADE_VOLUME_INTEGRATE"));
            volume.add_entry("Direct Light", ev("PROFILING_SHADE_VOLUME_DIRECT_LIGHT"));
            volume.add_entry("Indirect Light", ev("PROFILING_SHADE_VOLUME_INDIRECT_LIGHT"));
        }
        {
            let shadow = kernel.add_entry("Shade Shadow", 0);
            shadow.add_entry("Setup", ev("PROFILING_SHADE_SHADOW_SETUP"));
            shadow.add_entry("Surface", ev("PROFILING_SHADE_SHADOW_SURFACE"));
            shadow.add_entry("Volume", ev("PROFILING_SHADE_SHADOW_VOLUME"));
            shadow.add_entry("Blocked Light", ev("PROFILING_SHADE_DEDICATED_LIGHT"));
        }
        {
            let light = kernel.add_entry("Shade Light", 0);
            light.add_entry("Setup", ev("PROFILING_SHADE_LIGHT_SETUP"));
            light.add_entry("Shader Evaluation", ev("PROFILING_SHADE_LIGHT_EVAL"));
        }
        self.kernel = kernel;

        self.shaders.entries.clear();
        for (id, name) in &scene.shaders {
            if let Some((samples, hits)) = prof.get_shader(*id) {
                self.shaders.add(name, samples, hits);
            }
        }
        self.objects.entries.clear();
        for (device_index, name) in &scene.objects {
            if let Some((samples, hits)) = prof.get_object(*device_index) {
                self.objects.add(name, samples, hits);
            }
        }
    }

    pub fn full_report(&mut self) -> String {
        let mut result = String::new();
        result += &format!("Mesh statistics:\n{}", self.mesh.full_report(1));
        result += &format!("Image statistics:\n{}", self.image.full_report(1));
        if self.has_profiling {
            result += &format!("Kernel statistics:\n{}", self.kernel.full_report(1, 0));
            result += &format!("Shader statistics:\n{}", self.shaders.full_report(1));
            result += &format!("Object statistics:\n{}", self.objects.full_report(1));
        } else {
            result += "Profiling information not available (only works with CPU rendering)";
        }
        result
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateTimeStats {
    pub times: NamedTimeStats,
}
impl UpdateTimeStats {
    pub fn full_report(&mut self, indent_level: usize) -> String {
        self.times.full_report(indent_level + 1)
    }
}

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
    pub fn full_report(&mut self) -> String {
        let mut result = String::new();
        let sections: [(&str, &mut UpdateTimeStats); 15] = [
            ("Scene", &mut self.scene),
            ("Geometry", &mut self.geometry),
            ("Light", &mut self.light),
            ("Object", &mut self.object),
            ("Image", &mut self.image),
            ("Background", &mut self.background),
            ("Bake", &mut self.bake),
            ("Camera", &mut self.camera),
            ("Film", &mut self.film),
            ("Integrator", &mut self.integrator),
            ("OSL", &mut self.osl),
            ("Particles", &mut self.particles),
            ("SVM", &mut self.svm),
            ("Tables", &mut self.tables),
            ("Procedurals", &mut self.procedurals),
        ];
        for (label, stats) in sections {
            result += &format!("{}:\n{}", label, stats.full_report(1));
        }
        result
    }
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
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn size_report_sorts_descending() {
        let mut stats = NamedSizeStats::new();
        stats.add_entry(NamedSizeEntry::new("small", 10));
        stats.add_entry(NamedSizeEntry::new("big", 1000));
        let report = stats.full_report(0);
        assert!(report.find("big").unwrap() < report.find("small").unwrap());
        assert!(report.contains("Total memory"));
    }
    #[test]
    fn nested_report_percentages() {
        let mut root = NamedNestedSampleStats::new("root", 0);
        root.add_entry("child", 500);
        let report = root.full_report(0, 0);
        assert!(report.contains("100.00%"));
        assert_eq!(root.sum_samples, 500);
    }
    #[test]
    fn profiling_collection_and_report() {
        let mut prof = ProfilerRecord::default();
        prof.events.insert("PROFILING_RAY_SETUP".to_string(), 250);
        prof.shader_samples.insert(1, (100, 4));
        let scene = SceneRecord {
            shaders: vec![(1, "mat".to_string())],
            objects: Vec::new(),
        };
        let mut stats = RenderStats::new();
        stats.collect_profiling(&scene, &prof);
        assert!(stats.has_profiling);
        let report = stats.full_report();
        assert!(report.contains("Kernel statistics"));
        assert!(report.contains("mat"));
    }
    #[test]
    fn human_readable_formats() {
        assert_eq!(human_readable_number(1234567), "1,234,567");
        assert_eq!(human_readable_size(512), "512 B");
        assert!(human_readable_size(2048).contains("KiB"));
    }
    #[test]
    fn update_report_covers_subsystems() {
        let mut stats = SceneUpdateStats::default();
        stats.scene.times.add_entry(NamedTimeEntry::new("sync", 0.25));
        let report = stats.full_report();
        for label in ["Scene:", "Geometry:", "Procedurals:"] {
            assert!(report.contains(label), "missing {label}");
        }
        stats.clear();
        assert_eq!(stats.scene.times.total_time, 0.0);
    }
}
