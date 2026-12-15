//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_reader_object.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_reader_object.cc";
pub const ORIGINAL_LINES: u32 = 425;
pub const STATUS: &str = "written-partial: Alembic IXform/visibility properties and constraint/modifier creation behind AbcObjectReaderProvider trait; naming, matrix, visibility and keyframing logic preserved";

pub const VISIBILITY_DEFERRED: i8 = -1;
pub const VISIBILITY_HIDDEN: i8 = 0;
pub const VISIBILITY_VISIBLE: i8 = 1;
pub const OB_HIDE_VIEWPORT: i32 = 1 << 0;
pub const OB_HIDE_RENDER: i32 = 1 << 2;
pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub fn mul_m4(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 { for row in 0..4 { out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum(); } }
    out
}
pub fn rot_x_mat(angle: f32) -> Mat4 {
    let (s, c) = angle.sin_cos();
    [[1.0,0.0,0.0,0.0],[0.0,c,s,0.0],[0.0,-s,c,0.0],[0.0,0.0,0.0,1.0]]
}
/// Linear interpolation between matrices (interp_m4_m4m4 stand-in).
pub fn blend_matrices(m0: &Mat4, m1: &Mat4, weight: f64) -> Mat4 {
    let w = weight as f32;
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = m0[col][row] * (1.0 - w) + m1[col][row] * w;
        }
    }
    out
}
#[derive(Clone, Debug)]
pub struct ImportSettings {
    pub scale: f32,
    pub is_sequence: bool,
    pub always_add_cache_reader: bool,
    pub cache_file: Option<u64>,
    pub blender_archive_version_prior_44: bool,
}
impl Default for ImportSettings {
    fn default() -> Self {
        Self { scale: 1.0, is_sequence: false, always_add_cache_reader: false,
               cache_file: None, blender_archive_version_prior_44: false }
    }
}
#[derive(Clone, Debug, Default)]
pub struct AbcReaderConstructorArgs {
    pub object_path: String,
    pub schema_name: String,
    pub parent_path: Option<String>,
    pub parent_schema_name: Option<String>,
    pub parent_has_parent: bool,
    pub settings: ImportSettings,
}
pub fn create_reader_constructor_args(
    object_path: &str,
    schema_name: &str,
    settings: ImportSettings,
) -> AbcReaderConstructorArgs {
    AbcReaderConstructorArgs {
        object_path: object_path.to_string(),
        schema_name: schema_name.to_string(),
        settings,
        ..Default::default()
    }
}
/// Split a full Alembic path into (object name, data name): the last two
/// components, or the single component twice.
pub fn split_object_data_names(full_name: &str) -> (String, String) {
    let parts: Vec<&str> = full_name.split('/').filter(|p| !p.is_empty()).collect();
    match parts.len() {
        0 => (String::new(), String::new()),
        1 => (parts[0].to_string(), parts[0].to_string()),
        n => (parts[n - 2].to_string(), parts[n - 1].to_string()),
    }
}
#[derive(Clone, Debug)]
pub struct VisibilityProperty {
    pub is_constant: bool,
    pub value: i8,
}
pub trait AbcObjectReaderProvider {
    fn xform_schema_valid(&self, object_path: &str) -> bool;
    fn xform_inherits(&self, object_path: &str) -> bool;
    fn xform_is_constant(&self, object_path: &str) -> bool;
    fn xform_matrix_at_time(&self, object_path: &str, time: f64) -> Mat4;
    fn xform_matrix_at_index(&self, object_path: &str, index: i64) -> Mat4;
    /// (floor index/time, ceil index/time) when interpolation applies.
    fn interpolation_settings(&self, object_path: &str, time: f64) -> Option<(i64, i64, f64)>;
    fn axis_swap_zup_from_yup(&self, mat: &Mat4) -> Mat4;
    /// Visibility property of an object, walking via parent paths.
    fn visibility_property(&self, object_path: &str) -> Option<VisibilityProperty>;
    fn parent_path(&self, object_path: &str) -> Option<String>;
    fn apply_object_matrix(&mut self, object_id: u64, mat: &Mat4);
    fn set_parent_inverse(&mut self, object_id: u64, mat: &Mat4);
    fn add_transform_cache_constraint(&mut self, object_id: u64, object_path: &str, cache_file: Option<u64>);
    fn add_mesh_sequence_cache_modifier(&mut self, object_id: u64, object_path: &str, cache_file: Option<u64>);
    fn create_fcurve(&mut self, rna_path: &str, sample_count: i32);
    fn set_fcurve_sample(&mut self, rna_path: &str, sample_index: i64, frame: f32, value: f32);
    fn warn(&mut self, message: &str);
}
#[derive(Clone, Debug)]
pub struct AbcObjectReader {
    pub name: String,
    pub object_name: String,
    pub data_name: String,
    pub object_id: Option<u64>,
    pub object_type: String,
    pub parent_object_type: Option<String>,
    pub iobject_path: String,
    pub schema_name: String,
    pub parent_path: Option<String>,
    pub parent_schema_name: Option<String>,
    pub parent_has_parent: bool,
    pub settings: ImportSettings,
    pub is_reading_a_file_sequence: bool,
    pub refcount: i32,
    pub inherits_xform: bool,
    pub has_visibility_keyframes: bool,
    pub parent_reader: Option<usize>,
    pub visibility_flag: i32,
}
impl AbcObjectReader {
    pub fn new<P: AbcObjectReaderProvider>(provider: &P, args: &AbcReaderConstructorArgs) -> Self {
        let (object_name, data_name) = split_object_data_names(&args.object_path);
        let mut reader = Self {
            name: args.object_path.clone(),
            object_name,
            data_name,
            object_id: None,
            object_type: String::new(),
            parent_object_type: None,
            iobject_path: args.object_path.clone(),
            schema_name: args.schema_name.clone(),
            parent_path: args.parent_path.clone(),
            parent_schema_name: args.parent_schema_name.clone(),
            parent_has_parent: args.parent_has_parent,
            settings: args.settings.clone(),
            is_reading_a_file_sequence: args.settings.is_sequence,
            refcount: 0,
            inherits_xform: false,
            has_visibility_keyframes: false,
            parent_reader: None,
            visibility_flag: 0,
        };
        reader.determine_inherits_xform(provider);
        reader
    }
    /// Path of the IXform holding this object's transform: the object
    /// itself for xforms, otherwise its parent when that is an xform
    /// below the archive top.
    pub fn xform_path(&self) -> Option<String> {
        if self.schema_name == "Xform" {
            return Some(self.iobject_path.clone());
        }
        if self.parent_has_parent && self.parent_schema_name.as_deref() == Some("Xform") {
            return self.parent_path.clone();
        }
        None
    }
    pub fn determine_inherits_xform<P: AbcObjectReaderProvider>(&mut self, provider: &P) {
        self.inherits_xform = false;
        let Some(xform) = self.xform_path() else { return };
        if !provider.xform_schema_valid(&xform) {
            return;
        }
        self.inherits_xform = provider.xform_inherits(&xform);
        // A parent that is the archive top counts as no parent.
        let parent_is_top = match &self.parent_path {
            None => true,
            Some(_) => !self.parent_has_parent && self.schema_name == "Xform",
        };
        if parent_is_top {
            self.inherits_xform = false;
        }
    }
    pub fn iobject(&self) -> &str { &self.iobject_path }
    pub fn object(&self) -> Option<u64> { self.object_id }
    pub fn set_object(&mut self, object_id: u64) { self.object_id = Some(object_id); }
    pub fn refcount(&self) -> i32 { self.refcount }
    pub fn incref(&mut self) { self.refcount += 1; }
    pub fn decref(&mut self) {
        self.refcount -= 1;
        assert!(self.refcount >= 0);
    }
    /// Default geometry read does nothing; topology never changes.
    pub fn topology_changed(&self) -> bool { false }
    pub fn get_matrix<P: AbcObjectReaderProvider>(&self, provider: &P, xform_path: &str, time: f64) -> Mat4 {
        match provider.interpolation_settings(xform_path, time) {
            None => provider.xform_matrix_at_time(xform_path, time),
            Some((index, ceil_index, weight)) => {
                let m0 = provider.xform_matrix_at_index(xform_path, index);
                let m1 = provider.xform_matrix_at_index(xform_path, ceil_index);
                blend_matrices(&m0, &m1, weight)
            }
        }
    }
    /// Returns (local matrix, is_constant).
    pub fn read_matrix<P: AbcObjectReaderProvider>(
        &self,
        provider: &P,
        time: f64,
        scale: f32,
    ) -> (Mat4, bool) {
        let Some(xform) = self.xform_path() else {
            return (MAT4_IDENTITY, true);
        };
        if !provider.xform_schema_valid(&xform) {
            return (MAT4_IDENTITY, true);
        }
        let matrix = self.get_matrix(provider, &xform, time);
        let mut mat = provider.axis_swap_zup_from_yup(&matrix);
        if self.object_type == "CAMERA" {
            mat = mul_m4(&mat, &rot_x_mat(std::f32::consts::FRAC_PI_2));
        }
        if !self.inherits_xform {
            let mut scale_mat = MAT4_IDENTITY;
            scale_mat[0][0] = scale;
            scale_mat[1][1] = scale;
            scale_mat[2][2] = scale;
            mat = mul_m4(&scale_mat, &mat);
        }
        (mat, provider.xform_is_constant(&xform))
    }
    pub fn setup_object_transform<P: AbcObjectReaderProvider>(&mut self, provider: &mut P, time: f64) {
        let Some(object_id) = self.object_id else { return };
        if self.parent_object_type.as_deref() == Some("CAMERA") {
            provider.set_parent_inverse(object_id, &rot_x_mat(-std::f32::consts::FRAC_PI_2));
        }
        let (mat, is_constant) = self.read_matrix(provider, time, self.settings.scale);
        provider.apply_object_matrix(object_id, &mat);
        if !is_constant || self.settings.always_add_cache_reader {
            provider.add_transform_cache_constraint(
                object_id,
                &self.iobject_path.clone(),
                self.settings.cache_file,
            );
        }
    }
    pub fn add_cache_modifier<P: AbcObjectReaderProvider>(&mut self, provider: &mut P) {
        if let Some(object_id) = self.object_id {
            provider.add_mesh_sequence_cache_modifier(
                object_id,
                &self.iobject_path.clone(),
                self.settings.cache_file,
            );
        }
    }
    /// Walk up parents resolving deferred visibility. Returns the first
    /// non-deferred value, or `None` when animated (handled by keyframes).
    fn resolve_visibility<P: AbcObjectReaderProvider>(
        &self,
        provider: &P,
    ) -> Option<i8> {
        let mut path = Some(self.iobject_path.clone());
        let mut vis = VISIBILITY_DEFERRED;
        while let Some(current) = path {
            if let Some(prop) = provider.visibility_property(&current) {
                if !prop.is_constant {
                    return None;
                }
                vis = prop.value;
                if vis != VISIBILITY_DEFERRED {
                    break;
                }
            }
            path = provider.parent_path(&current);
        }
        Some(vis)
    }
    pub fn read_visibility<P: AbcObjectReaderProvider>(&mut self, provider: &P) {
        if let Some(vis) = self.resolve_visibility(provider) {
            if vis == VISIBILITY_HIDDEN {
                self.visibility_flag |= OB_HIDE_RENDER | OB_HIDE_VIEWPORT;
            }
        }
    }
    /// True when an animated visibility property exists on this object or
    /// an ancestor (before any constant non-deferred value).
    pub fn check_visibility_keyframes<P: AbcObjectReaderProvider>(&mut self, provider: &P) -> bool {
        let mut path = Some(self.iobject_path.clone());
        while let Some(current) = path {
            if let Some(prop) = provider.visibility_property(&current) {
                if !prop.is_constant {
                    self.has_visibility_keyframes = true;
                    return true;
                }
                if prop.value != VISIBILITY_DEFERRED {
                    break;
                }
            }
            path = provider.parent_path(&current);
        }
        false
    }
}
/// Keyframes hide_viewport/hide_render from animated visibility.
#[derive(Clone, Debug)]
pub struct VisibilityFCurveCreationHelper {
    pub vis_object_path: String,
}
impl VisibilityFCurveCreationHelper {
    pub fn create_fcurves<P: AbcObjectReaderProvider>(&mut self, provider: &mut P, sample_count: i32) {
        provider.create_fcurve("hide_viewport", sample_count);
        provider.create_fcurve("hide_render", sample_count);
    }
    pub fn set_fcurves_sample<P: AbcObjectReaderProvider>(
        &mut self,
        provider: &mut P,
        sample_index: i64,
        frame: f32,
        visibility_at: &dyn Fn(&str) -> Option<i8>,
    ) {
        let mut vis = visibility_at(&self.vis_object_path).unwrap_or(VISIBILITY_DEFERRED);
        if vis == VISIBILITY_DEFERRED {
            let mut path = provider.parent_path(&self.vis_object_path);
            while let Some(current) = path {
                if let Some(value) = visibility_at(&current) {
                    vis = value;
                    if vis != VISIBILITY_DEFERRED {
                        break;
                    }
                }
                path = provider.parent_path(&current);
            }
        }
        let hidden = if vis == VISIBILITY_HIDDEN { 1.0 } else { 0.0 };
        provider.set_fcurve_sample("hide_viewport", sample_index, frame, hidden);
        provider.set_fcurve_sample("hide_render", sample_index, frame, hidden);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    #[derive(Default)]
    struct Fake {
        visibility: BTreeMap<String, VisibilityProperty>,
        parents: BTreeMap<String, String>,
        constant: bool,
        constraints: u32,
        samples: Vec<(String, f32)>,
    }
    impl AbcObjectReaderProvider for Fake {
        fn xform_schema_valid(&self, _p: &str) -> bool { true }
        fn xform_inherits(&self, _p: &str) -> bool { true }
        fn xform_is_constant(&self, _p: &str) -> bool { self.constant }
        fn xform_matrix_at_time(&self, _p: &str, _t: f64) -> Mat4 { MAT4_IDENTITY }
        fn xform_matrix_at_index(&self, _p: &str, index: i64) -> Mat4 {
            let mut mat = MAT4_IDENTITY;
            mat[3][0] = index as f32;
            mat
        }
        fn interpolation_settings(&self, _p: &str, _t: f64) -> Option<(i64, i64, f64)> {
            Some((0, 2, 0.5))
        }
        fn axis_swap_zup_from_yup(&self, mat: &Mat4) -> Mat4 { *mat }
        fn visibility_property(&self, path: &str) -> Option<VisibilityProperty> {
            self.visibility.get(path).cloned()
        }
        fn parent_path(&self, path: &str) -> Option<String> {
            self.parents.get(path).cloned()
        }
        fn apply_object_matrix(&mut self, _id: u64, _m: &Mat4) {}
        fn set_parent_inverse(&mut self, _id: u64, _m: &Mat4) {}
        fn add_transform_cache_constraint(&mut self, _id: u64, _p: &str, _c: Option<u64>) {
            self.constraints += 1;
        }
        fn add_mesh_sequence_cache_modifier(&mut self, _id: u64, _p: &str, _c: Option<u64>) {}
        fn create_fcurve(&mut self, _r: &str, _n: i32) {}
        fn set_fcurve_sample(&mut self, r: &str, _i: i64, _f: f32, v: f32) {
            self.samples.push((r.to_string(), v));
        }
        fn warn(&mut self, _m: &str) {}
    }
    fn args() -> AbcReaderConstructorArgs {
        AbcReaderConstructorArgs {
            object_path: "/Cube/CubeMesh".into(),
            schema_name: "PolyMesh".into(),
            parent_path: Some("/Cube".into()),
            parent_schema_name: Some("Xform".into()),
            parent_has_parent: true,
            settings: ImportSettings::default(),
        }
    }
    #[test]
    fn naming_and_inherits() {
        assert_eq!(split_object_data_names("/Cube/CubeMesh"), ("Cube".into(), "CubeMesh".into()));
        assert_eq!(split_object_data_names("/Cube"), ("Cube".into(), "Cube".into()));
        let provider = Fake::default();
        let reader = AbcObjectReader::new(&provider, &args());
        assert_eq!(reader.object_name, "Cube");
        assert_eq!(reader.data_name, "CubeMesh");
        assert_eq!(reader.xform_path().as_deref(), Some("/Cube"));
        assert!(reader.inherits_xform);
        assert_eq!(reader.refcount(), 0);
    }
    #[test]
    fn matrix_blend_and_constraint() {
        let mut provider = Fake::default();
        let mut reader = AbcObjectReader::new(&provider, &args());
        reader.set_object(1);
        let (mat, is_constant) = reader.read_matrix(&provider, 0.5, 2.0);
        // Interpolated translation x = 1; inherits, so no root scaling.
        assert_eq!(mat[3][0], 1.0);
        assert!(!is_constant);
        reader.setup_object_transform(&mut provider, 0.5);
        assert_eq!(provider.constraints, 1);
        provider.constant = true;
        reader.setup_object_transform(&mut provider, 0.5);
        assert_eq!(provider.constraints, 1);
    }
    #[test]
    fn visibility_resolution() {
        let mut provider = Fake::default();
        provider.visibility.insert(
            "/Cube/CubeMesh".into(),
            VisibilityProperty { is_constant: true, value: VISIBILITY_DEFERRED },
        );
        provider.visibility.insert(
            "/Cube".into(),
            VisibilityProperty { is_constant: true, value: VISIBILITY_HIDDEN },
        );
        provider.parents.insert("/Cube/CubeMesh".into(), "/Cube".into());
        let mut reader = AbcObjectReader::new(&provider, &args());
        reader.read_visibility(&provider);
        assert_eq!(reader.visibility_flag, OB_HIDE_RENDER | OB_HIDE_VIEWPORT);
        assert!(!reader.check_visibility_keyframes(&provider));
        provider.visibility.insert(
            "/Cube".into(),
            VisibilityProperty { is_constant: false, value: VISIBILITY_VISIBLE },
        );
        assert!(reader.check_visibility_keyframes(&provider));
        assert!(reader.has_visibility_keyframes);
    }
}
