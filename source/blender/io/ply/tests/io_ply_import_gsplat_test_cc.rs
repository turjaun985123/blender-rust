//! Gaussian-splat PLY import tests: deterministic in-memory splat data, SH channel-major layout conversion and coefficient-count band handling.

pub const ORIGINAL_PATH: &str = "source/blender/io/ply/tests/io_ply_import_gsplat_test.cc";
pub const ORIGINAL_LINES: u32 = 326;
pub const STATUS: &str = "written-partial: PointCloud/attribute storage modeled as records; conversion logic and all cases/assertions preserved";

use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct PlyCustomAttribute { pub name: String, pub values: Vec<f32> }

#[derive(Debug, Clone, Default)]
pub struct PlyData {
    pub vertices: Vec<[f32; 3]>,
    pub vertex_custom_attr: Vec<PlyCustomAttribute>,
}
impl PlyData {
    pub fn attribute(&self, name: &str) -> Option<&[f32]> {
        self.vertex_custom_attr.iter().find(|a| a.name == name).map(|a| a.values.as_slice())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointCloudType { Gsplat }

#[derive(Debug, Clone)]
pub struct PointCloud {
    pub positions: Vec<[f32; 3]>,
    pub cloud_type: PointCloudType,
    pub radiance_base: Vec<[f32; 4]>,
    pub scales: Vec<[f32; 3]>,
    pub rotations: Vec<[f32; 4]>, // w, x, y, z
    pub sh: Vec<Vec<[f32; 3]>>,   // per coefficient, per point
}
impl PointCloud {
    pub fn totpoint(&self) -> usize { self.positions.len() }
    pub fn count_sh_attributes(&self) -> usize { self.sh.len() }
}

#[derive(Debug, Default)]
pub struct PlyImportParams { pub reports: Vec<String> }
impl PlyImportParams {
    pub fn has_warning_containing(&self, needle: &str) -> bool {
        self.reports.iter().any(|r| r.contains(needle))
    }
    pub fn has_any_report(&self) -> bool { !self.reports.is_empty() }
}

pub fn decode_scale(v: [f32; 3]) -> [f32; 3] { [v[0].exp(), v[1].exp(), v[2].exp()] }
pub fn decode_opacity(v: f32) -> f32 { 1.0 / (1.0 + (-v).exp()) }

fn normalize_quat(q: [f32; 4]) -> [f32; 4] {
    let len = q.iter().map(|c| c * c).sum::<f32>().sqrt();
    if len == 0.0 { return q; }
    [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
}

/// Complete SH bands: degree d has (d+1)^2 - 1 rest coefficients.
pub const COMPLETE_BANDS: [usize; 5] = [0, 3, 8, 15, 24];

pub fn convert_gsplat_ply_to_point_cloud(
    data: &PlyData,
    params: &mut PlyImportParams,
) -> Option<PointCloud> {
    let n = data.vertices.len();
    let required: Vec<&str> = vec!["f_dc_0", "f_dc_1", "f_dc_2", "opacity",
        "scale_0", "scale_1", "scale_2", "rot_0", "rot_1", "rot_2", "rot_3"];
    if required.iter().any(|name| data.attribute(name).is_none()) {
        return None;
    }
    let get = |name: &str, point: usize| data.attribute(name).unwrap()[point];
    let mut radiance_base = Vec::with_capacity(n);
    let mut scales = Vec::with_capacity(n);
    let mut rotations = Vec::with_capacity(n);
    for point in 0..n {
        radiance_base.push([
            get("f_dc_0", point), get("f_dc_1", point), get("f_dc_2", point),
            decode_opacity(get("opacity", point)),
        ]);
        scales.push(decode_scale([
            get("scale_0", point), get("scale_1", point), get("scale_2", point)]));
        rotations.push(normalize_quat([
            get("rot_0", point), get("rot_1", point),
            get("rot_2", point), get("rot_3", point)]));
    }
    // f_rest_<i>: channel-major in the file.
    let mut rest: HashMap<usize, &[f32]> = HashMap::new();
    for attr in &data.vertex_custom_attr {
        if let Some(idx) = attr.name.strip_prefix("f_rest_")
            .and_then(|s| s.parse::<usize>().ok()) {
            rest.insert(idx, &attr.values);
        }
    }
    let num_rest = rest.len();
    let mut sh: Vec<Vec<[f32; 3]>> = Vec::new();
    if num_rest > 0 {
        if num_rest % 3 != 0 || num_rest / 3 > 24 {
            params.reports.push(
                "Unsupported number of spherical harmonics coefficients".into());
        } else {
            let per_channel = num_rest / 3;
            let kept = COMPLETE_BANDS.iter().copied()
                .filter(|&b| b <= per_channel).max().unwrap_or(0);
            if kept != per_channel {
                params.reports.push(
                    "Truncated spherical harmonics to a complete band".into());
            }
            for coefficient in 0..kept {
                let mut values = Vec::with_capacity(n);
                for point in 0..n {
                    values.push([
                        rest[&(0 * per_channel + coefficient)][point],
                        rest[&(1 * per_channel + coefficient)][point],
                        rest[&(2 * per_channel + coefficient)][point],
                    ]);
                }
                sh.push(values);
            }
        }
    }
    Some(PointCloud {
        positions: data.vertices.clone(),
        cloud_type: PointCloudType::Gsplat,
        radiance_base, scales, rotations, sh,
    })
}

/// Deterministic gaussian splat PLY data, built fully in memory. The
/// f_rest values encode (channel, coefficient, point) so channel-major
/// confusion fails loudly.
pub struct GsplatPlyDataBuilder {
    pub num_points: usize,
    pub num_rest_attributes: usize,
}
impl GsplatPlyDataBuilder {
    pub fn new(num_points: usize, num_rest_attributes: usize) -> Self {
        Self { num_points, num_rest_attributes }
    }
    pub fn position(&self, point: usize) -> [f32; 3] {
        let s = (point + 1) as f32;
        [s, 2.0 * s, 3.0 * s]
    }
    pub fn f_dc(&self, point: usize, channel: usize) -> f32 {
        0.5 + channel as f32 + 0.25 * point as f32
    }
    pub fn opacity(&self, point: usize) -> f32 { 0.25 * point as f32 - 0.5 }
    pub fn scale(&self, point: usize, axis: usize) -> f32 {
        -1.0 + 0.5 * axis as f32 + 0.125 * point as f32
    }
    pub fn rotation(&self, point: usize, component: usize) -> f32 {
        if component == 0 { 1.0 } else { 0.0625 * point as f32 }
    }
    pub fn f_rest(&self, point: usize, attribute_index: usize) -> f32 {
        let num_file_coefficients = (self.num_rest_attributes / 3).max(1);
        let channel = attribute_index / num_file_coefficients;
        let coefficient = attribute_index % num_file_coefficients;
        100.0 * channel as f32 + coefficient as f32 + 0.25 * point as f32
    }
    pub fn expected_sh(&self, point: usize, coefficient: usize) -> [f32; 3] {
        let base = coefficient as f32 + 0.25 * point as f32;
        [base, 100.0 + base, 200.0 + base]
    }
    pub fn build(&self) -> PlyData {
        let mut data = PlyData {
            vertices: (0..self.num_points).map(|p| self.position(p)).collect(),
            ..Default::default()
        };
        let mut add = |data: &mut PlyData, name: String, f: &dyn Fn(usize) -> f32| {
            data.vertex_custom_attr.push(PlyCustomAttribute {
                name, values: (0..self.num_points).map(f).collect() });
        };
        for channel in 0..3 {
            add(&mut data, format!("f_dc_{channel}"), &|p| self.f_dc(p, channel));
        }
        add(&mut data, "opacity".into(), &|p| self.opacity(p));
        for axis in 0..3 {
            add(&mut data, format!("scale_{axis}"), &|p| self.scale(p, axis));
        }
        for component in 0..4 {
            add(&mut data, format!("rot_{component}"), &|p| self.rotation(p, component));
        }
        for i in 0..self.num_rest_attributes {
            add(&mut data, format!("f_rest_{i}"), &|p| self.f_rest(p, i));
        }
        data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expect_sh_attributes(cloud: &PointCloud, builder: &GsplatPlyDataBuilder,
                            expected_num_coefficients: usize) {
        assert_eq!(cloud.count_sh_attributes(), expected_num_coefficients);
        for coefficient in 0..expected_num_coefficients {
            for point in 0..builder.num_points {
                assert_eq!(cloud.sh[coefficient][point],
                           builder.expected_sh(point, coefficient),
                           "coefficient {coefficient} point {point}");
            }
        }
    }

    #[test]
    fn missing_required_attributes() {
        let mut params = PlyImportParams::default();
        let data = PlyData { vertices: vec![[0.0; 3]], ..Default::default() };
        assert!(convert_gsplat_ply_to_point_cloud(&data, &mut params).is_none());
    }

    #[test]
    fn basic_attributes() {
        let builder = GsplatPlyDataBuilder::new(3, 9);
        let mut params = PlyImportParams::default();
        let cloud = convert_gsplat_ply_to_point_cloud(&builder.build(), &mut params).unwrap();
        assert_eq!(cloud.totpoint(), 3);
        assert_eq!(cloud.cloud_type, PointCloudType::Gsplat);
        for point in 0..builder.num_points {
            for axis in 0..3 {
                assert_eq!(cloud.positions[point][axis], builder.position(point)[axis]);
                assert_eq!(cloud.radiance_base[point][axis], builder.f_dc(point, axis));
                assert_eq!(cloud.scales[point][axis], decode_scale([
                    builder.scale(point, 0), builder.scale(point, 1),
                    builder.scale(point, 2)])[axis]);
            }
            assert_eq!(cloud.radiance_base[point][3],
                       decode_opacity(builder.opacity(point)));
            let expected = normalize_quat([
                builder.rotation(point, 0), builder.rotation(point, 1),
                builder.rotation(point, 2), builder.rotation(point, 3)]);
            assert_eq!(cloud.rotations[point], expected);
        }
    }

    #[test]
    fn canonical_counts_import_all_coefficients() {
        for num_coefficients in [0usize, 3, 8, 15, 24] {
            let builder = GsplatPlyDataBuilder::new(2, num_coefficients * 3);
            let mut params = PlyImportParams::default();
            let cloud = convert_gsplat_ply_to_point_cloud(
                &builder.build(), &mut params).unwrap();
            expect_sh_attributes(&cloud, &builder, num_coefficients);
            assert!(!params.has_any_report(),
                    "for coefficient count {num_coefficients}");
        }
    }

    #[test]
    fn non_canonical_count_keeps_channels() {
        // 4 per channel: only degree 1 (3 coefficients) is complete.
        let builder = GsplatPlyDataBuilder::new(2, 4 * 3);
        let mut params = PlyImportParams::default();
        let cloud = convert_gsplat_ply_to_point_cloud(&builder.build(), &mut params).unwrap();
        expect_sh_attributes(&cloud, &builder, 3);
        assert!(params.has_warning_containing("spherical harmonics"));
    }

    #[test]
    fn mid_band_count_keeps_channels() {
        // 17 per channel: degrees up to 3 (15 coefficients) are complete.
        let builder = GsplatPlyDataBuilder::new(2, 17 * 3);
        let mut params = PlyImportParams::default();
        let cloud = convert_gsplat_ply_to_point_cloud(&builder.build(), &mut params).unwrap();
        expect_sh_attributes(&cloud, &builder, 15);
        assert!(params.has_warning_containing("spherical harmonics"));
    }

    #[test]
    fn count_not_multiple_of_three_drops_sh() {
        let builder = GsplatPlyDataBuilder::new(2, 7);
        let mut params = PlyImportParams::default();
        let cloud = convert_gsplat_ply_to_point_cloud(&builder.build(), &mut params).unwrap();
        assert_eq!(cloud.count_sh_attributes(), 0);
        assert!(params.has_warning_containing("spherical harmonics"));
    }

    #[test]
    fn above_max_degree_drops_sh() {
        // 25 per channel is beyond supported degree 4.
        let builder = GsplatPlyDataBuilder::new(2, 25 * 3);
        let mut params = PlyImportParams::default();
        let cloud = convert_gsplat_ply_to_point_cloud(&builder.build(), &mut params).unwrap();
        assert_eq!(cloud.count_sh_attributes(), 0);
        assert!(params.has_warning_containing("spherical harmonics"));
    }
}
