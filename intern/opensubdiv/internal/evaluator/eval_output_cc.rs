//! Rust port of upstream Blender file `intern/opensubdiv/internal/evaluator/eval_output.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/evaluator/eval_output.cc";
pub const ORIGINAL_LINES: u32 = 20;
pub const STATUS: &str = "written";

//! is_adaptive discriminators: first patch array's descriptor flag, for
//! CPU (GetPatchArrayBuffer()[0]) and GPU (GetPatchArrays()[0]) tables.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PatchDescriptorInfo { pub is_adaptive: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PatchArrayInfo { pub descriptor: PatchDescriptorInfo }

#[derive(Clone, Debug, Default)]
pub struct CpuPatchTableStandIn { pub patch_array_buffer: Vec<PatchArrayInfo> }
#[derive(Clone, Debug, Default)]
pub struct GpuPatchTableStandIn { pub patch_arrays: Vec<PatchArrayInfo> }

pub fn is_adaptive_cpu(patch_table: &CpuPatchTableStandIn) -> bool {
    patch_table.patch_array_buffer[0].descriptor.is_adaptive
}
pub fn is_adaptive_gpu(patch_table: &GpuPatchTableStandIn) -> bool {
    patch_table.patch_arrays[0].descriptor.is_adaptive
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_array_decides() {
        let cpu = CpuPatchTableStandIn { patch_array_buffer: vec![
            PatchArrayInfo { descriptor: PatchDescriptorInfo { is_adaptive: true } },
            PatchArrayInfo::default(),
        ]};
        assert!(is_adaptive_cpu(&cpu));
        assert!(!is_adaptive_gpu(&GpuPatchTableStandIn {
            patch_arrays: vec![PatchArrayInfo::default()],
        }));
    }
}
