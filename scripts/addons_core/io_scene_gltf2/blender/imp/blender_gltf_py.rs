//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Main glTF import driver: conversion functions, pre-compute, pointer dispatch.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/blender_gltf.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 722;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy scene/material/image creation, cProfile profiling and mathutils types omitted (coordinate conversion, pre-compute state, pointer dispatch table, shape-key naming and variant setup modelled over plain data)";

pub const HOOK_BEFORE: &str = "gather_import_gltf_before_hook";
pub const DEBUG_NO_CONVERT: i64 = 100;
pub const DEBUG_PROFILE: i64 = 102;
pub const MATERIAL_EXT_ANIMATED: &[&str] = &[
    "KHR_materials_emissive_strength", "KHR_materials_iridescence",
    "KHR_materials_volume", "KHR_materials_ior",
    "KHR_materials_transmission", "KHR_materials_clearcoat",
    "KHR_materials_sheen", "KHR_materials_specular",
    "KHR_materials_anisotropy", "KHR_materials_dispersion",
];
pub const MATERIAL_EXT_TEXTURES: &[(&str, &str)] = &[
    ("KHR_materials_volume", "thicknessTexture"),
    ("KHR_materials_transmission", "transmissionTexture"),
    ("KHR_materials_specular", "specularTexture"),
    ("KHR_materials_specular", "specularColorTexture"),
    ("KHR_materials_sheen", "sheenColorTexture"),
    ("KHR_materials_sheen", "sheenRoughnessTexture"),
    ("KHR_materials_clearcoat", "clearcoatTexture"),
    ("KHR_materials_clearcoat", "clearcoatRoughnessTexture"),
    ("KHR_materials_clearcoat", "clearcoatNormalTexture"),
    ("KHR_materials_anisotropy", "anisotropyTexture"),
    ("KHR_materials_iridescence", "iridescenceTexture"),
    ("KHR_materials_iridescence", "iridescenceThicknessTexture"),
];

/// Y-up glTF to Z-up Blender conversion. `unit` is Blender units per
/// metre (1 / scene unit scale); debug value 100 disables conversion.
#[derive(Debug, Clone, Copy)]
pub struct ConvertFunctions { pub unit: f64, pub convert: bool }
impl ConvertFunctions {
    pub fn new(debug_value: i64, scene_unit_scale: f64) -> Self {
        Self { unit: 1.0 / scene_unit_scale, convert: debug_value != DEBUG_NO_CONVERT }
    }
    /// (x, y, z) -> unit * (x, -z, y).
    pub fn convert_loc(&self, x: [f64; 3]) -> [f64; 3] {
        if self.convert { [self.unit * x[0], -self.unit * x[2], self.unit * x[1]] }
        else { x }
    }
    /// glTF quat (x,y,z,w) -> Blender (w,x,-z,y).
    pub fn convert_quat(&self, q: [f64; 4]) -> [f64; 4] {
        if self.convert { [q[3], q[0], -q[2], q[1]] } else { [q[3], q[0], q[1], q[2]] }
    }
    pub fn convert_scale(&self, s: [f64; 3]) -> [f64; 3] {
        if self.convert { [s[0], s[2], s[1]] } else { s }
    }
    /// Column-major glTF matrix to row-major Blender matrix rows.
    pub fn convert_matrix(&self, m: &[f64; 16]) -> [[f64; 4]; 4] {
        if self.convert {
            let u = self.unit;
            [[m[0], -m[8], m[4], m[12] * u],
             [-m[2], m[10], -m[6], -m[14] * u],
             [m[1], -m[9], m[5], m[13] * u],
             [m[3] / u, -m[11] / u, m[7] / u, m[15]]]
        } else {
            [[m[0], m[4], m[8], m[12]],
             [m[1], m[5], m[9], m[13]],
             [m[2], m[6], m[10], m[14]],
             [m[3], m[7], m[11], m[15]]]
        }
    }
    pub fn convert_locs_batch(&self, locs: &mut [[f64; 3]]) {
        if !self.convert { return; }
        for l in locs.iter_mut() { *l = self.convert_loc(*l); }
    }
    pub fn convert_normals_batch(&self, normals: &mut [[f64; 3]]) {
        if !self.convert { return; }
        for n in normals.iter_mut() { *n = [n[0], -n[2], n[1]]; }
    }
    pub fn convert_quats_batch(&self, quats: &mut [[f64; 4]]) {
        for q in quats.iter_mut() { *q = self.convert_quat(*q); }
    }
    pub fn convert_scales_batch(&self, scales: &mut [[f64; 3]]) {
        if !self.convert { return; }
        for s in scales.iter_mut() { *s = self.convert_scale(*s); }
    }
    /// Extra rotation carrying Blender camera/light axes to glTF axes
    /// after the Y-up conversion: 90 degrees about X. None when
    /// conversion is disabled.
    pub fn camera_correction(&self) -> Option<[f64; 4]> {
        if self.convert {
            let h = std::f64::consts::FRAC_1_SQRT_2;
            Some([h, h, 0.0, 0.0])
        } else { None }
    }
}

