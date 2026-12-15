//! Python binding for Stroke: type descriptor, constructors, methods and getsets over stand-ins.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface1D/BPy_Stroke.cpp";
pub const ORIGINAL_LINES: u32 = 612;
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
    name: "Stroke", base: "Interface1D", doc: "Interface1D > Stroke",
    flags: PY_TPFLAGS_BASETYPE, init_overloads: &["__init__()", "__init__(brother)"],
    methods: &["compute_sampling", "resample", "remove_all_vertices", "remove_vertex", "insert_vertex", "update_length", "stroke_vertices_begin", "stroke_vertices_end", "__reversed__", "stroke_vertices_size", "__init__"], getsets: &[GetSet { name: "medium_type", writable: true }, GetSet { name: "texture_id", writable: true }, GetSet { name: "tips", writable: true }, GetSet { name: "length_2d", writable: true }, GetSet { name: "id", writable: true }], registered_types: &["Stroke"] };

/// EdgeNature bit flags (Nature namespace upstream).
pub mod nature { pub const NO_FEATURE: u16 = 0; pub const SILHOUETTE: u16 = 1 << 0;
    pub const BORDER: u16 = 1 << 1; pub const CREASE: u16 = 1 << 2; pub const RIDGE: u16 = 1 << 3;
    pub const VALLEY: u16 = 1 << 4; pub const SUGGESTIVE_CONTOUR: u16 = 1 << 5;
    pub const MATERIAL_BOUNDARY: u16 = 1 << 6; pub const EDGE_MARK: u16 = 1 << 7; }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Id { pub first: u32, pub second: u32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SVertex { pub id: Id, pub point: [f64; 3], pub nature: u16 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewShape { pub id: Id, pub name: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FrsMaterial { pub name: String, pub diffuse: [f32; 3] }
/// Setter type check mirroring upstream `value must be a ...` errors.
pub fn check_type(value_type: &str, expected: &str) -> Result<(), String> {
    if value_type == expected { Ok(()) }
    else { Err(format!("value must be a {expected}")) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MediumType { #[default] Dry, Humid, Opaque }
impl MediumType {
    pub fn name(self) -> &'static str {
        match self { Self::Dry => "DRY_MEDIUM", Self::Humid => "HUMID_MEDIUM",
                     Self::Opaque => "OPAQUE_MEDIUM" }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StrokeVertex { pub point: [f64; 3], pub curvilinear_abscissa: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stroke { pub vertices: Vec<StrokeVertex>, pub medium_type: MediumType,
    pub texture_id: u32, pub tips: bool, pub length_2d: f32, pub id: Id }
impl Stroke {
    pub fn init() -> Self { Self::default() }
    pub fn init_brother(brother: &Self) -> Self { brother.clone() }
    pub fn sq_length(&self) -> usize { self.vertices.len() }
    pub fn sq_item(&self, key: isize) -> Result<&StrokeVertex, String> {
        let len = self.vertices.len() as isize;
        let key = if key < 0 { key + len } else { key };
        if key < 0 || key >= len {
            return Err(format!("Stroke[index]: index {key} out of range"));
        }
        Ok(&self.vertices[key as usize])
    }
    /// `compute_sampling(n)`: spacing to reach n vertices; if n is below
    /// the current count the current sampling is returned upstream.
    pub fn compute_sampling(&self, n: i32) -> f32 {
        if n <= self.vertices.len() as i32 || n <= 1 { return self.length_2d; }
        self.length_2d / (n - 1) as f32
    }
    /// `resample(n)`: rebuild with n evenly spaced vertices.
    pub fn resample_count(&mut self, n: i32) -> Result<(), String> {
        if n < 2 || self.vertices.len() < 2 {
            return Err("Stroke resampling (by vertex count) failed".to_string());
        }
        self.resample_to(n as usize)
    }
    /// `resample(sampling)`: rebuild at the given spacing.
    pub fn resample_interval(&mut self, sampling: f32) -> Result<(), String> {
        if sampling <= 0.0 || self.vertices.len() < 2 {
            return Err("Stroke resampling (by vertex interval) failed".to_string());
        }
        let n = ((self.length_2d / sampling) as usize).max(2);
        self.resample_to(n)
    }
    fn resample_to(&mut self, n: usize) -> Result<(), String> {
        let src = self.vertices.clone();
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let pos = t * (src.len() - 1) as f32;
            let lo = pos.floor() as usize;
            let hi = (lo + 1).min(src.len() - 1);
            let f = (pos - lo as f32) as f64;
            let mut p = [0.0; 3];
            for k in 0..3 { p[k] = src[lo].point[k] + (src[hi].point[k] - src[lo].point[k]) * f; }
            out.push(StrokeVertex { point: p, curvilinear_abscissa: t * self.length_2d });
        }
        self.vertices = out; Ok(())
    }
    pub fn insert_vertex(&mut self, vertex: StrokeVertex, next_index: usize) {
        let at = next_index.min(self.vertices.len());
        self.vertices.insert(at, vertex);
    }
    pub fn remove_vertex(&mut self, index: usize) -> Result<(), String> {
        if index >= self.vertices.len() { return Err("invalid argument".to_string()); }
        self.vertices.remove(index); Ok(())
    }
    pub fn remove_all_vertices(&mut self) { self.vertices.clear(); }
    /// `update_length()`: recompute 2D length from vertex points.
    pub fn update_length(&mut self) {
        let mut total = 0.0f64;
        for w in self.vertices.windows(2) {
            let dx = w[1].point[0] - w[0].point[0];
            let dy = w[1].point[1] - w[0].point[1];
            total += (dx * dx + dy * dy).sqrt();
        }
        self.length_2d = total as f32;
    }
    /// `stroke_vertices_begin(t=0.0)`: first index at/after parameter t.
    pub fn stroke_vertices_begin(&self, t: f32) -> usize {
        if self.length_2d <= 0.0 { return 0; }
        self.vertices.iter()
            .position(|v| v.curvilinear_abscissa / self.length_2d >= t)
            .unwrap_or(self.vertices.len())
    }
    pub fn stroke_vertices_end(&self) -> usize { self.vertices.len() }
    pub fn reversed(&self) -> Vec<StrokeVertex> {
        self.vertices.iter().rev().cloned().collect()
    }
    pub fn stroke_vertices_size(&self) -> usize { self.vertices.len() }
    pub fn set_medium_type(&mut self, t: &str, v: MediumType) -> Result<(), String> {
        if t != "MediumType" { return Err("value must be a MediumType".to_string()); }
        self.medium_type = v; Ok(())
    }
    pub fn set_tips(&mut self, t: &str, v: bool) -> Result<(), String> {
        if t != "bool" { return Err("value must be a boolean".to_string()); }
        self.tips = v; Ok(())
    }
    pub fn set_id(&mut self, t: &str, v: Id) -> Result<(), String> {
        if t != "Id" { return Err("value must be an Id".to_string()); }
        self.id = v; Ok(())
    }
}
#[cfg(test)]
mod tests { use super::*;
    fn stroke() -> Stroke {
        let mut s = Stroke::init();
        s.vertices = (0..3).map(|i| StrokeVertex {
            point: [i as f64 * 5.0, 0.0, 0.0], curvilinear_abscissa: i as f32 * 5.0 }).collect();
        s.update_length(); s
    }
    #[test] fn length_sampling_resample() {
        assert_eq!(TYPE_DESCRIPTOR.methods.len(), 10);
        let mut s = stroke();
        assert_eq!(s.length_2d, 10.0);
        assert_eq!(s.sq_item(-1).unwrap().point[0], 10.0);
        assert!(s.sq_item(3).is_err());
        assert_eq!(s.compute_sampling(11), 1.0);
        s.resample_count(5).unwrap();
        assert_eq!(s.stroke_vertices_size(), 5);
        assert_eq!(s.reversed()[0].point[0], 10.0);
        assert!(s.resample_interval(0.0).is_err());
        s.remove_all_vertices();
        assert_eq!(s.stroke_vertices_size(), 0);
    }
}
