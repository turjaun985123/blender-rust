//! Rust port of upstream `source/blender/blenloader/intern/versioning_504.cc`.
//!
//! Versioning for files older than Blender 5.4 subversions 1..=15, over
//! stand-in DNA: voxel-node input, mesh radial symmetry flag, brush tip
//! roundness/curves/angle, compositor proxy scale, float socket precision,
//! sequencer region alignment, automasking, data-transfer types, workspace
//! strip-range flag and closure socket defaults.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_504.cc";
pub const ORIGINAL_LINES: u32 = 315;
pub const STATUS: &str = "written";

use std::f32::consts::PI;

pub const NTREE_GEOMETRY: i32 = 3;
pub const SOCK_FLOAT: i32 = 1;
pub const SOCK_CLOSURE: i32 = 21;
pub const OB_MODE_SCULPT: i32 = 1 << 1;
pub const OB_MODE_TEXTURE_PAINT: i32 = 1 << 4;
pub const ME_SYMMETRY_RADIAL: i32 = 1 << 3;
pub const WORKSPACE_USE_STRIP_SCENE_RANGE_FOR_PLAYBACK: i32 = 1 << 5;
pub const V2D_ALIGN_NO_NEG_Y: i32 = 1 << 2;
pub const BRUSH_TIP_RAKE: i32 = 1 << 0;
pub const MTEX_MAP_MODE_STENCIL: i32 = 2;
// DataTransfer types (subset).
pub const DT_TYPE_MPROPCOL_VERT: i32 = 1 << 16;
pub const DT_TYPE_MLOOPCOL_VERT: i32 = 1 << 17;
pub const DT_TYPE_MPROPCOL_LOOP: i32 = 1 << 18;
pub const DT_TYPE_MLOOPCOL_LOOP: i32 = 1 << 19;
// Deprecated paint flags reused as "curve was inverted" markers.
pub const BRUSH_PAINT_UNUSED_3: i32 = 1 << 10;
pub const BRUSH_PAINT_UNUSED_4: i32 = 1 << 11;
pub const BRUSH_PAINT_UNUSED_5: i32 = 1 << 12;
pub const BRUSH_PAINT_UNUSED_6: i32 = 1 << 13;

#[derive(Debug, Clone, PartialEq)]
pub enum SocketValue {
    Float { value: f32, step: f32, precision: i32 },
    Bool(bool),
    Closure,
    None,
}

#[derive(Debug, Clone)]
pub struct BNodeSocket {
    pub name: String,
    pub socket_type: i32,
    pub default_value: SocketValue,
}

#[derive(Debug, Clone, Default)]
pub struct BNode {
    pub idname: String,
    pub inputs: Vec<BNodeSocket>,
    pub outputs: Vec<BNodeSocket>,
}

#[derive(Debug, Clone, Default)]
pub struct BNodeTree {
    pub tree_type: i32,
    pub nodes: Vec<BNode>,
    /// Interface sockets' default values (float precision versioning).
    pub interface_values: Vec<(i32, SocketValue)>,
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub radial_symmetry: [i32; 3],
    pub symmetry: i32,
}

/// Curve stand-in: `inverted` distinguishes default vs inverted default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurveMapping {
    pub inverted: bool,
}
pub fn default_curve() -> CurveMapping {
    CurveMapping { inverted: false }
}
pub fn default_curve_inverted() -> CurveMapping {
    CurveMapping { inverted: true }
}

