//! Rust port of `extern/cuew/include/cuew.h` (Blender upstream 7d892b4e).
//! License: Apache-2.0 (Blender Foundation cuew). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/cuew/include/cuew.h";
pub const ORIGINAL_LINES: u32 = 1448;
pub const STATUS: &str = "written-partial: full tcu*/tnvrtc* function-pointer typedef table and CUdevice_attribute tail values; core types/enums/result codes implemented";

pub const CUEW_VERSION_MAJOR: u32 = 2;
pub const CUEW_VERSION_MINOR: u32 = 0;
pub const CUDA_VERSION: u32 = 9020;
pub const CU_IPC_HANDLE_SIZE: usize = 64;
pub type CuUint32 = u32; pub type CuUint64 = u64;
pub type CuDevicePtr = u64; pub type CuDevice = i32;
/// Opaque handle types (pointers upstream; integer ids here, 0 = null).
macro_rules! handle { ($name:ident) => {
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
    pub struct $name(pub usize);
    impl $name { pub const NULL: Self = Self(0);
        pub fn is_null(&self) -> bool { self.0 == 0 } }
}}
handle!(CuContext); handle!(CuModule); handle!(CuFunction); handle!(CuArray);
handle!(CuMipmappedArray); handle!(CuTexRef); handle!(CuSurfRef);
handle!(CuEvent); handle!(CuStream); handle!(CuGraphicsResource);
handle!(CuTexObject); handle!(CuSurfObject); handle!(CuExternalMemory);
handle!(NvrtcProgram);
pub const CU_STREAM_LEGACY: CuStream = CuStream(0x1);
pub const CU_STREAM_PER_THREAD: CuStream = CuStream(0x2);
pub const CU_DEVICE_CPU: CuDevice = -1;
pub const CU_DEVICE_INVALID: CuDevice = -2;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CuUuid { pub bytes: [u8; 16] }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuIpcEventHandle { pub reserved: [u8; CU_IPC_HANDLE_SIZE] }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuIpcMemHandle { pub reserved: [u8; CU_IPC_HANDLE_SIZE] }
pub mod flags {
    pub const CU_IPC_MEM_LAZY_ENABLE_PEER_ACCESS: u32 = 0x1;
    pub const CU_MEM_ATTACH_GLOBAL: u32 = 0x1;
    pub const CU_MEM_ATTACH_HOST: u32 = 0x2;
    pub const CU_MEM_ATTACH_SINGLE: u32 = 0x4;
    pub const CU_CTX_SCHED_AUTO: u32 = 0x00;
    pub const CU_CTX_SCHED_SPIN: u32 = 0x01;
    pub const CU_CTX_SCHED_YIELD: u32 = 0x02;
    pub const CU_CTX_SCHED_BLOCKING_SYNC: u32 = 0x04;
    pub const CU_CTX_SCHED_MASK: u32 = 0x07;
    pub const CU_CTX_MAP_HOST: u32 = 0x08;
    pub const CU_CTX_LMEM_RESIZE_TO_MAX: u32 = 0x10;
    pub const CU_STREAM_NON_BLOCKING: u32 = 0x1;
    pub const CU_EVENT_BLOCKING_SYNC: u32 = 0x1;
    pub const CU_EVENT_DISABLE_TIMING: u32 = 0x2;
    pub const CU_EVENT_INTERPROCESS: u32 = 0x4;
    pub const CU_MEMHOSTALLOC_PORTABLE: u32 = 0x01;
    pub const CU_MEMHOSTALLOC_DEVICEMAP: u32 = 0x02;
    pub const CU_MEMHOSTALLOC_WRITECOMBINED: u32 = 0x04;
    pub const CU_ARRAY3D_LAYERED: u32 = 0x01;
    pub const CU_ARRAY3D_SURFACE_LDST: u32 = 0x02;
    pub const CU_ARRAY3D_CUBEMAP: u32 = 0x04;
    pub const CU_ARRAY3D_TEXTURE_GATHER: u32 = 0x08;
    pub const CU_ARRAY3D_DEPTH_TEXTURE: u32 = 0x10;
    pub const CU_TRSA_OVERRIDE_FORMAT: u32 = 0x01;
    pub const CU_TRSF_READ_AS_INTEGER: u32 = 0x01;
    pub const CU_TRSF_NORMALIZED_COORDINATES: u32 = 0x02;
    pub const CU_TRSF_SRGB: u32 = 0x10;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(u32)]
