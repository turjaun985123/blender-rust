//! Rust port of `intern/cycles/hydra/util.h`: typed data-source access
//! helpers (value at shutter 0, shutter sampling) and primvar read/apply
//! declarations shared by the geometry prims.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/util.h";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written-partial: HdDataSource/VtValue/HdPrimvarsSchema types are stand-ins";

use std::collections::HashMap;

/// Sampled value source stand-in: (time, value) samples.
#[derive(Clone, Debug, PartialEq)]
pub struct Sampled<T> { pub samples: Vec<(f32, T)> }
impl<T: Clone> Sampled<T> {
    pub fn constant(value: T) -> Self { Self { samples: vec![(0.0, value)] } }
    /// Value at a shutter offset: nearest sample at or before the time,
    /// else the first sample.
    pub fn value_at(&self, time: f32) -> Option<T> {
        let mut best: Option<&(f32, T)> = None;
        for s in &self.samples {
            if s.0 <= time && best.map(|b| s.0 >= b.0).unwrap_or(true) {
                best = Some(s);
            }
        }
        best.or_else(|| self.samples.first()).map(|s| s.1.clone())
    }
    pub fn contributing_times(&self, open: f32, close: f32) -> Vec<f32> {
        self.samples.iter().map(|s| s.0)
            .filter(|t| *t >= open && *t <= close).collect()
    }
}

/// Container of named sampled values (one value type per container here).
pub type Container<T> = HashMap<String, Sampled<T>>;

/// Typed child source, or None when missing (type mismatch is modelled by
/// the caller choosing a differently-typed container).
pub fn get_typed_data_source<'a, T>(container: Option<&'a Container<T>>, name: &str)
                                    -> Option<&'a Sampled<T>> {
    container?.get(name)
}
/// Typed value at shutter offset 0, or the fallback.
pub fn get_typed_value<T: Clone>(container: Option<&Container<T>>, name: &str,
                                 fallback: T) -> T {
    match get_typed_data_source(container, name) {
        Some(ds) => ds.value_at(0.0).unwrap_or(fallback),
        None => fallback,
    }
}

/// Time-sample array result, capacity-bounded like the original.
#[derive(Clone, Debug, PartialEq)]
pub struct TimeSamples<T> { pub times: Vec<f32>, pub values: Vec<T> }

/// Sample over the shutter interval; no contributing samples collapses to
/// a single sample at time 0, a missing source to zero samples.
pub fn sample_typed<T: Clone>(ds: Option<&Sampled<T>>, shutter_open: f32,
                              shutter_close: f32, capacity: usize) -> TimeSamples<T> {
    let Some(ds) = ds else {
        return TimeSamples { times: Vec::new(), values: Vec::new() };
    };
    let times = ds.contributing_times(shutter_open, shutter_close);
    if times.is_empty() {
        return match ds.value_at(0.0) {
            Some(v) => TimeSamples { times: vec![0.0], values: vec![v] },
            None => TimeSamples { times: Vec::new(), values: Vec::new() },
        };
    }
    let times: Vec<f32> = times.into_iter().take(capacity).collect();
    let values = times.iter().filter_map(|t| ds.value_at(*t)).collect();
    TimeSamples { times, values }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Constant, Uniform, Varying, Vertex, FaceVarying, Instance, Count }
impl Interpolation {
    pub fn from_token(token: &str) -> Self {
        match token {
            "constant" => Self::Constant, "uniform" => Self::Uniform,
            "varying" => Self::Varying, "vertex" => Self::Vertex,
            "faceVarying" => Self::FaceVarying, "instance" => Self::Instance,
            _ => Self::Count,
        }
    }
    pub fn token(&self) -> &'static str {
        match self {
            Self::Constant => "constant", Self::Uniform => "uniform",
            Self::Varying => "varying", Self::Vertex => "vertex",
            Self::FaceVarying => "faceVarying", Self::Instance => "instance",
            Self::Count => "",
        }
    }
}

/// Primvar schema stand-in.
#[derive(Clone, Debug, PartialEq)]
pub struct PrimvarEntry {
    pub value: Option<String>, // payload descriptor; None = empty value
    pub interpolation: Option<String>,
    pub role: Option<String>,
}
pub type PrimvarsSchema = HashMap<String, PrimvarEntry>;

pub fn read_primvar(primvars: Option<&PrimvarsSchema>, name: &str) -> Option<String> {
    primvars?.get(name)?.value.clone()
}
pub fn read_primvar_interpolation(primvars: Option<&PrimvarsSchema>, name: &str)
                                  -> Interpolation {
    match primvars.and_then(|p| p.get(name)).and_then(|e| e.interpolation.as_deref()) {
        Some(token) => Interpolation::from_token(token),
        None => Interpolation::Count,
    }
}
pub fn read_primvar_role(primvars: Option<&PrimvarsSchema>, name: &str) -> String {
    primvars.and_then(|p| p.get(name)).and_then(|e| e.role.clone())
        .unwrap_or_default()
}
pub fn primvar_names_at_interpolation(primvars: Option<&PrimvarsSchema>,
                                      interpolation: Interpolation) -> Vec<String> {
    let Some(primvars) = primvars else { return Vec::new() };
    let mut names: Vec<String> = primvars.keys()
        .filter(|n| read_primvar_interpolation(Some(primvars), n) == interpolation)
        .cloned().collect();
    names.sort();
    names
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_value_and_sampling() {
        let mut c: Container<f32> = HashMap::new();
        c.insert("exposure".into(),
                 Sampled { samples: vec![(0.0, 1.0), (0.5, 2.0), (1.0, 3.0)] });
        assert_eq!(get_typed_value(Some(&c), "exposure", 0.0), 1.0);
        assert_eq!(get_typed_value(Some(&c), "missing", 9.0), 9.0);
        assert_eq!(get_typed_value::<f32>(None, "exposure", 9.0), 9.0);
        let ds = get_typed_data_source(Some(&c), "exposure");
        let s = sample_typed(ds, 0.0, 1.0, 4);
        assert_eq!(s.values, [1.0, 2.0, 3.0]);
        let s = sample_typed(ds, 2.0, 3.0, 4); // outside: collapse to t=0
        assert_eq!(s.times, [0.0]);
        assert!(sample_typed::<f32>(None, 0.0, 1.0, 4).times.is_empty());
    }
    #[test]
    fn primvar_reads() {
        let mut p: PrimvarsSchema = HashMap::new();
        p.insert("st".into(), PrimvarEntry { value: Some("uvs".into()),
            interpolation: Some("faceVarying".into()),
            role: Some("textureCoordinate".into()) });
        p.insert("Cd".into(), PrimvarEntry { value: Some("cols".into()),
            interpolation: Some("vertex".into()), role: None });
        assert_eq!(read_primvar(Some(&p), "st").as_deref(), Some("uvs"));
        assert_eq!(read_primvar_interpolation(Some(&p), "Cd"), Interpolation::Vertex);
        assert_eq!(read_primvar_interpolation(None, "Cd"), Interpolation::Count);
        assert_eq!(read_primvar_role(Some(&p), "st"), "textureCoordinate");
        assert_eq!(primvar_names_at_interpolation(Some(&p), Interpolation::Vertex),
                   ["Cd"]);
    }
}
