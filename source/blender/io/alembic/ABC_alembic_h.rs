//! Rust mirror of upstream Blender `source/blender/io/alembic/ABC_alembic.h`.
//!
//! The original is the public Alembic C++ API header (`namespace blender`):
//! forward-declared DNA/cache types, the export/import/read parameter
//! structs, and the `ABC_*` entry points implemented in
//! `intern/alembic_capi.cc` and `exporter/abc_export_capi.cc` on top of the
//! external Alembic library. Here the parameter structs are real data with
//! the original field order, the opaque types are stand-ins, and the entry
//! points form the [`AlembicBackend`] trait a real Alembic binding would
//! implement; no Alembic library is linked.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/ABC_alembic.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 156;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: external Alembic library not linked (ABC_* entry points are a backend trait over stand-in types); DNA/cache types (Main, Scene, Object, Mesh, bContext, CacheFileLayer, CacheObjectPath, GeometrySet) are opaque stand-ins";

/// `MAX_ID_NAME` from DNA_ID.h; the export `collection` field is
/// `char[MAX_ID_NAME - 2]` in the original.
pub const MAX_ID_NAME: usize = 258;

/// Capacity (including NUL) of `AlembicExportParams::collection`.
pub const COLLECTION_NAME_CAPACITY: usize = MAX_ID_NAME - 2;

/* Opaque stand-ins for the forward-declared types. Each carries only an
 * identity so callers can thread values through the API shape. */

macro_rules! opaque {
    ($name:ident, $doc:expr) => {
        #[doc = $doc]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name {
            pub id: u64,
        }
    };
}

opaque!(CacheArchiveHandle, "Handle to an opened Alembic archive (ABC_create_handle / ABC_free_handle).");
opaque!(CacheFileLayer, "One layer of a cache file (DNA stand-in).");
opaque!(CacheObjectPath, "Object path entry inside a cache file (DNA stand-in).");
opaque!(CacheReader, "Reader bound to one object path in an archive.");
opaque!(Main, "Blender main database (DNA stand-in).");
opaque!(Mesh, "Mesh datablock (DNA stand-in).");
opaque!(Object, "Object datablock (DNA stand-in).");
opaque!(Scene, "Scene datablock (DNA stand-in).");
opaque!(BContext, "`bContext`: Blender operator context (stand-in).");
opaque!(GeometrySet, "`bke::GeometrySet` (stand-in).");

/// `eEvaluationMode` from DEG_depsgraph.hh, referenced by the export params.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum EvaluationMode {
    /// `DAG_EVAL_VIEWPORT`: evaluate for the OpenGL viewport.
    #[default]
    Viewport = 0,
    /// `DAG_EVAL_RENDER`: evaluate for render purposes.
    Render = 1,
}

/// `AlembicExportParams`: every field of the original, in original order.
/// The C struct leaves fields uninitialized except `collection = ""`;
/// `Default` here is the zero value (empty collection), callers fill the
/// rest as the original callers do.
#[derive(Debug, Clone, PartialEq)]
pub struct AlembicExportParams {
    pub frame_start: f64,
    pub frame_end: f64,
    pub frame_samples_xform: u32,
    pub frame_samples_shape: u32,
    pub shutter_open: f64,
    pub shutter_close: f64,
    pub selected_only: bool,
    pub uvs: bool,
    pub normals: bool,
    pub vcolors: bool,
    pub orcos: bool,
    pub apply_subdiv: bool,
    pub curves_as_mesh: bool,
    pub flatten_hierarchy: bool,
    pub face_sets: bool,
    pub use_subdiv_schema: bool,
    pub packuv: bool,
    pub triangulate: bool,
    pub export_hair: bool,
    pub export_particles: bool,
    pub export_custom_properties: bool,
    pub use_instancing: bool,
    pub evaluation_mode: EvaluationMode,
    /// See `MOD_TRIANGULATE_QUAD_*` in DNA_modifier_types.h.
    pub quad_method: i32,
    /// See `MOD_TRIANGULATE_NGON_*` in DNA_modifier_types.h.
    pub ngon_method: i32,
    pub global_scale: f32,
    /// Name of the collection to export; empty = whole scene. Stored as a
    /// String but bounded by [`COLLECTION_NAME_CAPACITY`] like the
    /// original fixed char buffer (see [`Self::set_collection`]).
    pub collection: String,
}

