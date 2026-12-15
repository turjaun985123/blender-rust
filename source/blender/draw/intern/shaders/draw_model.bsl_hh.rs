//! Rust conversion of the upstream draw shader module `source/blender/draw/intern/shaders/draw_model.bsl.hh`.
//!
//! The shader program itself is carried verbatim (comments removed) in
//! [`SHADER_SOURCE`], exactly as a host program would embed it for the GPU
//! backend compiler. Around it this module records, as typed host-side data,
//! everything the surrounding engine needs to wire the shader up: its include
//! dependencies, declared types and functions, resource bindings with their
//! slot expressions and access modes, preprocessor/constant definitions and
//! its entry points per stage. No GPU call is made here; a backend consumes
//! [`descriptor`] plus [`SHADER_SOURCE`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_model.bsl.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 112;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Short module name derived from the original file name.
pub const MODULE_NAME: &str = "draw_model";
/// Human-readable summary of the stages this module provides.
pub const STAGES: &str = "library module: no entry point, included by other shaders";

/// Files the shader includes, in source order.
pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
    "draw_shader_shared.hh",
];
/// Types (structs/classes/enums) declared by the shader.
pub const STRUCTS: &[&str] = &[
    "ID",
    "Resource",
    "ResourceCustomID",
    "Model",
    "Infos",
    "Attributes",
];
/// Functions declared or defined by the shader, in first-appearance order.
pub const FUNCTIONS: &[&str] = &[
    "get",
    "get_custom_id",
];
/// Preprocessor and constant definitions as `(name, value-expression)` pairs.
pub const DEFINITIONS: &[(&str, &str)] = &[];
/// Enumerator names declared by the shader, if any.
pub const ENUMERATORS: &[&str] = &[];

/// How a shader resource is bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingKind {
    Uniform,
    Storage,
    Sampler,
    PushConstant,
    CompilationConstant,
    SpecializationConstant,
}

/// One resource binding declared in the shader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding {
    pub kind: BindingKind,
    /// Slot expression as written in the source (a number or a named slot).
    pub slot: &'static str,
    /// Access qualifier (`read`, `write`, `read_write`) or empty.
    pub access: &'static str,
    /// Declared member name the binding applies to, if identifiable.
    pub member: &'static str,
}

/// Every resource binding declared in the shader, in source order.
pub const BINDINGS: &[Binding] = &[
    Binding { kind: BindingKind::Storage, slot: "DRW_RESOURCE_ID_SLOT", access: "read", member: "res_id_buf" },
    Binding { kind: BindingKind::Storage, slot: "DRW_RESOURCE_ID_SLOT", access: "read", member: "res_id_with_custom_id_buf" },
    Binding { kind: BindingKind::Storage, slot: "DRW_OBJ_MAT_SLOT", access: "read", member: "drw_matrix_buf" },
    Binding { kind: BindingKind::Storage, slot: "DRW_OBJ_INFOS_SLOT", access: "read", member: "drw_infos" },
    Binding { kind: BindingKind::Storage, slot: "DRW_OBJ_ATTR_SLOT", access: "read", member: "drw_attrs" },
];

/// Shader stage of an entry point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Vertex,
    Fragment,
    Compute,
}

/// One entry point of the shader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryPoint {
    pub stage: Stage,
    pub name: &'static str,
    /// `local_size` expression for compute entries, empty otherwise.
    pub local_size: &'static str,
}

/// Every entry point declared in the shader (empty for library modules).
pub const ENTRY_POINTS: &[EntryPoint] = &[];

/// The shader source, comments removed, ready for a backend compiler.
pub const SHADER_SOURCE: &str = r##"
#pragma once

#include "gpu_shader_compat.hh"

#include "draw_shader_shared.hh"

namespace draw {

struct ID {
  uint raw_id;

  template<int view_count> uint view_id() const
  {
    
    return raw_id & ~(0xFFFFFFFFu << ((view_count > 32) ? 6 :
                                      (view_count > 16) ? 5 :
                                      (view_count > 8)  ? 4 :
                                      (view_count > 4)  ? 3 :
                                      (view_count > 2)  ? 2 :
                                      (view_count > 1)  ? 1 :
                                                          0));
  }

