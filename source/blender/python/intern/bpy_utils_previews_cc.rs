//! Rust port of `source/blender/python/intern/bpy_utils_previews.cc`.
//!
//! Low-level `bpy._utils_previews` module: create, load and release cached
//! (non-ID) previews/icons. The preview cache and thumbnail generation are
//! modelled with plain records; the Python-facing method table, argument
//! shapes and source-type enum are ported exactly. No CPython FFI.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_utils_previews.cc";
pub const ORIGINAL_LINES: u32 = 222;
pub const STATUS: &str =
    "written-partial: preview cache/thumbnail manager modelled in-memory, RNA wrapping and CPython FFI omitted";

pub const MODULE_NAME: &str = "bpy._utils_previews";
pub const MODULE_DOC: &str = "This object contains basic static methods to handle cached \
    (non-ID) previews in Blender\n(low-level API, not exposed to final users).\n";

/// Thumbnail source kinds, values matching `ThumbSource` in `IMB_thumbs.hh`
/// (declaration order starting at 0). Keep in sync with the doc literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum ThumbSource {
    Image = 0,
    Movie = 1,
    Blend = 2,
    Font = 3,
    ObjectIo = 4,
}

impl ThumbSource {
    /// String-enum table used to parse the `file_type` argument.
    pub const ITEMS: &[(ThumbSource, &'static str)] = &[
        (ThumbSource::Image, "IMAGE"),
        (ThumbSource::Movie, "MOVIE"),
        (ThumbSource::Blend, "BLEND"),
        (ThumbSource::Font, "FONT"),
        (ThumbSource::ObjectIo, "OBJECT_IO"),
    ];

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ITEMS.iter().find(|(_, label)| *label == name).map(|(value, _)| *value)
    }

    pub fn name(self) -> &'static str {
        Self::ITEMS.iter().find(|(value, _)| *value == self).unwrap().1
    }
}

/// Docstring type literal for the source kinds.
pub const SOURCE_TYPES_LITERAL: &str = "Literal['IMAGE', 'MOVIE', 'BLEND', 'FONT', 'OBJECT_IO']";

/// Stand-in for a cached `PreviewImage` (exposed to Python as
/// `bpy.types.ImagePreview` through RNA upstream).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewImage {
    pub name: String,
    /// File the preview was generated from, if loaded from disk.
    pub filepath: Option<Vec<u8>>,
    pub source: Option<ThumbSource>,
    /// Number of times thumbnail generation ran for this entry; makes the
    /// `force_reload` behaviour observable in the model.
    pub generation_count: u32,
}

/// In-memory model of the global preview cache
/// (`BKE_previewimg_cached_*` upstream).
#[derive(Default)]
pub struct PreviewCache {
    entries: HashMap<String, PreviewImage>,
}

impl PreviewCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// `new(name)`: return the cached preview for `name`, creating an
    /// empty one when absent.
    pub fn ensure(&mut self, name: &str) -> &PreviewImage {
        self.entries.entry(name.to_string()).or_insert_with(|| PreviewImage {
            name: name.to_string(),
            filepath: None,
            source: None,
            generation_count: 0,
        })
    }

    /// `load(name, filepath, file_type, force_reload=False)`: generate (or
    /// reuse) the preview for `name` from `filepath`. Generation runs when
    /// the entry is new/empty or `force_reload` is set.
    pub fn load(
        &mut self,
        name: &str,
        filepath: &[u8],
        source: ThumbSource,
        force_reload: bool,
    ) -> &PreviewImage {
        let entry = self.entries.entry(name.to_string()).or_insert_with(|| PreviewImage {
            name: name.to_string(),
            filepath: None,
            source: None,
            generation_count: 0,
        });
        if force_reload || entry.filepath.is_none() {
            entry.filepath = Some(filepath.to_vec());
            entry.source = Some(source);
            entry.generation_count += 1;
        }
        entry
    }

    /// `release(name)`: free the cached preview; unknown names are a no-op,
    /// as upstream.
    pub fn release(&mut self, name: &str) {
        self.entries.remove(name);
    }

    pub fn get(&self, name: &str) -> Option<&PreviewImage> {
        self.entries.get(name)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// One row of the Python method table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodDef {
    pub name: &'static str,
    /// CPython argument-passing convention (`METH_VARARGS` for all three).
    pub flags: &'static str,
    pub signature: &'static str,
    pub summary: &'static str,
}

/// `bpy_utils_previews_methods`, in declaration order.
pub const METHODS: &[MethodDef] = &[
    MethodDef {
        name: "new",
        flags: "METH_VARARGS",
        signature: "new(name)",
        summary: "Generate a new empty preview.",
    },
    MethodDef {
        name: "load",
        flags: "METH_VARARGS",
        signature: "load(name, filepath, file_type, force_reload=False)",
        summary: "Generate a new preview from given file path.",
    },
    MethodDef {
        name: "release",
        flags: "METH_VARARGS",
        signature: "release(name)",
        summary: "Release (free) a previously created preview.",
    },
];

/// Stand-in for the created module object (`PyModule_Create` upstream,
/// `m_size` 0: no per-module state).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UtilsPreviewsModule {
    pub name: &'static str,
    pub doc: &'static str,
    pub methods: &'static [MethodDef],
}

/// Port of `BPY_utils_previews_module`.
pub fn bpy_utils_previews_module() -> UtilsPreviewsModule {
    UtilsPreviewsModule { name: MODULE_NAME, doc: MODULE_DOC, methods: METHODS }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_enum_round_trip() {
        for (value, label) in ThumbSource::ITEMS {
            assert_eq!(ThumbSource::from_name(label), Some(*value));
            assert_eq!(value.name(), *label);
        }
        assert_eq!(ThumbSource::from_name("AUDIO"), None);
        assert_eq!(ThumbSource::ObjectIo as i8, 4);
    }

    #[test]
    fn new_load_release_lifecycle() {
        let mut cache = PreviewCache::new();
        assert_eq!(cache.ensure("icon").generation_count, 0);
        assert_eq!(cache.load("icon", b"/tmp/a.png", ThumbSource::Image, false).generation_count, 1);
        // Cached: no regeneration without force_reload.
        assert_eq!(cache.load("icon", b"/tmp/a.png", ThumbSource::Image, false).generation_count, 1);
        assert_eq!(cache.load("icon", b"/tmp/a.png", ThumbSource::Image, true).generation_count, 2);
        cache.release("icon");
        assert!(cache.is_empty());
        cache.release("icon"); // no-op
    }

    #[test]
    fn method_table_order() {
        let names: Vec<_> = METHODS.iter().map(|m| m.name).collect();
        assert_eq!(names, ["new", "load", "release"]);
    }
}
