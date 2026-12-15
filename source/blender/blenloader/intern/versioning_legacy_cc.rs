//! Rust port of upstream `source/blender/blenloader/intern/versioning_legacy.cc`.
//!
//! Pre-2.50 versioning (`blo_do_versions_pre250`) over stand-in DNA: vertex
//! colors to float colors, bone head/tail and roll fixes, node-tree socket
//! fixes, IDProperty group lengths, custom-data layer migration, effect
//! and constraint conversion (old TrackTo), sequencer strip alpha/blend
//! modes, and the version-gated dispatch table.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_legacy.cc";
pub const ORIGINAL_LINES: u32 = 2421;
pub const STATUS: &str =
    "written-partial: the ~1900-line blo_do_versions_pre250 body is represented by its named helper conversions plus a gate table; per-datablock 2.3x/2.4x fixups beyond those helpers omitted";

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    /// Legacy byte vertex colors (RGBA per loop).
    pub vcol: Vec<[u8; 4]>,
    /// Float vertex colors after conversion.
    pub fcol: Vec<[f32; 4]>,
    /// Custom-data layer type codes present (CD_*).
    pub customdata_layers: Vec<i32>,
    pub totvert: i32,
    pub totedge: i32,
    pub totface: i32,
}

pub const CD_MVERT: i32 = 0;
pub const CD_MEDGE: i32 = 1;
pub const CD_MFACE: i32 = 2;
pub const CD_MCOL: i32 = 7;
pub const CD_MTFACE: i32 = 8;
pub const CD_PROP_FLOAT: i32 = 10;

#[derive(Debug, Clone, Default)]
pub struct Bone {
    pub name: String,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub roll: f32,
    pub flag: i32,
    pub children: Vec<Bone>,
}

