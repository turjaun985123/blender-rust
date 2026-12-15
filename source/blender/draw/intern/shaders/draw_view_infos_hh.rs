//! Rust conversion of the upstream shader create-info declarations in
//! `source/blender/draw/intern/shaders/draw_view_infos.hh`.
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
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_view_infos.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 117;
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
        name: "draw_resource_id_varying",
        defines: &["RESOURCE_ID_VARYING"],
        typedef_sources: &[],
        resources: &[
            Resource { kind: ResourceKind::VertexOut, slot: "", type_name: "draw_resource_id_iface", member: "", qualifier: "" },
            Resource { kind: ResourceKind::GeometryOut, slot: "", type_name: "draw_resource_id_iface", member: "", qualifier: "" },
        ],
        additional_info: &[],
    },
    CreateInfo {
        name: "draw_resource_id",
        defines: &[],
        typedef_sources: &[],
        resources: &[
            Resource { kind: ResourceKind::StorageBuffer, slot: "DRW_RESOURCE_ID_SLOT", type_name: "uint", member: "res_id_buf[]", qualifier: "read" },
        ],
        additional_info: &[],
    },
    CreateInfo {
        name: "draw_resource_with_custom_id",
        defines: &["WITH_CUSTOM_IDS"],
        typedef_sources: &[],
        resources: &[
            Resource { kind: ResourceKind::StorageBuffer, slot: "DRW_RESOURCE_ID_SLOT", type_name: "uint2", member: "res_id_with_custom_id_buf[]", qualifier: "read" },
        ],
        additional_info: &[],
    },
    CreateInfo {
        name: "draw_modelmat_common",
        defines: &["DRAW_MODELMAT_CREATE_INFO"],
        typedef_sources: &["draw_shader_shared.hh"],
        resources: &[
            Resource { kind: ResourceKind::StorageBuffer, slot: "DRW_OBJ_MAT_SLOT", type_name: "ObjectMatrices", member: "drw_matrix_buf[]", qualifier: "read" },
        ],
        additional_info: &[],
    },
    CreateInfo {
        name: "draw_modelmat",
        defines: &[],
        typedef_sources: &[],
        resources: &[],
        additional_info: &["draw_modelmat_common", "draw_resource_id"],
    },
    CreateInfo {
        name: "draw_modelmat_with_custom_id",
        defines: &[],
        typedef_sources: &[],
        resources: &[],
        additional_info: &["draw_modelmat_common", "draw_resource_with_custom_id"],
    },
    CreateInfo {
        name: "draw_view",
        defines: &["DRAW_VIEW_CREATE_INFO"],
        typedef_sources: &["draw_shader_shared.hh"],
        resources: &[
            Resource { kind: ResourceKind::UniformBuffer, slot: "DRW_VIEW_UBO_SLOT", type_name: "ViewMatrices", member: "view_buf[64]", qualifier: "PASS" },
        ],
        additional_info: &[],
    },
    CreateInfo {
        name: "draw_view_culling",
        defines: &["DRW_VIEW_CULLING_INFO"],
        typedef_sources: &["draw_shader_shared.hh"],
        resources: &[
            Resource { kind: ResourceKind::UniformBuffer, slot: "DRW_VIEW_CULLING_UBO_SLOT", type_name: "ViewCullingData", member: "drw_view_culling_buf[64]", qualifier: "" },
        ],
        additional_info: &[],
    },
    CreateInfo {
        name: "drw_clipped",
        defines: &["USE_WORLD_CLIP_PLANES"],
        typedef_sources: &[],
        resources: &[
            Resource { kind: ResourceKind::UniformBuffer, slot: "DRW_CLIPPING_UBO_SLOT", type_name: "float4", member: "drw_clipping_[6]", qualifier: "PASS" },
            Resource { kind: ResourceKind::Builtins, slot: "", type_name: "BuiltinBits::CLIP_DISTANCES", member: "", qualifier: "" },
        ],
        additional_info: &[],
    },
];

/// Named shader interfaces declared in the original as
/// `(info name, interface name, flat members)`.
pub const INTERFACES: &[(&str, &str, &[&str])] = &[
    ("draw_resource_id_iface", "drw_ResourceID_iface", &["resource_id"]),
];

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
