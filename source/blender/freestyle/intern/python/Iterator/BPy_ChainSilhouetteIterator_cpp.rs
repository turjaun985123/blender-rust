//! Python binding for ChainSilhouetteIterator: iterator protocol and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Iterator/BPy_ChainSilhouetteIterator.cpp";
pub const ORIGINAL_LINES: u32 = 162;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetSet { pub name: &'static str, pub writable: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub doc: &'static str,
    pub flags: u32, pub init_overloads: &'static [&'static str], pub methods: &'static [&'static str],
    pub getsets: &'static [GetSet], pub registered_types: &'static [&'static str] }
/// Py_TPFLAGS_BASETYPE (Py_TPFLAGS_DEFAULT is 0); every type here sets both.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;

pub const TYPE_DESCRIPTOR: PyTypeDescriptor = PyTypeDescriptor {
    name: "ChainSilhouetteIterator", base: "ChainingIterator", doc: "freestyle.types.Iterator >",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__(brother)", "__init__(restrict_to_selection=True, begin=None, orientation=True)"],
    methods: &["__init__"], getsets: &[], registered_types: &["ChainSilhouetteIterator"] };

/// Shared iterator state: upstream `at_start`/`reversed` bookkeeping for
/// Python `next()` semantics over the stand-in item list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IterState { pub index: usize, pub reversed: bool, pub at_start: bool }
impl IterState {
    pub fn new(reversed: bool) -> Self { Self { index: 0, reversed, at_start: true } }
    /// Advance; Err("iteration has stopped") past the end (StopIteration).
    pub fn advance(&mut self, len: usize) -> Result<usize, String> {
        if self.at_start {
            self.at_start = false;
            if len == 0 { return Err("iteration has stopped".to_string()); }
            return Ok(self.position(len));
        }
        if self.index + 1 >= len { return Err("iteration has stopped".to_string()); }
        self.index += 1;
        Ok(self.position(len))
    }
    pub fn position(&self, len: usize) -> usize {
        if self.reversed && len > 0 { len - 1 - self.index.min(len - 1) } else { self.index }
    }
    pub fn at_last(&self, len: usize) -> bool { len == 0 || self.index + 1 >= len }
    pub fn check_object(&self, len: usize) -> Result<usize, String> {
        if len == 0 || self.index >= len {
            Err("iteration has stopped".to_string())
        } else { Ok(self.position(len)) }
    }
}
/// `check_begin` converter: begin must be a ViewEdge or None.
pub fn check_begin(value_type: &str, viewedge_id: Option<u64>) -> Result<Option<u64>, String> {
    match value_type {
        "ViewEdge" => Ok(viewedge_id),
        "NoneType" => Ok(None),
        _ => Err("invalid argument(s)".to_string()),
    }
}

pub const SILHOUETTE: u16 = 1 << 0;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChainEdge { pub viewedge_id: u64, pub nature: u16, pub selected: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChainSilhouetteIterator { pub edges: Vec<ChainEdge>, pub state: IterState,
    pub restrict_to_selection: bool, pub begin: Option<u64>, pub orientation: bool }
impl ChainSilhouetteIterator {
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    pub fn init(restrict_to_selection: bool, begin: Option<u64>, orientation: bool) -> Self {
        Self { restrict_to_selection, begin, orientation,
               state: IterState::new(false), ..Self::default() }
    }
    /// Silhouette chaining: only silhouette-nature edges continue a chain.
    pub fn collect(&mut self, candidates: Vec<ChainEdge>) {
        self.edges = candidates.into_iter()
            .filter(|e| e.nature & SILHOUETTE != 0
                     && (!self.restrict_to_selection || e.selected)).collect();
        self.state = IterState::new(false);
    }
    pub fn iternext(&mut self) -> Result<&ChainEdge, String> {
        let pos = self.state.advance(self.edges.len())?;
        Ok(&self.edges[pos])
    }
    pub fn object(&self) -> Result<&ChainEdge, String> {
        let pos = self.state.check_object(self.edges.len())?;
        Ok(&self.edges[pos])
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn silhouette_filter() {
        assert_eq!(TYPE_DESCRIPTOR.base, "ChainingIterator");
        let mut it = ChainSilhouetteIterator::init(true, None, true);
        it.collect(vec![
            ChainEdge { viewedge_id: 1, nature: SILHOUETTE, selected: true },
            ChainEdge { viewedge_id: 2, nature: 0, selected: true }]);
        assert_eq!(it.edges.len(), 1);
        assert_eq!(it.object().unwrap().viewedge_id, 1);
    }
}
