//! Debug timing and terminal colour implementation.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/debug/deg_debug.cc";
pub const ORIGINAL_LINES: usize = 81;
pub const STATUS: &str = "written";

use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub const G_DEBUG_DEPSGRAPH_TIME: u64 = 1 << 11;
pub const G_DEBUG_DEPSGRAPH_PRETTY: u64 = 1 << 13;

pub fn time_now_seconds() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

#[derive(Clone, Debug)]
pub struct DepsgraphDebug {
    pub flags: u64,
    pub name: String,
    graph_evaluation_start_time: f64,
    graph_evaluation_total_time: f64,
    start_instant: Option<Instant>,
}
impl DepsgraphDebug {
    pub fn new(global_debug_flags: u64) -> Self {
        Self { flags: global_debug_flags, name: String::new(),
               graph_evaluation_start_time: 0.0, graph_evaluation_total_time: 0.0,
               start_instant: None }
    }
    pub fn do_time_debug(&self, global_debug_flags: u64) -> bool {
        global_debug_flags & G_DEBUG_DEPSGRAPH_TIME != 0
    }
    pub fn begin_graph_evaluation(&mut self) {
        self.graph_evaluation_start_time = time_now_seconds();
        self.start_instant = Some(Instant::now());
    }
    pub fn begin_graph_evaluation_at(&mut self, now: f64) {
        self.graph_evaluation_start_time = now;
        self.start_instant = None;
    }
    /// Returns the printed line when time debug is on.
    pub fn end_graph_evaluation(&mut self, global_debug_flags: u64) -> Option<String> {
        let elapsed = self.start_instant.map(|t| t.elapsed().as_secs_f64())
            .unwrap_or_else(|| time_now_seconds() - self.graph_evaluation_start_time);
        self.finish(elapsed, global_debug_flags)
    }
    pub fn end_graph_evaluation_at(&mut self, now: f64,
                                   global_debug_flags: u64) -> Option<String> {
        self.finish(now - self.graph_evaluation_start_time, global_debug_flags)
    }
    fn finish(&mut self, elapsed: f64, global_debug_flags: u64) -> Option<String> {
        self.graph_evaluation_total_time = elapsed;
        if !self.do_time_debug(global_debug_flags) { return None; }
        Some(if self.name.is_empty() {
            format!("Depsgraph updated in {elapsed} seconds.\n")
        } else {
            format!("Depsgraph [{}] updated in {elapsed} seconds.\n", self.name)
        })
    }
    pub fn total_evaluation_time(&self) -> f64 { self.graph_evaluation_total_time }
}

pub fn terminal_do_color(global_debug_flags: u64) -> bool {
    global_debug_flags & G_DEBUG_DEPSGRAPH_PRETTY != 0
}
pub fn hash_pointer_to_color(pointer: usize) -> (u8, u8, u8) {
    // FNV-1a over the address bytes, folded to three channels.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in (pointer as u64).to_le_bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    ((hash >> 24) as u8, (hash >> 12) as u8, hash as u8)
}
pub fn color_for_pointer(pointer: usize, global_debug_flags: u64) -> String {
    if !terminal_do_color(global_debug_flags) { return String::new(); }
    let (r, g, b) = hash_pointer_to_color(pointer);
    format!("\x1b[38;2;{r};{g};{b}m")
}
pub fn color_end(global_debug_flags: u64) -> String {
    if terminal_do_color(global_debug_flags) { "\x1b[0m".into() } else { String::new() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unnamed_and_named_messages() {
        let mut d = DepsgraphDebug::new(0);
        d.begin_graph_evaluation_at(1.0);
        let msg = d.end_graph_evaluation_at(1.5, G_DEBUG_DEPSGRAPH_TIME).unwrap();
        assert_eq!(msg, "Depsgraph updated in 0.5 seconds.\n");
        d.name = "Render".into();
        d.begin_graph_evaluation_at(2.0);
        assert!(d.end_graph_evaluation_at(2.1, G_DEBUG_DEPSGRAPH_TIME)
            .unwrap().contains("[Render]"));
    }
    #[test]
    fn colour_helpers() {
        assert!(color_for_pointer(1, 0).is_empty());
        assert!(!color_for_pointer(1, G_DEBUG_DEPSGRAPH_PRETTY).is_empty());
        assert_ne!(hash_pointer_to_color(1), hash_pointer_to_color(2));
    }
}