impl Default for AlembicExportParams {
    fn default() -> Self {
        Self {
            frame_start: 0.0,
            frame_end: 0.0,
            frame_samples_xform: 0,
            frame_samples_shape: 0,
            shutter_open: 0.0,
            shutter_close: 0.0,
            selected_only: false,
            uvs: false,
            normals: false,
            vcolors: false,
            orcos: false,
            apply_subdiv: false,
            curves_as_mesh: false,
            flatten_hierarchy: false,
            face_sets: false,
            use_subdiv_schema: false,
            packuv: false,
            triangulate: false,
            export_hair: false,
            export_particles: false,
            export_custom_properties: false,
            use_instancing: false,
            evaluation_mode: EvaluationMode::default(),
            quad_method: 0,
            ngon_method: 0,
            global_scale: 0.0,
            collection: String::new(),
        }
    }
}

impl AlembicExportParams {
    /// Set the collection name, truncating to fit the original
    /// `char[MAX_ID_NAME - 2]` buffer (capacity minus the NUL terminator),
    /// on a char boundary.
    pub fn set_collection(&mut self, name: &str) {
        let max_bytes = COLLECTION_NAME_CAPACITY - 1;
        let mut end = name.len().min(max_bytes);
        while end > 0 && !name.is_char_boundary(end) {
            end -= 1;
        }
        self.collection = name[..end].to_string();
    }

    /// True when the export covers a single frame (no animation), the
    /// condition the exporter uses to pick a default time sampling.
    pub fn is_single_frame(&self) -> bool {
        self.frame_start == self.frame_end
    }
}

/// `AlembicImportParams`: every field of the original, in original order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AlembicImportParams {
    /// Multiplier for the cached data scale (e.g. centimeters vs meters).
    pub global_scale: f32,
    /// `Vector<std::string> paths`: files to import.
    pub paths: Vec<String>,
    /// Last frame number of consecutive files if the cache is a sequence.
    pub sequence_max_frame: i32,
    /// Start frame of the sequence, offset from 0.
    pub sequence_min_frame: i32,
    /// True if the cache is split in multiple files.
    pub is_sequence: bool,
    /// Set the scene's start/end frame from the cached animation.
    pub set_frame_range: bool,
    /// Validate imported meshes; errors go to the console.
    pub validate_meshes: bool,
    /// Add a cache reader even without animated data in the file.
    pub always_add_cache_reader: bool,
}

impl AlembicImportParams {
    /// Number of frames in the declared sequence (inclusive), or 0 when
    /// this is not a sequence or the range is empty/inverted.
    pub fn sequence_frame_count(&self) -> i32 {
        if !self.is_sequence || self.sequence_max_frame < self.sequence_min_frame {
            0
        } else {
            self.sequence_max_frame - self.sequence_min_frame + 1
        }
    }
}

/// `ABCReadParams`: parameters for reading geometry at one time.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AbcReadParams {
    pub time: f64,
    pub read_flags: i32,
    /// Name of the velocity attribute, if any (`const char *` in the
    /// original, nullable).
    pub velocity_name: Option<String>,
    pub velocity_scale: f32,
}

/// The `ABC_*` entry points of the header, as a trait over the stand-in
/// types. A real implementation binds the external Alembic library
/// (omission named in [`STATUS`]).
///
/// Export/import semantics from the original comment: with
/// `as_background_job = true` they return `false` immediately after
/// scheduling a background job; with `false` they run synchronously and
/// return whether the operation succeeded.
pub trait AlembicBackend {
    /// `ABC_get_version`: the linked Alembic library version
    /// (`ALEMBIC_LIBRARY_VERSION`).
    fn get_version(&self) -> i32;

