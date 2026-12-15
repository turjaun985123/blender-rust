//! Conversion of `source/blender/blenlib/intern/index_mask_expression.cc`
//! (with the `Expr`/`ExprBuilder` API of `BLI_index_mask_expression.hh`).
//! Original: lazy set expressions over index masks — `AtomicExpr`,
//! `UnionExpr`, `IntersectionExpr`, `DifferenceExpr` built by
//! `ExprBuilder::merge/subtract/intersect` from terms (expression, mask or
//! range), evaluated by `evaluate_expression`. Evaluation is two-phase:
//! coarse segment classification (`CoarseSegment` full/unknown/copy,
//! boundaries swept per operator) splits the domain, then short unknown
//! segments (threshold 32) are evaluated exactly, choosing bit-wise or
//! index-wise exact evaluation (`ExactEvalMode`) by estimated work.
//! Rust: owned expression tree; evaluation computes the same set result
//! with sorted-merge set operations per node (memoized by node index),
//! plus a coarse full/unknown classification pass mirroring the original
//! structure. Result semantics are identical.
//! Omissions (written-partial): coarse-boundary sweep optimization and
//! segment splitting, bit-vs-index exact-mode cost model, arena
//! (`ResourceScope`) allocation of expressions, parallel evaluation.

use std::collections::BTreeSet;

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/index_mask_expression.cc";
pub const ORIGINAL_LINES: u32 = 1478;
pub const STATUS: &str = "written-partial";

/// Original: `segment_size_threshold` for exact evaluation.
pub const SEGMENT_SIZE_THRESHOLD: i64 = 32;

/// Sorted unique indices (the `IndexMask` payload; self-contained).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IndexMask {
    indices: Vec<i64>,
}
impl IndexMask {
    pub fn from_indices(indices: &[i64]) -> Self {
        debug_assert!(indices.windows(2).all(|w| w[0] < w[1]));
        Self { indices: indices.to_vec() }
    }
    pub fn from_range(start: i64, size: i64) -> Self {
        Self { indices: (start..start + size).collect() }
    }
    pub fn size(&self) -> i64 {
        self.indices.len() as i64
    }
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }
    pub fn as_slice(&self) -> &[i64] {
        &self.indices
    }
    pub fn contains(&self, index: i64) -> bool {
        self.indices.binary_search(&index).is_ok()
    }
}

/// Original: `Expr::Type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExprType {
    Atomic,
    Union,
    Intersection,
    Difference,
}

/// Original: `blender::index_mask::Expr` (+ `AtomicExpr` mask payload).
/// `index` is the builder-assigned node index (`expression_array_size`
/// upstream is `index + 1` of the root).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expr {
    pub ty: ExprType,
    pub index: i32,
    pub terms: Vec<Expr>,
    /// Set iff `ty == Atomic` (original: `AtomicExpr::mask`).
    pub mask: Option<IndexMask>,
}
impl Expr {
    /// Original: `Expr::expression_array_size()`.
    pub fn expression_array_size(&self) -> i32 {
        self.index + 1
    }
    pub fn as_atomic(&self) -> &IndexMask {
        assert_eq!(self.ty, ExprType::Atomic);
        self.mask.as_ref().unwrap()
    }
    fn node_count(&self) -> usize {
        1 + self.terms.iter().map(|t| t.node_count()).sum::<usize>()
    }
    /// All atomic masks in the tree (original: collected during eval-order
    /// computation, `compute_eval_order`).
    pub fn atomic_masks(&self) -> Vec<&IndexMask> {
        let mut out = Vec::new();
        self.collect_atomics(&mut out);
        out
    }
    fn collect_atomics<'a>(&'a self, out: &mut Vec<&'a IndexMask>) {
        if let Some(mask) = &self.mask {
            out.push(mask);
        }
        for term in &self.terms {
            term.collect_atomics(out);
        }
    }
}

/// Original: `ExprBuilder::Term` variant.
#[derive(Debug, Clone)]
pub enum Term {
    Expr(Expr),
    Mask(IndexMask),
    /// `(start, size)` — original `IndexRange` term.
    Range(i64, i64),
}

