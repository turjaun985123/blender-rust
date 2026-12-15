//! Rust counterpart of upstream `usd_reader_particlefield.cc`: imports
//! `UsdVolParticleField3DGaussianSplat` into a GSplat point cloud.
//! Attributes may be float- or half-backed; values arrive widened.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_particlefield.cc";
pub const ORIGINAL_LINES: u32 = 262;
pub const STATUS: &str = "written";

pub const OB_POINTCLOUD: i32 = 28;

#[derive(Debug, Clone, PartialEq)]
pub struct WrappedArray<T> {
    pub values: Vec<T>,
    pub uses_float: bool,
    pub might_be_time_varying: bool,
}

impl<T> Default for WrappedArray<T> {
    fn default() -> Self {
        Self { values: Vec::new(), uses_float: true, might_be_time_varying: false }
    }
}

impl<T> WrappedArray<T> {
    pub fn len(&self) -> usize {
        self.values.len()
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParticleFieldPrim {
    pub path: String,
    pub name: String,
    pub valid: bool,
    pub positions: WrappedArray<[f32; 3]>,
    pub scales: WrappedArray<[f32; 3]>,
    pub opacities: WrappedArray<f32>,
    pub orientations: WrappedArray<[f32; 4]>,
    pub radiance_coefficients: WrappedArray<[f32; 3]>,
    pub sh_degree: i32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GsplatPointCloud {
    pub positions: Vec<[f32; 3]>,
    pub radiance_base: Vec<[f32; 4]>,
    pub scales: Vec<[f32; 3]>,
    pub rotations: Vec<[f32; 4]>,
    pub sh_attributes: Vec<Vec<[f32; 3]>>,
    pub sh_degree: i32,
}

impl GsplatPointCloud {
    pub fn totpoint(&self) -> usize {
        self.positions.len()
    }
    fn new_gsplat(points: usize, degree: i32) -> Self {
        let coeff_size = ((degree + 1) * (degree + 1)) as usize;
        Self {
            positions: vec![[0.0; 3]; points],
            radiance_base: vec![[0.0; 4]; points],
            scales: vec![[0.0; 3]; points],
            rotations: vec![[1.0, 0.0, 0.0, 0.0]; points],
            sh_attributes: vec![vec![[0.0; 3]; points]; coeff_size.saturating_sub(1)],
            sh_degree: degree,
        }
    }
}

fn normalize_quat(q: [f32; 4]) -> [f32; 4] {
    let length = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if length == 0.0 {
        return q;
    }
    [q[0] / length, q[1] / length, q[2] / length, q[3] / length]
}

#[derive(Debug, Clone, PartialEq)]
pub struct UsdParticleFieldReader {
    pub prim: ParticleFieldPrim,
    pub object_type: Option<i32>,
    pub point_cloud: Option<GsplatPointCloud>,
    pub has_cache_modifier: bool,
    pub warnings: Vec<String>,
}

impl UsdParticleFieldReader {
    pub fn new(prim: ParticleFieldPrim) -> Self {
        Self {
            prim,
            object_type: None,
            point_cloud: None,
            has_cache_modifier: false,
            warnings: Vec::new(),
        }
    }

    pub fn valid(&self) -> bool {
        self.prim.valid
    }

    pub fn create_object(&mut self) {
        self.object_type = Some(OB_POINTCLOUD);
        self.point_cloud = Some(GsplatPointCloud::default());
    }

    pub fn is_animated(&self) -> bool {
        self.prim.positions.might_be_time_varying
            || self.prim.scales.might_be_time_varying
            || self.prim.opacities.might_be_time_varying
            || self.prim.orientations.might_be_time_varying
            || self.prim.radiance_coefficients.might_be_time_varying
    }

    pub fn read_geometry(&mut self, _time: f64) {
        let prim = self.prim.clone();
        let points = prim.positions.len();
        if points > i32::MAX as usize {
            self.warnings.push(format!(
                "ParticleField '{}' has an unsupported number of points.",
                prim.path
            ));
            return;
        }
        let degree = prim.sh_degree;
        if !(0..=4).contains(&degree) {
            self.warnings.push(format!(
                "ParticleField '{}' has an unsupported spherical harmonics degree.",
                prim.path
            ));
            return;
        }
        if prim.scales.len() != points
            || prim.opacities.len() != points
            || prim.orientations.len() != points
        {
            self.warnings.push(format!(
                "ParticleField '{}' has incorrect data sizes.",
                prim.path
            ));
            return;
        }
        let coeff_element_size = ((degree + 1) * (degree + 1)) as usize;
        if prim.radiance_coefficients.len() != points * coeff_element_size {
            self.warnings.push(format!(
                "ParticleField '{}' has an incorrect amount of spherical harmonics data.",
                prim.path
            ));
            return;
        }

        let needs_new = self
            .point_cloud
            .as_ref()
            .map(|cloud| cloud.totpoint() != points || cloud.sh_degree != degree)
            .unwrap_or(true);
        if needs_new {
            self.point_cloud = Some(GsplatPointCloud::new_gsplat(points, degree));
        }
        let cloud = self.point_cloud.as_mut().expect("created above");
        cloud.positions.copy_from_slice(&prim.positions.values);
        let num_sh_dimensions = coeff_element_size - 1;
        for i in 0..points {
            let offset = i * coeff_element_size;
            let base = prim.radiance_coefficients.values[offset];
            cloud.radiance_base[i] = [base[0], base[1], base[2], prim.opacities.values[i]];
            cloud.scales[i] = prim.scales.values[i];
            cloud.rotations[i] = normalize_quat(prim.orientations.values[i]);
            for dimension in 0..num_sh_dimensions {
                cloud.sh_attributes[dimension][i] =
                    prim.radiance_coefficients.values[offset + dimension + 1];
            }
        }
    }

    pub fn read_object_data(&mut self, time: f64) {
        self.read_geometry(time);
        if self.is_animated() {
            self.has_cache_modifier = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prim(degree: i32) -> ParticleFieldPrim {
        let coeff = ((degree + 1) * (degree + 1)) as usize;
        ParticleFieldPrim {
            path: "/Splats".into(),
            name: "Splats".into(),
            valid: true,
            positions: WrappedArray {
                values: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
                ..Default::default()
            },
            scales: WrappedArray { values: vec![[0.1; 3], [0.2; 3]], ..Default::default() },
            opacities: WrappedArray { values: vec![0.5, 0.75], ..Default::default() },
            orientations: WrappedArray {
                values: vec![[2.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]],
                ..Default::default()
            },
            radiance_coefficients: WrappedArray {
                values: (0..2 * coeff).map(|i| [i as f32, 0.0, 0.0]).collect(),
                ..Default::default()
            },
            sh_degree: degree,
        }
    }

    #[test]
    fn degree_one_layout() {
        let mut reader = UsdParticleFieldReader::new(prim(1));
        reader.create_object();
        reader.read_object_data(0.0);
        let cloud = reader.point_cloud.as_ref().unwrap();
        assert_eq!(cloud.totpoint(), 2);
        assert_eq!(cloud.radiance_base[0], [0.0, 0.0, 0.0, 0.5]);
        assert_eq!(cloud.radiance_base[1], [4.0, 0.0, 0.0, 0.75]);
        assert_eq!(cloud.sh_attributes.len(), 3);
        assert_eq!(cloud.sh_attributes[0][1], [5.0, 0.0, 0.0]);
        // Rotation normalized.
        assert_eq!(cloud.rotations[0], [1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn bad_degree_and_sizes_warn() {
        let mut reader = UsdParticleFieldReader::new(prim(5));
        reader.create_object();
        reader.read_geometry(0.0);
        assert_eq!(reader.warnings.len(), 1);
        assert_eq!(reader.point_cloud.as_ref().unwrap().totpoint(), 0);

        let mut p = prim(0);
        p.scales.values.pop();
        let mut reader = UsdParticleFieldReader::new(p);
        reader.create_object();
        reader.read_geometry(0.0);
        assert_eq!(reader.warnings.len(), 1);
    }
}
