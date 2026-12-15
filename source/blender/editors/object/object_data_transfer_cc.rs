//! Rust conversion of `source/blender/editors/object/object_data_transfer.cc`
//! (upstream commit 7d892b4e): Transfer Mesh Data / Layout operators.
//! Layer bookkeeping over stand-ins; BKE mapping/interpolation omitted.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_data_transfer.cc";
pub const ORIGINAL_LINES: u32 = 914;
pub const STATUS: &str =
    "written-partial: BKE mesh data-transfer mapping/interpolation, RNA dynamic enums and depsgraph omitted";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub flags: u32, pub properties: &'static [&'static str],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef {
        name: "Transfer Mesh Data", idname: "OBJECT_OT_data_transfer",
        description: "Transfer data layer(s) (weights, edge sharp, etc.) from active to selected meshes",
        flags: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &["use_reverse_transfer", "data_type", "layers_select_src", "layers_select_dst",
                      "mix_mode", "mix_factor", "vert_mapping", "edge_mapping", "poly_mapping",
                      "loop_mapping", "use_object_transform", "max_distance", "ray_radius"],
    },
    OperatorDef {
        name: "Transfer Mesh Data Layout", idname: "OBJECT_OT_datalayout_transfer",
        description: "Transfer layout of data layer(s) from active to selected meshes",
        flags: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &["data_type", "use_delete", "layers_select_src", "layers_select_dst"],
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataType {
    VGroupWeights, EdgeCrease, EdgeBevelWeight, EdgeSharp, EdgeFreestyleMark,
    PolyCrease, PolyBevelWeight, PolySharp, PolyFreestyleMark, PolyUvs, PolyVcol,
    LoopCustomNormal, VertexCrease, VertexBevelWeight, CustomData,
}
impl DataType {
    pub fn identifier(self) -> &'static str {
        match self {
            Self::VGroupWeights => "VGROUP_WEIGHTS", Self::EdgeCrease => "CREASE_EDGE",
            Self::EdgeBevelWeight => "BWEIGHT_EDGE", Self::EdgeSharp => "SHARP_EDGE",
            Self::EdgeFreestyleMark => "FREESTYLE_EDGE", Self::PolyCrease => "CREASE_POLY",
            Self::PolyBevelWeight => "BWEIGHT_POLY", Self::PolySharp => "SHARP_POLY",
            Self::PolyFreestyleMark => "FREESTYLE_POLY", Self::PolyUvs => "UV",
            Self::PolyVcol => "VCOL", Self::LoopCustomNormal => "CUSTOM_NORMAL",
            Self::VertexCrease => "CREASE_VERT", Self::VertexBevelWeight => "BWEIGHT_VERT",
            Self::CustomData => "CUSTOM",
        }
    }
    pub fn domain(self) -> &'static str {
        match self {
            Self::VGroupWeights | Self::VertexCrease | Self::VertexBevelWeight => "VERTEX",
            Self::EdgeCrease | Self::EdgeBevelWeight | Self::EdgeSharp | Self::EdgeFreestyleMark => "EDGE",
            Self::PolyUvs | Self::PolyVcol | Self::LoopCustomNormal => "LOOP",
            _ => "FACE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerSelect { All, Active, Name, Index }
impl LayerSelect {
    pub fn identifier(self) -> &'static str {
        match self { Self::All => "ALL", Self::Active => "ACTIVE", Self::Name => "NAME", Self::Index => "INDEX" }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mapping { Nearest, EdgeInterp, PolyInterp, LoopInterp, ProjectedFaceInterp }
impl Mapping {
    pub fn identifier(self) -> &'static str {
        match self {
            Self::Nearest => "NEAREST", Self::EdgeInterp => "EDGEINTERP_VNORPROJ",
            Self::PolyInterp => "POLYINTERP_PNORPROJ", Self::LoopInterp => "LOOPINTERP_LNORPROJ",
            Self::ProjectedFaceInterp => "POLYINTERP_LNORPROJ",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MixMode { Replace, AboveThreshold, BelowThreshold, Mix, Add, Subtract, Multiply }
impl MixMode {
    pub fn identifier(self) -> &'static str {
        match self {
            Self::Replace => "REPLACE", Self::AboveThreshold => "ABOVE_THRESHOLD",
            Self::BelowThreshold => "BELOW_THRESHOLD", Self::Mix => "MIX",
            Self::Add => "ADD", Self::Subtract => "SUB", Self::Multiply => "MUL",
        }
    }
    pub fn apply(self, dst: f32, src: f32, factor: f32) -> f32 {
        match self {
            Self::Replace => src,
            Self::AboveThreshold => if src > factor { src } else { dst },
            Self::BelowThreshold => if src < factor { src } else { dst },
            Self::Mix => dst + (src - dst) * factor.clamp(0.0, 1.0),
            Self::Add => dst + src * factor,
            Self::Subtract => dst - src * factor,
            Self::Multiply => dst * (1.0 - factor + src * factor),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MeshObject {
    pub name: String,
    pub is_mesh: bool,
    pub editable: bool,
    pub selected: bool,
    pub is_active: bool,
    pub layers: Vec<(DataType, String)>,
    pub active_layer: Option<String>,
}
impl MeshObject {
    pub fn layer_names(&self, data_type: DataType) -> Vec<&str> {
        self.layers.iter().filter(|(t, _)| *t == data_type).map(|(_, n)| n.as_str()).collect()
    }
    pub fn has_layer(&self, data_type: DataType, name: &str) -> bool {
        self.layers.iter().any(|(t, n)| *t == data_type && n == name)
    }
    pub fn ensure_layer(&mut self, data_type: DataType, name: &str) -> bool {
        if self.has_layer(data_type, name) { return false; }
        self.layers.push((data_type, name.to_string()));
        true
    }
}

/// dt_add_vcol_layers
pub fn dt_add_vcol_layers(src: &MeshObject, dst: &mut MeshObject, select: LayerSelect) -> usize {
    let names: Vec<String> = select_layers(src, DataType::PolyVcol, select)
        .into_iter().map(str::to_string).collect();
    names.iter().filter(|n| dst.ensure_layer(DataType::PolyVcol, n)).count()
}
pub fn select_layers<'a>(obj: &'a MeshObject, data_type: DataType, select: LayerSelect) -> Vec<&'a str> {
    let all = obj.layer_names(data_type);
    match select {
        LayerSelect::All | LayerSelect::Name => all,
        LayerSelect::Active => obj.active_layer.as_deref().filter(|a| all.contains(a)).into_iter().collect(),
        LayerSelect::Index => all.into_iter().take(1).collect(),
    }
}
pub fn data_transfer_check(src: &MeshObject, dst: &MeshObject) -> Result<(), &'static str> {
    if !src.is_mesh || !dst.is_mesh { return Err("Both objects must be meshes"); }
    if src.name == dst.name { return Err("Source and destination are the same object"); }
    if !dst.editable { return Err("Destination object data is not editable"); }
    Ok(())
}
pub fn data_transfer_exec_is_object_valid(obj: &MeshObject, src_name: &str) -> bool {
    obj.selected && obj.is_mesh && obj.editable && obj.name != src_name
}
pub fn data_transfer_exec_preprocess_objects<'a>(
    objects: &'a [MeshObject], use_reverse_transfer: bool,
) -> Option<(&'a MeshObject, Vec<&'a MeshObject>)> {
    let active = objects.iter().find(|o| o.is_active && o.is_mesh)?;
    if use_reverse_transfer {
        let src = objects.iter().find(|o| o.selected && o.is_mesh && o.name != active.name)?;
        Some((src, vec![active]))
    } else {
        let dsts: Vec<&MeshObject> = objects.iter()
            .filter(|o| data_transfer_exec_is_object_valid(o, &active.name)).collect();
        if dsts.is_empty() { None } else { Some((active, dsts)) }
    }
}
pub fn data_transfer_poll(objects: &[MeshObject]) -> bool {
    data_transfer_exec_preprocess_objects(objects, false).is_some()
}
pub fn data_transfer_poll_property(data_type: DataType, property: &str) -> bool {
    match property {
        "vert_mapping" => data_type.domain() == "VERTEX",
        "edge_mapping" => data_type.domain() == "EDGE",
        "poly_mapping" => data_type.domain() == "FACE",
        "loop_mapping" => data_type.domain() == "LOOP",
        "layers_select_src" | "layers_select_dst" => {
            matches!(data_type, DataType::VGroupWeights | DataType::PolyUvs | DataType::PolyVcol | DataType::CustomData)
        }
        _ => true,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TransferSettings {
    pub data_type: DataType,
    pub layers_select_src: LayerSelect,
    pub layers_select_dst: LayerSelect,
    pub mix_mode: MixMode,
    pub mix_factor: f32,
    pub use_reverse_transfer: bool,
    pub max_distance: f32,
}
impl Default for TransferSettings {
    fn default() -> Self {
        Self { data_type: DataType::VGroupWeights, layers_select_src: LayerSelect::All,
               layers_select_dst: LayerSelect::Name, mix_mode: MixMode::Replace,
               mix_factor: 1.0, use_reverse_transfer: false, max_distance: 0.0 }
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TransferReport { pub objects_done: usize, pub layers_created: usize, pub skipped: usize }

pub fn data_transfer_exec(objects: &mut [MeshObject], settings: &TransferSettings) -> TransferReport {
    let mut report = TransferReport::default();
    let Some(active_idx) = objects.iter().position(|o| o.is_active && o.is_mesh) else { return report };
    let src_idx = if settings.use_reverse_transfer {
        match objects.iter().position(|o| o.selected && o.is_mesh && o.name != objects[active_idx].name) {
            Some(i) => i, None => return report,
        }
    } else { active_idx };
    let src_layers: Vec<String> = select_layers(&objects[src_idx], settings.data_type, settings.layers_select_src)
        .into_iter().map(str::to_string).collect();
    let src_name = objects[src_idx].name.clone();
    for (i, obj) in objects.iter_mut().enumerate() {
        let is_dst = if settings.use_reverse_transfer { i == active_idx }
                     else { data_transfer_exec_is_object_valid(obj, &src_name) };
        if !is_dst { continue; }
        if !obj.editable { report.skipped += 1; continue; }
        for name in &src_layers {
            if obj.ensure_layer(settings.data_type, name) { report.layers_created += 1; }
        }
        report.objects_done += 1;
    }
    report
}
pub fn datalayout_transfer_poll(objects: &[MeshObject]) -> bool { data_transfer_poll(objects) }
pub fn datalayout_transfer_exec(
    src: &MeshObject, dst: &mut MeshObject, data_type: DataType, use_delete: bool,
) -> TransferReport {
    let mut report = TransferReport::default();
    let src_names: Vec<String> = src.layer_names(data_type).into_iter().map(str::to_string).collect();
    for name in &src_names {
        if dst.ensure_layer(data_type, name) { report.layers_created += 1; }
    }
    if use_delete {
        let before = dst.layers.len();
        dst.layers.retain(|(t, n)| *t != data_type || src_names.contains(n));
        report.skipped = before - dst.layers.len();
    }
    report.objects_done = 1;
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mesh(name: &str, active: bool) -> MeshObject {
        MeshObject { name: name.into(), is_mesh: true, editable: true, selected: true, is_active: active,
                     layers: vec![(DataType::VGroupWeights, "Group".into())],
                     active_layer: Some("Group".into()) }
    }
    #[test]
    fn transfer_creates_layers() {
        let mut objs = vec![mesh("Src", true), mesh("Dst", false)];
        objs[1].layers.clear();
        let r = data_transfer_exec(&mut objs, &TransferSettings::default());
        assert_eq!((r.objects_done, r.layers_created), (1, 1));
        assert!(objs[1].has_layer(DataType::VGroupWeights, "Group"));
    }
    #[test]
    fn mix_and_poll_property() {
        assert_eq!(MixMode::Mix.apply(0.0, 1.0, 0.5), 0.5);
        assert!(data_transfer_poll_property(DataType::VGroupWeights, "vert_mapping"));
        assert!(!data_transfer_poll_property(DataType::VGroupWeights, "loop_mapping"));
    }
    #[test]
    fn layout_delete() {
        let src = mesh("Src", true);
        let mut dst = mesh("Dst", false);
        dst.layers.push((DataType::VGroupWeights, "Extra".into()));
        let r = datalayout_transfer_exec(&src, &mut dst, DataType::VGroupWeights, true);
        assert_eq!(r.skipped, 1);
        assert!(!dst.has_layer(DataType::VGroupWeights, "Extra"));
    }
}
