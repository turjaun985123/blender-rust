//! Rust port of upstream Blender file `source/blender/blenlib/BLI_index_mask_expression.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_index_mask_expression.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 98;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Index-mask set expressions: atomic masks combined by union,
//! intersection and difference, built then evaluated to a sorted mask.
use std::collections::BTreeSet;

/// An evaluated index mask: sorted unique indices.
pub type IndexMask = Vec<i64>;

#[derive(Clone, Debug, PartialEq)]
pub enum ExprKind { Atomic, Union, Intersection, Difference }

#[derive(Clone, Debug)]
pub struct Expr {
    pub kind: ExprKind,
    /// Creation order index; `expression_array_size() == index + 1`.
    pub index: i32,
    pub terms: Vec<Expr>,
    /// Set only for atomic expressions.
    pub mask: Option<IndexMask>,
}
impl Expr {
    pub fn expression_array_size(&self) -> i32 { self.index + 1 }
    pub fn as_atomic(&self) -> &IndexMask {
        assert_eq!(self.kind, ExprKind::Atomic);
        self.mask.as_ref().expect("atomic mask")
    }
    pub fn as_union(&self) -> &[Expr] {
        assert_eq!(self.kind, ExprKind::Union); &self.terms
    }
    pub fn as_intersection(&self) -> &[Expr] {
        assert_eq!(self.kind, ExprKind::Intersection); &self.terms
    }
    pub fn as_difference(&self) -> &[Expr] {
        assert_eq!(self.kind, ExprKind::Difference); &self.terms
    }
}
/// A term accepted by the builder: sub-expression, mask, or index range.
#[derive(Clone, Debug)]
pub enum Term { Expr(Expr), Mask(IndexMask), Range(std::ops::Range<i64>) }

#[derive(Default)]
pub struct ExprBuilder { expr_count: i32 }
impl ExprBuilder {
    pub fn new() -> Self { Self::default() }
    fn next_index(&mut self) -> i32 { let i = self.expr_count; self.expr_count += 1; i }
    fn term_to_expr(&mut self, term: Term) -> Expr {
        match term {
            Term::Expr(e) => e,
            Term::Mask(mask) => Expr { kind: ExprKind::Atomic, index: self.next_index(),
                                       terms: Vec::new(), mask: Some(mask) },
            Term::Range(r) => Expr { kind: ExprKind::Atomic, index: self.next_index(),
                                     terms: Vec::new(), mask: Some(r.collect()) },
        }
    }
    fn combine(&mut self, kind: ExprKind, terms: Vec<Term>) -> Expr {
        let terms = terms.into_iter().map(|t| self.term_to_expr(t)).collect();
        Expr { kind, index: self.next_index(), terms, mask: None }
    }
    pub fn merge(&mut self, terms: Vec<Term>) -> Expr { self.combine(ExprKind::Union, terms) }
    pub fn intersect(&mut self, terms: Vec<Term>) -> Expr {
        self.combine(ExprKind::Intersection, terms)
    }
    pub fn subtract(&mut self, main: Term, subtract: Vec<Term>) -> Expr {
        let mut terms = vec![main]; terms.extend(subtract);
        self.combine(ExprKind::Difference, terms)
    }
}
/// Evaluate an expression to a sorted unique mask.
pub fn evaluate_expression(expr: &Expr) -> IndexMask {
    let set: BTreeSet<i64> = match expr.kind {
        ExprKind::Atomic => expr.as_atomic().iter().copied().collect(),
        ExprKind::Union => expr.terms.iter()
            .flat_map(|t| evaluate_expression(t)).collect(),
        ExprKind::Intersection => {
            let mut iter = expr.terms.iter().map(evaluate_expression);
            match iter.next() {
                None => BTreeSet::new(),
                Some(first) => {
                    let mut acc: BTreeSet<i64> = first.into_iter().collect();
                    for other in iter {
                        let other: BTreeSet<i64> = other.into_iter().collect();
                        acc = acc.intersection(&other).copied().collect();
                    }
                    acc
                }
            }
        }
        ExprKind::Difference => {
            let mut acc: BTreeSet<i64> = expr.terms.first()
                .map(|t| evaluate_expression(t).into_iter().collect()).unwrap_or_default();
            for t in &expr.terms[1.min(expr.terms.len())..] {
                for v in evaluate_expression(t) { acc.remove(&v); }
            }
            acc
        }
    };
    set.into_iter().collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn evaluate() {
        let mut b = ExprBuilder::new();
        let u = b.merge(vec![Term::Range(0..3), Term::Mask(vec![5])]);
        assert_eq!(evaluate_expression(&u), vec![0, 1, 2, 5]);
        let d = b.subtract(Term::Expr(u), vec![Term::Mask(vec![1, 5])]);
        assert_eq!(evaluate_expression(&d), vec![0, 2]);
        let i = b.intersect(vec![Term::Range(0..4), Term::Range(2..6)]);
        assert_eq!(evaluate_expression(&i), vec![2, 3]);
    }
}