#[derive(Debug, Clone, Default)]
pub struct MTex {
    pub brush_map_mode: i32,
    pub rot_legacy: f32,
    pub stencil_angle: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Brush {
    pub ob_mode: i32,
    pub sculpt_brush_type: i32,
    pub tip_roundness: f32,
    pub tip_scale_x: f32,
    pub paint_flags: i32,
    pub has_automasking: bool,
    pub has_curves: bool,
    pub curve_plane_offset: Option<CurveMapping>,
    pub curve_area_radius: Option<CurveMapping>,
    pub curve_flow: Option<CurveMapping>,
    pub curve_wet_mix: Option<CurveMapping>,
    pub curve_wet_persistence: Option<CurveMapping>,
    pub curve_density: Option<CurveMapping>,
    pub tip_flags: i32,
    pub tip_random_angle: f32,
    pub tip_angle: f32,
    pub mtex: MTex,
    pub mask_mtex: MTex,
}

/// Sculpt brush types that gained tip roundness in 5.4 (SCULPT_BRUSH_TYPE_*).
pub const TIP_ROUNDNESS_BRUSH_TYPES: &[i32] = &[
    2,  // BLOB
    3,  // CLAY
    5,  // CREASE
    6,  // DRAW
    7,  // DRAW_SHARP
    9,  // GRAB
    10, // INFLATE
    12, // LAYER
    15, // NUDGE
    17, // PINCH
    18, // PLANE
    21, // SCENE_PROJECT
    23, // SLIDE_RELAX
    24, // SMOOTH
    27, // THUMB
];

#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub compositor_proxy_preview_scale: i32,
    pub imapaint_has_automasking: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Modifier {
    pub is_data_transfer: bool,
    pub data_types: i32,
}

#[derive(Debug, Clone, Default)]
pub struct Object {
    pub modifiers: Vec<Modifier>,
}

#[derive(Debug, Clone, Default)]
pub struct Screen {
    /// v2d.align of the sequencer timeline (window) region, if present.
    pub seq_timeline_v2d_align: Option<i32>,
}

#[derive(Debug, Clone, Default)]
pub struct WorkSpace {
    pub flags: i32,
}

#[derive(Debug, Default)]
pub struct FileData;
#[derive(Debug, Default)]
pub struct Library;

#[derive(Debug, Default)]
pub struct Main {
    pub versionfile: i32,
    pub subversionfile: i32,
    pub node_trees: Vec<BNodeTree>,
    pub meshes: Vec<Mesh>,
    pub brushes: Vec<Brush>,
    pub scenes: Vec<Scene>,
    pub objects: Vec<Object>,
    pub screens: Vec<Screen>,
    pub workspaces: Vec<WorkSpace>,
}

impl Main {
    pub fn older_than(&self, ver: i32, subver: i32) -> bool {
        !(self.versionfile > ver || (self.versionfile == ver && self.subversionfile >= subver))
    }
}

/// `do_versions_after_linking_504`: empty in the original.
pub fn do_versions_after_linking_504(_fd: &mut FileData, _bmain: &mut Main) {
    // Always bump subversion in BKE_blender_version.h when adding versioning
    // code here, and wrap it inside a MAIN_VERSION_FILE_ATLEAST check.
}

/// `version_float_socket_value_precision`: zero step is invalid and marks
/// pre-5.4.7 sockets; fixing it makes the versioning idempotent.
pub fn version_float_socket_value_precision(value: &mut SocketValue) {
    if let SocketValue::Float { step, precision, .. } = value {
        if *step == 0.0 {
            *step = 0.1;
            *precision = 3;
        }
    }
}

/// `version_float_socket_precision`: all node + interface float sockets.
pub fn version_float_socket_precision(bmain: &mut Main) {
    for tree in bmain.node_trees.iter_mut() {
        for node in tree.nodes.iter_mut() {
            for socket in node.inputs.iter_mut().chain(node.outputs.iter_mut()) {
                if socket.socket_type == SOCK_FLOAT {
                    version_float_socket_value_precision(&mut socket.default_value);
                }
            }
        }
        for (socket_type, value) in tree.interface_values.iter_mut() {
            if *socket_type == SOCK_FLOAT {
                version_float_socket_value_precision(value);
            }
        }
    }
}

fn curve_from_flag(flags: i32, unused_bit: i32) -> CurveMapping {
    if flags & unused_bit != 0 {
        default_curve_inverted()
    } else {
        default_curve()
    }
}

/// `blo_do_versions_504`.
pub fn blo_do_versions_504(_fd: &mut FileData, _lib: Option<&Library>, bmain: &mut Main) {
    // 504.1: disable "Set Background Value" to keep old Deactivate Voxels
    // behavior.
    if bmain.older_than(504, 1) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_GEOMETRY {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.idname == "GeometryNodeGridDeactivateVoxels"
                    && !node.inputs.iter().any(|s| s.name == "Set Background Value")
                {
                    node.inputs.push(BNodeSocket {
                        name: "Set Background Value".to_string(),
                        socket_type: 5, // SOCK_BOOLEAN
                        default_value: SocketValue::Bool(false),
                    });
                }
            }
        }
    }
    // 504.2: radial symmetry counts imply the radial symmetry flag.
    if bmain.older_than(504, 2) {
        for mesh in bmain.meshes.iter_mut() {
            if mesh.radial_symmetry.iter().any(|&n| n > 1) {
                mesh.symmetry |= ME_SYMMETRY_RADIAL;
            }
        }
    }
    // 504.3: tip roundness was meaningless for these sculpt brushes before.
    if bmain.older_than(504, 3) {
        for brush in bmain.brushes.iter_mut() {
            if brush.ob_mode & OB_MODE_SCULPT == 0 {
                continue;
            }
            if TIP_ROUNDNESS_BRUSH_TYPES.contains(&brush.sculpt_brush_type) {
                brush.tip_roundness = 1.0;
                brush.tip_scale_x = 1.0;
            }
        }
    }
    // 504.4: default compositor proxy preview scale.
    if bmain.older_than(504, 4) {
        for scene in bmain.scenes.iter_mut() {
            scene.compositor_proxy_preview_scale = 50;
        }
    }
    // 504.7: float socket step/precision defaults.
    if bmain.older_than(504, 7) {
        version_float_socket_precision(bmain);
    }
    // 504.8: sequencer timeline may show negative Y again.
    if bmain.older_than(504, 8) {
        for screen in bmain.screens.iter_mut() {
            if let Some(align) = &mut screen.seq_timeline_v2d_align {
                *align &= !V2D_ALIGN_NO_NEG_Y;
            }
        }
    }
    // 504.9: texture-paint automasking settings.
    if bmain.older_than(504, 9) {
        for brush in bmain.brushes.iter_mut() {
            if brush.ob_mode & OB_MODE_TEXTURE_PAINT != 0 {
                brush.has_automasking = true;
            }
        }
        for scene in bmain.scenes.iter_mut() {
            scene.imapaint_has_automasking = true;
        }
    }
    // 504.10: legacy DT_TYPE_VCOL bit now means vertex property colors;
    // when set alone, also enable loop colors to preserve transfer.
    if bmain.older_than(504, 10) {
        for object in bmain.objects.iter_mut() {
            for md in object.modifiers.iter_mut() {
                if md.is_data_transfer
                    && md.data_types & DT_TYPE_MPROPCOL_VERT != 0
                    && md.data_types & DT_TYPE_MLOOPCOL_VERT == 0
                {
                    md.data_types |= DT_TYPE_MPROPCOL_LOOP | DT_TYPE_MLOOPCOL_LOOP;
                }
            }
        }
    }
    // 504.11: scene strip range for playback on by default.
    if bmain.older_than(504, 11) {
        for workspace in bmain.workspaces.iter_mut() {
            workspace.flags |= WORKSPACE_USE_STRIP_SCENE_RANGE_FOR_PLAYBACK;
        }
    }
    // 504.12: ensure brush curves exist.
    if bmain.older_than(504, 12) {
        for brush in bmain.brushes.iter_mut() {
            brush.has_curves = true;
        }
    }
    // 504.13: new pressure curves; inversion was encoded in deprecated
    // paint flags.
    if bmain.older_than(504, 13) {
        for brush in bmain.brushes.iter_mut() {
            if brush.curve_plane_offset.is_none() {
                brush.curve_plane_offset = Some(default_curve());
            }
            if brush.curve_area_radius.is_none() {
                brush.curve_area_radius = Some(default_curve());
            }
            if brush.curve_flow.is_none() {
                brush.curve_flow = Some(curve_from_flag(brush.paint_flags, BRUSH_PAINT_UNUSED_3));
            }
            if brush.curve_wet_mix.is_none() {
                brush.curve_wet_mix = Some(curve_from_flag(brush.paint_flags, BRUSH_PAINT_UNUSED_4));
            }
            if brush.curve_wet_persistence.is_none() {
                brush.curve_wet_persistence =
                    Some(curve_from_flag(brush.paint_flags, BRUSH_PAINT_UNUSED_5));
            }
            if brush.curve_density.is_none() {
                brush.curve_density = Some(curve_from_flag(brush.paint_flags, BRUSH_PAINT_UNUSED_6));
            }
            brush.paint_flags &=
                !(BRUSH_PAINT_UNUSED_3 | BRUSH_PAINT_UNUSED_4 | BRUSH_PAINT_UNUSED_5 | BRUSH_PAINT_UNUSED_6);
        }
    }
    // 504.14: brush tip angle moves from texture slots onto the brush.
    if bmain.older_than(504, 14) {
        for brush in bmain.brushes.iter_mut() {
            brush.tip_flags |= BRUSH_TIP_RAKE;
            brush.tip_random_angle = 2.0 * PI;
            let mut tip_angle = 0.0f32;
            if brush.mtex.brush_map_mode != MTEX_MAP_MODE_STENCIL {
                tip_angle = brush.mtex.rot_legacy;
            }
            if tip_angle == 0.0
                && brush.mask_mtex.brush_map_mode != MTEX_MAP_MODE_STENCIL
                && brush.ob_mode & OB_MODE_TEXTURE_PAINT != 0
            {
                tip_angle = brush.mask_mtex.rot_legacy;
            }
            brush.tip_angle = tip_angle;
            if brush.mtex.brush_map_mode == MTEX_MAP_MODE_STENCIL {
                brush.mtex.stencil_angle = brush.mtex.rot_legacy;
            }
            if brush.mask_mtex.brush_map_mode == MTEX_MAP_MODE_STENCIL {
                brush.mask_mtex.stencil_angle = brush.mask_mtex.rot_legacy;
            }
        }
    }
    // 504.15: closure sockets always carry a default value.
    if bmain.older_than(504, 15) {
        for tree in bmain.node_trees.iter_mut() {
            for node in tree.nodes.iter_mut() {
                for socket in node.inputs.iter_mut().chain(node.outputs.iter_mut()) {
                    if socket.socket_type == SOCK_CLOSURE
                        && socket.default_value == SocketValue::None
                    {
                        socket.default_value = SocketValue::Closure;
                    }
                }
            }
        }
    }
    // Always bump subversion in BKE_blender_version.h when adding versioning
    // code here, and wrap it inside a MAIN_VERSION_FILE_ATLEAST check.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn old_main() -> Main {
        Main { versionfile: 503, subversionfile: 0, ..Default::default() }
    }

    #[test]
    fn voxel_node_gets_disabled_background_input() {
        let mut main = old_main();
        main.node_trees.push(BNodeTree {
            tree_type: NTREE_GEOMETRY,
            nodes: vec![BNode { idname: "GeometryNodeGridDeactivateVoxels".into(), ..Default::default() }],
            interface_values: Vec::new(),
        });
        blo_do_versions_504(&mut FileData, None, &mut main);
        let socket = &main.node_trees[0].nodes[0].inputs[0];
        assert_eq!(socket.name, "Set Background Value");
        assert_eq!(socket.default_value, SocketValue::Bool(false));
        // Idempotent for current files.
        let mut current = Main { versionfile: 504, subversionfile: 15, ..Default::default() };
        current.node_trees = main.node_trees.clone();
        blo_do_versions_504(&mut FileData, None, &mut current);
        assert_eq!(current.node_trees[0].nodes[0].inputs.len(), 1);
    }

    #[test]
    fn float_precision_idempotent() {
        let mut value = SocketValue::Float { value: 1.0, step: 0.0, precision: 0 };
        version_float_socket_value_precision(&mut value);
        assert_eq!(value, SocketValue::Float { value: 1.0, step: 0.1, precision: 3 });
        version_float_socket_value_precision(&mut value);
        assert_eq!(value, SocketValue::Float { value: 1.0, step: 0.1, precision: 3 });
    }

    #[test]
    fn brush_and_mesh_gates() {
        let mut main = old_main();
        main.meshes.push(Mesh { radial_symmetry: [1, 4, 1], symmetry: 0 });
        main.brushes.push(Brush {
            ob_mode: OB_MODE_SCULPT | OB_MODE_TEXTURE_PAINT,
            sculpt_brush_type: 6, // DRAW
            paint_flags: BRUSH_PAINT_UNUSED_3,
            mtex: MTex { brush_map_mode: 0, rot_legacy: 0.5, stencil_angle: 0.0 },
            ..Default::default()
        });
        blo_do_versions_504(&mut FileData, None, &mut main);
        assert!(main.meshes[0].symmetry & ME_SYMMETRY_RADIAL != 0);
        let brush = &main.brushes[0];
        assert_eq!(brush.tip_roundness, 1.0);
        assert_eq!(brush.curve_flow, Some(default_curve_inverted()));
        assert_eq!(brush.paint_flags & BRUSH_PAINT_UNUSED_3, 0);
        assert_eq!(brush.tip_angle, 0.5);
        assert!(brush.has_automasking && brush.has_curves);
    }

    #[test]
    fn data_transfer_legacy_vcol() {
        let mut main = old_main();
        main.objects.push(Object {
            modifiers: vec![
                Modifier { is_data_transfer: true, data_types: DT_TYPE_MPROPCOL_VERT },
                Modifier {
                    is_data_transfer: true,
                    data_types: DT_TYPE_MPROPCOL_VERT | DT_TYPE_MLOOPCOL_VERT,
                },
            ],
        });
        blo_do_versions_504(&mut FileData, None, &mut main);
        assert!(main.objects[0].modifiers[0].data_types & DT_TYPE_MLOOPCOL_LOOP != 0);
        assert_eq!(
            main.objects[0].modifiers[1].data_types,
            DT_TYPE_MPROPCOL_VERT | DT_TYPE_MLOOPCOL_VERT
        );
    }
}
