//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/lgf_writer.h`.
//! LEMON: permissive license, see vendored LICENSE (EGRES, 2003-2013).
//! Original Rust re-expression, not verbatim C++.
//!
//! Writer for the LEMON Graph Format (LGF), counterpart of the reader:
//! `@nodes`/`@arcs`/`@edges`/`@attributes` sections with a column-name
//! header line, items labelled by id (or caller-supplied labels), map
//! columns appended in registration order. Implemented:
//! `DigraphWriter`, `GraphWriter`, `BpGraphWriter`, `SectionWriter`,
//! skip/use section naming, attributes, and `DefaultConverter`-style
//! value formatting. Unported (named in STATUS): the C++ template
//! storage/converter machinery (`_writer_bits` map/value storages,
//! lookup converters, map-less ordering) as generic types and writing
//! from arbitrary user graph/map types (input is owned data instead).
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/lgf_writer.h";
pub const ORIGINAL_LINES: u32 = 2687;
pub const STATUS: &str = "written-partial: generic _writer_bits template storage/converter machinery, writing from arbitrary user graph/map types";

use std::collections::BTreeMap;
use std::fmt::Display;

/// `DefaultConverter`: format a value as an LGF field. Whitespace in
/// strings is replaced with `_` so fields stay single tokens.
pub fn default_convert<T: Display>(value: &T) -> String {
    value.to_string().split_whitespace().collect::<Vec<_>>().join("_")
}

type MapColumn = (String, BTreeMap<String, String>);

fn write_section(out: &mut String, name: &str, columns: &[&str], rows: &[Vec<String>]) {
    out.push('@');
    out.push_str(name);
    out.push('\n');
    out.push_str(&columns.join(" "));
    out.push('\n');
    for row in rows {
        out.push_str(&row.join(" "));
        out.push('\n');
    }
}

fn item_rows(labels: &[String], maps: &[MapColumn]) -> Vec<Vec<String>> {
    labels.iter().map(|label| {
        let mut row = vec![label.clone()];
        for (_, map) in maps {
            row.push(map.get(label).cloned().unwrap_or_default());
        }
        row
    }).collect()
}

fn write_attributes(out: &mut String, name: &str, attrs: &BTreeMap<String, String>) {
    if attrs.is_empty() { return; }
    out.push('@');
    out.push_str(name);
    out.push('\n');
    for (k, v) in attrs {
        out.push_str(k);
        out.push(' ');
        out.push_str(v);
        out.push('\n');
    }
}

// ------------------------------------------------------------ digraph
#[derive(Debug, Clone, Default)]
pub struct DigraphWriter {
    nodes: Vec<String>,
    arcs: Vec<(String, String, String)>, // label, source, target
    node_maps: Vec<MapColumn>,
    arc_maps: Vec<MapColumn>,
    attributes: BTreeMap<String, String>,
    nodes_section: Option<String>,
    arcs_section: Option<String>,
    attributes_section: Option<String>,
}
impl DigraphWriter {
    pub fn new(nodes: Vec<String>, arcs: Vec<(String, String, String)>) -> Self {
        Self { nodes, arcs, node_maps: Vec::new(), arc_maps: Vec::new(),
               attributes: BTreeMap::new(),
               nodes_section: Some("nodes".into()), arcs_section: Some("arcs".into()),
               attributes_section: Some("attributes".into()) }
    }
    /// Convenience: numeric labels from counts and endpoint indices.
    pub fn from_indices(node_count: usize, arcs: &[(usize, usize)]) -> Self {
        let nodes = (0..node_count).map(|i| i.to_string()).collect();
        let arcs = arcs.iter().enumerate()
            .map(|(i, &(s, t))| (i.to_string(), s.to_string(), t.to_string())).collect();
        Self::new(nodes, arcs)
    }
    pub fn node_map<T: Display>(mut self, name: &str, values: BTreeMap<String, T>) -> Self {
        self.node_maps.push((name.into(),
            values.iter().map(|(k, v)| (k.clone(), default_convert(v))).collect()));
        self
    }
    pub fn arc_map<T: Display>(mut self, name: &str, values: BTreeMap<String, T>) -> Self {
        self.arc_maps.push((name.into(),
            values.iter().map(|(k, v)| (k.clone(), default_convert(v))).collect()));
        self
    }
    pub fn attribute<T: Display>(mut self, name: &str, value: T) -> Self {
        self.attributes.insert(name.into(), default_convert(&value));
        self
    }
    pub fn use_nodes(mut self, s: &str) -> Self { self.nodes_section = Some(s.into()); self }
    pub fn skip_nodes(mut self) -> Self { self.nodes_section = None; self }
    pub fn use_arcs(mut self, s: &str) -> Self { self.arcs_section = Some(s.into()); self }
    pub fn skip_arcs(mut self) -> Self { self.arcs_section = None; self }
    pub fn skip_attributes(mut self) -> Self { self.attributes_section = None; self }

    pub fn run(&self) -> String {
        let mut out = String::new();
        if let Some(name) = &self.nodes_section {
            let mut cols: Vec<&str> = vec!["label"];
            cols.extend(self.node_maps.iter().map(|(n, _)| n.as_str()));
            write_section(&mut out, name, &cols, &item_rows(&self.nodes, &self.node_maps));
        }
        if let Some(name) = &self.arcs_section {
            let mut cols: Vec<&str> = vec!["source", "target", "label"];
            cols.extend(self.arc_maps.iter().map(|(n, _)| n.as_str()));
            let rows = self.arcs.iter().map(|(label, s, t)| {
                let mut row = vec![s.clone(), t.clone(), label.clone()];
                for (_, map) in &self.arc_maps {
                    row.push(map.get(label).cloned().unwrap_or_default());
                }
                row
            }).collect::<Vec<_>>();
            write_section(&mut out, name, &cols, &rows);
        }
        if let Some(name) = &self.attributes_section {
            write_attributes(&mut out, name, &self.attributes);
        }
        out
    }
}

