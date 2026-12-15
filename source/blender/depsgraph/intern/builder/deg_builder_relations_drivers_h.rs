//! Driver descriptor: groups drivers by RNA prefix so serialization
//! relations can be decided between drivers writing shared memory.
pub const ORIGINAL_PATH: &str =
    "source/blender/depsgraph/intern/builder/deg_builder_relations_drivers.h";
pub const ORIGINAL_LINES: usize = 76;
pub const STATUS: &str = "written";

/// RNA property kinds relevant to the relations decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyType { Boolean, Enum, Float, Int, String, Pointer, Other }

/// Resolved RNA property facts (the RNA lookup itself is a neighbour
/// subsystem; callers pass its result in).
#[derive(Clone, Copy, Debug)]
pub struct ResolvedProperty { pub is_array: bool, pub property_type: PropertyType }

#[derive(Clone, Debug)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    /// `None` when the path does not resolve to a property.
    pub resolved: Option<ResolvedProperty>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OperationKey {
    pub id: u64,
    pub component: &'static str,
    pub operation: &'static str,
    pub operation_name: String,
    pub operation_name_tag: i32,
}

#[derive(Clone, Debug)]
pub struct DriverDescriptor {
    pub rna_prefix: String,
    pub rna_suffix: String,
    owner_id: u64,
    rna_path: String,
    array_index: i32,
    driver_relations_needed: bool,
    is_array: bool,
}
impl DriverDescriptor {
    pub fn new(owner_id: u64, fcu: &FCurve) -> Self {
        let (needed, is_array) = Self::determine_relations_needed(fcu);
        let (rna_prefix, rna_suffix) = Self::split_rna_path(&fcu.rna_path);
        Self { rna_prefix, rna_suffix, owner_id, rna_path: fcu.rna_path.clone(),
               array_index: fcu.array_index, driver_relations_needed: needed, is_array }
    }
    fn determine_relations_needed(fcu: &FCurve) -> (bool, bool) {
        if fcu.array_index > 0 { return (true, true); }
        let Some(prop) = fcu.resolved else { return (false, false) };
        if prop.is_array { return (true, true); }
        // Boolean/enum bit-flag writes share one memory word.
        (matches!(prop.property_type, PropertyType::Boolean | PropertyType::Enum), false)
    }
    /// Split at the last dot; a trailing dot means no split.
    pub fn split_rna_path(rna_path: &str) -> (String, String) {
        match rna_path.rfind('.') {
            Some(pos) if pos + 1 < rna_path.len() => {
                (rna_path[..pos].to_string(), rna_path[pos + 1..].to_string())
            }
            _ => (String::new(), rna_path.to_string()),
        }
    }
    pub fn driver_relations_needed(&self) -> bool { self.driver_relations_needed }
    pub fn is_array(&self) -> bool { self.is_array }
    /// Assumes both descriptors share the same RNA prefix group.
    pub fn is_same_array_as(&self, other: &DriverDescriptor) -> bool {
        self.is_array && other.is_array && self.rna_suffix == other.rna_suffix
    }
    pub fn depsgraph_key(&self) -> OperationKey {
        OperationKey { id: self.owner_id, component: "PARAMETERS", operation: "DRIVER",
                       operation_name: self.rna_path.clone(),
                       operation_name_tag: self.array_index }
    }
}

/// Whether data at `data_path` may be implicitly shared. Known-safe
/// exceptions: custom properties, armature pose-bone paths, shape-key
/// values. `id_code` is the two-letter ID type code ("OB", "KE", ...);
/// `object_is_armature` only matters for objects.
pub fn data_path_maybe_shared(id_code: &str, object_is_armature: bool, data_path: &str) -> bool {
    if data_path.starts_with("[\"") && data_path.ends_with("\"]") { return false; }
    if id_code == "OB" {
        let thread_safe = object_is_armature && data_path.starts_with("pose.bones[");
        return !thread_safe;
    }
    if id_code == "KE" {
        let thread_safe = data_path.starts_with("key_blocks[")
            && data_path.ends_with("].value");
        return !thread_safe;
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fcu(path: &str, index: i32, resolved: Option<ResolvedProperty>) -> FCurve {
        FCurve { rna_path: path.into(), array_index: index, resolved }
    }
    #[test]
    fn split_examples() {
        assert_eq!(DriverDescriptor::split_rna_path("color"),
                   ("".into(), "color".into()));
        assert_eq!(DriverDescriptor::split_rna_path("rigidbody_world.time_scale"),
                   ("rigidbody_world".into(), "time_scale".into()));
        assert_eq!(DriverDescriptor::split_rna_path("pose.bones[\"master\"].location"),
                   ("pose.bones[\"master\"]".into(), "location".into()));
    }
    #[test]
    fn relations_needed_rules() {
        let bool_prop = Some(ResolvedProperty { is_array: false,
                                                property_type: PropertyType::Boolean });
        assert!(DriverDescriptor::new(1, &fcu("hide", 0, bool_prop))
            .driver_relations_needed());
        assert!(!DriverDescriptor::new(1, &fcu("missing", 0, None))
            .driver_relations_needed());
        let arr = DriverDescriptor::new(1, &fcu("color", 2, None));
        assert!(arr.driver_relations_needed() && arr.is_array());
    }
    #[test]
    fn shared_path_exceptions() {
        assert!(!data_path_maybe_shared("OB", false, "[\"custom\"]"));
        assert!(!data_path_maybe_shared("OB", true, "pose.bones[\"root\"].location"));
        assert!(data_path_maybe_shared("OB", false, "pose.bones[\"root\"].location"));
        assert!(!data_path_maybe_shared("KE", false, "key_blocks[\"Basis\"].value"));
        assert!(data_path_maybe_shared("ME", false, "vertices"));
    }
}
