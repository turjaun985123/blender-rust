//! Rust conversion of upstream Blender file `scripts/modules/bpy_extras/wm_utils/progress_report.py`.
//!
//! Module API (0 functions, 2 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy_extras/wm_utils/progress_report.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 160;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: window-manager progress display (bpy.context.window_manager) omitted; counting/formatting logic implemented";

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('ProgressReport', 'ProgressReportSubstep')"),
];

/// Every class in the original (name, method names in source order).
pub const MODULE_CLASSES: &[(&str, &[&str])] = &[
    ("ProgressReport", &["__init__", "__enter__", "__exit__", "start", "finalize", "update", "enter_substeps", "step", "leave_substeps"]),
    ("ProgressReportSubstep", &["__init__", "__enter__", "__exit__", "enter_substeps", "step", "leave_substeps"]),
];

/// Progress reporting with nested substeps, mirroring `ProgressReport`:
/// counts steps, formats the familiar `[step/total]` style messages and
/// tracks substep ranges. Rendering to the window manager is omitted;
/// messages are collected in `log` instead.
#[derive(Debug, Default, Clone)]
pub struct ProgressReport {
    pub total_steps: i64,
    pub current_step: i64,
    pub log: Vec<String>,
    substep_stack: Vec<(i64, i64)>,
}

impl ProgressReport {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn start(&mut self, total_steps: i64) {
        self.total_steps = total_steps;
        self.current_step = 0;
        self.log.push(format!("Progress: 0/{total_steps}"));
    }
    pub fn finalize(&mut self) {
        self.log.push(format!("Progress: {}/{} done", self.current_step, self.total_steps));
    }
    pub fn update(&mut self, step: i64) {
        self.current_step = step;
        if self.total_steps > 0 {
            let pct = (step as f64 / self.total_steps as f64) * 100.0;
            self.log.push(format!("Progress: {step}/{} ({pct:.1}%)", self.total_steps));
        }
    }
    /// Fraction complete in `0.0..=1.0` (0 when no total was set).
    pub fn fraction(&self) -> f64 {
        if self.total_steps <= 0 {
            0.0
        } else {
            (self.current_step as f64 / self.total_steps as f64).clamp(0.0, 1.0)
        }
    }
    pub fn enter_substeps(&mut self, substeps: i64) -> ProgressReportSubstep {
        self.substep_stack.push((self.current_step, substeps));
        ProgressReportSubstep { parent_step: self.current_step, total: substeps, current: 0 }
    }
    pub fn step(&mut self, message: &str) {
        self.current_step += 1;
        self.log.push(format!("[{}/{}] {message}", self.current_step, self.total_steps));
    }
    pub fn leave_substeps(&mut self) {
        self.substep_stack.pop();
    }
}

/// One level of nested progress, mirroring `ProgressReportSubstep`.
#[derive(Debug, Default, Clone)]
pub struct ProgressReportSubstep {
    pub parent_step: i64,
    pub total: i64,
    pub current: i64,
}

impl ProgressReportSubstep {
    pub fn step(&mut self, _message: &str) {
        self.current += 1;
    }
    pub fn fraction(&self) -> f64 {
        if self.total <= 0 { 0.0 } else { (self.current as f64 / self.total as f64).clamp(0.0, 1.0) }
    }
    pub fn enter_substeps(&mut self, substeps: i64) -> ProgressReportSubstep {
        ProgressReportSubstep { parent_step: self.current, total: substeps, current: 0 }
    }
    pub fn leave_substeps(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_counts_and_formats() {
        let mut report = ProgressReport::new();
        report.start(4);
        report.step("load");
        report.step("build");
        assert_eq!(report.fraction(), 0.5);
        let mut sub = report.enter_substeps(2);
        sub.step("a");
        assert_eq!(sub.fraction(), 0.5);
        report.leave_substeps();
        report.finalize();
        assert!(report.log.iter().any(|l| l.contains("[2/4] build")));
    }
}
