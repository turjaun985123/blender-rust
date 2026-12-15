//! Shared declarations for the CurvesGeometry RNA editing operations.
//!
//! Upstream this header only declares five functions (implemented in
//! `rna_curves_api.cc`) so other RNA files can reuse them. The port keeps
//! that split: the operation surface is a trait over a local geometry
//! model, a report sink stands in for `ReportList`, and the concrete
//! behaviour lives with the curves API conversion.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_curves_utils.hh";
pub const ORIGINAL_LINES: usize = 53;
pub const STATUS: &str = "written";

/// Severity of a report, mirroring the upstream report levels used here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportLevel {
    Error,
    Warning,
    Info,
}

/// One reported message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub level: ReportLevel,
    pub message: String,
}

/// Stand-in for `ReportList`: collects messages instead of printing them.
#[derive(Debug, Default, Clone)]
pub struct ReportList {
    pub reports: Vec<Report>,
}

impl ReportList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn error(&mut self, message: impl Into<String>) {
        self.reports.push(Report { level: ReportLevel::Error, message: message.into() });
    }

    pub fn has_error(&self) -> bool {
        self.reports.iter().any(|r| r.level == ReportLevel::Error)
    }

    pub fn last_error(&self) -> Option<&str> {
        self.reports
            .iter()
            .rev()
            .find(|r| r.level == ReportLevel::Error)
            .map(|r| r.message.as_str())
    }
}

/// Minimal geometry surface the declared operations act on: curve sizes
/// in points, in curve order. The full attribute-carrying geometry is
/// modelled in the curves API conversion.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CurvesGeometry {
    pub curve_sizes: Vec<i32>,
    /// Set when an operation changed the curve/point topology.
    pub topology_changed: bool,
}

impl CurvesGeometry {
    pub fn curves_num(&self) -> i32 {
        self.curve_sizes.len() as i32
    }

    pub fn points_num(&self) -> i32 {
        self.curve_sizes.iter().sum()
    }
}

/// The five operations declared by the header. Each returns `false` and
/// reports an error when its arguments are rejected, exactly like the
/// upstream `bool` results. A `None` index list means "all curves".
pub trait CurvesGeometryOps {
    fn add_curves(&mut self, reports: &mut ReportList, sizes: &[i32]) -> bool;
    fn remove_curves(&mut self, reports: &mut ReportList, indices: Option<&[i32]>) -> bool;
    fn resize_curves(
        &mut self,
        reports: &mut ReportList,
        sizes: &[i32],
        indices: Option<&[i32]>,
    ) -> bool;
    fn reorder_curves(&mut self, reports: &mut ReportList, new_to_old: &[i32]) -> bool;
    fn set_types(
        &mut self,
        reports: &mut ReportList,
        curve_type: i32,
        indices: Option<&[i32]>,
    ) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_list_collects_errors() {
        let mut reports = ReportList::new();
        assert!(!reports.has_error());
        reports.error("boom");
        assert!(reports.has_error());
        assert_eq!(reports.last_error(), Some("boom"));
    }

    #[test]
    fn geometry_counts() {
        let geo = CurvesGeometry { curve_sizes: vec![3, 5], topology_changed: false };
        assert_eq!(geo.curves_num(), 2);
        assert_eq!(geo.points_num(), 8);
    }
}
