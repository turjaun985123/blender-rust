//! Precompute dispatch description: RGBA32F 3-D image, LUT compute shader, workgroup sizing, barrier and host readback. GPU execution is described, not performed.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_precompute.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live GPU texture/shader creation, compute dispatch and host readback omitted (described as a dispatch plan)";

/// Compute workgroup edge in x/y (LUT_WORKGROUP_SIZE upstream).
pub const LUT_WORKGROUP_SIZE: i32 = 16;
pub const PRECOMPUTE_SHADER_NAME: &str = "eevee_lut_comp";
pub const PRECOMPUTE_TEXTURE_NAME: &str = "Precompute";
pub const PRECOMPUTE_PASS_NAME: &str = "Precompute";
/// Image format of the generated table.
pub const PRECOMPUTE_FORMAT: &str = "SFLOAT_32_32_32_32";

/// Everything needed to run one LUT generation dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrecomputePlan {
    pub precompute_type: u32,
    pub table_extent: [i32; 3],
    pub dispatch_size: [i32; 3],
    /// Texture usage: shader write + host read.
    pub usage_shader_write: bool,
    pub usage_host_read: bool,
    /// Barrier after dispatch, before readback.
    pub barrier_texture_update: bool,
    pub readback_float4: bool,
    pub unbind_and_free_shader: bool,
}
pub fn precompute_plan(precompute_type: u32, table_extent: [i32; 3])
    -> PrecomputePlan {
    let ceil_div = |a: i32, b: i32| (a + b - 1) / b;
    PrecomputePlan {
        precompute_type,
        table_extent,
        dispatch_size: [ceil_div(table_extent[0], LUT_WORKGROUP_SIZE),
                        ceil_div(table_extent[1], LUT_WORKGROUP_SIZE),
                        table_extent[2]],
        usage_shader_write: true,
        usage_host_read: true,
        barrier_texture_update: true,
        readback_float4: true,
        unbind_and_free_shader: true,
    }
}

/// Push constants bound to the compute pass, in order.
pub fn push_constants(plan: &PrecomputePlan) -> [(&'static str, PushValue); 2] {
    [("type", PushValue::Int(plan.precompute_type as i32)),
     ("extent", PushValue::Int3(plan.table_extent))]
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushValue { Int(i32), Int3([i32; 3]) }

/// Expected readback element count for an extent.
pub fn readback_len(table_extent: [i32; 3]) -> usize {
    (table_extent[0].max(0) * table_extent[1].max(0)
        * table_extent[2].max(0)) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dispatch_sizing() {
        // Usage example from the header: 64x64x1 GGX split-sum.
        let plan = precompute_plan(0, [64, 64, 1]);
        assert_eq!(plan.dispatch_size, [4, 4, 1]);
        assert_eq!(precompute_plan(2, [64, 64, 16]).dispatch_size, [4, 4, 16]);
        assert_eq!(readback_len([64, 64, 16]), 65536);
        assert_eq!(push_constants(&plan)[0].0, "type");
    }
}
