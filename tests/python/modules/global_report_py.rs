//! Rust port of upstream Blender test file `tests/python/modules/global_report.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/modules/global_report.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 63;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: HTML template file rendering omitted; report aggregation modelled";

//! Global render-test report: per-test results aggregate into one HTML
//! summary page.
#[derive(Clone, Debug, PartialEq)]
pub struct ReportEntry { pub name: String, pub passed: bool, pub detail: String }
#[derive(Clone, Debug, Default)]
pub struct GlobalReport { pub entries: Vec<ReportEntry> }
impl GlobalReport {
    pub fn add(&mut self, name: &str, passed: bool, detail: &str) {
        self.entries.push(ReportEntry{name:name.into(), passed, detail:detail.into()});
    }
    pub fn passed_count(&self) -> usize { self.entries.iter().filter(|e| e.passed).count() }
    pub fn failed_count(&self) -> usize { self.entries.len() - self.passed_count() }
    pub fn write_html(&self) -> String {
        let mut html = format!("<html><body><h1>Test Report</h1><p>{} passed, {} failed</p><ul>",
            self.passed_count(), self.failed_count());
        for entry in &self.entries {
            html.push_str(&format!("<li class=\"{}\">{}: {}</li>",
                if entry.passed { "pass" } else { "fail" }, entry.name, entry.detail));
        }
        html.push_str("</ul></body></html>");
        html
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn add_and_render() {
        let mut report = GlobalReport::default();
        report.add("cycles_cube", true, "ok");
        report.add("eevee_cube", false, "pixel diff");
        assert_eq!(report.passed_count(), 1);
        assert_eq!(report.failed_count(), 1);
        let html = report.write_html();
        assert!(html.contains("1 passed, 1 failed"));
        assert!(html.contains("eevee_cube"));
    }
}
