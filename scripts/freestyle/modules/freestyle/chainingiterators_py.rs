//! Chaining iterators for constructing long strokes by concatenating
//! feature edges. Kernel iterators re-exported from `_freestyle` are
//! listed in ALL; the Python-defined iterators are extracted as data
//! and their traverse/winner-selection logic implemented over
//! stand-in ViewEdges. The `_freestyle` kernel (ChainingIterator
//! base, AdjacencyIterator, ContextFunctions time stamps, bpy debug
//! flag) is the named omission.
pub const ORIGINAL_PATH: &str = "scripts/freestyle/modules/freestyle/chainingiterators.py";
pub const ORIGINAL_LINES: u32 = 737;
pub const STATUS: &str = "written-partial: _freestyle kernel chaining/adjacency iterators and ContextFunctions time stamps (traverse logic over stand-ins)";

/// `__all__`, complete, in source order.
pub const ALL: &[&str] = &["ChainPredicateIterator", "ChainSilhouetteIterator", "pyChainSilhouetteIterator", "pyChainSilhouetteGenericIterator", "pyExternalContourChainingIterator", "pySketchyChainSilhouetteIterator", "pySketchyChainingIterator", "pyFillOcclusionsRelativeChainingIterator", "pyFillOcclusionsAbsoluteChainingIterator", "pyFillOcclusionsAbsoluteAndRelativeChainingIterator", "pyFillQi0AbsoluteAndRelativeChainingIterator", "pyNoIdChainSilhouetteIterator"];

/// Imports in source order (module, names).
pub const IMPORTS: &[(&str, &[&str])] = &[
    ("_freestyle", &["ChainPredicateIterator", "ChainSilhouetteIterator"]),
    ("freestyle.types", &["AdjacencyIterator", "ChainingIterator", "Nature", "TVertex"]),
    ("freestyle.predicates", &["ExternalContourUP1D"]),
    ("freestyle.utils", &["ContextFunctions as CF", "get_chain_length", "find_matching_vertex"]),
    ("", &["bpy"]),
];

/// One Python-defined class: name, bases, docstring summary,
/// __init__ parameters with defaults, and methods
/// (name, parameters, defaults).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub doc: &'static str,
    pub init_params: &'static [&'static str],
    pub init_defaults: &'static [&'static str],
    pub methods: &'static [(&'static str, &'static [&'static str], &'static [&'static str])],
}