/// Unique track/shape-key naming (find_unused_name equivalent):
/// appends .001, .002, ... until unused.
pub fn find_unused_name(used: &std::collections::HashSet<String>, desired: &str) -> String {
    if !used.contains(desired) { return desired.to_string(); }
    for i in 1.. {
        let candidate = format!("{desired}.{i:03}");
        if !used.contains(&candidate) { return candidate; }
    }
    unreachable!()
}

/// Animation track names: desired name or Anim_<idx>, made unique.
pub fn track_names(names: &[Option<String>]) -> Vec<String> {
    let mut used = std::collections::HashSet::new();
    names.iter().enumerate().map(|(i, n)| {
        let desired = n.clone().unwrap_or_else(|| format!("Anim_{i}"));
        let unique = find_unused_name(&used, &desired);
        used.insert(unique.clone());
        unique
    }).collect()
}

/// Shape-key names for one mesh, from the first primitive with morph
/// targets. Targets that morph POSITION in no primitive get None.
/// Name source: extras.targetNames, else first primitive's POSITION
/// accessor name, else target_<i>; "Basis" is reserved.
pub fn shapekey_names(morphs_position: &[bool],
                      target_names: &[Option<String>],
                      accessor_names: &[Option<String>]) -> Vec<Option<String>> {
    let mut used: std::collections::HashSet<String> =
        ["Basis".to_string()].into_iter().collect();
    morphs_position.iter().enumerate().map(|(sk, &morphs)| {
        if !morphs { return None; }
        let desired = target_names.get(sk).cloned().flatten()
            .filter(|n| !n.is_empty())
            .or_else(|| accessor_names.get(sk).cloned().flatten())
            .unwrap_or_else(|| format!("target_{sk}"));
        let unique = find_unused_name(&used, &desired);
        used.insert(unique.clone());
        Some(unique)
    }).collect()
}

