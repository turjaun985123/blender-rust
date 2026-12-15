//! Gizmo draw helpers: geometry-info batches and immediate-mode
//! vertex streams. GPU submission is recorded as draw commands;
//! primitive expansion (line-loop / tri-fan fallbacks) is real.
pub const ORIGINAL_PATH: &str = "source/blender/editors/gizmo_library/gizmo_draw_utils.cc";
pub const ORIGINAL_LINES: u32 = 103;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimType { Lines, LineLoop, Tris, TriFan, Points }
#[derive(Clone, Debug, PartialEq)]
pub struct DrawCommand {
    pub prim: PrimType,
    pub verts: Vec<[f32; 3]>,
    pub color: [f32; 4],
    pub shader: &'static str,
}
/// wm_gizmo_geometryinfo_draw: builds a triangle batch with a single
/// "pos" attribute and uniform color. `select` is unused upstream.
pub fn wm_gizmo_geometryinfo_draw(
    verts: &[[f32; 3]], indices: &[u16], _select: bool, color: [f32; 4],
) -> DrawCommand {
    let expanded = indices.iter()
        .filter_map(|&i| verts.get(i as usize).copied())
        .collect();
    DrawCommand { prim: PrimType::Tris, verts: expanded, color,
                  shader: "GPU_SHADER_3D_UNIFORM_COLOR" }
}
/// wm_gizmo_vec_draw with Metal/Vulkan fallbacks: line loops become
/// segment pairs, triangle fans become triangle lists.
pub fn wm_gizmo_vec_draw(color: [f32; 4], verts: &[[f32; 3]], prim: PrimType) -> DrawCommand {
    let out = match prim {
        PrimType::LineLoop => {
            if verts.is_empty() { Vec::new() } else {
                let mut v = Vec::with_capacity(verts.len() * 2);
                v.push(verts[0]);
                for p in &verts[1..] { v.push(*p); v.push(*p); }
                v.push(verts[0]);
                v
            }
        }
        PrimType::TriFan => {
            let mut v = Vec::new();
            if verts.len() >= 3 {
                for i in 0..verts.len() - 2 {
                    v.extend_from_slice(&[verts[0], verts[i + 1], verts[i + 2]]);
                }
            }
            v
        }
        _ => verts.to_vec(),
    };
    let prim = match prim {
        PrimType::LineLoop => PrimType::Lines,
        PrimType::TriFan => PrimType::Tris,
        other => other,
    };
    DrawCommand { prim, verts: out, color, shader: "immUniformColor" }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn line_loop_expands_to_segments() {
        let v = [[0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]];
        let cmd = wm_gizmo_vec_draw([1.0; 4], &v, PrimType::LineLoop);
        assert_eq!(cmd.prim, PrimType::Lines);
        assert_eq!(cmd.verts.len(), 6);
        assert_eq!(cmd.verts[5], v[0]);
    }
    #[test]
    fn tri_fan_expands() {
        let v = [[0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
        let cmd = wm_gizmo_vec_draw([1.0; 4], &v, PrimType::TriFan);
        assert_eq!(cmd.verts.len(), 6);
    }
    #[test]
    fn geometry_draw_expands_indices() {
        let cmd = wm_gizmo_geometryinfo_draw(&[[0.0; 3], [1.0; 3]], &[0, 1, 0], false, [1.0; 4]);
        assert_eq!(cmd.verts.len(), 3);
    }
}
