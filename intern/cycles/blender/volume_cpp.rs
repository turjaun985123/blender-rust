//! Volume sync: fluid-smoke grids and OpenVDB-style volume grids become
//! named volume attributes with loaders. Own-word mirror over dense-grid
//! stand-ins; see STATUS for the host/VDB seams.
pub const ORIGINAL_PATH: &str = "intern/cycles/blender/volume.cpp";
pub const ORIGINAL_LINES: u32 = 429;
pub const STATUS: &str = "written-partial: OpenVDB grid access and tree-user lifetime, fluid RNA grid reads, velocity-grid component merge";
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttributeStandard { #[default] None, Density, Color, Temperature,
    Velocity, Flame, Heat }
impl AttributeStandard {
    pub fn name(self) -> &'static str {
        match self { Self::None => "", Self::Density => "density", Self::Color => "color",
            Self::Temperature => "temperature", Self::Velocity => "velocity",
            Self::Flame => "flame", Self::Heat => "heat" }
    }
    pub fn channels(self) -> usize {
        match self { Self::Color | Self::Velocity => 3, _ => 1 }
    }
}
/// Dense voxel grid produced by a loader.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DenseGrid {
    pub width: usize, pub height: usize, pub depth: usize, pub channels: usize,
    pub voxels: Vec<f32>,
    pub transform_origin: [f32; 3], pub transform_scale: [f32; 3],
}
impl DenseGrid {
    pub fn voxel_count(&self) -> usize { self.width * self.height * self.depth }
    pub fn is_valid(&self) -> bool {
        self.voxel_count() > 0 && self.voxels.len() == self.voxel_count() * self.channels
    }
}

/// Fluid domain stand-in: resolution, noise flag and named dense grids.
#[derive(Clone, Debug, Default)]
pub struct FluidDomain {
    pub resolution: [usize; 3],
    pub use_noise: bool,
    pub noise_amplify: usize,
    pub grids: BTreeMap<String, Vec<f32>>,
    pub texspace_loc: [f32; 3],
    pub texspace_size: [f32; 3],
}
/// Loader for one smoke attribute. Equality is domain + attribute, so an
/// unchanged domain reuses the cached grid.
#[derive(Clone, Debug, PartialEq)]
pub struct BlenderSmokeLoader {
    pub domain_id: u64,
    pub attribute: AttributeStandard,
    pub clipping: f32,
    pub texspace_loc: [f32; 3],
    pub texspace_size: [f32; 3],
}
impl BlenderSmokeLoader {
    pub fn new(domain_id: u64, attribute: AttributeStandard, clipping: f32,
               domain: &FluidDomain) -> Self {
        Self { domain_id, attribute, clipping,
               texspace_loc: domain.texspace_loc, texspace_size: domain.texspace_size }
    }
    fn grid_property(&self) -> &'static str {
        match self.attribute {
            AttributeStandard::Density => "density_grid",
            AttributeStandard::Flame => "flame_grid",
            AttributeStandard::Color => "color_grid",
            AttributeStandard::Velocity => "velocity_grid",
            AttributeStandard::Heat => "heat_grid",
            AttributeStandard::Temperature => "temperature_grid",
            AttributeStandard::None => "",
        }
    }
    pub fn get_voxels(&self, domain: &FluidDomain, width: usize, height: usize,
                      depth: usize, channels: usize) -> Option<Vec<f32>> {
        let raw = domain.grids.get(self.grid_property())?;
        let expected = width * height * depth * channels;
        if raw.len() < expected { return None; }
        let mut voxels = raw[..expected].to_vec();
        // Colour is stored premultiplied by density; un-premultiply where
        // density is available so interpolation behaves.
        if self.attribute == AttributeStandard::Color {
            if let Some(density) = domain.grids.get("density_grid") {
                for (i, px) in voxels.chunks_exact_mut(3).enumerate() {
                    let d = density.get(i).copied().unwrap_or(0.0);
                    if d > 0.0 { for c in px.iter_mut() { *c /= d; } }
                }
            }
        }
        Some(voxels)
    }
    /// Build the dense grid, applying the noise amplification factor to
    /// the resolution and the half-voxel offset to the transform.
    pub fn load_grid(&self, domain: &FluidDomain) -> Option<DenseGrid> {
        let amplify = if domain.use_noise { domain.noise_amplify.max(1) } else { 1 };
        let [w, h, d] = domain.resolution.map(|r| r * amplify);
        if w == 0 || h == 0 || d == 0 { return None; }
        let channels = self.attribute.channels();
        let voxels = self.get_voxels(domain, w, h, d, channels)?;
        let half_voxel = [0.5 / w as f32, 0.5 / h as f32, 0.5 / d as f32];
        let origin = std::array::from_fn(|a| {
            self.texspace_loc[a] - self.texspace_size[a]
                + 2.0 * self.texspace_size[a] * half_voxel[a]
        });
        let scale = std::array::from_fn(|a| 2.0 * self.texspace_size[a]);
        Some(DenseGrid { width: w, height: h, depth: d, channels, voxels,
                         transform_origin: origin, transform_scale: scale })
    }
    pub fn equals(&self, other: &BlenderSmokeLoader) -> bool {
        self.domain_id == other.domain_id && self.attribute == other.attribute
    }
}

