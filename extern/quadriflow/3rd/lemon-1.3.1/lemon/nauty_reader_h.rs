//! Nauty graph6 file reader.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/nauty_reader.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: upstream `readNautyGraph(Graph&, istream&)`
//! clears and rebuilds a graph object; here a parsed graph is returned
//! as a node count plus an edge list over node ids `0..n`. Truncated or
//! malformed input, which upstream reads past the end of the line,
//! yields `None` instead.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/nauty_reader.h";
pub const ORIGINAL_LINES: u32 = 113;
pub const STATUS: &str = "written";

/// A graph read from one graph6 line: `node_count` nodes (ids
/// `0..node_count`) and undirected `edges` as `(u, v)` pairs with
/// `u < v`, in the column-major upper-triangle order of the format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NautyGraph {
    pub node_count: usize,
    pub edges: Vec<(usize, usize)>,
}

/// Read one nauty graph6 line, as produced by nauty's `geng`.
///
/// Format (following upstream): an optional 10-byte header starting
/// with `>` (e.g. `>>graph6<<`) is skipped. The node count follows in
/// one byte biased by 63, or, when that byte encodes 63, in three
/// further biased bytes as an 18-bit big-endian value. The adjacency
/// bits of the upper triangle then follow, column by column
/// (`(0,1), (0,2), (1,2), (0,3), ...`), packed six per biased byte,
/// most significant bit first.
///
/// Returns `None` for an empty/truncated line or a byte outside the
/// graph6 range 63..=126.
pub fn read_nauty_graph(line: &str) -> Option<NautyGraph> {
    let bytes = line.as_bytes();
    let mut index = 0usize;
    if bytes.first() == Some(&b'>') {
        index += 10;
    }
    let next = |index: &mut usize| -> Option<u32> {
        let b = *bytes.get(*index)?;
        *index += 1;
        if !(63..=126).contains(&b) {
            return None;
        }
        Some(u32::from(b - 63))
    };

    let first = next(&mut index)?;
    let n = if first != 63 {
        first as usize
    } else {
        let hi = next(&mut index)?;
        let mid = next(&mut index)?;
        let lo = next(&mut index)?;
        ((hi << 12) | (mid << 6) | lo) as usize
    };

    let mut edges = Vec::new();
    // Current packed byte and the bit position within it, counted down
    // from 5; -1 means "load the next byte", as upstream.
    let mut chunk: u32 = 0;
    let mut bit: i32 = -1;
    for j in 0..n {
        for i in 0..j {
            if bit == -1 {
                chunk = next(&mut index)?;
                bit = 5;
            }
            let set = (chunk & (1u32 << bit)) != 0;
            bit -= 1;
            if set {
                edges.push((i, j));
            }
        }
    }
    Some(NautyGraph {
        node_count: n,
        edges,
    })
}

/// Read every non-empty line of a graph6 stream (the upstream usage
/// loop `while (readNautyGraph(graph, cin)) { ... }`). Stops at the
/// first malformed line, returning the graphs read so far together
/// with whether the whole input was consumed.
pub fn read_nauty_graphs(input: &str) -> (Vec<NautyGraph>, bool) {
    let mut graphs = Vec::new();
    for line in input.lines() {
        if line.is_empty() {
            continue;
        }
        match read_nauty_graph(line) {
            Some(g) => graphs.push(g),
            None => return (graphs, false),
        }
    }
    (graphs, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_graphs() {
        // "?" = 0 nodes, "@" = 1 node, "A_" = 2 nodes with the edge
        // (bit 5 set: '_' - 63 = 32), "A?" = 2 nodes, no edge.
        assert_eq!(read_nauty_graph("?").unwrap().node_count, 0);
        assert_eq!(read_nauty_graph("@").unwrap().node_count, 1);
        let g = read_nauty_graph("A_").unwrap();
        assert_eq!(g.edges, vec![(0, 1)]);
        assert!(read_nauty_graph("A?").unwrap().edges.is_empty());
    }

    #[test]
    fn triangle_and_header() {
        // 3 nodes, all three edges: bits 111000 -> 'w' (63 + 56).
        let g = read_nauty_graph("Bw").unwrap();
        assert_eq!(g.edges, vec![(0, 1), (0, 2), (1, 2)]);
        let h = read_nauty_graph(">>graph6<<Bw").unwrap();
        assert_eq!(g, h);
    }

    #[test]
    fn large_node_count_escape() {
        // '~' (63) then 18-bit count 64 = 0<<12 | 1<<6 | 0 -> "??@?",
        // followed by enough '?' bytes for 64*63/2 zero bits.
        let mut line = String::from("~??@?");
        line.push_str(&"?".repeat(64 * 63 / 2 / 6 + 1));
        let g = read_nauty_graph(&line).unwrap();
        assert_eq!(g.node_count, 64);
        assert!(g.edges.is_empty());
    }

    #[test]
    fn malformed_input() {
        assert!(read_nauty_graph("").is_none());
        assert!(read_nauty_graph("B").is_none()); // missing adjacency byte
        assert!(read_nauty_graph("!").is_none()); // byte below 63
        let (graphs, complete) = read_nauty_graphs("A_\nBw\n!\n");
        assert_eq!(graphs.len(), 2);
        assert!(!complete);
    }
}