    /// `ABC_export`.
    fn export(
        &mut self,
        scene: &Scene,
        context: &BContext,
        filepath: &str,
        params: &AlembicExportParams,
        as_background_job: bool,
    ) -> bool;

    /// `ABC_import`.
    fn import(
        &mut self,
        context: &BContext,
        params: &AlembicImportParams,
        as_background_job: bool,
    ) -> bool;

    /// `ABC_create_handle`.
    fn create_handle(
        &mut self,
        bmain: &Main,
        filepath: &str,
        layers: &[CacheFileLayer],
        object_paths: &mut Vec<CacheObjectPath>,
    ) -> Option<CacheArchiveHandle>;

    /// `ABC_free_handle`.
    fn free_handle(&mut self, handle: CacheArchiveHandle);

    /// `ABC_get_transform`: world matrix (`float[4][4]`) at `time`,
    /// multiplied by `scale`.
    fn get_transform(&self, reader: &CacheReader, time: f64, scale: f32) -> [[f32; 4]; 4];

    /// `ABC_read_geometry`: modifies the existing geometry component or
    /// creates a new one; on failure returns the error string the
    /// original reports through `r_err_str`.
    fn read_geometry(
        &mut self,
        reader: &CacheReader,
        object: &Object,
        geometry_set: &mut GeometrySet,
        params: &AbcReadParams,
    ) -> Result<(), String>;

    /// `ABC_mesh_topology_changed`.
    fn mesh_topology_changed(
        &self,
        reader: &CacheReader,
        object: &Object,
        existing_mesh: &Mesh,
        time: f64,
    ) -> Result<bool, String>;

    /// `ABC_CacheReader_free`.
    fn cache_reader_free(&mut self, reader: CacheReader);

    /// `CacheReader_open_alembic_object`: (re)opens `reader` (or creates
    /// one when `None`) for `object_path` in `handle`.
    fn cache_reader_open_alembic_object(
        &mut self,
        handle: &CacheArchiveHandle,
        reader: Option<CacheReader>,
        object: &Object,
        object_path: &str,
        is_sequence: bool,
    ) -> Option<CacheReader>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_params_defaults_and_collection_bound() {
        let mut params = AlembicExportParams::default();
        assert_eq!(params.collection, "");
        assert!(params.is_single_frame());
        params.frame_end = 10.0;
        assert!(!params.is_single_frame());

        params.set_collection("Heroes");
        assert_eq!(params.collection, "Heroes");
        let long = "x".repeat(1000);
        params.set_collection(&long);
        assert_eq!(params.collection.len(), COLLECTION_NAME_CAPACITY - 1);
        assert_eq!(COLLECTION_NAME_CAPACITY, 256);
    }

    #[test]
    fn evaluation_mode_values() {
        assert_eq!(EvaluationMode::Viewport as i32, 0);
        assert_eq!(EvaluationMode::Render as i32, 1);
        assert_eq!(EvaluationMode::default(), EvaluationMode::Viewport);
    }

    #[test]
    fn import_sequence_count() {
        let mut params = AlembicImportParams {
            sequence_min_frame: 1,
            sequence_max_frame: 24,
            ..Default::default()
        };
        assert_eq!(params.sequence_frame_count(), 0); // not a sequence
        params.is_sequence = true;
        assert_eq!(params.sequence_frame_count(), 24);
        params.sequence_max_frame = 0;
        assert_eq!(params.sequence_frame_count(), 0); // inverted range
    }

    #[test]
    fn read_params_default() {
        let params = AbcReadParams::default();
        assert_eq!(params.time, 0.0);
        assert_eq!(params.velocity_name, None);
    }
}
