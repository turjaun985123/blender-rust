//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_customdata.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_customdata.cc";
pub const ORIGINAL_LINES: u32 = 623;
pub const STATUS: &str = "written-partial: Alembic geom-param properties behind CustomDataProvider trait; UV packing/reversal, color, velocity, orco and color-attribute selection logic preserved";

use std::collections::BTreeMap;
pub const MAX_MTFACE: usize = 8;
pub const PROP_NAME_ORIGINAL_COORDINATES: &str = "Pref";
pub const ABC_ACTIVE_COLOR_ATTRIBUTE_PROPNAME: &str = "blender:active_color_attribute";
pub const ABC_DEFAULT_COLOR_ATTRIBUTE_PROPNAME: &str = "blender:default_color_attribute";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbcUvScope {
    None,
    Loop,
    Vertex,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryScope {
    Unknown,
    Constant,
    Uniform,
    Varying,
    Vertex,
    FaceVarying,
}
#[derive(Clone, Debug, Default)]
pub struct UvSample {
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    /// (start, size) per face.
    pub faces: Vec<(usize, usize)>,
    pub corner_verts: Vec<i32>,
    pub active_uv_map_name: String,
    /// UV layer name -> corner UVs.
    pub uv_maps: Vec<(String, Vec<[f32; 2]>)>,
    pub orco: Option<Vec<[f32; 3]>>,
    pub velocity: Option<Vec<[f32; 3]>>,
    /// Corner color attributes created while reading.
    pub color_attributes: Vec<(String, Vec<[u8; 4]>)>,
    pub active_color_attribute: Option<String>,
    pub default_color_attribute: Option<String>,
}
impl MeshData {
    pub fn verts_num(&self) -> usize { self.positions.len() }
    pub fn corners_num(&self) -> usize { self.corner_verts.len() }
    pub fn uv_map(&self, name: &str) -> Option<&Vec<[f32; 2]>> {
        self.uv_maps.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }
}
#[derive(Clone, Debug, Default)]
pub struct CdStreamConfig {
    pub pack_uvs: bool,
    pub timesample_index: i32,
    /// UV map name -> Alembic geom-param path.
    pub abc_uv_maps: BTreeMap<String, String>,
    pub abc_orco_path: Option<String>,
}
#[derive(Clone, Debug)]
pub struct ArbGeomProperty {
    pub name: String,
    pub kind: ArbGeomKind,
    pub is_uv: bool,
    pub is_indexed: bool,
    pub scope: GeometryScope,
    pub uv_values: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
    pub color3_values: Vec<[f32; 3]>,
    pub color4_values: Vec<[f32; 4]>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArbGeomKind {
    Uv,
    Color3,
    Color4,
    Other,
}
pub trait CustomDataProvider {
    fn write_uv_param(&mut self, compound: &str, name: &str, sample: &UvSample, timesample_index: i32) -> String;
    fn write_orco_param(&mut self, compound: &str, coords: &[[f32; 3]]) -> String;
    /// Unnormalize (invert=true) or normalize orco coordinates in place.
    fn orco_verts_transform(&self, coords: &mut [[f32; 3]], invert: bool);
    fn compound_valid(&self, compound: &str) -> bool;
    fn arb_geom_properties(&self, compound: &str, selector_time: f64) -> Vec<ArbGeomProperty>;
    fn orco_property(&self, compound: &str, selector_time: f64) -> Option<(GeometryScope, bool, Vec<[f32; 3]>)>;
    fn string_property(&self, compound: &str, name: &str, selector_time: f64) -> Option<String>;
    fn valid_abc_name(&self, name: &str) -> String;
    fn warn(&mut self, message: &str);
}
pub fn copy_yup_from_zup(zup: [f32; 3]) -> [f32; 3] {
    [zup[0], zup[2], -zup[1]]
}
pub fn copy_zup_from_yup(yup: [f32; 3]) -> [f32; 3] {
    [yup[0], -yup[2], yup[1]]
}
/// UVs in reverse corner order per face; optionally deduplicated per vertex.
pub fn get_uvs(mesh: &MeshData, pack_uvs: bool, uv_map: &[[f32; 2]]) -> UvSample {
    let mut sample = UvSample::default();
    if !pack_uvs {
        let totloop = mesh.corners_num();
        sample.indices = vec![0; totloop];
        sample.uvs = vec![[0.0; 2]; totloop];
        let mut count = 0usize;
        for &(start, size) in &mesh.faces {
            for j in 0..size {
                let loop_index = start + size - 1 - j;
                sample.indices[count] = count as u32;
                sample.uvs[count] = uv_map[loop_index];
                count += 1;
            }
        }
    } else {
        let mut idx_map: Vec<Vec<u32>> = vec![Vec::new(); mesh.verts_num()];
        for &(start, size) in &mesh.faces {
            for j in 0..size {
                let loop_index = start + size - 1 - j;
                let vert = mesh.corner_verts[loop_index] as usize;
                let uv = uv_map[loop_index];
                let mut found = None;
                for &uv_idx in &idx_map[vert] {
                    if sample.uvs[uv_idx as usize] == uv {
                        found = Some(uv_idx);
                        break;
                    }
                }
                match found {
                    Some(uv_idx) => sample.indices.push(uv_idx),
                    None => {
                        let uv_idx = sample.uvs.len() as u32;
                        idx_map[vert].push(uv_idx);
                        sample.indices.push(uv_idx);
                        sample.uvs.push(uv);
                    }
                }
            }
        }
    }
    sample
}
/// Active UV sample; returns the layer name (empty when none).
pub fn get_uv_sample(config: &CdStreamConfig, mesh: &MeshData) -> (String, UvSample) {
    let name = &mesh.active_uv_map_name;
    if name.is_empty() {
        return (String::new(), UvSample::default());
    }
    match mesh.uv_map(name) {
        Some(uv_map) if !uv_map.is_empty() => {
            (name.clone(), get_uvs(mesh, config.pack_uvs, uv_map))
        }
        _ => (String::new(), UvSample::default()),
    }
}
pub fn write_uv<P: CustomDataProvider>(
    provider: &mut P,
    compound: &str,
    config: &mut CdStreamConfig,
    mesh: &MeshData,
    uv_map: &[[f32; 2]],
    uv_map_name: &str,
) {
    let sample = get_uvs(mesh, config.pack_uvs, uv_map);
    if sample.indices.is_empty() || sample.uvs.is_empty() {
        return;
    }
    let path = provider.write_uv_param(compound, uv_map_name, &sample, config.timesample_index);
    config.abc_uv_maps.insert(uv_map_name.to_string(), path);
}
pub fn write_uv_maps<P: CustomDataProvider>(
    provider: &mut P,
    compound: &str,
    config: &mut CdStreamConfig,
    mesh: &MeshData,
) {
    for (name, uv_map) in &mesh.uv_maps {
        if *name == mesh.active_uv_map_name {
            continue;
        }
        let valid_name = provider.valid_abc_name(name);
        write_uv(provider, compound, config, mesh, uv_map, &valid_name);
    }
}
pub fn write_generated_coordinates<P: CustomDataProvider>(
    provider: &mut P,
    compound: &str,
    config: &mut CdStreamConfig,
    mesh: &MeshData,
) {
    let Some(orco) = &mesh.orco else { return };
    let mut coords: Vec<[f32; 3]> = orco.iter().map(|c| copy_yup_from_zup(*c)).collect();
    provider.orco_verts_transform(&mut coords, true);
    let path = provider.write_orco_param(compound, &coords);
    config.abc_orco_path = Some(path);
}
pub fn get_uv_scope(scope: GeometryScope, totloop: usize, totvert: usize, indices_len: usize) -> AbcUvScope {
    if scope == GeometryScope::FaceVarying && indices_len == totloop {
        return AbcUvScope::Loop;
    }
    if matches!(scope, GeometryScope::Varying | GeometryScope::Vertex) && indices_len == totvert {
        return AbcUvScope::Vertex;
    }
    AbcUvScope::None
}
pub fn read_uvs(
    mesh: &MeshData,
    uv_scope: AbcUvScope,
    uvs: &[[f32; 2]],
    indices: &[u32],
) -> Vec<[f32; 2]> {
    let mut uv_map = vec![[0.0f32; 2]; mesh.corners_num()];
    let do_uvs_per_loop = uv_scope == AbcUvScope::Loop;
    for &(start, size) in &mesh.faces {
        let rev_loop_offset = start + size - 1;
        for f in 0..size {
            let rev_loop_index = rev_loop_offset - f;
            let loop_index = if do_uvs_per_loop {
                start + f
            } else {
                mesh.corner_verts[rev_loop_index] as usize
            };
            if loop_index >= indices.len() {
                continue;
            }
            let uv_index = indices[loop_index] as usize;
            if uv_index >= uvs.len() {
                continue;
            }
            uv_map[rev_loop_index] = uvs[uv_index];
        }
    }
    uv_map
}
pub fn unit_float_to_uchar_clamp(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}
pub fn read_custom_data_mcols(
    mesh: &MeshData,
    prop: &ArbGeomProperty,
    warn: &mut dyn FnMut(&str),
) -> Vec<[u8; 4]> {
    let totloop = mesh.corners_num();
    let mut colors = vec![[0u8; 4]; totloop];
    let is_facevarying =
        prop.scope == GeometryScope::FaceVarying && totloop == prop.indices.len();
    let use_dual_indexing = is_facevarying && !prop.indices.is_empty();
    let mut face_index = 0usize;
    let mut bounds_warning_given = false;
    for &(start, size) in &mesh.faces {
        let mut corner = start + size;
        for _ in 0..size {
            corner -= 1;
            let mut color_index = if is_facevarying {
                face_index
            } else {
                mesh.corner_verts[corner] as usize
            };
            face_index += 1;
            if use_dual_indexing {
                color_index = prop.indices[color_index] as usize;
            }
            let array_size = match prop.kind {
                ArbGeomKind::Color3 => prop.color3_values.len(),
                _ => prop.color4_values.len(),
            };
            if color_index >= array_size {
                if !bounds_warning_given {
                    warn(&format!(
                        "Alembic: color index out of bounds reading face colors, property {}",
                        prop.name
                    ));
                    bounds_warning_given = true;
                }
                continue;
            }
            colors[corner] = match prop.kind {
                ArbGeomKind::Color3 => {
                    let c = prop.color3_values[color_index];
                    [
                        unit_float_to_uchar_clamp(c[0]),
                        unit_float_to_uchar_clamp(c[1]),
                        unit_float_to_uchar_clamp(c[2]),
                        255,
                    ]
                }
                _ => {
                    let c = prop.color4_values[color_index];
                    [
                        unit_float_to_uchar_clamp(c[0]),
                        unit_float_to_uchar_clamp(c[1]),
                        unit_float_to_uchar_clamp(c[2]),
                        unit_float_to_uchar_clamp(c[3]),
                    ]
                }
            };
        }
    }
    colors
}
pub fn read_velocity(mesh: &mut MeshData, velocities: &[[f32; 3]], velocity_scale: f32) {
    if velocities.len() != mesh.verts_num() {
        return;
    }
    mesh.velocity = Some(
        velocities
            .iter()
            .map(|v| {
                let zup = copy_zup_from_yup(*v);
                [zup[0] * velocity_scale, zup[1] * velocity_scale, zup[2] * velocity_scale]
            })
            .collect(),
    );
}
pub fn read_generated_coordinates<P: CustomDataProvider>(
    provider: &P,
    compound: &str,
    selector_time: f64,
    mesh: &mut MeshData,
) {
    if !provider.compound_valid(compound) {
        return;
    }
    let Some((scope, is_indexed, values)) = provider.orco_property(compound, selector_time) else {
        return;
    };
    if is_indexed || scope != GeometryScope::Vertex {
        return;
    }
    if values.len() != mesh.verts_num() {
        return;
    }
    let mut coords: Vec<[f32; 3]> = values.iter().map(|c| copy_zup_from_yup(*c)).collect();
    provider.orco_verts_transform(&mut coords, false);
    mesh.orco = Some(coords);
}
pub fn read_custom_data<P: CustomDataProvider>(
    provider: &mut P,
    compound: &str,
    selector_time: f64,
    mesh: &mut MeshData,
) {
    if !provider.compound_valid(compound) {
        return;
    }
    let mut num_uvs = 0usize;
    for prop in provider.arb_geom_properties(compound, selector_time) {
        if prop.kind == ArbGeomKind::Uv && prop.is_uv {
            num_uvs += 1;
            if num_uvs > MAX_MTFACE {
                continue;
            }
            if !prop.is_indexed {
                continue;
            }
            let uv_scope = get_uv_scope(prop.scope, mesh.corners_num(), mesh.verts_num(), prop.indices.len());
            if uv_scope == AbcUvScope::None {
                continue;
            }
            let uv_map = read_uvs(mesh, uv_scope, &prop.uv_values, &prop.indices);
            mesh.uv_maps.push((prop.name.clone(), uv_map));
            continue;
        }
        if matches!(prop.kind, ArbGeomKind::Color3 | ArbGeomKind::Color4) {
            let mut warnings = Vec::new();
            let colors = read_custom_data_mcols(mesh, &prop, &mut |m| warnings.push(m.to_string()));
            for warning in warnings {
                provider.warn(&warning);
            }
            mesh.color_attributes.push((prop.name.clone(), colors));
        }
    }
}
/// Resolve active/default color attributes, falling back to the first
/// corner/point color attribute.
pub fn read_active_and_default_color_attributes<P: CustomDataProvider>(
    provider: &P,
    compound: &str,
    selector_time: f64,
    mesh: &mut MeshData,
    color_attribute_names: &[String],
) {
    let active = provider
        .string_property(compound, ABC_ACTIVE_COLOR_ATTRIBUTE_PROPNAME, selector_time)
        .unwrap_or_default();
    let default = provider
        .string_property(compound, ABC_DEFAULT_COLOR_ATTRIBUTE_PROPNAME, selector_time)
        .unwrap_or_default();
    let first = color_attribute_names.first().cloned().unwrap_or_default();
    let final_active = if color_attribute_names.contains(&active) {
        active
    } else {
        first.clone()
    };
    let final_default = if color_attribute_names.contains(&default) {
        default
    } else {
        first
    };
    if !final_default.is_empty() {
        mesh.default_color_attribute = Some(final_default);
    }
    if !final_active.is_empty() {
        mesh.active_color_attribute = Some(final_active);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake;
    impl CustomDataProvider for Fake {
        fn write_uv_param(&mut self, compound: &str, name: &str, _s: &UvSample, _t: i32) -> String {
            format!("{compound}/{name}")
        }
        fn write_orco_param(&mut self, compound: &str, _c: &[[f32; 3]]) -> String {
            format!("{compound}/Pref")
        }
        fn orco_verts_transform(&self, _c: &mut [[f32; 3]], _invert: bool) {}
        fn compound_valid(&self, _c: &str) -> bool { true }
        fn arb_geom_properties(&self, _c: &str, _t: f64) -> Vec<ArbGeomProperty> { Vec::new() }
        fn orco_property(&self, _c: &str, _t: f64) -> Option<(GeometryScope, bool, Vec<[f32; 3]>)> { None }
        fn string_property(&self, _c: &str, name: &str, _t: f64) -> Option<String> {
            if name == ABC_ACTIVE_COLOR_ATTRIBUTE_PROPNAME {
                Some("Col".into())
            } else {
                None
            }
        }
        fn valid_abc_name(&self, name: &str) -> String { name.replace(' ', "_") }
        fn warn(&mut self, _m: &str) {}
    }
    fn triangle_mesh() -> MeshData {
        MeshData {
            positions: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            faces: vec![(0, 3)],
            corner_verts: vec![0, 1, 2],
            active_uv_map_name: "UVMap".into(),
            uv_maps: vec![("UVMap".into(), vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]])],
            ..Default::default()
        }
    }
    #[test]
    fn uv_reversal_and_round_trip() {
        let mesh = triangle_mesh();
        let config = CdStreamConfig::default();
        let (name, sample) = get_uv_sample(&config, &mesh);
        assert_eq!(name, "UVMap");
        assert_eq!(sample.uvs, vec![[0.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
        assert_eq!(sample.indices, vec![0, 1, 2]);
        let back = read_uvs(&mesh, AbcUvScope::Loop, &sample.uvs, &sample.indices);
        assert_eq!(back, vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]);
        assert_eq!(get_uv_scope(GeometryScope::FaceVarying, 3, 3, 3), AbcUvScope::Loop);
        assert_eq!(get_uv_scope(GeometryScope::Vertex, 3, 3, 3), AbcUvScope::Vertex);
        assert_eq!(get_uv_scope(GeometryScope::Constant, 3, 3, 1), AbcUvScope::None);
    }
    #[test]
    fn packed_uv_dedupes() {
        let mut mesh = triangle_mesh();
        mesh.faces = vec![(0, 3), (3, 3)];
        mesh.corner_verts = vec![0, 1, 2, 0, 2, 1];
        let uv = vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.0, 0.0], [0.0, 1.0], [1.0, 0.0]];
        let sample = get_uvs(&mesh, true, &uv);
        assert_eq!(sample.uvs.len(), 3);
        assert_eq!(sample.indices.len(), 6);
    }
    #[test]
    fn colors_and_velocity() {
        let mesh = triangle_mesh();
        let prop = ArbGeomProperty {
            name: "Col".into(),
            kind: ArbGeomKind::Color3,
            is_uv: false,
            is_indexed: true,
            scope: GeometryScope::Vertex,
            uv_values: vec![],
            indices: vec![],
            color3_values: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            color4_values: vec![],
        };
        let colors = read_custom_data_mcols(&mesh, &prop, &mut |_| {});
        assert_eq!(colors[0], [255, 0, 0, 255]);
        assert_eq!(colors[2], [0, 0, 255, 255]);
        let mut mesh = triangle_mesh();
        read_velocity(&mut mesh, &[[0.0, 1.0, 0.0]], 1.0);
        assert!(mesh.velocity.is_none());
        read_velocity(&mut mesh, &[[0.0, 1.0, 0.0]; 3], 2.0);
        assert_eq!(mesh.velocity.unwrap()[0], [0.0, 0.0, 2.0]);
    }
    #[test]
    fn color_attribute_selection() {
        let mut mesh = triangle_mesh();
        read_active_and_default_color_attributes(
            &Fake,
            "/Cube",
            0.0,
            &mut mesh,
            &["Col".to_string(), "Other".into()],
        );
        assert_eq!(mesh.active_color_attribute.as_deref(), Some("Col"));
        assert_eq!(mesh.default_color_attribute.as_deref(), Some("Col"));
        assert_eq!(MAX_MTFACE, 8);
    }
}
