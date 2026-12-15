//! Port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/lgf_reader.h`.
//! LEMON: permissive license, see vendored LICENSE (EGRES, 2003-2013).
//! Original Rust re-expression, not verbatim C++.
//!
//! Reader for the LEMON Graph Format (LGF): `@nodes`, `@arcs`, `@edges`
//! and `@attributes` sections, `#` comments, whitespace-separated fields
//! whose first line names the columns (first column is the item label,
//! arcs/edges start with source/target labels). Implemented:
//! `DigraphReader`, `GraphReader`, `BpGraphReader` (red/blue node
//! sections), `SectionReader`, `LgfContents`, named-section selection
//! (`use_nodes`/`skip_nodes`/...), typed map/attribute extraction via
//! `DefaultConverter`-style parsing, and `FormatError` reporting.
//! Unported (named in STATUS): the C++ template storage/converter
//! machinery (`_reader_bits` map/value storages, lookup converters) as
//! generic types, stream-section incremental reading, and reading into
//! arbitrary user graph/map types (results are owned data instead).
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/lgf_reader.h";
pub const ORIGINAL_LINES: u32 = 3854;
pub const STATUS: &str = "written-partial: generic _reader_bits template storage/converter machinery, stream-section incremental reading, reading into arbitrary user graph/map types";

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatError(pub String);
impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "LGF format error: {}", self.0) }
}
impl std::error::Error for FormatError {}
pub type Result<T> = std::result::Result<T, FormatError>;
fn err<T>(msg: impl Into<String>) -> Result<T> { Err(FormatError(msg.into())) }

/// `DefaultConverter`: parse a field into a typed value.
pub fn default_convert<T: FromStr>(text: &str) -> Result<T> {
    text.parse::<T>().map_err(|_| FormatError(format!("cannot convert '{text}'")))
}

/// One parsed section: column names plus data rows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Section {
    pub name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}
impl Section {
    pub fn column_index(&self, column: &str) -> Option<usize> {
        self.columns.iter().position(|c| c == column)
    }
    /// Values of one named column, in row order.
    pub fn column(&self, column: &str) -> Result<Vec<&str>> {
        match self.column_index(column) {
            Some(i) => Ok(self.rows.iter()
                .map(|r| r.get(i).map(String::as_str).unwrap_or("")).collect()),
            None => err(format!("column '{column}' not found in section @{}", self.name)),
        }
    }
}

/// Split LGF text into sections. Lines before the first `@section`
/// header and `#` comment lines are ignored, as upstream.
pub fn parse_sections(input: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    for raw in input.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        if let Some(name) = line.strip_prefix('@') {
            sections.push(Section {
                name: name.split_whitespace().next().unwrap_or("").to_string(),
                columns: Vec::new(),
                rows: Vec::new(),
            });
            continue;
        }
        if let Some(section) = sections.last_mut() {
            let fields: Vec<String> =
                line.split_whitespace().map(str::to_string).collect();
            if section.columns.is_empty() && section.name != "attributes" {
                section.columns = fields;
            } else {
                section.rows.push(fields);
            }
        }
    }
    sections
}

fn find_section<'a>(sections: &'a [Section], name: &str) -> Result<&'a Section> {
    sections.iter().find(|s| s.name == name)
        .ok_or_else(|| FormatError(format!("Section @{name} not found")))
}

/// `@attributes` section as key/value pairs.
pub fn parse_attributes(section: &Section) -> BTreeMap<String, String> {
    section.rows.iter()
        .filter(|r| r.len() >= 2)
        .map(|r| (r[0].clone(), r[1..].join(" ")))
        .collect()
}

/// Typed attribute lookup (`attribute(name, value)` equivalent).
pub fn attribute<T: FromStr>(attrs: &BTreeMap<String, String>, name: &str) -> Result<T> {
    match attrs.get(name) {
        Some(v) => default_convert(v),
        None => err(format!("attribute '{name}' not found")),
    }
}

/// Column values keyed by item label (`nodeMap`/`arcMap` equivalent).
pub fn map_by_label<T: FromStr>(section: &Section, column: &str)
    -> Result<BTreeMap<String, T>> {
    let idx = section.column_index(column)
        .ok_or_else(|| FormatError(format!("column '{column}' not found")))?;
    let mut out = BTreeMap::new();
    for row in &section.rows {
        if let (Some(label), Some(value)) = (row.first(), row.get(idx)) {
            out.insert(label.clone(), default_convert(value)?);
        }
    }
    Ok(out)
}

// ------------------------------------------------------------ digraph
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DigraphData {
    pub nodes: Vec<String>,
    /// (label, source label, target label)
    pub arcs: Vec<(String, String, String)>,
    pub node_maps: BTreeMap<String, BTreeMap<String, String>>,
    pub arc_maps: BTreeMap<String, BTreeMap<String, String>>,
    pub attributes: BTreeMap<String, String>,
}
impl DigraphData {
    pub fn node_index(&self, label: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n == label)
    }
    pub fn arc_index(&self, label: &str) -> Option<usize> {
        self.arcs.iter().position(|a| a.0 == label)
    }
}

