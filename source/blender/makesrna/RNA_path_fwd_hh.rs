//! Forward-declaration surface for parsed RNA paths: the item variant and a borrowed slice alias.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/RNA_path_fwd.hh";
pub const ORIGINAL_LINES: usize = 33;
pub const STATUS: &str = "written";


/// Access to a named member, as in `object.location`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Member { pub identifier: String }
/// Bracketed numeric access, as in `points[10]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LookupIndex { pub index: i64 }
/// Bracketed quoted access, as in `object["custom"]`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LookupKey { pub key: String }

/// One step of a parsed RNA path (upstream variant order: member, index, key).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Item {
    Member(Member),
    LookupIndex(LookupIndex),
    LookupKey(LookupKey),
}
impl Item {
    /// Variant discriminant matching the upstream variant ordering.
    pub fn variant_index(&self) -> usize {
        match self { Item::Member(_) => 0, Item::LookupIndex(_) => 1, Item::LookupKey(_) => 2 }
    }
    pub fn is_member(&self) -> bool { matches!(self, Item::Member(_)) }
    pub fn is_lookup(&self) -> bool { !self.is_member() }
}

/// Borrowed view over parsed path items (upstream `Span<rna_path::Item>`).
pub type ParsedRnaPathRef<'a> = &'a [Item];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn variant_order_and_borrow() {
        let items = vec![
            Item::Member(Member { identifier: "location".into() }),
            Item::LookupIndex(LookupIndex { index: 1 }),
            Item::LookupKey(LookupKey { key: "k".into() }),
        ];
        let view: ParsedRnaPathRef<'_> = &items;
        assert_eq!(view.iter().map(|i| i.variant_index()).collect::<Vec<_>>(), vec![0, 1, 2]);
        assert!(view[0].is_member() && view[1].is_lookup());
    }
}