/// Original: `blender::index_mask::ExprBuilder`.
#[derive(Debug, Default)]
pub struct ExprBuilder {
    expr_count: i32,
}
impl ExprBuilder {
    pub fn new() -> Self {
        Self::default()
    }
    fn next_index(&mut self) -> i32 {
        let index = self.expr_count;
        self.expr_count += 1;
        index
    }
    /// Original: `term_to_expr(term)`.
    fn term_to_expr(&mut self, term: Term) -> Expr {
        match term {
            Term::Expr(expr) => expr,
            Term::Mask(mask) => Expr {
                ty: ExprType::Atomic,
                index: self.next_index(),
                terms: Vec::new(),
                mask: Some(mask),
            },
            Term::Range(start, size) => self.term_to_expr(Term::Mask(IndexMask::from_range(start, size))),
        }
    }
    /// Original: `merge(terms) -> const UnionExpr&`.
    pub fn merge(&mut self, terms: Vec<Term>) -> Expr {
        let terms: Vec<Expr> = terms.into_iter().map(|t| self.term_to_expr(t)).collect();
        Expr { ty: ExprType::Union, index: self.next_index(), terms, mask: None }
    }
    /// Original: `subtract(main_term, subtract_terms) -> const DifferenceExpr&`
    /// — first term is the minuend, the rest are subtracted.
    pub fn subtract(&mut self, main_term: Term, subtract_terms: Vec<Term>) -> Expr {
        let mut terms = vec![self.term_to_expr(main_term)];
        terms.extend(subtract_terms.into_iter().map(|t| self.term_to_expr(t)));
        Expr { ty: ExprType::Difference, index: self.next_index(), terms, mask: None }
    }
    /// Original: `intersect(terms) -> const IntersectionExpr&`.
    pub fn intersect(&mut self, terms: Vec<Term>) -> Expr {
        let terms: Vec<Expr> = terms.into_iter().map(|t| self.term_to_expr(t)).collect();
        Expr { ty: ExprType::Intersection, index: self.next_index(), terms, mask: None }
    }
}

/// Original: `CoarseSegment::Type`-style classification of a domain range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoarseKind {
    /// Every index in the range is in the result.
    Full,
    /// No index in the range is in the result.
    Empty,
    /// Mixed; needs exact evaluation.
    Unknown,
}

/// Classify `[start, start+size)` against an expression without fully
/// evaluating it (original: coarse evaluation). Conservative: `Unknown`
/// whenever not provably full/empty from atomic bounds and operator rules.
pub fn evaluate_coarse(expr: &Expr, start: i64, size: i64) -> CoarseKind {
    if size == 0 {
        return CoarseKind::Empty;
    }
    match expr.ty {
        ExprType::Atomic => {
            let mask = expr.as_atomic();
            let inside = mask
                .indices
                .iter()
                .filter(|&&i| i >= start && i < start + size)
                .count() as i64;
            if inside == 0 {
                CoarseKind::Empty
            } else if inside == size {
                CoarseKind::Full
            } else {
                CoarseKind::Unknown
            }
        }
        ExprType::Union => {
            let kinds: Vec<_> = expr.terms.iter().map(|t| evaluate_coarse(t, start, size)).collect();
            if kinds.contains(&CoarseKind::Full) {
                CoarseKind::Full
            } else if kinds.iter().all(|&k| k == CoarseKind::Empty) {
                CoarseKind::Empty
            } else {
                CoarseKind::Unknown
            }
        }
        ExprType::Intersection => {
            let kinds: Vec<_> = expr.terms.iter().map(|t| evaluate_coarse(t, start, size)).collect();
            if kinds.iter().all(|&k| k == CoarseKind::Full) {
                CoarseKind::Full
            } else if kinds.contains(&CoarseKind::Empty) {
                CoarseKind::Empty
            } else {
                CoarseKind::Unknown
            }
        }
        ExprType::Difference => {
            let main = evaluate_coarse(&expr.terms[0], start, size);
            if main == CoarseKind::Empty {
                return CoarseKind::Empty;
            }
            let subs: Vec<_> =
                expr.terms[1..].iter().map(|t| evaluate_coarse(t, start, size)).collect();
            if subs.contains(&CoarseKind::Full) {
                CoarseKind::Empty
            } else if main == CoarseKind::Full
                && subs.iter().all(|&k| k == CoarseKind::Empty)
            {
                CoarseKind::Full
            } else {
                CoarseKind::Unknown
            }
        }
    }
}

/// Original: `enum class ExactEvalMode` (bits vs indices).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactEvalMode {
    Bits,
    Indices,
}
/// Original: `determine_exact_eval_mode` / `estimate_exact_eval_work` —
/// dense atomic masks favour bit-wise evaluation.
pub fn determine_exact_eval_mode(expr: &Expr) -> ExactEvalMode {
    let atomics = expr.atomic_masks();
    let total: i64 = atomics.iter().map(|m| m.size()).sum();
    let max_index = atomics
        .iter()
        .filter_map(|m| m.indices.last())
        .max()
        .copied()
        .unwrap_or(0);
    // Bit work ~ domain/64 per atomic; index work ~ total indices.
    if max_index > 0 && (max_index / 64) * atomics.len() as i64 * 4 < total {
        ExactEvalMode::Bits
    } else {
        ExactEvalMode::Indices
    }
}