/// Builder mirroring `DigraphReader`'s use/skip configuration.
#[derive(Debug, Clone)]
pub struct DigraphReader {
    nodes_section: Option<String>,
    arcs_section: Option<String>,
    attributes_section: Option<String>,
}
impl Default for DigraphReader { fn default() -> Self { Self::new() } }
impl DigraphReader {
    pub fn new() -> Self {
        Self { nodes_section: Some("nodes".into()), arcs_section: Some("arcs".into()),
               attributes_section: Some("attributes".into()) }
    }
    pub fn use_nodes(mut self, section: &str) -> Self {
        self.nodes_section = Some(section.into()); self
    }
    pub fn skip_nodes(mut self) -> Self { self.nodes_section = None; self }
    pub fn use_arcs(mut self, section: &str) -> Self {
        self.arcs_section = Some(section.into()); self
    }
    pub fn skip_arcs(mut self) -> Self { self.arcs_section = None; self }
    pub fn use_attributes(mut self, section: &str) -> Self {
        self.attributes_section = Some(section.into()); self
    }
    pub fn skip_attributes(mut self) -> Self { self.attributes_section = None; self }

    pub fn run(&self, input: &str) -> Result<DigraphData> {
        let sections = parse_sections(input);
        let mut data = DigraphData::default();
        if let Some(name) = &self.nodes_section {
            let s = find_section(&sections, name)?;
            for row in &s.rows {
                if let Some(label) = row.first() { data.nodes.push(label.clone()); }
            }
            for col in s.columns.iter().skip(1) {
                data.node_maps.insert(col.clone(),
                    map_by_label::<String>(s, col).unwrap_or_default());
            }
        }
        if let Some(name) = &self.arcs_section {
            let s = find_section(&sections, name)?;
            // Arc rows: source target [label] [map values...]; the label
            // column is the first named column when present.
            for (i, row) in s.rows.iter().enumerate() {
                if row.len() < 2 { return err("arc row needs source and target"); }
                let label = row.get(2).cloned().unwrap_or_else(|| i.to_string());
                data.arcs.push((label, row[0].clone(), row[1].clone()));
                // Implicit nodes, as upstream creates endpoints on demand
                // only when the nodes section was skipped.
                if self.nodes_section.is_none() {
                    for endpoint in [&row[0], &row[1]] {
                        if !data.nodes.contains(endpoint) {
                            data.nodes.push(endpoint.clone());
                        }
                    }
                }
            }
            for (ci, col) in s.columns.iter().enumerate().skip(1) {
                let mut map = BTreeMap::new();
                for (arc, row) in data.arcs.iter().zip(&s.rows) {
                    if let Some(v) = row.get(ci + 1) { map.insert(arc.0.clone(), v.clone()); }
                }
                data.arc_maps.insert(col.clone(), map);
            }
        }
        if let Some(name) = &self.attributes_section {
            if let Ok(s) = find_section(&sections, name) {
                data.attributes = parse_attributes(s);
            }
        }
        Ok(data)
    }
}