/// Python-defined classes in source order, complete.
pub const CLASSES: &[ClassDef] = &[
    ClassDef { name: "pyChainSilhouetteIterator", bases: &["ChainingIterator"], doc: "Natural chaining iterator that follows the edges of the same nature following the topology of objects, with decreasing priority for silhouettes, then borders, t",
        init_params: &["self", "stayInSelection"], init_defaults: &["True"], methods: &[("__init__", &["self", "stayInSelection"], &["True"]), ("init", &["self"], &[]), ("traverse", &["self", "iter"], &[])] },
    ClassDef { name: "pyChainSilhouetteGenericIterator", bases: &["ChainingIterator"], doc: "Natural chaining iterator that follows the edges of the same nature following the topology of objects, with decreasing priority for silhouettes, then borders, t",
        init_params: &["self", "stayInSelection", "stayInUnvisited"], init_defaults: &["True", "True"], methods: &[("__init__", &["self", "stayInSelection", "stayInUnvisited"], &["True", "True"]), ("init", &["self"], &[]), ("traverse", &["self", "iter"], &[])] },
    ClassDef { name: "pyExternalContourChainingIterator", bases: &["ChainingIterator"], doc: "Chains by external contour",
        init_params: &["self"], init_defaults: &[], methods: &[("__init__", &["self"], &[]), ("init", &["self"], &[]), ("checkViewEdge", &["self", "ve", "orientation"], &[]), ("traverse", &["self", "iter"], &[])] },
    ClassDef { name: "pySketchyChainSilhouetteIterator", bases: &["ChainingIterator"], doc: "Natural chaining iterator with a sketchy multiple touch. It chains the same ViewEdge multiple times to achieve a sketchy effect. .. method:: __init__(nRounds=3,",
        init_params: &["self", "nRounds", "stayInSelection"], init_defaults: &["3", "True"], methods: &[("__init__", &["self", "nRounds", "stayInSelection"], &["3", "True"]), ("init", &["self"], &[]), ("make_sketchy", &["self", "ve"], &[]), ("traverse", &["self", "iter"], &[])] },
    ClassDef { name: "pySketchyChainingIterator", bases: &["ChainingIterator"], doc: "Chaining iterator designed for sketchy style. It chains the same ViewEdge several times in order to produce multiple strokes per ViewEdge.",
        init_params: &["self", "nRounds", "stayInSelection"], init_defaults: &["3", "True"], methods: &[("__init__", &["self", "nRounds", "stayInSelection"], &["3", "True"]), ("init", &["self"], &[]), ("traverse", &["self", "iter"], &[])] },
    ClassDef { name: "pyFillOcclusionsRelativeChainingIterator", bases: &["ChainingIterator"], doc: "Chaining iterator that fills small occlusions .. method:: __init__(percent) Builds a pyFillOcclusionsRelativeChainingIterator object. :param percent: The maxima",
        init_params: &["self", "percent"], init_defaults: &[], methods: &[("__init__", &["self", "percent"], &[]), ("init", &["self"], &[]), ("traverse", &["self", "iter"], &[])] },
    ClassDef { name: "pyFillOcclusionsAbsoluteChainingIterator", bases: &["ChainingIterator"], doc: "Chaining iterator that fills small occlusions .. method:: __init__(length) Builds a pyFillOcclusionsAbsoluteChainingIterator object. :param length: The maximum ",
        init_params: &["self", "length"], init_defaults: &[], methods: &[("__init__", &["self", "length"], &[]), ("init", &["self"], &[]), ("traverse", &["self", "iter"], &[])] },
    ClassDef { name: "pyFillOcclusionsAbsoluteAndRelativeChainingIterator", bases: &["ChainingIterator"], doc: "Chaining iterator that fills small occlusions regardless of the selection. .. method:: __init__(percent, l) Builds a pyFillOcclusionsAbsoluteAndRelativeChaining",
        init_params: &["self", "percent", "l"], init_defaults: &[], methods: &[("__init__", &["self", "percent", "l"], &[]), ("init", &["self"], &[]), ("traverse", &["self", "iter"], &[])] },
    ClassDef { name: "pyFillQi0AbsoluteAndRelativeChainingIterator", bases: &["ChainingIterator"], doc: "Chaining iterator that fills small occlusions regardless of the selection. .. method:: __init__(percent, l) Builds a pyFillQi0AbsoluteAndRelativeChainingIterato",
        init_params: &["self", "percent", "l"], init_defaults: &[], methods: &[("__init__", &["self", "percent", "l"], &[]), ("init", &["self"], &[]), ("traverse", &["self", "iter"], &[])] },
    ClassDef { name: "pyNoIdChainSilhouetteIterator", bases: &["ChainingIterator"], doc: "Natural chaining iterator that follows the edges of the same nature following the topology of objects, with decreasing priority for silhouettes, then borders, t",
        init_params: &["self", "stayInSelection"], init_defaults: &["True"], methods: &[("__init__", &["self", "stayInSelection"], &["True"]), ("init", &["self"], &[]), ("traverse", &["self", "iter"], &[])] },
];

/// Module-level functions (name, parameters, defaults).
pub const FUNCTIONS: &[(&str, &[&str], &[&str])] = &[
    ("nature_in_preceding", &["nature", "index"], &[]),
];

/// Module-level assignments (target, value source).
pub const ASSIGNMENTS: &[(&str, &str)] = &[
    ("NATURES", "(Nature.SILHOUETTE, Nature.BORDER, Nature.CREASE, Nature.MATERIAL_BOUNDARY, Nature.EDGE_MARK, Nature.SUGGESTIVE_CONTOUR,"),
];

pub fn class_def(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}

// ---- Logic over stand-ins ----

/// Nature priority order (NATURES): decreasing priority for chaining.
pub const NATURES: &[&str] = &[
    "SILHOUETTE", "BORDER", "CREASE", "MATERIAL_BOUNDARY",
    "EDGE_MARK", "SUGGESTIVE_CONTOUR", "VALLEY", "RIDGE",
];
/// Bit for a nature name in stand-in masks (index in NATURES).
pub fn nature_bit(name: &str) -> u32 {
    NATURES.iter().position(|n| *n == name).map(|i| 1 << i).unwrap_or(0)
}

