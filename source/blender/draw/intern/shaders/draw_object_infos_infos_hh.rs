//! Rust conversion of the upstream shader create-info declarations in
//! `source/blender/draw/intern/shaders/draw_object_infos_infos.hh`.
//!
//! Upstream these are macro blocks the GPU layer expands into shader
//! create-info records. Here each block becomes one typed [`CreateInfo`]
//! record: its name, preprocessor defines, typedef sources, buffer/sampler
//! bindings (slot expression, type, member name, access/frequency),
//! interface varyings and the other create-infos it pulls in. A backend can
//! resolve a shader's full requirement set with [`resolve`], which walks
//! `additional_info` transitively and reports unknown names instead of
//! silently dropping them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_object_infos_infos.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 96;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Files the original includes, in source order.
pub const INCLUDES: &[&str] = &[
    "draw_defines.hh",
    "gpu_shader_create_info.hh",
];

/// Kind of a create-info resource declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceKind {
    UniformBuffer,
    StorageBuffer,
    Sampler,
    VertexOut,
    GeometryOut,
    FragmentOut,
    Builtins,
}

/// One resource declaration inside a create-info block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resource {
    pub kind: ResourceKind,
    /// Slot expression (number or named slot), empty for varyings/builtins.
    pub slot: &'static str,
    /// Declared type or interface name.
    pub type_name: &'static str,
    /// Member name in the shader, empty when not applicable.
    pub member: &'static str,
    /// Access mode or update frequency as declared, empty when absent.
    pub qualifier: &'static str,
}

/// One shader create-info block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreateInfo {
    pub name: &'static str,
    pub defines: &'static [&'static str],
    pub typedef_sources: &'static [&'static str],
    pub resources: &'static [Resource],
    pub additional_info: &'static [&'static str],
}

/// Every create-info block declared in the original, in source order.
pub const CREATE_INFOS: &[CreateInfo] = &[
    CreateInfo {
        name: "draw_volume_infos",
        defines: &["VOLUME_INFO_LIB"],
        typedef_sources: &["draw_shader_shared.hh"],
        resources: &[
            Resource { kind: ResourceKind::UniformBuffer, slot: "DRW_VOLUME_UBO_SLOT", type_name: "VolumeInfos", member: "drw_volume", qualifier: "BATCH" },
        ],
        additional_info: &[],
    },
    CreateInfo {
        name: "draw_curves_infos",
        defines: &[],
        typedef_sources: &["draw_shader_shared.hh"],
        resources: &[
            Resource { kind: ResourceKind::UniformBuffer, slot: "DRW_OBJ_DATA_INFO_UBO_SLOT", type_name: "CurvesInfos", member: "drw_curves", qualifier: "BATCH" },
        ],
        additional_info: &[],
    },
    CreateInfo {
        name: "draw_layer_attributes",
        defines: &["VLATTR_LIB"],
        typedef_sources: &["draw_shader_shared.hh"],
        resources: &[
            Resource { kind: ResourceKind::UniformBuffer, slot: "DRW_LAYER_ATTR_UBO_SLOT", type_name: "LayerAttribute", member: "drw_layer_attrs[DRW_RESOURCE_CHUNK_LEN]", qualifier: "BATCH" },
        ],
        additional_info: &[],
    },
    CreateInfo {
        name: "draw_object_infos",
        defines: &["OBINFO_LIB"],
        typedef_sources: &["draw_shader_shared.hh"],
        resources: &[
            Resource { kind: ResourceKind::StorageBuffer, slot: "DRW_OBJ_INFOS_SLOT", type_name: "ObjectInfos", member: "drw_infos[]", qualifier: "read" },
        ],
        additional_info: &[],
    },
    CreateInfo {
        name: "draw_object_attributes",
        defines: &["OBATTR_LIB"],
        typedef_sources: &[],
        resources: &[
            Resource { kind: ResourceKind::StorageBuffer, slot: "DRW_OBJ_ATTR_SLOT", type_name: "ObjectAttribute", member: "drw_attrs[]", qualifier: "read" },
        ],
        additional_info: &["draw_object_infos"],
    },
    CreateInfo {
        name: "draw_mesh",
        defines: &[],
        typedef_sources: &[],
        resources: &[],
        additional_info: &["draw_modelmat"],
    },
    CreateInfo {
        name: "draw_curves",
        defines: &["CURVES_SHADER", "DRW_HAIR_INFO"],
        typedef_sources: &[],
        resources: &[
            Resource { kind: ResourceKind::Sampler, slot: "0", type_name: "samplerBuffer", member: "curves_pos_rad_buf", qualifier: "BATCH" },
            Resource { kind: ResourceKind::Sampler, slot: "1", type_name: "isamplerBuffer", member: "curves_indirection_buf", qualifier: "BATCH" },
        ],
        additional_info: &[],
    },
    CreateInfo {
        name: "draw_pointcloud",
        defines: &["POINTCLOUD_SHADER", "DRW_POINTCLOUD_INFO"],
        typedef_sources: &[],
        resources: &[
            Resource { kind: ResourceKind::Sampler, slot: "0", type_name: "samplerBuffer", member: "ptcloud_pos_rad_tx", qualifier: "BATCH" },
        ],
        additional_info: &["draw_object_infos"],
    },
    CreateInfo {
        name: "draw_volume",
        defines: &[],
        typedef_sources: &[],
        resources: &[],
        additional_info: &["draw_modelmat"],
    },
    CreateInfo {
        name: "draw_gpencil",
        defines: &["DRW_GPENCIL_INFO"],
        typedef_sources: &["gpencil_shader_shared.hh"],
        resources: &[
            Resource { kind: ResourceKind::Sampler, slot: "0", type_name: "samplerBuffer", member: "gp_pos_tx", qualifier: "" },
            Resource { kind: ResourceKind::Sampler, slot: "1", type_name: "samplerBuffer", member: "gp_col_tx", qualifier: "" },
        ],
        additional_info: &["draw_resource_id_varying", "draw_view", "draw_object_infos"],
    },
];

