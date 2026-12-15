//! RNA definitions and accessors for Point and PointCloud.
//!
//! Property/function metadata and enum items are tabulated below; point
//! location/radius/index access, resize, type validation and update
//! behaviour run over a local PointCloud model.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_pointcloud.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 242;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: depsgraph tagging and window-notifier delivery are recorded as events; attributes/animdata common definitions come from neighbouring files; real DNA attribute storage is host state";

/// One entry of an RNA enum item table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnumItem {
    /// Numeric value from the DNA/RNA enum (None only for separator rows).
    pub value: Option<i32>,
    /// C expression the value came from, kept for traceability.
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// RNA property (or function parameter) definition metadata.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    /// Builder kind: bool, int, float, string, enum, pointer, collection, *_array.
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// DNA field name, empty when the property is purely computed.
    pub sdna: &'static str,
    /// DNA flag/bit expression for boolean properties, empty otherwise.
    pub sdna_flag: &'static str,
    pub subtype: &'static str,
    /// Array dimensions as written upstream, empty for scalars.
    pub array_dims: &'static str,
    pub range: Option<(f64, f64)>,
    pub range_raw: &'static str,
    pub soft_range: Option<(f64, f64)>,
    pub soft_range_raw: &'static str,
    pub default_raw: &'static str,
    pub step: &'static str,
    pub precision: &'static str,
    pub maxlength: &'static str,
    /// Remaining builder modifiers, e.g. "editable(false)", "never_null",
    /// "function_output", "lib_overridable_define".
    pub flags: &'static [&'static str],
    /// Positional get/set/length/lookup callback names ("" = none).
    pub funcs: &'static [&'static str],
    /// Update callback arguments as written upstream.
    pub update: &'static str,
    /// Enum item table name for enum properties.
    pub enum_items: &'static str,
    pub struct_type: &'static str,
    pub translation_context: &'static str,
    pub icon: &'static str,
}

/// RNA function definition on a struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuncDef {
    pub identifier: &'static str,
    pub call: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub params: &'static [PropDef],
}

/// RNA struct definition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub icon: &'static str,
    pub refine_func: &'static str,
    pub path_func: &'static str,
    pub flags: &'static [&'static str],
    /// Shared definition helpers applied to this struct, with arguments.
    pub common: &'static [&'static str],
    pub properties: &'static [PropDef],
    pub functions: &'static [FuncDef],
}

/// Look a struct definition up by RNA name.
pub fn struct_def(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

/// Look a property definition up on a struct by identifier.
pub fn property_def(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    struct_def(struct_name)?.properties.iter().find(|p| p.identifier == identifier)
}

/// Clamp `value` into a property hard range when one is defined.
pub fn clamp_to_range(prop: &PropDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

/// Find an enum item by identifier in a table.
pub fn enum_item<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

/// Enum items from `rna_enum_pointcloud_type_items_data`.
pub const RNA_ENUM_POINTCLOUD_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "int(PointCloudType::Points)", identifier: "POINTS", icon: "", name: "Points", description: "Simple point cloud represented by points with position and radius" },
    EnumItem { value: Some(1), value_expr: "int(PointCloudType::GSplat)", identifier: "GAUSSIAN_SPLAT", icon: "", name: "3D Gaussian Splat", description: "A point cloud that represents the original 3D Gaussian Splats technique" },
];