/// nature_in_preceding: true if the nature mask shares a bit with any
/// of NATURES[:index].
pub fn nature_in_preceding(nature: u32, index: usize) -> bool {
    NATURES[..index].iter().any(|nat| nature & nature_bit(nat) != 0)
}

/// ViewEdge stand-in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewEdge {
    pub id: (i64, i64),
    pub nature: u32,
    pub length_2d: f64,
    pub time_stamp: i64,
    pub chaining_time_stamp: i64,
    pub qi: i32,
    pub is_incoming: bool,
}

/// Outcome of a traverse step: chain this candidate index, or stop.
/// `Ambiguous` is the source's "second match must be an error" None.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Traverse {
    Winner(usize),
    Stop,
    Ambiguous,
}

/// TVertex case shared by most iterators: chain the mate edge,
/// found by id among the candidates (find_matching_vertex).
pub fn traverse_tvertex(mate_id: (i64, i64), candidates: &[ViewEdge]) -> Traverse {
    match candidates.iter().position(|ve| ve.id == mate_id) {
        Some(i) => Traverse::Winner(i),
        None => Traverse::Stop,
    }
}

/// NonTVertex silhouette chaining (pyChainSilhouetteIterator /
/// Generic / NoId variants): first nature (priority order) present
/// on the current edge decides; among candidates sharing it, a
/// candidate whose nature also matches a higher-priority nature
/// breaks the scan; a second winner is an error (stop). The Generic
/// and sketchy variants skip the current edge itself
/// (`skip_current`); the plain and NoId variants do not.
pub fn traverse_silhouette(
    current: &ViewEdge, candidates: &[ViewEdge], skip_current: bool,
) -> Traverse {
    for (i, nat_name) in NATURES.iter().enumerate() {
        let nat = nature_bit(nat_name);
        if nat & current.nature == 0 { continue; }
        let mut winner: Option<usize> = None;
        for (idx, ve) in candidates.iter().enumerate() {
            if skip_current && ve.id == current.id { continue; }
            if ve.nature & nat != 0 {
                if nat != ve.nature && nature_in_preceding(ve.nature, i) {
                    break;
                }
                if winner.is_some() { return Traverse::Ambiguous; }
                winner = Some(idx);
            }
        }
        return match winner {
            Some(idx) => Traverse::Winner(idx),
            None => Traverse::Stop,
        };
    }
    Traverse::Stop
}

/// pyNoIdChainSilhouetteIterator TVertex case: match by SVertex
/// id.first across the four end combinations, in source order.
/// Each candidate gives (first_svertex_first, last_svertex_first);
/// current gives its (first, last).
pub fn traverse_no_id_tvertex(
    current_first: i64, current_last: i64,
    candidates: &[(i64, i64)],
) -> Traverse {
    for (idx, &(cand_first, cand_last)) in candidates.iter().enumerate() {
        if current_last == cand_first { return Traverse::Winner(idx); }
        if current_first == cand_last { return Traverse::Winner(idx); }
        if current_last == cand_last { return Traverse::Winner(idx); }
        if current_first == cand_first { return Traverse::Winner(idx); }
    }
    Traverse::Stop
}

/// pyExternalContourChainingIterator: last candidate that is on the
/// external contour with the current time stamp wins; otherwise the
/// last candidate passing checkViewEdge. Flags arrive precomputed
/// (ExternalContourUP1D is a kernel predicate).
pub fn traverse_external_contour(
    candidates: &[ViewEdge], on_external_contour: &[bool],
    check_view_edge: &[bool], time_stamp: i64,
) -> Traverse {
    let mut winner: Option<usize> = None;
    for (idx, ve) in candidates.iter().enumerate() {
        if on_external_contour.get(idx).copied().unwrap_or(false)
            && ve.time_stamp == time_stamp {
            winner = Some(idx);
        }
    }
    if winner.is_none() {
        for idx in 0..candidates.len() {
            if check_view_edge.get(idx).copied().unwrap_or(false) {
                winner = Some(idx);
            }
        }
    }
    match winner { Some(i) => Traverse::Winner(i), None => Traverse::Stop }
}