/// Where a KHR_animation_pointer channel is dispatched. Patterns are
/// (segment count, fixed segments as (index, value), allowed last
/// segments); index segment position is given separately.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerSink {
    Node, MeshWeights, Camera, Light, Material, MaterialTexture,
    MaterialPbrTexture, MaterialExt, MaterialExtTextureTransform,
    ExtrasNode, ExtrasMesh, ExtrasMaterial, ExtrasCamera, ExtrasLight,
}
pub struct PointerPattern {
    pub segments: usize,
    pub fixed: &'static [(usize, &'static str)],
    pub last_in: &'static [&'static str],
    pub index_at: usize,
    pub sink: PointerSink,
}
const fn pat(segments: usize, fixed: &'static [(usize, &'static str)],
             last_in: &'static [&'static str], index_at: usize,
             sink: PointerSink) -> PointerPattern {
    PointerPattern { segments, fixed, last_in, index_at, sink }
}
/// Full dispatch table of dispatch_animation_pointer, in original order.
/// Segment 0 is the empty string before the leading slash. Patterns with
/// `segments == 0` mean "at least `fixed` length" (node/mesh weights).
pub const POINTER_PATTERNS: &[PointerPattern] = &[
    pat(0, &[(1, "nodes")], &["translation", "rotation", "scale", "weights"], 2, PointerSink::Node),
    pat(0, &[(1, "meshes")], &["weights"], 2, PointerSink::MeshWeights),
    pat(5, &[(1, "cameras"), (3, "perspective")], &["yfov", "znear", "zfar"], 2, PointerSink::Camera),
    pat(5, &[(1, "cameras"), (3, "orthographic")], &["ymag", "xmag"], 2, PointerSink::Camera),
    pat(6, &[(1, "extensions"), (2, "KHR_lights_punctual"), (3, "lights")],
        &["intensity", "color", "range"], 4, PointerSink::Light),
    pat(6, &[(1, "extensions"), (2, "KHR_lights_punctual"), (3, "lights")],
        &["spot.outerConeAngle", "spot.innerConeAngle"], 4, PointerSink::Light),
    pat(4, &[(1, "materials")], &["emissiveFactor", "alphaCutoff"], 2, PointerSink::Material),
    pat(7, &[(1, "materials"), (3, "emissiveTexture"), (4, "extensions"),
             (5, "KHR_texture_transform")], &["scale", "offset"], 2, PointerSink::MaterialTexture),
    pat(5, &[(1, "materials"), (3, "normalTexture")], &["scale"], 2, PointerSink::MaterialTexture),
    pat(7, &[(1, "materials"), (3, "normalTexture"), (4, "extensions"),
             (5, "KHR_texture_transform")], &["scale", "offset"], 2, PointerSink::MaterialTexture),
    pat(5, &[(1, "materials"), (3, "occlusionTexture")], &["strength"], 2, PointerSink::MaterialTexture),
    pat(7, &[(1, "materials"), (3, "occlusionTexture"), (4, "extensions"),
             (5, "KHR_texture_transform")], &["scale", "offset"], 2, PointerSink::MaterialTexture),
    // Extension texture transforms: /materials/<i>/extensions/<ext>/<tex>/extensions/KHR_texture_transform/scale|offset
    pat(9, &[(1, "materials"), (3, "extensions"), (6, "extensions"),
             (7, "KHR_texture_transform")], &["scale", "offset"], 2,
        PointerSink::MaterialExtTextureTransform),
    pat(5, &[(1, "materials"), (3, "pbrMetallicRoughness")],
        &["baseColorFactor", "roughnessFactor", "metallicFactor"], 2, PointerSink::Material),
    pat(8, &[(1, "materials"), (3, "pbrMetallicRoughness"), (4, "baseColorTexture"),
             (5, "extensions"), (6, "KHR_texture_transform")],
        &["scale", "offset"], 2, PointerSink::MaterialPbrTexture),
    pat(8, &[(1, "materials"), (3, "pbrMetallicRoughness"),
             (4, "metallicRoughnessTexture"), (5, "extensions"),
             (6, "KHR_texture_transform")],
        &["scale", "offset"], 2, PointerSink::MaterialPbrTexture),
    pat(6, &[(1, "materials"), (3, "extensions"),
             (4, "KHR_materials_emissive_strength")], &["emissiveStrength"], 2, PointerSink::MaterialExt),
    pat(6, &[(1, "materials"), (3, "extensions"), (4, "KHR_materials_volume")],
        &["thicknessFactor", "attenuationDistance", "attenuationColor"], 2, PointerSink::MaterialExt),
    pat(6, &[(1, "materials"), (3, "extensions"), (4, "KHR_materials_ior")],
        &["ior"], 2, PointerSink::MaterialExt),
    pat(6, &[(1, "materials"), (3, "extensions"), (4, "KHR_materials_transmission")],
        &["transmissionFactor"], 2, PointerSink::MaterialExt),
    pat(7, &[(1, "materials"), (3, "extensions"), (4, "KHR_materials_clearcoat"),
             (5, "clearcoatNormalTexture")], &["scale"], 2, PointerSink::MaterialExt),
    pat(6, &[(1, "materials"), (3, "extensions"), (4, "KHR_materials_clearcoat")],
        &["clearcoatFactor", "clearcoatRoughnessFactor"], 2, PointerSink::MaterialExt),
    pat(6, &[(1, "materials"), (3, "extensions"), (4, "KHR_materials_sheen")],
        &["sheenColorFactor", "sheenRoughnessFactor"], 2, PointerSink::MaterialExt),
    pat(6, &[(1, "materials"), (3, "extensions"), (4, "KHR_materials_specular")],
        &["specularFactor", "specularColorFactor"], 2, PointerSink::MaterialExt),
    pat(6, &[(1, "materials"), (3, "extensions"), (4, "KHR_materials_anisotropy")],
        &["anisotropyStrength", "anisotropyRotation"], 2, PointerSink::MaterialExt),
    pat(6, &[(1, "materials"), (3, "extensions"), (4, "KHR_materials_dispersion")],
        &["dispersion"], 2, PointerSink::MaterialExt),
    pat(6, &[(1, "materials"), (3, "extensions"), (4, "KHR_materials_iridescence")],
        &["iridescenceFactor", "iridescenceIor", "iridescenceThicknessMinimum",
          "iridescenceThicknessMaximum"], 2, PointerSink::MaterialExt),
    pat(5, &[(1, "nodes")], &["extras"], 2, PointerSink::ExtrasNode),
    pat(5, &[(1, "meshes")], &["extras"], 2, PointerSink::ExtrasMesh),
    pat(5, &[(1, "materials")], &["extras"], 2, PointerSink::ExtrasMaterial),
    pat(5, &[(1, "cameras")], &["extras"], 2, PointerSink::ExtrasCamera),
    pat(7, &[(1, "extensions"), (2, "KHR_lights_punctual"), (3, "lights")],
        &["extras"], 4, PointerSink::ExtrasLight),
];