// ------------------------------------------------------------ graph
#[derive(Debug, Clone)]
pub struct GraphWriter { inner: DigraphWriter }
impl GraphWriter {
    pub fn new(nodes: Vec<String>, edges: Vec<(String, String, String)>) -> Self {
        let mut inner = DigraphWriter::new(nodes, edges);
        inner.arcs_section = Some("edges".into());
        Self { inner }
    }
    pub fn from_indices(node_count: usize, edges: &[(usize, usize)]) -> Self {
        let mut w = DigraphWriter::from_indices(node_count, edges);
        w.arcs_section = Some("edges".into());
        Self { inner: w }
    }
    pub fn node_map<T: Display>(mut self, name: &str, v: BTreeMap<String, T>) -> Self {
        self.inner = self.inner.node_map(name, v); self
    }
    pub fn edge_map<T: Display>(mut self, name: &str, v: BTreeMap<String, T>) -> Self {
        self.inner = self.inner.arc_map(name, v); self
    }
    pub fn attribute<T: Display>(mut self, name: &str, v: T) -> Self {
        self.inner = self.inner.attribute(name, v); self
    }
    pub fn skip_nodes(mut self) -> Self { self.inner = self.inner.skip_nodes(); self }
    pub fn skip_edges(mut self) -> Self { self.inner = self.inner.skip_arcs(); self }
    pub fn run(&self) -> String { self.inner.run() }
}

// ------------------------------------------------------------ bp graph
#[derive(Debug, Clone, Default)]
pub struct BpGraphWriter {
    red_nodes: Vec<String>,
    blue_nodes: Vec<String>,
    edges: Vec<(String, String, String)>,
    attributes: BTreeMap<String, String>,
}
impl BpGraphWriter {
    pub fn new(red_nodes: Vec<String>, blue_nodes: Vec<String>,
               edges: Vec<(String, String, String)>) -> Self {
        Self { red_nodes, blue_nodes, edges, attributes: BTreeMap::new() }
    }
    pub fn attribute<T: Display>(mut self, name: &str, v: T) -> Self {
        self.attributes.insert(name.into(), default_convert(&v));
        self
    }
    pub fn run(&self) -> String {
        let mut out = String::new();
        write_section(&mut out, "red_nodes", &["label"],
                      &item_rows(&self.red_nodes, &[]));
        write_section(&mut out, "blue_nodes", &["label"],
                      &item_rows(&self.blue_nodes, &[]));
        let rows = self.edges.iter()
            .map(|(l, u, v)| vec![u.clone(), v.clone(), l.clone()]).collect::<Vec<_>>();
        write_section(&mut out, "edges", &["source", "target", "label"], &rows);
        write_attributes(&mut out, "attributes", &self.attributes);
        out
    }
}

// ------------------------------------------------------------ sections
/// `SectionWriter`: write raw named sections (line or stream style;
/// both produce the same text here).
#[derive(Debug, Clone, Default)]
pub struct SectionWriter {
    sections: Vec<(String, Vec<String>, Vec<Vec<String>>)>,
}
impl SectionWriter {
    pub fn new() -> Self { Self::default() }
    pub fn section(mut self, name: &str, columns: Vec<String>,
                   rows: Vec<Vec<String>>) -> Self {
        self.sections.push((name.into(), columns, rows));
        self
    }
    pub fn line_section(self, name: &str, lines: Vec<String>) -> Self {
        let rows = lines.into_iter().map(|l| vec![l]).collect();
        self.section(name, Vec::new(), rows)
    }
    pub fn run(&self) -> String {
        let mut out = String::new();
        for (name, columns, rows) in &self.sections {
            out.push('@');
            out.push_str(name);
            out.push('\n');
            if !columns.is_empty() {
                out.push_str(&columns.join(" "));
                out.push('\n');
            }
            for row in rows {
                out.push_str(&row.join(" "));
                out.push('\n');
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn digraph_writer() {
        let text = DigraphWriter::from_indices(3, &[(0, 1), (1, 2)])
            .node_map("weight", BTreeMap::from([
                ("0".to_string(), 1), ("1".to_string(), 2), ("2".to_string(), 3)]))
            .attribute("name", "demo")
            .run();
        assert!(text.contains("@nodes\nlabel weight\n0 1\n1 2\n2 3\n"));
        assert!(text.contains("@arcs\nsource target label\n0 1 0\n1 2 1\n"));
        assert!(text.contains("@attributes\nname demo\n"));
    }
    #[test]
    fn graph_bp_section_writers() {
        let g = GraphWriter::from_indices(2, &[(0, 1)]).run();
        assert!(g.contains("@edges\n"));
        let bp = BpGraphWriter::new(
            vec!["r0".into()], vec!["b0".into()],
            vec![("e0".into(), "r0".into(), "b0".into())]).run();
        assert!(bp.contains("@red_nodes\nlabel\nr0\n"));
        assert!(bp.contains("@edges\nsource target label\nr0 b0 e0\n"));
        let s = SectionWriter::new()
            .section("nodes", vec!["label".into()], vec![vec!["a".into()]])
            .run();
        assert_eq!(s, "@nodes\nlabel\na\n");
        assert_eq!(default_convert(&"a b"), "a_b");
    }
}