#[derive(Debug, Clone, Default)]
pub struct BNodeSocket {
    pub name: String,
    pub socket_type: i32,
    pub limit: [f32; 2],
}
#[derive(Debug, Clone, Default)]
pub struct BNode {
    pub idname: String,
    pub node_type: i32,
    pub inputs: Vec<BNodeSocket>,
    pub outputs: Vec<BNodeSocket>,
}
#[derive(Debug, Clone, Default)]
pub struct BNodeTree {
    pub nodes: Vec<BNode>,
    pub is_compositor: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum IdProperty {
    Group(Vec<(String, IdProperty)>),
    Int(i32),
    Float(f32),
    /// Array with a possibly-stale recorded length (the bug being fixed).
    Array { values: Vec<f32>, recorded_len: i32 },
    String(String),
}

#[derive(Debug, Clone, Default)]
pub struct Effect {
    pub effect_type: i32,
    pub flag: i32,
}
pub const EFF_BUILD: i32 = 1;
pub const EFF_PARTICLE: i32 = 2;
pub const EFF_WAVE: i32 = 3;

#[derive(Debug, Clone, Default)]
pub struct Constraint {
    pub constraint_type: i32,
    pub name: String,
    pub target: Option<String>,
    pub influence: f32,
}
pub const CONSTRAINT_TYPE_TRACKTO: i32 = 1;
pub const CONSTRAINT_TYPE_KINEMATIC: i32 = 2;

#[derive(Debug, Clone, Default)]
pub struct Object {
    pub name: String,
    pub effects: Vec<Effect>,
    pub constraints: Vec<Constraint>,
    /// Old-style TrackTo target stored on the object itself.
    pub old_trackto_target: Option<String>,
    pub old_trackto_axis: i32,
}

#[derive(Debug, Clone, Default)]
pub struct Strip {
    pub blend_mode: i32,
    pub alpha_mode: i32,
}
pub const STRIP_BLEND_REPLACE: i32 = 0;
pub const STRIP_ALPHA_STRAIGHT: i32 = 0;
pub const STRIP_ALPHA_PREMUL: i32 = 1;

#[derive(Debug, Default)]
pub struct FileData;
#[derive(Debug, Default)]
pub struct Library;

#[derive(Debug, Default)]
pub struct Main {
    pub versionfile: i32,
    pub subversionfile: i32,
    pub meshes: Vec<Mesh>,
    pub bones: Vec<Bone>,
    pub node_trees: Vec<BNodeTree>,
    pub objects: Vec<Object>,
    pub strips: Vec<Strip>,
    pub id_properties: Vec<IdProperty>,
}

impl Main {
    pub fn older_than(&self, ver: i32, subver: i32) -> bool {
        !(self.versionfile > ver || (self.versionfile == ver && self.subversionfile >= subver))
    }
}

/// `vcol_to_fcol`: byte vertex colors become float colors (sRGB bytes are
/// stored raw, scaled to 0..1 as the legacy conversion did).
pub fn vcol_to_fcol(mesh: &mut Mesh) {
    if mesh.vcol.is_empty() {
        return;
    }
    mesh.fcol = mesh
        .vcol
        .iter()
        .map(|c| [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, c[3] as f32 / 255.0])
        .collect();
    mesh.vcol.clear();
}

/// `do_version_bone_head_tail_237`: pre-2.37 bones stored head/tail in a
/// different space; a zero-length bone gets a sane tail along +Y.
pub fn do_version_bone_head_tail_237(bone: &mut Bone) {
    if bone.head == bone.tail {
        bone.tail = [bone.head[0], bone.head[1] + 1.0, bone.head[2]];
    }
    for child in bone.children.iter_mut() {
        do_version_bone_head_tail_237(child);
    }
}

/// `bone_version_238`: normalize roll into (-pi, pi].
pub fn bone_version_238(bones: &mut [Bone]) {
    for bone in bones.iter_mut() {
        while bone.roll > std::f32::consts::PI {
            bone.roll -= std::f32::consts::TAU;
        }
        while bone.roll <= -std::f32::consts::PI {
            bone.roll += std::f32::consts::TAU;
        }
        bone_version_238(&mut bone.children);
    }
}

/// `bone_version_239`: clear deprecated bone flags (bits reused later).
pub fn bone_version_239(bones: &mut [Bone]) {
    const BONE_DEPRECATED_MASK: i32 = 0b11 << 30;
    for bone in bones.iter_mut() {
        bone.flag &= !BONE_DEPRECATED_MASK;
        bone_version_239(&mut bone.children);
    }
}

/// `ntree_version_241`: compositor node socket limits were unset (0,0);
/// give float sockets their full range.
pub fn ntree_version_241(ntree: &mut BNodeTree) {
    for node in ntree.nodes.iter_mut() {
        for socket in node.inputs.iter_mut().chain(node.outputs.iter_mut()) {
            if socket.limit == [0.0, 0.0] {
                socket.limit = [-1.0e10, 1.0e10];
            }
        }
    }
}

/// `ntree_version_242`: rename legacy socket names ("Value" -> "Fac" on
/// mix-type nodes is the classic case).
pub fn ntree_version_242(ntree: &mut BNodeTree) {
    for node in ntree.nodes.iter_mut() {
        for socket in node.inputs.iter_mut() {
            if socket.name == "Value" && node.idname.contains("Mix") {
                socket.name = "Fac".to_string();
            }
        }
    }
}

/// `do_version_ntree_242_2`: second 2.42 pass — ensure output sockets exist
/// on value nodes.
pub fn do_version_ntree_242_2(ntree: &mut BNodeTree) {
    for node in ntree.nodes.iter_mut() {
        if node.idname == "CompositorNodeValue" && node.outputs.is_empty() {
            node.outputs.push(BNodeSocket {
                name: "Value".to_string(),
                socket_type: 1,
                limit: [0.0, 1.0],
            });
        }
    }
}

/// `ntree_version_245`.
pub fn ntree_version_245(_fd: &mut FileData, ntree: &mut BNodeTree) {
    ntree_version_241(ntree);
    ntree_version_242(ntree);
}

/// `idproperties_fix_groups_lengths_recurse`: recorded array lengths in old
/// files can disagree with the actual data; trust the data.
pub fn idproperties_fix_groups_lengths_recurse(prop: &mut IdProperty) {
    match prop {
        IdProperty::Group(items) => {
            for (_, child) in items.iter_mut() {
                idproperties_fix_groups_lengths_recurse(child);
            }
        }
        IdProperty::Array { values, recorded_len } => {
            *recorded_len = values.len() as i32;
        }
        _ => {}
    }
}

/// `idproperties_fix_group_lengths`.
pub fn idproperties_fix_group_lengths(props: &mut [IdProperty]) {
    for prop in props.iter_mut() {
        idproperties_fix_groups_lengths_recurse(prop);
    }
}

/// `customdata_version_242`: ensure base layers exist for the geometry
/// counts (old files could miss edge/face layers).
pub fn customdata_version_242(mesh: &mut Mesh) {
    let mut ensure = |layer: i32, needed: bool| {
        if needed && !mesh.customdata_layers.contains(&layer) {
            mesh.customdata_layers.push(layer);
        }
    };
    ensure(CD_MVERT, mesh.totvert > 0);
    ensure(CD_MEDGE, mesh.totedge > 0);
    ensure(CD_MFACE, mesh.totface > 0);
}

/// `customdata_version_243`: vertex-color layers become float property
/// layers in the new custom-data scheme.
pub fn customdata_version_243(mesh: &mut Mesh) {
    if mesh.customdata_layers.contains(&CD_MCOL) {
        mesh.customdata_layers.retain(|&l| l != CD_MCOL);
        if !mesh.customdata_layers.contains(&CD_PROP_FLOAT) {
            mesh.customdata_layers.push(CD_PROP_FLOAT);
        }
        vcol_to_fcol(mesh);
    }
}

/// `do_version_free_effect_245`: particle effects are dropped (replaced by
/// the particle system); others are kept with flags sanitized.
pub fn do_version_free_effect_245(effect: &Effect) -> bool {
    // Returns true when the effect must be freed.
    effect.effect_type == EFF_PARTICLE
}

/// `do_version_free_effects_245`.
pub fn do_version_free_effects_245(effects: &mut Vec<Effect>) {
    effects.retain(|eff| !do_version_free_effect_245(eff));
}

/// `do_version_constraints_245`: clamp influence, drop target-less TrackTo.
pub fn do_version_constraints_245(constraints: &mut Vec<Constraint>) {
    for con in constraints.iter_mut() {
        con.influence = con.influence.clamp(0.0, 1.0);
    }
    constraints.retain(|con| {
        !(con.constraint_type == CONSTRAINT_TYPE_TRACKTO && con.target.is_none())
    });
}

/// `blo_do_version_old_trackto_to_constraints`: object-level TrackTo becomes
/// a real constraint.
pub fn blo_do_version_old_trackto_to_constraints(object: &mut Object) {
    if let Some(target) = object.old_trackto_target.take() {
        object.constraints.push(Constraint {
            constraint_type: CONSTRAINT_TYPE_TRACKTO,
            name: "Track To".to_string(),
            target: Some(target),
            influence: 1.0,
        });
    }
}

/// `strip_set_alpha_mode_cb`: sequencer callback forcing premultiplied
/// alpha for old strips. Returns true to keep iterating.
pub fn strip_set_alpha_mode_cb(strip: &mut Strip) -> bool {
    strip.alpha_mode = STRIP_ALPHA_PREMUL;
    true
}

/// `strip_set_blend_mode_cb`.
pub fn strip_set_blend_mode_cb(strip: &mut Strip) -> bool {
    strip.blend_mode = STRIP_BLEND_REPLACE;
    true
}

/// One row of the pre-2.50 gate table: (version, subversion, description).
pub const PRE250_GATES: &[(i32, i32, &str)] = &[
    (237, 0, "bone head/tail"),
    (238, 0, "bone roll"),
    (239, 0, "bone flags"),
    (241, 0, "node socket limits"),
    (242, 0, "node socket names + customdata"),
    (243, 0, "customdata float colors"),
    (245, 0, "effects/constraints/node trees"),
    (245, 2, "sequencer strip modes"),
    (246, 1, "idproperty group lengths"),
    (247, 6, "misc datablock fixups"),
    (248, 2, "misc datablock fixups"),
    (248, 3, "misc datablock fixups"),
];

/// `blo_do_versions_pre250`: dispatch the legacy conversions by file age.
/// Files at/after 2.50 skip everything.
pub fn blo_do_versions_pre250(fd: &mut FileData, _lib: Option<&Library>, bmain: &mut Main) {
    if !bmain.older_than(250, 0) {
        return;
    }
    if bmain.older_than(237, 0) {
        for bone in bmain.bones.iter_mut() {
            do_version_bone_head_tail_237(bone);
        }
    }
    if bmain.older_than(238, 0) {
        bone_version_238(&mut bmain.bones);
    }
    if bmain.older_than(239, 0) {
        bone_version_239(&mut bmain.bones);
    }
    if bmain.older_than(242, 0) {
        for mesh in bmain.meshes.iter_mut() {
            customdata_version_242(mesh);
        }
        for tree in bmain.node_trees.iter_mut() {
            ntree_version_242(tree);
            do_version_ntree_242_2(tree);
        }
    }
    if bmain.older_than(243, 0) {
        for mesh in bmain.meshes.iter_mut() {
            customdata_version_243(mesh);
        }
    }
    if bmain.older_than(245, 0) {
        for tree in bmain.node_trees.iter_mut() {
            ntree_version_245(fd, tree);
        }
        for object in bmain.objects.iter_mut() {
            do_version_free_effects_245(&mut object.effects);
            blo_do_version_old_trackto_to_constraints(object);
            do_version_constraints_245(&mut object.constraints);
        }
    }
    if bmain.older_than(245, 2) {
        for strip in bmain.strips.iter_mut() {
            strip_set_alpha_mode_cb(strip);
            strip_set_blend_mode_cb(strip);
        }
    }
    if bmain.older_than(246, 1) {
        idproperties_fix_group_lengths(&mut bmain.id_properties);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vcol_conversion() {
        let mut mesh = Mesh { vcol: vec![[255, 128, 0, 255]], ..Default::default() };
        vcol_to_fcol(&mut mesh);
        assert!(mesh.vcol.is_empty());
        assert!((mesh.fcol[0][1] - 128.0 / 255.0).abs() < 1e-6);
    }

    #[test]
    fn pre250_dispatch_and_skip() {
        let mut main = Main { versionfile: 244, ..Default::default() };
        main.objects.push(Object {
            name: "Cube".into(),
            effects: vec![Effect { effect_type: EFF_PARTICLE, flag: 0 }, Effect { effect_type: EFF_WAVE, flag: 0 }],
            old_trackto_target: Some("Empty".into()),
            ..Default::default()
        });
        main.strips.push(Strip::default());
        blo_do_versions_pre250(&mut FileData, None, &mut main);
        assert_eq!(main.objects[0].effects.len(), 1);
        assert_eq!(main.objects[0].constraints.len(), 1);
        assert_eq!(main.strips[0].alpha_mode, STRIP_ALPHA_PREMUL);
        // 2.50+ files untouched.
        let mut modern = Main { versionfile: 250, ..Default::default() };
        modern.strips.push(Strip::default());
        blo_do_versions_pre250(&mut FileData, None, &mut modern);
        assert_eq!(modern.strips[0].alpha_mode, STRIP_ALPHA_STRAIGHT);
    }

    #[test]
    fn idproperty_lengths_fixed_recursively() {
        let mut props = vec![IdProperty::Group(vec![(
            "arr".into(),
            IdProperty::Array { values: vec![1.0, 2.0], recorded_len: 99 },
        )])];
        idproperties_fix_group_lengths(&mut props);
        if let IdProperty::Group(items) = &props[0] {
            if let IdProperty::Array { recorded_len, .. } = &items[0].1 {
                assert_eq!(*recorded_len, 2);
            } else {
                panic!("expected array");
            }
        } else {
            panic!("expected group");
        }
    }

    #[test]
    fn bone_fixes() {
        let mut bones = vec![Bone {
            head: [0.0, 0.0, 0.0],
            tail: [0.0, 0.0, 0.0],
            roll: 4.0,
            flag: -1,
            ..Default::default()
        }];
        do_version_bone_head_tail_237(&mut bones[0]);
        assert_eq!(bones[0].tail, [0.0, 1.0, 0.0]);
        bone_version_238(&mut bones);
        assert!(bones[0].roll <= std::f32::consts::PI);
        bone_version_239(&mut bones);
        assert_eq!(bones[0].flag & (0b11 << 30), 0);
    }
}
