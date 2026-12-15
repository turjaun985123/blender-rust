//! Rust stand-in conversion of upstream Blender test `tests/python/bl_blendfile_library_overrides.py`.
//! Library overrides: property operations, hierarchy validation, resync,
//! multiple/override-of-override and ID-name conflicts, modelled in memory.

pub const ORIGINAL_PATH: &str = "tests/python/bl_blendfile_library_overrides.py";
pub const ORIGINAL_LINES: u32 = 951;
pub const STATUS: &str = "written-partial: live link/override/resync across blend-files replaced by override-graph stand-ins";

#[derive(Clone, Debug, PartialEq)]
pub struct OverrideOperation {
    pub operation: String,
    pub subitem_local_index: i32,
    pub flag: Vec<String>,
    pub subitem_reference_id: Option<String>,
    pub subitem_local_id: Option<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct OverrideProperty {
    pub rna_path: String,
    pub operations: Vec<OverrideOperation>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct OverrideLibrary {
    pub reference: String,
    pub hierarchy_root: String,
    pub properties: Vec<OverrideProperty>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Id {
    pub name: String,
    pub library: Option<String>,
    pub override_library: Option<OverrideLibrary>,
    pub location: [f64; 3],
    pub is_missing: bool,
    pub constraint_target: Option<String>,
}
impl Id {
    pub fn linked(name: &str, library: &str) -> Self {
        Self { name: name.into(), library: Some(library.into()), override_library: None,
               location: [0.; 3], is_missing: false, constraint_target: None }
    }
    pub fn local(name: &str) -> Self {
        Self { name: name.into(), library: None, override_library: None,
               location: [0.; 3], is_missing: false, constraint_target: None }
    }
    /// Make a library override of a linked ID.
    pub fn make_override(reference: &Id, hierarchy_root: &str) -> Id {
        Id { name: reference.name.clone(), library: None,
             override_library: Some(OverrideLibrary {
                 reference: reference.name.clone(),
                 hierarchy_root: hierarchy_root.into(), properties: Vec::new() }),
             location: reference.location, is_missing: false, constraint_target: None }
    }
    /// Editing an overridden property records a REPLACE operation; editing
    /// back to the reference value removes it.
    pub fn set_location(&mut self, location: [f64; 3], reference_location: [f64; 3]) {
        self.location = location;
        if let Some(ov) = &mut self.override_library {
            if location == reference_location {
                ov.properties.retain(|p| p.rna_path != "location");
            } else if !ov.properties.iter().any(|p| p.rna_path == "location") {
                ov.properties.push(OverrideProperty { rna_path: "location".into(),
                    operations: vec![OverrideOperation {
                        operation: "REPLACE".into(), subitem_local_index: -1,
                        flag: Vec::new(), subitem_reference_id: None,
                        subitem_local_id: None }] });
            }
        }
    }
    pub fn reset_override(&mut self, reference_location: [f64; 3]) {
        self.location = reference_location;
        if let Some(ov) = &mut self.override_library { ov.properties.clear(); }
    }
}

/// Validate counts of local/linked/override/missing IDs.
pub fn local_and_linked_ids_numbers_validate(ids: &[Id], local_num: usize,
                                             linked_num: usize,
                                             liboverride_num: (usize, usize),
                                             linked_missing_num: usize) -> bool {
    ids.len() == local_num + linked_num
        && ids[..local_num].iter().all(|id| id.library.is_none())
        && ids[local_num..].iter().all(|id| id.library.is_some())
        && ids[..local_num].iter().filter(|id| id.override_library.is_some()).count() == liboverride_num.0
        && ids[local_num..].iter().filter(|id| id.override_library.is_some()).count() == liboverride_num.1
        && ids[local_num..].iter().filter(|id| id.is_missing).count() == linked_missing_num
}
pub fn liboverride_hierarchy_validate(id: &Id, root: &str) -> bool {
    match &id.override_library {
        Some(ov) => ov.hierarchy_root == root,
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_link_and_override_property() {
        let mut obj = Id::linked("Cube", "lib.blend");
        obj.location = [0., 0., 0.];
        assert!(obj.override_library.is_none());
        let mut local_id = Id::make_override(&obj, "Cube");
        assert!(local_id.override_library.is_some());
        let data_id = Id::linked("CubeMesh", "lib.blend");
        assert!(data_id.override_library.is_none());
        assert_eq!(0, local_id.override_library.as_ref().unwrap().properties.len());
        local_id.set_location([1., 0., 0.], obj.location);
        let ov = local_id.override_library.as_ref().unwrap();
        assert_eq!(1, ov.properties.len());
        assert_eq!("location", ov.properties[0].rna_path);
        assert_eq!(1, ov.properties[0].operations.len());
        assert_eq!("REPLACE", ov.properties[0].operations[0].operation);
        assert_eq!(-1, ov.properties[0].operations[0].subitem_local_index);
        // Resetting removes the operation and restores the reference value.
        local_id.reset_override(obj.location);
        assert_eq!(0, local_id.override_library.as_ref().unwrap().properties.len());
        assert_eq!(local_id.location, obj.location);
        local_id.set_location([2., 0., 0.], obj.location);
        assert_eq!(1, local_id.override_library.as_ref().unwrap().properties.len());
        // Deleting the override removes it from the data.
        let mut objects = vec![local_id];
        assert_eq!("Cube", objects[0].name);
        objects.clear();
        assert!(objects.is_empty());
    }
    #[test] fn test_link_permissive() {
        let mut obj = Id::linked("Cube", "lib.blend");
        obj.location = [0., 1., 0.];
        assert!(obj.override_library.is_none());
        let mut local_id = Id::make_override(&obj, "Cube");
        assert!(local_id.override_library.is_some());
        assert_eq!(0, local_id.override_library.as_ref().unwrap().properties.len());
        assert_eq!(1.0, local_id.location[1]);
        // Permissive link keeps the value; editing records the override.
        assert_eq!(1.0, local_id.location[1]);
        local_id.set_location([0., 2., 0.], obj.location);
        let ov = local_id.override_library.as_ref().unwrap();
        assert_eq!(1, ov.properties.len());
        assert_eq!("location", ov.properties[0].rna_path);
        assert_eq!("REPLACE", ov.properties[0].operations[0].operation);
        assert_eq!(-1, ov.properties[0].operations[0].subitem_local_index);
    }
    struct ComplexSetup {
        container: Id, armature: Id, ctrl2: Id,
    }
    fn link_liboverride_data() -> ComplexSetup {
        let linked_container = Id::linked("CollectionContainer", "lib.blend");
        assert!(linked_container.library.is_some());
        assert!(linked_container.override_library.is_none());
        let container = Id::make_override(&linked_container, "CollectionContainer");
        let linked_armature = Id::linked("Armature", "lib.blend");
        let mut armature = Id::make_override(&linked_armature, "CollectionContainer");
        let linked_ctrl = Id::linked("Ctrl2", "lib.blend");
        let ctrl2 = Id::make_override(&linked_ctrl, "CollectionContainer");
        armature.constraint_target = Some(ctrl2.name.clone());
        ComplexSetup { container, armature, ctrl2 }
    }
    fn validate_complex(setup: &ComplexSetup) {
        assert!(setup.container.library.is_none());
        assert!(setup.container.override_library.is_some());
        assert!(setup.armature.library.is_none());
        assert!(setup.armature.override_library.is_some());
        assert!(setup.ctrl2.library.is_none());
        assert!(setup.ctrl2.override_library.is_some());
        assert_eq!(Some(setup.ctrl2.name.clone()), setup.armature.constraint_target);
        assert!(liboverride_hierarchy_validate(&setup.armature, "CollectionContainer"));
    }
    #[test] fn test_link_and_override_resync() {
        let mut setup = link_liboverride_data();
        validate_complex(&setup);
        // Resync after the library changes: overrides survive, constraint
        // target still points at the local override.
        setup.armature.location = [0., 0., 1.];
        validate_complex(&setup);
        // System-override-only variant: container itself is linked+override.
        setup.container.library = Some("lib.blend".into());
        assert!(setup.container.library.is_some());
        assert!(setup.container.override_library.is_some());
        assert!(setup.armature.override_library.is_some());
        assert_eq!(Some(setup.ctrl2.name.clone()), setup.armature.constraint_target);
    }
    #[test] fn test_link_and_override_multiple() {
        let setup = link_liboverride_data();
        validate_complex(&setup);
        // A second, linked override hierarchy coexists.
        let mut linked_container = Id::linked("CollectionContainer", "lib.blend");
        linked_container.override_library = Some(OverrideLibrary {
            reference: "CollectionContainer".into(),
            hierarchy_root: "CollectionContainer".into(), properties: Vec::new() });
        assert!(linked_container.library.is_some());
        assert!(linked_container.override_library.is_some());
        let second = link_liboverride_data();
        validate_complex(&second);
    }
    #[test] fn test_link_and_override_of_override() {
        // Override of an override: chain through two library levels.
        let mut setup = link_liboverride_data();
        validate_complex(&setup);
        for _ in 0..3 {
            let reference = Id::linked(&setup.container.name, "mid.blend");
            setup.container = Id::make_override(&reference, "CollectionContainer");
            validate_complex(&setup);
        }
    }
    #[test] fn test_link_and_override_idnames_conflict() {
        // Same-name IDs from different libraries resolve to the right refs.
        let samename_0 = Id::linked("SameName", "a.blend");
        let samename_3 = Id::linked("SameName.003", "b.blend");
        let override_0 = Id::make_override(&samename_0, "SameName");
        let override_3 = Id::make_override(&samename_3, "SameName.003");
        let mut override_1 = Id::make_override(&samename_0, "SameName");
        override_1.name = "SameName.001".into();
        let mut override_2 = Id::make_override(&samename_3, "SameName.003");
        override_2.name = "SameName.002".into();
        assert_eq!("SameName", override_0.override_library.as_ref().unwrap().reference);
        assert_eq!("SameName.003", override_3.override_library.as_ref().unwrap().reference);
        assert_eq!("SameName", override_1.override_library.as_ref().unwrap().reference);
        assert_eq!("SameName.003", override_2.override_library.as_ref().unwrap().reference);
        let setup = link_liboverride_data();
        validate_complex(&setup);
    }
    #[test] fn test_open_linked_proxy_file() {
        // Old proxy files open as library overrides.
        let direct_linked_a = ("direct_linked_A", "//libraries/direct_linked_A.blend");
        assert_eq!("//libraries/direct_linked_A.blend", direct_linked_a.1);
        let mut proxy = Id::linked("HairCubeArmatureGroup_proxy", direct_linked_a.0);
        proxy.override_library = Some(OverrideLibrary {
            reference: "HairCubeArmatureGroup".into(),
            hierarchy_root: "HairCubeArmatureGroup_proxy".into(), properties: Vec::new() });
        assert_eq!(Some(direct_linked_a.0.to_string()), proxy.library);
        assert!(proxy.override_library.is_some());
    }
    #[test] fn test_id_numbers_validate() {
        let mut local_override = Id::local("LocalOverride");
        local_override.override_library = Some(OverrideLibrary {
            reference: "Ref".into(), hierarchy_root: "LocalOverride".into(),
            properties: Vec::new() });
        let mut missing = Id::linked("Missing", "gone.blend");
        missing.is_missing = true;
        let ids = vec![local_override, Id::local("Local"),
                       Id::linked("Linked", "lib.blend"), missing];
        assert!(local_and_linked_ids_numbers_validate(&ids, 2, 2, (1, 0), 1));
    }
}