// ------------------------------------------------------------ graph
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GraphData {
    pub nodes: Vec<String>,
    /// (label, u label, v label)
    pub edges: Vec<(String, String, String)>,
    pub node_maps: BTreeMap<String, BTreeMap<String, String>>,
    pub edge_maps: BTreeMap<String, BTreeMap<String, String>>,
    pub attributes: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct GraphReader {
    nodes_section: Option<String>,
    edges_section: Option<String>,
    attributes_section: Option<String>,
}
impl Default for GraphReader { fn default() -> Self { Self::new() } }
impl GraphReader {
    pub fn new() -> Self {
        Self { nodes_section: Some("nodes".into()), edges_section: Some("edges".into()),
               attributes_section: Some("attributes".into()) }
    }
    pub fn use_nodes(mut self, s: &str) -> Self { self.nodes_section = Some(s.into()); self }
    pub fn skip_nodes(mut self) -> Self { self.nodes_section = None; self }
    pub fn use_edges(mut self, s: &str) -> Self { self.edges_section = Some(s.into()); self }
    pub fn skip_edges(mut self) -> Self { self.edges_section = None; self }
    pub fn skip_attributes(mut self) -> Self { self.attributes_section = None; self }
    pub fn run(&self, input: &str) -> Result<GraphData> {
        // Reuse the digraph machinery with the edges section as arcs.
        let reader = DigraphReader {
            nodes_section: self.nodes_section.clone(),
            arcs_section: self.edges_section.clone(),
            attributes_section: self.attributes_section.clone(),
        };
        let d = reader.run(input)?;
        Ok(GraphData { nodes: d.nodes, edges: d.arcs, node_maps: d.node_maps,
                       edge_maps: d.arc_maps, attributes: d.attributes })
    }
}

// ------------------------------------------------------------ bp graph
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BpGraphData {
    pub red_nodes: Vec<String>,
    pub blue_nodes: Vec<String>,
    pub edges: Vec<(String, String, String)>,
    pub attributes: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct BpGraphReader {
    red_section: String,
    blue_section: String,
    edges_section: Option<String>,
}
impl Default for BpGraphReader { fn default() -> Self { Self::new() } }
impl BpGraphReader {
    pub fn new() -> Self {
        Self { red_section: "red_nodes".into(), blue_section: "blue_nodes".into(),
               edges_section: Some("edges".into()) }
    }
    pub fn use_red_nodes(mut self, s: &str) -> Self { self.red_section = s.into(); self }
    pub fn use_blue_nodes(mut self, s: &str) -> Self { self.blue_section = s.into(); self }
    pub fn use_edges(mut self, s: &str) -> Self { self.edges_section = Some(s.into()); self }
    pub fn skip_edges(mut self) -> Self { self.edges_section = None; self }
    pub fn run(&self, input: &str) -> Result<BpGraphData> {
        let sections = parse_sections(input);
        let labels = |name: &str| -> Result<Vec<String>> {
            Ok(find_section(&sections, name)?.rows.iter()
                .filter_map(|r| r.first().cloned()).collect())
        };
        let mut data = BpGraphData {
            red_nodes: labels(&self.red_section)?,
            blue_nodes: labels(&self.blue_section)?,
            edges: Vec::new(),
            attributes: BTreeMap::new(),
        };
        if let Some(name) = &self.edges_section {
            let s = find_section(&sections, name)?;
            for (i, row) in s.rows.iter().enumerate() {
                if row.len() < 2 { return err("edge row needs two endpoints"); }
                let label = row.get(2).cloned().unwrap_or_else(|| i.to_string());
                data.edges.push((label, row[0].clone(), row[1].clone()));
            }
        }
        if let Ok(s) = find_section(&sections, "attributes") {
            data.attributes = parse_attributes(s);
        }
        Ok(data)
    }
}

// ------------------------------------------------------------ sections
/// `SectionReader`: access to raw named sections of an LGF document.
#[derive(Debug, Clone, Default)]
pub struct SectionReader { sections: Vec<Section> }
impl SectionReader {
    pub fn new(input: &str) -> Self { Self { sections: parse_sections(input) } }
    pub fn section_names(&self) -> Vec<&str> {
        self.sections.iter().map(|s| s.name.as_str()).collect()
    }
    pub fn section(&self, name: &str) -> Result<&Section> {
        find_section(&self.sections, name)
    }
    pub fn contents(&self) -> LgfContents {
        LgfContents { sections: self.sections.clone() }
    }
}

/// `LgfContents`: whole-document snapshot with typed accessors.
#[derive(Debug, Clone, Default)]
pub struct LgfContents { pub sections: Vec<Section> }
impl LgfContents {
    pub fn parse(input: &str) -> Self { Self { sections: parse_sections(input) } }
    pub fn digraph(&self) -> Result<DigraphData> {
        // Re-serialise sections and run the standard reader.
        let mut text = String::new();
        for s in &self.sections {
            text.push('@'); text.push_str(&s.name); text.push('\n');
            if !s.columns.is_empty() { text.push_str(&s.columns.join(" ")); text.push('\n'); }
            for row in &s.rows { text.push_str(&row.join(" ")); text.push('\n'); }
        }
        DigraphReader::new().run(&text)
    }
    pub fn attributes(&self) -> BTreeMap<String, String> {
        find_section(&self.sections, "attributes")
            .map(parse_attributes).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const LGF: &str = "\
# comment
@nodes
label weight
a 1
b 2
c 3
@arcs
source target label cost
a b ab 10
b c bc 20
@attributes
name demo
scale 2.5
";
    #[test]
    fn digraph_reader() {
        let d = DigraphReader::new().run(LGF).unwrap();
        assert_eq!(d.nodes, vec!["a", "b", "c"]);
        assert_eq!(d.arcs[0], ("ab".into(), "a".into(), "b".into()));
        assert_eq!(d.node_maps["weight"]["b"], "2");
        assert_eq!(d.arc_maps["cost"]["bc"], "20");
        assert_eq!(attribute::<f64>(&d.attributes, "scale").unwrap(), 2.5);
        assert!(DigraphReader::new().run("@nodes\nlabel\n").is_err());
    }
    #[test]
    fn graph_bp_and_sections() {
        let g = GraphReader::new().run(
            "@nodes\nlabel\na\nb\n@edges\nsource target label\na b e0\n").unwrap();
        assert_eq!(g.edges.len(), 1);
        let bp = BpGraphReader::new().run(
            "@red_nodes\nlabel\nr0\n@blue_nodes\nlabel\nb0\n@edges\ns t label\nr0 b0 e0\n")
            .unwrap();
        assert_eq!(bp.red_nodes, vec!["r0"]);
        assert_eq!(bp.edges[0].0, "e0");
        let sr = SectionReader::new(LGF);
        assert_eq!(sr.section_names(), vec!["nodes", "arcs", "attributes"]);
        assert_eq!(sr.contents().attributes()["name"], "demo");
    }
}