/// One named grid of a volume object.
#[derive(Clone, Debug, Default)]
pub struct VolumeGridInfo {
    pub name: String, pub channels: usize,
    pub grid: Option<DenseGrid>,
}
#[derive(Clone, Debug, Default)]
pub struct BVolume {
    pub name: String,
    pub grids: Vec<VolumeGridInfo>,
    pub velocity_grid: String,
    pub velocity_x_grid: String,
    pub velocity_y_grid: String,
    pub velocity_z_grid: String,
}
/// Loader bound to one named grid of one volume object.
#[derive(Clone, Debug, PartialEq)]
pub struct BlenderVolumeLoader {
    pub volume_name: String,
    pub grid_name: String,
    pub clipping: f32,
    pub found: bool,
}
impl BlenderVolumeLoader {
    pub fn new(volume: &BVolume, grid_name: &str, clipping: f32) -> Self {
        Self { volume_name: volume.name.clone(), grid_name: grid_name.into(), clipping,
               found: volume.grids.iter().any(|g| g.name == grid_name) }
    }
    pub fn load_grid(&self, volume: &BVolume) -> Option<DenseGrid> {
        volume.grids.iter().find(|g| g.name == self.grid_name)
            .and_then(|g| g.grid.clone())
    }
    pub fn equals(&self, other: &BlenderVolumeLoader) -> bool {
        self.volume_name == other.volume_name && self.grid_name == other.grid_name
    }
}

/// Volume attribute set being synced.
#[derive(Clone, Debug, Default)]
pub struct Volume {
    pub attributes: BTreeMap<String, DenseGrid>,
    pub needed_std: Vec<AttributeStandard>,
    pub needed_named: Vec<String>,
    pub merged: bool,
}
impl Volume {
    pub fn need_attribute_std(&self, std: AttributeStandard) -> bool {
        self.needed_std.contains(&std)
    }
    pub fn need_attribute_named(&self, name: &str) -> bool {
        self.needed_named.iter().any(|n| n == name)
    }
    pub fn merge_grids(&mut self) { self.merged = true; }
}
fn standard_for_grid_name(name: &str) -> AttributeStandard {
    match name { "density" => AttributeStandard::Density,
        "color" | "Cd" => AttributeStandard::Color,
        "temperature" => AttributeStandard::Temperature,
        "velocity" | "vel" => AttributeStandard::Velocity,
        "flame" => AttributeStandard::Flame,
        "heat" => AttributeStandard::Heat,
        _ => AttributeStandard::None }
}