/// All RNA structs defined by this file, in source order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "Point",
        base: None,
        label: "Point",
        description: "Point in a point cloud",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "rna_Point_path",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "co",
                kind: "float_array",
                label: "Location",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_TRANSLATION",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["rna_Point_location_get", "rna_Point_location_set"],
                update: "rna_PointCloud_update_data",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "radius",
                kind: "float",
                label: "Radius",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_DISTANCE",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["rna_Point_radius_get", "rna_Point_radius_set"],
                update: "rna_PointCloud_update_data",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "index",
                kind: "int",
                label: "Index",
                description: "Index of this point",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_UNSIGNED",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Point_index_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "PointCloud",
        base: Some("ID"),
        label: "Point Cloud",
        description: "Point cloud data-block",
        sdna: "",
        icon: "ICON_POINTCLOUD_DATA",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &["rna_def_attributes_common(srna, AttributeOwnerType::PointCloud)", "rna_def_animdata_common(srna)"],
        properties: &[
            PropDef {
                identifier: "points",
                kind: "collection",
                label: "Points",
                description: "",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["override_ignore"],
                funcs: &["rna_PointCloud_points_begin", "rna_iterator_array_next", "rna_iterator_array_end", "rna_iterator_array_get", "rna_PointCloud_points_length", "rna_PointCloud_points_lookup_int"],
                update: "",
                enum_items: "",
                struct_type: "Point",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "materials",
                kind: "collection",
                label: "Materials",
                description: "",
                sdna: "mat",
                sdna_flag: "\"totcol\"",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["srna:IDMaterials"],
                funcs: &["", "", "", "", "", "", "", "rna_IDMaterials_assign_int"],
                update: "",
                enum_items: "",
                struct_type: "Material",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "type",
                kind: "enum",
                label: "Type",
                description: "Representation type of the pointcloud",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "rna_PointCloud_update_data",
                enum_items: "rna_enum_pointcloud_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
            FuncDef {
                identifier: "resize",
                call: "rna_PointCloud_resize",
                description: "",
                flags: &[],
                params: &[
                    PropDef {
                        identifier: "size",
                        kind: "int",
                        label: "Size",
                        description: "New number of points",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "0, INT_MAX",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
        ],
    },
];

// ---------------------------------------------------------------------------
// Local stand-in model: PointCloud data-block, its points and the runtime
// accessors the definitions above bind to. Depsgraph tagging and window
// notifiers are recorded as events for the host to deliver.
// ---------------------------------------------------------------------------

/// `PointCloudType::Points` (DNA_pointcloud_types.h).
pub const POINTCLOUD_TYPE_POINTS: i32 = 0;
/// `PointCloudType::GSplat` (DNA_pointcloud_types.h).
pub const POINTCLOUD_TYPE_GSPLAT: i32 = 1;
/// Radius given to points that have no radius attribute value yet.
pub const DEFAULT_POINT_RADIUS: f32 = 0.01;

/// Stand-in for the DNA `PointCloud` data-block. The `position` and
/// `radius` point attributes are stored directly; other attributes and
/// materials are kept by name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PointCloud {
    pub positions: Vec<[f32; 3]>,
    pub radii: Vec<f32>,
    /// `PointCloudType` value, exposed as the `type` enum property.
    pub pointcloud_type: i32,
    /// Material slot names (`materials` collection, `mat`/`totcol` in DNA).
    pub materials: Vec<Option<String>>,
    /// User count of the data-block; update tagging is skipped at zero,
    /// matching the importer fast path in the update callback.
    pub users: i32,
    /// Recorded depsgraph/notifier effects, in order.
    pub events: Vec<String>,
}

impl PointCloud {
    pub fn new() -> Self {
        Self::default()
    }

    /// `rna_PointCloud_points_length`: the `totpoint` count.
    pub fn points_length(&self) -> usize {
        self.positions.len()
    }

    /// `rna_PointCloud_points_lookup_int`: index into the `points`
    /// collection, `None` when out of range.
    pub fn points_lookup_int(&self, index: i32) -> Option<usize> {
        if index < 0 || index as usize >= self.positions.len() {
            None
        } else {
            Some(index as usize)
        }
    }

    /// `rna_Point_index_get`: a point's index is its offset in the
    /// position attribute, which is exactly the stored index here.
    pub fn point_index(&self, point: usize) -> Option<i32> {
        if point < self.positions.len() {
            Some(point as i32)
        } else {
            None
        }
    }

    /// `rna_Point_location_get` (`co` property).
    pub fn point_location(&self, point: usize) -> Option<[f32; 3]> {
        self.positions.get(point).copied()
    }

    /// `rna_Point_location_set`, followed by the `co` update callback.
    pub fn set_point_location(&mut self, point: usize, value: [f32; 3]) -> bool {
        match self.positions.get_mut(point) {
            Some(slot) => {
                *slot = value;
                self.update_data();
                true
            }
            None => false,
        }
    }

    /// `rna_Point_radius_get`: missing radius values read as the
    /// attribute default.
    pub fn point_radius(&self, point: usize) -> Option<f32> {
        if point >= self.positions.len() {
            return None;
        }
        Some(self.radii.get(point).copied().unwrap_or(DEFAULT_POINT_RADIUS))
    }

    /// `rna_Point_radius_set`, followed by the `radius` update callback.
    pub fn set_point_radius(&mut self, point: usize, value: f32) -> bool {
        if point >= self.positions.len() {
            return false;
        }
        if self.radii.len() < self.positions.len() {
            self.radii.resize(self.positions.len(), DEFAULT_POINT_RADIUS);
        }
        self.radii[point] = value;
        self.update_data();
        true
    }

    /// `rna_Point_path`: `points[<index>]`.
    pub fn point_path(&self, point: usize) -> Option<String> {
        self.point_index(point).map(|index| format!("points[{index}]"))
    }

    /// `rna_PointCloud_update_data`: tag the data-block for update and
    /// notify geometry listeners, unless nobody uses it yet.
    pub fn update_data(&mut self) {
        if self.users > 0 {
            self.events.push("DEG_id_tag_update(0)".to_string());
            self.events.push("WM_main_add_notifier(NC_GEOM|ND_DATA)".to_string());
        }
    }

    /// `rna_PointCloud_resize` / `pointcloud_resize`: growing fills new
    /// points with default attribute values, shrinking truncates. A
    /// same-size resize is a no-op.
    pub fn resize(&mut self, size: usize) {
        if size == self.positions.len() {
            return;
        }
        self.positions.resize(size, [0.0; 3]);
        self.radii.resize(size, DEFAULT_POINT_RADIUS);
    }

    /// Set the `type` enum property, then run its update callback.
    /// Returns false for values outside the enum table.
    pub fn set_type(&mut self, value: i32) -> bool {
        if enum_item(RNA_ENUM_POINTCLOUD_TYPE_ITEMS_DATA, match value {
            POINTCLOUD_TYPE_POINTS => "POINTS",
            POINTCLOUD_TYPE_GSPLAT => "GAUSSIAN_SPLAT",
            _ => return false,
        })
        .is_none()
        {
            return false;
        }
        self.pointcloud_type = value;
        self.update_data();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions_cover_point_and_pointcloud() {
        let point = struct_def("Point").unwrap();
        assert_eq!(point.path_func, "rna_Point_path");
        let co = property_def("Point", "co").unwrap();
        assert_eq!(co.kind, "float_array");
        assert_eq!(co.array_dims, "3");
        assert_eq!(co.subtype, "PROP_TRANSLATION");
        assert_eq!(co.update, "rna_PointCloud_update_data");
        let index = property_def("Point", "index").unwrap();
        assert!(index.flags.contains(&"editable(false)"));
        let cloud = struct_def("PointCloud").unwrap();
        assert_eq!(cloud.base, Some("ID"));
        assert!(cloud.common.iter().any(|c| c.starts_with("rna_def_attributes_common")));
        assert!(cloud.common.iter().any(|c| c.starts_with("rna_def_animdata_common")));
        let resize = cloud.functions.iter().find(|f| f.identifier == "resize").unwrap();
        assert_eq!(resize.call, "rna_PointCloud_resize");
        assert_eq!(resize.params[0].range_raw, "0, INT_MAX");
    }

    #[test]
    fn enum_values_match_dna() {
        assert_eq!(enum_item(RNA_ENUM_POINTCLOUD_TYPE_ITEMS_DATA, "POINTS").unwrap().value, Some(0));
        assert_eq!(
            enum_item(RNA_ENUM_POINTCLOUD_TYPE_ITEMS_DATA, "GAUSSIAN_SPLAT").unwrap().value,
            Some(1)
        );
    }

    #[test]
    fn resize_lookup_and_accessors() {
        let mut cloud = PointCloud::new();
        cloud.users = 1;
        cloud.resize(3);
        assert_eq!(cloud.points_length(), 3);
        assert_eq!(cloud.points_lookup_int(2), Some(2));
        assert_eq!(cloud.points_lookup_int(3), None);
        assert_eq!(cloud.points_lookup_int(-1), None);
        assert_eq!(cloud.point_path(1).unwrap(), "points[1]");
        assert_eq!(cloud.point_radius(0), Some(DEFAULT_POINT_RADIUS));
        assert!(cloud.set_point_location(1, [1.0, 2.0, 3.0]));
        assert_eq!(cloud.point_location(1), Some([1.0, 2.0, 3.0]));
        assert!(cloud.set_point_radius(1, 0.5));
        assert_eq!(cloud.point_radius(1), Some(0.5));
        assert!(!cloud.set_point_location(9, [0.0; 3]));
        // Two update callbacks, each tagging + notifying.
        assert_eq!(cloud.events.len(), 4);
        cloud.resize(1);
        assert_eq!(cloud.points_length(), 1);
        cloud.resize(1);
        assert_eq!(cloud.points_length(), 1);
    }

    #[test]
    fn update_skipped_without_users_and_type_validated() {
        let mut cloud = PointCloud::new();
        cloud.resize(1);
        assert!(cloud.set_point_radius(0, 2.0));
        assert!(cloud.events.is_empty());
        assert!(cloud.set_type(POINTCLOUD_TYPE_GSPLAT));
        assert_eq!(cloud.pointcloud_type, 1);
        assert!(!cloud.set_type(7));
        assert_eq!(cloud.pointcloud_type, 1);
    }
}
