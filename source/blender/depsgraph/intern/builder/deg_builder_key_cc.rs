//! Key identifier formatting and RNA-path key construction.
//! Path resolution is injected as a callback (RNA subsystem);
//! failed resolution yields an empty pointer and no property,
//! exactly as upstream.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_key.cc";
pub const ORIGINAL_LINES: usize = 110;
pub const STATUS: &str = "written-partial: RNA_id_pointer_create/RNA_path_resolve_full replaced by injected resolver; identifier formatting implemented in full";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RnaPointerSource {
    #[default]
    Entry,
    Exit,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct IdRef {
    pub id: u64,
    pub name: String,
}
impl IdRef {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self { id, name: name.into() }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PointerRna {
    pub owner_id: u64,
    pub data: usize,
    pub type_id: u64,
}

/// Result of a successful full path resolution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedPath {
    pub ptr: PointerRna,
    pub prop: Option<(u64, String)>,
    pub index: i32,
}

pub type PathResolver<'a> = dyn Fn(&PointerRna, &str) -> Option<ResolvedPath> + 'a;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TimeSourceKey;
impl TimeSourceKey {
    pub fn identifier(&self) -> String {
        "TimeSourceKey".to_string()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ComponentKey {
    pub id: Option<IdRef>,
    /// Node-type name (e.g. "BONE"), as produced by the enum's
    /// string conversion in the header port.
    pub node_type_name: String,
    pub name: String,
}
impl ComponentKey {
    pub fn identifier(&self) -> String {
        let idname = self.id.as_ref().map_or("<None>", |id| id.name.as_str());
        let mut result = format!("ComponentKey({idname}, {}", self.node_type_name);
        if !self.name.is_empty() {
            result.push_str(&format!(", '{}'", self.name));
        }
        result.push(')');
        result
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct OperationKey {
    pub id: Option<IdRef>,
    pub component_type_name: String,
    pub component_name: String,
    pub opcode_name: String,
    pub name: String,
    pub name_tag: i32,
}
impl OperationKey {
    pub fn identifier(&self) -> String {
        let mut result = format!(
            "OperationKey(type: {}, component name: '{}', operation code: {}",
            self.component_type_name, self.component_name, self.opcode_name
        );
        if !self.name.is_empty() {
            result.push_str(&format!(", '{}'", self.name));
        }
        result.push(')');
        result
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RnaPathKey {
    pub id: Option<IdRef>,
    pub ptr: PointerRna,
    pub prop: Option<(u64, String)>,
    pub source: RnaPointerSource,
}

impl RnaPathKey {
    /// Resolve `path` starting from the ID pointer.
    pub fn from_id_path(
        id: IdRef,
        id_pointer: PointerRna,
        path: &str,
        source: RnaPointerSource,
        resolve: &PathResolver<'_>,
    ) -> Self {
        match resolve(&id_pointer, path) {
            Some(resolved) => Self {
                id: Some(id),
                ptr: resolved.ptr,
                prop: resolved.prop,
                source,
            },
            None => Self {
                id: Some(id),
                ptr: PointerRna::default(),
                prop: None,
                source,
            },
        }
    }

    /// Resolve a path relative to an existing target pointer; the
    /// owning ID comes from that pointer.
    pub fn from_target_prop(
        target_prop: &PointerRna,
        owner: IdRef,
        rna_path_from_target_prop: &str,
        source: RnaPointerSource,
        resolve: &PathResolver<'_>,
    ) -> Self {
        match resolve(target_prop, rna_path_from_target_prop) {
            Some(resolved) => Self {
                id: Some(owner),
                ptr: resolved.ptr,
                prop: resolved.prop,
                source,
            },
            None => Self {
                id: Some(owner),
                ptr: PointerRna::default(),
                prop: None,
                source,
            },
        }
    }

    /// Already-resolved pointer/property pair.
    pub fn from_pointer(
        id: IdRef,
        ptr: PointerRna,
        prop: Option<(u64, String)>,
        source: RnaPointerSource,
    ) -> Self {
        Self { id: Some(id), ptr, prop, source }
    }

    pub fn identifier(&self) -> String {
        let id_name = self.id.as_ref().map_or("<No ID>", |id| id.name.as_str());
        let prop_name = self.prop.as_ref().map_or("<No Prop>", |(_, n)| n.as_str());
        format!("RnaPathKey(id: {id_name}, prop: '{prop_name}')")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_match_upstream_shape() {
        assert_eq!(TimeSourceKey.identifier(), "TimeSourceKey");
        let comp = ComponentKey {
            id: Some(IdRef::new(1, "OBCube")),
            node_type_name: "GEOMETRY".into(),
            name: String::new(),
        };
        assert_eq!(comp.identifier(), "ComponentKey(OBCube, GEOMETRY)");
        let op = OperationKey {
            component_type_name: "GEOMETRY".into(),
            opcode_name: "MODIFIER".into(),
            name: "Subdiv".into(),
            name_tag: 0,
            ..Default::default()
        };
        assert_eq!(
            op.identifier(),
            "OperationKey(type: GEOMETRY, component name: '', operation code: MODIFIER, 'Subdiv')"
        );
    }

    #[test]
    fn failed_resolution_clears_pointer_and_prop() {
        let key = RnaPathKey::from_id_path(
            IdRef::new(1, "OBCube"),
            PointerRna { owner_id: 1, data: 16, type_id: 2 },
            "nope",
            RnaPointerSource::Exit,
            &|_, _| None,
        );
        assert_eq!(key.ptr, PointerRna::default());
        assert!(key.prop.is_none());
        assert_eq!(key.identifier(), "RnaPathKey(id: OBCube, prop: '<No Prop>')");
    }

    #[test]
    fn successful_resolution_is_kept() {
        let key = RnaPathKey::from_target_prop(
            &PointerRna { owner_id: 1, data: 16, type_id: 2 },
            IdRef::new(1, "OBCube"),
            "location",
            RnaPointerSource::Entry,
            &|ptr, path| {
                assert_eq!(path, "location");
                Some(ResolvedPath {
                    ptr: *ptr,
                    prop: Some((9, "location".into())),
                    index: -1,
                })
            },
        );
        assert_eq!(key.identifier(), "RnaPathKey(id: OBCube, prop: 'location')");
    }
}
