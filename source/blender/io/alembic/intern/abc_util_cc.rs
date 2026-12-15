//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_util.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_util.cc";
pub const ORIGINAL_LINES: u32 = 215;
pub const STATUS: &str = "written-partial: Alembic compound property traversal behind AbcUtilProvider trait; name sanitizing, interpolation settings and reader dispatch preserved";

pub const ABC_CURVE_RESOLUTION_U_PROPNAME: &str = "blender:resolution";
pub const ABC_NURBS_CYCLIC_U_PROPNAME: &str = "cyclic_u";
pub const ABC_NURBS_CYCLIC_V_PROPNAME: &str = "cyclic_v";
pub const ABC_NURBS_ENDPOINT_U_PROPNAME: &str = "endpoint_u";
pub const ABC_NURBS_ENDPOINT_V_PROPNAME: &str = "endpoint_v";
pub const ABC_ACTIVE_COLOR_ATTRIBUTE_PROPNAME: &str = "blender:active_color_attribute";
pub const ABC_DEFAULT_COLOR_ATTRIBUTE_PROPNAME: &str = "blender:default_color_attribute";
pub const PROP_NAME_ORIGINAL_COORDINATES: &str = "Pref";
pub const SAMPLE_TIME_EPSILON: f64 = 0.0001;
pub fn is_reserved_attribute_name(name: &str) -> bool {
    name == PROP_NAME_ORIGINAL_COORDINATES
}
/// Replace characters Alembic names cannot contain.
pub fn get_valid_abc_name(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            ' ' | '.' | ':' | '/' => '_',
            other => other,
        })
        .collect()
}
pub fn convert_matrix_datatype(mat: &[[f32; 4]; 4]) -> [[f64; 4]; 4] {
    let mut out = [[0.0f64; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = mat[i][j] as f64;
        }
    }
    out
}
pub fn convert_matrix_datatype_f32(xform: &[[f64; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = [[0.0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = xform[i][j] as f32;
        }
    }
    out
}
/// Split on `delim`, dropping empty tokens.
pub fn split(s: &str, delim: char, tokens: &mut Vec<String>) {
    tokens.clear();
    tokens.extend(
        s.split(delim)
            .filter(|item| !item.is_empty())
            .map(|item| item.to_string()),
    );
}
pub fn begins_with<T: PartialEq>(input: &[T], match_: &[T]) -> bool {
    input.len() >= match_.len() && input[..match_.len()] == *match_
}
#[derive(Clone, Debug)]
pub struct PropertyHeader {
    pub name: String,
    pub is_compound: bool,
    pub is_array: bool,
    pub is_v3f_array: bool,
}
pub trait AbcUtilProvider {
    fn compound_valid(&self, compound: &str) -> bool;
    fn property_headers(&self, compound: &str) -> Vec<PropertyHeader>;
    fn velocity_values(&self, compound: &str, name: &str, selector_time: f64) -> Option<Vec<[f32; 3]>>;
}
pub fn has_property<P: AbcUtilProvider>(provider: &P, compound: &str, name: &str) -> bool {
    if !provider.compound_valid(compound) {
        return false;
    }
    provider.property_headers(compound).iter().any(|h| h.name == name)
}
/// Search top-level and one level of compound properties for a V3f
/// array property named `name`.
pub fn get_velocity_prop<P: AbcUtilProvider>(
    provider: &P,
    schema_compound: &str,
    selector_time: f64,
    name: &str,
) -> Option<Vec<[f32; 3]>> {
    for header in provider.property_headers(schema_compound) {
        if header.is_compound {
            let sub = format!("{schema_compound}/{}", header.name);
            if has_property(provider, &sub, name) {
                let matches = provider
                    .property_headers(&sub)
                    .iter()
                    .any(|h| h.name == name && h.is_v3f_array);
                if !matches {
                    continue;
                }
                if let Some(values) = provider.velocity_values(&sub, name, selector_time) {
                    return Some(values);
                }
            }
        } else if header.is_array && header.name == name && header.is_v3f_array {
            return provider.velocity_values(schema_compound, name, selector_time);
        }
    }
    None
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SampleInterpolationSettings {
    pub index: i64,
    pub ceil_index: i64,
    pub weight: f64,
}
/// Time sampling lookup (stand-in Alembic TimeSampling).
pub trait TimeSampling {
    fn floor_index(&self, time: f64, samples_number: usize) -> (i64, f64);
    fn ceil_index(&self, time: f64, samples_number: usize) -> (i64, f64);
}
pub fn get_sample_interpolation_settings<T: TimeSampling>(
    requested_time: f64,
    time_sampling: &T,
    samples_number: usize,
) -> Option<SampleInterpolationSettings> {
    let samples_number = samples_number.max(1);
    let (i0, t0) = time_sampling.floor_index(requested_time, samples_number);
    if samples_number == 1 || (requested_time - t0).abs() < SAMPLE_TIME_EPSILON {
        return None;
    }
    let (i1, t1) = time_sampling.ceil_index(requested_time, samples_number);
    if i0 == i1 {
        return None;
    }
    let bias = (requested_time - t0) / (t1 - t0);
    if (1.0 - bias).abs() < SAMPLE_TIME_EPSILON {
        return None;
    }
    Some(SampleInterpolationSettings { index: i0, ceil_index: i1, weight: bias })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReaderKind {
    Empty,
    Mesh,
    SubD,
    Camera,
    Points,
    Curves,
}
/// Reader dispatch by schema. NuPatch reading is disabled upstream
/// (USE_NURBS undefined); material/light/face-set objects are skipped.
pub fn create_reader_kind(schema_name: &str) -> Option<ReaderKind> {
    match schema_name {
        "Xform" => Some(ReaderKind::Empty),
        "PolyMesh" => Some(ReaderKind::Mesh),
        "SubD" => Some(ReaderKind::SubD),
        "NuPatch" => None,
        "Camera" => Some(ReaderKind::Camera),
        "Points" => Some(ReaderKind::Points),
        "Material" | "Light" | "FaceSet" => None,
        "Curves" => Some(ReaderKind::Curves),
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    struct UniformSampling;
    impl TimeSampling for UniformSampling {
        fn floor_index(&self, time: f64, _n: usize) -> (i64, f64) {
            let i = time.floor() as i64;
            (i, i as f64)
        }
        fn ceil_index(&self, time: f64, _n: usize) -> (i64, f64) {
            let i = time.ceil() as i64;
            (i, i as f64)
        }
    }
    #[test]
    fn names_and_split() {
        assert!(is_reserved_attribute_name("Pref"));
        assert!(!is_reserved_attribute_name("P"));
        assert_eq!(get_valid_abc_name("a b.c:d/e"), "a_b_c_d_e");
        let mut tokens = Vec::new();
        split("/root//Cube/", '/', &mut tokens);
        assert_eq!(tokens, vec!["root".to_string(), "Cube".into()]);
        assert!(begins_with(b"blender:uv", b"blender:"));
    }
    #[test]
    fn interpolation_settings() {
        let sampling = UniformSampling;
        assert!(get_sample_interpolation_settings(1.0, &sampling, 4).is_none());
        assert!(get_sample_interpolation_settings(1.5, &sampling, 1).is_none());
        let settings = get_sample_interpolation_settings(1.25, &sampling, 4).unwrap();
        assert_eq!(settings.index, 1);
        assert_eq!(settings.ceil_index, 2);
        assert!((settings.weight - 0.25).abs() < 1e-9);
    }
    #[test]
    fn reader_dispatch() {
        assert_eq!(create_reader_kind("PolyMesh"), Some(ReaderKind::Mesh));
        assert_eq!(create_reader_kind("NuPatch"), None);
        assert_eq!(create_reader_kind("FaceSet"), None);
        assert_eq!(create_reader_kind("Bogus"), None);
    }
    #[test]
    fn matrix_round_trip() {
        let mat = [[1.0f32,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[1.0,2.0,3.0,1.0]];
        assert_eq!(convert_matrix_datatype_f32(&convert_matrix_datatype(&mat)), mat);
    }
}