  template<int view_count> uint resource_id() const
  {
    return raw_id >> ((view_count > 32) ? 6 :
                      (view_count > 16) ? 5 :
                      (view_count > 8)  ? 4 :
                      (view_count > 4)  ? 3 :
                      (view_count > 2)  ? 2 :
                      (view_count > 1)  ? 1 :
                                          0);
  }
};

template uint ID::view_id<1>() const;
template uint ID::view_id<64>() const;
template uint ID::resource_id<1>() const;
template uint ID::resource_id<64>() const;

struct Resource {
  [[storage(DRW_RESOURCE_ID_SLOT, read)]] const uint (&res_id_buf)[];

  
  ID get(int instance_index) const
  {
    uint raw = res_id_buf[instance_index];
    return {raw};
  }
};

struct ResourceCustomID {
  [[storage(DRW_RESOURCE_ID_SLOT, read)]] const uint2 (&res_id_with_custom_id_buf)[];

  
  ID get(int instance_index) const
  {
    return {res_id_with_custom_id_buf[instance_index].x};
  }

  
  uint get_custom_id(int instance_index) const
  {
    return res_id_with_custom_id_buf[instance_index].y;
  }
};

struct Model {
  [[storage(DRW_OBJ_MAT_SLOT, read)]] const ObjectMatrices (&drw_matrix_buf)[];

  
  ObjectMatrices get(uint resource_id) const
  {
    return drw_matrix_buf[resource_id];
  }
};

struct Infos {
  [[storage(DRW_OBJ_INFOS_SLOT, read)]] const ObjectInfos (&drw_infos)[];

  
  ObjectInfos get(uint resource_id) const
  {
    return drw_infos[resource_id];
  }
};

struct Attributes {
  [[storage(DRW_OBJ_ATTR_SLOT, read)]] const ObjectAttribute (&drw_attrs)[];

  float4 get(ObjectInfos infos, const uint attr_hash) const
  {
    uint index = infos.object_attrs_offset;
    for (uint i = 0; i < infos.object_attrs_len; i++, index++) {
      ObjectAttribute attr = drw_attrs[index];
      if (attr.hash_code == attr_hash) {
        return float4(attr.data_x, attr.data_y, attr.data_z, attr.data_w);
      }
    }
    return float4(0.0f);
  }
};

}
##";

/// Host-side descriptor bundling the module's wiring metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShaderDescriptor {
    pub name: &'static str,
    pub stages: &'static str,
    pub includes: &'static [&'static str],
    pub bindings: &'static [Binding],
    pub entry_points: &'static [EntryPoint],
    pub source: &'static str,
}

/// Descriptor for this shader module.
pub fn descriptor() -> ShaderDescriptor {
    ShaderDescriptor {
        name: MODULE_NAME,
        stages: STAGES,
        includes: INCLUDES,
        bindings: BINDINGS,
        entry_points: ENTRY_POINTS,
        source: SHADER_SOURCE,
    }
}

/// Bindings of one kind, in declaration order.
pub fn bindings_of_kind(kind: BindingKind) -> Vec<&'static Binding> {
    BINDINGS.iter().filter(|b| b.kind == kind).collect()
}

/// Entry point with the given name, if this module declares it.
pub fn entry_point(name: &str) -> Option<&'static EntryPoint> {
    ENTRY_POINTS.iter().find(|e| e.name == name)
}

/// Value expression of a definition by name, if present.
pub fn definition(name: &str) -> Option<&'static str> {
    DEFINITIONS.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

/// Number of work-groups needed to cover `items` with groups of `group_size`.
/// Returns 0 for an empty range; a zero group size is treated as 1 so the
/// caller never divides by zero on a malformed dispatch.
pub fn work_groups(items: u32, group_size: u32) -> u32 {
    let group = group_size.max(1);
    items.div_ceil(group)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_and_descriptor_agree() {
        let d = descriptor();
        assert_eq!(d.name, MODULE_NAME);
        assert!(!d.source.is_empty());
        assert_eq!(d.bindings.len(), BINDINGS.len());
        assert_eq!(d.entry_points.len(), ENTRY_POINTS.len());
    }

    #[test]
    fn declared_names_appear_in_source() {
        for name in STRUCTS {
            assert!(SHADER_SOURCE.contains(name), "type {name} missing");
        }
        for entry in ENTRY_POINTS {
            assert!(SHADER_SOURCE.contains(entry.name));
            assert_eq!(entry_point(entry.name), Some(entry));
        }
    }

    #[test]
    fn binding_kinds_partition_all_bindings() {
        let total: usize = [
            BindingKind::Uniform,
            BindingKind::Storage,
            BindingKind::Sampler,
            BindingKind::PushConstant,
            BindingKind::CompilationConstant,
            BindingKind::SpecializationConstant,
        ]
        .iter()
        .map(|k| bindings_of_kind(*k).len())
        .sum();
        assert_eq!(total, BINDINGS.len());
    }

    #[test]
    fn work_group_math() {
        assert_eq!(work_groups(0, 64), 0);
        assert_eq!(work_groups(64, 64), 1);
        assert_eq!(work_groups(65, 64), 2);
        assert_eq!(work_groups(10, 0), 10);
    }
}
