//! Rust mirror of `source/blender/draw/engines/eevee/eevee_lookdev.cc` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_lookdev.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 652;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU sphere rendering, HDRI world probe capture and node-tree construction omitted; sphere geometry, LOD/extent math and world rotation mirrored on CPU";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vert { pub position: [f32; 3], pub normal: [f32; 3] }

/// Lat/lon sphere vertex, as generated for the lookdev spheres.
pub fn sphere_lat_lon_vert(lat: u32, lon: u32, lat_segments: u32, lon_segments: u32) -> Vert {
    let theta = core::f32::consts::PI * lat as f32 / lat_segments.max(1) as f32;
    let phi = 2.0 * core::f32::consts::TAU * 0.5 * lon as f32 / lon_segments.max(1) as f32;
    let p = [theta.sin() * phi.cos(), theta.sin() * phi.sin(), theta.cos()];
    Vert { position: p, normal: p }
}
pub fn sphere_geometry(lat_segments: u32, lon_segments: u32) -> (Vec<Vert>, Vec<[u32; 3]>) {
    let mut verts = Vec::new();
    for lat in 0..=lat_segments {
        for lon in 0..=lon_segments {
            verts.push(sphere_lat_lon_vert(lat, lon, lat_segments, lon_segments));
        }
    }
    let stride = lon_segments + 1;
    let mut tris = Vec::new();
    for lat in 0..lat_segments {
        for lon in 0..lon_segments {
            let a = lat * stride + lon;
            let b = a + stride;
            tris.push([a, b, a + 1]);
            tris.push([a + 1, b, b + 1]);
        }
    }
    (verts, tris)
}

pub fn clamp_f(v: f32, min: f32, max: f32) -> f32 { v.clamp(min, max) }
/// Viewport scale from region size vs reference size.
pub fn calc_viewport_scale(region: [i32; 2], reference: [i32; 2]) -> f32 {
    let sx = region[0] as f32 / reference[0].max(1) as f32;
    let sy = region[1] as f32 / reference[1].max(1) as f32;
    clamp_f(sx.min(sy), 0.0, 4.0)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SphereLod { Low, Medium, High }
pub fn calc_level_of_detail(viewport_scale: f32) -> SphereLod {
    if viewport_scale < 0.5 { SphereLod::Low }
    else if viewport_scale < 1.5 { SphereLod::Medium }
    else { SphereLod::High }
}
/// Sphere render extent: fraction of the smaller region dimension.
pub fn calc_sphere_extent(region: [i32; 2], scale: f32) -> [i32; 2] {
    let base = region[0].min(region[1]).max(0) as f32;
    let size = ((base * 0.125 * scale).round() as i32).clamp(16, 512);
    [size, size]
}

fn rotate_z(v: [f32; 3], angle: f32) -> [f32; 3] {
    let (s, c) = angle.sin_cos();
    [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]]
}
/// `rotate_world`: studio-light rotation about Z applied to a
/// direction (and its inverse for sampling the HDRI).
pub fn rotate_world(dir: [f32; 3], rotation_z: f32) -> [f32; 3] {
    rotate_z(dir, rotation_z)
}
pub fn rotate_world_probe_data(dir: [f32; 3], rotation_z: f32) -> [f32; 3] {
    rotate_z(dir, -rotation_z)
}

/// Mip write coordinates for storing the world probe into the atlas
/// (levels 0..4 as in the original store pass).
pub fn world_probe_mip_coords(offset: [i32; 2], extent: i32) -> Vec<([i32; 2], i32)> {
    (0..5).map(|mip| ([offset[0] >> mip, offset[1] >> mip],
                       (extent >> mip).max(1))).collect()
}

/// Node-tree construction descriptor for the lookdev world: the
/// original builds environment -> background -> output links.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldNodeGraph {
    pub nodes: Vec<&'static str>,
    pub links: Vec<(&'static str, &'static str)>,
}
pub fn build_world_node_graph(use_hdri: bool) -> WorldNodeGraph {
    if use_hdri {
        WorldNodeGraph {
            nodes: vec!["Environment Texture", "Background", "World Output"],
            links: vec![("Environment Texture.Color", "Background.Color"),
                        ("Background.Background", "World Output.Surface")],
        }
    } else {
        WorldNodeGraph {
            nodes: vec!["Background", "World Output"],
            links: vec![("Background.Background", "World Output.Surface")],
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LookdevState {
    pub rotation_z: f32,
    pub intensity: f32,
    pub blur: f32,
    pub spheres_synced: bool,
    pub display_synced: bool,
}
impl LookdevState {
    pub fn sync(&mut self, rotation_z: f32, intensity: f32, blur: f32) {
        self.rotation_z = rotation_z;
        self.intensity = intensity.max(0.0);
        self.blur = clamp_f(blur, 0.0, 1.0);
    }
    pub fn sync_pass(&mut self) { self.spheres_synced = true; }
    pub fn sync_display(&mut self) { self.display_synced = true; }
    /// Background color after intensity/blur approximation.
    pub fn background_color(&self, hdri_sample: [f32; 3], average: [f32; 3]) -> [f32; 3] {
        [0, 1, 2].map(|i| {
            let mixed = hdri_sample[i] * (1.0 - self.blur) + average[i] * self.blur;
            mixed * self.intensity
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sphere_geometry_counts() {
        let (verts, tris) = sphere_geometry(8, 16);
        assert_eq!(verts.len(), 9 * 17);
        assert_eq!(tris.len(), 8 * 16 * 2);
        for v in &verts {
            let l = (v.position[0].powi(2) + v.position[1].powi(2)
                     + v.position[2].powi(2)).sqrt();
            assert!((l - 1.0).abs() < 1e-5);
        }
    }
    #[test]
    fn rotation_roundtrip() {
        let d = [1.0, 0.0, 0.0];
        let r = rotate_world(d, 0.7);
        let back = rotate_world_probe_data(r, 0.7);
        for i in 0..3 { assert!((back[i] - d[i]).abs() < 1e-6); }
        assert_eq!(calc_sphere_extent([1920, 1080], 1.0), [135, 135]);
    }
}