/// Sketchy iterators: target time stamp = current + n_rounds
/// (default 3); make_sketchy falls back to the current edge when no
/// winner, and stops once the edge's chaining stamp reaches target.
pub const DEFAULT_N_ROUNDS: i64 = 3;
pub fn sketchy_target_stamp(current_stamp: i64, n_rounds: i64) -> i64 {
    current_stamp + n_rounds
}
pub fn make_sketchy(
    winner: Option<&ViewEdge>, current: &ViewEdge, target_stamp: i64,
) -> Option<(i64, i64)> {
    let ve = winner.unwrap_or(current);
    if ve.chaining_time_stamp == target_stamp { None } else { Some(ve.id) }
}

/// pySketchyChainingIterator: winner is the last candidate that is
/// not the current edge (falling back to current); current must be
/// present among candidates (fatal otherwise, bug #35695).
pub fn traverse_sketchy(
    current: &ViewEdge, candidates: &[ViewEdge], target_stamp: i64,
) -> Option<(i64, i64)> {
    let mut winner: Option<&ViewEdge> = None;
    let mut found = false;
    for ve in candidates {
        if current.id == ve.id { found = true; continue; }
        winner = Some(ve);
    }
    if !found { return None; }
    make_sketchy(winner, current, target_stamp)
}

/// Fill-occlusions winner selection (NonTVertex): first nature of
/// the current edge, unique candidate sharing it, else stop.
/// Returns (winner index, orientation = not is_incoming).
pub fn fill_occlusions_winner(
    current: &ViewEdge, candidates: &[ViewEdge],
) -> Option<(usize, bool)> {
    for nat_name in NATURES {
        let nat = nature_bit(nat_name);
        if current.nature & nat == 0 { continue; }
        let mut winner: Option<(usize, bool)> = None;
        for (idx, ve) in candidates.iter().enumerate() {
            if ve.nature & nat != 0 {
                if winner.is_some() { return None; }
                winner = Some((idx, !ve.is_incoming));
            }
        }
        return winner;
    }
    None
}

/// Connected occluded length: sum of length_2d along the chain from
/// the winner while edges are not yet time-stamped (or, Qi0 variant,
/// while qi != 0), stopping at chain end / loop-back.
pub fn connected_length(edges: &[ViewEdge], time_stamp: i64) -> f64 {
    let mut total = 0.0;
    for ve in edges {
        if ve.time_stamp == time_stamp { break; }
        total += ve.length_2d;
    }
    total
}
pub fn connected_length_qi(edges: &[ViewEdge]) -> f64 {
    let mut total = 0.0;
    for ve in edges {
        if ve.qi == 0 { break; }
        total += ve.length_2d;
    }
    total
}

/// Occlusion-fill acceptance rules. Relative: connexl must not
/// exceed percent * total chain length. Absolute: not exceed the
/// pixel length. Combined/Qi0: neither bound exceeded.
pub fn fill_relative_ok(connexl: f64, percent: f64, chain_length: f64) -> bool {
    connexl <= percent * chain_length
}
pub fn fill_absolute_ok(connexl: f64, length: f64) -> bool {
    connexl <= length
}
pub fn fill_combined_ok(connexl: f64, percent: f64, chain_length: f64,
                        abs_length: f64) -> bool {
    fill_relative_ok(connexl, percent, chain_length)
        && fill_absolute_ok(connexl, abs_length)
}

