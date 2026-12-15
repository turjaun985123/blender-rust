//! Rust port of `extern/hipew/include/hipew.h` (HIP extension wrangler
//! declarations). Third-party license: Apache-2.0 (Copyright 2011-2021
//! Blender Foundation); HIP API names/values are AMD's public driver ABI.
//! Enums keep their C discriminants, structs are `#[repr(C)]`, and every
//! dynamically-loaded entry point is an `unsafe extern "C" fn` type alias
//! (declaration only — calling one remains the caller's unsafe duty).
//! Unported C body: none in a header; the `#if 0` alternate hipTextureDesc
//! and MSVC/32-bit typedef branches are noted, not duplicated.
#![allow(dead_code, non_snake_case, non_camel_case_types, clippy::all)]
use std::ffi::{c_char, c_void};
pub const ORIGINAL_PATH: &str = "extern/hipew/include/hipew.h";
pub const ORIGINAL_LINES: u32 = 1637;
pub const STATUS: &str = "written-partial: #if 0 alternate hipTextureDesc and MSVC/32-bit typedef branches not duplicated";

pub const HIP_IPC_HANDLE_SIZE: usize = 64;
pub const hipHostMallocDefault: u32 = 0x00;
pub const hipHostMallocPortable: u32 = 0x01;
pub const hipHostMallocMapped: u32 = 0x02;
pub const hipHostMallocWriteCombined: u32 = 0x04;
pub const hipHostMallocNumaUser: u32 = 0x2000_0000;
pub const hipHostMallocCoherent: u32 = 0x4000_0000;
pub const hipHostMallocNonCoherent: u32 = 0x8000_0000;
pub const hipHostRegisterPortable: u32 = 0x01;
pub const hipHostRegisterMapped: u32 = 0x02;
pub const hipHostRegisterIoMemory: u32 = 0x04;
pub const hipCooperativeLaunchMultiDeviceNoPreSync: u32 = 0x01;
pub const hipCooperativeLaunchMultiDeviceNoPostSync: u32 = 0x02;
pub const hipArrayLayered: u32 = 0x01;
pub const hipArraySurfaceLoadStore: u32 = 0x02;
pub const hipArrayCubemap: u32 = 0x04;
pub const hipArrayTextureGather: u32 = 0x08;
pub const HIP_TRSA_OVERRIDE_FORMAT: u32 = 0x01;
pub const HIP_TRSF_READ_AS_INTEGER: u32 = 0x01;
pub const HIP_TRSF_NORMALIZED_COORDINATES: u32 = 0x02;
pub const HIP_LAUNCH_PARAM_BUFFER_POINTER: usize = 0x01;
pub const HIP_LAUNCH_PARAM_BUFFER_SIZE: usize = 0x02;
pub const HIP_LAUNCH_PARAM_END: usize = 0x03;

pub type HipUint32 = u32;
pub type HipUint64 = u64;
/// 64-bit branch of the original (LP64/AMD64/ARM64).
pub type HipDevicePtr = u64;
pub type HipDevice = i32;
pub type HipCtx = *mut c_void;
pub type HipModule = *mut c_void;
pub type HipFunction = *mut c_void;
pub type HArray = *mut c_void;
pub type HipMipmappedArray = *mut c_void;
pub type HipEvent = *mut c_void;
pub type HipStream = *mut c_void;
pub type HipTextureObject = u64;
pub type HipExternalMemory = *mut c_void;
pub type HipGraphicsResource = *mut c_void;
pub type HipLinkState = *mut c_void;
pub type HiprtcProgram = *mut c_void;
pub type HiprtcLinkState = *mut c_void;
pub type GlEnum = u32;
pub type GlUint = u32;
pub type GlInt = i32;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HipUuid { pub bytes: [c_char; 16] }

macro_rules! c_enum {
    ($name:ident, $repr:ty, $($variant:ident = $value:expr),+ $(,)?) => {
        #[repr($repr)]
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum $name { $($variant = $value),+ }
        impl $name {
            pub fn from_raw(v: $repr) -> Option<Self> {
                match v { $($value => Some(Self::$variant),)+ _ => None }
            }
            pub fn raw(self) -> $repr { self as $repr }
        }
    };
}

c_enum!(HipChannelFormatKind, i32,
    hipChannelFormatKindSigned = 0, hipChannelFormatKindUnsigned = 1,
    hipChannelFormatKindFloat = 2, hipChannelFormatKindNone = 3);
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HipChannelFormatDesc {
    pub x: i32, pub y: i32, pub z: i32, pub w: i32, pub f: HipChannelFormatKind,
}
c_enum!(HipTextureFilterMode, i32, hipFilterModePoint = 0, hipFilterModeLinear = 1);
c_enum!(HipArrayFormat, i32,
    HIP_AD_FORMAT_UNSIGNED_INT8 = 0x01, HIP_AD_FORMAT_SIGNED_INT8 = 0x08,
    HIP_AD_FORMAT_UNSIGNED_INT16 = 0x02, HIP_AD_FORMAT_SIGNED_INT16 = 0x09,
    HIP_AD_FORMAT_UNSIGNED_INT32 = 0x03, HIP_AD_FORMAT_SIGNED_INT32 = 0x0a,
    HIP_AD_FORMAT_HALF = 0x10, HIP_AD_FORMAT_FLOAT = 0x20);
c_enum!(HipTextureAddressMode, i32,
    hipAddressModeWrap = 0, hipAddressModeClamp = 1,
    hipAddressModeMirror = 2, hipAddressModeBorder = 3);
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TextureReference {
    pub normalized: i32,
    pub filterMode: HipTextureFilterMode,
    pub addressMode: [HipTextureAddressMode; 3],
    pub channelDesc: HipChannelFormatDesc,
    pub sRGB: i32,
    pub maxAnisotropy: u32,
    pub mipmapFilterMode: HipTextureFilterMode,
    pub mipmapLevelBias: f32,
    pub minMipmapLevelClamp: f32,
    pub maxMipmapLevelClamp: f32,
    pub textureObject: HipTextureObject,
    pub numChannels: i32,
    pub format: HipArrayFormat,
}
pub type HipTexRef = *mut TextureReference;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HipIpcEventHandle { pub reserved: [c_char; HIP_IPC_HANDLE_SIZE] }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HipIpcMemHandle { pub reserved: [c_char; HIP_IPC_HANDLE_SIZE] }
c_enum!(HipIpcMemFlags, i32, hipIpcMemLazyEnablePeerAccess = 0x1);
c_enum!(HipMemAttachFlags, i32,
    hipMemAttachGlobal = 0x1, hipMemAttachHost = 0x2, HIP_MEM_ATTACH_SINGLE = 0x4);
c_enum!(HipCtxFlags, i32,
    hipDeviceScheduleAuto = 0x00, hipDeviceScheduleSpin = 0x01,
    hipDeviceScheduleYield = 0x02, hipDeviceScheduleBlockingSync = 0x04,
    hipDeviceScheduleMask = 0x07, hipDeviceMapHost = 0x08, hipDeviceLmemResizeToMax = 0x10);
c_enum!(HipStreamFlags, i32, hipStreamDefault = 0x0, hipStreamNonBlocking = 0x1);
c_enum!(HipEventFlags, i32,
    hipEventDefault = 0x0, hipEventBlockingSync = 0x1,
    hipEventDisableTiming = 0x2, hipEventInterprocess = 0x4);
c_enum!(HipStreamWaitValueFlags, i32,
    HIP_STREAM_WAIT_VALUE_GEQ = 0x0, HIP_STREAM_WAIT_VALUE_EQ = 0x1,
    HIP_STREAM_WAIT_VALUE_AND = 0x2, HIP_STREAM_WAIT_VALUE_NOR = 0x3,
    HIP_STREAM_WAIT_VALUE_FLUSH = 1073741824);
c_enum!(HipStreamWriteValueFlags, i32,
    HIP_STREAM_WRITE_VALUE_DEFAULT = 0x0, HIP_STREAM_WRITE_VALUE_NO_MEMORY_BARRIER = 0x1);
