//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_device.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_device.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 556;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GLSL patch generation and capability derivation modelled; driver probing omitted";

/// Shader stages that receive generated GLSL patches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage { Vertex, Geometry, Fragment, Compute }

/// Capabilities influencing the generated patches.
#[derive(Clone, Copy, Debug, Default)]
pub struct DeviceCapabilities {
    pub clip_control: bool,
    pub derivative_control: bool,
    pub stencil_export: bool,
    pub barycentric: bool,
    pub ray_query: bool,
    pub provoking_vertex_last: bool,
    pub spirv_1_4: bool,
}

/// Build the per-stage GLSL preamble: capability defines plus builtin
/// aliases mapping Blender names onto Vulkan GLSL builtins.
pub fn glsl_patch(stage: ShaderStage, caps: &DeviceCapabilities) -> String {
    let mut out = String::new();
    if caps.clip_control { out.push_str("#define GPU_ARB_clip_control\n"); }
    if caps.derivative_control { out.push_str("#define GPU_ARB_derivative_control\n"); }
    if caps.stencil_export { out.push_str("#define GPU_ARB_shader_stencil_export\n"); }
    if caps.ray_query { out.push_str("#define GPU_EXT_RAY_QUERY\n"); }
    if caps.provoking_vertex_last { out.push_str("#define GPU_PROVOKING_VERTEX_LAST\n"); }
    match stage {
        ShaderStage::Vertex => {
            out.push_str("#define GPU_VERTEX_SHADER\n");
            out.push_str("#define gl_VertexID gl_VertexIndex\n");
            out.push_str("#define gpu_BaseInstance gl_BaseInstance\n");
            out.push_str("#define gpu_InstanceIndex gl_InstanceIndex\n");
            out.push_str("#define gl_InstanceID gl_InstanceIndex\n");
        }
        ShaderStage::Geometry => out.push_str("#define GPU_GEOMETRY_SHADER\n"),
        ShaderStage::Fragment => {
            out.push_str("#define GPU_FRAGMENT_SHADER\n");
            if caps.barycentric {
                out.push_str("#define gpu_BaryCoord gl_BaryCoordKHR\n");
                out.push_str("#define gpu_BaryCoordNoPersp gl_BaryCoordNoPerspKHR\n");
            }
        }
        ShaderStage::Compute => out.push_str("#define GPU_COMPUTE_SHADER\n"),
    }
    out
}

/// Extension name -> capability flag derivation used at device init.
pub fn capabilities_from_extensions(names: &[&str]) -> DeviceCapabilities {
    let has = |n: &str| names.contains(&n);
    DeviceCapabilities {
        clip_control: true,
        derivative_control: has("VK_KHR_shader_derivative_control"),
        stencil_export: has("VK_EXT_shader_stencil_export"),
        barycentric: has("VK_KHR_fragment_shader_barycentric"),
        ray_query: has("VK_KHR_ray_query"),
        provoking_vertex_last: has("VK_EXT_provoking_vertex"),
        spirv_1_4: has("VK_KHR_spirv_1_4"),
    }
}

/// Queue-family selection: first family with graphics+compute+transfer.
pub fn select_queue_family(families: &[u32]) -> Option<u32> {
    const GRAPHICS: u32 = 0x1;
    const COMPUTE: u32 = 0x2;
    const TRANSFER: u32 = 0x4;
    families.iter().position(|f| f & (GRAPHICS | COMPUTE) == GRAPHICS | COMPUTE)
        .or_else(|| families.iter().position(|f| f & GRAPHICS != 0))
        .map(|i| i as u32)
        .or_else(|| families.iter().position(|f| f & TRANSFER != 0).map(|i| i as u32))
}

/// Driver-version decoding for the common vendor encodings.
pub fn decode_driver_version(vendor_id: u32, version: u32) -> (u32, u32, u32) {
    if vendor_id == 0x10de {
        ((version >> 22) & 0x3ff, (version >> 14) & 0xff, (version >> 6) & 0xff)
    } else if cfg!(windows) && vendor_id == 0x8086 {
        (version >> 14, version & 0x3fff, 0)
    } else {
        (version >> 22, (version >> 12) & 0x3ff, version & 0xfff)
    }
}

/// Submission bookkeeping performed by the device implementation.
#[derive(Debug, Default)]
pub struct DeviceSubmissionState {
    pub next_timeline: u64,
    pub finished_timeline: u64,
    pub submits: u64,
}
impl DeviceSubmissionState {
    pub fn submit(&mut self) -> u64 {
        self.next_timeline += 1;
        self.submits += 1;
        self.next_timeline
    }
    pub fn wait(&mut self, value: u64) {
        self.finished_timeline = self.finished_timeline.max(value.min(self.next_timeline));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn patches() {
        let caps = capabilities_from_extensions(&["VK_KHR_fragment_shader_barycentric"]);
        let frag = glsl_patch(ShaderStage::Fragment, &caps);
        assert!(frag.contains("gpu_BaryCoord"));
        let vert = glsl_patch(ShaderStage::Vertex, &caps);
        assert!(vert.contains("gl_VertexIndex"));
        assert!(!vert.contains("gpu_BaryCoord"));
    }
    #[test]
    fn queue_selection() {
        assert_eq!(select_queue_family(&[0x4, 0x7]), Some(1));
        assert_eq!(select_queue_family(&[0x2]), None);
    }
}
