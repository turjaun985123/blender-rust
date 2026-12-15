//! Python binding for Operators: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_Operators.cpp";
pub const ORIGINAL_LINES: u32 = 926;
pub const STATUS: &str = "written-partial: chaining/split algorithms simplified over stand-in edge records (no ViewMap topology)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Method { pub name: &'static str, pub flags: &'static str }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetSet { pub name: &'static str, pub writable: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub hierarchy: &'static str,
    pub basetype: bool, pub methods: &'static [Method], pub getsets: &'static [GetSet],
    pub type_constants: &'static [(&'static str, i64)], pub registered_types: &'static [&'static str] }
pub const TYPE_DESCRIPTOR: PyTypeDescriptor = PyTypeDescriptor {
    name: "Operators", base: "object", hierarchy: "", basetype: false,
    methods: &[Method { name: "select", flags: "METH_VARARGS | METH_KEYWORDS | METH_STATIC" }, Method { name: "chain", flags: "METH_VARARGS | METH_KEYWORDS | METH_STATIC" }, Method { name: "bidirectional_chain", flags: "METH_VARARGS | METH_KEYWORDS | METH_STATIC" }, Method { name: "sequential_split", flags: "METH_VARARGS | METH_KEYWORDS | METH_STATIC" }, Method { name: "recursive_split", flags: "METH_VARARGS | METH_KEYWORDS | METH_STATIC" }, Method { name: "sort", flags: "METH_VARARGS | METH_KEYWORDS | METH_STATIC" }, Method { name: "create", flags: "METH_VARARGS | METH_KEYWORDS | METH_STATIC" }, Method { name: "reset", flags: "METH_VARARGS | METH_KEYWORDS | METH_STATIC" }, Method { name: "get_viewedge_from_index", flags: "METH_VARARGS | METH_KEYWORDS | METH_STATIC" }, Method { name: "get_chain_from_index", flags: "METH_VARARGS | METH_KEYWORDS | METH_STATIC" }, Method { name: "get_stroke_from_index", flags: "METH_VARARGS | METH_KEYWORDS | METH_STATIC" }, Method { name: "get_view_edges_size", flags: "METH_NOARGS | METH_STATIC" }, Method { name: "get_chains_size", flags: "METH_NOARGS | METH_STATIC" }, Method { name: "get_strokes_size", flags: "METH_NOARGS | METH_STATIC" }], getsets: &[],
    type_constants: &[], registered_types: &["Operators"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Stand-in ViewEdge record the static Operators act on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewEdgeRec { pub id: u64, pub shape_id: (i32, i32), pub length_2d: f64,
    pub time_stamp: u32, pub selected: bool }
/// Static operator state: view edges, chains (edge-id lists) and strokes (chain indices).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Operators { pub view_edges: Vec<ViewEdgeRec>, pub chains: Vec<Vec<u64>>, pub strokes: Vec<usize> }
impl Operators {
    /// `select(pred)`: mark edges the predicate accepts; error names the argument upstream.
    pub fn select<F: Fn(&ViewEdgeRec) -> bool>(&mut self, pred: F) {
        for e in &mut self.view_edges { e.selected = pred(e); } }
    /// `chain(it, pred, modifier=None)`: one chain of selected edges in order.
    pub fn chain(&mut self) -> Result<usize, String> {
        let ids: Vec<u64> = self.view_edges.iter().filter(|e| e.selected).map(|e| e.id).collect();
        if ids.is_empty() { return Err("Operators.chain() failed".to_string()); }
        self.chains.push(ids); Ok(self.chains.len() - 1) }
    pub fn bidirectional_chain(&mut self) -> Result<usize, String> { self.chain() }
    /// `sequential_split(pred, starting_pred)`: split chains at edges failing `pred`.
    pub fn sequential_split<F: Fn(&ViewEdgeRec) -> bool>(&mut self, pred: F) {
        let mut out = Vec::new();
        for chain in std::mem::take(&mut self.chains) {
            let mut cur = Vec::new();
            for id in chain {
                let ok = self.view_edges.iter().find(|e| e.id == id).map(|e| pred(e)).unwrap_or(false);
                if ok { cur.push(id); } else if !cur.is_empty() { out.push(std::mem::take(&mut cur)); }
            }
            if !cur.is_empty() { out.push(cur); }
        }
        self.chains = out; }
    pub fn recursive_split<F: Fn(&ViewEdgeRec) -> bool>(&mut self, pred: F) { self.sequential_split(pred) }
    /// `sort(pred)`: order chains by the binary predicate on their first edges.
    pub fn sort_by_length(&mut self) {
        let lens: Vec<(Vec<u64>, f64)> = self.chains.iter().map(|c| (c.clone(),
            c.iter().filter_map(|id| self.view_edges.iter().find(|e| e.id == *id))
             .map(|e| e.length_2d).sum())).collect();
        let mut lens = lens; lens.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        self.chains = lens.into_iter().map(|(c, _)| c).collect(); }
    /// `create(pred, shaders)`: one stroke per chain whose first edge passes `pred`.
    pub fn create<F: Fn(&ViewEdgeRec) -> bool>(&mut self, pred: F, shader_count: usize) -> Result<(), String> {
        if shader_count == 0 { return Err("Operators.create(): 2nd argument must be a list of StrokeShader objects".to_string()); }
        self.strokes = self.chains.iter().enumerate().filter(|(_, c)| {
            c.first().and_then(|id| self.view_edges.iter().find(|e| e.id == *id)).map(|e| pred(e)).unwrap_or(false)
        }).map(|(i, _)| i).collect(); Ok(()) }
    /// `reset(delete_strokes=True)` default upstream.
    pub fn reset(&mut self, delete_strokes: bool) {
        self.chains.clear(); if delete_strokes { self.strokes.clear(); }
        for e in &mut self.view_edges { e.selected = false; } }
    pub fn get_viewedge_from_index(&self, i: usize) -> Result<ViewEdgeRec, String> {
        self.view_edges.get(i).copied().ok_or_else(|| "index out of range".to_string()) }
    pub fn get_chain_from_index(&self, i: usize) -> Result<&[u64], String> {
        self.chains.get(i).map(|c| c.as_slice()).ok_or_else(|| "index out of range".to_string()) }
    pub fn get_stroke_from_index(&self, i: usize) -> Result<usize, String> {
        self.strokes.get(i).copied().ok_or_else(|| "index out of range".to_string()) }
    pub fn get_view_edges_size(&self) -> usize { self.view_edges.len() }
    pub fn get_chains_size(&self) -> usize { self.chains.len() }
    pub fn get_strokes_size(&self) -> usize { self.strokes.len() }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn operators_logic() {
        assert_eq!(TYPE_DESCRIPTOR.methods.len(), 14);
        let mut ops = Operators::default();
        ops.view_edges = vec![ViewEdgeRec { id: 1, length_2d: 2.0, ..Default::default() },
                              ViewEdgeRec { id: 2, length_2d: 1.0, ..Default::default() }];
        ops.select(|e| e.length_2d > 0.5);
        ops.chain().unwrap();
        assert_eq!(ops.get_chain_from_index(0).unwrap(), &[1, 2]);
        ops.create(|_| true, 1).unwrap();
        assert_eq!(ops.get_strokes_size(), 1);
        assert!(ops.get_viewedge_from_index(9).is_err());
        ops.reset(true);
        assert_eq!(ops.get_chains_size(), 0);
    }
}