c_enum!(HipStreamBatchMemOpType, i32,
    HIP_STREAM_MEM_OP_WAIT_VALUE_32 = 1, HIP_STREAM_MEM_OP_WRITE_VALUE_32 = 2,
    HIP_STREAM_MEM_OP_WAIT_VALUE_64 = 4, HIP_STREAM_MEM_OP_WRITE_VALUE_64 = 5,
    HIP_STREAM_MEM_OP_FLUSH_REMOTE_WRITES = 3);
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipStreamMemOpWaitValueParams {
    pub operation: HipStreamBatchMemOpType, pub address: HipDevicePtr,
    pub value64: u64, pub flags: u32, pub alias: HipDevicePtr,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipStreamMemOpWriteValueParams {
    pub operation: HipStreamBatchMemOpType, pub address: HipDevicePtr,
    pub value64: u64, pub flags: u32, pub alias: HipDevicePtr,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipStreamMemOpFlushRemoteWritesParams {
    pub operation: HipStreamBatchMemOpType, pub flags: u32,
}
/// C union; represented by its 48-byte padding arm plus typed views are the
/// caller's reinterpretation (no unsafe union access helpers here).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipStreamBatchMemOpParams { pub pad: [u64; 6] }
c_enum!(HipOccupancyFlags, i32,
    hipOccupancyDefault = 0x0, HIP_OCCUPANCY_DISABLE_CACHING_OVERRIDE = 0x1);
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipDevProp {
    pub maxThreadsPerBlock: i32, pub maxThreadsDim: [i32; 3],
    pub maxGridSize: [i32; 3], pub sharedMemPerBlock: i32,
    pub totalConstantMemory: i32, pub SIMDWidth: i32, pub memPitch: i32,
    pub regsPerBlock: i32, pub clockRate: i32, pub textureAlign: i32,
}
/// hipDeviceArch_t bitfields, in declaration order.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct HipDeviceArch(pub u32);
impl HipDeviceArch {
    pub const FIELDS: &[&str] = &[
        "hasGlobalInt32Atomics", "hasGlobalFloatAtomicExch", "hasSharedInt32Atomics",
        "hasSharedFloatAtomicExch", "hasFloatAtomicAdd", "hasGlobalInt64Atomics",
        "hasSharedInt64Atomics", "hasDoubles", "hasWarpVote", "hasWarpBallot",
        "hasWarpShuffle", "hasFunnelShift", "hasThreadFenceSystem",
        "hasSyncThreadsExt", "hasSurfaceFuncs", "has3dGrid", "hasDynamicParallelism",
    ];
    pub fn get(self, bit: u32) -> bool { bit < 32 && (self.0 >> bit) & 1 == 1 }
    pub fn has_doubles(self) -> bool { self.get(7) }
    pub fn has_warp_shuffle(self) -> bool { self.get(10) }
}
c_enum!(HipFunctionAttribute, i32,
    HIP_FUNC_ATTRIBUTE_MAX_THREADS_PER_BLOCK = 0, HIP_FUNC_ATTRIBUTE_SHARED_SIZE_BYTES = 1,
    HIP_FUNC_ATTRIBUTE_CONST_SIZE_BYTES = 2, HIP_FUNC_ATTRIBUTE_LOCAL_SIZE_BYTES = 3,
    HIP_FUNC_ATTRIBUTE_NUM_REGS = 4, HIP_FUNC_ATTRIBUTE_PTX_VERSION = 5,
    HIP_FUNC_ATTRIBUTE_BINARY_VERSION = 6, HIP_FUNC_ATTRIBUTE_CACHE_MODE_CA = 7,
    HIP_FUNC_ATTRIBUTE_MAX_DYNAMIC_SHARED_SIZE_BYTES = 8,
    HIP_FUNC_ATTRIBUTE_PREFERRED_SHARED_MEMORY_CARVEOUT = 9, HIP_FUNC_ATTRIBUTE_MAX = 10);
c_enum!(HipFuncCache, i32,
    hipFuncCachePreferNone = 0, hipFuncCachePreferShared = 1,
    hipFuncCachePreferL1 = 2, hipFuncCachePreferEqual = 3);
c_enum!(HipSharedMemConfig, i32,
    hipSharedMemBankSizeDefault = 0, hipSharedMemBankSizeFourByte = 1,
    hipSharedMemBankSizeEightByte = 2);
c_enum!(HipMemAdvise, i32,
    HIP_MEM_ADVISE_SET_READ_MOSTLY = 1, HIP_MEM_ADVISE_UNSET_READ_MOSTLY = 2,
    HIP_MEM_ADVISE_SET_PREFERRED_LOCATION = 3, HIP_MEM_ADVISE_UNSET_PREFERRED_LOCATION = 4,
    HIP_MEM_ADVISE_SET_ACCESSED_BY = 5, HIP_MEM_ADVISE_UNSET_ACCESSED_BY = 6);
c_enum!(HipMemRangeAttribute, i32,
    HIP_MEM_RANGE_ATTRIBUTE_READ_MOSTLY = 1, HIP_MEM_RANGE_ATTRIBUTE_PREFERRED_LOCATION = 2,
    HIP_MEM_RANGE_ATTRIBUTE_ACCESSED_BY = 3, HIP_MEM_RANGE_ATTRIBUTE_LAST_PREFETCH_LOCATION = 4);
c_enum!(HipJitOption, i32,
    hipJitOptionMaxRegisters = 0, hipJitOptionThreadsPerBlock = 1,
    hipJitOptionWallTime = 2, hipJitOptionInfoLogBuffer = 3,
    hipJitOptionInfoLogBufferSizeBytes = 4, hipJitOptionErrorLogBuffer = 5,
    hipJitOptionErrorLogBufferSizeBytes = 6, hipJitOptionOptimizationLevel = 7,
    hipJitOptionTargetFromContext = 8, hipJitOptionTarget = 9,
    hipJitOptionFallbackStrategy = 10, hipJitOptionGenerateDebugInfo = 11,
    hipJitOptionLogVerbose = 12, hipJitOptionGenerateLineInfo = 13,
    hipJitOptionCacheMode = 14, hipJitOptionSm3xOpt = 15,
    hipJitOptionFastCompile = 16, hipJitOptionNumOptions = 17);
c_enum!(HipJitTarget, i32,
    HIP_TARGET_COMPUTE_20 = 20, HIP_TARGET_COMPUTE_21 = 21, HIP_TARGET_COMPUTE_30 = 30,
    HIP_TARGET_COMPUTE_32 = 32, HIP_TARGET_COMPUTE_35 = 35, HIP_TARGET_COMPUTE_37 = 37,
    HIP_TARGET_COMPUTE_50 = 50, HIP_TARGET_COMPUTE_52 = 52, HIP_TARGET_COMPUTE_53 = 53,
    HIP_TARGET_COMPUTE_60 = 60, HIP_TARGET_COMPUTE_61 = 61, HIP_TARGET_COMPUTE_62 = 62,
    HIP_TARGET_COMPUTE_70 = 70, HIP_TARGET_COMPUTE_73 = 73, HIP_TARGET_COMPUTE_75 = 75);
c_enum!(HipJitFallback, i32, HIP_PREFER_PTX = 0, HIP_PREFER_BINARY = 1);
c_enum!(HipJitCacheMode, i32,
    HIP_JIT_CACHE_OPTION_NONE = 0, HIP_JIT_CACHE_OPTION_CG = 1, HIP_JIT_CACHE_OPTION_CA = 2);
c_enum!(HipJitInputType, i32,
    HIP_JIT_INPUT_HIPBIN = 0, HIP_JIT_INPUT_PTX = 1, HIP_JIT_INPUT_FATBINARY = 2,
    HIP_JIT_INPUT_OBJECT = 3, HIP_JIT_INPUT_LIBRARY = 4, HIP_JIT_NUM_INPUT_TYPES = 5);
c_enum!(HipGlDeviceList, i32,
    hipGLDeviceListAll = 1, hipGLDeviceListCurrentFrame = 2, hipGLDeviceListNextFrame = 3);
c_enum!(HipGraphicsRegisterFlags, i32,
    hipGraphicsRegisterFlagsNone = 0, hipGraphicsRegisterFlagsReadOnly = 1,
    hipGraphicsRegisterFlagsWriteDiscard = 2, hipGraphicsRegisterFlagsSurfaceLoadStore = 4,
    hipGraphicsRegisterFlagsTextureGather = 8);
c_enum!(HipGraphicsMapResourceFlags, i32,
    HIP_GRAPHICS_MAP_RESOURCE_FLAGS_NONE = 0, HIP_GRAPHICS_MAP_RESOURCE_FLAGS_READ_ONLY = 1,
    HIP_GRAPHICS_MAP_RESOURCE_FLAGS_WRITE_DISCARD = 2);
c_enum!(HipArrayCubemapFace, i32,
    HIP_HIPBEMAP_FACE_POSITIVE_X = 0, HIP_HIPBEMAP_FACE_NEGATIVE_X = 1,
    HIP_HIPBEMAP_FACE_POSITIVE_Y = 2, HIP_HIPBEMAP_FACE_NEGATIVE_Y = 3,
    HIP_HIPBEMAP_FACE_POSITIVE_Z = 4, HIP_HIPBEMAP_FACE_NEGATIVE_Z = 5);
c_enum!(HipLimit, i32,
    HIP_LIMIT_STACK_SIZE = 0, HIP_LIMIT_PRINTF_FIFO_SIZE = 1, hipLimitMallocHeapSize = 2,
    HIP_LIMIT_DEV_RUNTIME_SYNC_DEPTH = 3, HIP_LIMIT_DEV_RUNTIME_PENDING_LAUNCH_COUNT = 4,
    HIP_LIMIT_MAX = 5);
c_enum!(HipResourceType, i32,
    hipResourceTypeArray = 0, hipResourceTypeMipmappedArray = 1,
    hipResourceTypeLinear = 2, hipResourceTypePitch2D = 3);
c_enum!(HipError, i32,
    hipSuccess = 0, hipErrorInvalidValue = 1, hipErrorOutOfMemory = 2,
    hipErrorNotInitialized = 3, hipErrorDeinitialized = 4, hipErrorProfilerDisabled = 5,
    hipErrorProfilerNotInitialized = 6, hipErrorProfilerAlreadyStarted = 7,
    hipErrorProfilerAlreadyStopped = 8, hipErrorNoDevice = 100, hipErrorInvalidDevice = 101,
    hipErrorInvalidImage = 200, hipErrorInvalidContext = 201,
    hipErrorContextAlreadyCurrent = 202, hipErrorMapFailed = 205, hipErrorUnmapFailed = 206,
    hipErrorArrayIsMapped = 207, hipErrorAlreadyMapped = 208, hipErrorNoBinaryForGpu = 209,
    hipErrorAlreadyAcquired = 210, hipErrorNotMapped = 211, hipErrorNotMappedAsArray = 212,
    hipErrorNotMappedAsPointer = 213, hipErrorECCNotCorrectable = 214,
    hipErrorUnsupportedLimit = 215, hipErrorContextAlreadyInUse = 216,
    hipErrorPeerAccessUnsupported = 217, hipErrorInvalidKernelFile = 218,
    hipErrorInvalidGraphicsContext = 219, hipErrorInvalidSource = 300,
    hipErrorFileNotFound = 301, hipErrorSharedObjectSymbolNotFound = 302,
    hipErrorSharedObjectInitFailed = 303, hipErrorOperatingSystem = 304,
    hipErrorInvalidHandle = 400, hipErrorNotFound = 500, hipErrorNotReady = 600,
    hipErrorIllegalAddress = 700, hipErrorLaunchOutOfResources = 701,
    hipErrorLaunchTimeOut = 702, hipErrorPeerAccessAlreadyEnabled = 704,
    hipErrorPeerAccessNotEnabled = 705, hipErrorSetOnActiveProcess = 708,
    hipErrorAssert = 710, hipErrorHostMemoryAlreadyRegistered = 712,
    hipErrorHostMemoryNotRegistered = 713, hipErrorLaunchFailure = 719,
    hipErrorCooperativeLaunchTooLarge = 720, hipErrorNotSupported = 801,
    hipErrorUnknown = 999);
impl HipError {
    pub fn is_success(self) -> bool { self == Self::hipSuccess }
}
pub type HipStreamCallback =
    unsafe extern "C" fn(stream: HipStream, status: HipError, user_data: *mut c_void);
c_enum!(HipDeviceP2pAttribute, i32,
    HIP_DEVICE_P2P_ATTRIBUTE_PERFORMANCE_RANK = 1, HIP_DEVICE_P2P_ATTRIBUTE_ACCESS_SUPPORTED = 2,
    HIP_DEVICE_P2P_ATTRIBUTE_NATIVE_ATOMIC_SUPPORTED = 3,
    HIP_DEVICE_P2P_ATTRIBUTE_ARRAY_ACCESS_ACCESS_SUPPORTED = 4);
c_enum!(HipDeviceP2pAttr, i32,
    hipDevP2PAttrPerformanceRank = 0, hipDevP2PAttrAccessSupported = 1,
    hipDevP2PAttrNativeAtomicSupported = 2, hipDevP2PAttrHipArrayAccessSupported = 3);
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipArrayDescriptor {
    pub Width: usize, pub Height: usize, pub Format: HipArrayFormat, pub NumChannels: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipArray3dDescriptor {
    pub Width: usize, pub Height: usize, pub Depth: usize,
    pub Format: HipArrayFormat, pub NumChannels: u32, pub Flags: u32,
}
/// hipResourceDesc: union arm stored as raw words (see HipStreamBatchMemOpParams).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipResourceDesc {
    pub resType: HipResourceType,
    pub res: [usize; 8],
    pub flags: u32,
}
c_enum!(HipResourceViewFormat, i32,
    hipResViewFormatNone = 0x00, hipResViewFormatUnsignedChar1 = 0x01,
    hipResViewFormatUnsignedChar2 = 0x02, hipResViewFormatUnsignedChar4 = 0x03,
    hipResViewFormatSignedChar1 = 0x04, hipResViewFormatSignedChar2 = 0x05,
    hipResViewFormatSignedChar4 = 0x06, hipResViewFormatUnsignedShort1 = 0x07,
    hipResViewFormatUnsignedShort2 = 0x08, hipResViewFormatUnsignedShort4 = 0x09,
    hipResViewFormatSignedShort1 = 0x0a, hipResViewFormatSignedShort2 = 0x0b,
    hipResViewFormatSignedShort4 = 0x0c, hipResViewFormatUnsignedInt1 = 0x0d,
    hipResViewFormatUnsignedInt2 = 0x0e, hipResViewFormatUnsignedInt4 = 0x0f,
    hipResViewFormatSignedInt1 = 0x10, hipResViewFormatSignedInt2 = 0x11,
    hipResViewFormatSignedInt4 = 0x12, hipResViewFormatHalf1 = 0x13,
    hipResViewFormatHalf2 = 0x14, hipResViewFormatHalf4 = 0x15,
    hipResViewFormatFloat1 = 0x16, hipResViewFormatFloat2 = 0x17,
    hipResViewFormatFloat4 = 0x18, hipResViewFormatUnsignedBlockCompressed1 = 0x19,
    hipResViewFormatUnsignedBlockCompressed2 = 0x1a,
    hipResViewFormatUnsignedBlockCompressed3 = 0x1b,
    hipResViewFormatUnsignedBlockCompressed4 = 0x1c,
    hipResViewFormatSignedBlockCompressed4 = 0x1d,
    hipResViewFormatUnsignedBlockCompressed5 = 0x1e,
    hipResViewFormatSignedBlockCompressed5 = 0x1f,
    hipResViewFormatUnsignedBlockCompressed6H = 0x20,
    hipResViewFormatSignedBlockCompressed6H = 0x21,
    hipResViewFormatUnsignedBlockCompressed7 = 0x22);
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipResourceViewDesc {
    pub format: HipResourceViewFormat, pub width: usize, pub height: usize,
    pub depth: usize, pub firstMipmapLevel: u32, pub lastMipmapLevel: u32,
    pub firstLayer: u32, pub lastLayer: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipTextureDesc {
    pub addressMode: [HipTextureAddressMode; 3],
    pub filterMode: HipTextureFilterMode,
    pub flags: u32,
    pub maxAnisotropy: u32,
    pub mipmapFilterMode: HipTextureFilterMode,
    pub mipmapLevelBias: f32,
    pub minMipmapLevelClamp: f32,
    pub maxMipmapLevelClamp: f32,
    pub borderColor: [f32; 4],
    pub reserved: [i32; 12],
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipResourceViewDescFull {
    pub format: HipResourceViewFormat, pub width: usize, pub height: usize,
    pub depth: usize, pub firstMipmapLevel: u32, pub lastMipmapLevel: u32,
    pub firstLayer: u32, pub lastLayer: u32, pub reserved: [u32; 16],
}
c_enum!(HipGlDeviceListEnum, i32,
    HIP_GL_DEVICE_LIST_ALL = 1, HIP_GL_DEVICE_LIST_CURRENT_FRAME = 2,
    HIP_GL_DEVICE_LIST_NEXT_FRAME = 3);
c_enum!(HipGlMapFlags, i32,
    HIP_GL_MAP_RESOURCE_FLAGS_NONE = 0, HIP_GL_MAP_RESOURCE_FLAGS_READ_ONLY = 1,
    HIP_GL_MAP_RESOURCE_FLAGS_WRITE_DISCARD = 2);
c_enum!(HiprtcResult, i32,
    HIPRTC_SUCCESS = 0, HIPRTC_ERROR_OUT_OF_MEMORY = 1,
    HIPRTC_ERROR_PROGRAM_CREATION_FAILURE = 2, HIPRTC_ERROR_INVALID_INPUT = 3,
    HIPRTC_ERROR_INVALID_PROGRAM = 4, HIPRTC_ERROR_INVALID_OPTION = 5,
    HIPRTC_ERROR_COMPILATION = 6, HIPRTC_ERROR_BUILTIN_OPERATION_FAILURE = 7,
    HIPRTC_ERROR_NO_NAME_EXPRESSIONS_AFTER_COMPILATION = 8,
    HIPRTC_ERROR_NO_LOWERED_NAMES_BEFORE_COMPILATION = 9,
    HIPRTC_ERROR_NAME_EXPRESSION_NOT_VALID = 10, HIPRTC_ERROR_INTERNAL_ERROR = 11,
    HIPRTC_ERROR_LINKING = 100);
c_enum!(HiprtcJitOption, i32,
    HIPRTC_JIT_MAX_REGISTERS = 0, HIPRTC_JIT_THREADS_PER_BLOCK = 1, HIPRTC_JIT_WALL_TIME = 2,
    HIPRTC_JIT_INFO_LOG_BUFFER = 3, HIPRTC_JIT_INFO_LOG_BUFFER_SIZE_BYTES = 4,
    HIPRTC_JIT_ERROR_LOG_BUFFER = 5, HIPRTC_JIT_ERROR_LOG_BUFFER_SIZE_BYTES = 6,
    HIPRTC_JIT_OPTIMIZATION_LEVEL = 7, HIPRTC_JIT_TARGET_FROM_HIPCONTEXT = 8,
    HIPRTC_JIT_TARGET = 9, HIPRTC_JIT_FALLBACK_STRATEGY = 10, HIPRTC_JIT_GENERATE_DEBUG_INFO = 11,
    HIPRTC_JIT_LOG_VERBOSE = 12, HIPRTC_JIT_GENERATE_LINE_INFO = 13, HIPRTC_JIT_CACHE_MODE = 14,
    HIPRTC_JIT_NEW_SM3X_OPT = 15, HIPRTC_JIT_FAST_COMPILE = 16,
    HIPRTC_JIT_GLOBAL_SYMBOL_NAMES = 17, HIPRTC_JIT_GLOBAL_SYMBOL_ADDRESS = 18,
    HIPRTC_JIT_GLOBAL_SYMBOL_COUNT = 19, HIPRTC_JIT_LTO = 20, HIPRTC_JIT_FTZ = 21,
    HIPRTC_JIT_PREC_DIV = 22, HIPRTC_JIT_PREC_SQRT = 23, HIPRTC_JIT_FMA = 24,
    HIPRTC_JIT_NUM_OPTIONS = 25);
c_enum!(HiprtcJitInputType, i32,
    HIPRTC_JIT_INPUT_CUBIN = 0, HIPRTC_JIT_INPUT_PTX = 1, HIPRTC_JIT_INPUT_FATBINARY = 2,
    HIPRTC_JIT_INPUT_OBJECT = 3, HIPRTC_JIT_INPUT_LIBRARY = 4, HIPRTC_JIT_INPUT_NVVM = 5,
    HIPRTC_JIT_NUM_LEGACY_INPUT_TYPES = 6, HIPRTC_JIT_INPUT_LLVM_BITCODE = 100,
    HIPRTC_JIT_INPUT_LLVM_BUNDLED_BITCODE = 101,
    HIPRTC_JIT_INPUT_LLVM_ARCHIVES_OF_BUNDLED_BITCODE = 102, HIPRTC_JIT_NUM_INPUT_TYPES = 9);
c_enum!(HipMemcpyKind, i32,
    hipMemcpyHostToHost = 0, hipMemcpyHostToDevice = 1, hipMemcpyDeviceToHost = 2,
    hipMemcpyDeviceToDevice = 3, hipMemcpyDefault = 4, hipMemcpyDeviceToDeviceNoCU = 1024);
c_enum!(HipMemoryType, i32,
    hipMemoryTypeUnregistered = 0, hipMemoryTypeHost = 1, hipMemoryTypeDevice = 2,
    hipMemoryTypeManaged = 3, hipMemoryTypeArray = 10, hipMemoryTypeUnified = 11);
/// hipDeviceAttribute_t (111 values; AMD range starts at 10000).
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HipDeviceAttribute {
    hipDeviceAttributeCudaCompatibleBegin = 0,
    hipDeviceAttributeEccEnabled = 0,
    hipDeviceAttributeAccessPolicyMaxWindowSize,
    hipDeviceAttributeAsyncEngineCount,
    hipDeviceAttributeCanMapHostMemory,
    hipDeviceAttributeCanUseHostPointerForRegisteredMem,
    hipDeviceAttributeClockRate,
    hipDeviceAttributeComputeMode,
    hipDeviceAttributeComputePreemptionSupported,
    hipDeviceAttributeConcurrentKernels,
    hipDeviceAttributeConcurrentManagedAccess,
    hipDeviceAttributeCooperativeLaunch,
    hipDeviceAttributeCooperativeMultiDeviceLaunch,
    hipDeviceAttributeDeviceOverlap,
    hipDeviceAttributeDirectManagedMemAccessFromHost,
    hipDeviceAttributeGlobalL1CacheSupported,
    hipDeviceAttributeHostNativeAtomicSupported,
    hipDeviceAttributeIntegrated,
    hipDeviceAttributeIsMultiGpuBoard,
    hipDeviceAttributeKernelExecTimeout,
    hipDeviceAttributeL2CacheSize,
    hipDeviceAttributeLocalL1CacheSupported,
    hipDeviceAttributeLuid,
    hipDeviceAttributeLuidDeviceNodeMask,
    hipDeviceAttributeComputeCapabilityMajor,
    hipDeviceAttributeManagedMemory,
    hipDeviceAttributeMaxBlocksPerMultiProcessor,
    hipDeviceAttributeMaxBlockDimX,
    hipDeviceAttributeMaxBlockDimY,
    hipDeviceAttributeMaxBlockDimZ,
    hipDeviceAttributeMaxGridDimX,
    hipDeviceAttributeMaxGridDimY,
    hipDeviceAttributeMaxGridDimZ,
    hipDeviceAttributeMaxSurface1D,
    hipDeviceAttributeMaxSurface1DLayered,
    hipDeviceAttributeMaxSurface2D,
    hipDeviceAttributeMaxSurface2DLayered,
    hipDeviceAttributeMaxSurface3D,
    hipDeviceAttributeMaxSurfaceCubemap,
    hipDeviceAttributeMaxSurfaceCubemapLayered,
    hipDeviceAttributeMaxTexture1DWidth,
    hipDeviceAttributeMaxTexture1DLayered,
    hipDeviceAttributeMaxTexture1DLinear,
    hipDeviceAttributeMaxTexture1DMipmap,
    hipDeviceAttributeMaxTexture2DWidth,
    hipDeviceAttributeMaxTexture2DHeight,
    hipDeviceAttributeMaxTexture2DGather,
    hipDeviceAttributeMaxTexture2DLayered,
    hipDeviceAttributeMaxTexture2DLinear,
    hipDeviceAttributeMaxTexture2DMipmap,
    hipDeviceAttributeMaxTexture3DWidth,
    hipDeviceAttributeMaxTexture3DHeight,
    hipDeviceAttributeMaxTexture3DDepth,
    hipDeviceAttributeMaxTexture3DAlt,
    hipDeviceAttributeMaxTextureCubemap,
    hipDeviceAttributeMaxTextureCubemapLayered,
    hipDeviceAttributeMaxThreadsDim,
    hipDeviceAttributeMaxThreadsPerBlock,
    hipDeviceAttributeMaxThreadsPerMultiProcessor,
    hipDeviceAttributeMaxPitch,
    hipDeviceAttributeMemoryBusWidth,
    hipDeviceAttributeMemoryClockRate,
    hipDeviceAttributeComputeCapabilityMinor,
    hipDeviceAttributeMultiGpuBoardGroupID,
    hipDeviceAttributeMultiprocessorCount,
    hipDeviceAttributeUnused1,
    hipDeviceAttributePageableMemoryAccess,
    hipDeviceAttributePageableMemoryAccessUsesHostPageTables,
    hipDeviceAttributePciBusId,
    hipDeviceAttributePciDeviceId,
    hipDeviceAttributePciDomainID,
    hipDeviceAttributePersistingL2CacheMaxSize,
    hipDeviceAttributeMaxRegistersPerBlock,
    hipDeviceAttributeMaxRegistersPerMultiprocessor,
    hipDeviceAttributeReservedSharedMemPerBlock,
    hipDeviceAttributeMaxSharedMemoryPerBlock,
    hipDeviceAttributeSharedMemPerBlockOptin,
    hipDeviceAttributeSharedMemPerMultiprocessor,
    hipDeviceAttributeSingleToDoublePrecisionPerfRatio,
    hipDeviceAttributeStreamPrioritiesSupported,
    hipDeviceAttributeSurfaceAlignment,
    hipDeviceAttributeTccDriver,
    hipDeviceAttributeTextureAlignment,
    hipDeviceAttributeTexturePitchAlignment,
    hipDeviceAttributeTotalConstantMemory,
    hipDeviceAttributeTotalGlobalMem,
    hipDeviceAttributeUnifiedAddressing,
    hipDeviceAttributeUnused2,
    hipDeviceAttributeWarpSize,
    hipDeviceAttributeMemoryPoolsSupported,
    hipDeviceAttributeVirtualMemoryManagementSupported,
    hipDeviceAttributeHostRegisterSupported,
    hipDeviceAttributeMemoryPoolSupportedHandleTypes,
    hipDeviceAttributeCudaCompatibleEnd = 9999,
    hipDeviceAttributeAmdSpecificBegin = 10000,
    hipDeviceAttributeClockInstructionRate = 10000,
    hipDeviceAttributeUnused3,
    hipDeviceAttributeMaxSharedMemoryPerMultiprocessor,
    hipDeviceAttributeUnused4,
    hipDeviceAttributeUnused5,
    hipDeviceAttributeHdpMemFlushCntl,
    hipDeviceAttributeHdpRegFlushCntl,
    hipDeviceAttributeCooperativeMultiDeviceUnmatchedFunc,
    hipDeviceAttributeCooperativeMultiDeviceUnmatchedGridDim,
    hipDeviceAttributeCooperativeMultiDeviceUnmatchedBlockDim,
    hipDeviceAttributeCooperativeMultiDeviceUnmatchedSharedMem,
    hipDeviceAttributeIsLargeBar,
    hipDeviceAttributeAsicRevision,
    hipDeviceAttributeCanUseStreamWaitValue,
    hipDeviceAttributeAmdSpecificEnd = 19999,
    hipDeviceAttributeVendorSpecificBegin = 20000,
}
c_enum!(HipPointerAttributeKind, i32,
    HIP_POINTER_ATTRIBUTE_CONTEXT = 1, HIP_POINTER_ATTRIBUTE_MEMORY_TYPE = 2,
    HIP_POINTER_ATTRIBUTE_DEVICE_POINTER = 3, HIP_POINTER_ATTRIBUTE_HOST_POINTER = 4,
    HIP_POINTER_ATTRIBUTE_P2P_TOKENS = 5, HIP_POINTER_ATTRIBUTE_SYNC_MEMOPS = 6,
    HIP_POINTER_ATTRIBUTE_BUFFER_ID = 7, HIP_POINTER_ATTRIBUTE_IS_MANAGED = 8,
    HIP_POINTER_ATTRIBUTE_DEVICE_ORDINAL = 9,
    HIP_POINTER_ATTRIBUTE_IS_LEGACY_HIP_IPC_CAPABLE = 10,
    HIP_POINTER_ATTRIBUTE_RANGE_START_ADDR = 11, HIP_POINTER_ATTRIBUTE_RANGE_SIZE = 12,
    HIP_POINTER_ATTRIBUTE_MAPPED = 13, HIP_POINTER_ATTRIBUTE_ALLOWED_HANDLE_TYPES = 14,
    HIP_POINTER_ATTRIBUTE_IS_GPU_DIRECT_RDMA_CAPABLE = 15,
    HIP_POINTER_ATTRIBUTE_ACCESS_FLAGS = 16, HIP_POINTER_ATTRIBUTE_MEMPOOL_HANDLE = 17);
c_enum!(HipComputeMode, i32,
    hipComputeModeDefault = 0, hipComputeModeExclusive = 1,
    hipComputeModeProhibited = 2, hipComputeModeExclusiveProcess = 3);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HipDeviceProp {
    pub name: [u8; 256],
    pub uuid: HipUuid,
    pub luid: [u8; 8],
    pub luidDeviceNodeMask: u32,
    pub totalGlobalMem: usize,
    pub sharedMemPerBlock: usize,
    pub regsPerBlock: i32,
    pub warpSize: i32,
    pub memPitch: usize,
    pub maxThreadsPerBlock: i32,
    pub maxThreadsDim: [i32; 3],
    pub maxGridSize: [i32; 3],
    pub clockRate: i32,
    pub totalConstMem: usize,
    pub major: i32,
    pub minor: i32,
    pub textureAlignment: usize,
    pub texturePitchAlignment: usize,
    pub deviceOverlap: i32,
    pub multiProcessorCount: i32,
    pub kernelExecTimeoutEnabled: i32,
    pub integrated: i32,
    pub canMapHostMemory: i32,
    pub computeMode: i32,
    pub maxTexture1D: i32,
    pub maxTexture1DMipmap: i32,
    pub maxTexture1DLinear: i32,
    pub maxTexture2D: [i32; 2],
    pub maxTexture2DMipmap: [i32; 2],
    pub maxTexture2DLinear: [i32; 3],
    pub maxTexture2DGather: [i32; 2],
    pub maxTexture3D: [i32; 3],
    pub maxTexture3DAlt: [i32; 3],
    pub maxTextureCubemap: i32,
    pub maxTexture1DLayered: [i32; 2],
    pub maxTexture2DLayered: [i32; 3],
    pub maxTextureCubemapLayered: [i32; 2],
    pub maxSurface1D: i32,
    pub maxSurface2D: [i32; 2],
    pub maxSurface3D: [i32; 3],
    pub maxSurface1DLayered: [i32; 2],
    pub maxSurface2DLayered: [i32; 3],
    pub maxSurfaceCubemap: i32,
    pub maxSurfaceCubemapLayered: [i32; 2],
    pub surfaceAlignment: usize,
    pub concurrentKernels: i32,
    pub ECCEnabled: i32,
    pub pciBusID: i32,
    pub pciDeviceID: i32,
    pub pciDomainID: i32,
    pub tccDriver: i32,
    pub asyncEngineCount: i32,
    pub unifiedAddressing: i32,
    pub memoryClockRate: i32,
    pub memoryBusWidth: i32,
    pub l2CacheSize: i32,
    pub persistingL2CacheMaxSize: i32,
    pub maxThreadsPerMultiProcessor: i32,
    pub streamPrioritiesSupported: i32,
    pub globalL1CacheSupported: i32,
    pub localL1CacheSupported: i32,
    pub sharedMemPerMultiprocessor: usize,
    pub regsPerMultiprocessor: i32,
    pub managedMemory: i32,
    pub isMultiGpuBoard: i32,
    pub multiGpuBoardGroupID: i32,
    pub hostNativeAtomicSupported: i32,
    pub singleToDoublePrecisionPerfRatio: i32,
    pub pageableMemoryAccess: i32,
    pub concurrentManagedAccess: i32,
    pub computePreemptionSupported: i32,
    pub canUseHostPointerForRegisteredMem: i32,
    pub cooperativeLaunch: i32,
    pub cooperativeMultiDeviceLaunch: i32,
    pub pageableMemoryAccessUsesHostPageTables: i32,
    pub directManagedMemAccessFromHost: i32,
    pub maxBlocksPerMultiProcessor: i32,
    pub accessPolicyMaxWindowSize: i32,
    pub reservedSharedMemPerBlock: usize,
    pub hostRegisterSupported: i32,
    pub sparseHipArraySupported: i32,
    pub hostRegisterReadOnlySupported: i32,
    pub timelineSemaphoreInteropSupported: i32,
    pub memoryPoolsSupported: i32,
    pub gpuDirectRDMASupported: i32,
    pub gpuDirectRDMAFlushWritesOptions: u32,
    pub gpuDirectRDMAWritesOrdering: i32,
    pub deferredMappingHipArraySupported: i32,
    pub ipcEventSupported: i32,
    pub clusterLaunch: i32,
    pub unifiedFunctionPointers: i32,
    pub reserved: [i32; 63],
    pub hipReserved: [i32; 32],
    pub gcnArchName: [u8; 256],
    pub maxSharedMemoryPerMultiProcessor: usize,
    pub clockInstructionRate: i32,
    pub arch: HipDeviceArch,
    pub hdpMemFlushCntl: *mut u32,
    pub hdpRegFlushCntl: *mut u32,
    pub cooperativeMultiDeviceUnmatchedFunc: i32,
    pub cooperativeMultiDeviceUnmatchedGridDim: i32,
    pub cooperativeMultiDeviceUnmatchedBlockDim: i32,
    pub cooperativeMultiDeviceUnmatchedSharedMem: i32,
    pub isLargeBar: i32,
    pub asicRevision: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipPointerAttribute {
    pub memoryType: HipMemoryType, pub device: i32,
    pub devicePointer: *mut c_void, pub hostPointer: *mut c_void,
    pub isManaged: i32, pub allocationFlags: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipMemcpy2d {
    pub srcXInBytes: usize, pub srcY: usize, pub srcMemoryType: HipMemoryType,
    pub srcHost: *const c_void, pub srcDevice: HipDevicePtr, pub srcArray: *mut HArray,
    pub srcPitch: usize, pub dstXInBytes: usize, pub dstY: usize,
    pub dstMemoryType: HipMemoryType, pub dstHost: *mut c_void,
    pub dstDevice: HipDevicePtr, pub dstArray: *mut HArray, pub dstPitch: usize,
    pub WidthInBytes: usize, pub Height: usize,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipMemcpy3d {
    pub srcXInBytes: usize, pub srcY: usize, pub srcZ: usize, pub srcLOD: usize,
    pub srcMemoryType: HipMemoryType, pub srcHost: *const c_void,
    pub srcDevice: HipDevicePtr, pub srcArray: HArray, pub srcPitch: usize,
    pub srcHeight: usize, pub dstXInBytes: usize, pub dstY: usize, pub dstZ: usize,
    pub dstLOD: usize, pub dstMemoryType: HipMemoryType, pub dstHost: *mut c_void,
    pub dstDevice: HipDevicePtr, pub dstArray: HArray, pub dstPitch: usize,
    pub dstHeight: usize, pub WidthInBytes: usize, pub Height: usize, pub Depth: usize,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipMemcpy3dPeer {
    pub srcXInBytes: usize, pub srcY: usize, pub srcZ: usize, pub srcLOD: usize,
    pub srcMemoryType: HipMemoryType, pub srcHost: *const c_void,
    pub srcDevice: HipDevicePtr, pub srcArray: *mut HArray, pub srcContext: HipCtx,
    pub srcPitch: usize, pub srcHeight: usize, pub dstXInBytes: usize, pub dstY: usize,
    pub dstZ: usize, pub dstLOD: usize, pub dstMemoryType: HipMemoryType,
    pub dstHost: *mut c_void, pub dstDevice: HipDevicePtr, pub dstArray: *mut HArray,
    pub dstContext: HipCtx, pub dstPitch: usize, pub dstHeight: usize,
    pub WidthInBytes: usize, pub Height: usize, pub Depth: usize,
}
c_enum!(HipExternalMemoryHandleType, i32,
    hipExternalMemoryHandleTypeOpaqueFd = 1, hipExternalMemoryHandleTypeOpaqueWin32 = 2,
    hipExternalMemoryHandleTypeOpaqueWin32Kmt = 3, hipExternalMemoryHandleTypeD3D12Heap = 4,
    hipExternalMemoryHandleTypeD3D12Resource = 5, hipExternalMemoryHandleTypeD3D11Resource = 6,
    hipExternalMemoryHandleTypeD3D11ResourceKmt = 7, hipExternalMemoryHandleTypeNvSciBuf = 8);
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipExternalMemoryHandleDesc {
    pub kind: HipExternalMemoryHandleType,
    pub handle: [usize; 2],
    pub size: u64, pub flags: u32, pub reserved: [u32; 16],
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct HipExternalMemoryBufferDesc {
    pub offset: u64, pub size: u64, pub flags: u32, pub reserved: [u32; 16],
}

/// Dynamically-loaded entry-point types (t<name> in the original).
pub type thipGetDevicePropertiesR0600 = unsafe extern "C" fn(*mut HipDeviceProp, i32) -> HipError;
pub type thipGetErrorName = unsafe extern "C" fn(HipError, *mut *mut c_char) -> HipError;
pub type thipGetErrorString = unsafe extern "C" fn(HipError) -> *mut c_char;
pub type thipGetLastError = unsafe extern "C" fn(HipError) -> HipError;
pub type thipInit = unsafe extern "C" fn(u32) -> HipError;
pub type thipDriverGetVersion = unsafe extern "C" fn(*mut i32) -> HipError;
pub type thipRuntimeGetVersion = unsafe extern "C" fn(*mut i32) -> HipError;
pub type thipGetDevice = unsafe extern "C" fn(*mut i32) -> HipError;
pub type thipGetDeviceCount = unsafe extern "C" fn(*mut i32) -> HipError;
pub type thipDeviceGet = unsafe extern "C" fn(*mut HipDevice, i32) -> HipError;
pub type thipDeviceGetName = unsafe extern "C" fn(*mut c_char, i32, HipDevice) -> HipError;
pub type thipDeviceGetAttribute = unsafe extern "C" fn(*mut i32, HipDeviceAttribute, HipDevice) -> HipError;
pub type thipDeviceGetLimit = unsafe extern "C" fn(*mut usize, HipLimit) -> HipError;
pub type thipDeviceSetLimit = unsafe extern "C" fn(HipLimit, usize) -> HipError;
pub type thipDeviceComputeCapability = unsafe extern "C" fn(*mut i32, *mut i32, HipDevice) -> HipError;
pub type thipDevicePrimaryCtxRetain = unsafe extern "C" fn(*mut HipCtx, HipDevice) -> HipError;
pub type thipDevicePrimaryCtxRelease = unsafe extern "C" fn(HipDevice) -> HipError;
pub type thipDevicePrimaryCtxSetFlags = unsafe extern "C" fn(HipDevice, u32) -> HipError;
pub type thipDevicePrimaryCtxGetState = unsafe extern "C" fn(HipDevice, *mut u32, *mut i32) -> HipError;
pub type thipDevicePrimaryCtxReset = unsafe extern "C" fn(HipDevice) -> HipError;
pub type thipCtxCreate = unsafe extern "C" fn(*mut HipCtx, u32, HipDevice) -> HipError;
pub type thipCtxDestroy = unsafe extern "C" fn(HipCtx) -> HipError;
pub type thipCtxPushCurrent = unsafe extern "C" fn(HipCtx) -> HipError;
pub type thipCtxPopCurrent = unsafe extern "C" fn(*mut HipCtx) -> HipError;
pub type thipCtxSetCurrent = unsafe extern "C" fn(HipCtx) -> HipError;
pub type thipCtxGetCurrent = unsafe extern "C" fn(*mut HipCtx) -> HipError;
pub type thipCtxGetDevice = unsafe extern "C" fn(*mut HipDevice) -> HipError;
pub type thipCtxGetFlags = unsafe extern "C" fn(*mut u32) -> HipError;
pub type thipCtxSynchronize = unsafe extern "C" fn() -> HipError;
pub type thipDeviceSynchronize = unsafe extern "C" fn() -> HipError;
pub type thipCtxGetCacheConfig = unsafe extern "C" fn(*mut HipFuncCache) -> HipError;
pub type thipCtxSetCacheConfig = unsafe extern "C" fn(HipFuncCache) -> HipError;
pub type thipCtxGetSharedMemConfig = unsafe extern "C" fn(*mut HipSharedMemConfig) -> HipError;
pub type thipCtxSetSharedMemConfig = unsafe extern "C" fn(HipSharedMemConfig) -> HipError;
pub type thipCtxGetApiVersion = unsafe extern "C" fn(HipCtx, *mut u32) -> HipError;
pub type thipModuleLoad = unsafe extern "C" fn(*mut HipModule, *mut c_char) -> HipError;
pub type thipModuleLoadData = unsafe extern "C" fn(*mut HipModule, *mut c_void) -> HipError;
pub type thipModuleLoadDataEx = unsafe extern "C" fn(*mut HipModule, *mut c_void, u32, *mut HipJitOption, *mut *mut c_void) -> HipError;
pub type thipModuleUnload = unsafe extern "C" fn(HipModule) -> HipError;
pub type thipModuleGetFunction = unsafe extern "C" fn(*mut HipFunction, HipModule, *mut c_char) -> HipError;
pub type thipModuleGetGlobal = unsafe extern "C" fn(*mut HipDevicePtr, *mut usize, HipModule, *mut c_char) -> HipError;
pub type thipModuleGetTexRef = unsafe extern "C" fn(*mut *mut TextureReference, HipModule, *mut c_char) -> HipError;
pub type thipMemGetInfo = unsafe extern "C" fn(*mut usize, *mut usize) -> HipError;
pub type thipMalloc = unsafe extern "C" fn(*mut HipDevicePtr, usize) -> HipError;
pub type thipMemAllocPitch = unsafe extern "C" fn(*mut HipDevicePtr, *mut usize, usize, usize, u32) -> HipError;
pub type thipFree = unsafe extern "C" fn(HipDevicePtr) -> HipError;
pub type thipMemGetAddressRange = unsafe extern "C" fn(*mut HipDevicePtr, *mut usize, HipDevicePtr) -> HipError;
pub type thipHostMalloc = unsafe extern "C" fn(*mut *mut c_void, usize, u32) -> HipError;
pub type thipHostFree = unsafe extern "C" fn(*mut c_void) -> HipError;
pub type thipMemHostAlloc = unsafe extern "C" fn(*mut *mut c_void, usize, u32) -> HipError;
pub type thipHostRegister = unsafe extern "C" fn(*mut c_void, usize, u32) -> HipError;
pub type thipHostGetDevicePointer = unsafe extern "C" fn(*mut HipDevicePtr, *mut c_void, u32) -> HipError;
pub type thipHostGetFlags = unsafe extern "C" fn(*mut u32, *mut c_void) -> HipError;
pub type thipMallocManaged = unsafe extern "C" fn(*mut HipDevicePtr, usize, u32) -> HipError;
pub type thipDeviceGetByPCIBusId = unsafe extern "C" fn(*mut HipDevice, *mut c_char) -> HipError;
pub type thipDeviceGetPCIBusId = unsafe extern "C" fn(*mut c_char, i32, HipDevice) -> HipError;
pub type thipHostUnregister = unsafe extern "C" fn(*mut c_void) -> HipError;
pub type thipMemcpy = unsafe extern "C" fn(*mut c_void, *mut c_void, usize, HipMemcpyKind) -> HipError;
pub type thipMemcpyPeer = unsafe extern "C" fn(HipDevicePtr, HipCtx, HipDevicePtr, HipCtx, usize) -> HipError;
pub type thipMemcpyHtoD = unsafe extern "C" fn(HipDevicePtr, *mut c_void, usize) -> HipError;
pub type thipMemcpyDtoH = unsafe extern "C" fn(*mut c_void, HipDevicePtr, usize) -> HipError;
pub type thipMemcpyDtoD = unsafe extern "C" fn(HipDevicePtr, HipDevicePtr, usize) -> HipError;
pub type thipDrvMemcpy2DUnaligned = unsafe extern "C" fn(*mut HipMemcpy2d) -> HipError;
pub type thipMemcpyParam2D = unsafe extern "C" fn(*mut HipMemcpy2d) -> HipError;
pub type thipDrvMemcpy3D = unsafe extern "C" fn(*mut HipMemcpy3d) -> HipError;
pub type thipMemcpyHtoDAsync = unsafe extern "C" fn(HipDevicePtr, *mut c_void, usize, HipStream) -> HipError;
pub type thipMemcpyDtoHAsync = unsafe extern "C" fn(*mut c_void, HipDevicePtr, usize, HipStream) -> HipError;
pub type thipMemcpyDtoDAsync = unsafe extern "C" fn(HipDevicePtr, HipDevicePtr, usize, HipStream) -> HipError;
pub type thipMemcpyParam2DAsync = unsafe extern "C" fn(*mut HipMemcpy2d, HipStream) -> HipError;
pub type thipDrvMemcpy3DAsync = unsafe extern "C" fn(*mut HipMemcpy3d, HipStream) -> HipError;
pub type thipMemset = unsafe extern "C" fn(*mut c_void, i32, usize) -> HipError;
pub type thipMemsetD8 = unsafe extern "C" fn(HipDevicePtr, u8, usize) -> HipError;
pub type thipMemsetD16 = unsafe extern "C" fn(HipDevicePtr, u16, usize) -> HipError;
pub type thipMemsetD32 = unsafe extern "C" fn(HipDevicePtr, u32, usize) -> HipError;
pub type thipMemsetD8Async = unsafe extern "C" fn(HipDevicePtr, u8, usize, HipStream) -> HipError;
pub type thipMemsetD16Async = unsafe extern "C" fn(HipDevicePtr, u16, usize, HipStream) -> HipError;
pub type thipMemsetD32Async = unsafe extern "C" fn(HipDevicePtr, u32, usize, HipStream) -> HipError;
pub type thipMemsetD2D8Async = unsafe extern "C" fn(HipDevicePtr, usize, u8, usize, usize, HipStream) -> HipError;
pub type thipMemsetD2D16Async = unsafe extern "C" fn(HipDevicePtr, usize, u16, usize, usize, HipStream) -> HipError;
pub type thipMemsetD2D32Async = unsafe extern "C" fn(HipDevicePtr, usize, u32, usize, usize, HipStream) -> HipError;
pub type thipArrayCreate = unsafe extern "C" fn(*mut *mut HArray, *mut HipArrayDescriptor) -> HipError;
pub type thipArrayDestroy = unsafe extern "C" fn(HArray) -> HipError;
pub type thipArray3DCreate = unsafe extern "C" fn(*mut HArray, *mut HipArray3dDescriptor) -> HipError;
pub type thipPointerGetAttributes = unsafe extern "C" fn(*mut HipPointerAttribute, *mut c_void) -> HipError;
pub type thipStreamCreate = unsafe extern "C" fn(*mut HipStream) -> HipError;
pub type thipStreamCreateWithFlags = unsafe extern "C" fn(*mut HipStream, u32) -> HipError;
pub type thipStreamCreateWithPriority = unsafe extern "C" fn(*mut HipStream, u32, i32) -> HipError;
pub type thipStreamGetPriority = unsafe extern "C" fn(HipStream, *mut i32) -> HipError;
pub type thipStreamGetFlags = unsafe extern "C" fn(HipStream, *mut u32) -> HipError;
pub type thipStreamWaitEvent = unsafe extern "C" fn(HipStream, HipEvent, u32) -> HipError;
pub type thipStreamAddCallback = unsafe extern "C" fn(HipStream, HipStreamCallback, *mut c_void, u32) -> HipError;
pub type thipStreamQuery = unsafe extern "C" fn(HipStream) -> HipError;
pub type thipStreamSynchronize = unsafe extern "C" fn(HipStream) -> HipError;
pub type thipStreamDestroy = unsafe extern "C" fn(HipStream) -> HipError;
pub type thipEventCreateWithFlags = unsafe extern "C" fn(*mut HipEvent, u32) -> HipError;
pub type thipEventRecord = unsafe extern "C" fn(HipEvent, HipStream) -> HipError;
pub type thipEventQuery = unsafe extern "C" fn(HipEvent) -> HipError;
pub type thipEventSynchronize = unsafe extern "C" fn(HipEvent) -> HipError;
pub type thipEventDestroy = unsafe extern "C" fn(HipEvent) -> HipError;
pub type thipEventElapsedTime = unsafe extern "C" fn(*mut f32, HipEvent, HipEvent) -> HipError;
pub type thipFuncGetAttribute = unsafe extern "C" fn(*mut i32, HipFunctionAttribute, HipFunction) -> HipError;
pub type thipFuncSetCacheConfig = unsafe extern "C" fn(HipFunction, HipFuncCache) -> HipError;
pub type thipModuleLaunchKernel = unsafe extern "C" fn(HipFunction, u32, u32, u32, u32, u32, u32, u32, HipStream, *mut *mut c_void, *mut *mut c_void) -> HipError;
pub type thipDrvOccupancyMaxActiveBlocksPerMultiprocessor = unsafe extern "C" fn(*mut i32, HipFunction, i32, usize) -> HipError;
pub type thipDrvOccupancyMaxActiveBlocksPerMultiprocessorWithFlags = unsafe extern "C" fn(*mut i32, HipFunction, i32, usize, u32) -> HipError;
pub type thipModuleOccupancyMaxPotentialBlockSize = unsafe extern "C" fn(*mut i32, *mut i32, HipFunction, usize, i32) -> HipError;
pub type thipTexRefSetArray = unsafe extern "C" fn(HipTexRef, *mut HArray, u32) -> HipError;
pub type thipTexRefSetAddress = unsafe extern "C" fn(*mut usize, HipTexRef, HipDevicePtr, usize) -> HipError;
pub type thipTexRefSetAddress2D = unsafe extern "C" fn(HipTexRef, *mut HipArrayDescriptor, HipDevicePtr, usize) -> HipError;
pub type thipTexRefSetFormat = unsafe extern "C" fn(HipTexRef, HipArrayFormat, i32) -> HipError;
pub type thipTexRefSetAddressMode = unsafe extern "C" fn(HipTexRef, i32, HipTextureAddressMode) -> HipError;
pub type thipTexRefSetFilterMode = unsafe extern "C" fn(HipTexRef, HipTextureFilterMode) -> HipError;
pub type thipTexRefSetFlags = unsafe extern "C" fn(HipTexRef, u32) -> HipError;
pub type thipTexRefGetAddress = unsafe extern "C" fn(*mut HipDevicePtr, HipTexRef) -> HipError;
pub type thipTexRefGetArray = unsafe extern "C" fn(*mut *mut HArray, HipTexRef) -> HipError;
pub type thipTexRefGetAddressMode = unsafe extern "C" fn(*mut HipTextureAddressMode, HipTexRef, i32) -> HipError;
pub type thipTexObjectCreate = unsafe extern "C" fn(*mut HipTextureObject, *mut HipResourceDesc, *mut HipTextureDesc, *mut HipResourceViewDescFull) -> HipError;
pub type thipTexObjectDestroy = unsafe extern "C" fn(HipTextureObject) -> HipError;
pub type thipDeviceCanAccessPeer = unsafe extern "C" fn(*mut i32, HipDevice, HipDevice) -> HipError;
pub type thipCtxEnablePeerAccess = unsafe extern "C" fn(HipCtx, u32) -> HipError;
pub type thipCtxDisablePeerAccess = unsafe extern "C" fn(HipCtx) -> HipError;
pub type thipDeviceGetP2PAttribute = unsafe extern "C" fn(*mut i32, HipDeviceP2pAttr, HipDevice, HipDevice) -> HipError;
pub type thipGraphicsUnregisterResource = unsafe extern "C" fn(HipGraphicsResource) -> HipError;
pub type thipGraphicsResourceGetMappedMipmappedArray = unsafe extern "C" fn(*mut HipMipmappedArray, HipGraphicsResource) -> HipError;
pub type thipGraphicsResourceGetMappedPointer = unsafe extern "C" fn(*mut HipDevicePtr, *mut usize, HipGraphicsResource) -> HipError;
pub type thipGraphicsMapResources = unsafe extern "C" fn(u32, *mut HipGraphicsResource, HipStream) -> HipError;
pub type thipGraphicsUnmapResources = unsafe extern "C" fn(u32, *mut HipGraphicsResource, HipStream) -> HipError;
pub type thipGraphicsGLRegisterBuffer = unsafe extern "C" fn(*mut HipGraphicsResource, GlUint, u32) -> HipError;
pub type thipGLGetDevices = unsafe extern "C" fn(*mut u32, *mut i32, u32, HipGlDeviceList) -> HipError;
pub type thipImportExternalMemory = unsafe extern "C" fn(*mut HipExternalMemory, *mut HipExternalMemoryHandleDesc) -> HipError;
pub type thipExternalMemoryGetMappedBuffer = unsafe extern "C" fn(*mut *mut c_void, HipExternalMemory, *mut HipExternalMemoryBufferDesc) -> HipError;
pub type thipDestroyExternalMemory = unsafe extern "C" fn(HipExternalMemory) -> HipError;
pub type thiprtcGetErrorString = unsafe extern "C" fn(HiprtcResult) -> *mut c_char;
pub type thiprtcAddNameExpression = unsafe extern "C" fn(HiprtcProgram, *mut c_char) -> HiprtcResult;
pub type thiprtcCompileProgram = unsafe extern "C" fn(HiprtcProgram, i32, *mut *mut c_char) -> HiprtcResult;
pub type thiprtcCreateProgram = unsafe extern "C" fn(*mut HiprtcProgram, *mut c_char, *mut c_char, i32, *mut *mut c_char, *mut *mut c_char) -> HiprtcResult;
pub type thiprtcDestroyProgram = unsafe extern "C" fn(*mut HiprtcProgram) -> HiprtcResult;
pub type thiprtcGetLoweredName = unsafe extern "C" fn(HiprtcProgram, *mut c_char, *mut *mut c_char) -> HiprtcResult;
pub type thiprtcGetProgramLog = unsafe extern "C" fn(HiprtcProgram, *mut c_char) -> HiprtcResult;
pub type thiprtcGetProgramLogSize = unsafe extern "C" fn(HiprtcProgram, *mut usize) -> HiprtcResult;
pub type thiprtcGetBitcode = unsafe extern "C" fn(HiprtcProgram, *mut c_char) -> HiprtcResult;
pub type thiprtcGetBitcodeSize = unsafe extern "C" fn(HiprtcProgram, *mut usize) -> HiprtcResult;
pub type thiprtcGetCode = unsafe extern "C" fn(HiprtcProgram, *mut c_char) -> HiprtcResult;
pub type thiprtcGetCodeSize = unsafe extern "C" fn(HiprtcProgram, *mut usize) -> HiprtcResult;
pub type thiprtcLinkCreate = unsafe extern "C" fn(u32, *mut HiprtcJitOption, *mut *mut c_void, *mut HiprtcLinkState) -> HiprtcResult;
pub type thiprtcLinkAddFile = unsafe extern "C" fn(HiprtcLinkState, HiprtcJitInputType, *mut c_char, u32, *mut HiprtcJitOption, *mut *mut c_void) -> HiprtcResult;
pub type thiprtcLinkAddData = unsafe extern "C" fn(HiprtcLinkState, HiprtcJitInputType, *mut c_void, usize, *mut c_char, u32, *mut HiprtcJitOption, *mut *mut c_void) -> HiprtcResult;
pub type thiprtcLinkComplete = unsafe extern "C" fn(HiprtcLinkState, *mut *mut c_void, *mut usize) -> HiprtcResult;
pub type thiprtcLinkDestroy = unsafe extern "C" fn(HiprtcLinkState) -> HiprtcResult;

/// HIPEW API result codes and init flags.
pub const HIPEW_SUCCESS: i32 = 0;
pub const HIPEW_ERROR_OPEN_FAILED: i32 = -1;
pub const HIPEW_ERROR_ATEXIT_FAILED: i32 = -2;
pub const HIPEW_ERROR_OLD_DRIVER: i32 = -3;
pub const HIPEW_INIT_HIP: u32 = 1;
pub type ThipewInit = unsafe extern "C" fn(flags: u32) -> i32;
pub type ThipewErrorString = unsafe extern "C" fn(result: HipError) -> *const c_char;
pub type ThipewCompilerPath = unsafe extern "C" fn() -> *const c_char;
pub type ThipewCompilerVersion = unsafe extern "C" fn() -> i32;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discriminants() {
        assert_eq!(HipError::hipErrorNoDevice.raw(), 100);
        assert_eq!(HipError::from_raw(999), Some(HipError::hipErrorUnknown));
        assert_eq!(HipError::from_raw(12345), None);
        assert_eq!(HipMemcpyKind::hipMemcpyDeviceToDeviceNoCU.raw(), 1024);
        assert_eq!(HipDeviceAttribute::hipDeviceAttributeAmdSpecificBegin as i32, 10000);
        assert_eq!(HipDeviceAttribute::hipDeviceAttributeVendorSpecificBegin as i32, 20000);
        assert!(HipDeviceArch(1 << 7).has_doubles());
        assert_eq!(HIPEW_ERROR_OLD_DRIVER, -3);
    }
}
