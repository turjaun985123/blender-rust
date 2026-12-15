//! GPU/CPU profile report: Chrome-trace-style JSON events, one process
//! lane for GPU work and one for CPU work, thread ids assigned in order
//! of first appearance. Timestamps arrive in nanoseconds and are emitted
//! in microseconds.
//!
//! Output accumulates in a string buffer (the file sink is the caller's).

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_profile_report.hh";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written-partial: profile.json file sink is replaced by an in-memory buffer";

use std::collections::HashMap;

fn escape_json(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[derive(Debug)]
pub struct ProfileReport {
    buffer: String,
    thread_ids: HashMap<u64, usize>,
    finished: bool,
}
impl Default for ProfileReport { fn default() -> Self { Self::new() } }
impl ProfileReport {
    pub fn new() -> Self {
        let mut buffer = String::new();
        buffer.push_str(
            "[{\"name\":\"process_name\",\"ph\":\"M\",\"pid\":1,\
             \"args\":{\"name\":\"GPU\"}},\n");
        buffer.push_str(
            "{\"name\":\"process_name\",\"ph\":\"M\",\"pid\":2,\
             \"args\":{\"name\":\"CPU\"}}");
        Self { buffer, thread_ids: HashMap::new(), finished: false }
    }
    fn thread_id(&mut self, thread_hash: u64) -> usize {
        let next = self.thread_ids.len();
        *self.thread_ids.entry(thread_hash).or_insert(next)
    }
    fn add_event(&mut self, name: &str, start_ns: u64, end_ns: u64,
                 pid: u32, thread_id: usize) {
        let duration = end_ns.saturating_sub(start_ns) / 1000;
        self.buffer.push_str(&format!(
            ",\n{{\"name\":\"{}\",\"ph\":\"X\",\"ts\":{},\"dur\":{},\"pid\":{},\"tid\":{}}}",
            escape_json(name), start_ns / 1000, duration, pid, thread_id));
    }
    pub fn add_group(&mut self, name: &str, gpu_start: u64, gpu_end: u64,
                     cpu_start: u64, cpu_end: u64, thread_hash: u64) {
        let thread_id = self.thread_id(thread_hash);
        self.add_event(name, gpu_start, gpu_end, 1, thread_id);
        self.add_event(name, cpu_start, cpu_end, 2, thread_id);
    }
    pub fn add_group_cpu(&mut self, name: &str, cpu_start: u64, cpu_end: u64,
                         thread_hash: u64) {
        let thread_id = self.thread_id(thread_hash);
        self.add_event(name, cpu_start, cpu_end, 2, thread_id);
    }
    pub fn finish(&mut self) -> &str {
        if !self.finished {
            self.buffer.push_str("\n]\n");
            self.finished = true;
        }
        &self.buffer
    }
    pub fn thread_count(&self) -> usize { self.thread_ids.len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trace_format() {
        let mut report = ProfileReport::new();
        report.add_group("draw", 1_000_000, 3_000_000, 500_000, 2_500_000, 7);
        report.add_group_cpu("submit", 0, 1_000, 7);
        report.add_group_cpu("other", 0, 1_000, 9);
        let text = report.finish().to_string();
        assert!(text.starts_with("[{\"name\":\"process_name\""));
        assert!(text.contains("\"name\":\"draw\",\"ph\":\"X\",\"ts\":1000,\"dur\":2000,\"pid\":1,\"tid\":0"));
        assert!(text.contains("\"pid\":2,\"tid\":1"));
        assert!(text.ends_with("\n]\n"));
        assert_eq!(report.thread_count(), 2);
    }
    #[test]
    fn names_are_escaped() {
        let mut report = ProfileReport::new();
        report.add_group_cpu("a\"b", 0, 1000, 1);
        assert!(report.finish().contains("a\\\"b"));
    }
}
