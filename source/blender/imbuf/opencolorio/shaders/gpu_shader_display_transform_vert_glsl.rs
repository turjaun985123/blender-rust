//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/shaders/gpu_shader_display_transform_vert.glsl` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/shaders/gpu_shader_display_transform_vert.glsl";
pub const ORIGINAL_LINES: u32 = 12;
pub const STATUS: &str = "written";

/// Vertex stage: clip position from ModelViewProjectionMatrix, pass UV.
pub fn vertex_main(mvp: &[[f32; 4]; 4], pos: [f32; 2], tex_coord: [f32; 2])
    -> ([f32; 4], [f32; 2])
{
    let v = [pos[0], pos[1], 0.0, 1.0];
    let mut clip = [0.0f32; 4];
    for i in 0..4 {
        clip[i] = mvp[i][0] * v[0] + mvp[i][1] * v[1]
            + mvp[i][2] * v[2] + mvp[i][3] * v[3];
    }
    (clip, tex_coord)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn identity_mvp() {
        let mvp = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
                   [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
        let (clip, uv) = vertex_main(&mvp, [0.5, -0.5], [0.25, 0.75]);
        assert_eq!(clip, [0.5, -0.5, 0.0, 1.0]);
        assert_eq!(uv, [0.25, 0.75]);
    }
}
