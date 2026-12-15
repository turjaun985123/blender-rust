//! HTML graph generation from benchmark results.
//! Rust conversion of upstream Blender `tests/performance/api/graph.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/api/graph.py";
pub const ORIGINAL_LINES: u32 = 176;
pub const STATUS: &str = "written-partial: HTML chart template rendering simplified to data embedding";


#[derive(Clone, Debug, Default)]
pub struct GraphEntry {
    pub test: String, pub category: String, pub revision: String,
    pub device_id: String, pub date: i64, pub time: Option<f64>,
}
fn esc(s: &str) -> String { s.replace('\\',"\\\\").replace('"',"\\\"") }
#[derive(Clone, Debug)]
pub struct TestGraph { pub entries: Vec<GraphEntry>, pub json: String }
impl TestGraph {
    pub fn new(entries: Vec<GraphEntry>) -> Self {
        let items: Vec<String> = entries.iter().map(|e| format!(
            "{{\"test\":\"{}\",\"category\":\"{}\",\"revision\":\"{}\",\"device_id\":\"{}\",\"date\":{},\"time\":{}}}",
            esc(&e.test), esc(&e.category), esc(&e.revision), esc(&e.device_id), e.date,
            e.time.map(|t| t.to_string()).unwrap_or_else(|| "null".into()))).collect();
        Self { json: format!("[\n{}\n]", items.join(",\n")), entries }
    }
    /// One chart series dict: labels are revisions, data are times.
    pub fn chart(&self, device_name: &str, device_cpu: &str, chart_name: &str,
                 entries: &[GraphEntry], chart_type: &str, output: &str) -> String {
        let labels: Vec<String> = entries.iter().map(|e| format!("\"{}\"", esc(&e.revision))).collect();
        let data: Vec<String> = entries.iter().map(|e| e.time.map(|t| t.to_string()).unwrap_or_else(|| "null".into())).collect();
        format!("{{\"device_name\":\"{}\",\"device_cpu\":\"{}\",\"name\":\"{}\",\"type\":\"{}\",\"output\":\"{}\",\"labels\":[{}],\"data\":[{}]}}",
            esc(device_name), esc(device_cpu), esc(chart_name), esc(chart_type), esc(output),
            labels.join(","), data.join(","))
    }
    pub fn charts_by_test(&self) -> Vec<String> {
        let mut tests: Vec<String> = self.entries.iter().map(|e| e.test.clone()).collect();
        tests.sort(); tests.dedup();
        tests.iter().map(|t| {
            let entries: Vec<GraphEntry> = self.entries.iter().filter(|e| &e.test == t).cloned().collect();
            self.chart("", "", t, &entries, "line", "time")
        }).collect()
    }
    pub fn html(&self) -> String {
        format!("<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\"><title>Benchmark</title></head>\n<body><script>const DATA = {};\nconst CHARTS = [{}];</script></body></html>\n",
            self.json, self.charts_by_test().join(",\n"))
    }
    pub fn write(&self, filepath: &std::path::Path) -> std::io::Result<()> {
        std::fs::write(filepath, self.html())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn chart_and_html() {
        let g = TestGraph::new(vec![
            GraphEntry{test:"cube".into(),category:"cycles".into(),revision:"r1".into(),device_id:"CPU".into(),date:1,time:Some(2.0)},
            GraphEntry{test:"cube".into(),category:"cycles".into(),revision:"r2".into(),device_id:"CPU".into(),date:2,time:None},
        ]);
        let chart = g.chart("CPU","cpu","cube",&g.entries,"line","time");
        assert!(chart.contains("\"labels\":[\"r1\",\"r2\"]"));
        assert!(chart.contains("\"data\":[2,null]"));
        assert!(g.html().contains("const DATA"));
    }
}
