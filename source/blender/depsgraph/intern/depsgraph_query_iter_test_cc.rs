//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_query_iter_test.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_query_iter_test.cc";
pub const ORIGINAL_LINES: usize = 71;
pub const STATUS: &str = "written-partial: scene/depsgraph construction modelled with plain object records instead of Main/BKE";

use std::collections::HashSet;

pub type ObjectId = u64;

pub mod iter_flag {
    pub const LINKED_DIRECTLY: u32 = 1 << 0;
    pub const LINKED_VIA_SET: u32 = 1 << 2;
}

/// Viewer path with a single ID element (no modifier element).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewerPath {
    pub id_elements: Vec<ObjectId>,
}
impl ViewerPath {
    pub fn count(&self) -> usize { self.id_elements.len() }
    /// Preview geometry needs ID + realtime modifier; an ID-only path
    /// selects no preview object, so iteration is unaffected.
    pub fn preview_object(&self) -> Option<ObjectId> { None }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneObject {
    pub original: ObjectId,
    pub evaluated: ObjectId,
    pub linked_directly: bool,
    pub linked_via_set: bool,
}

#[derive(Debug, Clone)]
pub struct ObjectIterSettings {
    pub flags: u32,
    pub viewer_path: Option<ViewerPath>,
    pub included_objects: Option<HashSet<ObjectId>>,
}

/// Minimal object iteration matching the settings semantics under test.
pub fn iterate_objects(
    objects: &[SceneObject],
    settings: &ObjectIterSettings,
) -> Vec<ObjectId> {
    let _preview = settings.viewer_path.as_ref().and_then(|p| p.preview_object());
    objects.iter()
        .filter(|o| {
            (o.linked_directly && settings.flags & iter_flag::LINKED_DIRECTLY != 0)
                || (o.linked_via_set && settings.flags & iter_flag::LINKED_VIA_SET != 0)
        })
        .filter(|o| settings.included_objects.as_ref()
            .map(|set| set.contains(&o.original))
            .unwrap_or(true))
        .map(|o| o.original)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Port of the upstream ObjectOnlyViewerPath test: two empty objects,
    /// viewer path holding only object A, both objects still iterated.
    #[test]
    fn object_only_viewer_path() {
        let object_a: ObjectId = 1;
        let object_b: ObjectId = 2;
        let objects = vec![
            SceneObject { original: object_a, evaluated: 101,
                          linked_directly: true, linked_via_set: false },
            SceneObject { original: object_b, evaluated: 102,
                          linked_directly: true, linked_via_set: false },
        ];
        let viewer_path = ViewerPath { id_elements: vec![object_a] };
        assert_eq!(viewer_path.count(), 1);

        let settings = ObjectIterSettings {
            flags: iter_flag::LINKED_DIRECTLY | iter_flag::LINKED_VIA_SET,
            viewer_path: Some(viewer_path),
            included_objects: None,
        };
        let seen = iterate_objects(&objects, &settings);
        assert_eq!(seen.len(), 2);
        assert!(seen.contains(&object_a));
        assert!(seen.contains(&object_b));
    }
}