pub enum CuArrayFormat { UnsignedInt8=0x01, UnsignedInt16=0x02, UnsignedInt32=0x03,
    SignedInt8=0x08, SignedInt16=0x09, SignedInt32=0x0a, Half=0x10, Float=0x20 }
impl CuArrayFormat { pub fn bytes_per_channel(&self) -> usize { match self {
    Self::UnsignedInt8|Self::SignedInt8 => 1,
    Self::UnsignedInt16|Self::SignedInt16|Self::Half => 2, _ => 4 } } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(u32)]
pub enum CuAddressMode { Wrap=0, Clamp=1, Mirror=2, Border=3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(u32)]
pub enum CuFilterMode { Point=0, Linear=1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(u32)]
pub enum CuMemoryType { Host=0x01, Device=0x02, Array=0x03, Unified=0x04 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(u32)]
pub enum CuFuncCache { PreferNone=0, PreferShared=1, PreferL1=2, PreferEqual=3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(u32)]
pub enum CuSharedConfig { DefaultBankSize=0, FourByteBankSize=1, EightByteBankSize=2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(u32)]
pub enum CuStreamBatchMemOpType { WaitValue32=1, WriteValue32=2,
    FlushRemoteWrites=3, WaitValue64=4, WriteValue64=5 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuStreamMemOpWaitValueParams { pub operation: CuStreamBatchMemOpType,
    pub address: CuDevicePtr, pub value64: u64, pub flags: u32, pub alias: CuDevicePtr }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuStreamMemOpWriteValueParams { pub operation: CuStreamBatchMemOpType,
    pub address: CuDevicePtr, pub value64: u64, pub flags: u32, pub alias: CuDevicePtr }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuStreamMemOpFlushRemoteWritesParams {
    pub operation: CuStreamBatchMemOpType, pub flags: u32 }
/// Device attributes 1..=20 with exact upstream values; higher attributes
/// keep their numeric identity via `Other`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CuDeviceAttribute { MaxThreadsPerBlock, MaxBlockDimX, MaxBlockDimY,
    MaxBlockDimZ, MaxGridDimX, MaxGridDimY, MaxGridDimZ, MaxSharedMemoryPerBlock,
    TotalConstantMemory, WarpSize, MaxPitch, MaxRegistersPerBlock, ClockRate,
    TextureAlignment, GpuOverlap, MultiprocessorCount, KernelExecTimeout,
    Integrated, CanMapHostMemory, ComputeMode, Other(u32) }
