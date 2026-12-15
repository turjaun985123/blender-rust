//! Gnuplot statistics export: top-32 ID nodes by evaluation time as a
//! horizontal bar chart script with CRLF line endings.
pub const ORIGINAL_PATH: &str =
    "source/blender/depsgraph/intern/debug/deg_debug_stats_gnuplot.cc";
pub const ORIGINAL_LINES: usize = 154;
pub const STATUS: &str = "written";

use std::fmt::Write as _;
use std::io::Write as IoWrite;

pub const NL: &str = "\r\n";
pub const MAX_STATS_ENTRIES: usize = 32;

#[derive(Clone, Debug)]
pub struct IdNodeStats {
    /// Raw ID name including the two-character type prefix, e.g. "OBCube".
    pub id_name: String,
    pub current_time: f64,
}

pub struct DebugContext<'a> {
    pub graph: &'a [IdNodeStats],
    pub label: Option<&'a str>,
    pub output_filename: &'a str,
}

pub fn get_node_time(node: &IdNodeStats) -> f64 { node.current_time }

pub fn gnuplotify_id_code(name: &str) -> String {
    name.chars().take(2).collect()
}

/// Escape underscores for gnuplot enhanced text.
pub fn gnuplotify_name(name: &str) -> String {
    let mut result = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch == '_' { result.push_str("\\\\"); }
        result.push(ch);
    }
    result
}

#[derive(Clone, Debug)]
pub struct StatsEntry<'a> { pub id_node: &'a IdNodeStats, pub time: f64 }

pub fn collect_stats<'a>(graph: &'a [IdNodeStats]) -> Vec<StatsEntry<'a>> {
    let mut stats: Vec<StatsEntry> = graph.iter()
        .map(|id_node| StatsEntry { id_node, time: get_node_time(id_node) })
        .filter(|e| e.time != 0.0)
        .collect();
    stats.sort_by(|a, b| b.time.partial_cmp(&a.time)
        .unwrap_or(std::cmp::Ordering::Equal));
    stats.truncate(MAX_STATS_ENTRIES);
    stats.reverse();
    stats
}

pub fn write_stats_data(ctx: &DebugContext, out: &mut String) {
    let stats = collect_stats(ctx.graph);
    let _ = write!(out, "$data << EOD{NL}");
    for entry in &stats {
        let name = &entry.id_node.id_name;
        let bare = name.get(2..).unwrap_or(name);
        let _ = write!(out, "\"[{}] {}\",{}{NL}",
                       gnuplotify_id_code(name), gnuplotify_name(bare), entry.time);
    }
    let _ = write!(out, "EOD{NL}");
}

pub fn deg_debug_stats_gnuplot(ctx: &DebugContext) -> String {
    let mut out = String::new();
    write_stats_data(ctx, &mut out);
    if let Some(label) = ctx.label.filter(|l| !l.is_empty()) {
        let _ = write!(out, "set title \"{label}\"{NL}");
    }
    let _ = write!(out, "set terminal pngcairo size 1920,1080{NL}");
    let _ = write!(out, "set output \"{}\"{NL}", ctx.output_filename);
    let _ = write!(out, "set grid{NL}");
    let _ = write!(out, "set datafile separator ','{NL}");
    let _ = write!(out, "set style fill solid{NL}");
    let _ = write!(out,
        "plot \"$data\" using ($2*0.5):0:($2*0.5):(0.2):yticlabels(1) \
         with boxxyerrorbars t '' lt rgb \"#406090\"{NL}");
    out
}

/// Public entry: no-op without a graph; otherwise writes the script.
pub fn deg_debug_stats_gnuplot_to<W: IoWrite>(
    graph: Option<&[IdNodeStats]>, file: &mut W,
    label: Option<&str>, output_filename: &str,
) -> std::io::Result<()> {
    let Some(graph) = graph else { return Ok(()) };
    let ctx = DebugContext { graph, label, output_filename };
    file.write_all(deg_debug_stats_gnuplot(&ctx).as_bytes())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn node(name: &str, time: f64) -> IdNodeStats {
        IdNodeStats { id_name: name.into(), current_time: time }
    }
    #[test]
    fn script_shape_sorting_and_escaping() {
        let graph = vec![node("OBCube", 0.5), node("MEMesh_data", 2.0),
                         node("SCScene", 0.0)];
        let ctx = DebugContext { graph: &graph, label: Some("Eval"),
                                 output_filename: "out.png" };
        let script = deg_debug_stats_gnuplot(&ctx);
        assert!(script.starts_with("$data << EOD\r\n"));
        // Ascending after reverse: Cube before Mesh.
        assert!(script.find("[OB] Cube").unwrap()
                < script.find("[ME] Mesh\\\\_data").unwrap());
        assert!(!script.contains("Scene"));
        assert!(script.contains("set title \"Eval\"\r\n"));
        assert!(script.contains("set output \"out.png\"\r\n"));
    }
    #[test]
    fn capped_at_32_and_none_is_noop() {
        let graph: Vec<_> = (0..40).map(|i| node(&format!("OBN{i}"), i as f64 + 1.0))
            .collect();
        assert_eq!(collect_stats(&graph).len(), 32);
        let mut buf = Vec::new();
        deg_debug_stats_gnuplot_to(None, &mut buf, None, "x.png").unwrap();
        assert!(buf.is_empty());
    }
}