/// Match a pointer against the table; returns (sink, target index,
/// last segment). Node/mesh patterns match on segment 3 with any
/// trailing segments, as in the original.
pub fn dispatch_pointer(pointer: &str) -> Option<(PointerSink, usize, String)> {
    let tab: Vec<&str> = pointer.split('/').collect();
    for pattern in POINTER_PATTERNS {
        let last = if pattern.segments == 0 {
            if tab.len() < 4 { continue; }
            tab[3]
        } else {
            if tab.len() != pattern.segments { continue; }
            tab[tab.len() - 1]
        };
        if !pattern.last_in.contains(&last) { continue; }
        if !pattern.fixed.iter().all(|(i, v)| tab.get(*i) == Some(v)) { continue; }
        let index: usize = tab.get(pattern.index_at)?.parse().ok()?;
        return Some((pattern.sink, index, last.to_string()));
    }
    None
}

/// Unused material/image creation under import_unused_materials.
pub fn unused_indices(used: &[bool]) -> Vec<usize> {
    used.iter().enumerate().filter(|(_, u)| !**u).map(|(i, _)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conversions() {
        let c = ConvertFunctions::new(0, 1.0);
        assert_eq!(c.convert_loc([1.0, 2.0, 3.0]), [1.0, -3.0, 2.0]);
        assert_eq!(c.convert_quat([0.1, 0.2, 0.3, 0.9]), [0.9, 0.1, -0.3, 0.2]);
        let off = ConvertFunctions::new(DEBUG_NO_CONVERT, 1.0);
        assert_eq!(off.convert_loc([1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
        assert_eq!(off.camera_correction(), None);
    }
    #[test]
    fn pointer_dispatch() {
        assert_eq!(dispatch_pointer("/nodes/2/weights").unwrap().0, PointerSink::Node);
        assert_eq!(dispatch_pointer("/materials/1/extensions/KHR_materials_ior/ior"),
                   Some((PointerSink::MaterialExt, 1, "ior".to_string())));
        assert_eq!(dispatch_pointer("/extensions/KHR_lights_punctual/lights/0/intensity")
                   .unwrap().1, 0);
        assert!(dispatch_pointer("/scenes/0/name").is_none());
    }
    #[test]
    fn shapekey_naming() {
        let names = shapekey_names(&[true, false, true],
            &[Some("Basis".into()), None, Some(String::new())],
            &[None, None, Some("smile".into())]);
        assert_eq!(names, vec![Some("Basis.001".into()), None, Some("smile".into())]);
    }
}
