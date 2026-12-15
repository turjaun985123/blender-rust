//! Rust counterpart of upstream `usd_reader_nurbs.hh`: NURBS curves
//! reader declaration.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_nurbs.hh";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

/// Stand-in `UsdGeomNurbsCurves` prim data at one time sample.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NurbsPrimData {
    pub points: Vec<[f32; 3]>,
    pub counts: Vec<i32>,
    pub orders: Vec<i32>,
    pub knots: Vec<f64>,
    pub point_weights: Vec<f64>,
    pub widths: Vec<f32>,
    /// Width interpolation token (`constant`/`varying`/`vertex`).
    pub widths_interpolation: String,
    pub velocities: Vec<[f32; 3]>,
}

/// Time-varying flags for the attributes the reader checks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NurbsAnimatedFlags {
    pub points: bool,
    pub widths: bool,
    pub point_weights: bool,
    pub any_primvar: bool,
}

/// Reader declared by the header; behavior in the `_cc` counterpart.
#[derive(Debug, Clone, PartialEq)]
pub struct UsdNurbsReader {
    pub prim_path: String,
    pub name: String,
    pub prim_valid: bool,
    pub data: NurbsPrimData,
    pub animated: NurbsAnimatedFlags,
    pub warnings: Vec<String>,
}

impl UsdNurbsReader {
    pub fn new(prim_path: &str, name: &str) -> Self {
        Self {
            prim_path: prim_path.into(),
            name: name.into(),
            prim_valid: true,
            data: NurbsPrimData::default(),
            animated: NurbsAnimatedFlags::default(),
            warnings: Vec::new(),
        }
    }
    pub fn valid(&self) -> bool {
        self.prim_valid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reader_defaults() {
        let reader = UsdNurbsReader::new("/Curves", "Curves");
        assert!(reader.valid());
        assert!(reader.data.counts.is_empty());
    }
}