/// Named shader interfaces declared in the original as
/// `(info name, interface name, flat members)`.
pub const INTERFACES: &[(&str, &str, &[&str])] = &[];

/// Look up a create-info by name.
pub fn create_info(name: &str) -> Option<&'static CreateInfo> {
    CREATE_INFOS.iter().find(|info| info.name == name)
}

/// Resolve `name` plus everything it pulls in through `additional_info`,
/// depth-first, each info once, dependencies after their dependents.
/// Unknown names are returned in the error list, in encounter order.
pub fn resolve(name: &str) -> Result<Vec<&'static CreateInfo>, Vec<String>> {
    fn visit(
        name: &str,
        out: &mut Vec<&'static CreateInfo>,
        unknown: &mut Vec<String>,
    ) {
        if out.iter().any(|info| info.name == name) {
            return;
        }
        match create_info(name) {
            Some(info) => {
                out.push(info);
                for dep in info.additional_info {
                    visit(dep, out, unknown);
                }
            }
            None => {
                if !unknown.iter().any(|u| u == name) {
                    unknown.push(name.to_string());
                }
            }
        }
    }
    let mut out = Vec::new();
    let mut unknown = Vec::new();
    visit(name, &mut out, &mut unknown);
    if unknown.is_empty() {
        Ok(out)
    } else {
        Err(unknown)
    }
}

/// All preprocessor defines a resolved shader ends up with, deduplicated.
pub fn all_defines(name: &str) -> Result<Vec<&'static str>, Vec<String>> {
    let infos = resolve(name)?;
    let mut defines: Vec<&'static str> = Vec::new();
    for info in infos {
        for define in info.defines {
            if !defines.contains(define) {
                defines.push(define);
            }
        }
    }
    Ok(defines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique_and_lookup_works() {
        for (i, info) in CREATE_INFOS.iter().enumerate() {
            assert_eq!(create_info(info.name), Some(info));
            assert!(CREATE_INFOS[..i].iter().all(|o| o.name != info.name));
        }
        assert_eq!(create_info("no_such_info"), None);
    }

    #[test]
    fn resolve_reports_unknown_names() {
        assert!(resolve("no_such_info").is_err());
        if let Some(first) = CREATE_INFOS.first() {
            // Locally declared dependencies resolve; external ones are named.
            match resolve(first.name) {
                Ok(infos) => assert_eq!(infos[0].name, first.name),
                Err(unknown) => assert!(!unknown.is_empty()),
            }
        }
    }

    #[test]
    fn defines_are_deduplicated() {
        if let Some(first) = CREATE_INFOS.first() {
            if let Ok(defines) = all_defines(first.name) {
                let mut sorted = defines.clone();
                sorted.sort_unstable();
                sorted.dedup();
                assert_eq!(sorted.len(), defines.len());
            }
        }
    }
}
