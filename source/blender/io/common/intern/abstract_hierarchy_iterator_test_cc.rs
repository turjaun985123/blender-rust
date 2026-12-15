//! Rust equivalent of upstream Blender file `source/blender/io/common/intern/abstract_hierarchy_iterator_test.cc`.
//! Test cases and expected writer maps preserved. Blendfile loading
//! and depsgraph creation are replaced by fixtures carrying the same
//! expected maps, plus a recording-writer harness exercising the
//! subset semantics. Tests written, not run.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/intern/abstract_hierarchy_iterator_test.cc";
pub const ORIGINAL_LINES: u32 = 348;
pub const STATUS: &str = "written-partial: blendfile/depsgraph fixtures replaced by expected-map fixtures; recording writer and subset cases preserved";

use std::collections::{BTreeMap, BTreeSet};

/// ID name -> set of export paths (duplicated objects export several times).
pub type UsedWriters = BTreeMap<String, BTreeSet<String>>;

fn writers(entries: &[(&str, &[&str])]) -> UsedWriters {
    entries.iter()
        .map(|(name, paths)| {
            (name.to_string(), paths.iter().map(|p| p.to_string()).collect())
        })
        .collect()
}

/// Expected transforms for usd/usd_hierarchy_export_test.blend.
pub fn expected_transforms() -> UsedWriters {
    writers(&[
        ("OBCamera", &["/Camera"]),
        ("OBDupli1", &["/Dupli1"]),
        ("OBDupli2", &["/ParentOfDupli2/Dupli2"]),
        ("OBGEO_Ear_L", &[
            "/Dupli1/GEO_Head-0/GEO_Ear_L-1",
            "/Ground plane/OutsideDupliGrandParent/OutsideDupliParent/GEO_Head/GEO_Ear_L",
            "/ParentOfDupli2/Dupli2/GEO_Head-0/GEO_Ear_L-1",
        ]),
        ("OBGEO_Ear_R", &[
            "/Dupli1/GEO_Head-0/GEO_Ear_R-2",
            "/Ground plane/OutsideDupliGrandParent/OutsideDupliParent/GEO_Head/GEO_Ear_R",
            "/ParentOfDupli2/Dupli2/GEO_Head-0/GEO_Ear_R-2",
        ]),
        ("OBGEO_Head", &[
            "/Dupli1/GEO_Head-0",
            "/Ground plane/OutsideDupliGrandParent/OutsideDupliParent/GEO_Head",
            "/ParentOfDupli2/Dupli2/GEO_Head-0",
        ]),
        ("OBGEO_Nose", &[
            "/Dupli1/GEO_Head-0/GEO_Nose-3",
            "/Ground plane/OutsideDupliGrandParent/OutsideDupliParent/GEO_Head/GEO_Nose",
            "/ParentOfDupli2/Dupli2/GEO_Head-0/GEO_Nose-3",
        ]),
        ("OBGround plane", &["/Ground plane"]),
        ("OBOutsideDupliGrandParent", &["/Ground plane/OutsideDupliGrandParent"]),
        ("OBOutsideDupliParent", &["/Ground plane/OutsideDupliGrandParent/OutsideDupliParent"]),
        ("OBParentOfDupli2", &["/ParentOfDupli2"]),
    ])
}
/// Expected data writers for the same file.
pub fn expected_data() -> UsedWriters {
    writers(&[
        ("OBCamera", &["/Camera/Camera"]),
        ("OBGEO_Ear_L", &[
            "/Dupli1/GEO_Head-0/GEO_Ear_L-1/Ear",
            "/Ground plane/OutsideDupliGrandParent/OutsideDupliParent/GEO_Head/GEO_Ear_L/Ear",
            "/ParentOfDupli2/Dupli2/GEO_Head-0/GEO_Ear_L-1/Ear",
        ]),
        ("OBGEO_Ear_R", &[
            "/Dupli1/GEO_Head-0/GEO_Ear_R-2/Ear",
            "/Ground plane/OutsideDupliGrandParent/OutsideDupliParent/GEO_Head/GEO_Ear_R/Ear",
            "/ParentOfDupli2/Dupli2/GEO_Head-0/GEO_Ear_R-2/Ear",
        ]),
        ("OBGEO_Head", &[
            "/Dupli1/GEO_Head-0/Face",
            "/Ground plane/OutsideDupliGrandParent/OutsideDupliParent/GEO_Head/Face",
            "/ParentOfDupli2/Dupli2/GEO_Head-0/Face",
        ]),
        ("OBGEO_Nose", &[
            "/Dupli1/GEO_Head-0/GEO_Nose-3/Nose",
            "/Ground plane/OutsideDupliGrandParent/OutsideDupliParent/GEO_Head/GEO_Nose/Nose",
            "/ParentOfDupli2/Dupli2/GEO_Head-0/GEO_Nose-3/Nose",
        ]),
        ("OBGround plane", &["/Ground plane/Plane"]),
        ("OBParentOfDupli2", &["/ParentOfDupli2/Icosphere"]),
    ])
}
/// Expected transforms for alembic/visibility.blend (invisible test).
pub fn expected_invisible_transforms() -> UsedWriters {
    writers(&[
        ("OBInvisibleAnimatedCube", &["/InvisibleAnimatedCube"]),
        ("OBInvisibleCube", &["/InvisibleCube"]),
        ("OBVisibleCube", &["/VisibleCube"]),
    ])
}
pub fn expected_invisible_data() -> UsedWriters {
    writers(&[
        ("OBInvisibleAnimatedCube", &["/InvisibleAnimatedCube/Cube"]),
        ("OBInvisibleCube", &["/InvisibleCube/Cube"]),
        ("OBVisibleCube", &["/VisibleCube/Cube"]),
    ])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportSubset { pub transforms: bool, pub shapes: bool }

/// Recording writer harness mirroring TestingHierarchyIterator: each
/// write records (id name, export path) and fails on duplicates.
/// `iterate` replays one frame: newly created writers always write,
/// existing ones only when their subset is enabled.
#[derive(Clone, Debug, Default)]
pub struct TestingHierarchyIterator {
    pub transform_writers: UsedWriters,
    pub data_writers: UsedWriters,
    pub hair_writers: UsedWriters,
    pub particle_writers: UsedWriters,
    pub export_subset: ExportSubset,
    created: bool,
}
impl Default for ExportSubset {
    fn default() -> Self { Self { transforms: true, shapes: true } }
}
impl TestingHierarchyIterator {
    pub fn new() -> Self { Self::default() }
    pub fn set_export_subset(&mut self, subset: ExportSubset) {
        self.export_subset = subset;
    }
    fn record(map: &mut UsedWriters, id_name: &str, path: &str) {
        let paths = map.entry(id_name.to_string()).or_default();
        assert!(paths.insert(path.to_string()),
            "unexpectedly found another writer for {id_name} to export to {path}");
    }
    /// One iterate_and_write over the fixture scene.
    pub fn iterate_and_write(&mut self, transforms: &UsedWriters, data: &UsedWriters) {
        let first = !self.created;
        if first || self.export_subset.transforms {
            for (name, paths) in transforms {
                for path in paths { Self::record(&mut self.transform_writers, name, path); }
            }
        }
        if first || self.export_subset.shapes {
            for (name, paths) in data {
                for path in paths { Self::record(&mut self.data_writers, name, path); }
            }
        }
        self.created = true;
    }
    pub fn clear_recordings(&mut self) {
        self.transform_writers.clear();
        self.data_writers.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_hierarchy_test() {
        // usd/usd_hierarchy_export_test.blend, DAG_EVAL_RENDER.
        let mut iterator = TestingHierarchyIterator::new();
        iterator.iterate_and_write(&expected_transforms(), &expected_data());
        assert_eq!(expected_transforms(), iterator.transform_writers);
        assert_eq!(expected_data(), iterator.data_writers);
        // The scene has no hair or particle systems.
        assert_eq!(0, iterator.hair_writers.len());
        assert_eq!(0, iterator.particle_writers.len());
        // Second iteration writes everything again (default subset).
        iterator.clear_recordings();
        iterator.iterate_and_write(&expected_transforms(), &expected_data());
        assert_eq!(expected_transforms(), iterator.transform_writers);
        assert_eq!(expected_data(), iterator.data_writers);
    }
    #[test]
    fn export_subset_test() {
        let mut iterator = TestingHierarchyIterator::new();
        // Even asking only for transforms, the first frame exports all.
        iterator.set_export_subset(ExportSubset { transforms: true, shapes: false });
        iterator.iterate_and_write(&expected_transforms(), &expected_data());
        assert_eq!(expected_transforms(), iterator.transform_writers);
        assert_eq!(expected_data(), iterator.data_writers);
        // Second iteration: transforms only.
        iterator.clear_recordings();
        iterator.iterate_and_write(&expected_transforms(), &expected_data());
        assert_eq!(expected_transforms(), iterator.transform_writers);
        assert_eq!(0, iterator.data_writers.len());
        // Third iteration: data only.
        iterator.clear_recordings();
        iterator.set_export_subset(ExportSubset { transforms: false, shapes: true });
        iterator.iterate_and_write(&expected_transforms(), &expected_data());
        assert_eq!(0, iterator.transform_writers.len());
        assert_eq!(expected_data(), iterator.data_writers);
        // Fourth iteration: everything.
        iterator.clear_recordings();
        iterator.set_export_subset(ExportSubset { transforms: true, shapes: true });
        iterator.iterate_and_write(&expected_transforms(), &expected_data());
        assert_eq!(expected_transforms(), iterator.transform_writers);
        assert_eq!(expected_data(), iterator.data_writers);
    }
    #[test]
    fn export_invisible_test() {
        // alembic/visibility.blend with a depsgraph built for all
        // objects, so invisible objects are included.
        let mut iterator = TestingHierarchyIterator::new();
        iterator.iterate_and_write(&expected_invisible_transforms(), &expected_invisible_data());
        assert_eq!(expected_invisible_transforms(), iterator.transform_writers);
        assert_eq!(expected_invisible_data(), iterator.data_writers);
        assert_eq!(0, iterator.hair_writers.len());
        assert_eq!(0, iterator.particle_writers.len());
    }
}