/// Sync a fluid-smoke object: every needed standard attribute that the
/// domain provides gets a loader-built grid.
pub fn sync_smoke_volume(domain_id: u64, domain: &FluidDomain, volume: &mut Volume,
                         clipping: f32) {
    for std in [AttributeStandard::Density, AttributeStandard::Color,
                AttributeStandard::Temperature, AttributeStandard::Velocity,
                AttributeStandard::Flame, AttributeStandard::Heat] {
        if !volume.need_attribute_std(std) && !volume.need_attribute_named(std.name()) {
            continue;
        }
        let loader = BlenderSmokeLoader::new(domain_id, std, clipping, domain);
        if let Some(grid) = loader.load_grid(domain) {
            volume.attributes.insert(std.name().to_string(), grid);
        }
    }
}
/// Sync a volume object: grids are exposed under their standard name
/// when needed as such, and under their own name when needed by name;
/// custom velocity grid names map to the velocity standard.
pub fn sync_volume_object(b_volume: &BVolume, volume: &mut Volume, clipping: f32) {
    for grid in &b_volume.grids {
        let mut std = standard_for_grid_name(&grid.name);
        if grid.name == b_volume.velocity_grid
            || grid.name == b_volume.velocity_x_grid
            || grid.name == b_volume.velocity_y_grid
            || grid.name == b_volume.velocity_z_grid {
            std = AttributeStandard::Velocity;
        }
        let need_std = std != AttributeStandard::None && volume.need_attribute_std(std);
        let need_named = volume.need_attribute_named(&grid.name);
        if !need_std && !need_named { continue; }
        let loader = BlenderVolumeLoader::new(b_volume, &grid.name, clipping);
        if let Some(dense) = loader.load_grid(b_volume) {
            if need_std { volume.attributes.insert(std.name().to_string(), dense.clone()); }
            if need_named { volume.attributes.insert(grid.name.clone(), dense); }
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VolumeObjectKind { #[default] None, Smoke, VolumeObject }
/// Top-level sync dispatch, then grid merging.
pub fn sync_volume(kind: VolumeObjectKind, domain_id: u64,
                   domain: Option<&FluidDomain>, b_volume: Option<&BVolume>,
                   volume: &mut Volume, clipping: f32) {
    match kind {
        VolumeObjectKind::VolumeObject => {
            if let Some(v) = b_volume { sync_volume_object(v, volume, clipping); }
        }
        VolumeObjectKind::Smoke => {
            if let Some(d) = domain { sync_smoke_volume(domain_id, d, volume, clipping); }
        }
        VolumeObjectKind::None => {}
    }
    volume.merge_grids();
}
#[cfg(test)]
mod tests {
    use super::*;
    fn domain() -> FluidDomain {
        let mut grids = BTreeMap::new();
        grids.insert("density_grid".to_string(), vec![0.5; 8]);
        grids.insert("color_grid".to_string(), vec![0.25; 24]);
        FluidDomain { resolution: [2, 2, 2], grids,
            texspace_size: [1.0; 3], ..Default::default() }
    }
    #[test] fn smoke_density_and_unpremultiplied_colour() {
        let d = domain();
        let mut v = Volume { needed_std: vec![AttributeStandard::Density,
            AttributeStandard::Color], ..Default::default() };
        sync_volume(VolumeObjectKind::Smoke, 1, Some(&d), None, &mut v, 0.0);
        assert!(v.merged && v.attributes["density"].is_valid());
        assert_eq!(v.attributes["color"].voxels[0], 0.5);
    }
    #[test] fn volume_grid_named_and_standard() {
        let dense = DenseGrid { width: 1, height: 1, depth: 1, channels: 1,
            voxels: vec![2.0], ..Default::default() };
        let bv = BVolume { name: "V".into(), velocity_grid: "vel_custom".into(),
            grids: vec![VolumeGridInfo { name: "vel_custom".into(), channels: 3,
                grid: Some(dense) }], ..Default::default() };
        let mut v = Volume { needed_std: vec![AttributeStandard::Velocity],
            needed_named: vec!["vel_custom".into()], ..Default::default() };
        sync_volume_object(&bv, &mut v, 0.0);
        assert!(v.attributes.contains_key("velocity")
            && v.attributes.contains_key("vel_custom"));
    }
}
