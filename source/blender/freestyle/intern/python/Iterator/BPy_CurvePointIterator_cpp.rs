//! Python binding for CurvePointIterator: iterator protocol and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Iterator/BPy_CurvePointIterator.cpp";
pub const ORIGINAL_LINES: u32 = 181;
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
    name: "CurvePointIterator", base: "Iterator", doc: "Iterator > CurvePointIterator",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__()", "__init__(brother)", "__init__(step)"],
    methods: &["__init__"], getsets: &[GetSet { name: "object", writable: false }, GetSet { name: "t", writable: false }, GetSet { name: "u", writable: false }], registered_types: &["CurvePointIterator"] };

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

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvePoint { pub point: [f64; 3], pub t: f32, pub u: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvePointIterator { pub points: Vec<CurvePoint>, pub state: IterState,
    pub step: f32 }
impl CurvePointIterator {
    pub fn init() -> Self { Self { state: IterState::new(false), ..Self::default() } }
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    /// `__init__(step)`: sample a unit segment at the given step.
    pub fn init_step(step: f32) -> Self {
        let mut points = Vec::new();
        if step > 0.0 {
            let mut t = 0.0f32;
            while t < 1.0 {
                points.push(CurvePoint { point: [t as f64, 0.0, 0.0], t, u: t });
                t += step;
            }
            points.push(CurvePoint { point: [1.0, 0.0, 0.0], t: 1.0, u: 1.0 });
        }
        Self { points, state: IterState::new(false), step }
    }
    pub fn object(&self) -> Result<&CurvePoint, String> {
        let pos = self.state.check_object(self.points.len())?;
        Ok(&self.points[pos])
    }
    pub fn t(&self) -> Result<f32, String> { Ok(self.object()?.t) }
    pub fn u(&self) -> Result<f32, String> { Ok(self.object()?.u) }
    pub fn iternext(&mut self) -> Result<&CurvePoint, String> {
        let pos = self.state.advance(self.points.len())?;
        Ok(&self.points[pos])
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn step_sampling() {
        assert_eq!(TYPE_DESCRIPTOR.base, "Iterator");
        let mut it = CurvePointIterator::init_step(0.5);
        assert_eq!(it.points.len(), 3);
        assert_eq!(it.iternext().unwrap().t, 0.0);
        assert_eq!(it.t().unwrap(), 0.0);
    }
}
