//! Rust equivalent of upstream `source/blender/draw/engines/select/shaders/select_lib.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Selection output library: bitmap / pick-all / pick-nearest atomic writes.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/select/shaders/select_lib.bsl.hh";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage { Vertex, Fragment, Compute, Geometry, Library }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access { Read, Write, ReadWrite }
#[derive(Clone, Debug)]
pub struct Binding { pub slot: i32, pub kind: &'static str, pub name: &'static str, pub access: Access }
#[derive(Clone, Debug)]
pub struct PipelineDef { pub name: &'static str, pub kind: &'static str, pub stages: &'static str }
pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];

pub const INCLUDES: &[&str] = &["select_defines.hh", "select_shader_shared.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: -3, kind: "uniform", name: "SelectInfoData select_info_buf (slot SELECT_DATA)", access: Access::Read },
    Binding { slot: -3, kind: "storage", name: "const uint (slot SELECT_ID_IN)", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool selectable", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// uniform(4) SelectInfoData, storage(5,read) in ids, storage(6,rw) out.
// SELECT_ALL: optional cursor radius test, atomicOr bit id%32 in word id/32.
// SELECT_PICK_ALL: atomicMin depth bits. SELECT_PICK_NEAREST: atomicMin
// packed (depth24<<8)|chebyshev_dist, rejected when dist >= 0xFF.
"#;

pub const SELECT_DATA: i32 = 4;
pub const SELECT_ID_IN: i32 = 5;
pub const SELECT_ID_OUT: i32 = 6;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum SelectType { SelectAll = 0, SelectPickAll = 1, SelectPickNearest = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SelectInfoData { pub cursor: [i32;2], pub mode: u32, pub radius: i32 }
/// CPU mirror of select_id_output (atomics become plain min/or).
pub fn select_id_output(info: &SelectInfoData, out: &mut [u32], id: u32, frag_coord: Float4) {
    if id == u32::MAX { return; }
    match info.mode {
        0 => {
            if info.radius > 0 {
                let c = [frag_coord[0] as i32 - info.cursor[0],
                         frag_coord[1] as i32 - info.cursor[1]];
                let dist_sq = (c[0]*c[0] + c[1]*c[1]) as u32;
                let rad_sq = (info.radius * info.radius) as u32;
                if dist_sq > rad_sq { return; }
            }
            out[(id/32) as usize] |= 1u32 << (id % 32);
        }
        1 => {
            let v = frag_coord[2].to_bits();
            let slot = &mut out[id as usize];
            *slot = (*slot).min(v);
        }
        _ => {
            let c = [(frag_coord[0] as i32 - info.cursor[0]).abs(),
                     (frag_coord[1] as i32 - info.cursor[1]).abs()];
            let dist = c[0].max(c[1]) as u32;
            let depth = (frag_coord[2] * 0x00FF_FFFFu32 as f32) as u32;
            if dist < 0xFF {
                let v = (depth << 8) | dist;
                let slot = &mut out[id as usize];
                *slot = (*slot).min(v);
            }
        }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn output_modes() {
        let mut out = [0u32; 4];
        let info = SelectInfoData { cursor:[10,10], mode:0, radius:5 };
        select_id_output(&info,&mut out,33,[12.0,10.0,0.5,1.0]);
        assert_eq!(out[1], 0b10);
        select_id_output(&info,&mut out,34,[30.0,10.0,0.5,1.0]);
        assert_eq!(out[1], 0b10); // outside radius
        let mut out2 = [u32::MAX; 2];
        let info2 = SelectInfoData { cursor:[0,0], mode:2, radius:0 };
        select_id_output(&info2,&mut out2,0,[3.0,1.0,0.5,1.0]);
        assert_eq!(out2[0] & 0xFF, 3);
        select_id_output(&info2,&mut out2,u32::MAX,[0.0,0.0,0.0,1.0]);
    }
}