/// ChainingIterator base-constructor arguments per class:
/// (stay_in_selection, stay_in_unvisited, None, True) — the third
/// argument is always None and the fourth always True in this module.
/// Selection/unvisited arrive as the class's own parameters where
/// parameterized; defaults shown.
pub fn base_args(class_name: &str) -> Option<(&'static str, &'static str)> {
    Some(match class_name {
        "pyChainSilhouetteIterator" => ("stayInSelection=True", "True"),
        "pyChainSilhouetteGenericIterator" => ("stayInSelection=True", "stayInUnvisited=True"),
        "pyExternalContourChainingIterator" => ("False", "True"),
        "pySketchyChainSilhouetteIterator" => ("stayInSelection=True", "False"),
        "pySketchyChainingIterator" => ("stayInSelection=True", "False"),
        "pyFillOcclusionsRelativeChainingIterator" => ("False", "True"),
        "pyFillOcclusionsAbsoluteChainingIterator" => ("False", "True"),
        "pyFillOcclusionsAbsoluteAndRelativeChainingIterator" => ("False", "True"),
        "pyFillQi0AbsoluteAndRelativeChainingIterator" => ("False", "True"),
        "pyNoIdChainSilhouetteIterator" => ("stayInSelection=True", "True"),
        _ => return None,
    })
}

pub fn is_kernel_iterator(name: &str) -> bool {
    ALL.contains(&name) && class_def(name).is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ve(id: i64, nature: u32) -> ViewEdge {
        ViewEdge { id: (id, id), nature, ..Default::default() }
    }
    #[test]
    fn nature_priority() {
        assert_eq!(NATURES.len(), 8);
        assert!(nature_in_preceding(nature_bit("SILHOUETTE"), 2));
        assert!(!nature_in_preceding(nature_bit("RIDGE"), 2));
    }
    #[test]
    fn silhouette_winner_rules() {
        let sil = nature_bit("SILHOUETTE");
        let current = ve(0, sil);
        let cands = [ve(1, nature_bit("BORDER")), ve(2, sil)];
        assert_eq!(traverse_silhouette(&current, &cands, true), Traverse::Winner(1));
        // Two silhouette candidates: ambiguous, stop.
        let cands2 = [ve(1, sil), ve(2, sil)];
        assert_eq!(traverse_silhouette(&current, &cands2, true), Traverse::Ambiguous);
        // Candidate also carrying a higher-priority nature breaks scan.
        let current_border = ve(0, nature_bit("BORDER"));
        let cands3 = [ve(1, sil | nature_bit("BORDER")), ve(2, nature_bit("BORDER"))];
        assert_eq!(traverse_silhouette(&current_border, &cands3, true), Traverse::Stop);
    }
    #[test]
    fn tvertex_and_no_id() {
        let cands = [ve(1, 0), ve(2, 0)];
        assert_eq!(traverse_tvertex((2, 2), &cands), Traverse::Winner(1));
        assert_eq!(traverse_tvertex((9, 9), &cands), Traverse::Stop);
        assert_eq!(traverse_no_id_tvertex(10, 20, &[(30, 40), (20, 50)]),
            Traverse::Winner(1));
    }
    #[test]
    fn sketchy_rounds() {
        let current = ve(0, 0);
        let target = sketchy_target_stamp(100, DEFAULT_N_ROUNDS);
        assert_eq!(target, 103);
        let mut done = ve(1, 0);
        done.chaining_time_stamp = target;
        assert_eq!(make_sketchy(Some(&done), &current, target), None);
        assert_eq!(make_sketchy(None, &current, target), Some((0, 0)));
        // Current edge missing from candidates is fatal.
        assert_eq!(traverse_sketchy(&current, &[ve(1, 0)], target), None);
    }
    #[test]
    fn fill_occlusions_rules() {
        assert!(fill_relative_ok(10.0, 0.5, 100.0));
        assert!(!fill_relative_ok(60.0, 0.5, 100.0));
        assert!(fill_combined_ok(10.0, 0.5, 100.0, 20.0));
        assert!(!fill_combined_ok(30.0, 0.5, 100.0, 20.0));
        let mut e1 = ve(1, 0); e1.length_2d = 5.0;
        let mut e2 = ve(2, 0); e2.length_2d = 7.0; e2.time_stamp = 42;
        assert_eq!(connected_length(&[e1, e2], 42), 5.0);
    }
    #[test]
    fn external_contour_last_wins() {
        let mut a = ve(1, 0); a.time_stamp = 7;
        let mut b = ve(2, 0); b.time_stamp = 7;
        assert_eq!(traverse_external_contour(&[a, b], &[true, true], &[false, false], 7),
            Traverse::Winner(1));
        assert_eq!(traverse_external_contour(&[a, b], &[false, false], &[true, false], 7),
            Traverse::Winner(0));
    }
}
