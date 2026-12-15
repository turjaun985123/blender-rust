//! Points to volume: SDF/fog grids from spheres at points, point-data
//! grids bucketing points into voxels, and kernel rasterization of point
//! attributes into dense grids (OpenVDB replaced by dense stand-ins).
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/points_to_volume.cc";
pub const ORIGINAL_LINES: u32 = 741;
pub const STATUS: &str = "written-partial: OpenVDB sparse trees replaced by dense grids with origin+voxel size; SDF narrow band computed over dense bounds";
use std::collections::HashMap;
pub type Vec3 = [f32; 3];
/// GEO_points_to_volume.hh values.
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(i32)]
pub enum PointRasterizeType { Scalar = 0, Vector = 1 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(i32)]
pub enum KernelType { NearestPoint = 0, Linear = 1, Quadratic = 2, Cubic = 3 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GridType { Float, Vec3, Points }
pub fn points_rasterize_attribute_type(t: PointRasterizeType) -> GridType {
    match t { PointRasterizeType::Scalar => GridType::Float, PointRasterizeType::Vector => GridType::Vec3 }
}
pub fn points_rasterize_grid_type(t: PointRasterizeType) -> GridType { points_rasterize_attribute_type(t) }
pub fn is_point_attribute_grid_supported(t: GridType) -> bool { t != GridType::Points }

pub mod kernel_functions {
    use super::{KernelType, Vec3};
    pub fn support_range(kernel: KernelType) -> f32 {
        match kernel { KernelType::NearestPoint => 0.5, KernelType::Linear => 1.0,
                       KernelType::Quadratic => 1.5, KernelType::Cubic => 2.0 }
    }
    pub fn kernel_range(kernel: KernelType) -> i32 { support_range(kernel).floor() as i32 }
    /// B-spline kernel weights (GEO_grid_samplers.hh formulas).
    pub fn kernel_eval_component(kernel: KernelType, x: f32) -> f32 {
        match kernel {
            KernelType::NearestPoint => if x >= -0.5 && x < 0.5 { 1.0 } else { 0.0 },
            KernelType::Linear => (1.0 - x.abs()).max(0.0),
            KernelType::Quadratic => {
                let ax = x.abs();
                if ax < 0.5 { 0.75 - x*x }
                else if ax < 1.5 { 0.5*(ax-1.5)*(ax-1.5) }
                else { 0.0 }
            }
            KernelType::Cubic => {
                let ax = x.abs();
                if ax < 1.0 { 2.0/3.0 - x*x + 0.5*ax*x*x }
                else if ax < 2.0 { let u = 2.0-ax; u*u*u/6.0 }
                else { 0.0 }
            }
        }
    }
    pub fn kernel_eval(kernel: KernelType, v: Vec3) -> Vec3 {
        [kernel_eval_component(kernel, v[0]),
         kernel_eval_component(kernel, v[1]),
         kernel_eval_component(kernel, v[2])]
    }
    pub fn kernel_weight(kernel: KernelType, v: Vec3) -> f32 {
        let w = kernel_eval(kernel, v); w[0]*w[1]*w[2]
    }
}
use kernel_functions::*;

#[derive(Clone, Debug)]
pub struct DenseGrid<T> {
    pub origin: [i32;3], pub dims: [usize;3], pub voxel_size: f32,
    pub background: T, pub data: Vec<T>,
}
impl<T: Clone> DenseGrid<T> {
    pub fn new(origin: [i32;3], dims: [usize;3], voxel_size: f32, background: T) -> Self {
        Self { origin, dims, voxel_size, background: background.clone(),
               data: vec![background; dims[0]*dims[1]*dims[2]] }
    }
    pub fn index(&self, ijk: [i32;3]) -> Option<usize> {
        let local = [ijk[0]-self.origin[0], ijk[1]-self.origin[1], ijk[2]-self.origin[2]];
        if local.iter().zip(&self.dims).any(|(&l,&d)| l < 0 || l as usize >= d) { return None; }
        Some((local[2] as usize*self.dims[1] + local[1] as usize)*self.dims[0] + local[0] as usize)
    }
    pub fn get(&self, ijk: [i32;3]) -> T {
        self.index(ijk).map(|i| self.data[i].clone()).unwrap_or_else(|| self.background.clone()) }
    pub fn voxel_center(&self, ijk: [i32;3]) -> Vec3 {
        [(ijk[0] as f32+0.5)*self.voxel_size, (ijk[1] as f32+0.5)*self.voxel_size,
         (ijk[2] as f32+0.5)*self.voxel_size]
    }
}
fn bounds(positions: &[Vec3], radii: &[f32], voxel_size: f32, pad: f32) -> ([i32;3],[usize;3]) {
    let mut min = [f32::INFINITY;3]; let mut max = [f32::NEG_INFINITY;3];
    for (i,p) in positions.iter().enumerate() {
        let r = radii.get(i).cloned().unwrap_or(0.0) + pad;
        for c in 0..3 { min[c]=min[c].min(p[c]-r); max[c]=max[c].max(p[c]+r); }
    }
    if positions.is_empty() { return ([0;3],[0;3]); }
    let origin = [ (min[0]/voxel_size).floor() as i32,
                   (min[1]/voxel_size).floor() as i32,
                   (min[2]/voxel_size).floor() as i32 ];
    let dims = [ ((max[0]/voxel_size).ceil() as i32 - origin[0]).max(0) as usize,
                 ((max[1]/voxel_size).ceil() as i32 - origin[1]).max(0) as usize,
                 ((max[2]/voxel_size).ceil() as i32 - origin[2]).max(0) as usize ];
    (origin, dims)
}
/// Signed distance to the union of spheres; background = narrow band width.
pub fn points_to_sdf_grid(positions: &[Vec3], radii: &[f32], voxel_size: f32) -> DenseGrid<f32> {
    let band = voxel_size * 3.0;
    let (origin, dims) = bounds(positions, radii, voxel_size, band);
    let mut grid = DenseGrid::new(origin, dims, voxel_size, band);
    for z in 0..dims[2] { for y in 0..dims[1] { for x in 0..dims[0] {
        let ijk = [origin[0]+x as i32, origin[1]+y as i32, origin[2]+z as i32];
        let center = grid.voxel_center(ijk);
        let mut sdf = band;
        for (i,p) in positions.iter().enumerate() {
            let r = radii.get(i).cloned().unwrap_or(0.0);
            let d = ((center[0]-p[0]).powi(2)+(center[1]-p[1]).powi(2)+(center[2]-p[2]).powi(2)).sqrt() - r;
            sdf = sdf.min(d);
        }
        let idx = grid.index(ijk).unwrap();
        grid.data[idx] = sdf.clamp(-band, band);
    }}}
    grid
}
/// Fog density: smooth falloff inside each sphere, max-combined, scaled.
pub fn fog_volume_grid_add_from_points(positions: &[Vec3], radii: &[f32],
                                       voxel_size: f32, density: f32) -> DenseGrid<f32> {
    let (origin, dims) = bounds(positions, radii, voxel_size, 0.0);
    let mut grid = DenseGrid::new(origin, dims, voxel_size, 0.0);
    for z in 0..dims[2] { for y in 0..dims[1] { for x in 0..dims[0] {
        let ijk = [origin[0]+x as i32, origin[1]+y as i32, origin[2]+z as i32];
        let center = grid.voxel_center(ijk);
        let mut value = 0.0f32;
        for (i,p) in positions.iter().enumerate() {
            let r = radii.get(i).cloned().unwrap_or(0.0).max(1e-6);
            let d = ((center[0]-p[0]).powi(2)+(center[1]-p[1]).powi(2)+(center[2]-p[2]).powi(2)).sqrt();
            let t = (1.0 - d/r).clamp(0.0, 1.0);
            value = value.max(t*t*(3.0-2.0*t)); // smoothstep
        }
        let idx = grid.index(ijk).unwrap();
        grid.data[idx] = value * density;
    }}}
    grid
}
pub fn sanitize_name_for_openvdb(name: &str) -> String {
    name.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_'|'|'|':')).collect()
}
pub fn add_unique_vdb_attribute_name(name: &str, used: &mut Vec<String>) -> String {
    let base = sanitize_name_for_openvdb(name);
    let mut candidate = base.clone(); let mut duplicates = 0;
    while used.contains(&candidate) {
        duplicates += 1;
        candidate = format!("{base}_{duplicates}");
    }
    used.push(candidate.clone()); candidate
}
pub fn find_vdb_attribute_name<'a>(map: &'a [(String,String)], name: &str) -> Option<&'a str> {
    map.iter().find(|(orig,_)| orig == name).map(|(_,internal)| internal.as_str())
}
#[derive(Clone, Default, Debug)]
pub struct PointDataGrid {
    pub voxel_size: f32,
    /// voxel coordinate -> point indices inside it
    pub voxels: HashMap<[i32;3], Vec<i32>>,
    pub positions: Vec<Vec3>,
    pub attribute_map: Vec<(String,String)>, // original -> internal name
    pub attributes: Vec<(String, Vec<f32>)>,
}
pub fn points_to_point_data_grid(positions: &[Vec3],
                                 attributes: &[(String, Vec<f32>)],
                                 voxel_size: f32) -> PointDataGrid {
    let mut grid = PointDataGrid { voxel_size, positions: positions.to_vec(), ..Default::default() };
    for (i,p) in positions.iter().enumerate() {
        // Points belong to the voxel whose center is closest.
        let key = [ (p[0]/voxel_size).round() as i32,
                    (p[1]/voxel_size).round() as i32,
                    (p[2]/voxel_size).round() as i32 ];
        grid.voxels.entry(key).or_default().push(i as i32);
    }
    let mut used = Vec::new();
    for (name, data) in attributes {
        let internal = add_unique_vdb_attribute_name(name, &mut used);
        grid.attribute_map.push((name.clone(), internal.clone()));
        grid.attributes.push((internal, data.clone()));
    }
    grid
}
pub struct PointRasterizeAttributeInfo { pub name: String, pub rasterize_type: PointRasterizeType }
/// Kernel-weighted splatting of a scalar point attribute into a grid
/// covering the point bounds padded by the kernel support.
pub fn points_rasterize_scalar(grid: &PointDataGrid, kernel: KernelType,
                               values: &[f32]) -> DenseGrid<f32> {
    let voxel_size = grid.voxel_size;
    let pad = support_range(kernel) * voxel_size;
    let zeros = vec![0.0; grid.positions.len()];
    let (origin, dims) = bounds(&grid.positions, &zeros, voxel_size, pad);
    let mut out = DenseGrid::new(origin, dims, voxel_size, 0.0);
    let range = kernel_range(kernel) + 1;
    for (i,p) in grid.positions.iter().enumerate() {
        let center = [ (p[0]/voxel_size).round() as i32,
                       (p[1]/voxel_size).round() as i32,
                       (p[2]/voxel_size).round() as i32 ];
        for dz in -range..=range { for dy in -range..=range { for dx in -range..=range {
            let ijk = [center[0]+dx, center[1]+dy, center[2]+dz];
            if let Some(idx) = out.index(ijk) {
                let voxel_center = out.voxel_center(ijk);
                let offset = [ (voxel_center[0]-p[0])/voxel_size,
                               (voxel_center[1]-p[1])/voxel_size,
                               (voxel_center[2]-p[2])/voxel_size ];
                out.data[idx] += values[i] * kernel_weight(kernel, offset);
            }
        }}}
    }
    out
}
pub fn points_rasterize(grid: &PointDataGrid, kernel: KernelType,
                        infos: &[PointRasterizeAttributeInfo]) -> Vec<(String, DenseGrid<f32>)> {
    infos.iter().filter_map(|info| {
        let internal = find_vdb_attribute_name(&grid.attribute_map, &info.name)?;
        let (_, data) = grid.attributes.iter().find(|(n,_)| n == internal)?;
        Some((info.name.clone(), points_rasterize_scalar(grid, kernel, data)))
    }).collect()
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn sdf_fog_and_rasterize() {
        let sdf = points_to_sdf_grid(&[[0.,0.,0.]], &[1.0], 0.5);
        assert!(sdf.get([0,0,0]) < 0.0);           // inside sphere
        assert!(sdf.get([10,10,10]) > 0.0);        // background
        let fog = fog_volume_grid_add_from_points(&[[0.,0.,0.]], &[1.0], 0.5, 2.0);
        assert!(fog.data.iter().cloned().fold(0.0f32, f32::max) > 0.0);
        assert_eq!(sanitize_name_for_openvdb("my attr!"), "myattr");
        let grid = points_to_point_data_grid(&[[0.,0.,0.],[0.1,0.,0.]],
            &[("w".into(), vec![1.,1.])], 1.0);
        let out = points_rasterize(&grid, KernelType::Linear,
            &[PointRasterizeAttributeInfo { name: "w".into(), rasterize_type: PointRasterizeType::Scalar }]);
        assert_eq!(out.len(), 1);
        assert!(out[0].1.data.iter().sum::<f32>() > 0.0);
        assert!((kernel_eval_component(KernelType::Cubic, 0.0) - 2.0/3.0).abs() < 1e-6);
    }
}
