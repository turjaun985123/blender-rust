//! Depsgraph debug state: flags, name, evaluation timing, and the
//! conditional-print / terminal-colour helpers.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/debug/deg_debug.h";
pub const ORIGINAL_LINES: usize = 72;
pub const STATUS: &str = "written";

/// Debug bits verified in BKE_global.hh.
pub const G_DEBUG_DEPSGRAPH_BUILD: u64 = 1 << 8;
pub const G_DEBUG_DEPSGRAPH_EVAL: u64 = 1 << 9;
pub const G_DEBUG_DEPSGRAPH_TAG: u64 = 1 << 10;
pub const G_DEBUG_DEPSGRAPH_TIME: u64 = 1 << 11;
pub const G_DEBUG_DEPSGRAPH_NO_THREADS: u64 = 1 << 12;
pub const G_DEBUG_DEPSGRAPH_PRETTY: u64 = 1 << 13;
pub const G_DEBUG_DEPSGRAPH_UID: u64 = 1 << 14;

#[derive(Clone, Debug)]
pub struct DepsgraphDebug {
    pub flags: u64,
    pub name: String,
    graph_evaluation_start_time: f64,
    graph_evaluation_total_time: f64,
}
impl DepsgraphDebug {
    pub const MAX_FPS_COUNTERS: usize = 64;
    pub fn new(global_debug_flags: u64) -> Self {
        Self { flags: global_debug_flags, name: String::new(),
               graph_evaluation_start_time: 0.0, graph_evaluation_total_time: 0.0 }
    }
    pub fn do_time_debug(&self, global_debug_flags: u64) -> bool {
        global_debug_flags & G_DEBUG_DEPSGRAPH_TIME != 0
    }
    pub fn begin_graph_evaluation_at(&mut self, now_seconds: f64) {
        self.graph_evaluation_start_time = now_seconds;
    }
    /// Ends timing; returns the line upstream would print, if time debug
    /// is enabled.
    pub fn end_graph_evaluation_at(&mut self, now_seconds: f64,
                                   global_debug_flags: u64) -> Option<String> {
        self.graph_evaluation_total_time = now_seconds - self.graph_evaluation_start_time;
        if !self.do_time_debug(global_debug_flags) { return None; }
        Some(if self.name.is_empty() {
            format!("Depsgraph updated in {} seconds.\n", self.graph_evaluation_total_time)
        } else {
            format!("Depsgraph [{}] updated in {} seconds.\n", self.name,
                    self.graph_evaluation_total_time)
        })
    }
    pub fn total_evaluation_time(&self) -> f64 { self.graph_evaluation_total_time }
    /// Whether a typed debug print (BUILD/EVAL/TAG/TIME/...) fires.
    pub fn should_print(&self, type_flag: u64) -> bool { self.flags & type_flag != 0 }
}

pub fn terminal_do_color(global_debug_flags: u64) -> bool {
    global_debug_flags & G_DEBUG_DEPSGRAPH_PRETTY != 0
}

/// Deterministic colour from an address-like value, as an ANSI truecolor
/// escape; empty when pretty printing is off.
pub fn color_for_pointer(pointer: usize, global_debug_flags: u64) -> String {
    if !terminal_do_color(global_debug_flags) { return String::new(); }
    let (r, g, b) = hash_pointer_to_color(pointer);
    format!("\x1b[38;2;{r};{g};{b}m")
}
pub fn color_end(global_debug_flags: u64) -> String {
    if terminal_do_color(global_debug_flags) { "\x1b[0m".to_string() } else { String::new() }
}
/// Splitmix-style hash to RGB, standing in for the BLI pointer hash.
pub fn hash_pointer_to_color(pointer: usize) -> (u8, u8, u8) {
    let mut x = (pointer as u64).wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^= x >> 31;
    ((x >> 16) as u8, (x >> 8) as u8, x as u8)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timing_and_named_message() {
        let mut d = DepsgraphDebug::new(G_DEBUG_DEPSGRAPH_TIME);
        d.name = "ViewLayer".into();
        d.begin_graph_evaluation_at(10.0);
        let msg = d.end_graph_evaluation_at(10.25, G_DEBUG_DEPSGRAPH_TIME).unwrap();
        assert!(msg.contains("[ViewLayer]"));
        assert_eq!(d.total_evaluation_time(), 0.25);
        assert!(d.end_graph_evaluation_at(11.0, 0).is_none());
    }
    #[test]
    fn colour_gated_by_pretty_flag() {
        assert_eq!(color_for_pointer(0x1234, 0), "");
        assert_eq!(color_end(0), "");
        let c = color_for_pointer(0x1234, G_DEBUG_DEPSGRAPH_PRETTY);
        assert!(c.starts_with("\x1b[38;2;"));
        assert_eq!(color_end(G_DEBUG_DEPSGRAPH_PRETTY), "\x1b[0m");
        assert_eq!(hash_pointer_to_color(7), hash_pointer_to_color(7));
    }
}