impl CuDeviceAttribute {
    pub fn code(&self) -> u32 { match self {
        Self::MaxThreadsPerBlock=>1,Self::MaxBlockDimX=>2,Self::MaxBlockDimY=>3,
        Self::MaxBlockDimZ=>4,Self::MaxGridDimX=>5,Self::MaxGridDimY=>6,
        Self::MaxGridDimZ=>7,Self::MaxSharedMemoryPerBlock=>8,
        Self::TotalConstantMemory=>9,Self::WarpSize=>10,Self::MaxPitch=>11,
        Self::MaxRegistersPerBlock=>12,Self::ClockRate=>13,
        Self::TextureAlignment=>14,Self::GpuOverlap=>15,
        Self::MultiprocessorCount=>16,Self::KernelExecTimeout=>17,
        Self::Integrated=>18,Self::CanMapHostMemory=>19,Self::ComputeMode=>20,
        Self::Other(n)=>*n } }
    pub fn from_code(n: u32) -> Self { match n {
        1=>Self::MaxThreadsPerBlock,2=>Self::MaxBlockDimX,3=>Self::MaxBlockDimY,
        4=>Self::MaxBlockDimZ,5=>Self::MaxGridDimX,6=>Self::MaxGridDimY,
        7=>Self::MaxGridDimZ,8=>Self::MaxSharedMemoryPerBlock,
        9=>Self::TotalConstantMemory,10=>Self::WarpSize,11=>Self::MaxPitch,
        12=>Self::MaxRegistersPerBlock,13=>Self::ClockRate,
        14=>Self::TextureAlignment,15=>Self::GpuOverlap,
        16=>Self::MultiprocessorCount,17=>Self::KernelExecTimeout,
        18=>Self::Integrated,19=>Self::CanMapHostMemory,20=>Self::ComputeMode,
        n=>Self::Other(n) } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CuDevProp { pub max_threads_per_block: i32, pub max_threads_dim: [i32;3],
    pub max_grid_size: [i32;3], pub shared_mem_per_block: i32,
    pub total_constant_memory: i32, pub simd_width: i32, pub mem_pitch: i32,
    pub regs_per_block: i32, pub clock_rate: i32, pub texture_align: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CudaArrayDescriptor { pub width: usize, pub height: usize,
    pub format: u32, pub num_channels: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CudaArray3dDescriptor { pub width: usize, pub height: usize,
    pub depth: usize, pub format: u32, pub num_channels: u32, pub flags: u32 }
/// 2D memcpy descriptor (CUDA_MEMCPY2D) with byte-size computation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CudaMemcpy2d { pub src_x_in_bytes: usize, pub src_y: usize,
    pub src_memory_type: u32, pub src_host: usize, pub src_device: CuDevicePtr,
    pub src_pitch: usize, pub dst_x_in_bytes: usize, pub dst_y: usize,
    pub dst_memory_type: u32, pub dst_host: usize, pub dst_device: CuDevicePtr,
    pub dst_pitch: usize, pub width_in_bytes: usize, pub height: usize }
impl CudaMemcpy2d { pub fn total_bytes(&self) -> usize { self.width_in_bytes * self.height } }
pub type CuResult = i32;
pub mod result {
    pub const CUDA_SUCCESS: CuResult = 0;
    pub const CUDA_ERROR_INVALID_VALUE: CuResult = 1;
    pub const CUDA_ERROR_OUT_OF_MEMORY: CuResult = 2;
    pub const CUDA_ERROR_NOT_INITIALIZED: CuResult = 3;
    pub const CUDA_ERROR_DEINITIALIZED: CuResult = 4;
    pub const CUDA_ERROR_PROFILER_DISABLED: CuResult = 5;
    pub const CUDA_ERROR_PROFILER_NOT_INITIALIZED: CuResult = 6;
    pub const CUDA_ERROR_PROFILER_ALREADY_STARTED: CuResult = 7;
    pub const CUDA_ERROR_PROFILER_ALREADY_STOPPED: CuResult = 8;
    pub const CUDA_ERROR_NO_DEVICE: CuResult = 100;
    pub const CUDA_ERROR_INVALID_DEVICE: CuResult = 101;
    pub const CUDA_ERROR_INVALID_IMAGE: CuResult = 200;
    pub const CUDA_ERROR_INVALID_CONTEXT: CuResult = 201;
    pub const CUDA_ERROR_CONTEXT_ALREADY_CURRENT: CuResult = 202;
    pub const CUDA_ERROR_MAP_FAILED: CuResult = 205;
    pub const CUDA_ERROR_UNMAP_FAILED: CuResult = 206;
    pub const CUDA_ERROR_ARRAY_IS_MAPPED: CuResult = 207;
    pub const CUDA_ERROR_ALREADY_MAPPED: CuResult = 208;
    pub const CUDA_ERROR_NO_BINARY_FOR_GPU: CuResult = 209;
    pub const CUDA_ERROR_ALREADY_ACQUIRED: CuResult = 210;
    pub const CUDA_ERROR_NOT_MAPPED: CuResult = 211;
    pub const CUDA_ERROR_NOT_MAPPED_AS_ARRAY: CuResult = 212;
    pub const CUDA_ERROR_NOT_MAPPED_AS_POINTER: CuResult = 213;
    pub const CUDA_ERROR_ECC_UNCORRECTABLE: CuResult = 214;
    pub const CUDA_ERROR_UNSUPPORTED_LIMIT: CuResult = 215;
    pub const CUDA_ERROR_CONTEXT_ALREADY_IN_USE: CuResult = 216;
    pub const CUDA_ERROR_PEER_ACCESS_UNSUPPORTED: CuResult = 217;
    pub const CUDA_ERROR_INVALID_PTX: CuResult = 218;
    pub const CUDA_ERROR_INVALID_GRAPHICS_CONTEXT: CuResult = 219;
    pub const CUDA_ERROR_NVLINK_UNCORRECTABLE: CuResult = 220;
    pub const CUDA_ERROR_JIT_COMPILER_NOT_FOUND: CuResult = 221;
    pub const CUDA_ERROR_UNSUPPORTED_PTX_VERSION: CuResult = 222;
    pub const CUDA_ERROR_INVALID_SOURCE: CuResult = 300;
    pub const CUDA_ERROR_FILE_NOT_FOUND: CuResult = 301;
    pub const CUDA_ERROR_SHARED_OBJECT_SYMBOL_NOT_FOUND: CuResult = 302;
    pub const CUDA_ERROR_SHARED_OBJECT_INIT_FAILED: CuResult = 303;
    pub const CUDA_ERROR_OPERATING_SYSTEM: CuResult = 304;
    pub const CUDA_ERROR_INVALID_HANDLE: CuResult = 400;
    pub const CUDA_ERROR_NOT_FOUND: CuResult = 500;
    pub const CUDA_ERROR_NOT_READY: CuResult = 600;
    pub const CUDA_ERROR_ILLEGAL_ADDRESS: CuResult = 700;
    pub const CUDA_ERROR_LAUNCH_OUT_OF_RESOURCES: CuResult = 701;
    pub const CUDA_ERROR_LAUNCH_TIMEOUT: CuResult = 702;
    pub const CUDA_ERROR_LAUNCH_INCOMPATIBLE_TEXTURING: CuResult = 703;
    pub const CUDA_ERROR_PEER_ACCESS_ALREADY_ENABLED: CuResult = 704;
    pub const CUDA_ERROR_PEER_ACCESS_NOT_ENABLED: CuResult = 705;
    pub const CUDA_ERROR_PRIMARY_CONTEXT_ACTIVE: CuResult = 708;
    pub const CUDA_ERROR_CONTEXT_IS_DESTROYED: CuResult = 709;
    pub const CUDA_ERROR_ASSERT: CuResult = 710;
    pub const CUDA_ERROR_TOO_MANY_PEERS: CuResult = 711;
    pub const CUDA_ERROR_HOST_MEMORY_ALREADY_REGISTERED: CuResult = 712;
    pub const CUDA_ERROR_HOST_MEMORY_NOT_REGISTERED: CuResult = 713;
    pub const CUDA_ERROR_HARDWARE_STACK_ERROR: CuResult = 714;
    pub const CUDA_ERROR_ILLEGAL_INSTRUCTION: CuResult = 715;
    pub const CUDA_ERROR_MISALIGNED_ADDRESS: CuResult = 716;
    pub const CUDA_ERROR_INVALID_ADDRESS_SPACE: CuResult = 717;
    pub const CUDA_ERROR_INVALID_PC: CuResult = 718;
    pub const CUDA_ERROR_LAUNCH_FAILED: CuResult = 719;
    pub const CUDA_ERROR_COOPERATIVE_LAUNCH_TOO_LARGE: CuResult = 720;
    pub const CUDA_ERROR_NOT_PERMITTED: CuResult = 800;
    pub const CUDA_ERROR_NOT_SUPPORTED: CuResult = 801;
    pub const CUDA_ERROR_UNKNOWN: CuResult = 999;
}
pub fn cu_result_is_success(r: CuResult) -> bool { r == result::CUDA_SUCCESS }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum CuewResult { Success=0, ErrorOpenFailed=-1, ErrorAtexitFailed=-2 }
pub const CUEW_INIT_CUDA: u32 = 1;
pub const CUEW_INIT_NVRTC: u32 = 2;
/// Versioned-symbol aliases from the header's #defines.
pub fn versioned_symbol(name: &str) -> &str { match name {
    "cuDeviceTotalMem" => "cuDeviceTotalMem_v2", "cuCtxCreate" => "cuCtxCreate_v2",
    "cuModuleGetGlobal" => "cuModuleGetGlobal_v2", "cuMemGetInfo" => "cuMemGetInfo_v2",
    "cuMemAlloc" => "cuMemAlloc_v2", "cuMemFree" => "cuMemFree_v2",
    "cuMemcpyHtoD" => "cuMemcpyHtoD_v2", "cuMemcpyDtoH" => "cuMemcpyDtoH_v2",
    "cuMemcpyDtoD" => "cuMemcpyDtoD_v2", other => other } }
/// Representative driver entry-point signatures (safe fn-pointer types).
pub type TcuInit = fn(u32) -> CuResult;
pub type TcuDeviceGetCount = fn(&mut i32) -> CuResult;
pub type TcuCtxSynchronize = fn() -> CuResult;
pub type TcuMemAllocV2 = fn(&mut CuDevicePtr, usize) -> CuResult;
pub type TcuMemFreeV2 = fn(CuDevicePtr) -> CuResult;
pub type TcuLaunchKernel = fn(CuFunction, u32,u32,u32, u32,u32,u32, u32,
    CuStream, usize, usize) -> CuResult;
#[cfg(test)]
mod tests { use super::*;
    #[test] fn basics() {
        assert!(cu_result_is_success(result::CUDA_SUCCESS));
        assert_eq!(CuDeviceAttribute::WarpSize.code(), 10);
        assert_eq!(CuArrayFormat::Float.bytes_per_channel(), 4);
        assert_eq!(versioned_symbol("cuMemAlloc"), "cuMemAlloc_v2");
        assert!(CuContext::NULL.is_null());
    } }
