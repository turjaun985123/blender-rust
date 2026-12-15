//! DIMACS format readers/writer — Rust port of LEMON 1.3.1 `lemon/dimacs.h` (vendored in
//! extern/quadriflow). Third-party: LEMON, Copyright (C) 2003-2013
//! Egervary Research Group on Combinatorial Optimization (EGRES),
//! Boost Software License 1.0. No verbatim C++ is copied; the algorithm
//! is re-expressed over plain index inputs (nodes/arcs are `usize` ids).
//! Upstream commit: 7d892b4e.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/dimacs.h";
pub const ORIGINAL_LINES: u32 = 448;
pub const STATUS: &str = "written-partial: template graph/map binding of readDimacsMin/Max/Sp/Cap/Mat replaced by plain record vectors; parsing and writeDimacsMat ported";

/// DIMACS problem type (`DimacsDescriptor::Type`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DimacsType { None, Min, Max, Sp, Mat }

/// Port of `lemon::DimacsDescriptor`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DimacsDescriptor {
    pub kind: DimacsType, pub node_num: usize, pub edge_num: usize, pub line_shift: usize,
}
impl Default for DimacsDescriptor {
    fn default() -> Self { Self { kind: DimacsType::None, node_num: 0, edge_num: 0, line_shift: 0 } }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DimacsArc { pub source: usize, pub target: usize, pub values: Vec<f64> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DimacsData {
    pub descriptor: DimacsDescriptor,
    pub supply: Vec<(usize, f64)>, // (node, supply) from `n` lines
    pub arcs: Vec<DimacsArc>,      // from `a`/`e` lines, 0-based nodes
    pub node_values: Vec<(usize, f64)>,
}

fn parse_header(lines: &[&str]) -> Result<(DimacsDescriptor, usize), String> {
    let mut desc = DimacsDescriptor::default();
    for (i, line) in lines.iter().enumerate() {
        let mut it = line.split_whitespace();
        match it.next() {
            Some("c") | None => { desc.line_shift += 1; }
            Some("p") => {
                let problem = it.next().ok_or("Missing or wrong problem type declaration.")?;
                desc.node_num = it.next().and_then(|s| s.parse().ok())
                    .ok_or("Missing or wrong problem type declaration.")?;
                desc.edge_num = it.next().and_then(|s| s.parse().ok())
                    .ok_or("Missing or wrong problem type declaration.")?;
                desc.kind = match problem {
                    "min" => DimacsType::Min, "max" => DimacsType::Max,
                    "sp" => DimacsType::Sp, "mat" => DimacsType::Mat,
                    _ => return Err("Unknown problem type".to_string()),
                };
                desc.line_shift += 1;
                return Ok((desc, i + 1));
            }
            _ => return Err("Unknown DIMACS declaration.".to_string()),
        }
    }
    Err("Missing problem type declaration.".to_string())
}

/// Port of `lemon::dimacsType`: scan comments to the `p` line.
pub fn dimacs_type(text: &str) -> Result<DimacsDescriptor, String> {
    Ok(parse_header(&text.lines().collect::<Vec<_>>())?.0)
}

fn read_dimacs(text: &str, expect: DimacsType) -> Result<DimacsData, String> {
    let lines: Vec<&str> = text.lines().collect();
    let (desc, start) = parse_header(&lines)?;
    if desc.kind != expect { return Err("Wrong DIMACS problem type.".to_string()); }
    let mut data = DimacsData { descriptor: desc, ..Default::default() };
    for line in &lines[start..] {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() || parts[0] == "c" { continue; }
        let node = |s: &str| s.parse::<usize>().map(|n| n.saturating_sub(1))
            .map_err(|_| "Wrong node id in DIMACS file.".to_string());
        let num = |s: &str| s.parse::<f64>()
            .map_err(|_| "Wrong numeric value in DIMACS file.".to_string());
        match parts[0] {
            "n" if parts.len() >= 3 => {
                // `n id supply` (min) or `n id s|t` markers (max, ignored value 0)
                let v = num(parts[2]).unwrap_or(0.0);
                data.supply.push((node(parts[1])?, v));
            }
            "a" | "e" if parts.len() >= 3 => {
                let mut values = Vec::new();
                for p in &parts[3..] { values.push(num(p)?); }
                data.arcs.push(DimacsArc { source: node(parts[1])?, target: node(parts[2])?, values });
            }
            "v" if parts.len() >= 3 => data.node_values.push((node(parts[1])?, num(parts[2])?)),
            _ => return Err(format!("Unknown DIMACS line: {}", line.trim())),
        }
    }
    Ok(data)
}

/// `readDimacsMin`: arc values are [lower, capacity, cost].
pub fn read_dimacs_min(text: &str) -> Result<DimacsData, String> { read_dimacs(text, DimacsType::Min) }
/// `readDimacsMax`: arc values are [capacity].
pub fn read_dimacs_max(text: &str) -> Result<DimacsData, String> { read_dimacs(text, DimacsType::Max) }
/// `readDimacsSp`: arc values are [length].
pub fn read_dimacs_sp(text: &str) -> Result<DimacsData, String> { read_dimacs(text, DimacsType::Sp) }
/// `readDimacsCap`: capacity-only variant of the max format.
pub fn read_dimacs_cap(text: &str) -> Result<DimacsData, String> { read_dimacs(text, DimacsType::Max) }
/// `readDimacsMat`: arc values are [weight] (may be empty).
pub fn read_dimacs_mat(text: &str) -> Result<DimacsData, String> { read_dimacs(text, DimacsType::Mat) }

/// Port of `writeDimacsMat`: `p mat n m` then one `e u v w` line per arc
/// (1-based node ids).
pub fn write_dimacs_mat(node_num: usize, arcs: &[(usize, usize, f64)]) -> String {
    let mut out = format!("p mat {} {}\n", node_num, arcs.len());
    for &(u, v, w) in arcs {
        if w == w.trunc() { out.push_str(&format!("e {} {} {}\n", u + 1, v + 1, w as i64)); }
        else { out.push_str(&format!("e {} {} {}\n", u + 1, v + 1, w)); }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn type_and_max() {
        let text = "c demo\np max 3 2\nn 1 s\nn 3 t\na 1 2 5\na 2 3 7\n";
        let d = dimacs_type(text).unwrap();
        assert_eq!(d.kind, DimacsType::Max); assert_eq!(d.line_shift, 2);
        let data = read_dimacs_max(text).unwrap();
        assert_eq!(data.arcs.len(), 2); assert_eq!(data.arcs[1].values, vec![7.0]);
        assert!(read_dimacs_sp(text).is_err());
    }
    #[test] fn min_and_mat_roundtrip() {
        let data = read_dimacs_min("p min 2 1\nn 1 4\nn 2 -4\na 1 2 0 9 3\n").unwrap();
        assert_eq!(data.arcs[0].values, vec![0.0, 9.0, 3.0]);
        let s = write_dimacs_mat(2, &[(0, 1, 3.0)]);
        let back = read_dimacs_mat(&s).unwrap();
        assert_eq!(back.arcs[0].target, 1);
        assert!(dimacs_type("p foo 1 1\n").is_err());
    }
}