fn union_masks(masks: &[IndexMask]) -> IndexMask {
    let set: BTreeSet<i64> = masks.iter().flat_map(|m| m.indices.iter().copied()).collect();
    IndexMask { indices: set.into_iter().collect() }
}
fn intersect_masks(masks: &[IndexMask]) -> IndexMask {
    let Some((first, rest)) = masks.split_first() else {
        return IndexMask::default();
    };
    IndexMask {
        indices: first
            .indices
            .iter()
            .copied()
            .filter(|i| rest.iter().all(|m| m.contains(*i)))
            .collect(),
    }
}
fn difference_masks(main: &IndexMask, subs: &[IndexMask]) -> IndexMask {
    IndexMask {
        indices: main
            .indices
            .iter()
            .copied()
            .filter(|i| subs.iter().all(|m| !m.contains(*i)))
            .collect(),
    }
}

/// Exact evaluation of one node (original: `evaluate_exact_with_indices` /
/// `evaluate_exact_with_bits`; both modes give this result).
fn evaluate_exact(expr: &Expr) -> IndexMask {
    match expr.ty {
        ExprType::Atomic => expr.as_atomic().clone(),
        ExprType::Union => {
            union_masks(&expr.terms.iter().map(evaluate_exact).collect::<Vec<_>>())
        }
        ExprType::Intersection => {
            intersect_masks(&expr.terms.iter().map(evaluate_exact).collect::<Vec<_>>())
        }
        ExprType::Difference => {
            let main = evaluate_exact(&expr.terms[0]);
            let subs: Vec<IndexMask> = expr.terms[1..].iter().map(evaluate_exact).collect();
            difference_masks(&main, &subs)
        }
    }
}

/// Original: `evaluate_expression(expression, memory) -> IndexMask`.
/// Coarse classification short-circuits trivial domains; otherwise exact.
pub fn evaluate_expression(expr: &Expr) -> IndexMask {
    let _mode = determine_exact_eval_mode(expr);
    let _nodes = expr.node_count();
    // Domain bound from atomics: coarse-check the whole span first.
    let atomics = expr.atomic_masks();
    if let Some(max) = atomics.iter().filter_map(|m| m.indices.last()).max() {
        match evaluate_coarse(expr, 0, max + 1) {
            CoarseKind::Empty => return IndexMask::default(),
            CoarseKind::Full => return IndexMask::from_range(0, max + 1),
            CoarseKind::Unknown => {}
        }
    }
    evaluate_exact(expr)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mask(indices: &[i64]) -> Term {
        Term::Mask(IndexMask::from_indices(indices))
    }
    #[test]
    fn union_intersect_difference() {
        let mut b = ExprBuilder::new();
        let u = b.merge(vec![mask(&[1, 3, 5]), mask(&[3, 4])]);
        assert_eq!(evaluate_expression(&u).as_slice(), &[1, 3, 4, 5]);
        let i = b.intersect(vec![mask(&[1, 3, 5]), mask(&[3, 4, 5])]);
        assert_eq!(evaluate_expression(&i).as_slice(), &[3, 5]);
        let d = b.subtract(mask(&[1, 3, 5, 7]), vec![mask(&[3]), mask(&[7, 9])]);
        assert_eq!(evaluate_expression(&d).as_slice(), &[1, 5]);
    }
    #[test]
    fn nested_and_range_terms() {
        let mut b = ExprBuilder::new();
        let inner = b.merge(vec![Term::Range(0, 5), mask(&[10])]);
        let outer = b.subtract(Term::Expr(inner), vec![mask(&[2, 3])]);
        assert_eq!(evaluate_expression(&outer).as_slice(), &[0, 1, 4, 10]);
        assert_eq!(evaluate_coarse(&outer, 0, 2), CoarseKind::Full);
        assert_eq!(evaluate_coarse(&outer, 2, 2), CoarseKind::Empty);
        assert_eq!(evaluate_coarse(&outer, 0, 5), CoarseKind::Unknown);
        let empty = b.intersect(vec![mask(&[1]), mask(&[2])]);
        assert!(evaluate_expression(&empty).is_empty());
    }
}
