//! Rust equivalent of upstream `extern/volk/volk.h` (volk, MIT,
//! Copyright (c) 2018-2025 Arseny Kapoulkine): the header of the Vulkan
//! meta-loader. Instead of linking the Vulkan loader directly, an
//! application loads every Vulkan entry point at runtime through volk,
//! which keeps startup working on machines without Vulkan and lets each
//! `VkDevice` carry its own function-pointer table.
//!
//! Ported here as data and declarations over local stand-in types:
//!
//! * [`VOLK_HEADER_VERSION`] (326, the Vulkan header revision the tables
//!   were generated from);
//! * the ten public API functions as the [`VolkApi`] trait;
//! * [`VolkDeviceTable`]: every device-level entry point as a named
//!   field, in upstream order, including the `padding_*` slot arrays
//!   that keep the layout stable when an extension group is compiled
//!   out — plus name-based `get`/`set` lookup;
//! * descriptor tables ([`DEVICE_TABLE_ENTRIES`],
//!   [`GLOBAL_PROTOTYPES`], [`DEVICE_GLOBAL_PROTOTYPES`]) recording each
//!   entry point with the exact preprocessor guard under which upstream
//!   declares it, so a consumer can reproduce the conditional surface;
//! * one `PFN_vk*` type alias per entry point. The real Vulkan
//!   signatures live in `vulkan_core.h` (not part of this file), so the
//!   aliases resolve to the opaque [`PfnVoidFunction`] stand-in.
//!
//! Upstream also selects platform Vulkan headers (`VK_USE_PLATFORM_*`)
//! with forward declarations for the problematic ones (Win32, Xlib);
//! [`PLATFORM_HEADERS`] records that mapping. `VOLK_NAMESPACE` (C++
//! only) and `VOLK_NO_GLOBAL_PROTOTYPES` are configuration switches,
//! represented by [`VolkConfig`]. Including the header with
//! `VOLK_IMPLEMENTATION` defined pulls in `volk.c`; that implementation
//! is the sibling `volk_c` module.

#![allow(non_snake_case, non_camel_case_types)]

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/volk/volk.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2778;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: header surface as descriptors/declarations over stand-in types; PFN_vk* signatures are opaque (vulkan_core.h not in this file); C++ namespace mode represented as config flag";

/// Vulkan header revision the generated tables correspond to.
pub const VOLK_HEADER_VERSION: u32 = 326;

/// Stand-in for `VkResult` (only the values volk itself returns).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum VkResult {
    Success = 0,
    ErrorInitializationFailed = -3,
}
pub const VK_SUCCESS: VkResult = VkResult::Success;
pub const VK_ERROR_INITIALIZATION_FAILED: VkResult = VkResult::ErrorInitializationFailed;
/// `VK_API_VERSION_1_0`, returned when only the 1.0 loader is present.
pub const VK_API_VERSION_1_0: u32 = 1 << 22;

macro_rules! handle {
    ($name:ident) => {
        /// Opaque Vulkan handle stand-in; 0 is `VK_NULL_HANDLE`.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
        pub struct $name(pub u64);
        impl $name {
            pub const NULL: Self = Self(0);
            pub fn is_null(self) -> bool { self.0 == 0 }
        }
    };
}
handle!(VkInstance);
handle!(VkDevice);
pub const VK_NULL_HANDLE: u64 = 0;

/// Opaque function-pointer stand-in (`PFN_vkVoidFunction`): `None` is a
/// null entry point, exactly the state volk leaves unloaded symbols in.
pub type PfnVoidFunction = Option<fn()>;
pub type PFN_vkVoidFunction = PfnVoidFunction;

/// Header configuration switches.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct VolkConfig {
    /// `VOLK_NAMESPACE`: put symbols in namespace `volk` (C++ only;
    /// upstream errors out in C).
    pub namespace: bool,
    /// `VOLK_NO_GLOBAL_PROTOTYPES`: hide the global device prototypes,
    /// forcing use of per-device tables (Blender's choice).
    pub no_global_prototypes: bool,
    /// `VOLK_IMPLEMENTATION`: include `volk.c` from the header.
    pub implementation: bool,
}

/// Platform macro -> Vulkan platform header the header includes (with
/// forward declarations substituted for Win32/Xlib types upstream).
pub const PLATFORM_HEADERS: &[(&str, &str)] = &[
    ("VK_USE_PLATFORM_ANDROID_KHR", "vulkan/vulkan_android.h"),
    ("VK_USE_PLATFORM_FUCHSIA", "vulkan/vulkan_fuchsia.h"),
    ("VK_USE_PLATFORM_IOS_MVK", "vulkan/vulkan_ios.h"),
    ("VK_USE_PLATFORM_MACOS_MVK", "vulkan/vulkan_macos.h"),
    ("VK_USE_PLATFORM_METAL_EXT", "vulkan/vulkan_metal.h"),
    ("VK_USE_PLATFORM_VI_NN", "vulkan/vulkan_vi.h"),
    ("VK_USE_PLATFORM_WAYLAND_KHR", "vulkan/vulkan_wayland.h"),
    ("VK_USE_PLATFORM_WIN32_KHR", "vulkan/vulkan_win32.h"),
    ("VK_USE_PLATFORM_XCB_KHR", "vulkan/vulkan_xcb.h"),
    ("VK_USE_PLATFORM_XLIB_KHR", "vulkan/vulkan_xlib.h"),
    ("VK_USE_PLATFORM_DIRECTFB_EXT", "vulkan/vulkan_directfb.h"),
    ("VK_USE_PLATFORM_XLIB_XRANDR_EXT", "vulkan/vulkan_xlib_xrandr.h"),
    ("VK_USE_PLATFORM_GGP", "vulkan/vulkan_ggp.h"),
    ("VK_USE_PLATFORM_SCREEN_QNX", "vulkan/vulkan_screen.h"),
    ("VK_USE_PLATFORM_SCI", "vulkan/vulkan_sci.h"),
    ("VK_ENABLE_BETA_EXTENSIONS", "vulkan/vulkan_beta.h"),
];

/// The ten public volk entry points, over the stand-in types. The
/// implementation is `volk.c` (sibling module).
pub trait VolkApi {
    /// Load the Vulkan loader library; call before creating an instance.
    fn volk_initialize(&mut self) -> VkResult;
    /// Initialise with a custom global-symbol handler instead of
    /// loading the loader library.
    fn volk_initialize_custom(&mut self, handler: PFN_vkGetInstanceProcAddr);
    /// Unload the loader and reset all global symbols to null.
    fn volk_finalize(&mut self);
    /// Instance version the loader supports, or 0 when unavailable.
    fn volk_get_instance_version(&self) -> u32;
    /// Load global instance + device pointers from an instance.
    fn volk_load_instance(&mut self, instance: VkInstance);
    /// Load only instance pointers; device pointers come later.
    fn volk_load_instance_only(&mut self, instance: VkInstance);
    /// Load global device pointers from a device (single-device use).
    fn volk_load_device(&mut self, device: VkDevice);
    /// Last instance globals were loaded from, or null.
    fn volk_get_loaded_instance(&self) -> VkInstance;
    /// Last device globals were loaded from, or null.
    fn volk_get_loaded_device(&self) -> VkDevice;
    /// Load device pointers into a caller-owned table.
    fn volk_load_device_table(&mut self, table: &mut VolkDeviceTable, device: VkDevice);
}

/// Which generated block an entry point belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EntryKind {
    /// Field of [`VolkDeviceTable`].
    DeviceTable,
    /// Padding slots keeping the table layout stable.
    Padding,
    /// Global loader/instance prototype (`PROTOTYPES_H`).
    GlobalPrototype,
    /// Global device prototype (`PROTOTYPES_H_DEVICE`), hidden under
    /// `VOLK_NO_GLOBAL_PROTOTYPES`.
    DeviceGlobalPrototype,
}

/// One generated entry point with its upstream preprocessor guard
/// (empty when unconditional).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EntryPoint {
    pub name: &'static str,
    pub kind: EntryKind,
    pub guard: &'static str,
    /// Slot count for padding entries, 0 for real entry points.
    pub padding: usize,
}

// One alias per entry point; signatures are opaque stand-ins.

pub type PFN_vkAllocateCommandBuffers = PfnVoidFunction;
pub type PFN_vkAllocateDescriptorSets = PfnVoidFunction;
pub type PFN_vkAllocateMemory = PfnVoidFunction;
pub type PFN_vkBeginCommandBuffer = PfnVoidFunction;
pub type PFN_vkBindBufferMemory = PfnVoidFunction;
pub type PFN_vkBindImageMemory = PfnVoidFunction;
pub type PFN_vkCmdBeginQuery = PfnVoidFunction;
pub type PFN_vkCmdBeginRenderPass = PfnVoidFunction;
pub type PFN_vkCmdBindDescriptorSets = PfnVoidFunction;
pub type PFN_vkCmdBindIndexBuffer = PfnVoidFunction;
pub type PFN_vkCmdBindPipeline = PfnVoidFunction;
pub type PFN_vkCmdBindVertexBuffers = PfnVoidFunction;
pub type PFN_vkCmdBlitImage = PfnVoidFunction;
pub type PFN_vkCmdClearAttachments = PfnVoidFunction;
pub type PFN_vkCmdClearColorImage = PfnVoidFunction;
pub type PFN_vkCmdClearDepthStencilImage = PfnVoidFunction;
pub type PFN_vkCmdCopyBuffer = PfnVoidFunction;
pub type PFN_vkCmdCopyBufferToImage = PfnVoidFunction;
pub type PFN_vkCmdCopyImage = PfnVoidFunction;
pub type PFN_vkCmdCopyImageToBuffer = PfnVoidFunction;
pub type PFN_vkCmdCopyQueryPoolResults = PfnVoidFunction;
pub type PFN_vkCmdDispatch = PfnVoidFunction;
pub type PFN_vkCmdDispatchIndirect = PfnVoidFunction;
pub type PFN_vkCmdDraw = PfnVoidFunction;
pub type PFN_vkCmdDrawIndexed = PfnVoidFunction;
pub type PFN_vkCmdDrawIndexedIndirect = PfnVoidFunction;
pub type PFN_vkCmdDrawIndirect = PfnVoidFunction;
pub type PFN_vkCmdEndQuery = PfnVoidFunction;
pub type PFN_vkCmdEndRenderPass = PfnVoidFunction;
pub type PFN_vkCmdExecuteCommands = PfnVoidFunction;
pub type PFN_vkCmdFillBuffer = PfnVoidFunction;
pub type PFN_vkCmdNextSubpass = PfnVoidFunction;
pub type PFN_vkCmdPipelineBarrier = PfnVoidFunction;
pub type PFN_vkCmdPushConstants = PfnVoidFunction;
pub type PFN_vkCmdResetEvent = PfnVoidFunction;
pub type PFN_vkCmdResetQueryPool = PfnVoidFunction;
pub type PFN_vkCmdResolveImage = PfnVoidFunction;
pub type PFN_vkCmdSetBlendConstants = PfnVoidFunction;
pub type PFN_vkCmdSetDepthBias = PfnVoidFunction;
pub type PFN_vkCmdSetDepthBounds = PfnVoidFunction;
pub type PFN_vkCmdSetEvent = PfnVoidFunction;
pub type PFN_vkCmdSetLineWidth = PfnVoidFunction;
pub type PFN_vkCmdSetScissor = PfnVoidFunction;
pub type PFN_vkCmdSetStencilCompareMask = PfnVoidFunction;
pub type PFN_vkCmdSetStencilReference = PfnVoidFunction;
pub type PFN_vkCmdSetStencilWriteMask = PfnVoidFunction;
pub type PFN_vkCmdSetViewport = PfnVoidFunction;
pub type PFN_vkCmdUpdateBuffer = PfnVoidFunction;
pub type PFN_vkCmdWaitEvents = PfnVoidFunction;
pub type PFN_vkCmdWriteTimestamp = PfnVoidFunction;
pub type PFN_vkCreateBuffer = PfnVoidFunction;
pub type PFN_vkCreateBufferView = PfnVoidFunction;
pub type PFN_vkCreateCommandPool = PfnVoidFunction;
pub type PFN_vkCreateComputePipelines = PfnVoidFunction;
pub type PFN_vkCreateDescriptorPool = PfnVoidFunction;
pub type PFN_vkCreateDescriptorSetLayout = PfnVoidFunction;
pub type PFN_vkCreateEvent = PfnVoidFunction;
pub type PFN_vkCreateFence = PfnVoidFunction;
pub type PFN_vkCreateFramebuffer = PfnVoidFunction;
pub type PFN_vkCreateGraphicsPipelines = PfnVoidFunction;
pub type PFN_vkCreateImage = PfnVoidFunction;
pub type PFN_vkCreateImageView = PfnVoidFunction;
pub type PFN_vkCreatePipelineCache = PfnVoidFunction;
pub type PFN_vkCreatePipelineLayout = PfnVoidFunction;
pub type PFN_vkCreateQueryPool = PfnVoidFunction;
pub type PFN_vkCreateRenderPass = PfnVoidFunction;
pub type PFN_vkCreateSampler = PfnVoidFunction;
pub type PFN_vkCreateSemaphore = PfnVoidFunction;
pub type PFN_vkCreateShaderModule = PfnVoidFunction;
pub type PFN_vkDestroyBuffer = PfnVoidFunction;
pub type PFN_vkDestroyBufferView = PfnVoidFunction;
pub type PFN_vkDestroyCommandPool = PfnVoidFunction;
pub type PFN_vkDestroyDescriptorPool = PfnVoidFunction;
pub type PFN_vkDestroyDescriptorSetLayout = PfnVoidFunction;
pub type PFN_vkDestroyDevice = PfnVoidFunction;
pub type PFN_vkDestroyEvent = PfnVoidFunction;
pub type PFN_vkDestroyFence = PfnVoidFunction;
pub type PFN_vkDestroyFramebuffer = PfnVoidFunction;
pub type PFN_vkDestroyImage = PfnVoidFunction;
pub type PFN_vkDestroyImageView = PfnVoidFunction;
pub type PFN_vkDestroyPipeline = PfnVoidFunction;
pub type PFN_vkDestroyPipelineCache = PfnVoidFunction;
pub type PFN_vkDestroyPipelineLayout = PfnVoidFunction;
pub type PFN_vkDestroyQueryPool = PfnVoidFunction;
pub type PFN_vkDestroyRenderPass = PfnVoidFunction;
pub type PFN_vkDestroySampler = PfnVoidFunction;
pub type PFN_vkDestroySemaphore = PfnVoidFunction;
pub type PFN_vkDestroyShaderModule = PfnVoidFunction;
pub type PFN_vkDeviceWaitIdle = PfnVoidFunction;
pub type PFN_vkEndCommandBuffer = PfnVoidFunction;
pub type PFN_vkFlushMappedMemoryRanges = PfnVoidFunction;
pub type PFN_vkFreeCommandBuffers = PfnVoidFunction;
pub type PFN_vkFreeDescriptorSets = PfnVoidFunction;
pub type PFN_vkFreeMemory = PfnVoidFunction;
pub type PFN_vkGetBufferMemoryRequirements = PfnVoidFunction;
pub type PFN_vkGetDeviceMemoryCommitment = PfnVoidFunction;
pub type PFN_vkGetDeviceQueue = PfnVoidFunction;
pub type PFN_vkGetEventStatus = PfnVoidFunction;
pub type PFN_vkGetFenceStatus = PfnVoidFunction;
pub type PFN_vkGetImageMemoryRequirements = PfnVoidFunction;
pub type PFN_vkGetImageSparseMemoryRequirements = PfnVoidFunction;
pub type PFN_vkGetImageSubresourceLayout = PfnVoidFunction;
pub type PFN_vkGetPipelineCacheData = PfnVoidFunction;
pub type PFN_vkGetQueryPoolResults = PfnVoidFunction;
pub type PFN_vkGetRenderAreaGranularity = PfnVoidFunction;
pub type PFN_vkInvalidateMappedMemoryRanges = PfnVoidFunction;
pub type PFN_vkMapMemory = PfnVoidFunction;
pub type PFN_vkMergePipelineCaches = PfnVoidFunction;
pub type PFN_vkQueueBindSparse = PfnVoidFunction;
pub type PFN_vkQueueSubmit = PfnVoidFunction;
pub type PFN_vkQueueWaitIdle = PfnVoidFunction;
pub type PFN_vkResetCommandBuffer = PfnVoidFunction;
pub type PFN_vkResetCommandPool = PfnVoidFunction;
pub type PFN_vkResetDescriptorPool = PfnVoidFunction;
pub type PFN_vkResetEvent = PfnVoidFunction;
pub type PFN_vkResetFences = PfnVoidFunction;
pub type PFN_vkSetEvent = PfnVoidFunction;
pub type PFN_vkUnmapMemory = PfnVoidFunction;
pub type PFN_vkUpdateDescriptorSets = PfnVoidFunction;
pub type PFN_vkWaitForFences = PfnVoidFunction;
pub type PFN_vkBindBufferMemory2 = PfnVoidFunction;
pub type PFN_vkBindImageMemory2 = PfnVoidFunction;
pub type PFN_vkCmdDispatchBase = PfnVoidFunction;
pub type PFN_vkCmdSetDeviceMask = PfnVoidFunction;
pub type PFN_vkCreateDescriptorUpdateTemplate = PfnVoidFunction;
pub type PFN_vkCreateSamplerYcbcrConversion = PfnVoidFunction;
pub type PFN_vkDestroyDescriptorUpdateTemplate = PfnVoidFunction;
pub type PFN_vkDestroySamplerYcbcrConversion = PfnVoidFunction;
pub type PFN_vkGetBufferMemoryRequirements2 = PfnVoidFunction;
pub type PFN_vkGetDescriptorSetLayoutSupport = PfnVoidFunction;
pub type PFN_vkGetDeviceGroupPeerMemoryFeatures = PfnVoidFunction;
pub type PFN_vkGetDeviceQueue2 = PfnVoidFunction;
pub type PFN_vkGetImageMemoryRequirements2 = PfnVoidFunction;
pub type PFN_vkGetImageSparseMemoryRequirements2 = PfnVoidFunction;
pub type PFN_vkTrimCommandPool = PfnVoidFunction;
pub type PFN_vkUpdateDescriptorSetWithTemplate = PfnVoidFunction;
pub type PFN_vkCmdBeginRenderPass2 = PfnVoidFunction;
pub type PFN_vkCmdDrawIndexedIndirectCount = PfnVoidFunction;
pub type PFN_vkCmdDrawIndirectCount = PfnVoidFunction;
pub type PFN_vkCmdEndRenderPass2 = PfnVoidFunction;
pub type PFN_vkCmdNextSubpass2 = PfnVoidFunction;
pub type PFN_vkCreateRenderPass2 = PfnVoidFunction;
pub type PFN_vkGetBufferDeviceAddress = PfnVoidFunction;
pub type PFN_vkGetBufferOpaqueCaptureAddress = PfnVoidFunction;
pub type PFN_vkGetDeviceMemoryOpaqueCaptureAddress = PfnVoidFunction;
pub type PFN_vkGetSemaphoreCounterValue = PfnVoidFunction;
pub type PFN_vkResetQueryPool = PfnVoidFunction;
pub type PFN_vkSignalSemaphore = PfnVoidFunction;
pub type PFN_vkWaitSemaphores = PfnVoidFunction;
pub type PFN_vkCmdBeginRendering = PfnVoidFunction;
pub type PFN_vkCmdBindVertexBuffers2 = PfnVoidFunction;
pub type PFN_vkCmdBlitImage2 = PfnVoidFunction;
pub type PFN_vkCmdCopyBuffer2 = PfnVoidFunction;
pub type PFN_vkCmdCopyBufferToImage2 = PfnVoidFunction;
pub type PFN_vkCmdCopyImage2 = PfnVoidFunction;
pub type PFN_vkCmdCopyImageToBuffer2 = PfnVoidFunction;
pub type PFN_vkCmdEndRendering = PfnVoidFunction;
pub type PFN_vkCmdPipelineBarrier2 = PfnVoidFunction;
pub type PFN_vkCmdResetEvent2 = PfnVoidFunction;
pub type PFN_vkCmdResolveImage2 = PfnVoidFunction;
pub type PFN_vkCmdSetCullMode = PfnVoidFunction;
pub type PFN_vkCmdSetDepthBiasEnable = PfnVoidFunction;
pub type PFN_vkCmdSetDepthBoundsTestEnable = PfnVoidFunction;
pub type PFN_vkCmdSetDepthCompareOp = PfnVoidFunction;
pub type PFN_vkCmdSetDepthTestEnable = PfnVoidFunction;
pub type PFN_vkCmdSetDepthWriteEnable = PfnVoidFunction;
pub type PFN_vkCmdSetEvent2 = PfnVoidFunction;
pub type PFN_vkCmdSetFrontFace = PfnVoidFunction;
pub type PFN_vkCmdSetPrimitiveRestartEnable = PfnVoidFunction;
pub type PFN_vkCmdSetPrimitiveTopology = PfnVoidFunction;
pub type PFN_vkCmdSetRasterizerDiscardEnable = PfnVoidFunction;
pub type PFN_vkCmdSetScissorWithCount = PfnVoidFunction;
pub type PFN_vkCmdSetStencilOp = PfnVoidFunction;
pub type PFN_vkCmdSetStencilTestEnable = PfnVoidFunction;
pub type PFN_vkCmdSetViewportWithCount = PfnVoidFunction;
pub type PFN_vkCmdWaitEvents2 = PfnVoidFunction;
pub type PFN_vkCmdWriteTimestamp2 = PfnVoidFunction;
pub type PFN_vkCreatePrivateDataSlot = PfnVoidFunction;
pub type PFN_vkDestroyPrivateDataSlot = PfnVoidFunction;
pub type PFN_vkGetDeviceBufferMemoryRequirements = PfnVoidFunction;
pub type PFN_vkGetDeviceImageMemoryRequirements = PfnVoidFunction;
pub type PFN_vkGetDeviceImageSparseMemoryRequirements = PfnVoidFunction;
pub type PFN_vkGetPrivateData = PfnVoidFunction;
pub type PFN_vkQueueSubmit2 = PfnVoidFunction;
pub type PFN_vkSetPrivateData = PfnVoidFunction;
pub type PFN_vkCmdBindDescriptorSets2 = PfnVoidFunction;
pub type PFN_vkCmdBindIndexBuffer2 = PfnVoidFunction;
pub type PFN_vkCmdPushConstants2 = PfnVoidFunction;
pub type PFN_vkCmdPushDescriptorSet = PfnVoidFunction;
pub type PFN_vkCmdPushDescriptorSet2 = PfnVoidFunction;
pub type PFN_vkCmdPushDescriptorSetWithTemplate = PfnVoidFunction;
pub type PFN_vkCmdPushDescriptorSetWithTemplate2 = PfnVoidFunction;
pub type PFN_vkCmdSetLineStipple = PfnVoidFunction;
pub type PFN_vkCmdSetRenderingAttachmentLocations = PfnVoidFunction;
pub type PFN_vkCmdSetRenderingInputAttachmentIndices = PfnVoidFunction;
pub type PFN_vkCopyImageToImage = PfnVoidFunction;
pub type PFN_vkCopyImageToMemory = PfnVoidFunction;
pub type PFN_vkCopyMemoryToImage = PfnVoidFunction;
pub type PFN_vkGetDeviceImageSubresourceLayout = PfnVoidFunction;
pub type PFN_vkGetImageSubresourceLayout2 = PfnVoidFunction;
pub type PFN_vkGetRenderingAreaGranularity = PfnVoidFunction;
pub type PFN_vkMapMemory2 = PfnVoidFunction;
pub type PFN_vkTransitionImageLayout = PfnVoidFunction;
pub type PFN_vkUnmapMemory2 = PfnVoidFunction;
pub type PFN_vkCmdDispatchGraphAMDX = PfnVoidFunction;
pub type PFN_vkCmdDispatchGraphIndirectAMDX = PfnVoidFunction;
pub type PFN_vkCmdDispatchGraphIndirectCountAMDX = PfnVoidFunction;
pub type PFN_vkCmdInitializeGraphScratchMemoryAMDX = PfnVoidFunction;
pub type PFN_vkCreateExecutionGraphPipelinesAMDX = PfnVoidFunction;
pub type PFN_vkGetExecutionGraphPipelineNodeIndexAMDX = PfnVoidFunction;
pub type PFN_vkGetExecutionGraphPipelineScratchSizeAMDX = PfnVoidFunction;
pub type PFN_vkAntiLagUpdateAMD = PfnVoidFunction;
pub type PFN_vkCmdWriteBufferMarkerAMD = PfnVoidFunction;
pub type PFN_vkCmdWriteBufferMarker2AMD = PfnVoidFunction;
pub type PFN_vkSetLocalDimmingAMD = PfnVoidFunction;
pub type PFN_vkCmdDrawIndexedIndirectCountAMD = PfnVoidFunction;
pub type PFN_vkCmdDrawIndirectCountAMD = PfnVoidFunction;
pub type PFN_vkGetShaderInfoAMD = PfnVoidFunction;
pub type PFN_vkGetAndroidHardwareBufferPropertiesANDROID = PfnVoidFunction;
pub type PFN_vkGetMemoryAndroidHardwareBufferANDROID = PfnVoidFunction;
pub type PFN_vkBindDataGraphPipelineSessionMemoryARM = PfnVoidFunction;
pub type PFN_vkCmdDispatchDataGraphARM = PfnVoidFunction;
pub type PFN_vkCreateDataGraphPipelineSessionARM = PfnVoidFunction;
pub type PFN_vkCreateDataGraphPipelinesARM = PfnVoidFunction;
pub type PFN_vkDestroyDataGraphPipelineSessionARM = PfnVoidFunction;
pub type PFN_vkGetDataGraphPipelineAvailablePropertiesARM = PfnVoidFunction;
pub type PFN_vkGetDataGraphPipelinePropertiesARM = PfnVoidFunction;
pub type PFN_vkGetDataGraphPipelineSessionBindPointRequirementsARM = PfnVoidFunction;
pub type PFN_vkGetDataGraphPipelineSessionMemoryRequirementsARM = PfnVoidFunction;
pub type PFN_vkBindTensorMemoryARM = PfnVoidFunction;
pub type PFN_vkCmdCopyTensorARM = PfnVoidFunction;
pub type PFN_vkCreateTensorARM = PfnVoidFunction;
pub type PFN_vkCreateTensorViewARM = PfnVoidFunction;
pub type PFN_vkDestroyTensorARM = PfnVoidFunction;
pub type PFN_vkDestroyTensorViewARM = PfnVoidFunction;
pub type PFN_vkGetDeviceTensorMemoryRequirementsARM = PfnVoidFunction;
pub type PFN_vkGetTensorMemoryRequirementsARM = PfnVoidFunction;
pub type PFN_vkGetTensorOpaqueCaptureDescriptorDataARM = PfnVoidFunction;
pub type PFN_vkGetTensorViewOpaqueCaptureDescriptorDataARM = PfnVoidFunction;
pub type PFN_vkCmdSetAttachmentFeedbackLoopEnableEXT = PfnVoidFunction;
pub type PFN_vkGetBufferDeviceAddressEXT = PfnVoidFunction;
pub type PFN_vkGetCalibratedTimestampsEXT = PfnVoidFunction;
pub type PFN_vkCmdSetColorWriteEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdBeginConditionalRenderingEXT = PfnVoidFunction;
pub type PFN_vkCmdEndConditionalRenderingEXT = PfnVoidFunction;
pub type PFN_vkCmdDebugMarkerBeginEXT = PfnVoidFunction;
pub type PFN_vkCmdDebugMarkerEndEXT = PfnVoidFunction;
pub type PFN_vkCmdDebugMarkerInsertEXT = PfnVoidFunction;
pub type PFN_vkDebugMarkerSetObjectNameEXT = PfnVoidFunction;
pub type PFN_vkDebugMarkerSetObjectTagEXT = PfnVoidFunction;
pub type PFN_vkCmdSetDepthBias2EXT = PfnVoidFunction;
pub type PFN_vkCmdBindDescriptorBufferEmbeddedSamplersEXT = PfnVoidFunction;
pub type PFN_vkCmdBindDescriptorBuffersEXT = PfnVoidFunction;
pub type PFN_vkCmdSetDescriptorBufferOffsetsEXT = PfnVoidFunction;
pub type PFN_vkGetBufferOpaqueCaptureDescriptorDataEXT = PfnVoidFunction;
pub type PFN_vkGetDescriptorEXT = PfnVoidFunction;
pub type PFN_vkGetDescriptorSetLayoutBindingOffsetEXT = PfnVoidFunction;
pub type PFN_vkGetDescriptorSetLayoutSizeEXT = PfnVoidFunction;
pub type PFN_vkGetImageOpaqueCaptureDescriptorDataEXT = PfnVoidFunction;
pub type PFN_vkGetImageViewOpaqueCaptureDescriptorDataEXT = PfnVoidFunction;
pub type PFN_vkGetSamplerOpaqueCaptureDescriptorDataEXT = PfnVoidFunction;
pub type PFN_vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT = PfnVoidFunction;
pub type PFN_vkGetDeviceFaultInfoEXT = PfnVoidFunction;
pub type PFN_vkCmdExecuteGeneratedCommandsEXT = PfnVoidFunction;
pub type PFN_vkCmdPreprocessGeneratedCommandsEXT = PfnVoidFunction;
pub type PFN_vkCreateIndirectCommandsLayoutEXT = PfnVoidFunction;
pub type PFN_vkCreateIndirectExecutionSetEXT = PfnVoidFunction;
pub type PFN_vkDestroyIndirectCommandsLayoutEXT = PfnVoidFunction;
pub type PFN_vkDestroyIndirectExecutionSetEXT = PfnVoidFunction;
pub type PFN_vkGetGeneratedCommandsMemoryRequirementsEXT = PfnVoidFunction;
pub type PFN_vkUpdateIndirectExecutionSetPipelineEXT = PfnVoidFunction;
pub type PFN_vkUpdateIndirectExecutionSetShaderEXT = PfnVoidFunction;
pub type PFN_vkCmdSetDiscardRectangleEXT = PfnVoidFunction;
pub type PFN_vkCmdSetDiscardRectangleEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetDiscardRectangleModeEXT = PfnVoidFunction;
pub type PFN_vkDisplayPowerControlEXT = PfnVoidFunction;
pub type PFN_vkGetSwapchainCounterEXT = PfnVoidFunction;
pub type PFN_vkRegisterDeviceEventEXT = PfnVoidFunction;
pub type PFN_vkRegisterDisplayEventEXT = PfnVoidFunction;
pub type PFN_vkGetMemoryHostPointerPropertiesEXT = PfnVoidFunction;
pub type PFN_vkGetMemoryMetalHandleEXT = PfnVoidFunction;
pub type PFN_vkGetMemoryMetalHandlePropertiesEXT = PfnVoidFunction;
pub type PFN_vkCmdEndRendering2EXT = PfnVoidFunction;
pub type PFN_vkAcquireFullScreenExclusiveModeEXT = PfnVoidFunction;
pub type PFN_vkReleaseFullScreenExclusiveModeEXT = PfnVoidFunction;
pub type PFN_vkGetDeviceGroupSurfacePresentModes2EXT = PfnVoidFunction;
pub type PFN_vkSetHdrMetadataEXT = PfnVoidFunction;
pub type PFN_vkCopyImageToImageEXT = PfnVoidFunction;
pub type PFN_vkCopyImageToMemoryEXT = PfnVoidFunction;
pub type PFN_vkCopyMemoryToImageEXT = PfnVoidFunction;
pub type PFN_vkTransitionImageLayoutEXT = PfnVoidFunction;
pub type PFN_vkResetQueryPoolEXT = PfnVoidFunction;
pub type PFN_vkGetImageDrmFormatModifierPropertiesEXT = PfnVoidFunction;
pub type PFN_vkCmdSetLineStippleEXT = PfnVoidFunction;
pub type PFN_vkCmdDrawMeshTasksEXT = PfnVoidFunction;
pub type PFN_vkCmdDrawMeshTasksIndirectEXT = PfnVoidFunction;
pub type PFN_vkCmdDrawMeshTasksIndirectCountEXT = PfnVoidFunction;
pub type PFN_vkExportMetalObjectsEXT = PfnVoidFunction;
pub type PFN_vkCmdDrawMultiEXT = PfnVoidFunction;
pub type PFN_vkCmdDrawMultiIndexedEXT = PfnVoidFunction;
pub type PFN_vkBuildMicromapsEXT = PfnVoidFunction;
pub type PFN_vkCmdBuildMicromapsEXT = PfnVoidFunction;
pub type PFN_vkCmdCopyMemoryToMicromapEXT = PfnVoidFunction;
pub type PFN_vkCmdCopyMicromapEXT = PfnVoidFunction;
pub type PFN_vkCmdCopyMicromapToMemoryEXT = PfnVoidFunction;
pub type PFN_vkCmdWriteMicromapsPropertiesEXT = PfnVoidFunction;
pub type PFN_vkCopyMemoryToMicromapEXT = PfnVoidFunction;
pub type PFN_vkCopyMicromapEXT = PfnVoidFunction;
pub type PFN_vkCopyMicromapToMemoryEXT = PfnVoidFunction;
pub type PFN_vkCreateMicromapEXT = PfnVoidFunction;
pub type PFN_vkDestroyMicromapEXT = PfnVoidFunction;
pub type PFN_vkGetDeviceMicromapCompatibilityEXT = PfnVoidFunction;
pub type PFN_vkGetMicromapBuildSizesEXT = PfnVoidFunction;
pub type PFN_vkWriteMicromapsPropertiesEXT = PfnVoidFunction;
pub type PFN_vkSetDeviceMemoryPriorityEXT = PfnVoidFunction;
pub type PFN_vkGetPipelinePropertiesEXT = PfnVoidFunction;
pub type PFN_vkCreatePrivateDataSlotEXT = PfnVoidFunction;
pub type PFN_vkDestroyPrivateDataSlotEXT = PfnVoidFunction;
pub type PFN_vkGetPrivateDataEXT = PfnVoidFunction;
pub type PFN_vkSetPrivateDataEXT = PfnVoidFunction;
pub type PFN_vkCmdSetSampleLocationsEXT = PfnVoidFunction;
pub type PFN_vkGetShaderModuleCreateInfoIdentifierEXT = PfnVoidFunction;
pub type PFN_vkGetShaderModuleIdentifierEXT = PfnVoidFunction;
pub type PFN_vkCmdBindShadersEXT = PfnVoidFunction;
pub type PFN_vkCreateShadersEXT = PfnVoidFunction;
pub type PFN_vkDestroyShaderEXT = PfnVoidFunction;
pub type PFN_vkGetShaderBinaryDataEXT = PfnVoidFunction;
pub type PFN_vkReleaseSwapchainImagesEXT = PfnVoidFunction;
pub type PFN_vkCmdBeginQueryIndexedEXT = PfnVoidFunction;
pub type PFN_vkCmdBeginTransformFeedbackEXT = PfnVoidFunction;
pub type PFN_vkCmdBindTransformFeedbackBuffersEXT = PfnVoidFunction;
pub type PFN_vkCmdDrawIndirectByteCountEXT = PfnVoidFunction;
pub type PFN_vkCmdEndQueryIndexedEXT = PfnVoidFunction;
pub type PFN_vkCmdEndTransformFeedbackEXT = PfnVoidFunction;
pub type PFN_vkCreateValidationCacheEXT = PfnVoidFunction;
pub type PFN_vkDestroyValidationCacheEXT = PfnVoidFunction;
pub type PFN_vkGetValidationCacheDataEXT = PfnVoidFunction;
pub type PFN_vkMergeValidationCachesEXT = PfnVoidFunction;
pub type PFN_vkCreateBufferCollectionFUCHSIA = PfnVoidFunction;
pub type PFN_vkDestroyBufferCollectionFUCHSIA = PfnVoidFunction;
pub type PFN_vkGetBufferCollectionPropertiesFUCHSIA = PfnVoidFunction;
pub type PFN_vkSetBufferCollectionBufferConstraintsFUCHSIA = PfnVoidFunction;
pub type PFN_vkSetBufferCollectionImageConstraintsFUCHSIA = PfnVoidFunction;
pub type PFN_vkGetMemoryZirconHandleFUCHSIA = PfnVoidFunction;
pub type PFN_vkGetMemoryZirconHandlePropertiesFUCHSIA = PfnVoidFunction;
pub type PFN_vkGetSemaphoreZirconHandleFUCHSIA = PfnVoidFunction;
pub type PFN_vkImportSemaphoreZirconHandleFUCHSIA = PfnVoidFunction;
pub type PFN_vkGetPastPresentationTimingGOOGLE = PfnVoidFunction;
pub type PFN_vkGetRefreshCycleDurationGOOGLE = PfnVoidFunction;
pub type PFN_vkCmdDrawClusterHUAWEI = PfnVoidFunction;
pub type PFN_vkCmdDrawClusterIndirectHUAWEI = PfnVoidFunction;
pub type PFN_vkCmdBindInvocationMaskHUAWEI = PfnVoidFunction;
pub type PFN_vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI = PfnVoidFunction;
pub type PFN_vkCmdSubpassShadingHUAWEI = PfnVoidFunction;
pub type PFN_vkAcquirePerformanceConfigurationINTEL = PfnVoidFunction;
pub type PFN_vkCmdSetPerformanceMarkerINTEL = PfnVoidFunction;
pub type PFN_vkCmdSetPerformanceOverrideINTEL = PfnVoidFunction;
pub type PFN_vkCmdSetPerformanceStreamMarkerINTEL = PfnVoidFunction;
pub type PFN_vkGetPerformanceParameterINTEL = PfnVoidFunction;
pub type PFN_vkInitializePerformanceApiINTEL = PfnVoidFunction;
pub type PFN_vkQueueSetPerformanceConfigurationINTEL = PfnVoidFunction;
pub type PFN_vkReleasePerformanceConfigurationINTEL = PfnVoidFunction;
pub type PFN_vkUninitializePerformanceApiINTEL = PfnVoidFunction;
pub type PFN_vkBuildAccelerationStructuresKHR = PfnVoidFunction;
pub type PFN_vkCmdBuildAccelerationStructuresIndirectKHR = PfnVoidFunction;
pub type PFN_vkCmdBuildAccelerationStructuresKHR = PfnVoidFunction;
pub type PFN_vkCmdCopyAccelerationStructureKHR = PfnVoidFunction;
pub type PFN_vkCmdCopyAccelerationStructureToMemoryKHR = PfnVoidFunction;
pub type PFN_vkCmdCopyMemoryToAccelerationStructureKHR = PfnVoidFunction;
pub type PFN_vkCmdWriteAccelerationStructuresPropertiesKHR = PfnVoidFunction;
pub type PFN_vkCopyAccelerationStructureKHR = PfnVoidFunction;
pub type PFN_vkCopyAccelerationStructureToMemoryKHR = PfnVoidFunction;
pub type PFN_vkCopyMemoryToAccelerationStructureKHR = PfnVoidFunction;
pub type PFN_vkCreateAccelerationStructureKHR = PfnVoidFunction;
pub type PFN_vkDestroyAccelerationStructureKHR = PfnVoidFunction;
pub type PFN_vkGetAccelerationStructureBuildSizesKHR = PfnVoidFunction;
pub type PFN_vkGetAccelerationStructureDeviceAddressKHR = PfnVoidFunction;
pub type PFN_vkGetDeviceAccelerationStructureCompatibilityKHR = PfnVoidFunction;
pub type PFN_vkWriteAccelerationStructuresPropertiesKHR = PfnVoidFunction;
pub type PFN_vkBindBufferMemory2KHR = PfnVoidFunction;
pub type PFN_vkBindImageMemory2KHR = PfnVoidFunction;
pub type PFN_vkGetBufferDeviceAddressKHR = PfnVoidFunction;
pub type PFN_vkGetBufferOpaqueCaptureAddressKHR = PfnVoidFunction;
pub type PFN_vkGetDeviceMemoryOpaqueCaptureAddressKHR = PfnVoidFunction;
pub type PFN_vkGetCalibratedTimestampsKHR = PfnVoidFunction;
pub type PFN_vkCmdBlitImage2KHR = PfnVoidFunction;
pub type PFN_vkCmdCopyBuffer2KHR = PfnVoidFunction;
pub type PFN_vkCmdCopyBufferToImage2KHR = PfnVoidFunction;
pub type PFN_vkCmdCopyImage2KHR = PfnVoidFunction;
pub type PFN_vkCmdCopyImageToBuffer2KHR = PfnVoidFunction;
pub type PFN_vkCmdResolveImage2KHR = PfnVoidFunction;
pub type PFN_vkCmdBeginRenderPass2KHR = PfnVoidFunction;
pub type PFN_vkCmdEndRenderPass2KHR = PfnVoidFunction;
pub type PFN_vkCmdNextSubpass2KHR = PfnVoidFunction;
pub type PFN_vkCreateRenderPass2KHR = PfnVoidFunction;
pub type PFN_vkCreateDeferredOperationKHR = PfnVoidFunction;
pub type PFN_vkDeferredOperationJoinKHR = PfnVoidFunction;
pub type PFN_vkDestroyDeferredOperationKHR = PfnVoidFunction;
pub type PFN_vkGetDeferredOperationMaxConcurrencyKHR = PfnVoidFunction;
pub type PFN_vkGetDeferredOperationResultKHR = PfnVoidFunction;
pub type PFN_vkCreateDescriptorUpdateTemplateKHR = PfnVoidFunction;
pub type PFN_vkDestroyDescriptorUpdateTemplateKHR = PfnVoidFunction;
pub type PFN_vkUpdateDescriptorSetWithTemplateKHR = PfnVoidFunction;
pub type PFN_vkCmdDispatchBaseKHR = PfnVoidFunction;
pub type PFN_vkCmdSetDeviceMaskKHR = PfnVoidFunction;
pub type PFN_vkGetDeviceGroupPeerMemoryFeaturesKHR = PfnVoidFunction;
pub type PFN_vkCreateSharedSwapchainsKHR = PfnVoidFunction;
pub type PFN_vkCmdDrawIndexedIndirectCountKHR = PfnVoidFunction;
pub type PFN_vkCmdDrawIndirectCountKHR = PfnVoidFunction;
pub type PFN_vkCmdBeginRenderingKHR = PfnVoidFunction;
pub type PFN_vkCmdEndRenderingKHR = PfnVoidFunction;
pub type PFN_vkCmdSetRenderingAttachmentLocationsKHR = PfnVoidFunction;
pub type PFN_vkCmdSetRenderingInputAttachmentIndicesKHR = PfnVoidFunction;
pub type PFN_vkGetFenceFdKHR = PfnVoidFunction;
pub type PFN_vkImportFenceFdKHR = PfnVoidFunction;
pub type PFN_vkGetFenceWin32HandleKHR = PfnVoidFunction;
pub type PFN_vkImportFenceWin32HandleKHR = PfnVoidFunction;
pub type PFN_vkGetMemoryFdKHR = PfnVoidFunction;
pub type PFN_vkGetMemoryFdPropertiesKHR = PfnVoidFunction;
pub type PFN_vkGetMemoryWin32HandleKHR = PfnVoidFunction;
pub type PFN_vkGetMemoryWin32HandlePropertiesKHR = PfnVoidFunction;
pub type PFN_vkGetSemaphoreFdKHR = PfnVoidFunction;
pub type PFN_vkImportSemaphoreFdKHR = PfnVoidFunction;
pub type PFN_vkGetSemaphoreWin32HandleKHR = PfnVoidFunction;
pub type PFN_vkImportSemaphoreWin32HandleKHR = PfnVoidFunction;
pub type PFN_vkCmdSetFragmentShadingRateKHR = PfnVoidFunction;
pub type PFN_vkGetBufferMemoryRequirements2KHR = PfnVoidFunction;
pub type PFN_vkGetImageMemoryRequirements2KHR = PfnVoidFunction;
pub type PFN_vkGetImageSparseMemoryRequirements2KHR = PfnVoidFunction;
pub type PFN_vkCmdSetLineStippleKHR = PfnVoidFunction;
pub type PFN_vkTrimCommandPoolKHR = PfnVoidFunction;
pub type PFN_vkGetDescriptorSetLayoutSupportKHR = PfnVoidFunction;
pub type PFN_vkGetDeviceBufferMemoryRequirementsKHR = PfnVoidFunction;
pub type PFN_vkGetDeviceImageMemoryRequirementsKHR = PfnVoidFunction;
pub type PFN_vkGetDeviceImageSparseMemoryRequirementsKHR = PfnVoidFunction;
pub type PFN_vkCmdBindIndexBuffer2KHR = PfnVoidFunction;
pub type PFN_vkGetDeviceImageSubresourceLayoutKHR = PfnVoidFunction;
pub type PFN_vkGetImageSubresourceLayout2KHR = PfnVoidFunction;
pub type PFN_vkGetRenderingAreaGranularityKHR = PfnVoidFunction;
pub type PFN_vkCmdBindDescriptorSets2KHR = PfnVoidFunction;
pub type PFN_vkCmdPushConstants2KHR = PfnVoidFunction;
pub type PFN_vkCmdPushDescriptorSet2KHR = PfnVoidFunction;
pub type PFN_vkCmdPushDescriptorSetWithTemplate2KHR = PfnVoidFunction;
pub type PFN_vkCmdBindDescriptorBufferEmbeddedSamplers2EXT = PfnVoidFunction;
pub type PFN_vkCmdSetDescriptorBufferOffsets2EXT = PfnVoidFunction;
pub type PFN_vkMapMemory2KHR = PfnVoidFunction;
pub type PFN_vkUnmapMemory2KHR = PfnVoidFunction;
pub type PFN_vkAcquireProfilingLockKHR = PfnVoidFunction;
pub type PFN_vkReleaseProfilingLockKHR = PfnVoidFunction;
pub type PFN_vkCreatePipelineBinariesKHR = PfnVoidFunction;
pub type PFN_vkDestroyPipelineBinaryKHR = PfnVoidFunction;
pub type PFN_vkGetPipelineBinaryDataKHR = PfnVoidFunction;
pub type PFN_vkGetPipelineKeyKHR = PfnVoidFunction;
pub type PFN_vkReleaseCapturedPipelineDataKHR = PfnVoidFunction;
pub type PFN_vkGetPipelineExecutableInternalRepresentationsKHR = PfnVoidFunction;
pub type PFN_vkGetPipelineExecutablePropertiesKHR = PfnVoidFunction;
pub type PFN_vkGetPipelineExecutableStatisticsKHR = PfnVoidFunction;
pub type PFN_vkWaitForPresentKHR = PfnVoidFunction;
pub type PFN_vkWaitForPresent2KHR = PfnVoidFunction;
pub type PFN_vkCmdPushDescriptorSetKHR = PfnVoidFunction;
pub type PFN_vkCmdTraceRaysIndirect2KHR = PfnVoidFunction;
pub type PFN_vkCmdSetRayTracingPipelineStackSizeKHR = PfnVoidFunction;
pub type PFN_vkCmdTraceRaysIndirectKHR = PfnVoidFunction;
pub type PFN_vkCmdTraceRaysKHR = PfnVoidFunction;
pub type PFN_vkCreateRayTracingPipelinesKHR = PfnVoidFunction;
pub type PFN_vkGetRayTracingCaptureReplayShaderGroupHandlesKHR = PfnVoidFunction;
pub type PFN_vkGetRayTracingShaderGroupHandlesKHR = PfnVoidFunction;
pub type PFN_vkGetRayTracingShaderGroupStackSizeKHR = PfnVoidFunction;
pub type PFN_vkCreateSamplerYcbcrConversionKHR = PfnVoidFunction;
pub type PFN_vkDestroySamplerYcbcrConversionKHR = PfnVoidFunction;
pub type PFN_vkGetSwapchainStatusKHR = PfnVoidFunction;
pub type PFN_vkAcquireNextImageKHR = PfnVoidFunction;
pub type PFN_vkCreateSwapchainKHR = PfnVoidFunction;
pub type PFN_vkDestroySwapchainKHR = PfnVoidFunction;
pub type PFN_vkGetSwapchainImagesKHR = PfnVoidFunction;
pub type PFN_vkQueuePresentKHR = PfnVoidFunction;
pub type PFN_vkReleaseSwapchainImagesKHR = PfnVoidFunction;
pub type PFN_vkCmdPipelineBarrier2KHR = PfnVoidFunction;
pub type PFN_vkCmdResetEvent2KHR = PfnVoidFunction;
pub type PFN_vkCmdSetEvent2KHR = PfnVoidFunction;
pub type PFN_vkCmdWaitEvents2KHR = PfnVoidFunction;
pub type PFN_vkCmdWriteTimestamp2KHR = PfnVoidFunction;
pub type PFN_vkQueueSubmit2KHR = PfnVoidFunction;
pub type PFN_vkGetSemaphoreCounterValueKHR = PfnVoidFunction;
pub type PFN_vkSignalSemaphoreKHR = PfnVoidFunction;
pub type PFN_vkWaitSemaphoresKHR = PfnVoidFunction;
pub type PFN_vkCmdDecodeVideoKHR = PfnVoidFunction;
pub type PFN_vkCmdEncodeVideoKHR = PfnVoidFunction;
pub type PFN_vkGetEncodedVideoSessionParametersKHR = PfnVoidFunction;
pub type PFN_vkBindVideoSessionMemoryKHR = PfnVoidFunction;
pub type PFN_vkCmdBeginVideoCodingKHR = PfnVoidFunction;
pub type PFN_vkCmdControlVideoCodingKHR = PfnVoidFunction;
pub type PFN_vkCmdEndVideoCodingKHR = PfnVoidFunction;
pub type PFN_vkCreateVideoSessionKHR = PfnVoidFunction;
pub type PFN_vkCreateVideoSessionParametersKHR = PfnVoidFunction;
pub type PFN_vkDestroyVideoSessionKHR = PfnVoidFunction;
pub type PFN_vkDestroyVideoSessionParametersKHR = PfnVoidFunction;
pub type PFN_vkGetVideoSessionMemoryRequirementsKHR = PfnVoidFunction;
pub type PFN_vkUpdateVideoSessionParametersKHR = PfnVoidFunction;
pub type PFN_vkCmdCuLaunchKernelNVX = PfnVoidFunction;
pub type PFN_vkCreateCuFunctionNVX = PfnVoidFunction;
pub type PFN_vkCreateCuModuleNVX = PfnVoidFunction;
pub type PFN_vkDestroyCuFunctionNVX = PfnVoidFunction;
pub type PFN_vkDestroyCuModuleNVX = PfnVoidFunction;
pub type PFN_vkGetImageViewHandleNVX = PfnVoidFunction;
pub type PFN_vkGetImageViewHandle64NVX = PfnVoidFunction;
pub type PFN_vkGetImageViewAddressNVX = PfnVoidFunction;
pub type PFN_vkCmdSetViewportWScalingNV = PfnVoidFunction;
pub type PFN_vkCmdBuildClusterAccelerationStructureIndirectNV = PfnVoidFunction;
pub type PFN_vkGetClusterAccelerationStructureBuildSizesNV = PfnVoidFunction;
pub type PFN_vkCmdConvertCooperativeVectorMatrixNV = PfnVoidFunction;
pub type PFN_vkConvertCooperativeVectorMatrixNV = PfnVoidFunction;
pub type PFN_vkCmdCopyMemoryIndirectNV = PfnVoidFunction;
pub type PFN_vkCmdCopyMemoryToImageIndirectNV = PfnVoidFunction;
pub type PFN_vkCmdCudaLaunchKernelNV = PfnVoidFunction;
pub type PFN_vkCreateCudaFunctionNV = PfnVoidFunction;
pub type PFN_vkCreateCudaModuleNV = PfnVoidFunction;
pub type PFN_vkDestroyCudaFunctionNV = PfnVoidFunction;
pub type PFN_vkDestroyCudaModuleNV = PfnVoidFunction;
pub type PFN_vkGetCudaModuleCacheNV = PfnVoidFunction;
pub type PFN_vkCmdSetCheckpointNV = PfnVoidFunction;
pub type PFN_vkGetQueueCheckpointDataNV = PfnVoidFunction;
pub type PFN_vkGetQueueCheckpointData2NV = PfnVoidFunction;
pub type PFN_vkCmdBindPipelineShaderGroupNV = PfnVoidFunction;
pub type PFN_vkCmdExecuteGeneratedCommandsNV = PfnVoidFunction;
pub type PFN_vkCmdPreprocessGeneratedCommandsNV = PfnVoidFunction;
pub type PFN_vkCreateIndirectCommandsLayoutNV = PfnVoidFunction;
pub type PFN_vkDestroyIndirectCommandsLayoutNV = PfnVoidFunction;
pub type PFN_vkGetGeneratedCommandsMemoryRequirementsNV = PfnVoidFunction;
pub type PFN_vkCmdUpdatePipelineIndirectBufferNV = PfnVoidFunction;
pub type PFN_vkGetPipelineIndirectDeviceAddressNV = PfnVoidFunction;
pub type PFN_vkGetPipelineIndirectMemoryRequirementsNV = PfnVoidFunction;
pub type PFN_vkCreateExternalComputeQueueNV = PfnVoidFunction;
pub type PFN_vkDestroyExternalComputeQueueNV = PfnVoidFunction;
pub type PFN_vkGetExternalComputeQueueDataNV = PfnVoidFunction;
pub type PFN_vkGetMemoryRemoteAddressNV = PfnVoidFunction;
pub type PFN_vkGetMemoryWin32HandleNV = PfnVoidFunction;
pub type PFN_vkCmdSetFragmentShadingRateEnumNV = PfnVoidFunction;
pub type PFN_vkGetLatencyTimingsNV = PfnVoidFunction;
pub type PFN_vkLatencySleepNV = PfnVoidFunction;
pub type PFN_vkQueueNotifyOutOfBandNV = PfnVoidFunction;
pub type PFN_vkSetLatencyMarkerNV = PfnVoidFunction;
pub type PFN_vkSetLatencySleepModeNV = PfnVoidFunction;
pub type PFN_vkCmdDecompressMemoryIndirectCountNV = PfnVoidFunction;
pub type PFN_vkCmdDecompressMemoryNV = PfnVoidFunction;
pub type PFN_vkCmdDrawMeshTasksIndirectNV = PfnVoidFunction;
pub type PFN_vkCmdDrawMeshTasksNV = PfnVoidFunction;
pub type PFN_vkCmdDrawMeshTasksIndirectCountNV = PfnVoidFunction;
pub type PFN_vkBindOpticalFlowSessionImageNV = PfnVoidFunction;
pub type PFN_vkCmdOpticalFlowExecuteNV = PfnVoidFunction;
pub type PFN_vkCreateOpticalFlowSessionNV = PfnVoidFunction;
pub type PFN_vkDestroyOpticalFlowSessionNV = PfnVoidFunction;
pub type PFN_vkCmdBuildPartitionedAccelerationStructuresNV = PfnVoidFunction;
pub type PFN_vkGetPartitionedAccelerationStructuresBuildSizesNV = PfnVoidFunction;
pub type PFN_vkBindAccelerationStructureMemoryNV = PfnVoidFunction;
pub type PFN_vkCmdBuildAccelerationStructureNV = PfnVoidFunction;
pub type PFN_vkCmdCopyAccelerationStructureNV = PfnVoidFunction;
pub type PFN_vkCmdTraceRaysNV = PfnVoidFunction;
pub type PFN_vkCmdWriteAccelerationStructuresPropertiesNV = PfnVoidFunction;
pub type PFN_vkCompileDeferredNV = PfnVoidFunction;
pub type PFN_vkCreateAccelerationStructureNV = PfnVoidFunction;
pub type PFN_vkCreateRayTracingPipelinesNV = PfnVoidFunction;
pub type PFN_vkDestroyAccelerationStructureNV = PfnVoidFunction;
pub type PFN_vkGetAccelerationStructureHandleNV = PfnVoidFunction;
pub type PFN_vkGetAccelerationStructureMemoryRequirementsNV = PfnVoidFunction;
pub type PFN_vkGetRayTracingShaderGroupHandlesNV = PfnVoidFunction;
pub type PFN_vkCmdSetExclusiveScissorEnableNV = PfnVoidFunction;
pub type PFN_vkCmdSetExclusiveScissorNV = PfnVoidFunction;
pub type PFN_vkCmdBindShadingRateImageNV = PfnVoidFunction;
pub type PFN_vkCmdSetCoarseSampleOrderNV = PfnVoidFunction;
pub type PFN_vkCmdSetViewportShadingRatePaletteNV = PfnVoidFunction;
pub type PFN_vkCmdBindTileMemoryQCOM = PfnVoidFunction;
pub type PFN_vkGetDynamicRenderingTilePropertiesQCOM = PfnVoidFunction;
pub type PFN_vkGetFramebufferTilePropertiesQCOM = PfnVoidFunction;
pub type PFN_vkCmdBeginPerTileExecutionQCOM = PfnVoidFunction;
pub type PFN_vkCmdDispatchTileQCOM = PfnVoidFunction;
pub type PFN_vkCmdEndPerTileExecutionQCOM = PfnVoidFunction;
pub type PFN_vkGetScreenBufferPropertiesQNX = PfnVoidFunction;
pub type PFN_vkGetDescriptorSetHostMappingVALVE = PfnVoidFunction;
pub type PFN_vkGetDescriptorSetLayoutHostMappingInfoVALVE = PfnVoidFunction;
pub type PFN_vkCmdSetDepthClampRangeEXT = PfnVoidFunction;
pub type PFN_vkCmdBindVertexBuffers2EXT = PfnVoidFunction;
pub type PFN_vkCmdSetCullModeEXT = PfnVoidFunction;
pub type PFN_vkCmdSetDepthBoundsTestEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetDepthCompareOpEXT = PfnVoidFunction;
pub type PFN_vkCmdSetDepthTestEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetDepthWriteEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetFrontFaceEXT = PfnVoidFunction;
pub type PFN_vkCmdSetPrimitiveTopologyEXT = PfnVoidFunction;
pub type PFN_vkCmdSetScissorWithCountEXT = PfnVoidFunction;
pub type PFN_vkCmdSetStencilOpEXT = PfnVoidFunction;
pub type PFN_vkCmdSetStencilTestEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetViewportWithCountEXT = PfnVoidFunction;
pub type PFN_vkCmdSetDepthBiasEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetLogicOpEXT = PfnVoidFunction;
pub type PFN_vkCmdSetPatchControlPointsEXT = PfnVoidFunction;
pub type PFN_vkCmdSetPrimitiveRestartEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetRasterizerDiscardEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetAlphaToCoverageEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetAlphaToOneEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetColorBlendEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetColorBlendEquationEXT = PfnVoidFunction;
pub type PFN_vkCmdSetColorWriteMaskEXT = PfnVoidFunction;
pub type PFN_vkCmdSetDepthClampEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetLogicOpEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetPolygonModeEXT = PfnVoidFunction;
pub type PFN_vkCmdSetRasterizationSamplesEXT = PfnVoidFunction;
pub type PFN_vkCmdSetSampleMaskEXT = PfnVoidFunction;
pub type PFN_vkCmdSetTessellationDomainOriginEXT = PfnVoidFunction;
pub type PFN_vkCmdSetRasterizationStreamEXT = PfnVoidFunction;
pub type PFN_vkCmdSetConservativeRasterizationModeEXT = PfnVoidFunction;
pub type PFN_vkCmdSetExtraPrimitiveOverestimationSizeEXT = PfnVoidFunction;
pub type PFN_vkCmdSetDepthClipEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetSampleLocationsEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetColorBlendAdvancedEXT = PfnVoidFunction;
pub type PFN_vkCmdSetProvokingVertexModeEXT = PfnVoidFunction;
pub type PFN_vkCmdSetLineRasterizationModeEXT = PfnVoidFunction;
pub type PFN_vkCmdSetLineStippleEnableEXT = PfnVoidFunction;
pub type PFN_vkCmdSetDepthClipNegativeOneToOneEXT = PfnVoidFunction;
pub type PFN_vkCmdSetViewportWScalingEnableNV = PfnVoidFunction;
pub type PFN_vkCmdSetViewportSwizzleNV = PfnVoidFunction;
pub type PFN_vkCmdSetCoverageToColorEnableNV = PfnVoidFunction;
pub type PFN_vkCmdSetCoverageToColorLocationNV = PfnVoidFunction;
pub type PFN_vkCmdSetCoverageModulationModeNV = PfnVoidFunction;
pub type PFN_vkCmdSetCoverageModulationTableEnableNV = PfnVoidFunction;
pub type PFN_vkCmdSetCoverageModulationTableNV = PfnVoidFunction;
pub type PFN_vkCmdSetShadingRateImageEnableNV = PfnVoidFunction;
pub type PFN_vkCmdSetRepresentativeFragmentTestEnableNV = PfnVoidFunction;
pub type PFN_vkCmdSetCoverageReductionModeNV = PfnVoidFunction;
pub type PFN_vkGetImageSubresourceLayout2EXT = PfnVoidFunction;
pub type PFN_vkCmdSetVertexInputEXT = PfnVoidFunction;
pub type PFN_vkCmdPushDescriptorSetWithTemplateKHR = PfnVoidFunction;
pub type PFN_vkGetDeviceGroupPresentCapabilitiesKHR = PfnVoidFunction;
pub type PFN_vkGetDeviceGroupSurfacePresentModesKHR = PfnVoidFunction;
pub type PFN_vkAcquireNextImage2KHR = PfnVoidFunction;
pub type PFN_vkCreateDevice = PfnVoidFunction;
pub type PFN_vkCreateInstance = PfnVoidFunction;
pub type PFN_vkDestroyInstance = PfnVoidFunction;
pub type PFN_vkEnumerateDeviceExtensionProperties = PfnVoidFunction;
pub type PFN_vkEnumerateDeviceLayerProperties = PfnVoidFunction;
pub type PFN_vkEnumerateInstanceExtensionProperties = PfnVoidFunction;
pub type PFN_vkEnumerateInstanceLayerProperties = PfnVoidFunction;
pub type PFN_vkEnumeratePhysicalDevices = PfnVoidFunction;
pub type PFN_vkGetDeviceProcAddr = PfnVoidFunction;
pub type PFN_vkGetInstanceProcAddr = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceFeatures = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceFormatProperties = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceImageFormatProperties = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceMemoryProperties = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceProperties = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceQueueFamilyProperties = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceSparseImageFormatProperties = PfnVoidFunction;
pub type PFN_vkEnumerateInstanceVersion = PfnVoidFunction;
pub type PFN_vkEnumeratePhysicalDeviceGroups = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceExternalBufferProperties = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceExternalFenceProperties = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceExternalSemaphoreProperties = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceFeatures2 = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceFormatProperties2 = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceImageFormatProperties2 = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceMemoryProperties2 = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceProperties2 = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceQueueFamilyProperties2 = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceSparseImageFormatProperties2 = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceToolProperties = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceQueueFamilyDataGraphProcessingEnginePropertiesARM = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceQueueFamilyDataGraphPropertiesARM = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceExternalTensorPropertiesARM = PfnVoidFunction;
pub type PFN_vkAcquireDrmDisplayEXT = PfnVoidFunction;
pub type PFN_vkGetDrmDisplayEXT = PfnVoidFunction;
pub type PFN_vkAcquireXlibDisplayEXT = PfnVoidFunction;
pub type PFN_vkGetRandROutputDisplayEXT = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceCalibrateableTimeDomainsEXT = PfnVoidFunction;
pub type PFN_vkCreateDebugReportCallbackEXT = PfnVoidFunction;
pub type PFN_vkDebugReportMessageEXT = PfnVoidFunction;
pub type PFN_vkDestroyDebugReportCallbackEXT = PfnVoidFunction;
pub type PFN_vkCmdBeginDebugUtilsLabelEXT = PfnVoidFunction;
pub type PFN_vkCmdEndDebugUtilsLabelEXT = PfnVoidFunction;
pub type PFN_vkCmdInsertDebugUtilsLabelEXT = PfnVoidFunction;
pub type PFN_vkCreateDebugUtilsMessengerEXT = PfnVoidFunction;
pub type PFN_vkDestroyDebugUtilsMessengerEXT = PfnVoidFunction;
pub type PFN_vkQueueBeginDebugUtilsLabelEXT = PfnVoidFunction;
pub type PFN_vkQueueEndDebugUtilsLabelEXT = PfnVoidFunction;
pub type PFN_vkQueueInsertDebugUtilsLabelEXT = PfnVoidFunction;
pub type PFN_vkSetDebugUtilsObjectNameEXT = PfnVoidFunction;
pub type PFN_vkSetDebugUtilsObjectTagEXT = PfnVoidFunction;
pub type PFN_vkSubmitDebugUtilsMessageEXT = PfnVoidFunction;
pub type PFN_vkReleaseDisplayEXT = PfnVoidFunction;
pub type PFN_vkCreateDirectFBSurfaceEXT = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceDirectFBPresentationSupportEXT = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceSurfaceCapabilities2EXT = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceSurfacePresentModes2EXT = PfnVoidFunction;
pub type PFN_vkCreateHeadlessSurfaceEXT = PfnVoidFunction;
pub type PFN_vkCreateMetalSurfaceEXT = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceMultisamplePropertiesEXT = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceToolPropertiesEXT = PfnVoidFunction;
pub type PFN_vkCreateImagePipeSurfaceFUCHSIA = PfnVoidFunction;
pub type PFN_vkCreateStreamDescriptorSurfaceGGP = PfnVoidFunction;
pub type PFN_vkCreateAndroidSurfaceKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceCalibrateableTimeDomainsKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceCooperativeMatrixPropertiesKHR = PfnVoidFunction;
pub type PFN_vkEnumeratePhysicalDeviceGroupsKHR = PfnVoidFunction;
pub type PFN_vkCreateDisplayModeKHR = PfnVoidFunction;
pub type PFN_vkCreateDisplayPlaneSurfaceKHR = PfnVoidFunction;
pub type PFN_vkGetDisplayModePropertiesKHR = PfnVoidFunction;
pub type PFN_vkGetDisplayPlaneCapabilitiesKHR = PfnVoidFunction;
pub type PFN_vkGetDisplayPlaneSupportedDisplaysKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceDisplayPlanePropertiesKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceDisplayPropertiesKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceExternalFencePropertiesKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceExternalBufferPropertiesKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceExternalSemaphorePropertiesKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceFragmentShadingRatesKHR = PfnVoidFunction;
pub type PFN_vkGetDisplayModeProperties2KHR = PfnVoidFunction;
pub type PFN_vkGetDisplayPlaneCapabilities2KHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceDisplayPlaneProperties2KHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceDisplayProperties2KHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceFeatures2KHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceFormatProperties2KHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceImageFormatProperties2KHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceMemoryProperties2KHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceProperties2KHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceQueueFamilyProperties2KHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceSparseImageFormatProperties2KHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceSurfaceCapabilities2KHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceSurfaceFormats2KHR = PfnVoidFunction;
pub type PFN_vkEnumeratePhysicalDeviceQueueFamilyPerformanceQueryCountersKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceQueueFamilyPerformanceQueryPassesKHR = PfnVoidFunction;
pub type PFN_vkDestroySurfaceKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceSurfaceCapabilitiesKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceSurfaceFormatsKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceSurfacePresentModesKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceSurfaceSupportKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceVideoCapabilitiesKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceVideoFormatPropertiesKHR = PfnVoidFunction;
pub type PFN_vkCreateWaylandSurfaceKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceWaylandPresentationSupportKHR = PfnVoidFunction;
pub type PFN_vkCreateWin32SurfaceKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceWin32PresentationSupportKHR = PfnVoidFunction;
pub type PFN_vkCreateXcbSurfaceKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceXcbPresentationSupportKHR = PfnVoidFunction;
pub type PFN_vkCreateXlibSurfaceKHR = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceXlibPresentationSupportKHR = PfnVoidFunction;
pub type PFN_vkCreateIOSSurfaceMVK = PfnVoidFunction;
pub type PFN_vkCreateMacOSSurfaceMVK = PfnVoidFunction;
pub type PFN_vkCreateViSurfaceNN = PfnVoidFunction;
pub type PFN_vkAcquireWinrtDisplayNV = PfnVoidFunction;
pub type PFN_vkGetWinrtDisplayNV = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceCooperativeMatrixPropertiesNV = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceCooperativeVectorPropertiesNV = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceSupportedFramebufferMixedSamplesCombinationsNV = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceExternalImageFormatPropertiesNV = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceOpticalFlowImageFormatsNV = PfnVoidFunction;
pub type PFN_vkCreateSurfaceOHOS = PfnVoidFunction;
pub type PFN_vkCreateScreenSurfaceQNX = PfnVoidFunction;
pub type PFN_vkGetPhysicalDeviceScreenPresentationSupportQNX = PfnVoidFunction;
pub type PFN_vkGetPhysicalDevicePresentRectanglesKHR = PfnVoidFunction;

/// Device-table fields in upstream order, padding included. For padding entries the guard is the negated condition whose `#else` branch they occupy.
pub const DEVICE_TABLE_ENTRIES: &[EntryPoint] = &[
    EntryPoint { name: "vkAllocateCommandBuffers", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkAllocateDescriptorSets", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkAllocateMemory", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkBeginCommandBuffer", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkBindBufferMemory", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkBindImageMemory", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdBeginQuery", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdBeginRenderPass", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdBindDescriptorSets", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdBindIndexBuffer", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdBindPipeline", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdBindVertexBuffers", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdBlitImage", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdClearAttachments", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdClearColorImage", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdClearDepthStencilImage", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdCopyBuffer", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdCopyBufferToImage", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdCopyImage", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdCopyImageToBuffer", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdCopyQueryPoolResults", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdDispatch", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdDispatchIndirect", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdDraw", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndexed", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndexedIndirect", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndirect", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdEndQuery", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdEndRenderPass", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdExecuteCommands", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdFillBuffer", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdNextSubpass", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdPipelineBarrier", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdPushConstants", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdResetEvent", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdResetQueryPool", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdResolveImage", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetBlendConstants", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthBias", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthBounds", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetEvent", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetLineWidth", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetScissor", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetStencilCompareMask", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetStencilReference", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetStencilWriteMask", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetViewport", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdUpdateBuffer", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdWaitEvents", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdWriteTimestamp", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateBuffer", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateBufferView", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateCommandPool", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateComputePipelines", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateDescriptorPool", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateDescriptorSetLayout", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateEvent", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateFence", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateFramebuffer", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateGraphicsPipelines", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateImage", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateImageView", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreatePipelineCache", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreatePipelineLayout", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateQueryPool", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateRenderPass", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateSampler", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateSemaphore", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateShaderModule", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyBuffer", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyBufferView", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyCommandPool", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyDescriptorPool", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyDescriptorSetLayout", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyDevice", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyEvent", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyFence", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyFramebuffer", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyImage", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyImageView", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyPipeline", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyPipelineCache", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyPipelineLayout", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyQueryPool", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyRenderPass", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroySampler", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroySemaphore", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyShaderModule", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDeviceWaitIdle", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkEndCommandBuffer", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkFlushMappedMemoryRanges", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkFreeCommandBuffers", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkFreeDescriptorSets", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkFreeMemory", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetBufferMemoryRequirements", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetDeviceMemoryCommitment", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetDeviceQueue", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetEventStatus", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetFenceStatus", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetImageMemoryRequirements", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetImageSparseMemoryRequirements", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetImageSubresourceLayout", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetPipelineCacheData", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetQueryPoolResults", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetRenderAreaGranularity", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkInvalidateMappedMemoryRanges", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkMapMemory", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkMergePipelineCaches", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkQueueBindSparse", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkQueueSubmit", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkQueueWaitIdle", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkResetCommandBuffer", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkResetCommandPool", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkResetDescriptorPool", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkResetEvent", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkResetFences", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkSetEvent", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkUnmapMemory", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkUpdateDescriptorSets", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkWaitForFences", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "padding_6ce80d51", kind: EntryKind::Padding, guard: "!(defined(VK_VERSION_1_0))", padding: 120 },
    EntryPoint { name: "vkBindBufferMemory2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkBindImageMemory2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkCmdDispatchBase", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkCmdSetDeviceMask", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkCreateDescriptorUpdateTemplate", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkCreateSamplerYcbcrConversion", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkDestroyDescriptorUpdateTemplate", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkDestroySamplerYcbcrConversion", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetBufferMemoryRequirements2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetDescriptorSetLayoutSupport", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetDeviceGroupPeerMemoryFeatures", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetDeviceQueue2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetImageMemoryRequirements2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetImageSparseMemoryRequirements2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkTrimCommandPool", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkUpdateDescriptorSetWithTemplate", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "padding_1ec56847", kind: EntryKind::Padding, guard: "!(defined(VK_VERSION_1_1))", padding: 16 },
    EntryPoint { name: "vkCmdBeginRenderPass2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndexedIndirectCount", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndirectCount", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkCmdEndRenderPass2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkCmdNextSubpass2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkCreateRenderPass2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkGetBufferDeviceAddress", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkGetBufferOpaqueCaptureAddress", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkGetDeviceMemoryOpaqueCaptureAddress", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkGetSemaphoreCounterValue", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkResetQueryPool", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkSignalSemaphore", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkWaitSemaphores", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "padding_a3e00662", kind: EntryKind::Padding, guard: "!(defined(VK_VERSION_1_2))", padding: 13 },
    EntryPoint { name: "vkCmdBeginRendering", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdBindVertexBuffers2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdBlitImage2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdCopyBuffer2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdCopyBufferToImage2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdCopyImage2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdCopyImageToBuffer2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdEndRendering", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdPipelineBarrier2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdResetEvent2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdResolveImage2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetCullMode", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthBiasEnable", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthBoundsTestEnable", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthCompareOp", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthTestEnable", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthWriteEnable", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetEvent2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetFrontFace", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetPrimitiveRestartEnable", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetPrimitiveTopology", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetRasterizerDiscardEnable", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetScissorWithCount", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetStencilOp", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetStencilTestEnable", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetViewportWithCount", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdWaitEvents2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdWriteTimestamp2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCreatePrivateDataSlot", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkDestroyPrivateDataSlot", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkGetDeviceBufferMemoryRequirements", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkGetDeviceImageMemoryRequirements", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkGetDeviceImageSparseMemoryRequirements", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkGetPrivateData", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkQueueSubmit2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkSetPrivateData", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "padding_ee798a88", kind: EntryKind::Padding, guard: "!(defined(VK_VERSION_1_3))", padding: 36 },
    EntryPoint { name: "vkCmdBindDescriptorSets2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdBindIndexBuffer2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdPushConstants2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdPushDescriptorSet", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdPushDescriptorSet2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdPushDescriptorSetWithTemplate", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdPushDescriptorSetWithTemplate2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdSetLineStipple", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdSetRenderingAttachmentLocations", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdSetRenderingInputAttachmentIndices", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCopyImageToImage", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCopyImageToMemory", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCopyMemoryToImage", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkGetDeviceImageSubresourceLayout", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkGetImageSubresourceLayout2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkGetRenderingAreaGranularity", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkMapMemory2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkTransitionImageLayout", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkUnmapMemory2", kind: EntryKind::DeviceTable, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "padding_82585fa3", kind: EntryKind::Padding, guard: "!(defined(VK_VERSION_1_4))", padding: 19 },
    EntryPoint { name: "vkCmdDispatchGraphAMDX", kind: EntryKind::DeviceTable, guard: "defined(VK_AMDX_shader_enqueue)", padding: 0 },
    EntryPoint { name: "vkCmdDispatchGraphIndirectAMDX", kind: EntryKind::DeviceTable, guard: "defined(VK_AMDX_shader_enqueue)", padding: 0 },
    EntryPoint { name: "vkCmdDispatchGraphIndirectCountAMDX", kind: EntryKind::DeviceTable, guard: "defined(VK_AMDX_shader_enqueue)", padding: 0 },
    EntryPoint { name: "vkCmdInitializeGraphScratchMemoryAMDX", kind: EntryKind::DeviceTable, guard: "defined(VK_AMDX_shader_enqueue)", padding: 0 },
    EntryPoint { name: "vkCreateExecutionGraphPipelinesAMDX", kind: EntryKind::DeviceTable, guard: "defined(VK_AMDX_shader_enqueue)", padding: 0 },
    EntryPoint { name: "vkGetExecutionGraphPipelineNodeIndexAMDX", kind: EntryKind::DeviceTable, guard: "defined(VK_AMDX_shader_enqueue)", padding: 0 },
    EntryPoint { name: "vkGetExecutionGraphPipelineScratchSizeAMDX", kind: EntryKind::DeviceTable, guard: "defined(VK_AMDX_shader_enqueue)", padding: 0 },
    EntryPoint { name: "padding_9d3e2bba", kind: EntryKind::Padding, guard: "!(defined(VK_AMDX_shader_enqueue))", padding: 7 },
    EntryPoint { name: "vkAntiLagUpdateAMD", kind: EntryKind::DeviceTable, guard: "defined(VK_AMD_anti_lag)", padding: 0 },
    EntryPoint { name: "padding_cf792fb4", kind: EntryKind::Padding, guard: "!(defined(VK_AMD_anti_lag))", padding: 1 },
    EntryPoint { name: "vkCmdWriteBufferMarkerAMD", kind: EntryKind::DeviceTable, guard: "defined(VK_AMD_buffer_marker)", padding: 0 },
    EntryPoint { name: "padding_7836e92f", kind: EntryKind::Padding, guard: "!(defined(VK_AMD_buffer_marker))", padding: 1 },
    EntryPoint { name: "vkCmdWriteBufferMarker2AMD", kind: EntryKind::DeviceTable, guard: "(defined(VK_AMD_buffer_marker) && (defined(VK_VERSION_1_3) || defined(VK_KHR_synchronization2)))", padding: 0 },
    EntryPoint { name: "padding_bbf9b7bb", kind: EntryKind::Padding, guard: "!(defined(VK_AMD_buffer_marker) && (defined(VK_VERSION_1_3) || defined(VK_KHR_synchronization2)))", padding: 1 },
    EntryPoint { name: "vkSetLocalDimmingAMD", kind: EntryKind::DeviceTable, guard: "defined(VK_AMD_display_native_hdr)", padding: 0 },
    EntryPoint { name: "padding_6b81b2fb", kind: EntryKind::Padding, guard: "!(defined(VK_AMD_display_native_hdr))", padding: 1 },
    EntryPoint { name: "vkCmdDrawIndexedIndirectCountAMD", kind: EntryKind::DeviceTable, guard: "defined(VK_AMD_draw_indirect_count)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndirectCountAMD", kind: EntryKind::DeviceTable, guard: "defined(VK_AMD_draw_indirect_count)", padding: 0 },
    EntryPoint { name: "padding_fbfa9964", kind: EntryKind::Padding, guard: "!(defined(VK_AMD_draw_indirect_count))", padding: 2 },
    EntryPoint { name: "vkGetShaderInfoAMD", kind: EntryKind::DeviceTable, guard: "defined(VK_AMD_shader_info)", padding: 0 },
    EntryPoint { name: "padding_bfb754b", kind: EntryKind::Padding, guard: "!(defined(VK_AMD_shader_info))", padding: 1 },
    EntryPoint { name: "vkGetAndroidHardwareBufferPropertiesANDROID", kind: EntryKind::DeviceTable, guard: "defined(VK_ANDROID_external_memory_android_hardware_buffer)", padding: 0 },
    EntryPoint { name: "vkGetMemoryAndroidHardwareBufferANDROID", kind: EntryKind::DeviceTable, guard: "defined(VK_ANDROID_external_memory_android_hardware_buffer)", padding: 0 },
    EntryPoint { name: "padding_c67b1beb", kind: EntryKind::Padding, guard: "!(defined(VK_ANDROID_external_memory_android_hardware_buffer))", padding: 2 },
    EntryPoint { name: "vkBindDataGraphPipelineSessionMemoryARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkCmdDispatchDataGraphARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkCreateDataGraphPipelineSessionARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkCreateDataGraphPipelinesARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkDestroyDataGraphPipelineSessionARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkGetDataGraphPipelineAvailablePropertiesARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkGetDataGraphPipelinePropertiesARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkGetDataGraphPipelineSessionBindPointRequirementsARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkGetDataGraphPipelineSessionMemoryRequirementsARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "padding_894d85d8", kind: EntryKind::Padding, guard: "!(defined(VK_ARM_data_graph))", padding: 9 },
    EntryPoint { name: "vkBindTensorMemoryARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkCmdCopyTensorARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkCreateTensorARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkCreateTensorViewARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkDestroyTensorARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkDestroyTensorViewARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkGetDeviceTensorMemoryRequirementsARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkGetTensorMemoryRequirementsARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "padding_df67a729", kind: EntryKind::Padding, guard: "!(defined(VK_ARM_tensors))", padding: 8 },
    EntryPoint { name: "vkGetTensorOpaqueCaptureDescriptorDataARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_tensors) && defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetTensorViewOpaqueCaptureDescriptorDataARM", kind: EntryKind::DeviceTable, guard: "defined(VK_ARM_tensors) && defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "padding_9483bf7e", kind: EntryKind::Padding, guard: "!(defined(VK_ARM_tensors) && defined(VK_EXT_descriptor_buffer))", padding: 2 },
    EntryPoint { name: "vkCmdSetAttachmentFeedbackLoopEnableEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_attachment_feedback_loop_dynamic_state)", padding: 0 },
    EntryPoint { name: "padding_760a41f5", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_attachment_feedback_loop_dynamic_state))", padding: 1 },
    EntryPoint { name: "vkGetBufferDeviceAddressEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_buffer_device_address)", padding: 0 },
    EntryPoint { name: "padding_3b69d885", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_buffer_device_address))", padding: 1 },
    EntryPoint { name: "vkGetCalibratedTimestampsEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_calibrated_timestamps)", padding: 0 },
    EntryPoint { name: "padding_d0981c89", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_calibrated_timestamps))", padding: 1 },
    EntryPoint { name: "vkCmdSetColorWriteEnableEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_color_write_enable)", padding: 0 },
    EntryPoint { name: "padding_d301ecc3", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_color_write_enable))", padding: 1 },
    EntryPoint { name: "vkCmdBeginConditionalRenderingEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_conditional_rendering)", padding: 0 },
    EntryPoint { name: "vkCmdEndConditionalRenderingEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_conditional_rendering)", padding: 0 },
    EntryPoint { name: "padding_ab532c18", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_conditional_rendering))", padding: 2 },
    EntryPoint { name: "vkCmdDebugMarkerBeginEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_debug_marker)", padding: 0 },
    EntryPoint { name: "vkCmdDebugMarkerEndEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_debug_marker)", padding: 0 },
    EntryPoint { name: "vkCmdDebugMarkerInsertEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_debug_marker)", padding: 0 },
    EntryPoint { name: "vkDebugMarkerSetObjectNameEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_debug_marker)", padding: 0 },
    EntryPoint { name: "vkDebugMarkerSetObjectTagEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_debug_marker)", padding: 0 },
    EntryPoint { name: "padding_89986968", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_debug_marker))", padding: 5 },
    EntryPoint { name: "vkCmdSetDepthBias2EXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_depth_bias_control)", padding: 0 },
    EntryPoint { name: "padding_bcddab4d", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_depth_bias_control))", padding: 1 },
    EntryPoint { name: "vkCmdBindDescriptorBufferEmbeddedSamplersEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkCmdBindDescriptorBuffersEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkCmdSetDescriptorBufferOffsetsEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetBufferOpaqueCaptureDescriptorDataEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetDescriptorEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetDescriptorSetLayoutBindingOffsetEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetDescriptorSetLayoutSizeEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetImageOpaqueCaptureDescriptorDataEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetImageViewOpaqueCaptureDescriptorDataEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetSamplerOpaqueCaptureDescriptorDataEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "padding_80aa973c", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_descriptor_buffer))", padding: 10 },
    EntryPoint { name: "vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT", kind: EntryKind::DeviceTable, guard: "(defined(VK_EXT_descriptor_buffer) && (defined(VK_KHR_acceleration_structure) || defined(VK_NV_ray_tracing)))", padding: 0 },
    EntryPoint { name: "padding_98d0fb33", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_descriptor_buffer) && (defined(VK_KHR_acceleration_structure) || defined(VK_NV_ray_tracing)))", padding: 1 },
    EntryPoint { name: "vkGetDeviceFaultInfoEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_device_fault)", padding: 0 },
    EntryPoint { name: "padding_55095419", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_device_fault))", padding: 1 },
    EntryPoint { name: "vkCmdExecuteGeneratedCommandsEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkCmdPreprocessGeneratedCommandsEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkCreateIndirectCommandsLayoutEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkCreateIndirectExecutionSetEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkDestroyIndirectCommandsLayoutEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkDestroyIndirectExecutionSetEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkGetGeneratedCommandsMemoryRequirementsEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkUpdateIndirectExecutionSetPipelineEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkUpdateIndirectExecutionSetShaderEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "padding_7ba7ebaa", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_device_generated_commands))", padding: 9 },
    EntryPoint { name: "vkCmdSetDiscardRectangleEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_discard_rectangles)", padding: 0 },
    EntryPoint { name: "padding_d6355c2", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_discard_rectangles))", padding: 1 },
    EntryPoint { name: "vkCmdSetDiscardRectangleEnableEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_discard_rectangles) && VK_EXT_DISCARD_RECTANGLES_SPEC_VERSION >= 2", padding: 0 },
    EntryPoint { name: "vkCmdSetDiscardRectangleModeEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_discard_rectangles) && VK_EXT_DISCARD_RECTANGLES_SPEC_VERSION >= 2", padding: 0 },
    EntryPoint { name: "padding_7bb44f77", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_discard_rectangles) && VK_EXT_DISCARD_RECTANGLES_SPEC_VERSION >= 2)", padding: 2 },
    EntryPoint { name: "vkDisplayPowerControlEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_display_control)", padding: 0 },
    EntryPoint { name: "vkGetSwapchainCounterEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_display_control)", padding: 0 },
    EntryPoint { name: "vkRegisterDeviceEventEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_display_control)", padding: 0 },
    EntryPoint { name: "vkRegisterDisplayEventEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_display_control)", padding: 0 },
    EntryPoint { name: "padding_d30dfaaf", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_display_control))", padding: 4 },
    EntryPoint { name: "vkGetMemoryHostPointerPropertiesEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_external_memory_host)", padding: 0 },
    EntryPoint { name: "padding_357656e9", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_external_memory_host))", padding: 1 },
    EntryPoint { name: "vkGetMemoryMetalHandleEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_external_memory_metal)", padding: 0 },
    EntryPoint { name: "vkGetMemoryMetalHandlePropertiesEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_external_memory_metal)", padding: 0 },
    EntryPoint { name: "padding_37d43fb", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_external_memory_metal))", padding: 2 },
    EntryPoint { name: "vkCmdEndRendering2EXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_fragment_density_map_offset)", padding: 0 },
    EntryPoint { name: "padding_9c90cf11", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_fragment_density_map_offset))", padding: 1 },
    EntryPoint { name: "vkAcquireFullScreenExclusiveModeEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_full_screen_exclusive)", padding: 0 },
    EntryPoint { name: "vkReleaseFullScreenExclusiveModeEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_full_screen_exclusive)", padding: 0 },
    EntryPoint { name: "padding_3859df46", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_full_screen_exclusive))", padding: 2 },
    EntryPoint { name: "vkGetDeviceGroupSurfacePresentModes2EXT", kind: EntryKind::DeviceTable, guard: "(defined(VK_EXT_full_screen_exclusive) && (defined(VK_KHR_device_group) || defined(VK_VERSION_1_1)))", padding: 0 },
    EntryPoint { name: "padding_e5b48b5b", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_full_screen_exclusive) && (defined(VK_KHR_device_group) || defined(VK_VERSION_1_1)))", padding: 1 },
    EntryPoint { name: "vkSetHdrMetadataEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_hdr_metadata)", padding: 0 },
    EntryPoint { name: "padding_ca6d733c", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_hdr_metadata))", padding: 1 },
    EntryPoint { name: "vkCopyImageToImageEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_host_image_copy)", padding: 0 },
    EntryPoint { name: "vkCopyImageToMemoryEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_host_image_copy)", padding: 0 },
    EntryPoint { name: "vkCopyMemoryToImageEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_host_image_copy)", padding: 0 },
    EntryPoint { name: "vkTransitionImageLayoutEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_host_image_copy)", padding: 0 },
    EntryPoint { name: "padding_dd6d9b61", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_host_image_copy))", padding: 4 },
    EntryPoint { name: "vkResetQueryPoolEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_host_query_reset)", padding: 0 },
    EntryPoint { name: "padding_34e58bd3", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_host_query_reset))", padding: 1 },
    EntryPoint { name: "vkGetImageDrmFormatModifierPropertiesEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_image_drm_format_modifier)", padding: 0 },
    EntryPoint { name: "padding_eb50dc14", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_image_drm_format_modifier))", padding: 1 },
    EntryPoint { name: "vkCmdSetLineStippleEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_line_rasterization)", padding: 0 },
    EntryPoint { name: "padding_8a212c37", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_line_rasterization))", padding: 1 },
    EntryPoint { name: "vkCmdDrawMeshTasksEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_mesh_shader)", padding: 0 },
    EntryPoint { name: "vkCmdDrawMeshTasksIndirectEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_mesh_shader)", padding: 0 },
    EntryPoint { name: "padding_f65e838", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_mesh_shader))", padding: 2 },
    EntryPoint { name: "vkCmdDrawMeshTasksIndirectCountEXT", kind: EntryKind::DeviceTable, guard: "(defined(VK_EXT_mesh_shader) && (defined(VK_KHR_draw_indirect_count) || defined(VK_VERSION_1_2)))", padding: 0 },
    EntryPoint { name: "padding_dcbaac2f", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_mesh_shader) && (defined(VK_KHR_draw_indirect_count) || defined(VK_VERSION_1_2)))", padding: 1 },
    EntryPoint { name: "vkExportMetalObjectsEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_metal_objects)", padding: 0 },
    EntryPoint { name: "padding_df21f735", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_metal_objects))", padding: 1 },
    EntryPoint { name: "vkCmdDrawMultiEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_multi_draw)", padding: 0 },
    EntryPoint { name: "vkCmdDrawMultiIndexedEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_multi_draw)", padding: 0 },
    EntryPoint { name: "padding_ce8b93b6", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_multi_draw))", padding: 2 },
    EntryPoint { name: "vkBuildMicromapsEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCmdBuildMicromapsEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCmdCopyMemoryToMicromapEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCmdCopyMicromapEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCmdCopyMicromapToMemoryEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCmdWriteMicromapsPropertiesEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCopyMemoryToMicromapEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCopyMicromapEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCopyMicromapToMemoryEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCreateMicromapEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkDestroyMicromapEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkGetDeviceMicromapCompatibilityEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkGetMicromapBuildSizesEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkWriteMicromapsPropertiesEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "padding_fa41e53c", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_opacity_micromap))", padding: 14 },
    EntryPoint { name: "vkSetDeviceMemoryPriorityEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_pageable_device_local_memory)", padding: 0 },
    EntryPoint { name: "padding_b2d2c2d7", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_pageable_device_local_memory))", padding: 1 },
    EntryPoint { name: "vkGetPipelinePropertiesEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_pipeline_properties)", padding: 0 },
    EntryPoint { name: "padding_11313020", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_pipeline_properties))", padding: 1 },
    EntryPoint { name: "vkCreatePrivateDataSlotEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_private_data)", padding: 0 },
    EntryPoint { name: "vkDestroyPrivateDataSlotEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_private_data)", padding: 0 },
    EntryPoint { name: "vkGetPrivateDataEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_private_data)", padding: 0 },
    EntryPoint { name: "vkSetPrivateDataEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_private_data)", padding: 0 },
    EntryPoint { name: "padding_108010f", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_private_data))", padding: 4 },
    EntryPoint { name: "vkCmdSetSampleLocationsEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_sample_locations)", padding: 0 },
    EntryPoint { name: "padding_26f9079f", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_sample_locations))", padding: 1 },
    EntryPoint { name: "vkGetShaderModuleCreateInfoIdentifierEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_shader_module_identifier)", padding: 0 },
    EntryPoint { name: "vkGetShaderModuleIdentifierEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_shader_module_identifier)", padding: 0 },
    EntryPoint { name: "padding_e10c8f86", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_shader_module_identifier))", padding: 2 },
    EntryPoint { name: "vkCmdBindShadersEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_shader_object)", padding: 0 },
    EntryPoint { name: "vkCreateShadersEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_shader_object)", padding: 0 },
    EntryPoint { name: "vkDestroyShaderEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_shader_object)", padding: 0 },
    EntryPoint { name: "vkGetShaderBinaryDataEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_shader_object)", padding: 0 },
    EntryPoint { name: "padding_374f3e18", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_shader_object))", padding: 4 },
    EntryPoint { name: "vkReleaseSwapchainImagesEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_swapchain_maintenance1)", padding: 0 },
    EntryPoint { name: "padding_ea55bf74", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_swapchain_maintenance1))", padding: 1 },
    EntryPoint { name: "vkCmdBeginQueryIndexedEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_transform_feedback)", padding: 0 },
    EntryPoint { name: "vkCmdBeginTransformFeedbackEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_transform_feedback)", padding: 0 },
    EntryPoint { name: "vkCmdBindTransformFeedbackBuffersEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_transform_feedback)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndirectByteCountEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_transform_feedback)", padding: 0 },
    EntryPoint { name: "vkCmdEndQueryIndexedEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_transform_feedback)", padding: 0 },
    EntryPoint { name: "vkCmdEndTransformFeedbackEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_transform_feedback)", padding: 0 },
    EntryPoint { name: "padding_36980658", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_transform_feedback))", padding: 6 },
    EntryPoint { name: "vkCreateValidationCacheEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_validation_cache)", padding: 0 },
    EntryPoint { name: "vkDestroyValidationCacheEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_validation_cache)", padding: 0 },
    EntryPoint { name: "vkGetValidationCacheDataEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_validation_cache)", padding: 0 },
    EntryPoint { name: "vkMergeValidationCachesEXT", kind: EntryKind::DeviceTable, guard: "defined(VK_EXT_validation_cache)", padding: 0 },
    EntryPoint { name: "padding_b4f2df29", kind: EntryKind::Padding, guard: "!(defined(VK_EXT_validation_cache))", padding: 4 },
    EntryPoint { name: "vkCreateBufferCollectionFUCHSIA", kind: EntryKind::DeviceTable, guard: "defined(VK_FUCHSIA_buffer_collection)", padding: 0 },
    EntryPoint { name: "vkDestroyBufferCollectionFUCHSIA", kind: EntryKind::DeviceTable, guard: "defined(VK_FUCHSIA_buffer_collection)", padding: 0 },
    EntryPoint { name: "vkGetBufferCollectionPropertiesFUCHSIA", kind: EntryKind::DeviceTable, guard: "defined(VK_FUCHSIA_buffer_collection)", padding: 0 },
    EntryPoint { name: "vkSetBufferCollectionBufferConstraintsFUCHSIA", kind: EntryKind::DeviceTable, guard: "defined(VK_FUCHSIA_buffer_collection)", padding: 0 },
    EntryPoint { name: "vkSetBufferCollectionImageConstraintsFUCHSIA", kind: EntryKind::DeviceTable, guard: "defined(VK_FUCHSIA_buffer_collection)", padding: 0 },
    EntryPoint { name: "padding_8eaa27bc", kind: EntryKind::Padding, guard: "!(defined(VK_FUCHSIA_buffer_collection))", padding: 5 },
    EntryPoint { name: "vkGetMemoryZirconHandleFUCHSIA", kind: EntryKind::DeviceTable, guard: "defined(VK_FUCHSIA_external_memory)", padding: 0 },
    EntryPoint { name: "vkGetMemoryZirconHandlePropertiesFUCHSIA", kind: EntryKind::DeviceTable, guard: "defined(VK_FUCHSIA_external_memory)", padding: 0 },
    EntryPoint { name: "padding_e3cb8a67", kind: EntryKind::Padding, guard: "!(defined(VK_FUCHSIA_external_memory))", padding: 2 },
    EntryPoint { name: "vkGetSemaphoreZirconHandleFUCHSIA", kind: EntryKind::DeviceTable, guard: "defined(VK_FUCHSIA_external_semaphore)", padding: 0 },
    EntryPoint { name: "vkImportSemaphoreZirconHandleFUCHSIA", kind: EntryKind::DeviceTable, guard: "defined(VK_FUCHSIA_external_semaphore)", padding: 0 },
    EntryPoint { name: "padding_3df6f656", kind: EntryKind::Padding, guard: "!(defined(VK_FUCHSIA_external_semaphore))", padding: 2 },
    EntryPoint { name: "vkGetPastPresentationTimingGOOGLE", kind: EntryKind::DeviceTable, guard: "defined(VK_GOOGLE_display_timing)", padding: 0 },
    EntryPoint { name: "vkGetRefreshCycleDurationGOOGLE", kind: EntryKind::DeviceTable, guard: "defined(VK_GOOGLE_display_timing)", padding: 0 },
    EntryPoint { name: "padding_2a6f50cd", kind: EntryKind::Padding, guard: "!(defined(VK_GOOGLE_display_timing))", padding: 2 },
    EntryPoint { name: "vkCmdDrawClusterHUAWEI", kind: EntryKind::DeviceTable, guard: "defined(VK_HUAWEI_cluster_culling_shader)", padding: 0 },
    EntryPoint { name: "vkCmdDrawClusterIndirectHUAWEI", kind: EntryKind::DeviceTable, guard: "defined(VK_HUAWEI_cluster_culling_shader)", padding: 0 },
    EntryPoint { name: "padding_75b97be6", kind: EntryKind::Padding, guard: "!(defined(VK_HUAWEI_cluster_culling_shader))", padding: 2 },
    EntryPoint { name: "vkCmdBindInvocationMaskHUAWEI", kind: EntryKind::DeviceTable, guard: "defined(VK_HUAWEI_invocation_mask)", padding: 0 },
    EntryPoint { name: "padding_c3a4569f", kind: EntryKind::Padding, guard: "!(defined(VK_HUAWEI_invocation_mask))", padding: 1 },
    EntryPoint { name: "vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI", kind: EntryKind::DeviceTable, guard: "defined(VK_HUAWEI_subpass_shading) && VK_HUAWEI_SUBPASS_SHADING_SPEC_VERSION >= 2", padding: 0 },
    EntryPoint { name: "padding_2e923f32", kind: EntryKind::Padding, guard: "!(defined(VK_HUAWEI_subpass_shading) && VK_HUAWEI_SUBPASS_SHADING_SPEC_VERSION >= 2)", padding: 1 },
    EntryPoint { name: "vkCmdSubpassShadingHUAWEI", kind: EntryKind::DeviceTable, guard: "defined(VK_HUAWEI_subpass_shading)", padding: 0 },
    EntryPoint { name: "padding_f766fdf5", kind: EntryKind::Padding, guard: "!(defined(VK_HUAWEI_subpass_shading))", padding: 1 },
    EntryPoint { name: "vkAcquirePerformanceConfigurationINTEL", kind: EntryKind::DeviceTable, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkCmdSetPerformanceMarkerINTEL", kind: EntryKind::DeviceTable, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkCmdSetPerformanceOverrideINTEL", kind: EntryKind::DeviceTable, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkCmdSetPerformanceStreamMarkerINTEL", kind: EntryKind::DeviceTable, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkGetPerformanceParameterINTEL", kind: EntryKind::DeviceTable, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkInitializePerformanceApiINTEL", kind: EntryKind::DeviceTable, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkQueueSetPerformanceConfigurationINTEL", kind: EntryKind::DeviceTable, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkReleasePerformanceConfigurationINTEL", kind: EntryKind::DeviceTable, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkUninitializePerformanceApiINTEL", kind: EntryKind::DeviceTable, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "padding_495a0a0b", kind: EntryKind::Padding, guard: "!(defined(VK_INTEL_performance_query))", padding: 9 },
    EntryPoint { name: "vkBuildAccelerationStructuresKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCmdBuildAccelerationStructuresIndirectKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCmdBuildAccelerationStructuresKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCmdCopyAccelerationStructureKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCmdCopyAccelerationStructureToMemoryKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCmdCopyMemoryToAccelerationStructureKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCmdWriteAccelerationStructuresPropertiesKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCopyAccelerationStructureKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCopyAccelerationStructureToMemoryKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCopyMemoryToAccelerationStructureKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCreateAccelerationStructureKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkDestroyAccelerationStructureKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkGetAccelerationStructureBuildSizesKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkGetAccelerationStructureDeviceAddressKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkGetDeviceAccelerationStructureCompatibilityKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkWriteAccelerationStructuresPropertiesKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "padding_5a999b78", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_acceleration_structure))", padding: 16 },
    EntryPoint { name: "vkBindBufferMemory2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_bind_memory2)", padding: 0 },
    EntryPoint { name: "vkBindImageMemory2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_bind_memory2)", padding: 0 },
    EntryPoint { name: "padding_ed8481f5", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_bind_memory2))", padding: 2 },
    EntryPoint { name: "vkGetBufferDeviceAddressKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_buffer_device_address)", padding: 0 },
    EntryPoint { name: "vkGetBufferOpaqueCaptureAddressKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_buffer_device_address)", padding: 0 },
    EntryPoint { name: "vkGetDeviceMemoryOpaqueCaptureAddressKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_buffer_device_address)", padding: 0 },
    EntryPoint { name: "padding_178fdf81", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_buffer_device_address))", padding: 3 },
    EntryPoint { name: "vkGetCalibratedTimestampsKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_calibrated_timestamps)", padding: 0 },
    EntryPoint { name: "padding_8fd6f40d", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_calibrated_timestamps))", padding: 1 },
    EntryPoint { name: "vkCmdBlitImage2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_copy_commands2)", padding: 0 },
    EntryPoint { name: "vkCmdCopyBuffer2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_copy_commands2)", padding: 0 },
    EntryPoint { name: "vkCmdCopyBufferToImage2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_copy_commands2)", padding: 0 },
    EntryPoint { name: "vkCmdCopyImage2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_copy_commands2)", padding: 0 },
    EntryPoint { name: "vkCmdCopyImageToBuffer2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_copy_commands2)", padding: 0 },
    EntryPoint { name: "vkCmdResolveImage2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_copy_commands2)", padding: 0 },
    EntryPoint { name: "padding_4c841ff2", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_copy_commands2))", padding: 6 },
    EntryPoint { name: "vkCmdBeginRenderPass2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_create_renderpass2)", padding: 0 },
    EntryPoint { name: "vkCmdEndRenderPass2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_create_renderpass2)", padding: 0 },
    EntryPoint { name: "vkCmdNextSubpass2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_create_renderpass2)", padding: 0 },
    EntryPoint { name: "vkCreateRenderPass2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_create_renderpass2)", padding: 0 },
    EntryPoint { name: "padding_2a0a8727", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_create_renderpass2))", padding: 4 },
    EntryPoint { name: "vkCreateDeferredOperationKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_deferred_host_operations)", padding: 0 },
    EntryPoint { name: "vkDeferredOperationJoinKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_deferred_host_operations)", padding: 0 },
    EntryPoint { name: "vkDestroyDeferredOperationKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_deferred_host_operations)", padding: 0 },
    EntryPoint { name: "vkGetDeferredOperationMaxConcurrencyKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_deferred_host_operations)", padding: 0 },
    EntryPoint { name: "vkGetDeferredOperationResultKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_deferred_host_operations)", padding: 0 },
    EntryPoint { name: "padding_346287bb", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_deferred_host_operations))", padding: 5 },
    EntryPoint { name: "vkCreateDescriptorUpdateTemplateKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_descriptor_update_template)", padding: 0 },
    EntryPoint { name: "vkDestroyDescriptorUpdateTemplateKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_descriptor_update_template)", padding: 0 },
    EntryPoint { name: "vkUpdateDescriptorSetWithTemplateKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_descriptor_update_template)", padding: 0 },
    EntryPoint { name: "padding_3d63aec0", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_descriptor_update_template))", padding: 3 },
    EntryPoint { name: "vkCmdDispatchBaseKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_device_group)", padding: 0 },
    EntryPoint { name: "vkCmdSetDeviceMaskKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_device_group)", padding: 0 },
    EntryPoint { name: "vkGetDeviceGroupPeerMemoryFeaturesKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_device_group)", padding: 0 },
    EntryPoint { name: "padding_5ebe16bd", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_device_group))", padding: 3 },
    EntryPoint { name: "vkCreateSharedSwapchainsKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_display_swapchain)", padding: 0 },
    EntryPoint { name: "padding_12099367", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_display_swapchain))", padding: 1 },
    EntryPoint { name: "vkCmdDrawIndexedIndirectCountKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_draw_indirect_count)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndirectCountKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_draw_indirect_count)", padding: 0 },
    EntryPoint { name: "padding_7b5bc4c1", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_draw_indirect_count))", padding: 2 },
    EntryPoint { name: "vkCmdBeginRenderingKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_dynamic_rendering)", padding: 0 },
    EntryPoint { name: "vkCmdEndRenderingKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_dynamic_rendering)", padding: 0 },
    EntryPoint { name: "padding_b80f75a5", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_dynamic_rendering))", padding: 2 },
    EntryPoint { name: "vkCmdSetRenderingAttachmentLocationsKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_dynamic_rendering_local_read)", padding: 0 },
    EntryPoint { name: "vkCmdSetRenderingInputAttachmentIndicesKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_dynamic_rendering_local_read)", padding: 0 },
    EntryPoint { name: "padding_b1510532", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_dynamic_rendering_local_read))", padding: 2 },
    EntryPoint { name: "vkGetFenceFdKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_external_fence_fd)", padding: 0 },
    EntryPoint { name: "vkImportFenceFdKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_external_fence_fd)", padding: 0 },
    EntryPoint { name: "padding_a2c787d5", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_external_fence_fd))", padding: 2 },
    EntryPoint { name: "vkGetFenceWin32HandleKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_external_fence_win32)", padding: 0 },
    EntryPoint { name: "vkImportFenceWin32HandleKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_external_fence_win32)", padding: 0 },
    EntryPoint { name: "padding_55d8e6a9", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_external_fence_win32))", padding: 2 },
    EntryPoint { name: "vkGetMemoryFdKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_external_memory_fd)", padding: 0 },
    EntryPoint { name: "vkGetMemoryFdPropertiesKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_external_memory_fd)", padding: 0 },
    EntryPoint { name: "padding_982d9e19", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_external_memory_fd))", padding: 2 },
    EntryPoint { name: "vkGetMemoryWin32HandleKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_external_memory_win32)", padding: 0 },
    EntryPoint { name: "vkGetMemoryWin32HandlePropertiesKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_external_memory_win32)", padding: 0 },
    EntryPoint { name: "padding_4af9e25a", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_external_memory_win32))", padding: 2 },
    EntryPoint { name: "vkGetSemaphoreFdKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_external_semaphore_fd)", padding: 0 },
    EntryPoint { name: "vkImportSemaphoreFdKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_external_semaphore_fd)", padding: 0 },
    EntryPoint { name: "padding_2237b7cf", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_external_semaphore_fd))", padding: 2 },
    EntryPoint { name: "vkGetSemaphoreWin32HandleKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_external_semaphore_win32)", padding: 0 },
    EntryPoint { name: "vkImportSemaphoreWin32HandleKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_external_semaphore_win32)", padding: 0 },
    EntryPoint { name: "padding_c18dea52", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_external_semaphore_win32))", padding: 2 },
    EntryPoint { name: "vkCmdSetFragmentShadingRateKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_fragment_shading_rate)", padding: 0 },
    EntryPoint { name: "padding_f91b0a90", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_fragment_shading_rate))", padding: 1 },
    EntryPoint { name: "vkGetBufferMemoryRequirements2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_get_memory_requirements2)", padding: 0 },
    EntryPoint { name: "vkGetImageMemoryRequirements2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_get_memory_requirements2)", padding: 0 },
    EntryPoint { name: "vkGetImageSparseMemoryRequirements2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_get_memory_requirements2)", padding: 0 },
    EntryPoint { name: "padding_79d9c5c4", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_get_memory_requirements2))", padding: 3 },
    EntryPoint { name: "vkCmdSetLineStippleKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_line_rasterization)", padding: 0 },
    EntryPoint { name: "padding_83c2939", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_line_rasterization))", padding: 1 },
    EntryPoint { name: "vkTrimCommandPoolKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_maintenance1)", padding: 0 },
    EntryPoint { name: "padding_4b372c56", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_maintenance1))", padding: 1 },
    EntryPoint { name: "vkGetDescriptorSetLayoutSupportKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_maintenance3)", padding: 0 },
    EntryPoint { name: "padding_5ea7858d", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_maintenance3))", padding: 1 },
    EntryPoint { name: "vkGetDeviceBufferMemoryRequirementsKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_maintenance4)", padding: 0 },
    EntryPoint { name: "vkGetDeviceImageMemoryRequirementsKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_maintenance4)", padding: 0 },
    EntryPoint { name: "vkGetDeviceImageSparseMemoryRequirementsKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_maintenance4)", padding: 0 },
    EntryPoint { name: "padding_8e2d4198", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_maintenance4))", padding: 3 },
    EntryPoint { name: "vkCmdBindIndexBuffer2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_maintenance5)", padding: 0 },
    EntryPoint { name: "vkGetDeviceImageSubresourceLayoutKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_maintenance5)", padding: 0 },
    EntryPoint { name: "vkGetImageSubresourceLayout2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_maintenance5)", padding: 0 },
    EntryPoint { name: "vkGetRenderingAreaGranularityKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_maintenance5)", padding: 0 },
    EntryPoint { name: "padding_37040339", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_maintenance5))", padding: 4 },
    EntryPoint { name: "vkCmdBindDescriptorSets2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_maintenance6)", padding: 0 },
    EntryPoint { name: "vkCmdPushConstants2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_maintenance6)", padding: 0 },
    EntryPoint { name: "padding_442955d8", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_maintenance6))", padding: 2 },
    EntryPoint { name: "vkCmdPushDescriptorSet2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_maintenance6) && defined(VK_KHR_push_descriptor)", padding: 0 },
    EntryPoint { name: "vkCmdPushDescriptorSetWithTemplate2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_maintenance6) && defined(VK_KHR_push_descriptor)", padding: 0 },
    EntryPoint { name: "padding_80e8513f", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_maintenance6) && defined(VK_KHR_push_descriptor))", padding: 2 },
    EntryPoint { name: "vkCmdBindDescriptorBufferEmbeddedSamplers2EXT", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_maintenance6) && defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkCmdSetDescriptorBufferOffsets2EXT", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_maintenance6) && defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "padding_2816b9cd", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_maintenance6) && defined(VK_EXT_descriptor_buffer))", padding: 2 },
    EntryPoint { name: "vkMapMemory2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_map_memory2)", padding: 0 },
    EntryPoint { name: "vkUnmapMemory2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_map_memory2)", padding: 0 },
    EntryPoint { name: "padding_5a6d8986", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_map_memory2))", padding: 2 },
    EntryPoint { name: "vkAcquireProfilingLockKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_performance_query)", padding: 0 },
    EntryPoint { name: "vkReleaseProfilingLockKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_performance_query)", padding: 0 },
    EntryPoint { name: "padding_76f2673b", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_performance_query))", padding: 2 },
    EntryPoint { name: "vkCreatePipelineBinariesKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_pipeline_binary)", padding: 0 },
    EntryPoint { name: "vkDestroyPipelineBinaryKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_pipeline_binary)", padding: 0 },
    EntryPoint { name: "vkGetPipelineBinaryDataKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_pipeline_binary)", padding: 0 },
    EntryPoint { name: "vkGetPipelineKeyKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_pipeline_binary)", padding: 0 },
    EntryPoint { name: "vkReleaseCapturedPipelineDataKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_pipeline_binary)", padding: 0 },
    EntryPoint { name: "padding_65232810", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_pipeline_binary))", padding: 5 },
    EntryPoint { name: "vkGetPipelineExecutableInternalRepresentationsKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_pipeline_executable_properties)", padding: 0 },
    EntryPoint { name: "vkGetPipelineExecutablePropertiesKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_pipeline_executable_properties)", padding: 0 },
    EntryPoint { name: "vkGetPipelineExecutableStatisticsKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_pipeline_executable_properties)", padding: 0 },
    EntryPoint { name: "padding_f7629b1e", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_pipeline_executable_properties))", padding: 3 },
    EntryPoint { name: "vkWaitForPresentKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_present_wait)", padding: 0 },
    EntryPoint { name: "padding_b16cbe03", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_present_wait))", padding: 1 },
    EntryPoint { name: "vkWaitForPresent2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_present_wait2)", padding: 0 },
    EntryPoint { name: "padding_7401483a", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_present_wait2))", padding: 1 },
    EntryPoint { name: "vkCmdPushDescriptorSetKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_push_descriptor)", padding: 0 },
    EntryPoint { name: "padding_8f7712ad", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_push_descriptor))", padding: 1 },
    EntryPoint { name: "vkCmdTraceRaysIndirect2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_ray_tracing_maintenance1) && defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "padding_dd5f9b4a", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_ray_tracing_maintenance1) && defined(VK_KHR_ray_tracing_pipeline))", padding: 1 },
    EntryPoint { name: "vkCmdSetRayTracingPipelineStackSizeKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "vkCmdTraceRaysIndirectKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "vkCmdTraceRaysKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "vkCreateRayTracingPipelinesKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "vkGetRayTracingCaptureReplayShaderGroupHandlesKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "vkGetRayTracingShaderGroupHandlesKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "vkGetRayTracingShaderGroupStackSizeKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "padding_af99aedc", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_ray_tracing_pipeline))", padding: 7 },
    EntryPoint { name: "vkCreateSamplerYcbcrConversionKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_sampler_ycbcr_conversion)", padding: 0 },
    EntryPoint { name: "vkDestroySamplerYcbcrConversionKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_sampler_ycbcr_conversion)", padding: 0 },
    EntryPoint { name: "padding_88e61b30", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_sampler_ycbcr_conversion))", padding: 2 },
    EntryPoint { name: "vkGetSwapchainStatusKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_shared_presentable_image)", padding: 0 },
    EntryPoint { name: "padding_1ff3379", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_shared_presentable_image))", padding: 1 },
    EntryPoint { name: "vkAcquireNextImageKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_swapchain)", padding: 0 },
    EntryPoint { name: "vkCreateSwapchainKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_swapchain)", padding: 0 },
    EntryPoint { name: "vkDestroySwapchainKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_swapchain)", padding: 0 },
    EntryPoint { name: "vkGetSwapchainImagesKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_swapchain)", padding: 0 },
    EntryPoint { name: "vkQueuePresentKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_swapchain)", padding: 0 },
    EntryPoint { name: "padding_a1de893b", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_swapchain))", padding: 5 },
    EntryPoint { name: "vkReleaseSwapchainImagesKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_swapchain_maintenance1)", padding: 0 },
    EntryPoint { name: "padding_e032d5c4", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_swapchain_maintenance1))", padding: 1 },
    EntryPoint { name: "vkCmdPipelineBarrier2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_synchronization2)", padding: 0 },
    EntryPoint { name: "vkCmdResetEvent2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_synchronization2)", padding: 0 },
    EntryPoint { name: "vkCmdSetEvent2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_synchronization2)", padding: 0 },
    EntryPoint { name: "vkCmdWaitEvents2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_synchronization2)", padding: 0 },
    EntryPoint { name: "vkCmdWriteTimestamp2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_synchronization2)", padding: 0 },
    EntryPoint { name: "vkQueueSubmit2KHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_synchronization2)", padding: 0 },
    EntryPoint { name: "padding_e85bf128", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_synchronization2))", padding: 6 },
    EntryPoint { name: "vkGetSemaphoreCounterValueKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_timeline_semaphore)", padding: 0 },
    EntryPoint { name: "vkSignalSemaphoreKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_timeline_semaphore)", padding: 0 },
    EntryPoint { name: "vkWaitSemaphoresKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_timeline_semaphore)", padding: 0 },
    EntryPoint { name: "padding_c799d931", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_timeline_semaphore))", padding: 3 },
    EntryPoint { name: "vkCmdDecodeVideoKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_video_decode_queue)", padding: 0 },
    EntryPoint { name: "padding_7a7cc7ad", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_video_decode_queue))", padding: 1 },
    EntryPoint { name: "vkCmdEncodeVideoKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_video_encode_queue)", padding: 0 },
    EntryPoint { name: "vkGetEncodedVideoSessionParametersKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_video_encode_queue)", padding: 0 },
    EntryPoint { name: "padding_f2997fb4", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_video_encode_queue))", padding: 2 },
    EntryPoint { name: "vkBindVideoSessionMemoryKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkCmdBeginVideoCodingKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkCmdControlVideoCodingKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkCmdEndVideoCodingKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkCreateVideoSessionKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkCreateVideoSessionParametersKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkDestroyVideoSessionKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkDestroyVideoSessionParametersKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkGetVideoSessionMemoryRequirementsKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkUpdateVideoSessionParametersKHR", kind: EntryKind::DeviceTable, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "padding_98fb7016", kind: EntryKind::Padding, guard: "!(defined(VK_KHR_video_queue))", padding: 10 },
    EntryPoint { name: "vkCmdCuLaunchKernelNVX", kind: EntryKind::DeviceTable, guard: "defined(VK_NVX_binary_import)", padding: 0 },
    EntryPoint { name: "vkCreateCuFunctionNVX", kind: EntryKind::DeviceTable, guard: "defined(VK_NVX_binary_import)", padding: 0 },
    EntryPoint { name: "vkCreateCuModuleNVX", kind: EntryKind::DeviceTable, guard: "defined(VK_NVX_binary_import)", padding: 0 },
    EntryPoint { name: "vkDestroyCuFunctionNVX", kind: EntryKind::DeviceTable, guard: "defined(VK_NVX_binary_import)", padding: 0 },
    EntryPoint { name: "vkDestroyCuModuleNVX", kind: EntryKind::DeviceTable, guard: "defined(VK_NVX_binary_import)", padding: 0 },
    EntryPoint { name: "padding_eb54309b", kind: EntryKind::Padding, guard: "!(defined(VK_NVX_binary_import))", padding: 5 },
    EntryPoint { name: "vkGetImageViewHandleNVX", kind: EntryKind::DeviceTable, guard: "defined(VK_NVX_image_view_handle)", padding: 0 },
    EntryPoint { name: "padding_887f6736", kind: EntryKind::Padding, guard: "!(defined(VK_NVX_image_view_handle))", padding: 1 },
    EntryPoint { name: "vkGetImageViewHandle64NVX", kind: EntryKind::DeviceTable, guard: "defined(VK_NVX_image_view_handle) && VK_NVX_IMAGE_VIEW_HANDLE_SPEC_VERSION >= 3", padding: 0 },
    EntryPoint { name: "padding_64ad40e2", kind: EntryKind::Padding, guard: "!(defined(VK_NVX_image_view_handle) && VK_NVX_IMAGE_VIEW_HANDLE_SPEC_VERSION >= 3)", padding: 1 },
    EntryPoint { name: "vkGetImageViewAddressNVX", kind: EntryKind::DeviceTable, guard: "defined(VK_NVX_image_view_handle) && VK_NVX_IMAGE_VIEW_HANDLE_SPEC_VERSION >= 2", padding: 0 },
    EntryPoint { name: "padding_d290479a", kind: EntryKind::Padding, guard: "!(defined(VK_NVX_image_view_handle) && VK_NVX_IMAGE_VIEW_HANDLE_SPEC_VERSION >= 2)", padding: 1 },
    EntryPoint { name: "vkCmdSetViewportWScalingNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_clip_space_w_scaling)", padding: 0 },
    EntryPoint { name: "padding_88d7eb2e", kind: EntryKind::Padding, guard: "!(defined(VK_NV_clip_space_w_scaling))", padding: 1 },
    EntryPoint { name: "vkCmdBuildClusterAccelerationStructureIndirectNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_cluster_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkGetClusterAccelerationStructureBuildSizesNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_cluster_acceleration_structure)", padding: 0 },
    EntryPoint { name: "padding_60e35395", kind: EntryKind::Padding, guard: "!(defined(VK_NV_cluster_acceleration_structure))", padding: 2 },
    EntryPoint { name: "vkCmdConvertCooperativeVectorMatrixNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_cooperative_vector)", padding: 0 },
    EntryPoint { name: "vkConvertCooperativeVectorMatrixNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_cooperative_vector)", padding: 0 },
    EntryPoint { name: "padding_f4a887d0", kind: EntryKind::Padding, guard: "!(defined(VK_NV_cooperative_vector))", padding: 2 },
    EntryPoint { name: "vkCmdCopyMemoryIndirectNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_copy_memory_indirect)", padding: 0 },
    EntryPoint { name: "vkCmdCopyMemoryToImageIndirectNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_copy_memory_indirect)", padding: 0 },
    EntryPoint { name: "padding_9536230e", kind: EntryKind::Padding, guard: "!(defined(VK_NV_copy_memory_indirect))", padding: 2 },
    EntryPoint { name: "vkCmdCudaLaunchKernelNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_cuda_kernel_launch)", padding: 0 },
    EntryPoint { name: "vkCreateCudaFunctionNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_cuda_kernel_launch)", padding: 0 },
    EntryPoint { name: "vkCreateCudaModuleNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_cuda_kernel_launch)", padding: 0 },
    EntryPoint { name: "vkDestroyCudaFunctionNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_cuda_kernel_launch)", padding: 0 },
    EntryPoint { name: "vkDestroyCudaModuleNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_cuda_kernel_launch)", padding: 0 },
    EntryPoint { name: "vkGetCudaModuleCacheNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_cuda_kernel_launch)", padding: 0 },
    EntryPoint { name: "padding_2eabdf3b", kind: EntryKind::Padding, guard: "!(defined(VK_NV_cuda_kernel_launch))", padding: 6 },
    EntryPoint { name: "vkCmdSetCheckpointNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_device_diagnostic_checkpoints)", padding: 0 },
    EntryPoint { name: "vkGetQueueCheckpointDataNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_device_diagnostic_checkpoints)", padding: 0 },
    EntryPoint { name: "padding_adaa5a21", kind: EntryKind::Padding, guard: "!(defined(VK_NV_device_diagnostic_checkpoints))", padding: 2 },
    EntryPoint { name: "vkGetQueueCheckpointData2NV", kind: EntryKind::DeviceTable, guard: "(defined(VK_NV_device_diagnostic_checkpoints) && (defined(VK_VERSION_1_3) || defined(VK_KHR_synchronization2)))", padding: 0 },
    EntryPoint { name: "padding_c776633d", kind: EntryKind::Padding, guard: "!(defined(VK_NV_device_diagnostic_checkpoints) && (defined(VK_VERSION_1_3) || defined(VK_KHR_synchronization2)))", padding: 1 },
    EntryPoint { name: "vkCmdBindPipelineShaderGroupNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkCmdExecuteGeneratedCommandsNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkCmdPreprocessGeneratedCommandsNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkCreateIndirectCommandsLayoutNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkDestroyIndirectCommandsLayoutNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkGetGeneratedCommandsMemoryRequirementsNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_device_generated_commands)", padding: 0 },
    EntryPoint { name: "padding_4c7e4395", kind: EntryKind::Padding, guard: "!(defined(VK_NV_device_generated_commands))", padding: 6 },
    EntryPoint { name: "vkCmdUpdatePipelineIndirectBufferNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_device_generated_commands_compute)", padding: 0 },
    EntryPoint { name: "vkGetPipelineIndirectDeviceAddressNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_device_generated_commands_compute)", padding: 0 },
    EntryPoint { name: "vkGetPipelineIndirectMemoryRequirementsNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_device_generated_commands_compute)", padding: 0 },
    EntryPoint { name: "padding_5195094c", kind: EntryKind::Padding, guard: "!(defined(VK_NV_device_generated_commands_compute))", padding: 3 },
    EntryPoint { name: "vkCreateExternalComputeQueueNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_external_compute_queue)", padding: 0 },
    EntryPoint { name: "vkDestroyExternalComputeQueueNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_external_compute_queue)", padding: 0 },
    EntryPoint { name: "vkGetExternalComputeQueueDataNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_external_compute_queue)", padding: 0 },
    EntryPoint { name: "padding_4f947e0b", kind: EntryKind::Padding, guard: "!(defined(VK_NV_external_compute_queue))", padding: 3 },
    EntryPoint { name: "vkGetMemoryRemoteAddressNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_external_memory_rdma)", padding: 0 },
    EntryPoint { name: "padding_920e405", kind: EntryKind::Padding, guard: "!(defined(VK_NV_external_memory_rdma))", padding: 1 },
    EntryPoint { name: "vkGetMemoryWin32HandleNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_external_memory_win32)", padding: 0 },
    EntryPoint { name: "padding_c13d6f3a", kind: EntryKind::Padding, guard: "!(defined(VK_NV_external_memory_win32))", padding: 1 },
    EntryPoint { name: "vkCmdSetFragmentShadingRateEnumNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_fragment_shading_rate_enums)", padding: 0 },
    EntryPoint { name: "padding_4979ca14", kind: EntryKind::Padding, guard: "!(defined(VK_NV_fragment_shading_rate_enums))", padding: 1 },
    EntryPoint { name: "vkGetLatencyTimingsNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_low_latency2)", padding: 0 },
    EntryPoint { name: "vkLatencySleepNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_low_latency2)", padding: 0 },
    EntryPoint { name: "vkQueueNotifyOutOfBandNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_low_latency2)", padding: 0 },
    EntryPoint { name: "vkSetLatencyMarkerNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_low_latency2)", padding: 0 },
    EntryPoint { name: "vkSetLatencySleepModeNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_low_latency2)", padding: 0 },
    EntryPoint { name: "padding_fabf8b19", kind: EntryKind::Padding, guard: "!(defined(VK_NV_low_latency2))", padding: 5 },
    EntryPoint { name: "vkCmdDecompressMemoryIndirectCountNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_memory_decompression)", padding: 0 },
    EntryPoint { name: "vkCmdDecompressMemoryNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_memory_decompression)", padding: 0 },
    EntryPoint { name: "padding_706009", kind: EntryKind::Padding, guard: "!(defined(VK_NV_memory_decompression))", padding: 2 },
    EntryPoint { name: "vkCmdDrawMeshTasksIndirectNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_mesh_shader)", padding: 0 },
    EntryPoint { name: "vkCmdDrawMeshTasksNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_mesh_shader)", padding: 0 },
    EntryPoint { name: "padding_ac232758", kind: EntryKind::Padding, guard: "!(defined(VK_NV_mesh_shader))", padding: 2 },
    EntryPoint { name: "vkCmdDrawMeshTasksIndirectCountNV", kind: EntryKind::DeviceTable, guard: "(defined(VK_NV_mesh_shader) && (defined(VK_KHR_draw_indirect_count) || defined(VK_VERSION_1_2)))", padding: 0 },
    EntryPoint { name: "padding_53495be7", kind: EntryKind::Padding, guard: "!(defined(VK_NV_mesh_shader) && (defined(VK_KHR_draw_indirect_count) || defined(VK_VERSION_1_2)))", padding: 1 },
    EntryPoint { name: "vkBindOpticalFlowSessionImageNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_optical_flow)", padding: 0 },
    EntryPoint { name: "vkCmdOpticalFlowExecuteNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_optical_flow)", padding: 0 },
    EntryPoint { name: "vkCreateOpticalFlowSessionNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_optical_flow)", padding: 0 },
    EntryPoint { name: "vkDestroyOpticalFlowSessionNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_optical_flow)", padding: 0 },
    EntryPoint { name: "padding_f67571eb", kind: EntryKind::Padding, guard: "!(defined(VK_NV_optical_flow))", padding: 4 },
    EntryPoint { name: "vkCmdBuildPartitionedAccelerationStructuresNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_partitioned_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkGetPartitionedAccelerationStructuresBuildSizesNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_partitioned_acceleration_structure)", padding: 0 },
    EntryPoint { name: "padding_d27c8c6d", kind: EntryKind::Padding, guard: "!(defined(VK_NV_partitioned_acceleration_structure))", padding: 2 },
    EntryPoint { name: "vkBindAccelerationStructureMemoryNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkCmdBuildAccelerationStructureNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkCmdCopyAccelerationStructureNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkCmdTraceRaysNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkCmdWriteAccelerationStructuresPropertiesNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkCompileDeferredNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkCreateAccelerationStructureNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkCreateRayTracingPipelinesNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkDestroyAccelerationStructureNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkGetAccelerationStructureHandleNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkGetAccelerationStructureMemoryRequirementsNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkGetRayTracingShaderGroupHandlesNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "padding_feefbeac", kind: EntryKind::Padding, guard: "!(defined(VK_NV_ray_tracing))", padding: 12 },
    EntryPoint { name: "vkCmdSetExclusiveScissorEnableNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_scissor_exclusive) && VK_NV_SCISSOR_EXCLUSIVE_SPEC_VERSION >= 2", padding: 0 },
    EntryPoint { name: "padding_e3c24f80", kind: EntryKind::Padding, guard: "!(defined(VK_NV_scissor_exclusive) && VK_NV_SCISSOR_EXCLUSIVE_SPEC_VERSION >= 2)", padding: 1 },
    EntryPoint { name: "vkCmdSetExclusiveScissorNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_scissor_exclusive)", padding: 0 },
    EntryPoint { name: "padding_8e88d86c", kind: EntryKind::Padding, guard: "!(defined(VK_NV_scissor_exclusive))", padding: 1 },
    EntryPoint { name: "vkCmdBindShadingRateImageNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_shading_rate_image)", padding: 0 },
    EntryPoint { name: "vkCmdSetCoarseSampleOrderNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_shading_rate_image)", padding: 0 },
    EntryPoint { name: "vkCmdSetViewportShadingRatePaletteNV", kind: EntryKind::DeviceTable, guard: "defined(VK_NV_shading_rate_image)", padding: 0 },
    EntryPoint { name: "padding_92a0767f", kind: EntryKind::Padding, guard: "!(defined(VK_NV_shading_rate_image))", padding: 3 },
    EntryPoint { name: "vkCmdBindTileMemoryQCOM", kind: EntryKind::DeviceTable, guard: "defined(VK_QCOM_tile_memory_heap)", padding: 0 },
    EntryPoint { name: "padding_e2d55d04", kind: EntryKind::Padding, guard: "!(defined(VK_QCOM_tile_memory_heap))", padding: 1 },
    EntryPoint { name: "vkGetDynamicRenderingTilePropertiesQCOM", kind: EntryKind::DeviceTable, guard: "defined(VK_QCOM_tile_properties)", padding: 0 },
    EntryPoint { name: "vkGetFramebufferTilePropertiesQCOM", kind: EntryKind::DeviceTable, guard: "defined(VK_QCOM_tile_properties)", padding: 0 },
    EntryPoint { name: "padding_be12e32", kind: EntryKind::Padding, guard: "!(defined(VK_QCOM_tile_properties))", padding: 2 },
    EntryPoint { name: "vkCmdBeginPerTileExecutionQCOM", kind: EntryKind::DeviceTable, guard: "defined(VK_QCOM_tile_shading)", padding: 0 },
    EntryPoint { name: "vkCmdDispatchTileQCOM", kind: EntryKind::DeviceTable, guard: "defined(VK_QCOM_tile_shading)", padding: 0 },
    EntryPoint { name: "vkCmdEndPerTileExecutionQCOM", kind: EntryKind::DeviceTable, guard: "defined(VK_QCOM_tile_shading)", padding: 0 },
    EntryPoint { name: "padding_fcd9e1df", kind: EntryKind::Padding, guard: "!(defined(VK_QCOM_tile_shading))", padding: 3 },
    EntryPoint { name: "vkGetScreenBufferPropertiesQNX", kind: EntryKind::DeviceTable, guard: "defined(VK_QNX_external_memory_screen_buffer)", padding: 0 },
    EntryPoint { name: "padding_1c27735d", kind: EntryKind::Padding, guard: "!(defined(VK_QNX_external_memory_screen_buffer))", padding: 1 },
    EntryPoint { name: "vkGetDescriptorSetHostMappingVALVE", kind: EntryKind::DeviceTable, guard: "defined(VK_VALVE_descriptor_set_host_mapping)", padding: 0 },
    EntryPoint { name: "vkGetDescriptorSetLayoutHostMappingInfoVALVE", kind: EntryKind::DeviceTable, guard: "defined(VK_VALVE_descriptor_set_host_mapping)", padding: 0 },
    EntryPoint { name: "padding_fd71e4c6", kind: EntryKind::Padding, guard: "!(defined(VK_VALVE_descriptor_set_host_mapping))", padding: 2 },
    EntryPoint { name: "vkCmdSetDepthClampRangeEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_depth_clamp_control)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_depth_clamp_control)))", padding: 0 },
    EntryPoint { name: "padding_faa18a61", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_depth_clamp_control)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_depth_clamp_control)))", padding: 1 },
    EntryPoint { name: "vkCmdBindVertexBuffers2EXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetCullModeEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthBoundsTestEnableEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthCompareOpEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthTestEnableEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthWriteEnableEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetFrontFaceEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetPrimitiveTopologyEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetScissorWithCountEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetStencilOpEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetStencilTestEnableEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetViewportWithCountEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "padding_3e8c720f", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 12 },
    EntryPoint { name: "vkCmdSetDepthBiasEnableEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state2)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetLogicOpEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state2)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetPatchControlPointsEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state2)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetPrimitiveRestartEnableEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state2)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetRasterizerDiscardEnableEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state2)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "padding_b93e02a6", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state2)) || (defined(VK_EXT_shader_object)))", padding: 5 },
    EntryPoint { name: "vkCmdSetAlphaToCoverageEnableEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetAlphaToOneEnableEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetColorBlendEnableEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetColorBlendEquationEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetColorWriteMaskEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthClampEnableEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetLogicOpEnableEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetPolygonModeEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetRasterizationSamplesEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetSampleMaskEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "padding_ab566e7e", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 10 },
    EntryPoint { name: "vkCmdSetTessellationDomainOriginEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && (defined(VK_KHR_maintenance2) || defined(VK_VERSION_1_1))) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "padding_6730ed0c", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && (defined(VK_KHR_maintenance2) || defined(VK_VERSION_1_1))) || (defined(VK_EXT_shader_object)))", padding: 1 },
    EntryPoint { name: "vkCmdSetRasterizationStreamEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_transform_feedback)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_transform_feedback)))", padding: 0 },
    EntryPoint { name: "padding_d3ebb335", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_transform_feedback)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_transform_feedback)))", padding: 1 },
    EntryPoint { name: "vkCmdSetConservativeRasterizationModeEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_conservative_rasterization)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_conservative_rasterization)))", padding: 0 },
    EntryPoint { name: "vkCmdSetExtraPrimitiveOverestimationSizeEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_conservative_rasterization)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_conservative_rasterization)))", padding: 0 },
    EntryPoint { name: "padding_a21758f4", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_conservative_rasterization)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_conservative_rasterization)))", padding: 2 },
    EntryPoint { name: "vkCmdSetDepthClipEnableEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_depth_clip_enable)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_depth_clip_enable)))", padding: 0 },
    EntryPoint { name: "padding_a498a838", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_depth_clip_enable)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_depth_clip_enable)))", padding: 1 },
    EntryPoint { name: "vkCmdSetSampleLocationsEnableEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_sample_locations)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_sample_locations)))", padding: 0 },
    EntryPoint { name: "padding_67db38de", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_sample_locations)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_sample_locations)))", padding: 1 },
    EntryPoint { name: "vkCmdSetColorBlendAdvancedEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_blend_operation_advanced)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_blend_operation_advanced)))", padding: 0 },
    EntryPoint { name: "padding_fbea7481", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_blend_operation_advanced)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_blend_operation_advanced)))", padding: 1 },
    EntryPoint { name: "vkCmdSetProvokingVertexModeEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_provoking_vertex)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_provoking_vertex)))", padding: 0 },
    EntryPoint { name: "padding_3a8ec90e", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_provoking_vertex)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_provoking_vertex)))", padding: 1 },
    EntryPoint { name: "vkCmdSetLineRasterizationModeEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_line_rasterization)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_line_rasterization)))", padding: 0 },
    EntryPoint { name: "vkCmdSetLineStippleEnableEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_line_rasterization)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_line_rasterization)))", padding: 0 },
    EntryPoint { name: "padding_29cdb756", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_line_rasterization)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_line_rasterization)))", padding: 2 },
    EntryPoint { name: "vkCmdSetDepthClipNegativeOneToOneEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_depth_clip_control)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_depth_clip_control)))", padding: 0 },
    EntryPoint { name: "padding_815a7240", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_depth_clip_control)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_depth_clip_control)))", padding: 1 },
    EntryPoint { name: "vkCmdSetViewportWScalingEnableNV", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_clip_space_w_scaling)) || (defined(VK_EXT_shader_object) && defined(VK_NV_clip_space_w_scaling)))", padding: 0 },
    EntryPoint { name: "padding_d1f00511", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_clip_space_w_scaling)) || (defined(VK_EXT_shader_object) && defined(VK_NV_clip_space_w_scaling)))", padding: 1 },
    EntryPoint { name: "vkCmdSetViewportSwizzleNV", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_viewport_swizzle)) || (defined(VK_EXT_shader_object) && defined(VK_NV_viewport_swizzle)))", padding: 0 },
    EntryPoint { name: "padding_7a73d553", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_viewport_swizzle)) || (defined(VK_EXT_shader_object) && defined(VK_NV_viewport_swizzle)))", padding: 1 },
    EntryPoint { name: "vkCmdSetCoverageToColorEnableNV", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_fragment_coverage_to_color)) || (defined(VK_EXT_shader_object) && defined(VK_NV_fragment_coverage_to_color)))", padding: 0 },
    EntryPoint { name: "vkCmdSetCoverageToColorLocationNV", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_fragment_coverage_to_color)) || (defined(VK_EXT_shader_object) && defined(VK_NV_fragment_coverage_to_color)))", padding: 0 },
    EntryPoint { name: "padding_6045fb8c", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_fragment_coverage_to_color)) || (defined(VK_EXT_shader_object) && defined(VK_NV_fragment_coverage_to_color)))", padding: 2 },
    EntryPoint { name: "vkCmdSetCoverageModulationModeNV", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_framebuffer_mixed_samples)) || (defined(VK_EXT_shader_object) && defined(VK_NV_framebuffer_mixed_samples)))", padding: 0 },
    EntryPoint { name: "vkCmdSetCoverageModulationTableEnableNV", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_framebuffer_mixed_samples)) || (defined(VK_EXT_shader_object) && defined(VK_NV_framebuffer_mixed_samples)))", padding: 0 },
    EntryPoint { name: "vkCmdSetCoverageModulationTableNV", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_framebuffer_mixed_samples)) || (defined(VK_EXT_shader_object) && defined(VK_NV_framebuffer_mixed_samples)))", padding: 0 },
    EntryPoint { name: "padding_bdc35c80", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_framebuffer_mixed_samples)) || (defined(VK_EXT_shader_object) && defined(VK_NV_framebuffer_mixed_samples)))", padding: 3 },
    EntryPoint { name: "vkCmdSetShadingRateImageEnableNV", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_shading_rate_image)) || (defined(VK_EXT_shader_object) && defined(VK_NV_shading_rate_image)))", padding: 0 },
    EntryPoint { name: "padding_9a5cd6e8", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_shading_rate_image)) || (defined(VK_EXT_shader_object) && defined(VK_NV_shading_rate_image)))", padding: 1 },
    EntryPoint { name: "vkCmdSetRepresentativeFragmentTestEnableNV", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_representative_fragment_test)) || (defined(VK_EXT_shader_object) && defined(VK_NV_representative_fragment_test)))", padding: 0 },
    EntryPoint { name: "padding_3ee17e96", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_representative_fragment_test)) || (defined(VK_EXT_shader_object) && defined(VK_NV_representative_fragment_test)))", padding: 1 },
    EntryPoint { name: "vkCmdSetCoverageReductionModeNV", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_coverage_reduction_mode)) || (defined(VK_EXT_shader_object) && defined(VK_NV_coverage_reduction_mode)))", padding: 0 },
    EntryPoint { name: "padding_263d525a", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_coverage_reduction_mode)) || (defined(VK_EXT_shader_object) && defined(VK_NV_coverage_reduction_mode)))", padding: 1 },
    EntryPoint { name: "vkGetImageSubresourceLayout2EXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_host_image_copy)) || (defined(VK_EXT_image_compression_control)))", padding: 0 },
    EntryPoint { name: "padding_ecddace1", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_host_image_copy)) || (defined(VK_EXT_image_compression_control)))", padding: 1 },
    EntryPoint { name: "vkCmdSetVertexInputEXT", kind: EntryKind::DeviceTable, guard: "((defined(VK_EXT_shader_object)) || (defined(VK_EXT_vertex_input_dynamic_state)))", padding: 0 },
    EntryPoint { name: "padding_d83e1de1", kind: EntryKind::Padding, guard: "!((defined(VK_EXT_shader_object)) || (defined(VK_EXT_vertex_input_dynamic_state)))", padding: 1 },
    EntryPoint { name: "vkCmdPushDescriptorSetWithTemplateKHR", kind: EntryKind::DeviceTable, guard: "((defined(VK_KHR_descriptor_update_template) && defined(VK_KHR_push_descriptor)) || (defined(VK_KHR_push_descriptor) && (defined(VK_VERSION_1_1) || defined(VK_KHR_descriptor_update_template))))", padding: 0 },
    EntryPoint { name: "padding_60f8358a", kind: EntryKind::Padding, guard: "!((defined(VK_KHR_descriptor_update_template) && defined(VK_KHR_push_descriptor)) || (defined(VK_KHR_push_descriptor) && (defined(VK_VERSION_1_1) || defined(VK_KHR_descriptor_update_template))))", padding: 1 },
    EntryPoint { name: "vkGetDeviceGroupPresentCapabilitiesKHR", kind: EntryKind::DeviceTable, guard: "((defined(VK_KHR_device_group) && defined(VK_KHR_surface)) || (defined(VK_KHR_swapchain) && defined(VK_VERSION_1_1)))", padding: 0 },
    EntryPoint { name: "vkGetDeviceGroupSurfacePresentModesKHR", kind: EntryKind::DeviceTable, guard: "((defined(VK_KHR_device_group) && defined(VK_KHR_surface)) || (defined(VK_KHR_swapchain) && defined(VK_VERSION_1_1)))", padding: 0 },
    EntryPoint { name: "padding_460290c6", kind: EntryKind::Padding, guard: "!((defined(VK_KHR_device_group) && defined(VK_KHR_surface)) || (defined(VK_KHR_swapchain) && defined(VK_VERSION_1_1)))", padding: 2 },
    EntryPoint { name: "vkAcquireNextImage2KHR", kind: EntryKind::DeviceTable, guard: "((defined(VK_KHR_device_group) && defined(VK_KHR_swapchain)) || (defined(VK_KHR_swapchain) && defined(VK_VERSION_1_1)))", padding: 0 },
    EntryPoint { name: "padding_cffc198", kind: EntryKind::Padding, guard: "!((defined(VK_KHR_device_group) && defined(VK_KHR_swapchain)) || (defined(VK_KHR_swapchain) && defined(VK_VERSION_1_1)))", padding: 1 },
];

/// Global loader/instance prototypes in upstream order.
pub const GLOBAL_PROTOTYPES: &[EntryPoint] = &[
    EntryPoint { name: "vkCreateDevice", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateInstance", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyInstance", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkEnumerateDeviceExtensionProperties", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkEnumerateDeviceLayerProperties", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkEnumerateInstanceExtensionProperties", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkEnumerateInstanceLayerProperties", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkEnumeratePhysicalDevices", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetDeviceProcAddr", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetInstanceProcAddr", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceFeatures", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceFormatProperties", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceImageFormatProperties", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceMemoryProperties", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceProperties", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceQueueFamilyProperties", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceSparseImageFormatProperties", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkEnumerateInstanceVersion", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkEnumeratePhysicalDeviceGroups", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceExternalBufferProperties", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceExternalFenceProperties", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceExternalSemaphoreProperties", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceFeatures2", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceFormatProperties2", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceImageFormatProperties2", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceMemoryProperties2", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceProperties2", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceQueueFamilyProperties2", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceSparseImageFormatProperties2", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceToolProperties", kind: EntryKind::GlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceQueueFamilyDataGraphProcessingEnginePropertiesARM", kind: EntryKind::GlobalPrototype, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceQueueFamilyDataGraphPropertiesARM", kind: EntryKind::GlobalPrototype, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceExternalTensorPropertiesARM", kind: EntryKind::GlobalPrototype, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkAcquireDrmDisplayEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_acquire_drm_display)", padding: 0 },
    EntryPoint { name: "vkGetDrmDisplayEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_acquire_drm_display)", padding: 0 },
    EntryPoint { name: "vkAcquireXlibDisplayEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_acquire_xlib_display)", padding: 0 },
    EntryPoint { name: "vkGetRandROutputDisplayEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_acquire_xlib_display)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceCalibrateableTimeDomainsEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_calibrated_timestamps)", padding: 0 },
    EntryPoint { name: "vkCreateDebugReportCallbackEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_debug_report)", padding: 0 },
    EntryPoint { name: "vkDebugReportMessageEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_debug_report)", padding: 0 },
    EntryPoint { name: "vkDestroyDebugReportCallbackEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_debug_report)", padding: 0 },
    EntryPoint { name: "vkCmdBeginDebugUtilsLabelEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_debug_utils)", padding: 0 },
    EntryPoint { name: "vkCmdEndDebugUtilsLabelEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_debug_utils)", padding: 0 },
    EntryPoint { name: "vkCmdInsertDebugUtilsLabelEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_debug_utils)", padding: 0 },
    EntryPoint { name: "vkCreateDebugUtilsMessengerEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_debug_utils)", padding: 0 },
    EntryPoint { name: "vkDestroyDebugUtilsMessengerEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_debug_utils)", padding: 0 },
    EntryPoint { name: "vkQueueBeginDebugUtilsLabelEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_debug_utils)", padding: 0 },
    EntryPoint { name: "vkQueueEndDebugUtilsLabelEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_debug_utils)", padding: 0 },
    EntryPoint { name: "vkQueueInsertDebugUtilsLabelEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_debug_utils)", padding: 0 },
    EntryPoint { name: "vkSetDebugUtilsObjectNameEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_debug_utils)", padding: 0 },
    EntryPoint { name: "vkSetDebugUtilsObjectTagEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_debug_utils)", padding: 0 },
    EntryPoint { name: "vkSubmitDebugUtilsMessageEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_debug_utils)", padding: 0 },
    EntryPoint { name: "vkReleaseDisplayEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_direct_mode_display)", padding: 0 },
    EntryPoint { name: "vkCreateDirectFBSurfaceEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_directfb_surface)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceDirectFBPresentationSupportEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_directfb_surface)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceSurfaceCapabilities2EXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_display_surface_counter)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceSurfacePresentModes2EXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_full_screen_exclusive)", padding: 0 },
    EntryPoint { name: "vkCreateHeadlessSurfaceEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_headless_surface)", padding: 0 },
    EntryPoint { name: "vkCreateMetalSurfaceEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_metal_surface)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceMultisamplePropertiesEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_sample_locations)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceToolPropertiesEXT", kind: EntryKind::GlobalPrototype, guard: "defined(VK_EXT_tooling_info)", padding: 0 },
    EntryPoint { name: "vkCreateImagePipeSurfaceFUCHSIA", kind: EntryKind::GlobalPrototype, guard: "defined(VK_FUCHSIA_imagepipe_surface)", padding: 0 },
    EntryPoint { name: "vkCreateStreamDescriptorSurfaceGGP", kind: EntryKind::GlobalPrototype, guard: "defined(VK_GGP_stream_descriptor_surface)", padding: 0 },
    EntryPoint { name: "vkCreateAndroidSurfaceKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_android_surface)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceCalibrateableTimeDomainsKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_calibrated_timestamps)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceCooperativeMatrixPropertiesKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_cooperative_matrix)", padding: 0 },
    EntryPoint { name: "vkEnumeratePhysicalDeviceGroupsKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_device_group_creation)", padding: 0 },
    EntryPoint { name: "vkCreateDisplayModeKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_display)", padding: 0 },
    EntryPoint { name: "vkCreateDisplayPlaneSurfaceKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_display)", padding: 0 },
    EntryPoint { name: "vkGetDisplayModePropertiesKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_display)", padding: 0 },
    EntryPoint { name: "vkGetDisplayPlaneCapabilitiesKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_display)", padding: 0 },
    EntryPoint { name: "vkGetDisplayPlaneSupportedDisplaysKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_display)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceDisplayPlanePropertiesKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_display)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceDisplayPropertiesKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_display)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceExternalFencePropertiesKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_external_fence_capabilities)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceExternalBufferPropertiesKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_external_memory_capabilities)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceExternalSemaphorePropertiesKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_external_semaphore_capabilities)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceFragmentShadingRatesKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_fragment_shading_rate)", padding: 0 },
    EntryPoint { name: "vkGetDisplayModeProperties2KHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_get_display_properties2)", padding: 0 },
    EntryPoint { name: "vkGetDisplayPlaneCapabilities2KHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_get_display_properties2)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceDisplayPlaneProperties2KHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_get_display_properties2)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceDisplayProperties2KHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_get_display_properties2)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceFeatures2KHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_get_physical_device_properties2)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceFormatProperties2KHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_get_physical_device_properties2)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceImageFormatProperties2KHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_get_physical_device_properties2)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceMemoryProperties2KHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_get_physical_device_properties2)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceProperties2KHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_get_physical_device_properties2)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceQueueFamilyProperties2KHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_get_physical_device_properties2)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceSparseImageFormatProperties2KHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_get_physical_device_properties2)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceSurfaceCapabilities2KHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_get_surface_capabilities2)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceSurfaceFormats2KHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_get_surface_capabilities2)", padding: 0 },
    EntryPoint { name: "vkEnumeratePhysicalDeviceQueueFamilyPerformanceQueryCountersKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_performance_query)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceQueueFamilyPerformanceQueryPassesKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_performance_query)", padding: 0 },
    EntryPoint { name: "vkDestroySurfaceKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_surface)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceSurfaceCapabilitiesKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_surface)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceSurfaceFormatsKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_surface)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceSurfacePresentModesKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_surface)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceSurfaceSupportKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_surface)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_video_encode_queue)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceVideoCapabilitiesKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceVideoFormatPropertiesKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkCreateWaylandSurfaceKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_wayland_surface)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceWaylandPresentationSupportKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_wayland_surface)", padding: 0 },
    EntryPoint { name: "vkCreateWin32SurfaceKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_win32_surface)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceWin32PresentationSupportKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_win32_surface)", padding: 0 },
    EntryPoint { name: "vkCreateXcbSurfaceKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_xcb_surface)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceXcbPresentationSupportKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_xcb_surface)", padding: 0 },
    EntryPoint { name: "vkCreateXlibSurfaceKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_xlib_surface)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceXlibPresentationSupportKHR", kind: EntryKind::GlobalPrototype, guard: "defined(VK_KHR_xlib_surface)", padding: 0 },
    EntryPoint { name: "vkCreateIOSSurfaceMVK", kind: EntryKind::GlobalPrototype, guard: "defined(VK_MVK_ios_surface)", padding: 0 },
    EntryPoint { name: "vkCreateMacOSSurfaceMVK", kind: EntryKind::GlobalPrototype, guard: "defined(VK_MVK_macos_surface)", padding: 0 },
    EntryPoint { name: "vkCreateViSurfaceNN", kind: EntryKind::GlobalPrototype, guard: "defined(VK_NN_vi_surface)", padding: 0 },
    EntryPoint { name: "vkAcquireWinrtDisplayNV", kind: EntryKind::GlobalPrototype, guard: "defined(VK_NV_acquire_winrt_display)", padding: 0 },
    EntryPoint { name: "vkGetWinrtDisplayNV", kind: EntryKind::GlobalPrototype, guard: "defined(VK_NV_acquire_winrt_display)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceCooperativeMatrixPropertiesNV", kind: EntryKind::GlobalPrototype, guard: "defined(VK_NV_cooperative_matrix)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV", kind: EntryKind::GlobalPrototype, guard: "defined(VK_NV_cooperative_matrix2)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceCooperativeVectorPropertiesNV", kind: EntryKind::GlobalPrototype, guard: "defined(VK_NV_cooperative_vector)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceSupportedFramebufferMixedSamplesCombinationsNV", kind: EntryKind::GlobalPrototype, guard: "defined(VK_NV_coverage_reduction_mode)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceExternalImageFormatPropertiesNV", kind: EntryKind::GlobalPrototype, guard: "defined(VK_NV_external_memory_capabilities)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceOpticalFlowImageFormatsNV", kind: EntryKind::GlobalPrototype, guard: "defined(VK_NV_optical_flow)", padding: 0 },
    EntryPoint { name: "vkCreateSurfaceOHOS", kind: EntryKind::GlobalPrototype, guard: "defined(VK_OHOS_surface)", padding: 0 },
    EntryPoint { name: "vkCreateScreenSurfaceQNX", kind: EntryKind::GlobalPrototype, guard: "defined(VK_QNX_screen_surface)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDeviceScreenPresentationSupportQNX", kind: EntryKind::GlobalPrototype, guard: "defined(VK_QNX_screen_surface)", padding: 0 },
    EntryPoint { name: "vkGetPhysicalDevicePresentRectanglesKHR", kind: EntryKind::GlobalPrototype, guard: "((defined(VK_KHR_device_group) && defined(VK_KHR_surface)) || (defined(VK_KHR_swapchain) && defined(VK_VERSION_1_1)))", padding: 0 },
];

/// Global device prototypes in upstream order (absent under `VOLK_NO_GLOBAL_PROTOTYPES`).
pub const DEVICE_GLOBAL_PROTOTYPES: &[EntryPoint] = &[
    EntryPoint { name: "vkAllocateCommandBuffers", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkAllocateDescriptorSets", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkAllocateMemory", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkBeginCommandBuffer", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkBindBufferMemory", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkBindImageMemory", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdBeginQuery", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdBeginRenderPass", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdBindDescriptorSets", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdBindIndexBuffer", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdBindPipeline", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdBindVertexBuffers", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdBlitImage", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdClearAttachments", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdClearColorImage", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdClearDepthStencilImage", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdCopyBuffer", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdCopyBufferToImage", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdCopyImage", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdCopyImageToBuffer", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdCopyQueryPoolResults", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdDispatch", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdDispatchIndirect", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdDraw", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndexed", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndexedIndirect", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndirect", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdEndQuery", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdEndRenderPass", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdExecuteCommands", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdFillBuffer", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdNextSubpass", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdPipelineBarrier", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdPushConstants", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdResetEvent", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdResetQueryPool", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdResolveImage", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetBlendConstants", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthBias", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthBounds", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetEvent", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetLineWidth", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetScissor", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetStencilCompareMask", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetStencilReference", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetStencilWriteMask", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdSetViewport", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdUpdateBuffer", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdWaitEvents", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCmdWriteTimestamp", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateBuffer", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateBufferView", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateCommandPool", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateComputePipelines", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateDescriptorPool", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateDescriptorSetLayout", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateEvent", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateFence", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateFramebuffer", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateGraphicsPipelines", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateImage", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateImageView", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreatePipelineCache", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreatePipelineLayout", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateQueryPool", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateRenderPass", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateSampler", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateSemaphore", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkCreateShaderModule", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyBuffer", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyBufferView", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyCommandPool", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyDescriptorPool", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyDescriptorSetLayout", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyDevice", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyEvent", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyFence", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyFramebuffer", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyImage", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyImageView", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyPipeline", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyPipelineCache", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyPipelineLayout", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyQueryPool", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyRenderPass", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroySampler", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroySemaphore", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDestroyShaderModule", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkDeviceWaitIdle", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkEndCommandBuffer", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkFlushMappedMemoryRanges", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkFreeCommandBuffers", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkFreeDescriptorSets", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkFreeMemory", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetBufferMemoryRequirements", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetDeviceMemoryCommitment", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetDeviceQueue", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetEventStatus", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetFenceStatus", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetImageMemoryRequirements", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetImageSparseMemoryRequirements", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetImageSubresourceLayout", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetPipelineCacheData", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetQueryPoolResults", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkGetRenderAreaGranularity", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkInvalidateMappedMemoryRanges", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkMapMemory", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkMergePipelineCaches", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkQueueBindSparse", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkQueueSubmit", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkQueueWaitIdle", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkResetCommandBuffer", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkResetCommandPool", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkResetDescriptorPool", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkResetEvent", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkResetFences", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkSetEvent", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkUnmapMemory", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkUpdateDescriptorSets", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkWaitForFences", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_0)", padding: 0 },
    EntryPoint { name: "vkBindBufferMemory2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkBindImageMemory2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkCmdDispatchBase", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkCmdSetDeviceMask", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkCreateDescriptorUpdateTemplate", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkCreateSamplerYcbcrConversion", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkDestroyDescriptorUpdateTemplate", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkDestroySamplerYcbcrConversion", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetBufferMemoryRequirements2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetDescriptorSetLayoutSupport", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetDeviceGroupPeerMemoryFeatures", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetDeviceQueue2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetImageMemoryRequirements2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkGetImageSparseMemoryRequirements2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkTrimCommandPool", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkUpdateDescriptorSetWithTemplate", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_1)", padding: 0 },
    EntryPoint { name: "vkCmdBeginRenderPass2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndexedIndirectCount", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndirectCount", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkCmdEndRenderPass2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkCmdNextSubpass2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkCreateRenderPass2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkGetBufferDeviceAddress", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkGetBufferOpaqueCaptureAddress", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkGetDeviceMemoryOpaqueCaptureAddress", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkGetSemaphoreCounterValue", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkResetQueryPool", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkSignalSemaphore", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkWaitSemaphores", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_2)", padding: 0 },
    EntryPoint { name: "vkCmdBeginRendering", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdBindVertexBuffers2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdBlitImage2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdCopyBuffer2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdCopyBufferToImage2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdCopyImage2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdCopyImageToBuffer2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdEndRendering", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdPipelineBarrier2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdResetEvent2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdResolveImage2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetCullMode", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthBiasEnable", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthBoundsTestEnable", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthCompareOp", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthTestEnable", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthWriteEnable", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetEvent2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetFrontFace", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetPrimitiveRestartEnable", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetPrimitiveTopology", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetRasterizerDiscardEnable", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetScissorWithCount", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetStencilOp", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetStencilTestEnable", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdSetViewportWithCount", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdWaitEvents2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdWriteTimestamp2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCreatePrivateDataSlot", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkDestroyPrivateDataSlot", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkGetDeviceBufferMemoryRequirements", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkGetDeviceImageMemoryRequirements", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkGetDeviceImageSparseMemoryRequirements", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkGetPrivateData", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkQueueSubmit2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkSetPrivateData", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_3)", padding: 0 },
    EntryPoint { name: "vkCmdBindDescriptorSets2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdBindIndexBuffer2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdPushConstants2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdPushDescriptorSet", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdPushDescriptorSet2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdPushDescriptorSetWithTemplate", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdPushDescriptorSetWithTemplate2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdSetLineStipple", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdSetRenderingAttachmentLocations", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdSetRenderingInputAttachmentIndices", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCopyImageToImage", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCopyImageToMemory", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCopyMemoryToImage", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkGetDeviceImageSubresourceLayout", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkGetImageSubresourceLayout2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkGetRenderingAreaGranularity", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkMapMemory2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkTransitionImageLayout", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkUnmapMemory2", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VERSION_1_4)", padding: 0 },
    EntryPoint { name: "vkCmdDispatchGraphAMDX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_AMDX_shader_enqueue)", padding: 0 },
    EntryPoint { name: "vkCmdDispatchGraphIndirectAMDX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_AMDX_shader_enqueue)", padding: 0 },
    EntryPoint { name: "vkCmdDispatchGraphIndirectCountAMDX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_AMDX_shader_enqueue)", padding: 0 },
    EntryPoint { name: "vkCmdInitializeGraphScratchMemoryAMDX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_AMDX_shader_enqueue)", padding: 0 },
    EntryPoint { name: "vkCreateExecutionGraphPipelinesAMDX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_AMDX_shader_enqueue)", padding: 0 },
    EntryPoint { name: "vkGetExecutionGraphPipelineNodeIndexAMDX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_AMDX_shader_enqueue)", padding: 0 },
    EntryPoint { name: "vkGetExecutionGraphPipelineScratchSizeAMDX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_AMDX_shader_enqueue)", padding: 0 },
    EntryPoint { name: "vkAntiLagUpdateAMD", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_AMD_anti_lag)", padding: 0 },
    EntryPoint { name: "vkCmdWriteBufferMarkerAMD", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_AMD_buffer_marker)", padding: 0 },
    EntryPoint { name: "vkCmdWriteBufferMarker2AMD", kind: EntryKind::DeviceGlobalPrototype, guard: "(defined(VK_AMD_buffer_marker) && (defined(VK_VERSION_1_3) || defined(VK_KHR_synchronization2)))", padding: 0 },
    EntryPoint { name: "vkSetLocalDimmingAMD", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_AMD_display_native_hdr)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndexedIndirectCountAMD", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_AMD_draw_indirect_count)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndirectCountAMD", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_AMD_draw_indirect_count)", padding: 0 },
    EntryPoint { name: "vkGetShaderInfoAMD", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_AMD_shader_info)", padding: 0 },
    EntryPoint { name: "vkGetAndroidHardwareBufferPropertiesANDROID", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ANDROID_external_memory_android_hardware_buffer)", padding: 0 },
    EntryPoint { name: "vkGetMemoryAndroidHardwareBufferANDROID", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ANDROID_external_memory_android_hardware_buffer)", padding: 0 },
    EntryPoint { name: "vkBindDataGraphPipelineSessionMemoryARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkCmdDispatchDataGraphARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkCreateDataGraphPipelineSessionARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkCreateDataGraphPipelinesARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkDestroyDataGraphPipelineSessionARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkGetDataGraphPipelineAvailablePropertiesARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkGetDataGraphPipelinePropertiesARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkGetDataGraphPipelineSessionBindPointRequirementsARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkGetDataGraphPipelineSessionMemoryRequirementsARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_data_graph)", padding: 0 },
    EntryPoint { name: "vkBindTensorMemoryARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkCmdCopyTensorARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkCreateTensorARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkCreateTensorViewARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkDestroyTensorARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkDestroyTensorViewARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkGetDeviceTensorMemoryRequirementsARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkGetTensorMemoryRequirementsARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_tensors)", padding: 0 },
    EntryPoint { name: "vkGetTensorOpaqueCaptureDescriptorDataARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_tensors) && defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetTensorViewOpaqueCaptureDescriptorDataARM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_ARM_tensors) && defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkCmdSetAttachmentFeedbackLoopEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_attachment_feedback_loop_dynamic_state)", padding: 0 },
    EntryPoint { name: "vkGetBufferDeviceAddressEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_buffer_device_address)", padding: 0 },
    EntryPoint { name: "vkGetCalibratedTimestampsEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_calibrated_timestamps)", padding: 0 },
    EntryPoint { name: "vkCmdSetColorWriteEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_color_write_enable)", padding: 0 },
    EntryPoint { name: "vkCmdBeginConditionalRenderingEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_conditional_rendering)", padding: 0 },
    EntryPoint { name: "vkCmdEndConditionalRenderingEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_conditional_rendering)", padding: 0 },
    EntryPoint { name: "vkCmdDebugMarkerBeginEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_debug_marker)", padding: 0 },
    EntryPoint { name: "vkCmdDebugMarkerEndEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_debug_marker)", padding: 0 },
    EntryPoint { name: "vkCmdDebugMarkerInsertEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_debug_marker)", padding: 0 },
    EntryPoint { name: "vkDebugMarkerSetObjectNameEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_debug_marker)", padding: 0 },
    EntryPoint { name: "vkDebugMarkerSetObjectTagEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_debug_marker)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthBias2EXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_depth_bias_control)", padding: 0 },
    EntryPoint { name: "vkCmdBindDescriptorBufferEmbeddedSamplersEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkCmdBindDescriptorBuffersEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkCmdSetDescriptorBufferOffsetsEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetBufferOpaqueCaptureDescriptorDataEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetDescriptorEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetDescriptorSetLayoutBindingOffsetEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetDescriptorSetLayoutSizeEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetImageOpaqueCaptureDescriptorDataEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetImageViewOpaqueCaptureDescriptorDataEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetSamplerOpaqueCaptureDescriptorDataEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "(defined(VK_EXT_descriptor_buffer) && (defined(VK_KHR_acceleration_structure) || defined(VK_NV_ray_tracing)))", padding: 0 },
    EntryPoint { name: "vkGetDeviceFaultInfoEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_device_fault)", padding: 0 },
    EntryPoint { name: "vkCmdExecuteGeneratedCommandsEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkCmdPreprocessGeneratedCommandsEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkCreateIndirectCommandsLayoutEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkCreateIndirectExecutionSetEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkDestroyIndirectCommandsLayoutEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkDestroyIndirectExecutionSetEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkGetGeneratedCommandsMemoryRequirementsEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkUpdateIndirectExecutionSetPipelineEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkUpdateIndirectExecutionSetShaderEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkCmdSetDiscardRectangleEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_discard_rectangles)", padding: 0 },
    EntryPoint { name: "vkCmdSetDiscardRectangleEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_discard_rectangles) && VK_EXT_DISCARD_RECTANGLES_SPEC_VERSION >= 2", padding: 0 },
    EntryPoint { name: "vkCmdSetDiscardRectangleModeEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_discard_rectangles) && VK_EXT_DISCARD_RECTANGLES_SPEC_VERSION >= 2", padding: 0 },
    EntryPoint { name: "vkDisplayPowerControlEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_display_control)", padding: 0 },
    EntryPoint { name: "vkGetSwapchainCounterEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_display_control)", padding: 0 },
    EntryPoint { name: "vkRegisterDeviceEventEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_display_control)", padding: 0 },
    EntryPoint { name: "vkRegisterDisplayEventEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_display_control)", padding: 0 },
    EntryPoint { name: "vkGetMemoryHostPointerPropertiesEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_external_memory_host)", padding: 0 },
    EntryPoint { name: "vkGetMemoryMetalHandleEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_external_memory_metal)", padding: 0 },
    EntryPoint { name: "vkGetMemoryMetalHandlePropertiesEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_external_memory_metal)", padding: 0 },
    EntryPoint { name: "vkCmdEndRendering2EXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_fragment_density_map_offset)", padding: 0 },
    EntryPoint { name: "vkAcquireFullScreenExclusiveModeEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_full_screen_exclusive)", padding: 0 },
    EntryPoint { name: "vkReleaseFullScreenExclusiveModeEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_full_screen_exclusive)", padding: 0 },
    EntryPoint { name: "vkGetDeviceGroupSurfacePresentModes2EXT", kind: EntryKind::DeviceGlobalPrototype, guard: "(defined(VK_EXT_full_screen_exclusive) && (defined(VK_KHR_device_group) || defined(VK_VERSION_1_1)))", padding: 0 },
    EntryPoint { name: "vkSetHdrMetadataEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_hdr_metadata)", padding: 0 },
    EntryPoint { name: "vkCopyImageToImageEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_host_image_copy)", padding: 0 },
    EntryPoint { name: "vkCopyImageToMemoryEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_host_image_copy)", padding: 0 },
    EntryPoint { name: "vkCopyMemoryToImageEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_host_image_copy)", padding: 0 },
    EntryPoint { name: "vkTransitionImageLayoutEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_host_image_copy)", padding: 0 },
    EntryPoint { name: "vkResetQueryPoolEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_host_query_reset)", padding: 0 },
    EntryPoint { name: "vkGetImageDrmFormatModifierPropertiesEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_image_drm_format_modifier)", padding: 0 },
    EntryPoint { name: "vkCmdSetLineStippleEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_line_rasterization)", padding: 0 },
    EntryPoint { name: "vkCmdDrawMeshTasksEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_mesh_shader)", padding: 0 },
    EntryPoint { name: "vkCmdDrawMeshTasksIndirectEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_mesh_shader)", padding: 0 },
    EntryPoint { name: "vkCmdDrawMeshTasksIndirectCountEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "(defined(VK_EXT_mesh_shader) && (defined(VK_KHR_draw_indirect_count) || defined(VK_VERSION_1_2)))", padding: 0 },
    EntryPoint { name: "vkExportMetalObjectsEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_metal_objects)", padding: 0 },
    EntryPoint { name: "vkCmdDrawMultiEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_multi_draw)", padding: 0 },
    EntryPoint { name: "vkCmdDrawMultiIndexedEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_multi_draw)", padding: 0 },
    EntryPoint { name: "vkBuildMicromapsEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCmdBuildMicromapsEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCmdCopyMemoryToMicromapEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCmdCopyMicromapEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCmdCopyMicromapToMemoryEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCmdWriteMicromapsPropertiesEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCopyMemoryToMicromapEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCopyMicromapEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCopyMicromapToMemoryEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkCreateMicromapEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkDestroyMicromapEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkGetDeviceMicromapCompatibilityEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkGetMicromapBuildSizesEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkWriteMicromapsPropertiesEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_opacity_micromap)", padding: 0 },
    EntryPoint { name: "vkSetDeviceMemoryPriorityEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_pageable_device_local_memory)", padding: 0 },
    EntryPoint { name: "vkGetPipelinePropertiesEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_pipeline_properties)", padding: 0 },
    EntryPoint { name: "vkCreatePrivateDataSlotEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_private_data)", padding: 0 },
    EntryPoint { name: "vkDestroyPrivateDataSlotEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_private_data)", padding: 0 },
    EntryPoint { name: "vkGetPrivateDataEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_private_data)", padding: 0 },
    EntryPoint { name: "vkSetPrivateDataEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_private_data)", padding: 0 },
    EntryPoint { name: "vkCmdSetSampleLocationsEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_sample_locations)", padding: 0 },
    EntryPoint { name: "vkGetShaderModuleCreateInfoIdentifierEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_shader_module_identifier)", padding: 0 },
    EntryPoint { name: "vkGetShaderModuleIdentifierEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_shader_module_identifier)", padding: 0 },
    EntryPoint { name: "vkCmdBindShadersEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_shader_object)", padding: 0 },
    EntryPoint { name: "vkCreateShadersEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_shader_object)", padding: 0 },
    EntryPoint { name: "vkDestroyShaderEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_shader_object)", padding: 0 },
    EntryPoint { name: "vkGetShaderBinaryDataEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_shader_object)", padding: 0 },
    EntryPoint { name: "vkReleaseSwapchainImagesEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_swapchain_maintenance1)", padding: 0 },
    EntryPoint { name: "vkCmdBeginQueryIndexedEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_transform_feedback)", padding: 0 },
    EntryPoint { name: "vkCmdBeginTransformFeedbackEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_transform_feedback)", padding: 0 },
    EntryPoint { name: "vkCmdBindTransformFeedbackBuffersEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_transform_feedback)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndirectByteCountEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_transform_feedback)", padding: 0 },
    EntryPoint { name: "vkCmdEndQueryIndexedEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_transform_feedback)", padding: 0 },
    EntryPoint { name: "vkCmdEndTransformFeedbackEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_transform_feedback)", padding: 0 },
    EntryPoint { name: "vkCreateValidationCacheEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_validation_cache)", padding: 0 },
    EntryPoint { name: "vkDestroyValidationCacheEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_validation_cache)", padding: 0 },
    EntryPoint { name: "vkGetValidationCacheDataEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_validation_cache)", padding: 0 },
    EntryPoint { name: "vkMergeValidationCachesEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_EXT_validation_cache)", padding: 0 },
    EntryPoint { name: "vkCreateBufferCollectionFUCHSIA", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_FUCHSIA_buffer_collection)", padding: 0 },
    EntryPoint { name: "vkDestroyBufferCollectionFUCHSIA", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_FUCHSIA_buffer_collection)", padding: 0 },
    EntryPoint { name: "vkGetBufferCollectionPropertiesFUCHSIA", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_FUCHSIA_buffer_collection)", padding: 0 },
    EntryPoint { name: "vkSetBufferCollectionBufferConstraintsFUCHSIA", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_FUCHSIA_buffer_collection)", padding: 0 },
    EntryPoint { name: "vkSetBufferCollectionImageConstraintsFUCHSIA", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_FUCHSIA_buffer_collection)", padding: 0 },
    EntryPoint { name: "vkGetMemoryZirconHandleFUCHSIA", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_FUCHSIA_external_memory)", padding: 0 },
    EntryPoint { name: "vkGetMemoryZirconHandlePropertiesFUCHSIA", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_FUCHSIA_external_memory)", padding: 0 },
    EntryPoint { name: "vkGetSemaphoreZirconHandleFUCHSIA", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_FUCHSIA_external_semaphore)", padding: 0 },
    EntryPoint { name: "vkImportSemaphoreZirconHandleFUCHSIA", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_FUCHSIA_external_semaphore)", padding: 0 },
    EntryPoint { name: "vkGetPastPresentationTimingGOOGLE", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_GOOGLE_display_timing)", padding: 0 },
    EntryPoint { name: "vkGetRefreshCycleDurationGOOGLE", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_GOOGLE_display_timing)", padding: 0 },
    EntryPoint { name: "vkCmdDrawClusterHUAWEI", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_HUAWEI_cluster_culling_shader)", padding: 0 },
    EntryPoint { name: "vkCmdDrawClusterIndirectHUAWEI", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_HUAWEI_cluster_culling_shader)", padding: 0 },
    EntryPoint { name: "vkCmdBindInvocationMaskHUAWEI", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_HUAWEI_invocation_mask)", padding: 0 },
    EntryPoint { name: "vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_HUAWEI_subpass_shading) && VK_HUAWEI_SUBPASS_SHADING_SPEC_VERSION >= 2", padding: 0 },
    EntryPoint { name: "vkCmdSubpassShadingHUAWEI", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_HUAWEI_subpass_shading)", padding: 0 },
    EntryPoint { name: "vkAcquirePerformanceConfigurationINTEL", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkCmdSetPerformanceMarkerINTEL", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkCmdSetPerformanceOverrideINTEL", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkCmdSetPerformanceStreamMarkerINTEL", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkGetPerformanceParameterINTEL", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkInitializePerformanceApiINTEL", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkQueueSetPerformanceConfigurationINTEL", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkReleasePerformanceConfigurationINTEL", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkUninitializePerformanceApiINTEL", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_INTEL_performance_query)", padding: 0 },
    EntryPoint { name: "vkBuildAccelerationStructuresKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCmdBuildAccelerationStructuresIndirectKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCmdBuildAccelerationStructuresKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCmdCopyAccelerationStructureKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCmdCopyAccelerationStructureToMemoryKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCmdCopyMemoryToAccelerationStructureKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCmdWriteAccelerationStructuresPropertiesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCopyAccelerationStructureKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCopyAccelerationStructureToMemoryKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCopyMemoryToAccelerationStructureKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCreateAccelerationStructureKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkDestroyAccelerationStructureKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkGetAccelerationStructureBuildSizesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkGetAccelerationStructureDeviceAddressKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkGetDeviceAccelerationStructureCompatibilityKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkWriteAccelerationStructuresPropertiesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkBindBufferMemory2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_bind_memory2)", padding: 0 },
    EntryPoint { name: "vkBindImageMemory2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_bind_memory2)", padding: 0 },
    EntryPoint { name: "vkGetBufferDeviceAddressKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_buffer_device_address)", padding: 0 },
    EntryPoint { name: "vkGetBufferOpaqueCaptureAddressKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_buffer_device_address)", padding: 0 },
    EntryPoint { name: "vkGetDeviceMemoryOpaqueCaptureAddressKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_buffer_device_address)", padding: 0 },
    EntryPoint { name: "vkGetCalibratedTimestampsKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_calibrated_timestamps)", padding: 0 },
    EntryPoint { name: "vkCmdBlitImage2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_copy_commands2)", padding: 0 },
    EntryPoint { name: "vkCmdCopyBuffer2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_copy_commands2)", padding: 0 },
    EntryPoint { name: "vkCmdCopyBufferToImage2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_copy_commands2)", padding: 0 },
    EntryPoint { name: "vkCmdCopyImage2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_copy_commands2)", padding: 0 },
    EntryPoint { name: "vkCmdCopyImageToBuffer2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_copy_commands2)", padding: 0 },
    EntryPoint { name: "vkCmdResolveImage2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_copy_commands2)", padding: 0 },
    EntryPoint { name: "vkCmdBeginRenderPass2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_create_renderpass2)", padding: 0 },
    EntryPoint { name: "vkCmdEndRenderPass2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_create_renderpass2)", padding: 0 },
    EntryPoint { name: "vkCmdNextSubpass2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_create_renderpass2)", padding: 0 },
    EntryPoint { name: "vkCreateRenderPass2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_create_renderpass2)", padding: 0 },
    EntryPoint { name: "vkCreateDeferredOperationKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_deferred_host_operations)", padding: 0 },
    EntryPoint { name: "vkDeferredOperationJoinKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_deferred_host_operations)", padding: 0 },
    EntryPoint { name: "vkDestroyDeferredOperationKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_deferred_host_operations)", padding: 0 },
    EntryPoint { name: "vkGetDeferredOperationMaxConcurrencyKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_deferred_host_operations)", padding: 0 },
    EntryPoint { name: "vkGetDeferredOperationResultKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_deferred_host_operations)", padding: 0 },
    EntryPoint { name: "vkCreateDescriptorUpdateTemplateKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_descriptor_update_template)", padding: 0 },
    EntryPoint { name: "vkDestroyDescriptorUpdateTemplateKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_descriptor_update_template)", padding: 0 },
    EntryPoint { name: "vkUpdateDescriptorSetWithTemplateKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_descriptor_update_template)", padding: 0 },
    EntryPoint { name: "vkCmdDispatchBaseKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_device_group)", padding: 0 },
    EntryPoint { name: "vkCmdSetDeviceMaskKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_device_group)", padding: 0 },
    EntryPoint { name: "vkGetDeviceGroupPeerMemoryFeaturesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_device_group)", padding: 0 },
    EntryPoint { name: "vkCreateSharedSwapchainsKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_display_swapchain)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndexedIndirectCountKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_draw_indirect_count)", padding: 0 },
    EntryPoint { name: "vkCmdDrawIndirectCountKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_draw_indirect_count)", padding: 0 },
    EntryPoint { name: "vkCmdBeginRenderingKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_dynamic_rendering)", padding: 0 },
    EntryPoint { name: "vkCmdEndRenderingKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_dynamic_rendering)", padding: 0 },
    EntryPoint { name: "vkCmdSetRenderingAttachmentLocationsKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_dynamic_rendering_local_read)", padding: 0 },
    EntryPoint { name: "vkCmdSetRenderingInputAttachmentIndicesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_dynamic_rendering_local_read)", padding: 0 },
    EntryPoint { name: "vkGetFenceFdKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_external_fence_fd)", padding: 0 },
    EntryPoint { name: "vkImportFenceFdKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_external_fence_fd)", padding: 0 },
    EntryPoint { name: "vkGetFenceWin32HandleKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_external_fence_win32)", padding: 0 },
    EntryPoint { name: "vkImportFenceWin32HandleKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_external_fence_win32)", padding: 0 },
    EntryPoint { name: "vkGetMemoryFdKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_external_memory_fd)", padding: 0 },
    EntryPoint { name: "vkGetMemoryFdPropertiesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_external_memory_fd)", padding: 0 },
    EntryPoint { name: "vkGetMemoryWin32HandleKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_external_memory_win32)", padding: 0 },
    EntryPoint { name: "vkGetMemoryWin32HandlePropertiesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_external_memory_win32)", padding: 0 },
    EntryPoint { name: "vkGetSemaphoreFdKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_external_semaphore_fd)", padding: 0 },
    EntryPoint { name: "vkImportSemaphoreFdKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_external_semaphore_fd)", padding: 0 },
    EntryPoint { name: "vkGetSemaphoreWin32HandleKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_external_semaphore_win32)", padding: 0 },
    EntryPoint { name: "vkImportSemaphoreWin32HandleKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_external_semaphore_win32)", padding: 0 },
    EntryPoint { name: "vkCmdSetFragmentShadingRateKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_fragment_shading_rate)", padding: 0 },
    EntryPoint { name: "vkGetBufferMemoryRequirements2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_get_memory_requirements2)", padding: 0 },
    EntryPoint { name: "vkGetImageMemoryRequirements2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_get_memory_requirements2)", padding: 0 },
    EntryPoint { name: "vkGetImageSparseMemoryRequirements2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_get_memory_requirements2)", padding: 0 },
    EntryPoint { name: "vkCmdSetLineStippleKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_line_rasterization)", padding: 0 },
    EntryPoint { name: "vkTrimCommandPoolKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_maintenance1)", padding: 0 },
    EntryPoint { name: "vkGetDescriptorSetLayoutSupportKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_maintenance3)", padding: 0 },
    EntryPoint { name: "vkGetDeviceBufferMemoryRequirementsKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_maintenance4)", padding: 0 },
    EntryPoint { name: "vkGetDeviceImageMemoryRequirementsKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_maintenance4)", padding: 0 },
    EntryPoint { name: "vkGetDeviceImageSparseMemoryRequirementsKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_maintenance4)", padding: 0 },
    EntryPoint { name: "vkCmdBindIndexBuffer2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_maintenance5)", padding: 0 },
    EntryPoint { name: "vkGetDeviceImageSubresourceLayoutKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_maintenance5)", padding: 0 },
    EntryPoint { name: "vkGetImageSubresourceLayout2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_maintenance5)", padding: 0 },
    EntryPoint { name: "vkGetRenderingAreaGranularityKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_maintenance5)", padding: 0 },
    EntryPoint { name: "vkCmdBindDescriptorSets2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_maintenance6)", padding: 0 },
    EntryPoint { name: "vkCmdPushConstants2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_maintenance6)", padding: 0 },
    EntryPoint { name: "vkCmdPushDescriptorSet2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_maintenance6) && defined(VK_KHR_push_descriptor)", padding: 0 },
    EntryPoint { name: "vkCmdPushDescriptorSetWithTemplate2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_maintenance6) && defined(VK_KHR_push_descriptor)", padding: 0 },
    EntryPoint { name: "vkCmdBindDescriptorBufferEmbeddedSamplers2EXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_maintenance6) && defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkCmdSetDescriptorBufferOffsets2EXT", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_maintenance6) && defined(VK_EXT_descriptor_buffer)", padding: 0 },
    EntryPoint { name: "vkMapMemory2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_map_memory2)", padding: 0 },
    EntryPoint { name: "vkUnmapMemory2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_map_memory2)", padding: 0 },
    EntryPoint { name: "vkAcquireProfilingLockKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_performance_query)", padding: 0 },
    EntryPoint { name: "vkReleaseProfilingLockKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_performance_query)", padding: 0 },
    EntryPoint { name: "vkCreatePipelineBinariesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_pipeline_binary)", padding: 0 },
    EntryPoint { name: "vkDestroyPipelineBinaryKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_pipeline_binary)", padding: 0 },
    EntryPoint { name: "vkGetPipelineBinaryDataKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_pipeline_binary)", padding: 0 },
    EntryPoint { name: "vkGetPipelineKeyKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_pipeline_binary)", padding: 0 },
    EntryPoint { name: "vkReleaseCapturedPipelineDataKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_pipeline_binary)", padding: 0 },
    EntryPoint { name: "vkGetPipelineExecutableInternalRepresentationsKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_pipeline_executable_properties)", padding: 0 },
    EntryPoint { name: "vkGetPipelineExecutablePropertiesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_pipeline_executable_properties)", padding: 0 },
    EntryPoint { name: "vkGetPipelineExecutableStatisticsKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_pipeline_executable_properties)", padding: 0 },
    EntryPoint { name: "vkWaitForPresentKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_present_wait)", padding: 0 },
    EntryPoint { name: "vkWaitForPresent2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_present_wait2)", padding: 0 },
    EntryPoint { name: "vkCmdPushDescriptorSetKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_push_descriptor)", padding: 0 },
    EntryPoint { name: "vkCmdTraceRaysIndirect2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_ray_tracing_maintenance1) && defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "vkCmdSetRayTracingPipelineStackSizeKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "vkCmdTraceRaysIndirectKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "vkCmdTraceRaysKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "vkCreateRayTracingPipelinesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "vkGetRayTracingCaptureReplayShaderGroupHandlesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "vkGetRayTracingShaderGroupHandlesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "vkGetRayTracingShaderGroupStackSizeKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_ray_tracing_pipeline)", padding: 0 },
    EntryPoint { name: "vkCreateSamplerYcbcrConversionKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_sampler_ycbcr_conversion)", padding: 0 },
    EntryPoint { name: "vkDestroySamplerYcbcrConversionKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_sampler_ycbcr_conversion)", padding: 0 },
    EntryPoint { name: "vkGetSwapchainStatusKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_shared_presentable_image)", padding: 0 },
    EntryPoint { name: "vkAcquireNextImageKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_swapchain)", padding: 0 },
    EntryPoint { name: "vkCreateSwapchainKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_swapchain)", padding: 0 },
    EntryPoint { name: "vkDestroySwapchainKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_swapchain)", padding: 0 },
    EntryPoint { name: "vkGetSwapchainImagesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_swapchain)", padding: 0 },
    EntryPoint { name: "vkQueuePresentKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_swapchain)", padding: 0 },
    EntryPoint { name: "vkReleaseSwapchainImagesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_swapchain_maintenance1)", padding: 0 },
    EntryPoint { name: "vkCmdPipelineBarrier2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_synchronization2)", padding: 0 },
    EntryPoint { name: "vkCmdResetEvent2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_synchronization2)", padding: 0 },
    EntryPoint { name: "vkCmdSetEvent2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_synchronization2)", padding: 0 },
    EntryPoint { name: "vkCmdWaitEvents2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_synchronization2)", padding: 0 },
    EntryPoint { name: "vkCmdWriteTimestamp2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_synchronization2)", padding: 0 },
    EntryPoint { name: "vkQueueSubmit2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_synchronization2)", padding: 0 },
    EntryPoint { name: "vkGetSemaphoreCounterValueKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_timeline_semaphore)", padding: 0 },
    EntryPoint { name: "vkSignalSemaphoreKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_timeline_semaphore)", padding: 0 },
    EntryPoint { name: "vkWaitSemaphoresKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_timeline_semaphore)", padding: 0 },
    EntryPoint { name: "vkCmdDecodeVideoKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_video_decode_queue)", padding: 0 },
    EntryPoint { name: "vkCmdEncodeVideoKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_video_encode_queue)", padding: 0 },
    EntryPoint { name: "vkGetEncodedVideoSessionParametersKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_video_encode_queue)", padding: 0 },
    EntryPoint { name: "vkBindVideoSessionMemoryKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkCmdBeginVideoCodingKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkCmdControlVideoCodingKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkCmdEndVideoCodingKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkCreateVideoSessionKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkCreateVideoSessionParametersKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkDestroyVideoSessionKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkDestroyVideoSessionParametersKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkGetVideoSessionMemoryRequirementsKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkUpdateVideoSessionParametersKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_KHR_video_queue)", padding: 0 },
    EntryPoint { name: "vkCmdCuLaunchKernelNVX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NVX_binary_import)", padding: 0 },
    EntryPoint { name: "vkCreateCuFunctionNVX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NVX_binary_import)", padding: 0 },
    EntryPoint { name: "vkCreateCuModuleNVX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NVX_binary_import)", padding: 0 },
    EntryPoint { name: "vkDestroyCuFunctionNVX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NVX_binary_import)", padding: 0 },
    EntryPoint { name: "vkDestroyCuModuleNVX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NVX_binary_import)", padding: 0 },
    EntryPoint { name: "vkGetImageViewHandleNVX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NVX_image_view_handle)", padding: 0 },
    EntryPoint { name: "vkGetImageViewHandle64NVX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NVX_image_view_handle) && VK_NVX_IMAGE_VIEW_HANDLE_SPEC_VERSION >= 3", padding: 0 },
    EntryPoint { name: "vkGetImageViewAddressNVX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NVX_image_view_handle) && VK_NVX_IMAGE_VIEW_HANDLE_SPEC_VERSION >= 2", padding: 0 },
    EntryPoint { name: "vkCmdSetViewportWScalingNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_clip_space_w_scaling)", padding: 0 },
    EntryPoint { name: "vkCmdBuildClusterAccelerationStructureIndirectNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_cluster_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkGetClusterAccelerationStructureBuildSizesNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_cluster_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkCmdConvertCooperativeVectorMatrixNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_cooperative_vector)", padding: 0 },
    EntryPoint { name: "vkConvertCooperativeVectorMatrixNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_cooperative_vector)", padding: 0 },
    EntryPoint { name: "vkCmdCopyMemoryIndirectNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_copy_memory_indirect)", padding: 0 },
    EntryPoint { name: "vkCmdCopyMemoryToImageIndirectNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_copy_memory_indirect)", padding: 0 },
    EntryPoint { name: "vkCmdCudaLaunchKernelNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_cuda_kernel_launch)", padding: 0 },
    EntryPoint { name: "vkCreateCudaFunctionNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_cuda_kernel_launch)", padding: 0 },
    EntryPoint { name: "vkCreateCudaModuleNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_cuda_kernel_launch)", padding: 0 },
    EntryPoint { name: "vkDestroyCudaFunctionNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_cuda_kernel_launch)", padding: 0 },
    EntryPoint { name: "vkDestroyCudaModuleNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_cuda_kernel_launch)", padding: 0 },
    EntryPoint { name: "vkGetCudaModuleCacheNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_cuda_kernel_launch)", padding: 0 },
    EntryPoint { name: "vkCmdSetCheckpointNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_device_diagnostic_checkpoints)", padding: 0 },
    EntryPoint { name: "vkGetQueueCheckpointDataNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_device_diagnostic_checkpoints)", padding: 0 },
    EntryPoint { name: "vkGetQueueCheckpointData2NV", kind: EntryKind::DeviceGlobalPrototype, guard: "(defined(VK_NV_device_diagnostic_checkpoints) && (defined(VK_VERSION_1_3) || defined(VK_KHR_synchronization2)))", padding: 0 },
    EntryPoint { name: "vkCmdBindPipelineShaderGroupNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkCmdExecuteGeneratedCommandsNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkCmdPreprocessGeneratedCommandsNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkCreateIndirectCommandsLayoutNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkDestroyIndirectCommandsLayoutNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkGetGeneratedCommandsMemoryRequirementsNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_device_generated_commands)", padding: 0 },
    EntryPoint { name: "vkCmdUpdatePipelineIndirectBufferNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_device_generated_commands_compute)", padding: 0 },
    EntryPoint { name: "vkGetPipelineIndirectDeviceAddressNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_device_generated_commands_compute)", padding: 0 },
    EntryPoint { name: "vkGetPipelineIndirectMemoryRequirementsNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_device_generated_commands_compute)", padding: 0 },
    EntryPoint { name: "vkCreateExternalComputeQueueNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_external_compute_queue)", padding: 0 },
    EntryPoint { name: "vkDestroyExternalComputeQueueNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_external_compute_queue)", padding: 0 },
    EntryPoint { name: "vkGetExternalComputeQueueDataNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_external_compute_queue)", padding: 0 },
    EntryPoint { name: "vkGetMemoryRemoteAddressNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_external_memory_rdma)", padding: 0 },
    EntryPoint { name: "vkGetMemoryWin32HandleNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_external_memory_win32)", padding: 0 },
    EntryPoint { name: "vkCmdSetFragmentShadingRateEnumNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_fragment_shading_rate_enums)", padding: 0 },
    EntryPoint { name: "vkGetLatencyTimingsNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_low_latency2)", padding: 0 },
    EntryPoint { name: "vkLatencySleepNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_low_latency2)", padding: 0 },
    EntryPoint { name: "vkQueueNotifyOutOfBandNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_low_latency2)", padding: 0 },
    EntryPoint { name: "vkSetLatencyMarkerNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_low_latency2)", padding: 0 },
    EntryPoint { name: "vkSetLatencySleepModeNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_low_latency2)", padding: 0 },
    EntryPoint { name: "vkCmdDecompressMemoryIndirectCountNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_memory_decompression)", padding: 0 },
    EntryPoint { name: "vkCmdDecompressMemoryNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_memory_decompression)", padding: 0 },
    EntryPoint { name: "vkCmdDrawMeshTasksIndirectNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_mesh_shader)", padding: 0 },
    EntryPoint { name: "vkCmdDrawMeshTasksNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_mesh_shader)", padding: 0 },
    EntryPoint { name: "vkCmdDrawMeshTasksIndirectCountNV", kind: EntryKind::DeviceGlobalPrototype, guard: "(defined(VK_NV_mesh_shader) && (defined(VK_KHR_draw_indirect_count) || defined(VK_VERSION_1_2)))", padding: 0 },
    EntryPoint { name: "vkBindOpticalFlowSessionImageNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_optical_flow)", padding: 0 },
    EntryPoint { name: "vkCmdOpticalFlowExecuteNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_optical_flow)", padding: 0 },
    EntryPoint { name: "vkCreateOpticalFlowSessionNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_optical_flow)", padding: 0 },
    EntryPoint { name: "vkDestroyOpticalFlowSessionNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_optical_flow)", padding: 0 },
    EntryPoint { name: "vkCmdBuildPartitionedAccelerationStructuresNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_partitioned_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkGetPartitionedAccelerationStructuresBuildSizesNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_partitioned_acceleration_structure)", padding: 0 },
    EntryPoint { name: "vkBindAccelerationStructureMemoryNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkCmdBuildAccelerationStructureNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkCmdCopyAccelerationStructureNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkCmdTraceRaysNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkCmdWriteAccelerationStructuresPropertiesNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkCompileDeferredNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkCreateAccelerationStructureNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkCreateRayTracingPipelinesNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkDestroyAccelerationStructureNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkGetAccelerationStructureHandleNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkGetAccelerationStructureMemoryRequirementsNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkGetRayTracingShaderGroupHandlesNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_ray_tracing)", padding: 0 },
    EntryPoint { name: "vkCmdSetExclusiveScissorEnableNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_scissor_exclusive) && VK_NV_SCISSOR_EXCLUSIVE_SPEC_VERSION >= 2", padding: 0 },
    EntryPoint { name: "vkCmdSetExclusiveScissorNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_scissor_exclusive)", padding: 0 },
    EntryPoint { name: "vkCmdBindShadingRateImageNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_shading_rate_image)", padding: 0 },
    EntryPoint { name: "vkCmdSetCoarseSampleOrderNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_shading_rate_image)", padding: 0 },
    EntryPoint { name: "vkCmdSetViewportShadingRatePaletteNV", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_NV_shading_rate_image)", padding: 0 },
    EntryPoint { name: "vkCmdBindTileMemoryQCOM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_QCOM_tile_memory_heap)", padding: 0 },
    EntryPoint { name: "vkGetDynamicRenderingTilePropertiesQCOM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_QCOM_tile_properties)", padding: 0 },
    EntryPoint { name: "vkGetFramebufferTilePropertiesQCOM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_QCOM_tile_properties)", padding: 0 },
    EntryPoint { name: "vkCmdBeginPerTileExecutionQCOM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_QCOM_tile_shading)", padding: 0 },
    EntryPoint { name: "vkCmdDispatchTileQCOM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_QCOM_tile_shading)", padding: 0 },
    EntryPoint { name: "vkCmdEndPerTileExecutionQCOM", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_QCOM_tile_shading)", padding: 0 },
    EntryPoint { name: "vkGetScreenBufferPropertiesQNX", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_QNX_external_memory_screen_buffer)", padding: 0 },
    EntryPoint { name: "vkGetDescriptorSetHostMappingVALVE", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VALVE_descriptor_set_host_mapping)", padding: 0 },
    EntryPoint { name: "vkGetDescriptorSetLayoutHostMappingInfoVALVE", kind: EntryKind::DeviceGlobalPrototype, guard: "defined(VK_VALVE_descriptor_set_host_mapping)", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthClampRangeEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_depth_clamp_control)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_depth_clamp_control)))", padding: 0 },
    EntryPoint { name: "vkCmdBindVertexBuffers2EXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetCullModeEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthBoundsTestEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthCompareOpEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthTestEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthWriteEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetFrontFaceEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetPrimitiveTopologyEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetScissorWithCountEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetStencilOpEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetStencilTestEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetViewportWithCountEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthBiasEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state2)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetLogicOpEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state2)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetPatchControlPointsEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state2)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetPrimitiveRestartEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state2)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetRasterizerDiscardEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state2)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetAlphaToCoverageEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetAlphaToOneEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetColorBlendEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetColorBlendEquationEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetColorWriteMaskEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthClampEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetLogicOpEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetPolygonModeEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetRasterizationSamplesEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetSampleMaskEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3)) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetTessellationDomainOriginEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && (defined(VK_KHR_maintenance2) || defined(VK_VERSION_1_1))) || (defined(VK_EXT_shader_object)))", padding: 0 },
    EntryPoint { name: "vkCmdSetRasterizationStreamEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_transform_feedback)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_transform_feedback)))", padding: 0 },
    EntryPoint { name: "vkCmdSetConservativeRasterizationModeEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_conservative_rasterization)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_conservative_rasterization)))", padding: 0 },
    EntryPoint { name: "vkCmdSetExtraPrimitiveOverestimationSizeEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_conservative_rasterization)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_conservative_rasterization)))", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthClipEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_depth_clip_enable)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_depth_clip_enable)))", padding: 0 },
    EntryPoint { name: "vkCmdSetSampleLocationsEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_sample_locations)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_sample_locations)))", padding: 0 },
    EntryPoint { name: "vkCmdSetColorBlendAdvancedEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_blend_operation_advanced)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_blend_operation_advanced)))", padding: 0 },
    EntryPoint { name: "vkCmdSetProvokingVertexModeEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_provoking_vertex)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_provoking_vertex)))", padding: 0 },
    EntryPoint { name: "vkCmdSetLineRasterizationModeEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_line_rasterization)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_line_rasterization)))", padding: 0 },
    EntryPoint { name: "vkCmdSetLineStippleEnableEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_line_rasterization)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_line_rasterization)))", padding: 0 },
    EntryPoint { name: "vkCmdSetDepthClipNegativeOneToOneEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_EXT_depth_clip_control)) || (defined(VK_EXT_shader_object) && defined(VK_EXT_depth_clip_control)))", padding: 0 },
    EntryPoint { name: "vkCmdSetViewportWScalingEnableNV", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_clip_space_w_scaling)) || (defined(VK_EXT_shader_object) && defined(VK_NV_clip_space_w_scaling)))", padding: 0 },
    EntryPoint { name: "vkCmdSetViewportSwizzleNV", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_viewport_swizzle)) || (defined(VK_EXT_shader_object) && defined(VK_NV_viewport_swizzle)))", padding: 0 },
    EntryPoint { name: "vkCmdSetCoverageToColorEnableNV", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_fragment_coverage_to_color)) || (defined(VK_EXT_shader_object) && defined(VK_NV_fragment_coverage_to_color)))", padding: 0 },
    EntryPoint { name: "vkCmdSetCoverageToColorLocationNV", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_fragment_coverage_to_color)) || (defined(VK_EXT_shader_object) && defined(VK_NV_fragment_coverage_to_color)))", padding: 0 },
    EntryPoint { name: "vkCmdSetCoverageModulationModeNV", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_framebuffer_mixed_samples)) || (defined(VK_EXT_shader_object) && defined(VK_NV_framebuffer_mixed_samples)))", padding: 0 },
    EntryPoint { name: "vkCmdSetCoverageModulationTableEnableNV", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_framebuffer_mixed_samples)) || (defined(VK_EXT_shader_object) && defined(VK_NV_framebuffer_mixed_samples)))", padding: 0 },
    EntryPoint { name: "vkCmdSetCoverageModulationTableNV", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_framebuffer_mixed_samples)) || (defined(VK_EXT_shader_object) && defined(VK_NV_framebuffer_mixed_samples)))", padding: 0 },
    EntryPoint { name: "vkCmdSetShadingRateImageEnableNV", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_shading_rate_image)) || (defined(VK_EXT_shader_object) && defined(VK_NV_shading_rate_image)))", padding: 0 },
    EntryPoint { name: "vkCmdSetRepresentativeFragmentTestEnableNV", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_representative_fragment_test)) || (defined(VK_EXT_shader_object) && defined(VK_NV_representative_fragment_test)))", padding: 0 },
    EntryPoint { name: "vkCmdSetCoverageReductionModeNV", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_extended_dynamic_state3) && defined(VK_NV_coverage_reduction_mode)) || (defined(VK_EXT_shader_object) && defined(VK_NV_coverage_reduction_mode)))", padding: 0 },
    EntryPoint { name: "vkGetImageSubresourceLayout2EXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_host_image_copy)) || (defined(VK_EXT_image_compression_control)))", padding: 0 },
    EntryPoint { name: "vkCmdSetVertexInputEXT", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_EXT_shader_object)) || (defined(VK_EXT_vertex_input_dynamic_state)))", padding: 0 },
    EntryPoint { name: "vkCmdPushDescriptorSetWithTemplateKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_KHR_descriptor_update_template) && defined(VK_KHR_push_descriptor)) || (defined(VK_KHR_push_descriptor) && (defined(VK_VERSION_1_1) || defined(VK_KHR_descriptor_update_template))))", padding: 0 },
    EntryPoint { name: "vkGetDeviceGroupPresentCapabilitiesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_KHR_device_group) && defined(VK_KHR_surface)) || (defined(VK_KHR_swapchain) && defined(VK_VERSION_1_1)))", padding: 0 },
    EntryPoint { name: "vkGetDeviceGroupSurfacePresentModesKHR", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_KHR_device_group) && defined(VK_KHR_surface)) || (defined(VK_KHR_swapchain) && defined(VK_VERSION_1_1)))", padding: 0 },
    EntryPoint { name: "vkAcquireNextImage2KHR", kind: EntryKind::DeviceGlobalPrototype, guard: "((defined(VK_KHR_device_group) && defined(VK_KHR_swapchain)) || (defined(VK_KHR_swapchain) && defined(VK_VERSION_1_1)))", padding: 0 },
];

/// Device-specific function-pointer table. Field order and padding
/// match upstream exactly, so the layout is stable regardless of which
/// extension groups are enabled. All fields start null.
#[derive(Clone, Copy, Debug)]
pub struct VolkDeviceTable {
    pub vkAllocateCommandBuffers: PFN_vkAllocateCommandBuffers,
    pub vkAllocateDescriptorSets: PFN_vkAllocateDescriptorSets,
    pub vkAllocateMemory: PFN_vkAllocateMemory,
    pub vkBeginCommandBuffer: PFN_vkBeginCommandBuffer,
    pub vkBindBufferMemory: PFN_vkBindBufferMemory,
    pub vkBindImageMemory: PFN_vkBindImageMemory,
    pub vkCmdBeginQuery: PFN_vkCmdBeginQuery,
    pub vkCmdBeginRenderPass: PFN_vkCmdBeginRenderPass,
    pub vkCmdBindDescriptorSets: PFN_vkCmdBindDescriptorSets,
    pub vkCmdBindIndexBuffer: PFN_vkCmdBindIndexBuffer,
    pub vkCmdBindPipeline: PFN_vkCmdBindPipeline,
    pub vkCmdBindVertexBuffers: PFN_vkCmdBindVertexBuffers,
    pub vkCmdBlitImage: PFN_vkCmdBlitImage,
    pub vkCmdClearAttachments: PFN_vkCmdClearAttachments,
    pub vkCmdClearColorImage: PFN_vkCmdClearColorImage,
    pub vkCmdClearDepthStencilImage: PFN_vkCmdClearDepthStencilImage,
    pub vkCmdCopyBuffer: PFN_vkCmdCopyBuffer,
    pub vkCmdCopyBufferToImage: PFN_vkCmdCopyBufferToImage,
    pub vkCmdCopyImage: PFN_vkCmdCopyImage,
    pub vkCmdCopyImageToBuffer: PFN_vkCmdCopyImageToBuffer,
    pub vkCmdCopyQueryPoolResults: PFN_vkCmdCopyQueryPoolResults,
    pub vkCmdDispatch: PFN_vkCmdDispatch,
    pub vkCmdDispatchIndirect: PFN_vkCmdDispatchIndirect,
    pub vkCmdDraw: PFN_vkCmdDraw,
    pub vkCmdDrawIndexed: PFN_vkCmdDrawIndexed,
    pub vkCmdDrawIndexedIndirect: PFN_vkCmdDrawIndexedIndirect,
    pub vkCmdDrawIndirect: PFN_vkCmdDrawIndirect,
    pub vkCmdEndQuery: PFN_vkCmdEndQuery,
    pub vkCmdEndRenderPass: PFN_vkCmdEndRenderPass,
    pub vkCmdExecuteCommands: PFN_vkCmdExecuteCommands,
    pub vkCmdFillBuffer: PFN_vkCmdFillBuffer,
    pub vkCmdNextSubpass: PFN_vkCmdNextSubpass,
    pub vkCmdPipelineBarrier: PFN_vkCmdPipelineBarrier,
    pub vkCmdPushConstants: PFN_vkCmdPushConstants,
    pub vkCmdResetEvent: PFN_vkCmdResetEvent,
    pub vkCmdResetQueryPool: PFN_vkCmdResetQueryPool,
    pub vkCmdResolveImage: PFN_vkCmdResolveImage,
    pub vkCmdSetBlendConstants: PFN_vkCmdSetBlendConstants,
    pub vkCmdSetDepthBias: PFN_vkCmdSetDepthBias,
    pub vkCmdSetDepthBounds: PFN_vkCmdSetDepthBounds,
    pub vkCmdSetEvent: PFN_vkCmdSetEvent,
    pub vkCmdSetLineWidth: PFN_vkCmdSetLineWidth,
    pub vkCmdSetScissor: PFN_vkCmdSetScissor,
    pub vkCmdSetStencilCompareMask: PFN_vkCmdSetStencilCompareMask,
    pub vkCmdSetStencilReference: PFN_vkCmdSetStencilReference,
    pub vkCmdSetStencilWriteMask: PFN_vkCmdSetStencilWriteMask,
    pub vkCmdSetViewport: PFN_vkCmdSetViewport,
    pub vkCmdUpdateBuffer: PFN_vkCmdUpdateBuffer,
    pub vkCmdWaitEvents: PFN_vkCmdWaitEvents,
    pub vkCmdWriteTimestamp: PFN_vkCmdWriteTimestamp,
    pub vkCreateBuffer: PFN_vkCreateBuffer,
    pub vkCreateBufferView: PFN_vkCreateBufferView,
    pub vkCreateCommandPool: PFN_vkCreateCommandPool,
    pub vkCreateComputePipelines: PFN_vkCreateComputePipelines,
    pub vkCreateDescriptorPool: PFN_vkCreateDescriptorPool,
    pub vkCreateDescriptorSetLayout: PFN_vkCreateDescriptorSetLayout,
    pub vkCreateEvent: PFN_vkCreateEvent,
    pub vkCreateFence: PFN_vkCreateFence,
    pub vkCreateFramebuffer: PFN_vkCreateFramebuffer,
    pub vkCreateGraphicsPipelines: PFN_vkCreateGraphicsPipelines,
    pub vkCreateImage: PFN_vkCreateImage,
    pub vkCreateImageView: PFN_vkCreateImageView,
    pub vkCreatePipelineCache: PFN_vkCreatePipelineCache,
    pub vkCreatePipelineLayout: PFN_vkCreatePipelineLayout,
    pub vkCreateQueryPool: PFN_vkCreateQueryPool,
    pub vkCreateRenderPass: PFN_vkCreateRenderPass,
    pub vkCreateSampler: PFN_vkCreateSampler,
    pub vkCreateSemaphore: PFN_vkCreateSemaphore,
    pub vkCreateShaderModule: PFN_vkCreateShaderModule,
    pub vkDestroyBuffer: PFN_vkDestroyBuffer,
    pub vkDestroyBufferView: PFN_vkDestroyBufferView,
    pub vkDestroyCommandPool: PFN_vkDestroyCommandPool,
    pub vkDestroyDescriptorPool: PFN_vkDestroyDescriptorPool,
    pub vkDestroyDescriptorSetLayout: PFN_vkDestroyDescriptorSetLayout,
    pub vkDestroyDevice: PFN_vkDestroyDevice,
    pub vkDestroyEvent: PFN_vkDestroyEvent,
    pub vkDestroyFence: PFN_vkDestroyFence,
    pub vkDestroyFramebuffer: PFN_vkDestroyFramebuffer,
    pub vkDestroyImage: PFN_vkDestroyImage,
    pub vkDestroyImageView: PFN_vkDestroyImageView,
    pub vkDestroyPipeline: PFN_vkDestroyPipeline,
    pub vkDestroyPipelineCache: PFN_vkDestroyPipelineCache,
    pub vkDestroyPipelineLayout: PFN_vkDestroyPipelineLayout,
    pub vkDestroyQueryPool: PFN_vkDestroyQueryPool,
    pub vkDestroyRenderPass: PFN_vkDestroyRenderPass,
    pub vkDestroySampler: PFN_vkDestroySampler,
    pub vkDestroySemaphore: PFN_vkDestroySemaphore,
    pub vkDestroyShaderModule: PFN_vkDestroyShaderModule,
    pub vkDeviceWaitIdle: PFN_vkDeviceWaitIdle,
    pub vkEndCommandBuffer: PFN_vkEndCommandBuffer,
    pub vkFlushMappedMemoryRanges: PFN_vkFlushMappedMemoryRanges,
    pub vkFreeCommandBuffers: PFN_vkFreeCommandBuffers,
    pub vkFreeDescriptorSets: PFN_vkFreeDescriptorSets,
    pub vkFreeMemory: PFN_vkFreeMemory,
    pub vkGetBufferMemoryRequirements: PFN_vkGetBufferMemoryRequirements,
    pub vkGetDeviceMemoryCommitment: PFN_vkGetDeviceMemoryCommitment,
    pub vkGetDeviceQueue: PFN_vkGetDeviceQueue,
    pub vkGetEventStatus: PFN_vkGetEventStatus,
    pub vkGetFenceStatus: PFN_vkGetFenceStatus,
    pub vkGetImageMemoryRequirements: PFN_vkGetImageMemoryRequirements,
    pub vkGetImageSparseMemoryRequirements: PFN_vkGetImageSparseMemoryRequirements,
    pub vkGetImageSubresourceLayout: PFN_vkGetImageSubresourceLayout,
    pub vkGetPipelineCacheData: PFN_vkGetPipelineCacheData,
    pub vkGetQueryPoolResults: PFN_vkGetQueryPoolResults,
    pub vkGetRenderAreaGranularity: PFN_vkGetRenderAreaGranularity,
    pub vkInvalidateMappedMemoryRanges: PFN_vkInvalidateMappedMemoryRanges,
    pub vkMapMemory: PFN_vkMapMemory,
    pub vkMergePipelineCaches: PFN_vkMergePipelineCaches,
    pub vkQueueBindSparse: PFN_vkQueueBindSparse,
    pub vkQueueSubmit: PFN_vkQueueSubmit,
    pub vkQueueWaitIdle: PFN_vkQueueWaitIdle,
    pub vkResetCommandBuffer: PFN_vkResetCommandBuffer,
    pub vkResetCommandPool: PFN_vkResetCommandPool,
    pub vkResetDescriptorPool: PFN_vkResetDescriptorPool,
    pub vkResetEvent: PFN_vkResetEvent,
    pub vkResetFences: PFN_vkResetFences,
    pub vkSetEvent: PFN_vkSetEvent,
    pub vkUnmapMemory: PFN_vkUnmapMemory,
    pub vkUpdateDescriptorSets: PFN_vkUpdateDescriptorSets,
    pub vkWaitForFences: PFN_vkWaitForFences,
    pub padding_6ce80d51: [PFN_vkVoidFunction; 120],
    pub vkBindBufferMemory2: PFN_vkBindBufferMemory2,
    pub vkBindImageMemory2: PFN_vkBindImageMemory2,
    pub vkCmdDispatchBase: PFN_vkCmdDispatchBase,
    pub vkCmdSetDeviceMask: PFN_vkCmdSetDeviceMask,
    pub vkCreateDescriptorUpdateTemplate: PFN_vkCreateDescriptorUpdateTemplate,
    pub vkCreateSamplerYcbcrConversion: PFN_vkCreateSamplerYcbcrConversion,
    pub vkDestroyDescriptorUpdateTemplate: PFN_vkDestroyDescriptorUpdateTemplate,
    pub vkDestroySamplerYcbcrConversion: PFN_vkDestroySamplerYcbcrConversion,
    pub vkGetBufferMemoryRequirements2: PFN_vkGetBufferMemoryRequirements2,
    pub vkGetDescriptorSetLayoutSupport: PFN_vkGetDescriptorSetLayoutSupport,
    pub vkGetDeviceGroupPeerMemoryFeatures: PFN_vkGetDeviceGroupPeerMemoryFeatures,
    pub vkGetDeviceQueue2: PFN_vkGetDeviceQueue2,
    pub vkGetImageMemoryRequirements2: PFN_vkGetImageMemoryRequirements2,
    pub vkGetImageSparseMemoryRequirements2: PFN_vkGetImageSparseMemoryRequirements2,
    pub vkTrimCommandPool: PFN_vkTrimCommandPool,
    pub vkUpdateDescriptorSetWithTemplate: PFN_vkUpdateDescriptorSetWithTemplate,
    pub padding_1ec56847: [PFN_vkVoidFunction; 16],
    pub vkCmdBeginRenderPass2: PFN_vkCmdBeginRenderPass2,
    pub vkCmdDrawIndexedIndirectCount: PFN_vkCmdDrawIndexedIndirectCount,
    pub vkCmdDrawIndirectCount: PFN_vkCmdDrawIndirectCount,
    pub vkCmdEndRenderPass2: PFN_vkCmdEndRenderPass2,
    pub vkCmdNextSubpass2: PFN_vkCmdNextSubpass2,
    pub vkCreateRenderPass2: PFN_vkCreateRenderPass2,
    pub vkGetBufferDeviceAddress: PFN_vkGetBufferDeviceAddress,
    pub vkGetBufferOpaqueCaptureAddress: PFN_vkGetBufferOpaqueCaptureAddress,
    pub vkGetDeviceMemoryOpaqueCaptureAddress: PFN_vkGetDeviceMemoryOpaqueCaptureAddress,
    pub vkGetSemaphoreCounterValue: PFN_vkGetSemaphoreCounterValue,
    pub vkResetQueryPool: PFN_vkResetQueryPool,
    pub vkSignalSemaphore: PFN_vkSignalSemaphore,
    pub vkWaitSemaphores: PFN_vkWaitSemaphores,
    pub padding_a3e00662: [PFN_vkVoidFunction; 13],
    pub vkCmdBeginRendering: PFN_vkCmdBeginRendering,
    pub vkCmdBindVertexBuffers2: PFN_vkCmdBindVertexBuffers2,
    pub vkCmdBlitImage2: PFN_vkCmdBlitImage2,
    pub vkCmdCopyBuffer2: PFN_vkCmdCopyBuffer2,
    pub vkCmdCopyBufferToImage2: PFN_vkCmdCopyBufferToImage2,
    pub vkCmdCopyImage2: PFN_vkCmdCopyImage2,
    pub vkCmdCopyImageToBuffer2: PFN_vkCmdCopyImageToBuffer2,
    pub vkCmdEndRendering: PFN_vkCmdEndRendering,
    pub vkCmdPipelineBarrier2: PFN_vkCmdPipelineBarrier2,
    pub vkCmdResetEvent2: PFN_vkCmdResetEvent2,
    pub vkCmdResolveImage2: PFN_vkCmdResolveImage2,
    pub vkCmdSetCullMode: PFN_vkCmdSetCullMode,
    pub vkCmdSetDepthBiasEnable: PFN_vkCmdSetDepthBiasEnable,
    pub vkCmdSetDepthBoundsTestEnable: PFN_vkCmdSetDepthBoundsTestEnable,
    pub vkCmdSetDepthCompareOp: PFN_vkCmdSetDepthCompareOp,
    pub vkCmdSetDepthTestEnable: PFN_vkCmdSetDepthTestEnable,
    pub vkCmdSetDepthWriteEnable: PFN_vkCmdSetDepthWriteEnable,
    pub vkCmdSetEvent2: PFN_vkCmdSetEvent2,
    pub vkCmdSetFrontFace: PFN_vkCmdSetFrontFace,
    pub vkCmdSetPrimitiveRestartEnable: PFN_vkCmdSetPrimitiveRestartEnable,
    pub vkCmdSetPrimitiveTopology: PFN_vkCmdSetPrimitiveTopology,
    pub vkCmdSetRasterizerDiscardEnable: PFN_vkCmdSetRasterizerDiscardEnable,
    pub vkCmdSetScissorWithCount: PFN_vkCmdSetScissorWithCount,
    pub vkCmdSetStencilOp: PFN_vkCmdSetStencilOp,
    pub vkCmdSetStencilTestEnable: PFN_vkCmdSetStencilTestEnable,
    pub vkCmdSetViewportWithCount: PFN_vkCmdSetViewportWithCount,
    pub vkCmdWaitEvents2: PFN_vkCmdWaitEvents2,
    pub vkCmdWriteTimestamp2: PFN_vkCmdWriteTimestamp2,
    pub vkCreatePrivateDataSlot: PFN_vkCreatePrivateDataSlot,
    pub vkDestroyPrivateDataSlot: PFN_vkDestroyPrivateDataSlot,
    pub vkGetDeviceBufferMemoryRequirements: PFN_vkGetDeviceBufferMemoryRequirements,
    pub vkGetDeviceImageMemoryRequirements: PFN_vkGetDeviceImageMemoryRequirements,
    pub vkGetDeviceImageSparseMemoryRequirements: PFN_vkGetDeviceImageSparseMemoryRequirements,
    pub vkGetPrivateData: PFN_vkGetPrivateData,
    pub vkQueueSubmit2: PFN_vkQueueSubmit2,
    pub vkSetPrivateData: PFN_vkSetPrivateData,
    pub padding_ee798a88: [PFN_vkVoidFunction; 36],
    pub vkCmdBindDescriptorSets2: PFN_vkCmdBindDescriptorSets2,
    pub vkCmdBindIndexBuffer2: PFN_vkCmdBindIndexBuffer2,
    pub vkCmdPushConstants2: PFN_vkCmdPushConstants2,
    pub vkCmdPushDescriptorSet: PFN_vkCmdPushDescriptorSet,
    pub vkCmdPushDescriptorSet2: PFN_vkCmdPushDescriptorSet2,
    pub vkCmdPushDescriptorSetWithTemplate: PFN_vkCmdPushDescriptorSetWithTemplate,
    pub vkCmdPushDescriptorSetWithTemplate2: PFN_vkCmdPushDescriptorSetWithTemplate2,
    pub vkCmdSetLineStipple: PFN_vkCmdSetLineStipple,
    pub vkCmdSetRenderingAttachmentLocations: PFN_vkCmdSetRenderingAttachmentLocations,
    pub vkCmdSetRenderingInputAttachmentIndices: PFN_vkCmdSetRenderingInputAttachmentIndices,
    pub vkCopyImageToImage: PFN_vkCopyImageToImage,
    pub vkCopyImageToMemory: PFN_vkCopyImageToMemory,
    pub vkCopyMemoryToImage: PFN_vkCopyMemoryToImage,
    pub vkGetDeviceImageSubresourceLayout: PFN_vkGetDeviceImageSubresourceLayout,
    pub vkGetImageSubresourceLayout2: PFN_vkGetImageSubresourceLayout2,
    pub vkGetRenderingAreaGranularity: PFN_vkGetRenderingAreaGranularity,
    pub vkMapMemory2: PFN_vkMapMemory2,
    pub vkTransitionImageLayout: PFN_vkTransitionImageLayout,
    pub vkUnmapMemory2: PFN_vkUnmapMemory2,
    pub padding_82585fa3: [PFN_vkVoidFunction; 19],
    pub vkCmdDispatchGraphAMDX: PFN_vkCmdDispatchGraphAMDX,
    pub vkCmdDispatchGraphIndirectAMDX: PFN_vkCmdDispatchGraphIndirectAMDX,
    pub vkCmdDispatchGraphIndirectCountAMDX: PFN_vkCmdDispatchGraphIndirectCountAMDX,
    pub vkCmdInitializeGraphScratchMemoryAMDX: PFN_vkCmdInitializeGraphScratchMemoryAMDX,
    pub vkCreateExecutionGraphPipelinesAMDX: PFN_vkCreateExecutionGraphPipelinesAMDX,
    pub vkGetExecutionGraphPipelineNodeIndexAMDX: PFN_vkGetExecutionGraphPipelineNodeIndexAMDX,
    pub vkGetExecutionGraphPipelineScratchSizeAMDX: PFN_vkGetExecutionGraphPipelineScratchSizeAMDX,
    pub padding_9d3e2bba: [PFN_vkVoidFunction; 7],
    pub vkAntiLagUpdateAMD: PFN_vkAntiLagUpdateAMD,
    pub padding_cf792fb4: [PFN_vkVoidFunction; 1],
    pub vkCmdWriteBufferMarkerAMD: PFN_vkCmdWriteBufferMarkerAMD,
    pub padding_7836e92f: [PFN_vkVoidFunction; 1],
    pub vkCmdWriteBufferMarker2AMD: PFN_vkCmdWriteBufferMarker2AMD,
    pub padding_bbf9b7bb: [PFN_vkVoidFunction; 1],
    pub vkSetLocalDimmingAMD: PFN_vkSetLocalDimmingAMD,
    pub padding_6b81b2fb: [PFN_vkVoidFunction; 1],
    pub vkCmdDrawIndexedIndirectCountAMD: PFN_vkCmdDrawIndexedIndirectCountAMD,
    pub vkCmdDrawIndirectCountAMD: PFN_vkCmdDrawIndirectCountAMD,
    pub padding_fbfa9964: [PFN_vkVoidFunction; 2],
    pub vkGetShaderInfoAMD: PFN_vkGetShaderInfoAMD,
    pub padding_bfb754b: [PFN_vkVoidFunction; 1],
    pub vkGetAndroidHardwareBufferPropertiesANDROID: PFN_vkGetAndroidHardwareBufferPropertiesANDROID,
    pub vkGetMemoryAndroidHardwareBufferANDROID: PFN_vkGetMemoryAndroidHardwareBufferANDROID,
    pub padding_c67b1beb: [PFN_vkVoidFunction; 2],
    pub vkBindDataGraphPipelineSessionMemoryARM: PFN_vkBindDataGraphPipelineSessionMemoryARM,
    pub vkCmdDispatchDataGraphARM: PFN_vkCmdDispatchDataGraphARM,
    pub vkCreateDataGraphPipelineSessionARM: PFN_vkCreateDataGraphPipelineSessionARM,
    pub vkCreateDataGraphPipelinesARM: PFN_vkCreateDataGraphPipelinesARM,
    pub vkDestroyDataGraphPipelineSessionARM: PFN_vkDestroyDataGraphPipelineSessionARM,
    pub vkGetDataGraphPipelineAvailablePropertiesARM: PFN_vkGetDataGraphPipelineAvailablePropertiesARM,
    pub vkGetDataGraphPipelinePropertiesARM: PFN_vkGetDataGraphPipelinePropertiesARM,
    pub vkGetDataGraphPipelineSessionBindPointRequirementsARM: PFN_vkGetDataGraphPipelineSessionBindPointRequirementsARM,
    pub vkGetDataGraphPipelineSessionMemoryRequirementsARM: PFN_vkGetDataGraphPipelineSessionMemoryRequirementsARM,
    pub padding_894d85d8: [PFN_vkVoidFunction; 9],
    pub vkBindTensorMemoryARM: PFN_vkBindTensorMemoryARM,
    pub vkCmdCopyTensorARM: PFN_vkCmdCopyTensorARM,
    pub vkCreateTensorARM: PFN_vkCreateTensorARM,
    pub vkCreateTensorViewARM: PFN_vkCreateTensorViewARM,
    pub vkDestroyTensorARM: PFN_vkDestroyTensorARM,
    pub vkDestroyTensorViewARM: PFN_vkDestroyTensorViewARM,
    pub vkGetDeviceTensorMemoryRequirementsARM: PFN_vkGetDeviceTensorMemoryRequirementsARM,
    pub vkGetTensorMemoryRequirementsARM: PFN_vkGetTensorMemoryRequirementsARM,
    pub padding_df67a729: [PFN_vkVoidFunction; 8],
    pub vkGetTensorOpaqueCaptureDescriptorDataARM: PFN_vkGetTensorOpaqueCaptureDescriptorDataARM,
    pub vkGetTensorViewOpaqueCaptureDescriptorDataARM: PFN_vkGetTensorViewOpaqueCaptureDescriptorDataARM,
    pub padding_9483bf7e: [PFN_vkVoidFunction; 2],
    pub vkCmdSetAttachmentFeedbackLoopEnableEXT: PFN_vkCmdSetAttachmentFeedbackLoopEnableEXT,
    pub padding_760a41f5: [PFN_vkVoidFunction; 1],
    pub vkGetBufferDeviceAddressEXT: PFN_vkGetBufferDeviceAddressEXT,
    pub padding_3b69d885: [PFN_vkVoidFunction; 1],
    pub vkGetCalibratedTimestampsEXT: PFN_vkGetCalibratedTimestampsEXT,
    pub padding_d0981c89: [PFN_vkVoidFunction; 1],
    pub vkCmdSetColorWriteEnableEXT: PFN_vkCmdSetColorWriteEnableEXT,
    pub padding_d301ecc3: [PFN_vkVoidFunction; 1],
    pub vkCmdBeginConditionalRenderingEXT: PFN_vkCmdBeginConditionalRenderingEXT,
    pub vkCmdEndConditionalRenderingEXT: PFN_vkCmdEndConditionalRenderingEXT,
    pub padding_ab532c18: [PFN_vkVoidFunction; 2],
    pub vkCmdDebugMarkerBeginEXT: PFN_vkCmdDebugMarkerBeginEXT,
    pub vkCmdDebugMarkerEndEXT: PFN_vkCmdDebugMarkerEndEXT,
    pub vkCmdDebugMarkerInsertEXT: PFN_vkCmdDebugMarkerInsertEXT,
    pub vkDebugMarkerSetObjectNameEXT: PFN_vkDebugMarkerSetObjectNameEXT,
    pub vkDebugMarkerSetObjectTagEXT: PFN_vkDebugMarkerSetObjectTagEXT,
    pub padding_89986968: [PFN_vkVoidFunction; 5],
    pub vkCmdSetDepthBias2EXT: PFN_vkCmdSetDepthBias2EXT,
    pub padding_bcddab4d: [PFN_vkVoidFunction; 1],
    pub vkCmdBindDescriptorBufferEmbeddedSamplersEXT: PFN_vkCmdBindDescriptorBufferEmbeddedSamplersEXT,
    pub vkCmdBindDescriptorBuffersEXT: PFN_vkCmdBindDescriptorBuffersEXT,
    pub vkCmdSetDescriptorBufferOffsetsEXT: PFN_vkCmdSetDescriptorBufferOffsetsEXT,
    pub vkGetBufferOpaqueCaptureDescriptorDataEXT: PFN_vkGetBufferOpaqueCaptureDescriptorDataEXT,
    pub vkGetDescriptorEXT: PFN_vkGetDescriptorEXT,
    pub vkGetDescriptorSetLayoutBindingOffsetEXT: PFN_vkGetDescriptorSetLayoutBindingOffsetEXT,
    pub vkGetDescriptorSetLayoutSizeEXT: PFN_vkGetDescriptorSetLayoutSizeEXT,
    pub vkGetImageOpaqueCaptureDescriptorDataEXT: PFN_vkGetImageOpaqueCaptureDescriptorDataEXT,
    pub vkGetImageViewOpaqueCaptureDescriptorDataEXT: PFN_vkGetImageViewOpaqueCaptureDescriptorDataEXT,
    pub vkGetSamplerOpaqueCaptureDescriptorDataEXT: PFN_vkGetSamplerOpaqueCaptureDescriptorDataEXT,
    pub padding_80aa973c: [PFN_vkVoidFunction; 10],
    pub vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT: PFN_vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT,
    pub padding_98d0fb33: [PFN_vkVoidFunction; 1],
    pub vkGetDeviceFaultInfoEXT: PFN_vkGetDeviceFaultInfoEXT,
    pub padding_55095419: [PFN_vkVoidFunction; 1],
    pub vkCmdExecuteGeneratedCommandsEXT: PFN_vkCmdExecuteGeneratedCommandsEXT,
    pub vkCmdPreprocessGeneratedCommandsEXT: PFN_vkCmdPreprocessGeneratedCommandsEXT,
    pub vkCreateIndirectCommandsLayoutEXT: PFN_vkCreateIndirectCommandsLayoutEXT,
    pub vkCreateIndirectExecutionSetEXT: PFN_vkCreateIndirectExecutionSetEXT,
    pub vkDestroyIndirectCommandsLayoutEXT: PFN_vkDestroyIndirectCommandsLayoutEXT,
    pub vkDestroyIndirectExecutionSetEXT: PFN_vkDestroyIndirectExecutionSetEXT,
    pub vkGetGeneratedCommandsMemoryRequirementsEXT: PFN_vkGetGeneratedCommandsMemoryRequirementsEXT,
    pub vkUpdateIndirectExecutionSetPipelineEXT: PFN_vkUpdateIndirectExecutionSetPipelineEXT,
    pub vkUpdateIndirectExecutionSetShaderEXT: PFN_vkUpdateIndirectExecutionSetShaderEXT,
    pub padding_7ba7ebaa: [PFN_vkVoidFunction; 9],
    pub vkCmdSetDiscardRectangleEXT: PFN_vkCmdSetDiscardRectangleEXT,
    pub padding_d6355c2: [PFN_vkVoidFunction; 1],
    pub vkCmdSetDiscardRectangleEnableEXT: PFN_vkCmdSetDiscardRectangleEnableEXT,
    pub vkCmdSetDiscardRectangleModeEXT: PFN_vkCmdSetDiscardRectangleModeEXT,
    pub padding_7bb44f77: [PFN_vkVoidFunction; 2],
    pub vkDisplayPowerControlEXT: PFN_vkDisplayPowerControlEXT,
    pub vkGetSwapchainCounterEXT: PFN_vkGetSwapchainCounterEXT,
    pub vkRegisterDeviceEventEXT: PFN_vkRegisterDeviceEventEXT,
    pub vkRegisterDisplayEventEXT: PFN_vkRegisterDisplayEventEXT,
    pub padding_d30dfaaf: [PFN_vkVoidFunction; 4],
    pub vkGetMemoryHostPointerPropertiesEXT: PFN_vkGetMemoryHostPointerPropertiesEXT,
    pub padding_357656e9: [PFN_vkVoidFunction; 1],
    pub vkGetMemoryMetalHandleEXT: PFN_vkGetMemoryMetalHandleEXT,
    pub vkGetMemoryMetalHandlePropertiesEXT: PFN_vkGetMemoryMetalHandlePropertiesEXT,
    pub padding_37d43fb: [PFN_vkVoidFunction; 2],
    pub vkCmdEndRendering2EXT: PFN_vkCmdEndRendering2EXT,
    pub padding_9c90cf11: [PFN_vkVoidFunction; 1],
    pub vkAcquireFullScreenExclusiveModeEXT: PFN_vkAcquireFullScreenExclusiveModeEXT,
    pub vkReleaseFullScreenExclusiveModeEXT: PFN_vkReleaseFullScreenExclusiveModeEXT,
    pub padding_3859df46: [PFN_vkVoidFunction; 2],
    pub vkGetDeviceGroupSurfacePresentModes2EXT: PFN_vkGetDeviceGroupSurfacePresentModes2EXT,
    pub padding_e5b48b5b: [PFN_vkVoidFunction; 1],
    pub vkSetHdrMetadataEXT: PFN_vkSetHdrMetadataEXT,
    pub padding_ca6d733c: [PFN_vkVoidFunction; 1],
    pub vkCopyImageToImageEXT: PFN_vkCopyImageToImageEXT,
    pub vkCopyImageToMemoryEXT: PFN_vkCopyImageToMemoryEXT,
    pub vkCopyMemoryToImageEXT: PFN_vkCopyMemoryToImageEXT,
    pub vkTransitionImageLayoutEXT: PFN_vkTransitionImageLayoutEXT,
    pub padding_dd6d9b61: [PFN_vkVoidFunction; 4],
    pub vkResetQueryPoolEXT: PFN_vkResetQueryPoolEXT,
    pub padding_34e58bd3: [PFN_vkVoidFunction; 1],
    pub vkGetImageDrmFormatModifierPropertiesEXT: PFN_vkGetImageDrmFormatModifierPropertiesEXT,
    pub padding_eb50dc14: [PFN_vkVoidFunction; 1],
    pub vkCmdSetLineStippleEXT: PFN_vkCmdSetLineStippleEXT,
    pub padding_8a212c37: [PFN_vkVoidFunction; 1],
    pub vkCmdDrawMeshTasksEXT: PFN_vkCmdDrawMeshTasksEXT,
    pub vkCmdDrawMeshTasksIndirectEXT: PFN_vkCmdDrawMeshTasksIndirectEXT,
    pub padding_f65e838: [PFN_vkVoidFunction; 2],
    pub vkCmdDrawMeshTasksIndirectCountEXT: PFN_vkCmdDrawMeshTasksIndirectCountEXT,
    pub padding_dcbaac2f: [PFN_vkVoidFunction; 1],
    pub vkExportMetalObjectsEXT: PFN_vkExportMetalObjectsEXT,
    pub padding_df21f735: [PFN_vkVoidFunction; 1],
    pub vkCmdDrawMultiEXT: PFN_vkCmdDrawMultiEXT,
    pub vkCmdDrawMultiIndexedEXT: PFN_vkCmdDrawMultiIndexedEXT,
    pub padding_ce8b93b6: [PFN_vkVoidFunction; 2],
    pub vkBuildMicromapsEXT: PFN_vkBuildMicromapsEXT,
    pub vkCmdBuildMicromapsEXT: PFN_vkCmdBuildMicromapsEXT,
    pub vkCmdCopyMemoryToMicromapEXT: PFN_vkCmdCopyMemoryToMicromapEXT,
    pub vkCmdCopyMicromapEXT: PFN_vkCmdCopyMicromapEXT,
    pub vkCmdCopyMicromapToMemoryEXT: PFN_vkCmdCopyMicromapToMemoryEXT,
    pub vkCmdWriteMicromapsPropertiesEXT: PFN_vkCmdWriteMicromapsPropertiesEXT,
    pub vkCopyMemoryToMicromapEXT: PFN_vkCopyMemoryToMicromapEXT,
    pub vkCopyMicromapEXT: PFN_vkCopyMicromapEXT,
    pub vkCopyMicromapToMemoryEXT: PFN_vkCopyMicromapToMemoryEXT,
    pub vkCreateMicromapEXT: PFN_vkCreateMicromapEXT,
    pub vkDestroyMicromapEXT: PFN_vkDestroyMicromapEXT,
    pub vkGetDeviceMicromapCompatibilityEXT: PFN_vkGetDeviceMicromapCompatibilityEXT,
    pub vkGetMicromapBuildSizesEXT: PFN_vkGetMicromapBuildSizesEXT,
    pub vkWriteMicromapsPropertiesEXT: PFN_vkWriteMicromapsPropertiesEXT,
    pub padding_fa41e53c: [PFN_vkVoidFunction; 14],
    pub vkSetDeviceMemoryPriorityEXT: PFN_vkSetDeviceMemoryPriorityEXT,
    pub padding_b2d2c2d7: [PFN_vkVoidFunction; 1],
    pub vkGetPipelinePropertiesEXT: PFN_vkGetPipelinePropertiesEXT,
    pub padding_11313020: [PFN_vkVoidFunction; 1],
    pub vkCreatePrivateDataSlotEXT: PFN_vkCreatePrivateDataSlotEXT,
    pub vkDestroyPrivateDataSlotEXT: PFN_vkDestroyPrivateDataSlotEXT,
    pub vkGetPrivateDataEXT: PFN_vkGetPrivateDataEXT,
    pub vkSetPrivateDataEXT: PFN_vkSetPrivateDataEXT,
    pub padding_108010f: [PFN_vkVoidFunction; 4],
    pub vkCmdSetSampleLocationsEXT: PFN_vkCmdSetSampleLocationsEXT,
    pub padding_26f9079f: [PFN_vkVoidFunction; 1],
    pub vkGetShaderModuleCreateInfoIdentifierEXT: PFN_vkGetShaderModuleCreateInfoIdentifierEXT,
    pub vkGetShaderModuleIdentifierEXT: PFN_vkGetShaderModuleIdentifierEXT,
    pub padding_e10c8f86: [PFN_vkVoidFunction; 2],
    pub vkCmdBindShadersEXT: PFN_vkCmdBindShadersEXT,
    pub vkCreateShadersEXT: PFN_vkCreateShadersEXT,
    pub vkDestroyShaderEXT: PFN_vkDestroyShaderEXT,
    pub vkGetShaderBinaryDataEXT: PFN_vkGetShaderBinaryDataEXT,
    pub padding_374f3e18: [PFN_vkVoidFunction; 4],
    pub vkReleaseSwapchainImagesEXT: PFN_vkReleaseSwapchainImagesEXT,
    pub padding_ea55bf74: [PFN_vkVoidFunction; 1],
    pub vkCmdBeginQueryIndexedEXT: PFN_vkCmdBeginQueryIndexedEXT,
    pub vkCmdBeginTransformFeedbackEXT: PFN_vkCmdBeginTransformFeedbackEXT,
    pub vkCmdBindTransformFeedbackBuffersEXT: PFN_vkCmdBindTransformFeedbackBuffersEXT,
    pub vkCmdDrawIndirectByteCountEXT: PFN_vkCmdDrawIndirectByteCountEXT,
    pub vkCmdEndQueryIndexedEXT: PFN_vkCmdEndQueryIndexedEXT,
    pub vkCmdEndTransformFeedbackEXT: PFN_vkCmdEndTransformFeedbackEXT,
    pub padding_36980658: [PFN_vkVoidFunction; 6],
    pub vkCreateValidationCacheEXT: PFN_vkCreateValidationCacheEXT,
    pub vkDestroyValidationCacheEXT: PFN_vkDestroyValidationCacheEXT,
    pub vkGetValidationCacheDataEXT: PFN_vkGetValidationCacheDataEXT,
    pub vkMergeValidationCachesEXT: PFN_vkMergeValidationCachesEXT,
    pub padding_b4f2df29: [PFN_vkVoidFunction; 4],
    pub vkCreateBufferCollectionFUCHSIA: PFN_vkCreateBufferCollectionFUCHSIA,
    pub vkDestroyBufferCollectionFUCHSIA: PFN_vkDestroyBufferCollectionFUCHSIA,
    pub vkGetBufferCollectionPropertiesFUCHSIA: PFN_vkGetBufferCollectionPropertiesFUCHSIA,
    pub vkSetBufferCollectionBufferConstraintsFUCHSIA: PFN_vkSetBufferCollectionBufferConstraintsFUCHSIA,
    pub vkSetBufferCollectionImageConstraintsFUCHSIA: PFN_vkSetBufferCollectionImageConstraintsFUCHSIA,
    pub padding_8eaa27bc: [PFN_vkVoidFunction; 5],
    pub vkGetMemoryZirconHandleFUCHSIA: PFN_vkGetMemoryZirconHandleFUCHSIA,
    pub vkGetMemoryZirconHandlePropertiesFUCHSIA: PFN_vkGetMemoryZirconHandlePropertiesFUCHSIA,
    pub padding_e3cb8a67: [PFN_vkVoidFunction; 2],
    pub vkGetSemaphoreZirconHandleFUCHSIA: PFN_vkGetSemaphoreZirconHandleFUCHSIA,
    pub vkImportSemaphoreZirconHandleFUCHSIA: PFN_vkImportSemaphoreZirconHandleFUCHSIA,
    pub padding_3df6f656: [PFN_vkVoidFunction; 2],
    pub vkGetPastPresentationTimingGOOGLE: PFN_vkGetPastPresentationTimingGOOGLE,
    pub vkGetRefreshCycleDurationGOOGLE: PFN_vkGetRefreshCycleDurationGOOGLE,
    pub padding_2a6f50cd: [PFN_vkVoidFunction; 2],
    pub vkCmdDrawClusterHUAWEI: PFN_vkCmdDrawClusterHUAWEI,
    pub vkCmdDrawClusterIndirectHUAWEI: PFN_vkCmdDrawClusterIndirectHUAWEI,
    pub padding_75b97be6: [PFN_vkVoidFunction; 2],
    pub vkCmdBindInvocationMaskHUAWEI: PFN_vkCmdBindInvocationMaskHUAWEI,
    pub padding_c3a4569f: [PFN_vkVoidFunction; 1],
    pub vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI: PFN_vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI,
    pub padding_2e923f32: [PFN_vkVoidFunction; 1],
    pub vkCmdSubpassShadingHUAWEI: PFN_vkCmdSubpassShadingHUAWEI,
    pub padding_f766fdf5: [PFN_vkVoidFunction; 1],
    pub vkAcquirePerformanceConfigurationINTEL: PFN_vkAcquirePerformanceConfigurationINTEL,
    pub vkCmdSetPerformanceMarkerINTEL: PFN_vkCmdSetPerformanceMarkerINTEL,
    pub vkCmdSetPerformanceOverrideINTEL: PFN_vkCmdSetPerformanceOverrideINTEL,
    pub vkCmdSetPerformanceStreamMarkerINTEL: PFN_vkCmdSetPerformanceStreamMarkerINTEL,
    pub vkGetPerformanceParameterINTEL: PFN_vkGetPerformanceParameterINTEL,
    pub vkInitializePerformanceApiINTEL: PFN_vkInitializePerformanceApiINTEL,
    pub vkQueueSetPerformanceConfigurationINTEL: PFN_vkQueueSetPerformanceConfigurationINTEL,
    pub vkReleasePerformanceConfigurationINTEL: PFN_vkReleasePerformanceConfigurationINTEL,
    pub vkUninitializePerformanceApiINTEL: PFN_vkUninitializePerformanceApiINTEL,
    pub padding_495a0a0b: [PFN_vkVoidFunction; 9],
    pub vkBuildAccelerationStructuresKHR: PFN_vkBuildAccelerationStructuresKHR,
    pub vkCmdBuildAccelerationStructuresIndirectKHR: PFN_vkCmdBuildAccelerationStructuresIndirectKHR,
    pub vkCmdBuildAccelerationStructuresKHR: PFN_vkCmdBuildAccelerationStructuresKHR,
    pub vkCmdCopyAccelerationStructureKHR: PFN_vkCmdCopyAccelerationStructureKHR,
    pub vkCmdCopyAccelerationStructureToMemoryKHR: PFN_vkCmdCopyAccelerationStructureToMemoryKHR,
    pub vkCmdCopyMemoryToAccelerationStructureKHR: PFN_vkCmdCopyMemoryToAccelerationStructureKHR,
    pub vkCmdWriteAccelerationStructuresPropertiesKHR: PFN_vkCmdWriteAccelerationStructuresPropertiesKHR,
    pub vkCopyAccelerationStructureKHR: PFN_vkCopyAccelerationStructureKHR,
    pub vkCopyAccelerationStructureToMemoryKHR: PFN_vkCopyAccelerationStructureToMemoryKHR,
    pub vkCopyMemoryToAccelerationStructureKHR: PFN_vkCopyMemoryToAccelerationStructureKHR,
    pub vkCreateAccelerationStructureKHR: PFN_vkCreateAccelerationStructureKHR,
    pub vkDestroyAccelerationStructureKHR: PFN_vkDestroyAccelerationStructureKHR,
    pub vkGetAccelerationStructureBuildSizesKHR: PFN_vkGetAccelerationStructureBuildSizesKHR,
    pub vkGetAccelerationStructureDeviceAddressKHR: PFN_vkGetAccelerationStructureDeviceAddressKHR,
    pub vkGetDeviceAccelerationStructureCompatibilityKHR: PFN_vkGetDeviceAccelerationStructureCompatibilityKHR,
    pub vkWriteAccelerationStructuresPropertiesKHR: PFN_vkWriteAccelerationStructuresPropertiesKHR,
    pub padding_5a999b78: [PFN_vkVoidFunction; 16],
    pub vkBindBufferMemory2KHR: PFN_vkBindBufferMemory2KHR,
    pub vkBindImageMemory2KHR: PFN_vkBindImageMemory2KHR,
    pub padding_ed8481f5: [PFN_vkVoidFunction; 2],
    pub vkGetBufferDeviceAddressKHR: PFN_vkGetBufferDeviceAddressKHR,
    pub vkGetBufferOpaqueCaptureAddressKHR: PFN_vkGetBufferOpaqueCaptureAddressKHR,
    pub vkGetDeviceMemoryOpaqueCaptureAddressKHR: PFN_vkGetDeviceMemoryOpaqueCaptureAddressKHR,
    pub padding_178fdf81: [PFN_vkVoidFunction; 3],
    pub vkGetCalibratedTimestampsKHR: PFN_vkGetCalibratedTimestampsKHR,
    pub padding_8fd6f40d: [PFN_vkVoidFunction; 1],
    pub vkCmdBlitImage2KHR: PFN_vkCmdBlitImage2KHR,
    pub vkCmdCopyBuffer2KHR: PFN_vkCmdCopyBuffer2KHR,
    pub vkCmdCopyBufferToImage2KHR: PFN_vkCmdCopyBufferToImage2KHR,
    pub vkCmdCopyImage2KHR: PFN_vkCmdCopyImage2KHR,
    pub vkCmdCopyImageToBuffer2KHR: PFN_vkCmdCopyImageToBuffer2KHR,
    pub vkCmdResolveImage2KHR: PFN_vkCmdResolveImage2KHR,
    pub padding_4c841ff2: [PFN_vkVoidFunction; 6],
    pub vkCmdBeginRenderPass2KHR: PFN_vkCmdBeginRenderPass2KHR,
    pub vkCmdEndRenderPass2KHR: PFN_vkCmdEndRenderPass2KHR,
    pub vkCmdNextSubpass2KHR: PFN_vkCmdNextSubpass2KHR,
    pub vkCreateRenderPass2KHR: PFN_vkCreateRenderPass2KHR,
    pub padding_2a0a8727: [PFN_vkVoidFunction; 4],
    pub vkCreateDeferredOperationKHR: PFN_vkCreateDeferredOperationKHR,
    pub vkDeferredOperationJoinKHR: PFN_vkDeferredOperationJoinKHR,
    pub vkDestroyDeferredOperationKHR: PFN_vkDestroyDeferredOperationKHR,
    pub vkGetDeferredOperationMaxConcurrencyKHR: PFN_vkGetDeferredOperationMaxConcurrencyKHR,
    pub vkGetDeferredOperationResultKHR: PFN_vkGetDeferredOperationResultKHR,
    pub padding_346287bb: [PFN_vkVoidFunction; 5],
    pub vkCreateDescriptorUpdateTemplateKHR: PFN_vkCreateDescriptorUpdateTemplateKHR,
    pub vkDestroyDescriptorUpdateTemplateKHR: PFN_vkDestroyDescriptorUpdateTemplateKHR,
    pub vkUpdateDescriptorSetWithTemplateKHR: PFN_vkUpdateDescriptorSetWithTemplateKHR,
    pub padding_3d63aec0: [PFN_vkVoidFunction; 3],
    pub vkCmdDispatchBaseKHR: PFN_vkCmdDispatchBaseKHR,
    pub vkCmdSetDeviceMaskKHR: PFN_vkCmdSetDeviceMaskKHR,
    pub vkGetDeviceGroupPeerMemoryFeaturesKHR: PFN_vkGetDeviceGroupPeerMemoryFeaturesKHR,
    pub padding_5ebe16bd: [PFN_vkVoidFunction; 3],
    pub vkCreateSharedSwapchainsKHR: PFN_vkCreateSharedSwapchainsKHR,
    pub padding_12099367: [PFN_vkVoidFunction; 1],
    pub vkCmdDrawIndexedIndirectCountKHR: PFN_vkCmdDrawIndexedIndirectCountKHR,
    pub vkCmdDrawIndirectCountKHR: PFN_vkCmdDrawIndirectCountKHR,
    pub padding_7b5bc4c1: [PFN_vkVoidFunction; 2],
    pub vkCmdBeginRenderingKHR: PFN_vkCmdBeginRenderingKHR,
    pub vkCmdEndRenderingKHR: PFN_vkCmdEndRenderingKHR,
    pub padding_b80f75a5: [PFN_vkVoidFunction; 2],
    pub vkCmdSetRenderingAttachmentLocationsKHR: PFN_vkCmdSetRenderingAttachmentLocationsKHR,
    pub vkCmdSetRenderingInputAttachmentIndicesKHR: PFN_vkCmdSetRenderingInputAttachmentIndicesKHR,
    pub padding_b1510532: [PFN_vkVoidFunction; 2],
    pub vkGetFenceFdKHR: PFN_vkGetFenceFdKHR,
    pub vkImportFenceFdKHR: PFN_vkImportFenceFdKHR,
    pub padding_a2c787d5: [PFN_vkVoidFunction; 2],
    pub vkGetFenceWin32HandleKHR: PFN_vkGetFenceWin32HandleKHR,
    pub vkImportFenceWin32HandleKHR: PFN_vkImportFenceWin32HandleKHR,
    pub padding_55d8e6a9: [PFN_vkVoidFunction; 2],
    pub vkGetMemoryFdKHR: PFN_vkGetMemoryFdKHR,
    pub vkGetMemoryFdPropertiesKHR: PFN_vkGetMemoryFdPropertiesKHR,
    pub padding_982d9e19: [PFN_vkVoidFunction; 2],
    pub vkGetMemoryWin32HandleKHR: PFN_vkGetMemoryWin32HandleKHR,
    pub vkGetMemoryWin32HandlePropertiesKHR: PFN_vkGetMemoryWin32HandlePropertiesKHR,
    pub padding_4af9e25a: [PFN_vkVoidFunction; 2],
    pub vkGetSemaphoreFdKHR: PFN_vkGetSemaphoreFdKHR,
    pub vkImportSemaphoreFdKHR: PFN_vkImportSemaphoreFdKHR,
    pub padding_2237b7cf: [PFN_vkVoidFunction; 2],
    pub vkGetSemaphoreWin32HandleKHR: PFN_vkGetSemaphoreWin32HandleKHR,
    pub vkImportSemaphoreWin32HandleKHR: PFN_vkImportSemaphoreWin32HandleKHR,
    pub padding_c18dea52: [PFN_vkVoidFunction; 2],
    pub vkCmdSetFragmentShadingRateKHR: PFN_vkCmdSetFragmentShadingRateKHR,
    pub padding_f91b0a90: [PFN_vkVoidFunction; 1],
    pub vkGetBufferMemoryRequirements2KHR: PFN_vkGetBufferMemoryRequirements2KHR,
    pub vkGetImageMemoryRequirements2KHR: PFN_vkGetImageMemoryRequirements2KHR,
    pub vkGetImageSparseMemoryRequirements2KHR: PFN_vkGetImageSparseMemoryRequirements2KHR,
    pub padding_79d9c5c4: [PFN_vkVoidFunction; 3],
    pub vkCmdSetLineStippleKHR: PFN_vkCmdSetLineStippleKHR,
    pub padding_83c2939: [PFN_vkVoidFunction; 1],
    pub vkTrimCommandPoolKHR: PFN_vkTrimCommandPoolKHR,
    pub padding_4b372c56: [PFN_vkVoidFunction; 1],
    pub vkGetDescriptorSetLayoutSupportKHR: PFN_vkGetDescriptorSetLayoutSupportKHR,
    pub padding_5ea7858d: [PFN_vkVoidFunction; 1],
    pub vkGetDeviceBufferMemoryRequirementsKHR: PFN_vkGetDeviceBufferMemoryRequirementsKHR,
    pub vkGetDeviceImageMemoryRequirementsKHR: PFN_vkGetDeviceImageMemoryRequirementsKHR,
    pub vkGetDeviceImageSparseMemoryRequirementsKHR: PFN_vkGetDeviceImageSparseMemoryRequirementsKHR,
    pub padding_8e2d4198: [PFN_vkVoidFunction; 3],
    pub vkCmdBindIndexBuffer2KHR: PFN_vkCmdBindIndexBuffer2KHR,
    pub vkGetDeviceImageSubresourceLayoutKHR: PFN_vkGetDeviceImageSubresourceLayoutKHR,
    pub vkGetImageSubresourceLayout2KHR: PFN_vkGetImageSubresourceLayout2KHR,
    pub vkGetRenderingAreaGranularityKHR: PFN_vkGetRenderingAreaGranularityKHR,
    pub padding_37040339: [PFN_vkVoidFunction; 4],
    pub vkCmdBindDescriptorSets2KHR: PFN_vkCmdBindDescriptorSets2KHR,
    pub vkCmdPushConstants2KHR: PFN_vkCmdPushConstants2KHR,
    pub padding_442955d8: [PFN_vkVoidFunction; 2],
    pub vkCmdPushDescriptorSet2KHR: PFN_vkCmdPushDescriptorSet2KHR,
    pub vkCmdPushDescriptorSetWithTemplate2KHR: PFN_vkCmdPushDescriptorSetWithTemplate2KHR,
    pub padding_80e8513f: [PFN_vkVoidFunction; 2],
    pub vkCmdBindDescriptorBufferEmbeddedSamplers2EXT: PFN_vkCmdBindDescriptorBufferEmbeddedSamplers2EXT,
    pub vkCmdSetDescriptorBufferOffsets2EXT: PFN_vkCmdSetDescriptorBufferOffsets2EXT,
    pub padding_2816b9cd: [PFN_vkVoidFunction; 2],
    pub vkMapMemory2KHR: PFN_vkMapMemory2KHR,
    pub vkUnmapMemory2KHR: PFN_vkUnmapMemory2KHR,
    pub padding_5a6d8986: [PFN_vkVoidFunction; 2],
    pub vkAcquireProfilingLockKHR: PFN_vkAcquireProfilingLockKHR,
    pub vkReleaseProfilingLockKHR: PFN_vkReleaseProfilingLockKHR,
    pub padding_76f2673b: [PFN_vkVoidFunction; 2],
    pub vkCreatePipelineBinariesKHR: PFN_vkCreatePipelineBinariesKHR,
    pub vkDestroyPipelineBinaryKHR: PFN_vkDestroyPipelineBinaryKHR,
    pub vkGetPipelineBinaryDataKHR: PFN_vkGetPipelineBinaryDataKHR,
    pub vkGetPipelineKeyKHR: PFN_vkGetPipelineKeyKHR,
    pub vkReleaseCapturedPipelineDataKHR: PFN_vkReleaseCapturedPipelineDataKHR,
    pub padding_65232810: [PFN_vkVoidFunction; 5],
    pub vkGetPipelineExecutableInternalRepresentationsKHR: PFN_vkGetPipelineExecutableInternalRepresentationsKHR,
    pub vkGetPipelineExecutablePropertiesKHR: PFN_vkGetPipelineExecutablePropertiesKHR,
    pub vkGetPipelineExecutableStatisticsKHR: PFN_vkGetPipelineExecutableStatisticsKHR,
    pub padding_f7629b1e: [PFN_vkVoidFunction; 3],
    pub vkWaitForPresentKHR: PFN_vkWaitForPresentKHR,
    pub padding_b16cbe03: [PFN_vkVoidFunction; 1],
    pub vkWaitForPresent2KHR: PFN_vkWaitForPresent2KHR,
    pub padding_7401483a: [PFN_vkVoidFunction; 1],
    pub vkCmdPushDescriptorSetKHR: PFN_vkCmdPushDescriptorSetKHR,
    pub padding_8f7712ad: [PFN_vkVoidFunction; 1],
    pub vkCmdTraceRaysIndirect2KHR: PFN_vkCmdTraceRaysIndirect2KHR,
    pub padding_dd5f9b4a: [PFN_vkVoidFunction; 1],
    pub vkCmdSetRayTracingPipelineStackSizeKHR: PFN_vkCmdSetRayTracingPipelineStackSizeKHR,
    pub vkCmdTraceRaysIndirectKHR: PFN_vkCmdTraceRaysIndirectKHR,
    pub vkCmdTraceRaysKHR: PFN_vkCmdTraceRaysKHR,
    pub vkCreateRayTracingPipelinesKHR: PFN_vkCreateRayTracingPipelinesKHR,
    pub vkGetRayTracingCaptureReplayShaderGroupHandlesKHR: PFN_vkGetRayTracingCaptureReplayShaderGroupHandlesKHR,
    pub vkGetRayTracingShaderGroupHandlesKHR: PFN_vkGetRayTracingShaderGroupHandlesKHR,
    pub vkGetRayTracingShaderGroupStackSizeKHR: PFN_vkGetRayTracingShaderGroupStackSizeKHR,
    pub padding_af99aedc: [PFN_vkVoidFunction; 7],
    pub vkCreateSamplerYcbcrConversionKHR: PFN_vkCreateSamplerYcbcrConversionKHR,
    pub vkDestroySamplerYcbcrConversionKHR: PFN_vkDestroySamplerYcbcrConversionKHR,
    pub padding_88e61b30: [PFN_vkVoidFunction; 2],
    pub vkGetSwapchainStatusKHR: PFN_vkGetSwapchainStatusKHR,
    pub padding_1ff3379: [PFN_vkVoidFunction; 1],
    pub vkAcquireNextImageKHR: PFN_vkAcquireNextImageKHR,
    pub vkCreateSwapchainKHR: PFN_vkCreateSwapchainKHR,
    pub vkDestroySwapchainKHR: PFN_vkDestroySwapchainKHR,
    pub vkGetSwapchainImagesKHR: PFN_vkGetSwapchainImagesKHR,
    pub vkQueuePresentKHR: PFN_vkQueuePresentKHR,
    pub padding_a1de893b: [PFN_vkVoidFunction; 5],
    pub vkReleaseSwapchainImagesKHR: PFN_vkReleaseSwapchainImagesKHR,
    pub padding_e032d5c4: [PFN_vkVoidFunction; 1],
    pub vkCmdPipelineBarrier2KHR: PFN_vkCmdPipelineBarrier2KHR,
    pub vkCmdResetEvent2KHR: PFN_vkCmdResetEvent2KHR,
    pub vkCmdSetEvent2KHR: PFN_vkCmdSetEvent2KHR,
    pub vkCmdWaitEvents2KHR: PFN_vkCmdWaitEvents2KHR,
    pub vkCmdWriteTimestamp2KHR: PFN_vkCmdWriteTimestamp2KHR,
    pub vkQueueSubmit2KHR: PFN_vkQueueSubmit2KHR,
    pub padding_e85bf128: [PFN_vkVoidFunction; 6],
    pub vkGetSemaphoreCounterValueKHR: PFN_vkGetSemaphoreCounterValueKHR,
    pub vkSignalSemaphoreKHR: PFN_vkSignalSemaphoreKHR,
    pub vkWaitSemaphoresKHR: PFN_vkWaitSemaphoresKHR,
    pub padding_c799d931: [PFN_vkVoidFunction; 3],
    pub vkCmdDecodeVideoKHR: PFN_vkCmdDecodeVideoKHR,
    pub padding_7a7cc7ad: [PFN_vkVoidFunction; 1],
    pub vkCmdEncodeVideoKHR: PFN_vkCmdEncodeVideoKHR,
    pub vkGetEncodedVideoSessionParametersKHR: PFN_vkGetEncodedVideoSessionParametersKHR,
    pub padding_f2997fb4: [PFN_vkVoidFunction; 2],
    pub vkBindVideoSessionMemoryKHR: PFN_vkBindVideoSessionMemoryKHR,
    pub vkCmdBeginVideoCodingKHR: PFN_vkCmdBeginVideoCodingKHR,
    pub vkCmdControlVideoCodingKHR: PFN_vkCmdControlVideoCodingKHR,
    pub vkCmdEndVideoCodingKHR: PFN_vkCmdEndVideoCodingKHR,
    pub vkCreateVideoSessionKHR: PFN_vkCreateVideoSessionKHR,
    pub vkCreateVideoSessionParametersKHR: PFN_vkCreateVideoSessionParametersKHR,
    pub vkDestroyVideoSessionKHR: PFN_vkDestroyVideoSessionKHR,
    pub vkDestroyVideoSessionParametersKHR: PFN_vkDestroyVideoSessionParametersKHR,
    pub vkGetVideoSessionMemoryRequirementsKHR: PFN_vkGetVideoSessionMemoryRequirementsKHR,
    pub vkUpdateVideoSessionParametersKHR: PFN_vkUpdateVideoSessionParametersKHR,
    pub padding_98fb7016: [PFN_vkVoidFunction; 10],
    pub vkCmdCuLaunchKernelNVX: PFN_vkCmdCuLaunchKernelNVX,
    pub vkCreateCuFunctionNVX: PFN_vkCreateCuFunctionNVX,
    pub vkCreateCuModuleNVX: PFN_vkCreateCuModuleNVX,
    pub vkDestroyCuFunctionNVX: PFN_vkDestroyCuFunctionNVX,
    pub vkDestroyCuModuleNVX: PFN_vkDestroyCuModuleNVX,
    pub padding_eb54309b: [PFN_vkVoidFunction; 5],
    pub vkGetImageViewHandleNVX: PFN_vkGetImageViewHandleNVX,
    pub padding_887f6736: [PFN_vkVoidFunction; 1],
    pub vkGetImageViewHandle64NVX: PFN_vkGetImageViewHandle64NVX,
    pub padding_64ad40e2: [PFN_vkVoidFunction; 1],
    pub vkGetImageViewAddressNVX: PFN_vkGetImageViewAddressNVX,
    pub padding_d290479a: [PFN_vkVoidFunction; 1],
    pub vkCmdSetViewportWScalingNV: PFN_vkCmdSetViewportWScalingNV,
    pub padding_88d7eb2e: [PFN_vkVoidFunction; 1],
    pub vkCmdBuildClusterAccelerationStructureIndirectNV: PFN_vkCmdBuildClusterAccelerationStructureIndirectNV,
    pub vkGetClusterAccelerationStructureBuildSizesNV: PFN_vkGetClusterAccelerationStructureBuildSizesNV,
    pub padding_60e35395: [PFN_vkVoidFunction; 2],
    pub vkCmdConvertCooperativeVectorMatrixNV: PFN_vkCmdConvertCooperativeVectorMatrixNV,
    pub vkConvertCooperativeVectorMatrixNV: PFN_vkConvertCooperativeVectorMatrixNV,
    pub padding_f4a887d0: [PFN_vkVoidFunction; 2],
    pub vkCmdCopyMemoryIndirectNV: PFN_vkCmdCopyMemoryIndirectNV,
    pub vkCmdCopyMemoryToImageIndirectNV: PFN_vkCmdCopyMemoryToImageIndirectNV,
    pub padding_9536230e: [PFN_vkVoidFunction; 2],
    pub vkCmdCudaLaunchKernelNV: PFN_vkCmdCudaLaunchKernelNV,
    pub vkCreateCudaFunctionNV: PFN_vkCreateCudaFunctionNV,
    pub vkCreateCudaModuleNV: PFN_vkCreateCudaModuleNV,
    pub vkDestroyCudaFunctionNV: PFN_vkDestroyCudaFunctionNV,
    pub vkDestroyCudaModuleNV: PFN_vkDestroyCudaModuleNV,
    pub vkGetCudaModuleCacheNV: PFN_vkGetCudaModuleCacheNV,
    pub padding_2eabdf3b: [PFN_vkVoidFunction; 6],
    pub vkCmdSetCheckpointNV: PFN_vkCmdSetCheckpointNV,
    pub vkGetQueueCheckpointDataNV: PFN_vkGetQueueCheckpointDataNV,
    pub padding_adaa5a21: [PFN_vkVoidFunction; 2],
    pub vkGetQueueCheckpointData2NV: PFN_vkGetQueueCheckpointData2NV,
    pub padding_c776633d: [PFN_vkVoidFunction; 1],
    pub vkCmdBindPipelineShaderGroupNV: PFN_vkCmdBindPipelineShaderGroupNV,
    pub vkCmdExecuteGeneratedCommandsNV: PFN_vkCmdExecuteGeneratedCommandsNV,
    pub vkCmdPreprocessGeneratedCommandsNV: PFN_vkCmdPreprocessGeneratedCommandsNV,
    pub vkCreateIndirectCommandsLayoutNV: PFN_vkCreateIndirectCommandsLayoutNV,
    pub vkDestroyIndirectCommandsLayoutNV: PFN_vkDestroyIndirectCommandsLayoutNV,
    pub vkGetGeneratedCommandsMemoryRequirementsNV: PFN_vkGetGeneratedCommandsMemoryRequirementsNV,
    pub padding_4c7e4395: [PFN_vkVoidFunction; 6],
    pub vkCmdUpdatePipelineIndirectBufferNV: PFN_vkCmdUpdatePipelineIndirectBufferNV,
    pub vkGetPipelineIndirectDeviceAddressNV: PFN_vkGetPipelineIndirectDeviceAddressNV,
    pub vkGetPipelineIndirectMemoryRequirementsNV: PFN_vkGetPipelineIndirectMemoryRequirementsNV,
    pub padding_5195094c: [PFN_vkVoidFunction; 3],
    pub vkCreateExternalComputeQueueNV: PFN_vkCreateExternalComputeQueueNV,
    pub vkDestroyExternalComputeQueueNV: PFN_vkDestroyExternalComputeQueueNV,
    pub vkGetExternalComputeQueueDataNV: PFN_vkGetExternalComputeQueueDataNV,
    pub padding_4f947e0b: [PFN_vkVoidFunction; 3],
    pub vkGetMemoryRemoteAddressNV: PFN_vkGetMemoryRemoteAddressNV,
    pub padding_920e405: [PFN_vkVoidFunction; 1],
    pub vkGetMemoryWin32HandleNV: PFN_vkGetMemoryWin32HandleNV,
    pub padding_c13d6f3a: [PFN_vkVoidFunction; 1],
    pub vkCmdSetFragmentShadingRateEnumNV: PFN_vkCmdSetFragmentShadingRateEnumNV,
    pub padding_4979ca14: [PFN_vkVoidFunction; 1],
    pub vkGetLatencyTimingsNV: PFN_vkGetLatencyTimingsNV,
    pub vkLatencySleepNV: PFN_vkLatencySleepNV,
    pub vkQueueNotifyOutOfBandNV: PFN_vkQueueNotifyOutOfBandNV,
    pub vkSetLatencyMarkerNV: PFN_vkSetLatencyMarkerNV,
    pub vkSetLatencySleepModeNV: PFN_vkSetLatencySleepModeNV,
    pub padding_fabf8b19: [PFN_vkVoidFunction; 5],
    pub vkCmdDecompressMemoryIndirectCountNV: PFN_vkCmdDecompressMemoryIndirectCountNV,
    pub vkCmdDecompressMemoryNV: PFN_vkCmdDecompressMemoryNV,
    pub padding_706009: [PFN_vkVoidFunction; 2],
    pub vkCmdDrawMeshTasksIndirectNV: PFN_vkCmdDrawMeshTasksIndirectNV,
    pub vkCmdDrawMeshTasksNV: PFN_vkCmdDrawMeshTasksNV,
    pub padding_ac232758: [PFN_vkVoidFunction; 2],
    pub vkCmdDrawMeshTasksIndirectCountNV: PFN_vkCmdDrawMeshTasksIndirectCountNV,
    pub padding_53495be7: [PFN_vkVoidFunction; 1],
    pub vkBindOpticalFlowSessionImageNV: PFN_vkBindOpticalFlowSessionImageNV,
    pub vkCmdOpticalFlowExecuteNV: PFN_vkCmdOpticalFlowExecuteNV,
    pub vkCreateOpticalFlowSessionNV: PFN_vkCreateOpticalFlowSessionNV,
    pub vkDestroyOpticalFlowSessionNV: PFN_vkDestroyOpticalFlowSessionNV,
    pub padding_f67571eb: [PFN_vkVoidFunction; 4],
    pub vkCmdBuildPartitionedAccelerationStructuresNV: PFN_vkCmdBuildPartitionedAccelerationStructuresNV,
    pub vkGetPartitionedAccelerationStructuresBuildSizesNV: PFN_vkGetPartitionedAccelerationStructuresBuildSizesNV,
    pub padding_d27c8c6d: [PFN_vkVoidFunction; 2],
    pub vkBindAccelerationStructureMemoryNV: PFN_vkBindAccelerationStructureMemoryNV,
    pub vkCmdBuildAccelerationStructureNV: PFN_vkCmdBuildAccelerationStructureNV,
    pub vkCmdCopyAccelerationStructureNV: PFN_vkCmdCopyAccelerationStructureNV,
    pub vkCmdTraceRaysNV: PFN_vkCmdTraceRaysNV,
    pub vkCmdWriteAccelerationStructuresPropertiesNV: PFN_vkCmdWriteAccelerationStructuresPropertiesNV,
    pub vkCompileDeferredNV: PFN_vkCompileDeferredNV,
    pub vkCreateAccelerationStructureNV: PFN_vkCreateAccelerationStructureNV,
    pub vkCreateRayTracingPipelinesNV: PFN_vkCreateRayTracingPipelinesNV,
    pub vkDestroyAccelerationStructureNV: PFN_vkDestroyAccelerationStructureNV,
    pub vkGetAccelerationStructureHandleNV: PFN_vkGetAccelerationStructureHandleNV,
    pub vkGetAccelerationStructureMemoryRequirementsNV: PFN_vkGetAccelerationStructureMemoryRequirementsNV,
    pub vkGetRayTracingShaderGroupHandlesNV: PFN_vkGetRayTracingShaderGroupHandlesNV,
    pub padding_feefbeac: [PFN_vkVoidFunction; 12],
    pub vkCmdSetExclusiveScissorEnableNV: PFN_vkCmdSetExclusiveScissorEnableNV,
    pub padding_e3c24f80: [PFN_vkVoidFunction; 1],
    pub vkCmdSetExclusiveScissorNV: PFN_vkCmdSetExclusiveScissorNV,
    pub padding_8e88d86c: [PFN_vkVoidFunction; 1],
    pub vkCmdBindShadingRateImageNV: PFN_vkCmdBindShadingRateImageNV,
    pub vkCmdSetCoarseSampleOrderNV: PFN_vkCmdSetCoarseSampleOrderNV,
    pub vkCmdSetViewportShadingRatePaletteNV: PFN_vkCmdSetViewportShadingRatePaletteNV,
    pub padding_92a0767f: [PFN_vkVoidFunction; 3],
    pub vkCmdBindTileMemoryQCOM: PFN_vkCmdBindTileMemoryQCOM,
    pub padding_e2d55d04: [PFN_vkVoidFunction; 1],
    pub vkGetDynamicRenderingTilePropertiesQCOM: PFN_vkGetDynamicRenderingTilePropertiesQCOM,
    pub vkGetFramebufferTilePropertiesQCOM: PFN_vkGetFramebufferTilePropertiesQCOM,
    pub padding_be12e32: [PFN_vkVoidFunction; 2],
    pub vkCmdBeginPerTileExecutionQCOM: PFN_vkCmdBeginPerTileExecutionQCOM,
    pub vkCmdDispatchTileQCOM: PFN_vkCmdDispatchTileQCOM,
    pub vkCmdEndPerTileExecutionQCOM: PFN_vkCmdEndPerTileExecutionQCOM,
    pub padding_fcd9e1df: [PFN_vkVoidFunction; 3],
    pub vkGetScreenBufferPropertiesQNX: PFN_vkGetScreenBufferPropertiesQNX,
    pub padding_1c27735d: [PFN_vkVoidFunction; 1],
    pub vkGetDescriptorSetHostMappingVALVE: PFN_vkGetDescriptorSetHostMappingVALVE,
    pub vkGetDescriptorSetLayoutHostMappingInfoVALVE: PFN_vkGetDescriptorSetLayoutHostMappingInfoVALVE,
    pub padding_fd71e4c6: [PFN_vkVoidFunction; 2],
    pub vkCmdSetDepthClampRangeEXT: PFN_vkCmdSetDepthClampRangeEXT,
    pub padding_faa18a61: [PFN_vkVoidFunction; 1],
    pub vkCmdBindVertexBuffers2EXT: PFN_vkCmdBindVertexBuffers2EXT,
    pub vkCmdSetCullModeEXT: PFN_vkCmdSetCullModeEXT,
    pub vkCmdSetDepthBoundsTestEnableEXT: PFN_vkCmdSetDepthBoundsTestEnableEXT,
    pub vkCmdSetDepthCompareOpEXT: PFN_vkCmdSetDepthCompareOpEXT,
    pub vkCmdSetDepthTestEnableEXT: PFN_vkCmdSetDepthTestEnableEXT,
    pub vkCmdSetDepthWriteEnableEXT: PFN_vkCmdSetDepthWriteEnableEXT,
    pub vkCmdSetFrontFaceEXT: PFN_vkCmdSetFrontFaceEXT,
    pub vkCmdSetPrimitiveTopologyEXT: PFN_vkCmdSetPrimitiveTopologyEXT,
    pub vkCmdSetScissorWithCountEXT: PFN_vkCmdSetScissorWithCountEXT,
    pub vkCmdSetStencilOpEXT: PFN_vkCmdSetStencilOpEXT,
    pub vkCmdSetStencilTestEnableEXT: PFN_vkCmdSetStencilTestEnableEXT,
    pub vkCmdSetViewportWithCountEXT: PFN_vkCmdSetViewportWithCountEXT,
    pub padding_3e8c720f: [PFN_vkVoidFunction; 12],
    pub vkCmdSetDepthBiasEnableEXT: PFN_vkCmdSetDepthBiasEnableEXT,
    pub vkCmdSetLogicOpEXT: PFN_vkCmdSetLogicOpEXT,
    pub vkCmdSetPatchControlPointsEXT: PFN_vkCmdSetPatchControlPointsEXT,
    pub vkCmdSetPrimitiveRestartEnableEXT: PFN_vkCmdSetPrimitiveRestartEnableEXT,
    pub vkCmdSetRasterizerDiscardEnableEXT: PFN_vkCmdSetRasterizerDiscardEnableEXT,
    pub padding_b93e02a6: [PFN_vkVoidFunction; 5],
    pub vkCmdSetAlphaToCoverageEnableEXT: PFN_vkCmdSetAlphaToCoverageEnableEXT,
    pub vkCmdSetAlphaToOneEnableEXT: PFN_vkCmdSetAlphaToOneEnableEXT,
    pub vkCmdSetColorBlendEnableEXT: PFN_vkCmdSetColorBlendEnableEXT,
    pub vkCmdSetColorBlendEquationEXT: PFN_vkCmdSetColorBlendEquationEXT,
    pub vkCmdSetColorWriteMaskEXT: PFN_vkCmdSetColorWriteMaskEXT,
    pub vkCmdSetDepthClampEnableEXT: PFN_vkCmdSetDepthClampEnableEXT,
    pub vkCmdSetLogicOpEnableEXT: PFN_vkCmdSetLogicOpEnableEXT,
    pub vkCmdSetPolygonModeEXT: PFN_vkCmdSetPolygonModeEXT,
    pub vkCmdSetRasterizationSamplesEXT: PFN_vkCmdSetRasterizationSamplesEXT,
    pub vkCmdSetSampleMaskEXT: PFN_vkCmdSetSampleMaskEXT,
    pub padding_ab566e7e: [PFN_vkVoidFunction; 10],
    pub vkCmdSetTessellationDomainOriginEXT: PFN_vkCmdSetTessellationDomainOriginEXT,
    pub padding_6730ed0c: [PFN_vkVoidFunction; 1],
    pub vkCmdSetRasterizationStreamEXT: PFN_vkCmdSetRasterizationStreamEXT,
    pub padding_d3ebb335: [PFN_vkVoidFunction; 1],
    pub vkCmdSetConservativeRasterizationModeEXT: PFN_vkCmdSetConservativeRasterizationModeEXT,
    pub vkCmdSetExtraPrimitiveOverestimationSizeEXT: PFN_vkCmdSetExtraPrimitiveOverestimationSizeEXT,
    pub padding_a21758f4: [PFN_vkVoidFunction; 2],
    pub vkCmdSetDepthClipEnableEXT: PFN_vkCmdSetDepthClipEnableEXT,
    pub padding_a498a838: [PFN_vkVoidFunction; 1],
    pub vkCmdSetSampleLocationsEnableEXT: PFN_vkCmdSetSampleLocationsEnableEXT,
    pub padding_67db38de: [PFN_vkVoidFunction; 1],
    pub vkCmdSetColorBlendAdvancedEXT: PFN_vkCmdSetColorBlendAdvancedEXT,
    pub padding_fbea7481: [PFN_vkVoidFunction; 1],
    pub vkCmdSetProvokingVertexModeEXT: PFN_vkCmdSetProvokingVertexModeEXT,
    pub padding_3a8ec90e: [PFN_vkVoidFunction; 1],
    pub vkCmdSetLineRasterizationModeEXT: PFN_vkCmdSetLineRasterizationModeEXT,
    pub vkCmdSetLineStippleEnableEXT: PFN_vkCmdSetLineStippleEnableEXT,
    pub padding_29cdb756: [PFN_vkVoidFunction; 2],
    pub vkCmdSetDepthClipNegativeOneToOneEXT: PFN_vkCmdSetDepthClipNegativeOneToOneEXT,
    pub padding_815a7240: [PFN_vkVoidFunction; 1],
    pub vkCmdSetViewportWScalingEnableNV: PFN_vkCmdSetViewportWScalingEnableNV,
    pub padding_d1f00511: [PFN_vkVoidFunction; 1],
    pub vkCmdSetViewportSwizzleNV: PFN_vkCmdSetViewportSwizzleNV,
    pub padding_7a73d553: [PFN_vkVoidFunction; 1],
    pub vkCmdSetCoverageToColorEnableNV: PFN_vkCmdSetCoverageToColorEnableNV,
    pub vkCmdSetCoverageToColorLocationNV: PFN_vkCmdSetCoverageToColorLocationNV,
    pub padding_6045fb8c: [PFN_vkVoidFunction; 2],
    pub vkCmdSetCoverageModulationModeNV: PFN_vkCmdSetCoverageModulationModeNV,
    pub vkCmdSetCoverageModulationTableEnableNV: PFN_vkCmdSetCoverageModulationTableEnableNV,
    pub vkCmdSetCoverageModulationTableNV: PFN_vkCmdSetCoverageModulationTableNV,
    pub padding_bdc35c80: [PFN_vkVoidFunction; 3],
    pub vkCmdSetShadingRateImageEnableNV: PFN_vkCmdSetShadingRateImageEnableNV,
    pub padding_9a5cd6e8: [PFN_vkVoidFunction; 1],
    pub vkCmdSetRepresentativeFragmentTestEnableNV: PFN_vkCmdSetRepresentativeFragmentTestEnableNV,
    pub padding_3ee17e96: [PFN_vkVoidFunction; 1],
    pub vkCmdSetCoverageReductionModeNV: PFN_vkCmdSetCoverageReductionModeNV,
    pub padding_263d525a: [PFN_vkVoidFunction; 1],
    pub vkGetImageSubresourceLayout2EXT: PFN_vkGetImageSubresourceLayout2EXT,
    pub padding_ecddace1: [PFN_vkVoidFunction; 1],
    pub vkCmdSetVertexInputEXT: PFN_vkCmdSetVertexInputEXT,
    pub padding_d83e1de1: [PFN_vkVoidFunction; 1],
    pub vkCmdPushDescriptorSetWithTemplateKHR: PFN_vkCmdPushDescriptorSetWithTemplateKHR,
    pub padding_60f8358a: [PFN_vkVoidFunction; 1],
    pub vkGetDeviceGroupPresentCapabilitiesKHR: PFN_vkGetDeviceGroupPresentCapabilitiesKHR,
    pub vkGetDeviceGroupSurfacePresentModesKHR: PFN_vkGetDeviceGroupSurfacePresentModesKHR,
    pub padding_460290c6: [PFN_vkVoidFunction; 2],
    pub vkAcquireNextImage2KHR: PFN_vkAcquireNextImage2KHR,
    pub padding_cffc198: [PFN_vkVoidFunction; 1],
}

impl Default for VolkDeviceTable {
    fn default() -> Self {
        Self {
            vkAllocateCommandBuffers: None,
            vkAllocateDescriptorSets: None,
            vkAllocateMemory: None,
            vkBeginCommandBuffer: None,
            vkBindBufferMemory: None,
            vkBindImageMemory: None,
            vkCmdBeginQuery: None,
            vkCmdBeginRenderPass: None,
            vkCmdBindDescriptorSets: None,
            vkCmdBindIndexBuffer: None,
            vkCmdBindPipeline: None,
            vkCmdBindVertexBuffers: None,
            vkCmdBlitImage: None,
            vkCmdClearAttachments: None,
            vkCmdClearColorImage: None,
            vkCmdClearDepthStencilImage: None,
            vkCmdCopyBuffer: None,
            vkCmdCopyBufferToImage: None,
            vkCmdCopyImage: None,
            vkCmdCopyImageToBuffer: None,
            vkCmdCopyQueryPoolResults: None,
            vkCmdDispatch: None,
            vkCmdDispatchIndirect: None,
            vkCmdDraw: None,
            vkCmdDrawIndexed: None,
            vkCmdDrawIndexedIndirect: None,
            vkCmdDrawIndirect: None,
            vkCmdEndQuery: None,
            vkCmdEndRenderPass: None,
            vkCmdExecuteCommands: None,
            vkCmdFillBuffer: None,
            vkCmdNextSubpass: None,
            vkCmdPipelineBarrier: None,
            vkCmdPushConstants: None,
            vkCmdResetEvent: None,
            vkCmdResetQueryPool: None,
            vkCmdResolveImage: None,
            vkCmdSetBlendConstants: None,
            vkCmdSetDepthBias: None,
            vkCmdSetDepthBounds: None,
            vkCmdSetEvent: None,
            vkCmdSetLineWidth: None,
            vkCmdSetScissor: None,
            vkCmdSetStencilCompareMask: None,
            vkCmdSetStencilReference: None,
            vkCmdSetStencilWriteMask: None,
            vkCmdSetViewport: None,
            vkCmdUpdateBuffer: None,
            vkCmdWaitEvents: None,
            vkCmdWriteTimestamp: None,
            vkCreateBuffer: None,
            vkCreateBufferView: None,
            vkCreateCommandPool: None,
            vkCreateComputePipelines: None,
            vkCreateDescriptorPool: None,
            vkCreateDescriptorSetLayout: None,
            vkCreateEvent: None,
            vkCreateFence: None,
            vkCreateFramebuffer: None,
            vkCreateGraphicsPipelines: None,
            vkCreateImage: None,
            vkCreateImageView: None,
            vkCreatePipelineCache: None,
            vkCreatePipelineLayout: None,
            vkCreateQueryPool: None,
            vkCreateRenderPass: None,
            vkCreateSampler: None,
            vkCreateSemaphore: None,
            vkCreateShaderModule: None,
            vkDestroyBuffer: None,
            vkDestroyBufferView: None,
            vkDestroyCommandPool: None,
            vkDestroyDescriptorPool: None,
            vkDestroyDescriptorSetLayout: None,
            vkDestroyDevice: None,
            vkDestroyEvent: None,
            vkDestroyFence: None,
            vkDestroyFramebuffer: None,
            vkDestroyImage: None,
            vkDestroyImageView: None,
            vkDestroyPipeline: None,
            vkDestroyPipelineCache: None,
            vkDestroyPipelineLayout: None,
            vkDestroyQueryPool: None,
            vkDestroyRenderPass: None,
            vkDestroySampler: None,
            vkDestroySemaphore: None,
            vkDestroyShaderModule: None,
            vkDeviceWaitIdle: None,
            vkEndCommandBuffer: None,
            vkFlushMappedMemoryRanges: None,
            vkFreeCommandBuffers: None,
            vkFreeDescriptorSets: None,
            vkFreeMemory: None,
            vkGetBufferMemoryRequirements: None,
            vkGetDeviceMemoryCommitment: None,
            vkGetDeviceQueue: None,
            vkGetEventStatus: None,
            vkGetFenceStatus: None,
            vkGetImageMemoryRequirements: None,
            vkGetImageSparseMemoryRequirements: None,
            vkGetImageSubresourceLayout: None,
            vkGetPipelineCacheData: None,
            vkGetQueryPoolResults: None,
            vkGetRenderAreaGranularity: None,
            vkInvalidateMappedMemoryRanges: None,
            vkMapMemory: None,
            vkMergePipelineCaches: None,
            vkQueueBindSparse: None,
            vkQueueSubmit: None,
            vkQueueWaitIdle: None,
            vkResetCommandBuffer: None,
            vkResetCommandPool: None,
            vkResetDescriptorPool: None,
            vkResetEvent: None,
            vkResetFences: None,
            vkSetEvent: None,
            vkUnmapMemory: None,
            vkUpdateDescriptorSets: None,
            vkWaitForFences: None,
            padding_6ce80d51: [None; 120],
            vkBindBufferMemory2: None,
            vkBindImageMemory2: None,
            vkCmdDispatchBase: None,
            vkCmdSetDeviceMask: None,
            vkCreateDescriptorUpdateTemplate: None,
            vkCreateSamplerYcbcrConversion: None,
            vkDestroyDescriptorUpdateTemplate: None,
            vkDestroySamplerYcbcrConversion: None,
            vkGetBufferMemoryRequirements2: None,
            vkGetDescriptorSetLayoutSupport: None,
            vkGetDeviceGroupPeerMemoryFeatures: None,
            vkGetDeviceQueue2: None,
            vkGetImageMemoryRequirements2: None,
            vkGetImageSparseMemoryRequirements2: None,
            vkTrimCommandPool: None,
            vkUpdateDescriptorSetWithTemplate: None,
            padding_1ec56847: [None; 16],
            vkCmdBeginRenderPass2: None,
            vkCmdDrawIndexedIndirectCount: None,
            vkCmdDrawIndirectCount: None,
            vkCmdEndRenderPass2: None,
            vkCmdNextSubpass2: None,
            vkCreateRenderPass2: None,
            vkGetBufferDeviceAddress: None,
            vkGetBufferOpaqueCaptureAddress: None,
            vkGetDeviceMemoryOpaqueCaptureAddress: None,
            vkGetSemaphoreCounterValue: None,
            vkResetQueryPool: None,
            vkSignalSemaphore: None,
            vkWaitSemaphores: None,
            padding_a3e00662: [None; 13],
            vkCmdBeginRendering: None,
            vkCmdBindVertexBuffers2: None,
            vkCmdBlitImage2: None,
            vkCmdCopyBuffer2: None,
            vkCmdCopyBufferToImage2: None,
            vkCmdCopyImage2: None,
            vkCmdCopyImageToBuffer2: None,
            vkCmdEndRendering: None,
            vkCmdPipelineBarrier2: None,
            vkCmdResetEvent2: None,
            vkCmdResolveImage2: None,
            vkCmdSetCullMode: None,
            vkCmdSetDepthBiasEnable: None,
            vkCmdSetDepthBoundsTestEnable: None,
            vkCmdSetDepthCompareOp: None,
            vkCmdSetDepthTestEnable: None,
            vkCmdSetDepthWriteEnable: None,
            vkCmdSetEvent2: None,
            vkCmdSetFrontFace: None,
            vkCmdSetPrimitiveRestartEnable: None,
            vkCmdSetPrimitiveTopology: None,
            vkCmdSetRasterizerDiscardEnable: None,
            vkCmdSetScissorWithCount: None,
            vkCmdSetStencilOp: None,
            vkCmdSetStencilTestEnable: None,
            vkCmdSetViewportWithCount: None,
            vkCmdWaitEvents2: None,
            vkCmdWriteTimestamp2: None,
            vkCreatePrivateDataSlot: None,
            vkDestroyPrivateDataSlot: None,
            vkGetDeviceBufferMemoryRequirements: None,
            vkGetDeviceImageMemoryRequirements: None,
            vkGetDeviceImageSparseMemoryRequirements: None,
            vkGetPrivateData: None,
            vkQueueSubmit2: None,
            vkSetPrivateData: None,
            padding_ee798a88: [None; 36],
            vkCmdBindDescriptorSets2: None,
            vkCmdBindIndexBuffer2: None,
            vkCmdPushConstants2: None,
            vkCmdPushDescriptorSet: None,
            vkCmdPushDescriptorSet2: None,
            vkCmdPushDescriptorSetWithTemplate: None,
            vkCmdPushDescriptorSetWithTemplate2: None,
            vkCmdSetLineStipple: None,
            vkCmdSetRenderingAttachmentLocations: None,
            vkCmdSetRenderingInputAttachmentIndices: None,
            vkCopyImageToImage: None,
            vkCopyImageToMemory: None,
            vkCopyMemoryToImage: None,
            vkGetDeviceImageSubresourceLayout: None,
            vkGetImageSubresourceLayout2: None,
            vkGetRenderingAreaGranularity: None,
            vkMapMemory2: None,
            vkTransitionImageLayout: None,
            vkUnmapMemory2: None,
            padding_82585fa3: [None; 19],
            vkCmdDispatchGraphAMDX: None,
            vkCmdDispatchGraphIndirectAMDX: None,
            vkCmdDispatchGraphIndirectCountAMDX: None,
            vkCmdInitializeGraphScratchMemoryAMDX: None,
            vkCreateExecutionGraphPipelinesAMDX: None,
            vkGetExecutionGraphPipelineNodeIndexAMDX: None,
            vkGetExecutionGraphPipelineScratchSizeAMDX: None,
            padding_9d3e2bba: [None; 7],
            vkAntiLagUpdateAMD: None,
            padding_cf792fb4: [None; 1],
            vkCmdWriteBufferMarkerAMD: None,
            padding_7836e92f: [None; 1],
            vkCmdWriteBufferMarker2AMD: None,
            padding_bbf9b7bb: [None; 1],
            vkSetLocalDimmingAMD: None,
            padding_6b81b2fb: [None; 1],
            vkCmdDrawIndexedIndirectCountAMD: None,
            vkCmdDrawIndirectCountAMD: None,
            padding_fbfa9964: [None; 2],
            vkGetShaderInfoAMD: None,
            padding_bfb754b: [None; 1],
            vkGetAndroidHardwareBufferPropertiesANDROID: None,
            vkGetMemoryAndroidHardwareBufferANDROID: None,
            padding_c67b1beb: [None; 2],
            vkBindDataGraphPipelineSessionMemoryARM: None,
            vkCmdDispatchDataGraphARM: None,
            vkCreateDataGraphPipelineSessionARM: None,
            vkCreateDataGraphPipelinesARM: None,
            vkDestroyDataGraphPipelineSessionARM: None,
            vkGetDataGraphPipelineAvailablePropertiesARM: None,
            vkGetDataGraphPipelinePropertiesARM: None,
            vkGetDataGraphPipelineSessionBindPointRequirementsARM: None,
            vkGetDataGraphPipelineSessionMemoryRequirementsARM: None,
            padding_894d85d8: [None; 9],
            vkBindTensorMemoryARM: None,
            vkCmdCopyTensorARM: None,
            vkCreateTensorARM: None,
            vkCreateTensorViewARM: None,
            vkDestroyTensorARM: None,
            vkDestroyTensorViewARM: None,
            vkGetDeviceTensorMemoryRequirementsARM: None,
            vkGetTensorMemoryRequirementsARM: None,
            padding_df67a729: [None; 8],
            vkGetTensorOpaqueCaptureDescriptorDataARM: None,
            vkGetTensorViewOpaqueCaptureDescriptorDataARM: None,
            padding_9483bf7e: [None; 2],
            vkCmdSetAttachmentFeedbackLoopEnableEXT: None,
            padding_760a41f5: [None; 1],
            vkGetBufferDeviceAddressEXT: None,
            padding_3b69d885: [None; 1],
            vkGetCalibratedTimestampsEXT: None,
            padding_d0981c89: [None; 1],
            vkCmdSetColorWriteEnableEXT: None,
            padding_d301ecc3: [None; 1],
            vkCmdBeginConditionalRenderingEXT: None,
            vkCmdEndConditionalRenderingEXT: None,
            padding_ab532c18: [None; 2],
            vkCmdDebugMarkerBeginEXT: None,
            vkCmdDebugMarkerEndEXT: None,
            vkCmdDebugMarkerInsertEXT: None,
            vkDebugMarkerSetObjectNameEXT: None,
            vkDebugMarkerSetObjectTagEXT: None,
            padding_89986968: [None; 5],
            vkCmdSetDepthBias2EXT: None,
            padding_bcddab4d: [None; 1],
            vkCmdBindDescriptorBufferEmbeddedSamplersEXT: None,
            vkCmdBindDescriptorBuffersEXT: None,
            vkCmdSetDescriptorBufferOffsetsEXT: None,
            vkGetBufferOpaqueCaptureDescriptorDataEXT: None,
            vkGetDescriptorEXT: None,
            vkGetDescriptorSetLayoutBindingOffsetEXT: None,
            vkGetDescriptorSetLayoutSizeEXT: None,
            vkGetImageOpaqueCaptureDescriptorDataEXT: None,
            vkGetImageViewOpaqueCaptureDescriptorDataEXT: None,
            vkGetSamplerOpaqueCaptureDescriptorDataEXT: None,
            padding_80aa973c: [None; 10],
            vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT: None,
            padding_98d0fb33: [None; 1],
            vkGetDeviceFaultInfoEXT: None,
            padding_55095419: [None; 1],
            vkCmdExecuteGeneratedCommandsEXT: None,
            vkCmdPreprocessGeneratedCommandsEXT: None,
            vkCreateIndirectCommandsLayoutEXT: None,
            vkCreateIndirectExecutionSetEXT: None,
            vkDestroyIndirectCommandsLayoutEXT: None,
            vkDestroyIndirectExecutionSetEXT: None,
            vkGetGeneratedCommandsMemoryRequirementsEXT: None,
            vkUpdateIndirectExecutionSetPipelineEXT: None,
            vkUpdateIndirectExecutionSetShaderEXT: None,
            padding_7ba7ebaa: [None; 9],
            vkCmdSetDiscardRectangleEXT: None,
            padding_d6355c2: [None; 1],
            vkCmdSetDiscardRectangleEnableEXT: None,
            vkCmdSetDiscardRectangleModeEXT: None,
            padding_7bb44f77: [None; 2],
            vkDisplayPowerControlEXT: None,
            vkGetSwapchainCounterEXT: None,
            vkRegisterDeviceEventEXT: None,
            vkRegisterDisplayEventEXT: None,
            padding_d30dfaaf: [None; 4],
            vkGetMemoryHostPointerPropertiesEXT: None,
            padding_357656e9: [None; 1],
            vkGetMemoryMetalHandleEXT: None,
            vkGetMemoryMetalHandlePropertiesEXT: None,
            padding_37d43fb: [None; 2],
            vkCmdEndRendering2EXT: None,
            padding_9c90cf11: [None; 1],
            vkAcquireFullScreenExclusiveModeEXT: None,
            vkReleaseFullScreenExclusiveModeEXT: None,
            padding_3859df46: [None; 2],
            vkGetDeviceGroupSurfacePresentModes2EXT: None,
            padding_e5b48b5b: [None; 1],
            vkSetHdrMetadataEXT: None,
            padding_ca6d733c: [None; 1],
            vkCopyImageToImageEXT: None,
            vkCopyImageToMemoryEXT: None,
            vkCopyMemoryToImageEXT: None,
            vkTransitionImageLayoutEXT: None,
            padding_dd6d9b61: [None; 4],
            vkResetQueryPoolEXT: None,
            padding_34e58bd3: [None; 1],
            vkGetImageDrmFormatModifierPropertiesEXT: None,
            padding_eb50dc14: [None; 1],
            vkCmdSetLineStippleEXT: None,
            padding_8a212c37: [None; 1],
            vkCmdDrawMeshTasksEXT: None,
            vkCmdDrawMeshTasksIndirectEXT: None,
            padding_f65e838: [None; 2],
            vkCmdDrawMeshTasksIndirectCountEXT: None,
            padding_dcbaac2f: [None; 1],
            vkExportMetalObjectsEXT: None,
            padding_df21f735: [None; 1],
            vkCmdDrawMultiEXT: None,
            vkCmdDrawMultiIndexedEXT: None,
            padding_ce8b93b6: [None; 2],
            vkBuildMicromapsEXT: None,
            vkCmdBuildMicromapsEXT: None,
            vkCmdCopyMemoryToMicromapEXT: None,
            vkCmdCopyMicromapEXT: None,
            vkCmdCopyMicromapToMemoryEXT: None,
            vkCmdWriteMicromapsPropertiesEXT: None,
            vkCopyMemoryToMicromapEXT: None,
            vkCopyMicromapEXT: None,
            vkCopyMicromapToMemoryEXT: None,
            vkCreateMicromapEXT: None,
            vkDestroyMicromapEXT: None,
            vkGetDeviceMicromapCompatibilityEXT: None,
            vkGetMicromapBuildSizesEXT: None,
            vkWriteMicromapsPropertiesEXT: None,
            padding_fa41e53c: [None; 14],
            vkSetDeviceMemoryPriorityEXT: None,
            padding_b2d2c2d7: [None; 1],
            vkGetPipelinePropertiesEXT: None,
            padding_11313020: [None; 1],
            vkCreatePrivateDataSlotEXT: None,
            vkDestroyPrivateDataSlotEXT: None,
            vkGetPrivateDataEXT: None,
            vkSetPrivateDataEXT: None,
            padding_108010f: [None; 4],
            vkCmdSetSampleLocationsEXT: None,
            padding_26f9079f: [None; 1],
            vkGetShaderModuleCreateInfoIdentifierEXT: None,
            vkGetShaderModuleIdentifierEXT: None,
            padding_e10c8f86: [None; 2],
            vkCmdBindShadersEXT: None,
            vkCreateShadersEXT: None,
            vkDestroyShaderEXT: None,
            vkGetShaderBinaryDataEXT: None,
            padding_374f3e18: [None; 4],
            vkReleaseSwapchainImagesEXT: None,
            padding_ea55bf74: [None; 1],
            vkCmdBeginQueryIndexedEXT: None,
            vkCmdBeginTransformFeedbackEXT: None,
            vkCmdBindTransformFeedbackBuffersEXT: None,
            vkCmdDrawIndirectByteCountEXT: None,
            vkCmdEndQueryIndexedEXT: None,
            vkCmdEndTransformFeedbackEXT: None,
            padding_36980658: [None; 6],
            vkCreateValidationCacheEXT: None,
            vkDestroyValidationCacheEXT: None,
            vkGetValidationCacheDataEXT: None,
            vkMergeValidationCachesEXT: None,
            padding_b4f2df29: [None; 4],
            vkCreateBufferCollectionFUCHSIA: None,
            vkDestroyBufferCollectionFUCHSIA: None,
            vkGetBufferCollectionPropertiesFUCHSIA: None,
            vkSetBufferCollectionBufferConstraintsFUCHSIA: None,
            vkSetBufferCollectionImageConstraintsFUCHSIA: None,
            padding_8eaa27bc: [None; 5],
            vkGetMemoryZirconHandleFUCHSIA: None,
            vkGetMemoryZirconHandlePropertiesFUCHSIA: None,
            padding_e3cb8a67: [None; 2],
            vkGetSemaphoreZirconHandleFUCHSIA: None,
            vkImportSemaphoreZirconHandleFUCHSIA: None,
            padding_3df6f656: [None; 2],
            vkGetPastPresentationTimingGOOGLE: None,
            vkGetRefreshCycleDurationGOOGLE: None,
            padding_2a6f50cd: [None; 2],
            vkCmdDrawClusterHUAWEI: None,
            vkCmdDrawClusterIndirectHUAWEI: None,
            padding_75b97be6: [None; 2],
            vkCmdBindInvocationMaskHUAWEI: None,
            padding_c3a4569f: [None; 1],
            vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI: None,
            padding_2e923f32: [None; 1],
            vkCmdSubpassShadingHUAWEI: None,
            padding_f766fdf5: [None; 1],
            vkAcquirePerformanceConfigurationINTEL: None,
            vkCmdSetPerformanceMarkerINTEL: None,
            vkCmdSetPerformanceOverrideINTEL: None,
            vkCmdSetPerformanceStreamMarkerINTEL: None,
            vkGetPerformanceParameterINTEL: None,
            vkInitializePerformanceApiINTEL: None,
            vkQueueSetPerformanceConfigurationINTEL: None,
            vkReleasePerformanceConfigurationINTEL: None,
            vkUninitializePerformanceApiINTEL: None,
            padding_495a0a0b: [None; 9],
            vkBuildAccelerationStructuresKHR: None,
            vkCmdBuildAccelerationStructuresIndirectKHR: None,
            vkCmdBuildAccelerationStructuresKHR: None,
            vkCmdCopyAccelerationStructureKHR: None,
            vkCmdCopyAccelerationStructureToMemoryKHR: None,
            vkCmdCopyMemoryToAccelerationStructureKHR: None,
            vkCmdWriteAccelerationStructuresPropertiesKHR: None,
            vkCopyAccelerationStructureKHR: None,
            vkCopyAccelerationStructureToMemoryKHR: None,
            vkCopyMemoryToAccelerationStructureKHR: None,
            vkCreateAccelerationStructureKHR: None,
            vkDestroyAccelerationStructureKHR: None,
            vkGetAccelerationStructureBuildSizesKHR: None,
            vkGetAccelerationStructureDeviceAddressKHR: None,
            vkGetDeviceAccelerationStructureCompatibilityKHR: None,
            vkWriteAccelerationStructuresPropertiesKHR: None,
            padding_5a999b78: [None; 16],
            vkBindBufferMemory2KHR: None,
            vkBindImageMemory2KHR: None,
            padding_ed8481f5: [None; 2],
            vkGetBufferDeviceAddressKHR: None,
            vkGetBufferOpaqueCaptureAddressKHR: None,
            vkGetDeviceMemoryOpaqueCaptureAddressKHR: None,
            padding_178fdf81: [None; 3],
            vkGetCalibratedTimestampsKHR: None,
            padding_8fd6f40d: [None; 1],
            vkCmdBlitImage2KHR: None,
            vkCmdCopyBuffer2KHR: None,
            vkCmdCopyBufferToImage2KHR: None,
            vkCmdCopyImage2KHR: None,
            vkCmdCopyImageToBuffer2KHR: None,
            vkCmdResolveImage2KHR: None,
            padding_4c841ff2: [None; 6],
            vkCmdBeginRenderPass2KHR: None,
            vkCmdEndRenderPass2KHR: None,
            vkCmdNextSubpass2KHR: None,
            vkCreateRenderPass2KHR: None,
            padding_2a0a8727: [None; 4],
            vkCreateDeferredOperationKHR: None,
            vkDeferredOperationJoinKHR: None,
            vkDestroyDeferredOperationKHR: None,
            vkGetDeferredOperationMaxConcurrencyKHR: None,
            vkGetDeferredOperationResultKHR: None,
            padding_346287bb: [None; 5],
            vkCreateDescriptorUpdateTemplateKHR: None,
            vkDestroyDescriptorUpdateTemplateKHR: None,
            vkUpdateDescriptorSetWithTemplateKHR: None,
            padding_3d63aec0: [None; 3],
            vkCmdDispatchBaseKHR: None,
            vkCmdSetDeviceMaskKHR: None,
            vkGetDeviceGroupPeerMemoryFeaturesKHR: None,
            padding_5ebe16bd: [None; 3],
            vkCreateSharedSwapchainsKHR: None,
            padding_12099367: [None; 1],
            vkCmdDrawIndexedIndirectCountKHR: None,
            vkCmdDrawIndirectCountKHR: None,
            padding_7b5bc4c1: [None; 2],
            vkCmdBeginRenderingKHR: None,
            vkCmdEndRenderingKHR: None,
            padding_b80f75a5: [None; 2],
            vkCmdSetRenderingAttachmentLocationsKHR: None,
            vkCmdSetRenderingInputAttachmentIndicesKHR: None,
            padding_b1510532: [None; 2],
            vkGetFenceFdKHR: None,
            vkImportFenceFdKHR: None,
            padding_a2c787d5: [None; 2],
            vkGetFenceWin32HandleKHR: None,
            vkImportFenceWin32HandleKHR: None,
            padding_55d8e6a9: [None; 2],
            vkGetMemoryFdKHR: None,
            vkGetMemoryFdPropertiesKHR: None,
            padding_982d9e19: [None; 2],
            vkGetMemoryWin32HandleKHR: None,
            vkGetMemoryWin32HandlePropertiesKHR: None,
            padding_4af9e25a: [None; 2],
            vkGetSemaphoreFdKHR: None,
            vkImportSemaphoreFdKHR: None,
            padding_2237b7cf: [None; 2],
            vkGetSemaphoreWin32HandleKHR: None,
            vkImportSemaphoreWin32HandleKHR: None,
            padding_c18dea52: [None; 2],
            vkCmdSetFragmentShadingRateKHR: None,
            padding_f91b0a90: [None; 1],
            vkGetBufferMemoryRequirements2KHR: None,
            vkGetImageMemoryRequirements2KHR: None,
            vkGetImageSparseMemoryRequirements2KHR: None,
            padding_79d9c5c4: [None; 3],
            vkCmdSetLineStippleKHR: None,
            padding_83c2939: [None; 1],
            vkTrimCommandPoolKHR: None,
            padding_4b372c56: [None; 1],
            vkGetDescriptorSetLayoutSupportKHR: None,
            padding_5ea7858d: [None; 1],
            vkGetDeviceBufferMemoryRequirementsKHR: None,
            vkGetDeviceImageMemoryRequirementsKHR: None,
            vkGetDeviceImageSparseMemoryRequirementsKHR: None,
            padding_8e2d4198: [None; 3],
            vkCmdBindIndexBuffer2KHR: None,
            vkGetDeviceImageSubresourceLayoutKHR: None,
            vkGetImageSubresourceLayout2KHR: None,
            vkGetRenderingAreaGranularityKHR: None,
            padding_37040339: [None; 4],
            vkCmdBindDescriptorSets2KHR: None,
            vkCmdPushConstants2KHR: None,
            padding_442955d8: [None; 2],
            vkCmdPushDescriptorSet2KHR: None,
            vkCmdPushDescriptorSetWithTemplate2KHR: None,
            padding_80e8513f: [None; 2],
            vkCmdBindDescriptorBufferEmbeddedSamplers2EXT: None,
            vkCmdSetDescriptorBufferOffsets2EXT: None,
            padding_2816b9cd: [None; 2],
            vkMapMemory2KHR: None,
            vkUnmapMemory2KHR: None,
            padding_5a6d8986: [None; 2],
            vkAcquireProfilingLockKHR: None,
            vkReleaseProfilingLockKHR: None,
            padding_76f2673b: [None; 2],
            vkCreatePipelineBinariesKHR: None,
            vkDestroyPipelineBinaryKHR: None,
            vkGetPipelineBinaryDataKHR: None,
            vkGetPipelineKeyKHR: None,
            vkReleaseCapturedPipelineDataKHR: None,
            padding_65232810: [None; 5],
            vkGetPipelineExecutableInternalRepresentationsKHR: None,
            vkGetPipelineExecutablePropertiesKHR: None,
            vkGetPipelineExecutableStatisticsKHR: None,
            padding_f7629b1e: [None; 3],
            vkWaitForPresentKHR: None,
            padding_b16cbe03: [None; 1],
            vkWaitForPresent2KHR: None,
            padding_7401483a: [None; 1],
            vkCmdPushDescriptorSetKHR: None,
            padding_8f7712ad: [None; 1],
            vkCmdTraceRaysIndirect2KHR: None,
            padding_dd5f9b4a: [None; 1],
            vkCmdSetRayTracingPipelineStackSizeKHR: None,
            vkCmdTraceRaysIndirectKHR: None,
            vkCmdTraceRaysKHR: None,
            vkCreateRayTracingPipelinesKHR: None,
            vkGetRayTracingCaptureReplayShaderGroupHandlesKHR: None,
            vkGetRayTracingShaderGroupHandlesKHR: None,
            vkGetRayTracingShaderGroupStackSizeKHR: None,
            padding_af99aedc: [None; 7],
            vkCreateSamplerYcbcrConversionKHR: None,
            vkDestroySamplerYcbcrConversionKHR: None,
            padding_88e61b30: [None; 2],
            vkGetSwapchainStatusKHR: None,
            padding_1ff3379: [None; 1],
            vkAcquireNextImageKHR: None,
            vkCreateSwapchainKHR: None,
            vkDestroySwapchainKHR: None,
            vkGetSwapchainImagesKHR: None,
            vkQueuePresentKHR: None,
            padding_a1de893b: [None; 5],
            vkReleaseSwapchainImagesKHR: None,
            padding_e032d5c4: [None; 1],
            vkCmdPipelineBarrier2KHR: None,
            vkCmdResetEvent2KHR: None,
            vkCmdSetEvent2KHR: None,
            vkCmdWaitEvents2KHR: None,
            vkCmdWriteTimestamp2KHR: None,
            vkQueueSubmit2KHR: None,
            padding_e85bf128: [None; 6],
            vkGetSemaphoreCounterValueKHR: None,
            vkSignalSemaphoreKHR: None,
            vkWaitSemaphoresKHR: None,
            padding_c799d931: [None; 3],
            vkCmdDecodeVideoKHR: None,
            padding_7a7cc7ad: [None; 1],
            vkCmdEncodeVideoKHR: None,
            vkGetEncodedVideoSessionParametersKHR: None,
            padding_f2997fb4: [None; 2],
            vkBindVideoSessionMemoryKHR: None,
            vkCmdBeginVideoCodingKHR: None,
            vkCmdControlVideoCodingKHR: None,
            vkCmdEndVideoCodingKHR: None,
            vkCreateVideoSessionKHR: None,
            vkCreateVideoSessionParametersKHR: None,
            vkDestroyVideoSessionKHR: None,
            vkDestroyVideoSessionParametersKHR: None,
            vkGetVideoSessionMemoryRequirementsKHR: None,
            vkUpdateVideoSessionParametersKHR: None,
            padding_98fb7016: [None; 10],
            vkCmdCuLaunchKernelNVX: None,
            vkCreateCuFunctionNVX: None,
            vkCreateCuModuleNVX: None,
            vkDestroyCuFunctionNVX: None,
            vkDestroyCuModuleNVX: None,
            padding_eb54309b: [None; 5],
            vkGetImageViewHandleNVX: None,
            padding_887f6736: [None; 1],
            vkGetImageViewHandle64NVX: None,
            padding_64ad40e2: [None; 1],
            vkGetImageViewAddressNVX: None,
            padding_d290479a: [None; 1],
            vkCmdSetViewportWScalingNV: None,
            padding_88d7eb2e: [None; 1],
            vkCmdBuildClusterAccelerationStructureIndirectNV: None,
            vkGetClusterAccelerationStructureBuildSizesNV: None,
            padding_60e35395: [None; 2],
            vkCmdConvertCooperativeVectorMatrixNV: None,
            vkConvertCooperativeVectorMatrixNV: None,
            padding_f4a887d0: [None; 2],
            vkCmdCopyMemoryIndirectNV: None,
            vkCmdCopyMemoryToImageIndirectNV: None,
            padding_9536230e: [None; 2],
            vkCmdCudaLaunchKernelNV: None,
            vkCreateCudaFunctionNV: None,
            vkCreateCudaModuleNV: None,
            vkDestroyCudaFunctionNV: None,
            vkDestroyCudaModuleNV: None,
            vkGetCudaModuleCacheNV: None,
            padding_2eabdf3b: [None; 6],
            vkCmdSetCheckpointNV: None,
            vkGetQueueCheckpointDataNV: None,
            padding_adaa5a21: [None; 2],
            vkGetQueueCheckpointData2NV: None,
            padding_c776633d: [None; 1],
            vkCmdBindPipelineShaderGroupNV: None,
            vkCmdExecuteGeneratedCommandsNV: None,
            vkCmdPreprocessGeneratedCommandsNV: None,
            vkCreateIndirectCommandsLayoutNV: None,
            vkDestroyIndirectCommandsLayoutNV: None,
            vkGetGeneratedCommandsMemoryRequirementsNV: None,
            padding_4c7e4395: [None; 6],
            vkCmdUpdatePipelineIndirectBufferNV: None,
            vkGetPipelineIndirectDeviceAddressNV: None,
            vkGetPipelineIndirectMemoryRequirementsNV: None,
            padding_5195094c: [None; 3],
            vkCreateExternalComputeQueueNV: None,
            vkDestroyExternalComputeQueueNV: None,
            vkGetExternalComputeQueueDataNV: None,
            padding_4f947e0b: [None; 3],
            vkGetMemoryRemoteAddressNV: None,
            padding_920e405: [None; 1],
            vkGetMemoryWin32HandleNV: None,
            padding_c13d6f3a: [None; 1],
            vkCmdSetFragmentShadingRateEnumNV: None,
            padding_4979ca14: [None; 1],
            vkGetLatencyTimingsNV: None,
            vkLatencySleepNV: None,
            vkQueueNotifyOutOfBandNV: None,
            vkSetLatencyMarkerNV: None,
            vkSetLatencySleepModeNV: None,
            padding_fabf8b19: [None; 5],
            vkCmdDecompressMemoryIndirectCountNV: None,
            vkCmdDecompressMemoryNV: None,
            padding_706009: [None; 2],
            vkCmdDrawMeshTasksIndirectNV: None,
            vkCmdDrawMeshTasksNV: None,
            padding_ac232758: [None; 2],
            vkCmdDrawMeshTasksIndirectCountNV: None,
            padding_53495be7: [None; 1],
            vkBindOpticalFlowSessionImageNV: None,
            vkCmdOpticalFlowExecuteNV: None,
            vkCreateOpticalFlowSessionNV: None,
            vkDestroyOpticalFlowSessionNV: None,
            padding_f67571eb: [None; 4],
            vkCmdBuildPartitionedAccelerationStructuresNV: None,
            vkGetPartitionedAccelerationStructuresBuildSizesNV: None,
            padding_d27c8c6d: [None; 2],
            vkBindAccelerationStructureMemoryNV: None,
            vkCmdBuildAccelerationStructureNV: None,
            vkCmdCopyAccelerationStructureNV: None,
            vkCmdTraceRaysNV: None,
            vkCmdWriteAccelerationStructuresPropertiesNV: None,
            vkCompileDeferredNV: None,
            vkCreateAccelerationStructureNV: None,
            vkCreateRayTracingPipelinesNV: None,
            vkDestroyAccelerationStructureNV: None,
            vkGetAccelerationStructureHandleNV: None,
            vkGetAccelerationStructureMemoryRequirementsNV: None,
            vkGetRayTracingShaderGroupHandlesNV: None,
            padding_feefbeac: [None; 12],
            vkCmdSetExclusiveScissorEnableNV: None,
            padding_e3c24f80: [None; 1],
            vkCmdSetExclusiveScissorNV: None,
            padding_8e88d86c: [None; 1],
            vkCmdBindShadingRateImageNV: None,
            vkCmdSetCoarseSampleOrderNV: None,
            vkCmdSetViewportShadingRatePaletteNV: None,
            padding_92a0767f: [None; 3],
            vkCmdBindTileMemoryQCOM: None,
            padding_e2d55d04: [None; 1],
            vkGetDynamicRenderingTilePropertiesQCOM: None,
            vkGetFramebufferTilePropertiesQCOM: None,
            padding_be12e32: [None; 2],
            vkCmdBeginPerTileExecutionQCOM: None,
            vkCmdDispatchTileQCOM: None,
            vkCmdEndPerTileExecutionQCOM: None,
            padding_fcd9e1df: [None; 3],
            vkGetScreenBufferPropertiesQNX: None,
            padding_1c27735d: [None; 1],
            vkGetDescriptorSetHostMappingVALVE: None,
            vkGetDescriptorSetLayoutHostMappingInfoVALVE: None,
            padding_fd71e4c6: [None; 2],
            vkCmdSetDepthClampRangeEXT: None,
            padding_faa18a61: [None; 1],
            vkCmdBindVertexBuffers2EXT: None,
            vkCmdSetCullModeEXT: None,
            vkCmdSetDepthBoundsTestEnableEXT: None,
            vkCmdSetDepthCompareOpEXT: None,
            vkCmdSetDepthTestEnableEXT: None,
            vkCmdSetDepthWriteEnableEXT: None,
            vkCmdSetFrontFaceEXT: None,
            vkCmdSetPrimitiveTopologyEXT: None,
            vkCmdSetScissorWithCountEXT: None,
            vkCmdSetStencilOpEXT: None,
            vkCmdSetStencilTestEnableEXT: None,
            vkCmdSetViewportWithCountEXT: None,
            padding_3e8c720f: [None; 12],
            vkCmdSetDepthBiasEnableEXT: None,
            vkCmdSetLogicOpEXT: None,
            vkCmdSetPatchControlPointsEXT: None,
            vkCmdSetPrimitiveRestartEnableEXT: None,
            vkCmdSetRasterizerDiscardEnableEXT: None,
            padding_b93e02a6: [None; 5],
            vkCmdSetAlphaToCoverageEnableEXT: None,
            vkCmdSetAlphaToOneEnableEXT: None,
            vkCmdSetColorBlendEnableEXT: None,
            vkCmdSetColorBlendEquationEXT: None,
            vkCmdSetColorWriteMaskEXT: None,
            vkCmdSetDepthClampEnableEXT: None,
            vkCmdSetLogicOpEnableEXT: None,
            vkCmdSetPolygonModeEXT: None,
            vkCmdSetRasterizationSamplesEXT: None,
            vkCmdSetSampleMaskEXT: None,
            padding_ab566e7e: [None; 10],
            vkCmdSetTessellationDomainOriginEXT: None,
            padding_6730ed0c: [None; 1],
            vkCmdSetRasterizationStreamEXT: None,
            padding_d3ebb335: [None; 1],
            vkCmdSetConservativeRasterizationModeEXT: None,
            vkCmdSetExtraPrimitiveOverestimationSizeEXT: None,
            padding_a21758f4: [None; 2],
            vkCmdSetDepthClipEnableEXT: None,
            padding_a498a838: [None; 1],
            vkCmdSetSampleLocationsEnableEXT: None,
            padding_67db38de: [None; 1],
            vkCmdSetColorBlendAdvancedEXT: None,
            padding_fbea7481: [None; 1],
            vkCmdSetProvokingVertexModeEXT: None,
            padding_3a8ec90e: [None; 1],
            vkCmdSetLineRasterizationModeEXT: None,
            vkCmdSetLineStippleEnableEXT: None,
            padding_29cdb756: [None; 2],
            vkCmdSetDepthClipNegativeOneToOneEXT: None,
            padding_815a7240: [None; 1],
            vkCmdSetViewportWScalingEnableNV: None,
            padding_d1f00511: [None; 1],
            vkCmdSetViewportSwizzleNV: None,
            padding_7a73d553: [None; 1],
            vkCmdSetCoverageToColorEnableNV: None,
            vkCmdSetCoverageToColorLocationNV: None,
            padding_6045fb8c: [None; 2],
            vkCmdSetCoverageModulationModeNV: None,
            vkCmdSetCoverageModulationTableEnableNV: None,
            vkCmdSetCoverageModulationTableNV: None,
            padding_bdc35c80: [None; 3],
            vkCmdSetShadingRateImageEnableNV: None,
            padding_9a5cd6e8: [None; 1],
            vkCmdSetRepresentativeFragmentTestEnableNV: None,
            padding_3ee17e96: [None; 1],
            vkCmdSetCoverageReductionModeNV: None,
            padding_263d525a: [None; 1],
            vkGetImageSubresourceLayout2EXT: None,
            padding_ecddace1: [None; 1],
            vkCmdSetVertexInputEXT: None,
            padding_d83e1de1: [None; 1],
            vkCmdPushDescriptorSetWithTemplateKHR: None,
            padding_60f8358a: [None; 1],
            vkGetDeviceGroupPresentCapabilitiesKHR: None,
            vkGetDeviceGroupSurfacePresentModesKHR: None,
            padding_460290c6: [None; 2],
            vkAcquireNextImage2KHR: None,
            padding_cffc198: [None; 1],
        }
    }
}

impl VolkDeviceTable {
    /// Look an entry point up by name; `None` for unknown names and
    /// for known-but-unloaded (null) entry points alike — use
    /// [`VolkDeviceTable::is_known`] to distinguish.
    pub fn get(&self, name: &str) -> PfnVoidFunction {
        match name {
            "vkAllocateCommandBuffers" => self.vkAllocateCommandBuffers,
            "vkAllocateDescriptorSets" => self.vkAllocateDescriptorSets,
            "vkAllocateMemory" => self.vkAllocateMemory,
            "vkBeginCommandBuffer" => self.vkBeginCommandBuffer,
            "vkBindBufferMemory" => self.vkBindBufferMemory,
            "vkBindImageMemory" => self.vkBindImageMemory,
            "vkCmdBeginQuery" => self.vkCmdBeginQuery,
            "vkCmdBeginRenderPass" => self.vkCmdBeginRenderPass,
            "vkCmdBindDescriptorSets" => self.vkCmdBindDescriptorSets,
            "vkCmdBindIndexBuffer" => self.vkCmdBindIndexBuffer,
            "vkCmdBindPipeline" => self.vkCmdBindPipeline,
            "vkCmdBindVertexBuffers" => self.vkCmdBindVertexBuffers,
            "vkCmdBlitImage" => self.vkCmdBlitImage,
            "vkCmdClearAttachments" => self.vkCmdClearAttachments,
            "vkCmdClearColorImage" => self.vkCmdClearColorImage,
            "vkCmdClearDepthStencilImage" => self.vkCmdClearDepthStencilImage,
            "vkCmdCopyBuffer" => self.vkCmdCopyBuffer,
            "vkCmdCopyBufferToImage" => self.vkCmdCopyBufferToImage,
            "vkCmdCopyImage" => self.vkCmdCopyImage,
            "vkCmdCopyImageToBuffer" => self.vkCmdCopyImageToBuffer,
            "vkCmdCopyQueryPoolResults" => self.vkCmdCopyQueryPoolResults,
            "vkCmdDispatch" => self.vkCmdDispatch,
            "vkCmdDispatchIndirect" => self.vkCmdDispatchIndirect,
            "vkCmdDraw" => self.vkCmdDraw,
            "vkCmdDrawIndexed" => self.vkCmdDrawIndexed,
            "vkCmdDrawIndexedIndirect" => self.vkCmdDrawIndexedIndirect,
            "vkCmdDrawIndirect" => self.vkCmdDrawIndirect,
            "vkCmdEndQuery" => self.vkCmdEndQuery,
            "vkCmdEndRenderPass" => self.vkCmdEndRenderPass,
            "vkCmdExecuteCommands" => self.vkCmdExecuteCommands,
            "vkCmdFillBuffer" => self.vkCmdFillBuffer,
            "vkCmdNextSubpass" => self.vkCmdNextSubpass,
            "vkCmdPipelineBarrier" => self.vkCmdPipelineBarrier,
            "vkCmdPushConstants" => self.vkCmdPushConstants,
            "vkCmdResetEvent" => self.vkCmdResetEvent,
            "vkCmdResetQueryPool" => self.vkCmdResetQueryPool,
            "vkCmdResolveImage" => self.vkCmdResolveImage,
            "vkCmdSetBlendConstants" => self.vkCmdSetBlendConstants,
            "vkCmdSetDepthBias" => self.vkCmdSetDepthBias,
            "vkCmdSetDepthBounds" => self.vkCmdSetDepthBounds,
            "vkCmdSetEvent" => self.vkCmdSetEvent,
            "vkCmdSetLineWidth" => self.vkCmdSetLineWidth,
            "vkCmdSetScissor" => self.vkCmdSetScissor,
            "vkCmdSetStencilCompareMask" => self.vkCmdSetStencilCompareMask,
            "vkCmdSetStencilReference" => self.vkCmdSetStencilReference,
            "vkCmdSetStencilWriteMask" => self.vkCmdSetStencilWriteMask,
            "vkCmdSetViewport" => self.vkCmdSetViewport,
            "vkCmdUpdateBuffer" => self.vkCmdUpdateBuffer,
            "vkCmdWaitEvents" => self.vkCmdWaitEvents,
            "vkCmdWriteTimestamp" => self.vkCmdWriteTimestamp,
            "vkCreateBuffer" => self.vkCreateBuffer,
            "vkCreateBufferView" => self.vkCreateBufferView,
            "vkCreateCommandPool" => self.vkCreateCommandPool,
            "vkCreateComputePipelines" => self.vkCreateComputePipelines,
            "vkCreateDescriptorPool" => self.vkCreateDescriptorPool,
            "vkCreateDescriptorSetLayout" => self.vkCreateDescriptorSetLayout,
            "vkCreateEvent" => self.vkCreateEvent,
            "vkCreateFence" => self.vkCreateFence,
            "vkCreateFramebuffer" => self.vkCreateFramebuffer,
            "vkCreateGraphicsPipelines" => self.vkCreateGraphicsPipelines,
            "vkCreateImage" => self.vkCreateImage,
            "vkCreateImageView" => self.vkCreateImageView,
            "vkCreatePipelineCache" => self.vkCreatePipelineCache,
            "vkCreatePipelineLayout" => self.vkCreatePipelineLayout,
            "vkCreateQueryPool" => self.vkCreateQueryPool,
            "vkCreateRenderPass" => self.vkCreateRenderPass,
            "vkCreateSampler" => self.vkCreateSampler,
            "vkCreateSemaphore" => self.vkCreateSemaphore,
            "vkCreateShaderModule" => self.vkCreateShaderModule,
            "vkDestroyBuffer" => self.vkDestroyBuffer,
            "vkDestroyBufferView" => self.vkDestroyBufferView,
            "vkDestroyCommandPool" => self.vkDestroyCommandPool,
            "vkDestroyDescriptorPool" => self.vkDestroyDescriptorPool,
            "vkDestroyDescriptorSetLayout" => self.vkDestroyDescriptorSetLayout,
            "vkDestroyDevice" => self.vkDestroyDevice,
            "vkDestroyEvent" => self.vkDestroyEvent,
            "vkDestroyFence" => self.vkDestroyFence,
            "vkDestroyFramebuffer" => self.vkDestroyFramebuffer,
            "vkDestroyImage" => self.vkDestroyImage,
            "vkDestroyImageView" => self.vkDestroyImageView,
            "vkDestroyPipeline" => self.vkDestroyPipeline,
            "vkDestroyPipelineCache" => self.vkDestroyPipelineCache,
            "vkDestroyPipelineLayout" => self.vkDestroyPipelineLayout,
            "vkDestroyQueryPool" => self.vkDestroyQueryPool,
            "vkDestroyRenderPass" => self.vkDestroyRenderPass,
            "vkDestroySampler" => self.vkDestroySampler,
            "vkDestroySemaphore" => self.vkDestroySemaphore,
            "vkDestroyShaderModule" => self.vkDestroyShaderModule,
            "vkDeviceWaitIdle" => self.vkDeviceWaitIdle,
            "vkEndCommandBuffer" => self.vkEndCommandBuffer,
            "vkFlushMappedMemoryRanges" => self.vkFlushMappedMemoryRanges,
            "vkFreeCommandBuffers" => self.vkFreeCommandBuffers,
            "vkFreeDescriptorSets" => self.vkFreeDescriptorSets,
            "vkFreeMemory" => self.vkFreeMemory,
            "vkGetBufferMemoryRequirements" => self.vkGetBufferMemoryRequirements,
            "vkGetDeviceMemoryCommitment" => self.vkGetDeviceMemoryCommitment,
            "vkGetDeviceQueue" => self.vkGetDeviceQueue,
            "vkGetEventStatus" => self.vkGetEventStatus,
            "vkGetFenceStatus" => self.vkGetFenceStatus,
            "vkGetImageMemoryRequirements" => self.vkGetImageMemoryRequirements,
            "vkGetImageSparseMemoryRequirements" => self.vkGetImageSparseMemoryRequirements,
            "vkGetImageSubresourceLayout" => self.vkGetImageSubresourceLayout,
            "vkGetPipelineCacheData" => self.vkGetPipelineCacheData,
            "vkGetQueryPoolResults" => self.vkGetQueryPoolResults,
            "vkGetRenderAreaGranularity" => self.vkGetRenderAreaGranularity,
            "vkInvalidateMappedMemoryRanges" => self.vkInvalidateMappedMemoryRanges,
            "vkMapMemory" => self.vkMapMemory,
            "vkMergePipelineCaches" => self.vkMergePipelineCaches,
            "vkQueueBindSparse" => self.vkQueueBindSparse,
            "vkQueueSubmit" => self.vkQueueSubmit,
            "vkQueueWaitIdle" => self.vkQueueWaitIdle,
            "vkResetCommandBuffer" => self.vkResetCommandBuffer,
            "vkResetCommandPool" => self.vkResetCommandPool,
            "vkResetDescriptorPool" => self.vkResetDescriptorPool,
            "vkResetEvent" => self.vkResetEvent,
            "vkResetFences" => self.vkResetFences,
            "vkSetEvent" => self.vkSetEvent,
            "vkUnmapMemory" => self.vkUnmapMemory,
            "vkUpdateDescriptorSets" => self.vkUpdateDescriptorSets,
            "vkWaitForFences" => self.vkWaitForFences,
            "vkBindBufferMemory2" => self.vkBindBufferMemory2,
            "vkBindImageMemory2" => self.vkBindImageMemory2,
            "vkCmdDispatchBase" => self.vkCmdDispatchBase,
            "vkCmdSetDeviceMask" => self.vkCmdSetDeviceMask,
            "vkCreateDescriptorUpdateTemplate" => self.vkCreateDescriptorUpdateTemplate,
            "vkCreateSamplerYcbcrConversion" => self.vkCreateSamplerYcbcrConversion,
            "vkDestroyDescriptorUpdateTemplate" => self.vkDestroyDescriptorUpdateTemplate,
            "vkDestroySamplerYcbcrConversion" => self.vkDestroySamplerYcbcrConversion,
            "vkGetBufferMemoryRequirements2" => self.vkGetBufferMemoryRequirements2,
            "vkGetDescriptorSetLayoutSupport" => self.vkGetDescriptorSetLayoutSupport,
            "vkGetDeviceGroupPeerMemoryFeatures" => self.vkGetDeviceGroupPeerMemoryFeatures,
            "vkGetDeviceQueue2" => self.vkGetDeviceQueue2,
            "vkGetImageMemoryRequirements2" => self.vkGetImageMemoryRequirements2,
            "vkGetImageSparseMemoryRequirements2" => self.vkGetImageSparseMemoryRequirements2,
            "vkTrimCommandPool" => self.vkTrimCommandPool,
            "vkUpdateDescriptorSetWithTemplate" => self.vkUpdateDescriptorSetWithTemplate,
            "vkCmdBeginRenderPass2" => self.vkCmdBeginRenderPass2,
            "vkCmdDrawIndexedIndirectCount" => self.vkCmdDrawIndexedIndirectCount,
            "vkCmdDrawIndirectCount" => self.vkCmdDrawIndirectCount,
            "vkCmdEndRenderPass2" => self.vkCmdEndRenderPass2,
            "vkCmdNextSubpass2" => self.vkCmdNextSubpass2,
            "vkCreateRenderPass2" => self.vkCreateRenderPass2,
            "vkGetBufferDeviceAddress" => self.vkGetBufferDeviceAddress,
            "vkGetBufferOpaqueCaptureAddress" => self.vkGetBufferOpaqueCaptureAddress,
            "vkGetDeviceMemoryOpaqueCaptureAddress" => self.vkGetDeviceMemoryOpaqueCaptureAddress,
            "vkGetSemaphoreCounterValue" => self.vkGetSemaphoreCounterValue,
            "vkResetQueryPool" => self.vkResetQueryPool,
            "vkSignalSemaphore" => self.vkSignalSemaphore,
            "vkWaitSemaphores" => self.vkWaitSemaphores,
            "vkCmdBeginRendering" => self.vkCmdBeginRendering,
            "vkCmdBindVertexBuffers2" => self.vkCmdBindVertexBuffers2,
            "vkCmdBlitImage2" => self.vkCmdBlitImage2,
            "vkCmdCopyBuffer2" => self.vkCmdCopyBuffer2,
            "vkCmdCopyBufferToImage2" => self.vkCmdCopyBufferToImage2,
            "vkCmdCopyImage2" => self.vkCmdCopyImage2,
            "vkCmdCopyImageToBuffer2" => self.vkCmdCopyImageToBuffer2,
            "vkCmdEndRendering" => self.vkCmdEndRendering,
            "vkCmdPipelineBarrier2" => self.vkCmdPipelineBarrier2,
            "vkCmdResetEvent2" => self.vkCmdResetEvent2,
            "vkCmdResolveImage2" => self.vkCmdResolveImage2,
            "vkCmdSetCullMode" => self.vkCmdSetCullMode,
            "vkCmdSetDepthBiasEnable" => self.vkCmdSetDepthBiasEnable,
            "vkCmdSetDepthBoundsTestEnable" => self.vkCmdSetDepthBoundsTestEnable,
            "vkCmdSetDepthCompareOp" => self.vkCmdSetDepthCompareOp,
            "vkCmdSetDepthTestEnable" => self.vkCmdSetDepthTestEnable,
            "vkCmdSetDepthWriteEnable" => self.vkCmdSetDepthWriteEnable,
            "vkCmdSetEvent2" => self.vkCmdSetEvent2,
            "vkCmdSetFrontFace" => self.vkCmdSetFrontFace,
            "vkCmdSetPrimitiveRestartEnable" => self.vkCmdSetPrimitiveRestartEnable,
            "vkCmdSetPrimitiveTopology" => self.vkCmdSetPrimitiveTopology,
            "vkCmdSetRasterizerDiscardEnable" => self.vkCmdSetRasterizerDiscardEnable,
            "vkCmdSetScissorWithCount" => self.vkCmdSetScissorWithCount,
            "vkCmdSetStencilOp" => self.vkCmdSetStencilOp,
            "vkCmdSetStencilTestEnable" => self.vkCmdSetStencilTestEnable,
            "vkCmdSetViewportWithCount" => self.vkCmdSetViewportWithCount,
            "vkCmdWaitEvents2" => self.vkCmdWaitEvents2,
            "vkCmdWriteTimestamp2" => self.vkCmdWriteTimestamp2,
            "vkCreatePrivateDataSlot" => self.vkCreatePrivateDataSlot,
            "vkDestroyPrivateDataSlot" => self.vkDestroyPrivateDataSlot,
            "vkGetDeviceBufferMemoryRequirements" => self.vkGetDeviceBufferMemoryRequirements,
            "vkGetDeviceImageMemoryRequirements" => self.vkGetDeviceImageMemoryRequirements,
            "vkGetDeviceImageSparseMemoryRequirements" => self.vkGetDeviceImageSparseMemoryRequirements,
            "vkGetPrivateData" => self.vkGetPrivateData,
            "vkQueueSubmit2" => self.vkQueueSubmit2,
            "vkSetPrivateData" => self.vkSetPrivateData,
            "vkCmdBindDescriptorSets2" => self.vkCmdBindDescriptorSets2,
            "vkCmdBindIndexBuffer2" => self.vkCmdBindIndexBuffer2,
            "vkCmdPushConstants2" => self.vkCmdPushConstants2,
            "vkCmdPushDescriptorSet" => self.vkCmdPushDescriptorSet,
            "vkCmdPushDescriptorSet2" => self.vkCmdPushDescriptorSet2,
            "vkCmdPushDescriptorSetWithTemplate" => self.vkCmdPushDescriptorSetWithTemplate,
            "vkCmdPushDescriptorSetWithTemplate2" => self.vkCmdPushDescriptorSetWithTemplate2,
            "vkCmdSetLineStipple" => self.vkCmdSetLineStipple,
            "vkCmdSetRenderingAttachmentLocations" => self.vkCmdSetRenderingAttachmentLocations,
            "vkCmdSetRenderingInputAttachmentIndices" => self.vkCmdSetRenderingInputAttachmentIndices,
            "vkCopyImageToImage" => self.vkCopyImageToImage,
            "vkCopyImageToMemory" => self.vkCopyImageToMemory,
            "vkCopyMemoryToImage" => self.vkCopyMemoryToImage,
            "vkGetDeviceImageSubresourceLayout" => self.vkGetDeviceImageSubresourceLayout,
            "vkGetImageSubresourceLayout2" => self.vkGetImageSubresourceLayout2,
            "vkGetRenderingAreaGranularity" => self.vkGetRenderingAreaGranularity,
            "vkMapMemory2" => self.vkMapMemory2,
            "vkTransitionImageLayout" => self.vkTransitionImageLayout,
            "vkUnmapMemory2" => self.vkUnmapMemory2,
            "vkCmdDispatchGraphAMDX" => self.vkCmdDispatchGraphAMDX,
            "vkCmdDispatchGraphIndirectAMDX" => self.vkCmdDispatchGraphIndirectAMDX,
            "vkCmdDispatchGraphIndirectCountAMDX" => self.vkCmdDispatchGraphIndirectCountAMDX,
            "vkCmdInitializeGraphScratchMemoryAMDX" => self.vkCmdInitializeGraphScratchMemoryAMDX,
            "vkCreateExecutionGraphPipelinesAMDX" => self.vkCreateExecutionGraphPipelinesAMDX,
            "vkGetExecutionGraphPipelineNodeIndexAMDX" => self.vkGetExecutionGraphPipelineNodeIndexAMDX,
            "vkGetExecutionGraphPipelineScratchSizeAMDX" => self.vkGetExecutionGraphPipelineScratchSizeAMDX,
            "vkAntiLagUpdateAMD" => self.vkAntiLagUpdateAMD,
            "vkCmdWriteBufferMarkerAMD" => self.vkCmdWriteBufferMarkerAMD,
            "vkCmdWriteBufferMarker2AMD" => self.vkCmdWriteBufferMarker2AMD,
            "vkSetLocalDimmingAMD" => self.vkSetLocalDimmingAMD,
            "vkCmdDrawIndexedIndirectCountAMD" => self.vkCmdDrawIndexedIndirectCountAMD,
            "vkCmdDrawIndirectCountAMD" => self.vkCmdDrawIndirectCountAMD,
            "vkGetShaderInfoAMD" => self.vkGetShaderInfoAMD,
            "vkGetAndroidHardwareBufferPropertiesANDROID" => self.vkGetAndroidHardwareBufferPropertiesANDROID,
            "vkGetMemoryAndroidHardwareBufferANDROID" => self.vkGetMemoryAndroidHardwareBufferANDROID,
            "vkBindDataGraphPipelineSessionMemoryARM" => self.vkBindDataGraphPipelineSessionMemoryARM,
            "vkCmdDispatchDataGraphARM" => self.vkCmdDispatchDataGraphARM,
            "vkCreateDataGraphPipelineSessionARM" => self.vkCreateDataGraphPipelineSessionARM,
            "vkCreateDataGraphPipelinesARM" => self.vkCreateDataGraphPipelinesARM,
            "vkDestroyDataGraphPipelineSessionARM" => self.vkDestroyDataGraphPipelineSessionARM,
            "vkGetDataGraphPipelineAvailablePropertiesARM" => self.vkGetDataGraphPipelineAvailablePropertiesARM,
            "vkGetDataGraphPipelinePropertiesARM" => self.vkGetDataGraphPipelinePropertiesARM,
            "vkGetDataGraphPipelineSessionBindPointRequirementsARM" => self.vkGetDataGraphPipelineSessionBindPointRequirementsARM,
            "vkGetDataGraphPipelineSessionMemoryRequirementsARM" => self.vkGetDataGraphPipelineSessionMemoryRequirementsARM,
            "vkBindTensorMemoryARM" => self.vkBindTensorMemoryARM,
            "vkCmdCopyTensorARM" => self.vkCmdCopyTensorARM,
            "vkCreateTensorARM" => self.vkCreateTensorARM,
            "vkCreateTensorViewARM" => self.vkCreateTensorViewARM,
            "vkDestroyTensorARM" => self.vkDestroyTensorARM,
            "vkDestroyTensorViewARM" => self.vkDestroyTensorViewARM,
            "vkGetDeviceTensorMemoryRequirementsARM" => self.vkGetDeviceTensorMemoryRequirementsARM,
            "vkGetTensorMemoryRequirementsARM" => self.vkGetTensorMemoryRequirementsARM,
            "vkGetTensorOpaqueCaptureDescriptorDataARM" => self.vkGetTensorOpaqueCaptureDescriptorDataARM,
            "vkGetTensorViewOpaqueCaptureDescriptorDataARM" => self.vkGetTensorViewOpaqueCaptureDescriptorDataARM,
            "vkCmdSetAttachmentFeedbackLoopEnableEXT" => self.vkCmdSetAttachmentFeedbackLoopEnableEXT,
            "vkGetBufferDeviceAddressEXT" => self.vkGetBufferDeviceAddressEXT,
            "vkGetCalibratedTimestampsEXT" => self.vkGetCalibratedTimestampsEXT,
            "vkCmdSetColorWriteEnableEXT" => self.vkCmdSetColorWriteEnableEXT,
            "vkCmdBeginConditionalRenderingEXT" => self.vkCmdBeginConditionalRenderingEXT,
            "vkCmdEndConditionalRenderingEXT" => self.vkCmdEndConditionalRenderingEXT,
            "vkCmdDebugMarkerBeginEXT" => self.vkCmdDebugMarkerBeginEXT,
            "vkCmdDebugMarkerEndEXT" => self.vkCmdDebugMarkerEndEXT,
            "vkCmdDebugMarkerInsertEXT" => self.vkCmdDebugMarkerInsertEXT,
            "vkDebugMarkerSetObjectNameEXT" => self.vkDebugMarkerSetObjectNameEXT,
            "vkDebugMarkerSetObjectTagEXT" => self.vkDebugMarkerSetObjectTagEXT,
            "vkCmdSetDepthBias2EXT" => self.vkCmdSetDepthBias2EXT,
            "vkCmdBindDescriptorBufferEmbeddedSamplersEXT" => self.vkCmdBindDescriptorBufferEmbeddedSamplersEXT,
            "vkCmdBindDescriptorBuffersEXT" => self.vkCmdBindDescriptorBuffersEXT,
            "vkCmdSetDescriptorBufferOffsetsEXT" => self.vkCmdSetDescriptorBufferOffsetsEXT,
            "vkGetBufferOpaqueCaptureDescriptorDataEXT" => self.vkGetBufferOpaqueCaptureDescriptorDataEXT,
            "vkGetDescriptorEXT" => self.vkGetDescriptorEXT,
            "vkGetDescriptorSetLayoutBindingOffsetEXT" => self.vkGetDescriptorSetLayoutBindingOffsetEXT,
            "vkGetDescriptorSetLayoutSizeEXT" => self.vkGetDescriptorSetLayoutSizeEXT,
            "vkGetImageOpaqueCaptureDescriptorDataEXT" => self.vkGetImageOpaqueCaptureDescriptorDataEXT,
            "vkGetImageViewOpaqueCaptureDescriptorDataEXT" => self.vkGetImageViewOpaqueCaptureDescriptorDataEXT,
            "vkGetSamplerOpaqueCaptureDescriptorDataEXT" => self.vkGetSamplerOpaqueCaptureDescriptorDataEXT,
            "vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT" => self.vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT,
            "vkGetDeviceFaultInfoEXT" => self.vkGetDeviceFaultInfoEXT,
            "vkCmdExecuteGeneratedCommandsEXT" => self.vkCmdExecuteGeneratedCommandsEXT,
            "vkCmdPreprocessGeneratedCommandsEXT" => self.vkCmdPreprocessGeneratedCommandsEXT,
            "vkCreateIndirectCommandsLayoutEXT" => self.vkCreateIndirectCommandsLayoutEXT,
            "vkCreateIndirectExecutionSetEXT" => self.vkCreateIndirectExecutionSetEXT,
            "vkDestroyIndirectCommandsLayoutEXT" => self.vkDestroyIndirectCommandsLayoutEXT,
            "vkDestroyIndirectExecutionSetEXT" => self.vkDestroyIndirectExecutionSetEXT,
            "vkGetGeneratedCommandsMemoryRequirementsEXT" => self.vkGetGeneratedCommandsMemoryRequirementsEXT,
            "vkUpdateIndirectExecutionSetPipelineEXT" => self.vkUpdateIndirectExecutionSetPipelineEXT,
            "vkUpdateIndirectExecutionSetShaderEXT" => self.vkUpdateIndirectExecutionSetShaderEXT,
            "vkCmdSetDiscardRectangleEXT" => self.vkCmdSetDiscardRectangleEXT,
            "vkCmdSetDiscardRectangleEnableEXT" => self.vkCmdSetDiscardRectangleEnableEXT,
            "vkCmdSetDiscardRectangleModeEXT" => self.vkCmdSetDiscardRectangleModeEXT,
            "vkDisplayPowerControlEXT" => self.vkDisplayPowerControlEXT,
            "vkGetSwapchainCounterEXT" => self.vkGetSwapchainCounterEXT,
            "vkRegisterDeviceEventEXT" => self.vkRegisterDeviceEventEXT,
            "vkRegisterDisplayEventEXT" => self.vkRegisterDisplayEventEXT,
            "vkGetMemoryHostPointerPropertiesEXT" => self.vkGetMemoryHostPointerPropertiesEXT,
            "vkGetMemoryMetalHandleEXT" => self.vkGetMemoryMetalHandleEXT,
            "vkGetMemoryMetalHandlePropertiesEXT" => self.vkGetMemoryMetalHandlePropertiesEXT,
            "vkCmdEndRendering2EXT" => self.vkCmdEndRendering2EXT,
            "vkAcquireFullScreenExclusiveModeEXT" => self.vkAcquireFullScreenExclusiveModeEXT,
            "vkReleaseFullScreenExclusiveModeEXT" => self.vkReleaseFullScreenExclusiveModeEXT,
            "vkGetDeviceGroupSurfacePresentModes2EXT" => self.vkGetDeviceGroupSurfacePresentModes2EXT,
            "vkSetHdrMetadataEXT" => self.vkSetHdrMetadataEXT,
            "vkCopyImageToImageEXT" => self.vkCopyImageToImageEXT,
            "vkCopyImageToMemoryEXT" => self.vkCopyImageToMemoryEXT,
            "vkCopyMemoryToImageEXT" => self.vkCopyMemoryToImageEXT,
            "vkTransitionImageLayoutEXT" => self.vkTransitionImageLayoutEXT,
            "vkResetQueryPoolEXT" => self.vkResetQueryPoolEXT,
            "vkGetImageDrmFormatModifierPropertiesEXT" => self.vkGetImageDrmFormatModifierPropertiesEXT,
            "vkCmdSetLineStippleEXT" => self.vkCmdSetLineStippleEXT,
            "vkCmdDrawMeshTasksEXT" => self.vkCmdDrawMeshTasksEXT,
            "vkCmdDrawMeshTasksIndirectEXT" => self.vkCmdDrawMeshTasksIndirectEXT,
            "vkCmdDrawMeshTasksIndirectCountEXT" => self.vkCmdDrawMeshTasksIndirectCountEXT,
            "vkExportMetalObjectsEXT" => self.vkExportMetalObjectsEXT,
            "vkCmdDrawMultiEXT" => self.vkCmdDrawMultiEXT,
            "vkCmdDrawMultiIndexedEXT" => self.vkCmdDrawMultiIndexedEXT,
            "vkBuildMicromapsEXT" => self.vkBuildMicromapsEXT,
            "vkCmdBuildMicromapsEXT" => self.vkCmdBuildMicromapsEXT,
            "vkCmdCopyMemoryToMicromapEXT" => self.vkCmdCopyMemoryToMicromapEXT,
            "vkCmdCopyMicromapEXT" => self.vkCmdCopyMicromapEXT,
            "vkCmdCopyMicromapToMemoryEXT" => self.vkCmdCopyMicromapToMemoryEXT,
            "vkCmdWriteMicromapsPropertiesEXT" => self.vkCmdWriteMicromapsPropertiesEXT,
            "vkCopyMemoryToMicromapEXT" => self.vkCopyMemoryToMicromapEXT,
            "vkCopyMicromapEXT" => self.vkCopyMicromapEXT,
            "vkCopyMicromapToMemoryEXT" => self.vkCopyMicromapToMemoryEXT,
            "vkCreateMicromapEXT" => self.vkCreateMicromapEXT,
            "vkDestroyMicromapEXT" => self.vkDestroyMicromapEXT,
            "vkGetDeviceMicromapCompatibilityEXT" => self.vkGetDeviceMicromapCompatibilityEXT,
            "vkGetMicromapBuildSizesEXT" => self.vkGetMicromapBuildSizesEXT,
            "vkWriteMicromapsPropertiesEXT" => self.vkWriteMicromapsPropertiesEXT,
            "vkSetDeviceMemoryPriorityEXT" => self.vkSetDeviceMemoryPriorityEXT,
            "vkGetPipelinePropertiesEXT" => self.vkGetPipelinePropertiesEXT,
            "vkCreatePrivateDataSlotEXT" => self.vkCreatePrivateDataSlotEXT,
            "vkDestroyPrivateDataSlotEXT" => self.vkDestroyPrivateDataSlotEXT,
            "vkGetPrivateDataEXT" => self.vkGetPrivateDataEXT,
            "vkSetPrivateDataEXT" => self.vkSetPrivateDataEXT,
            "vkCmdSetSampleLocationsEXT" => self.vkCmdSetSampleLocationsEXT,
            "vkGetShaderModuleCreateInfoIdentifierEXT" => self.vkGetShaderModuleCreateInfoIdentifierEXT,
            "vkGetShaderModuleIdentifierEXT" => self.vkGetShaderModuleIdentifierEXT,
            "vkCmdBindShadersEXT" => self.vkCmdBindShadersEXT,
            "vkCreateShadersEXT" => self.vkCreateShadersEXT,
            "vkDestroyShaderEXT" => self.vkDestroyShaderEXT,
            "vkGetShaderBinaryDataEXT" => self.vkGetShaderBinaryDataEXT,
            "vkReleaseSwapchainImagesEXT" => self.vkReleaseSwapchainImagesEXT,
            "vkCmdBeginQueryIndexedEXT" => self.vkCmdBeginQueryIndexedEXT,
            "vkCmdBeginTransformFeedbackEXT" => self.vkCmdBeginTransformFeedbackEXT,
            "vkCmdBindTransformFeedbackBuffersEXT" => self.vkCmdBindTransformFeedbackBuffersEXT,
            "vkCmdDrawIndirectByteCountEXT" => self.vkCmdDrawIndirectByteCountEXT,
            "vkCmdEndQueryIndexedEXT" => self.vkCmdEndQueryIndexedEXT,
            "vkCmdEndTransformFeedbackEXT" => self.vkCmdEndTransformFeedbackEXT,
            "vkCreateValidationCacheEXT" => self.vkCreateValidationCacheEXT,
            "vkDestroyValidationCacheEXT" => self.vkDestroyValidationCacheEXT,
            "vkGetValidationCacheDataEXT" => self.vkGetValidationCacheDataEXT,
            "vkMergeValidationCachesEXT" => self.vkMergeValidationCachesEXT,
            "vkCreateBufferCollectionFUCHSIA" => self.vkCreateBufferCollectionFUCHSIA,
            "vkDestroyBufferCollectionFUCHSIA" => self.vkDestroyBufferCollectionFUCHSIA,
            "vkGetBufferCollectionPropertiesFUCHSIA" => self.vkGetBufferCollectionPropertiesFUCHSIA,
            "vkSetBufferCollectionBufferConstraintsFUCHSIA" => self.vkSetBufferCollectionBufferConstraintsFUCHSIA,
            "vkSetBufferCollectionImageConstraintsFUCHSIA" => self.vkSetBufferCollectionImageConstraintsFUCHSIA,
            "vkGetMemoryZirconHandleFUCHSIA" => self.vkGetMemoryZirconHandleFUCHSIA,
            "vkGetMemoryZirconHandlePropertiesFUCHSIA" => self.vkGetMemoryZirconHandlePropertiesFUCHSIA,
            "vkGetSemaphoreZirconHandleFUCHSIA" => self.vkGetSemaphoreZirconHandleFUCHSIA,
            "vkImportSemaphoreZirconHandleFUCHSIA" => self.vkImportSemaphoreZirconHandleFUCHSIA,
            "vkGetPastPresentationTimingGOOGLE" => self.vkGetPastPresentationTimingGOOGLE,
            "vkGetRefreshCycleDurationGOOGLE" => self.vkGetRefreshCycleDurationGOOGLE,
            "vkCmdDrawClusterHUAWEI" => self.vkCmdDrawClusterHUAWEI,
            "vkCmdDrawClusterIndirectHUAWEI" => self.vkCmdDrawClusterIndirectHUAWEI,
            "vkCmdBindInvocationMaskHUAWEI" => self.vkCmdBindInvocationMaskHUAWEI,
            "vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI" => self.vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI,
            "vkCmdSubpassShadingHUAWEI" => self.vkCmdSubpassShadingHUAWEI,
            "vkAcquirePerformanceConfigurationINTEL" => self.vkAcquirePerformanceConfigurationINTEL,
            "vkCmdSetPerformanceMarkerINTEL" => self.vkCmdSetPerformanceMarkerINTEL,
            "vkCmdSetPerformanceOverrideINTEL" => self.vkCmdSetPerformanceOverrideINTEL,
            "vkCmdSetPerformanceStreamMarkerINTEL" => self.vkCmdSetPerformanceStreamMarkerINTEL,
            "vkGetPerformanceParameterINTEL" => self.vkGetPerformanceParameterINTEL,
            "vkInitializePerformanceApiINTEL" => self.vkInitializePerformanceApiINTEL,
            "vkQueueSetPerformanceConfigurationINTEL" => self.vkQueueSetPerformanceConfigurationINTEL,
            "vkReleasePerformanceConfigurationINTEL" => self.vkReleasePerformanceConfigurationINTEL,
            "vkUninitializePerformanceApiINTEL" => self.vkUninitializePerformanceApiINTEL,
            "vkBuildAccelerationStructuresKHR" => self.vkBuildAccelerationStructuresKHR,
            "vkCmdBuildAccelerationStructuresIndirectKHR" => self.vkCmdBuildAccelerationStructuresIndirectKHR,
            "vkCmdBuildAccelerationStructuresKHR" => self.vkCmdBuildAccelerationStructuresKHR,
            "vkCmdCopyAccelerationStructureKHR" => self.vkCmdCopyAccelerationStructureKHR,
            "vkCmdCopyAccelerationStructureToMemoryKHR" => self.vkCmdCopyAccelerationStructureToMemoryKHR,
            "vkCmdCopyMemoryToAccelerationStructureKHR" => self.vkCmdCopyMemoryToAccelerationStructureKHR,
            "vkCmdWriteAccelerationStructuresPropertiesKHR" => self.vkCmdWriteAccelerationStructuresPropertiesKHR,
            "vkCopyAccelerationStructureKHR" => self.vkCopyAccelerationStructureKHR,
            "vkCopyAccelerationStructureToMemoryKHR" => self.vkCopyAccelerationStructureToMemoryKHR,
            "vkCopyMemoryToAccelerationStructureKHR" => self.vkCopyMemoryToAccelerationStructureKHR,
            "vkCreateAccelerationStructureKHR" => self.vkCreateAccelerationStructureKHR,
            "vkDestroyAccelerationStructureKHR" => self.vkDestroyAccelerationStructureKHR,
            "vkGetAccelerationStructureBuildSizesKHR" => self.vkGetAccelerationStructureBuildSizesKHR,
            "vkGetAccelerationStructureDeviceAddressKHR" => self.vkGetAccelerationStructureDeviceAddressKHR,
            "vkGetDeviceAccelerationStructureCompatibilityKHR" => self.vkGetDeviceAccelerationStructureCompatibilityKHR,
            "vkWriteAccelerationStructuresPropertiesKHR" => self.vkWriteAccelerationStructuresPropertiesKHR,
            "vkBindBufferMemory2KHR" => self.vkBindBufferMemory2KHR,
            "vkBindImageMemory2KHR" => self.vkBindImageMemory2KHR,
            "vkGetBufferDeviceAddressKHR" => self.vkGetBufferDeviceAddressKHR,
            "vkGetBufferOpaqueCaptureAddressKHR" => self.vkGetBufferOpaqueCaptureAddressKHR,
            "vkGetDeviceMemoryOpaqueCaptureAddressKHR" => self.vkGetDeviceMemoryOpaqueCaptureAddressKHR,
            "vkGetCalibratedTimestampsKHR" => self.vkGetCalibratedTimestampsKHR,
            "vkCmdBlitImage2KHR" => self.vkCmdBlitImage2KHR,
            "vkCmdCopyBuffer2KHR" => self.vkCmdCopyBuffer2KHR,
            "vkCmdCopyBufferToImage2KHR" => self.vkCmdCopyBufferToImage2KHR,
            "vkCmdCopyImage2KHR" => self.vkCmdCopyImage2KHR,
            "vkCmdCopyImageToBuffer2KHR" => self.vkCmdCopyImageToBuffer2KHR,
            "vkCmdResolveImage2KHR" => self.vkCmdResolveImage2KHR,
            "vkCmdBeginRenderPass2KHR" => self.vkCmdBeginRenderPass2KHR,
            "vkCmdEndRenderPass2KHR" => self.vkCmdEndRenderPass2KHR,
            "vkCmdNextSubpass2KHR" => self.vkCmdNextSubpass2KHR,
            "vkCreateRenderPass2KHR" => self.vkCreateRenderPass2KHR,
            "vkCreateDeferredOperationKHR" => self.vkCreateDeferredOperationKHR,
            "vkDeferredOperationJoinKHR" => self.vkDeferredOperationJoinKHR,
            "vkDestroyDeferredOperationKHR" => self.vkDestroyDeferredOperationKHR,
            "vkGetDeferredOperationMaxConcurrencyKHR" => self.vkGetDeferredOperationMaxConcurrencyKHR,
            "vkGetDeferredOperationResultKHR" => self.vkGetDeferredOperationResultKHR,
            "vkCreateDescriptorUpdateTemplateKHR" => self.vkCreateDescriptorUpdateTemplateKHR,
            "vkDestroyDescriptorUpdateTemplateKHR" => self.vkDestroyDescriptorUpdateTemplateKHR,
            "vkUpdateDescriptorSetWithTemplateKHR" => self.vkUpdateDescriptorSetWithTemplateKHR,
            "vkCmdDispatchBaseKHR" => self.vkCmdDispatchBaseKHR,
            "vkCmdSetDeviceMaskKHR" => self.vkCmdSetDeviceMaskKHR,
            "vkGetDeviceGroupPeerMemoryFeaturesKHR" => self.vkGetDeviceGroupPeerMemoryFeaturesKHR,
            "vkCreateSharedSwapchainsKHR" => self.vkCreateSharedSwapchainsKHR,
            "vkCmdDrawIndexedIndirectCountKHR" => self.vkCmdDrawIndexedIndirectCountKHR,
            "vkCmdDrawIndirectCountKHR" => self.vkCmdDrawIndirectCountKHR,
            "vkCmdBeginRenderingKHR" => self.vkCmdBeginRenderingKHR,
            "vkCmdEndRenderingKHR" => self.vkCmdEndRenderingKHR,
            "vkCmdSetRenderingAttachmentLocationsKHR" => self.vkCmdSetRenderingAttachmentLocationsKHR,
            "vkCmdSetRenderingInputAttachmentIndicesKHR" => self.vkCmdSetRenderingInputAttachmentIndicesKHR,
            "vkGetFenceFdKHR" => self.vkGetFenceFdKHR,
            "vkImportFenceFdKHR" => self.vkImportFenceFdKHR,
            "vkGetFenceWin32HandleKHR" => self.vkGetFenceWin32HandleKHR,
            "vkImportFenceWin32HandleKHR" => self.vkImportFenceWin32HandleKHR,
            "vkGetMemoryFdKHR" => self.vkGetMemoryFdKHR,
            "vkGetMemoryFdPropertiesKHR" => self.vkGetMemoryFdPropertiesKHR,
            "vkGetMemoryWin32HandleKHR" => self.vkGetMemoryWin32HandleKHR,
            "vkGetMemoryWin32HandlePropertiesKHR" => self.vkGetMemoryWin32HandlePropertiesKHR,
            "vkGetSemaphoreFdKHR" => self.vkGetSemaphoreFdKHR,
            "vkImportSemaphoreFdKHR" => self.vkImportSemaphoreFdKHR,
            "vkGetSemaphoreWin32HandleKHR" => self.vkGetSemaphoreWin32HandleKHR,
            "vkImportSemaphoreWin32HandleKHR" => self.vkImportSemaphoreWin32HandleKHR,
            "vkCmdSetFragmentShadingRateKHR" => self.vkCmdSetFragmentShadingRateKHR,
            "vkGetBufferMemoryRequirements2KHR" => self.vkGetBufferMemoryRequirements2KHR,
            "vkGetImageMemoryRequirements2KHR" => self.vkGetImageMemoryRequirements2KHR,
            "vkGetImageSparseMemoryRequirements2KHR" => self.vkGetImageSparseMemoryRequirements2KHR,
            "vkCmdSetLineStippleKHR" => self.vkCmdSetLineStippleKHR,
            "vkTrimCommandPoolKHR" => self.vkTrimCommandPoolKHR,
            "vkGetDescriptorSetLayoutSupportKHR" => self.vkGetDescriptorSetLayoutSupportKHR,
            "vkGetDeviceBufferMemoryRequirementsKHR" => self.vkGetDeviceBufferMemoryRequirementsKHR,
            "vkGetDeviceImageMemoryRequirementsKHR" => self.vkGetDeviceImageMemoryRequirementsKHR,
            "vkGetDeviceImageSparseMemoryRequirementsKHR" => self.vkGetDeviceImageSparseMemoryRequirementsKHR,
            "vkCmdBindIndexBuffer2KHR" => self.vkCmdBindIndexBuffer2KHR,
            "vkGetDeviceImageSubresourceLayoutKHR" => self.vkGetDeviceImageSubresourceLayoutKHR,
            "vkGetImageSubresourceLayout2KHR" => self.vkGetImageSubresourceLayout2KHR,
            "vkGetRenderingAreaGranularityKHR" => self.vkGetRenderingAreaGranularityKHR,
            "vkCmdBindDescriptorSets2KHR" => self.vkCmdBindDescriptorSets2KHR,
            "vkCmdPushConstants2KHR" => self.vkCmdPushConstants2KHR,
            "vkCmdPushDescriptorSet2KHR" => self.vkCmdPushDescriptorSet2KHR,
            "vkCmdPushDescriptorSetWithTemplate2KHR" => self.vkCmdPushDescriptorSetWithTemplate2KHR,
            "vkCmdBindDescriptorBufferEmbeddedSamplers2EXT" => self.vkCmdBindDescriptorBufferEmbeddedSamplers2EXT,
            "vkCmdSetDescriptorBufferOffsets2EXT" => self.vkCmdSetDescriptorBufferOffsets2EXT,
            "vkMapMemory2KHR" => self.vkMapMemory2KHR,
            "vkUnmapMemory2KHR" => self.vkUnmapMemory2KHR,
            "vkAcquireProfilingLockKHR" => self.vkAcquireProfilingLockKHR,
            "vkReleaseProfilingLockKHR" => self.vkReleaseProfilingLockKHR,
            "vkCreatePipelineBinariesKHR" => self.vkCreatePipelineBinariesKHR,
            "vkDestroyPipelineBinaryKHR" => self.vkDestroyPipelineBinaryKHR,
            "vkGetPipelineBinaryDataKHR" => self.vkGetPipelineBinaryDataKHR,
            "vkGetPipelineKeyKHR" => self.vkGetPipelineKeyKHR,
            "vkReleaseCapturedPipelineDataKHR" => self.vkReleaseCapturedPipelineDataKHR,
            "vkGetPipelineExecutableInternalRepresentationsKHR" => self.vkGetPipelineExecutableInternalRepresentationsKHR,
            "vkGetPipelineExecutablePropertiesKHR" => self.vkGetPipelineExecutablePropertiesKHR,
            "vkGetPipelineExecutableStatisticsKHR" => self.vkGetPipelineExecutableStatisticsKHR,
            "vkWaitForPresentKHR" => self.vkWaitForPresentKHR,
            "vkWaitForPresent2KHR" => self.vkWaitForPresent2KHR,
            "vkCmdPushDescriptorSetKHR" => self.vkCmdPushDescriptorSetKHR,
            "vkCmdTraceRaysIndirect2KHR" => self.vkCmdTraceRaysIndirect2KHR,
            "vkCmdSetRayTracingPipelineStackSizeKHR" => self.vkCmdSetRayTracingPipelineStackSizeKHR,
            "vkCmdTraceRaysIndirectKHR" => self.vkCmdTraceRaysIndirectKHR,
            "vkCmdTraceRaysKHR" => self.vkCmdTraceRaysKHR,
            "vkCreateRayTracingPipelinesKHR" => self.vkCreateRayTracingPipelinesKHR,
            "vkGetRayTracingCaptureReplayShaderGroupHandlesKHR" => self.vkGetRayTracingCaptureReplayShaderGroupHandlesKHR,
            "vkGetRayTracingShaderGroupHandlesKHR" => self.vkGetRayTracingShaderGroupHandlesKHR,
            "vkGetRayTracingShaderGroupStackSizeKHR" => self.vkGetRayTracingShaderGroupStackSizeKHR,
            "vkCreateSamplerYcbcrConversionKHR" => self.vkCreateSamplerYcbcrConversionKHR,
            "vkDestroySamplerYcbcrConversionKHR" => self.vkDestroySamplerYcbcrConversionKHR,
            "vkGetSwapchainStatusKHR" => self.vkGetSwapchainStatusKHR,
            "vkAcquireNextImageKHR" => self.vkAcquireNextImageKHR,
            "vkCreateSwapchainKHR" => self.vkCreateSwapchainKHR,
            "vkDestroySwapchainKHR" => self.vkDestroySwapchainKHR,
            "vkGetSwapchainImagesKHR" => self.vkGetSwapchainImagesKHR,
            "vkQueuePresentKHR" => self.vkQueuePresentKHR,
            "vkReleaseSwapchainImagesKHR" => self.vkReleaseSwapchainImagesKHR,
            "vkCmdPipelineBarrier2KHR" => self.vkCmdPipelineBarrier2KHR,
            "vkCmdResetEvent2KHR" => self.vkCmdResetEvent2KHR,
            "vkCmdSetEvent2KHR" => self.vkCmdSetEvent2KHR,
            "vkCmdWaitEvents2KHR" => self.vkCmdWaitEvents2KHR,
            "vkCmdWriteTimestamp2KHR" => self.vkCmdWriteTimestamp2KHR,
            "vkQueueSubmit2KHR" => self.vkQueueSubmit2KHR,
            "vkGetSemaphoreCounterValueKHR" => self.vkGetSemaphoreCounterValueKHR,
            "vkSignalSemaphoreKHR" => self.vkSignalSemaphoreKHR,
            "vkWaitSemaphoresKHR" => self.vkWaitSemaphoresKHR,
            "vkCmdDecodeVideoKHR" => self.vkCmdDecodeVideoKHR,
            "vkCmdEncodeVideoKHR" => self.vkCmdEncodeVideoKHR,
            "vkGetEncodedVideoSessionParametersKHR" => self.vkGetEncodedVideoSessionParametersKHR,
            "vkBindVideoSessionMemoryKHR" => self.vkBindVideoSessionMemoryKHR,
            "vkCmdBeginVideoCodingKHR" => self.vkCmdBeginVideoCodingKHR,
            "vkCmdControlVideoCodingKHR" => self.vkCmdControlVideoCodingKHR,
            "vkCmdEndVideoCodingKHR" => self.vkCmdEndVideoCodingKHR,
            "vkCreateVideoSessionKHR" => self.vkCreateVideoSessionKHR,
            "vkCreateVideoSessionParametersKHR" => self.vkCreateVideoSessionParametersKHR,
            "vkDestroyVideoSessionKHR" => self.vkDestroyVideoSessionKHR,
            "vkDestroyVideoSessionParametersKHR" => self.vkDestroyVideoSessionParametersKHR,
            "vkGetVideoSessionMemoryRequirementsKHR" => self.vkGetVideoSessionMemoryRequirementsKHR,
            "vkUpdateVideoSessionParametersKHR" => self.vkUpdateVideoSessionParametersKHR,
            "vkCmdCuLaunchKernelNVX" => self.vkCmdCuLaunchKernelNVX,
            "vkCreateCuFunctionNVX" => self.vkCreateCuFunctionNVX,
            "vkCreateCuModuleNVX" => self.vkCreateCuModuleNVX,
            "vkDestroyCuFunctionNVX" => self.vkDestroyCuFunctionNVX,
            "vkDestroyCuModuleNVX" => self.vkDestroyCuModuleNVX,
            "vkGetImageViewHandleNVX" => self.vkGetImageViewHandleNVX,
            "vkGetImageViewHandle64NVX" => self.vkGetImageViewHandle64NVX,
            "vkGetImageViewAddressNVX" => self.vkGetImageViewAddressNVX,
            "vkCmdSetViewportWScalingNV" => self.vkCmdSetViewportWScalingNV,
            "vkCmdBuildClusterAccelerationStructureIndirectNV" => self.vkCmdBuildClusterAccelerationStructureIndirectNV,
            "vkGetClusterAccelerationStructureBuildSizesNV" => self.vkGetClusterAccelerationStructureBuildSizesNV,
            "vkCmdConvertCooperativeVectorMatrixNV" => self.vkCmdConvertCooperativeVectorMatrixNV,
            "vkConvertCooperativeVectorMatrixNV" => self.vkConvertCooperativeVectorMatrixNV,
            "vkCmdCopyMemoryIndirectNV" => self.vkCmdCopyMemoryIndirectNV,
            "vkCmdCopyMemoryToImageIndirectNV" => self.vkCmdCopyMemoryToImageIndirectNV,
            "vkCmdCudaLaunchKernelNV" => self.vkCmdCudaLaunchKernelNV,
            "vkCreateCudaFunctionNV" => self.vkCreateCudaFunctionNV,
            "vkCreateCudaModuleNV" => self.vkCreateCudaModuleNV,
            "vkDestroyCudaFunctionNV" => self.vkDestroyCudaFunctionNV,
            "vkDestroyCudaModuleNV" => self.vkDestroyCudaModuleNV,
            "vkGetCudaModuleCacheNV" => self.vkGetCudaModuleCacheNV,
            "vkCmdSetCheckpointNV" => self.vkCmdSetCheckpointNV,
            "vkGetQueueCheckpointDataNV" => self.vkGetQueueCheckpointDataNV,
            "vkGetQueueCheckpointData2NV" => self.vkGetQueueCheckpointData2NV,
            "vkCmdBindPipelineShaderGroupNV" => self.vkCmdBindPipelineShaderGroupNV,
            "vkCmdExecuteGeneratedCommandsNV" => self.vkCmdExecuteGeneratedCommandsNV,
            "vkCmdPreprocessGeneratedCommandsNV" => self.vkCmdPreprocessGeneratedCommandsNV,
            "vkCreateIndirectCommandsLayoutNV" => self.vkCreateIndirectCommandsLayoutNV,
            "vkDestroyIndirectCommandsLayoutNV" => self.vkDestroyIndirectCommandsLayoutNV,
            "vkGetGeneratedCommandsMemoryRequirementsNV" => self.vkGetGeneratedCommandsMemoryRequirementsNV,
            "vkCmdUpdatePipelineIndirectBufferNV" => self.vkCmdUpdatePipelineIndirectBufferNV,
            "vkGetPipelineIndirectDeviceAddressNV" => self.vkGetPipelineIndirectDeviceAddressNV,
            "vkGetPipelineIndirectMemoryRequirementsNV" => self.vkGetPipelineIndirectMemoryRequirementsNV,
            "vkCreateExternalComputeQueueNV" => self.vkCreateExternalComputeQueueNV,
            "vkDestroyExternalComputeQueueNV" => self.vkDestroyExternalComputeQueueNV,
            "vkGetExternalComputeQueueDataNV" => self.vkGetExternalComputeQueueDataNV,
            "vkGetMemoryRemoteAddressNV" => self.vkGetMemoryRemoteAddressNV,
            "vkGetMemoryWin32HandleNV" => self.vkGetMemoryWin32HandleNV,
            "vkCmdSetFragmentShadingRateEnumNV" => self.vkCmdSetFragmentShadingRateEnumNV,
            "vkGetLatencyTimingsNV" => self.vkGetLatencyTimingsNV,
            "vkLatencySleepNV" => self.vkLatencySleepNV,
            "vkQueueNotifyOutOfBandNV" => self.vkQueueNotifyOutOfBandNV,
            "vkSetLatencyMarkerNV" => self.vkSetLatencyMarkerNV,
            "vkSetLatencySleepModeNV" => self.vkSetLatencySleepModeNV,
            "vkCmdDecompressMemoryIndirectCountNV" => self.vkCmdDecompressMemoryIndirectCountNV,
            "vkCmdDecompressMemoryNV" => self.vkCmdDecompressMemoryNV,
            "vkCmdDrawMeshTasksIndirectNV" => self.vkCmdDrawMeshTasksIndirectNV,
            "vkCmdDrawMeshTasksNV" => self.vkCmdDrawMeshTasksNV,
            "vkCmdDrawMeshTasksIndirectCountNV" => self.vkCmdDrawMeshTasksIndirectCountNV,
            "vkBindOpticalFlowSessionImageNV" => self.vkBindOpticalFlowSessionImageNV,
            "vkCmdOpticalFlowExecuteNV" => self.vkCmdOpticalFlowExecuteNV,
            "vkCreateOpticalFlowSessionNV" => self.vkCreateOpticalFlowSessionNV,
            "vkDestroyOpticalFlowSessionNV" => self.vkDestroyOpticalFlowSessionNV,
            "vkCmdBuildPartitionedAccelerationStructuresNV" => self.vkCmdBuildPartitionedAccelerationStructuresNV,
            "vkGetPartitionedAccelerationStructuresBuildSizesNV" => self.vkGetPartitionedAccelerationStructuresBuildSizesNV,
            "vkBindAccelerationStructureMemoryNV" => self.vkBindAccelerationStructureMemoryNV,
            "vkCmdBuildAccelerationStructureNV" => self.vkCmdBuildAccelerationStructureNV,
            "vkCmdCopyAccelerationStructureNV" => self.vkCmdCopyAccelerationStructureNV,
            "vkCmdTraceRaysNV" => self.vkCmdTraceRaysNV,
            "vkCmdWriteAccelerationStructuresPropertiesNV" => self.vkCmdWriteAccelerationStructuresPropertiesNV,
            "vkCompileDeferredNV" => self.vkCompileDeferredNV,
            "vkCreateAccelerationStructureNV" => self.vkCreateAccelerationStructureNV,
            "vkCreateRayTracingPipelinesNV" => self.vkCreateRayTracingPipelinesNV,
            "vkDestroyAccelerationStructureNV" => self.vkDestroyAccelerationStructureNV,
            "vkGetAccelerationStructureHandleNV" => self.vkGetAccelerationStructureHandleNV,
            "vkGetAccelerationStructureMemoryRequirementsNV" => self.vkGetAccelerationStructureMemoryRequirementsNV,
            "vkGetRayTracingShaderGroupHandlesNV" => self.vkGetRayTracingShaderGroupHandlesNV,
            "vkCmdSetExclusiveScissorEnableNV" => self.vkCmdSetExclusiveScissorEnableNV,
            "vkCmdSetExclusiveScissorNV" => self.vkCmdSetExclusiveScissorNV,
            "vkCmdBindShadingRateImageNV" => self.vkCmdBindShadingRateImageNV,
            "vkCmdSetCoarseSampleOrderNV" => self.vkCmdSetCoarseSampleOrderNV,
            "vkCmdSetViewportShadingRatePaletteNV" => self.vkCmdSetViewportShadingRatePaletteNV,
            "vkCmdBindTileMemoryQCOM" => self.vkCmdBindTileMemoryQCOM,
            "vkGetDynamicRenderingTilePropertiesQCOM" => self.vkGetDynamicRenderingTilePropertiesQCOM,
            "vkGetFramebufferTilePropertiesQCOM" => self.vkGetFramebufferTilePropertiesQCOM,
            "vkCmdBeginPerTileExecutionQCOM" => self.vkCmdBeginPerTileExecutionQCOM,
            "vkCmdDispatchTileQCOM" => self.vkCmdDispatchTileQCOM,
            "vkCmdEndPerTileExecutionQCOM" => self.vkCmdEndPerTileExecutionQCOM,
            "vkGetScreenBufferPropertiesQNX" => self.vkGetScreenBufferPropertiesQNX,
            "vkGetDescriptorSetHostMappingVALVE" => self.vkGetDescriptorSetHostMappingVALVE,
            "vkGetDescriptorSetLayoutHostMappingInfoVALVE" => self.vkGetDescriptorSetLayoutHostMappingInfoVALVE,
            "vkCmdSetDepthClampRangeEXT" => self.vkCmdSetDepthClampRangeEXT,
            "vkCmdBindVertexBuffers2EXT" => self.vkCmdBindVertexBuffers2EXT,
            "vkCmdSetCullModeEXT" => self.vkCmdSetCullModeEXT,
            "vkCmdSetDepthBoundsTestEnableEXT" => self.vkCmdSetDepthBoundsTestEnableEXT,
            "vkCmdSetDepthCompareOpEXT" => self.vkCmdSetDepthCompareOpEXT,
            "vkCmdSetDepthTestEnableEXT" => self.vkCmdSetDepthTestEnableEXT,
            "vkCmdSetDepthWriteEnableEXT" => self.vkCmdSetDepthWriteEnableEXT,
            "vkCmdSetFrontFaceEXT" => self.vkCmdSetFrontFaceEXT,
            "vkCmdSetPrimitiveTopologyEXT" => self.vkCmdSetPrimitiveTopologyEXT,
            "vkCmdSetScissorWithCountEXT" => self.vkCmdSetScissorWithCountEXT,
            "vkCmdSetStencilOpEXT" => self.vkCmdSetStencilOpEXT,
            "vkCmdSetStencilTestEnableEXT" => self.vkCmdSetStencilTestEnableEXT,
            "vkCmdSetViewportWithCountEXT" => self.vkCmdSetViewportWithCountEXT,
            "vkCmdSetDepthBiasEnableEXT" => self.vkCmdSetDepthBiasEnableEXT,
            "vkCmdSetLogicOpEXT" => self.vkCmdSetLogicOpEXT,
            "vkCmdSetPatchControlPointsEXT" => self.vkCmdSetPatchControlPointsEXT,
            "vkCmdSetPrimitiveRestartEnableEXT" => self.vkCmdSetPrimitiveRestartEnableEXT,
            "vkCmdSetRasterizerDiscardEnableEXT" => self.vkCmdSetRasterizerDiscardEnableEXT,
            "vkCmdSetAlphaToCoverageEnableEXT" => self.vkCmdSetAlphaToCoverageEnableEXT,
            "vkCmdSetAlphaToOneEnableEXT" => self.vkCmdSetAlphaToOneEnableEXT,
            "vkCmdSetColorBlendEnableEXT" => self.vkCmdSetColorBlendEnableEXT,
            "vkCmdSetColorBlendEquationEXT" => self.vkCmdSetColorBlendEquationEXT,
            "vkCmdSetColorWriteMaskEXT" => self.vkCmdSetColorWriteMaskEXT,
            "vkCmdSetDepthClampEnableEXT" => self.vkCmdSetDepthClampEnableEXT,
            "vkCmdSetLogicOpEnableEXT" => self.vkCmdSetLogicOpEnableEXT,
            "vkCmdSetPolygonModeEXT" => self.vkCmdSetPolygonModeEXT,
            "vkCmdSetRasterizationSamplesEXT" => self.vkCmdSetRasterizationSamplesEXT,
            "vkCmdSetSampleMaskEXT" => self.vkCmdSetSampleMaskEXT,
            "vkCmdSetTessellationDomainOriginEXT" => self.vkCmdSetTessellationDomainOriginEXT,
            "vkCmdSetRasterizationStreamEXT" => self.vkCmdSetRasterizationStreamEXT,
            "vkCmdSetConservativeRasterizationModeEXT" => self.vkCmdSetConservativeRasterizationModeEXT,
            "vkCmdSetExtraPrimitiveOverestimationSizeEXT" => self.vkCmdSetExtraPrimitiveOverestimationSizeEXT,
            "vkCmdSetDepthClipEnableEXT" => self.vkCmdSetDepthClipEnableEXT,
            "vkCmdSetSampleLocationsEnableEXT" => self.vkCmdSetSampleLocationsEnableEXT,
            "vkCmdSetColorBlendAdvancedEXT" => self.vkCmdSetColorBlendAdvancedEXT,
            "vkCmdSetProvokingVertexModeEXT" => self.vkCmdSetProvokingVertexModeEXT,
            "vkCmdSetLineRasterizationModeEXT" => self.vkCmdSetLineRasterizationModeEXT,
            "vkCmdSetLineStippleEnableEXT" => self.vkCmdSetLineStippleEnableEXT,
            "vkCmdSetDepthClipNegativeOneToOneEXT" => self.vkCmdSetDepthClipNegativeOneToOneEXT,
            "vkCmdSetViewportWScalingEnableNV" => self.vkCmdSetViewportWScalingEnableNV,
            "vkCmdSetViewportSwizzleNV" => self.vkCmdSetViewportSwizzleNV,
            "vkCmdSetCoverageToColorEnableNV" => self.vkCmdSetCoverageToColorEnableNV,
            "vkCmdSetCoverageToColorLocationNV" => self.vkCmdSetCoverageToColorLocationNV,
            "vkCmdSetCoverageModulationModeNV" => self.vkCmdSetCoverageModulationModeNV,
            "vkCmdSetCoverageModulationTableEnableNV" => self.vkCmdSetCoverageModulationTableEnableNV,
            "vkCmdSetCoverageModulationTableNV" => self.vkCmdSetCoverageModulationTableNV,
            "vkCmdSetShadingRateImageEnableNV" => self.vkCmdSetShadingRateImageEnableNV,
            "vkCmdSetRepresentativeFragmentTestEnableNV" => self.vkCmdSetRepresentativeFragmentTestEnableNV,
            "vkCmdSetCoverageReductionModeNV" => self.vkCmdSetCoverageReductionModeNV,
            "vkGetImageSubresourceLayout2EXT" => self.vkGetImageSubresourceLayout2EXT,
            "vkCmdSetVertexInputEXT" => self.vkCmdSetVertexInputEXT,
            "vkCmdPushDescriptorSetWithTemplateKHR" => self.vkCmdPushDescriptorSetWithTemplateKHR,
            "vkGetDeviceGroupPresentCapabilitiesKHR" => self.vkGetDeviceGroupPresentCapabilitiesKHR,
            "vkGetDeviceGroupSurfacePresentModesKHR" => self.vkGetDeviceGroupSurfacePresentModesKHR,
            "vkAcquireNextImage2KHR" => self.vkAcquireNextImage2KHR,
            _ => None,
        }
    }

    /// Store an entry point by name; returns false for unknown names.
    pub fn set(&mut self, name: &str, value: PfnVoidFunction) -> bool {
        match name {
            "vkAllocateCommandBuffers" => { self.vkAllocateCommandBuffers = value; true }
            "vkAllocateDescriptorSets" => { self.vkAllocateDescriptorSets = value; true }
            "vkAllocateMemory" => { self.vkAllocateMemory = value; true }
            "vkBeginCommandBuffer" => { self.vkBeginCommandBuffer = value; true }
            "vkBindBufferMemory" => { self.vkBindBufferMemory = value; true }
            "vkBindImageMemory" => { self.vkBindImageMemory = value; true }
            "vkCmdBeginQuery" => { self.vkCmdBeginQuery = value; true }
            "vkCmdBeginRenderPass" => { self.vkCmdBeginRenderPass = value; true }
            "vkCmdBindDescriptorSets" => { self.vkCmdBindDescriptorSets = value; true }
            "vkCmdBindIndexBuffer" => { self.vkCmdBindIndexBuffer = value; true }
            "vkCmdBindPipeline" => { self.vkCmdBindPipeline = value; true }
            "vkCmdBindVertexBuffers" => { self.vkCmdBindVertexBuffers = value; true }
            "vkCmdBlitImage" => { self.vkCmdBlitImage = value; true }
            "vkCmdClearAttachments" => { self.vkCmdClearAttachments = value; true }
            "vkCmdClearColorImage" => { self.vkCmdClearColorImage = value; true }
            "vkCmdClearDepthStencilImage" => { self.vkCmdClearDepthStencilImage = value; true }
            "vkCmdCopyBuffer" => { self.vkCmdCopyBuffer = value; true }
            "vkCmdCopyBufferToImage" => { self.vkCmdCopyBufferToImage = value; true }
            "vkCmdCopyImage" => { self.vkCmdCopyImage = value; true }
            "vkCmdCopyImageToBuffer" => { self.vkCmdCopyImageToBuffer = value; true }
            "vkCmdCopyQueryPoolResults" => { self.vkCmdCopyQueryPoolResults = value; true }
            "vkCmdDispatch" => { self.vkCmdDispatch = value; true }
            "vkCmdDispatchIndirect" => { self.vkCmdDispatchIndirect = value; true }
            "vkCmdDraw" => { self.vkCmdDraw = value; true }
            "vkCmdDrawIndexed" => { self.vkCmdDrawIndexed = value; true }
            "vkCmdDrawIndexedIndirect" => { self.vkCmdDrawIndexedIndirect = value; true }
            "vkCmdDrawIndirect" => { self.vkCmdDrawIndirect = value; true }
            "vkCmdEndQuery" => { self.vkCmdEndQuery = value; true }
            "vkCmdEndRenderPass" => { self.vkCmdEndRenderPass = value; true }
            "vkCmdExecuteCommands" => { self.vkCmdExecuteCommands = value; true }
            "vkCmdFillBuffer" => { self.vkCmdFillBuffer = value; true }
            "vkCmdNextSubpass" => { self.vkCmdNextSubpass = value; true }
            "vkCmdPipelineBarrier" => { self.vkCmdPipelineBarrier = value; true }
            "vkCmdPushConstants" => { self.vkCmdPushConstants = value; true }
            "vkCmdResetEvent" => { self.vkCmdResetEvent = value; true }
            "vkCmdResetQueryPool" => { self.vkCmdResetQueryPool = value; true }
            "vkCmdResolveImage" => { self.vkCmdResolveImage = value; true }
            "vkCmdSetBlendConstants" => { self.vkCmdSetBlendConstants = value; true }
            "vkCmdSetDepthBias" => { self.vkCmdSetDepthBias = value; true }
            "vkCmdSetDepthBounds" => { self.vkCmdSetDepthBounds = value; true }
            "vkCmdSetEvent" => { self.vkCmdSetEvent = value; true }
            "vkCmdSetLineWidth" => { self.vkCmdSetLineWidth = value; true }
            "vkCmdSetScissor" => { self.vkCmdSetScissor = value; true }
            "vkCmdSetStencilCompareMask" => { self.vkCmdSetStencilCompareMask = value; true }
            "vkCmdSetStencilReference" => { self.vkCmdSetStencilReference = value; true }
            "vkCmdSetStencilWriteMask" => { self.vkCmdSetStencilWriteMask = value; true }
            "vkCmdSetViewport" => { self.vkCmdSetViewport = value; true }
            "vkCmdUpdateBuffer" => { self.vkCmdUpdateBuffer = value; true }
            "vkCmdWaitEvents" => { self.vkCmdWaitEvents = value; true }
            "vkCmdWriteTimestamp" => { self.vkCmdWriteTimestamp = value; true }
            "vkCreateBuffer" => { self.vkCreateBuffer = value; true }
            "vkCreateBufferView" => { self.vkCreateBufferView = value; true }
            "vkCreateCommandPool" => { self.vkCreateCommandPool = value; true }
            "vkCreateComputePipelines" => { self.vkCreateComputePipelines = value; true }
            "vkCreateDescriptorPool" => { self.vkCreateDescriptorPool = value; true }
            "vkCreateDescriptorSetLayout" => { self.vkCreateDescriptorSetLayout = value; true }
            "vkCreateEvent" => { self.vkCreateEvent = value; true }
            "vkCreateFence" => { self.vkCreateFence = value; true }
            "vkCreateFramebuffer" => { self.vkCreateFramebuffer = value; true }
            "vkCreateGraphicsPipelines" => { self.vkCreateGraphicsPipelines = value; true }
            "vkCreateImage" => { self.vkCreateImage = value; true }
            "vkCreateImageView" => { self.vkCreateImageView = value; true }
            "vkCreatePipelineCache" => { self.vkCreatePipelineCache = value; true }
            "vkCreatePipelineLayout" => { self.vkCreatePipelineLayout = value; true }
            "vkCreateQueryPool" => { self.vkCreateQueryPool = value; true }
            "vkCreateRenderPass" => { self.vkCreateRenderPass = value; true }
            "vkCreateSampler" => { self.vkCreateSampler = value; true }
            "vkCreateSemaphore" => { self.vkCreateSemaphore = value; true }
            "vkCreateShaderModule" => { self.vkCreateShaderModule = value; true }
            "vkDestroyBuffer" => { self.vkDestroyBuffer = value; true }
            "vkDestroyBufferView" => { self.vkDestroyBufferView = value; true }
            "vkDestroyCommandPool" => { self.vkDestroyCommandPool = value; true }
            "vkDestroyDescriptorPool" => { self.vkDestroyDescriptorPool = value; true }
            "vkDestroyDescriptorSetLayout" => { self.vkDestroyDescriptorSetLayout = value; true }
            "vkDestroyDevice" => { self.vkDestroyDevice = value; true }
            "vkDestroyEvent" => { self.vkDestroyEvent = value; true }
            "vkDestroyFence" => { self.vkDestroyFence = value; true }
            "vkDestroyFramebuffer" => { self.vkDestroyFramebuffer = value; true }
            "vkDestroyImage" => { self.vkDestroyImage = value; true }
            "vkDestroyImageView" => { self.vkDestroyImageView = value; true }
            "vkDestroyPipeline" => { self.vkDestroyPipeline = value; true }
            "vkDestroyPipelineCache" => { self.vkDestroyPipelineCache = value; true }
            "vkDestroyPipelineLayout" => { self.vkDestroyPipelineLayout = value; true }
            "vkDestroyQueryPool" => { self.vkDestroyQueryPool = value; true }
            "vkDestroyRenderPass" => { self.vkDestroyRenderPass = value; true }
            "vkDestroySampler" => { self.vkDestroySampler = value; true }
            "vkDestroySemaphore" => { self.vkDestroySemaphore = value; true }
            "vkDestroyShaderModule" => { self.vkDestroyShaderModule = value; true }
            "vkDeviceWaitIdle" => { self.vkDeviceWaitIdle = value; true }
            "vkEndCommandBuffer" => { self.vkEndCommandBuffer = value; true }
            "vkFlushMappedMemoryRanges" => { self.vkFlushMappedMemoryRanges = value; true }
            "vkFreeCommandBuffers" => { self.vkFreeCommandBuffers = value; true }
            "vkFreeDescriptorSets" => { self.vkFreeDescriptorSets = value; true }
            "vkFreeMemory" => { self.vkFreeMemory = value; true }
            "vkGetBufferMemoryRequirements" => { self.vkGetBufferMemoryRequirements = value; true }
            "vkGetDeviceMemoryCommitment" => { self.vkGetDeviceMemoryCommitment = value; true }
            "vkGetDeviceQueue" => { self.vkGetDeviceQueue = value; true }
            "vkGetEventStatus" => { self.vkGetEventStatus = value; true }
            "vkGetFenceStatus" => { self.vkGetFenceStatus = value; true }
            "vkGetImageMemoryRequirements" => { self.vkGetImageMemoryRequirements = value; true }
            "vkGetImageSparseMemoryRequirements" => { self.vkGetImageSparseMemoryRequirements = value; true }
            "vkGetImageSubresourceLayout" => { self.vkGetImageSubresourceLayout = value; true }
            "vkGetPipelineCacheData" => { self.vkGetPipelineCacheData = value; true }
            "vkGetQueryPoolResults" => { self.vkGetQueryPoolResults = value; true }
            "vkGetRenderAreaGranularity" => { self.vkGetRenderAreaGranularity = value; true }
            "vkInvalidateMappedMemoryRanges" => { self.vkInvalidateMappedMemoryRanges = value; true }
            "vkMapMemory" => { self.vkMapMemory = value; true }
            "vkMergePipelineCaches" => { self.vkMergePipelineCaches = value; true }
            "vkQueueBindSparse" => { self.vkQueueBindSparse = value; true }
            "vkQueueSubmit" => { self.vkQueueSubmit = value; true }
            "vkQueueWaitIdle" => { self.vkQueueWaitIdle = value; true }
            "vkResetCommandBuffer" => { self.vkResetCommandBuffer = value; true }
            "vkResetCommandPool" => { self.vkResetCommandPool = value; true }
            "vkResetDescriptorPool" => { self.vkResetDescriptorPool = value; true }
            "vkResetEvent" => { self.vkResetEvent = value; true }
            "vkResetFences" => { self.vkResetFences = value; true }
            "vkSetEvent" => { self.vkSetEvent = value; true }
            "vkUnmapMemory" => { self.vkUnmapMemory = value; true }
            "vkUpdateDescriptorSets" => { self.vkUpdateDescriptorSets = value; true }
            "vkWaitForFences" => { self.vkWaitForFences = value; true }
            "vkBindBufferMemory2" => { self.vkBindBufferMemory2 = value; true }
            "vkBindImageMemory2" => { self.vkBindImageMemory2 = value; true }
            "vkCmdDispatchBase" => { self.vkCmdDispatchBase = value; true }
            "vkCmdSetDeviceMask" => { self.vkCmdSetDeviceMask = value; true }
            "vkCreateDescriptorUpdateTemplate" => { self.vkCreateDescriptorUpdateTemplate = value; true }
            "vkCreateSamplerYcbcrConversion" => { self.vkCreateSamplerYcbcrConversion = value; true }
            "vkDestroyDescriptorUpdateTemplate" => { self.vkDestroyDescriptorUpdateTemplate = value; true }
            "vkDestroySamplerYcbcrConversion" => { self.vkDestroySamplerYcbcrConversion = value; true }
            "vkGetBufferMemoryRequirements2" => { self.vkGetBufferMemoryRequirements2 = value; true }
            "vkGetDescriptorSetLayoutSupport" => { self.vkGetDescriptorSetLayoutSupport = value; true }
            "vkGetDeviceGroupPeerMemoryFeatures" => { self.vkGetDeviceGroupPeerMemoryFeatures = value; true }
            "vkGetDeviceQueue2" => { self.vkGetDeviceQueue2 = value; true }
            "vkGetImageMemoryRequirements2" => { self.vkGetImageMemoryRequirements2 = value; true }
            "vkGetImageSparseMemoryRequirements2" => { self.vkGetImageSparseMemoryRequirements2 = value; true }
            "vkTrimCommandPool" => { self.vkTrimCommandPool = value; true }
            "vkUpdateDescriptorSetWithTemplate" => { self.vkUpdateDescriptorSetWithTemplate = value; true }
            "vkCmdBeginRenderPass2" => { self.vkCmdBeginRenderPass2 = value; true }
            "vkCmdDrawIndexedIndirectCount" => { self.vkCmdDrawIndexedIndirectCount = value; true }
            "vkCmdDrawIndirectCount" => { self.vkCmdDrawIndirectCount = value; true }
            "vkCmdEndRenderPass2" => { self.vkCmdEndRenderPass2 = value; true }
            "vkCmdNextSubpass2" => { self.vkCmdNextSubpass2 = value; true }
            "vkCreateRenderPass2" => { self.vkCreateRenderPass2 = value; true }
            "vkGetBufferDeviceAddress" => { self.vkGetBufferDeviceAddress = value; true }
            "vkGetBufferOpaqueCaptureAddress" => { self.vkGetBufferOpaqueCaptureAddress = value; true }
            "vkGetDeviceMemoryOpaqueCaptureAddress" => { self.vkGetDeviceMemoryOpaqueCaptureAddress = value; true }
            "vkGetSemaphoreCounterValue" => { self.vkGetSemaphoreCounterValue = value; true }
            "vkResetQueryPool" => { self.vkResetQueryPool = value; true }
            "vkSignalSemaphore" => { self.vkSignalSemaphore = value; true }
            "vkWaitSemaphores" => { self.vkWaitSemaphores = value; true }
            "vkCmdBeginRendering" => { self.vkCmdBeginRendering = value; true }
            "vkCmdBindVertexBuffers2" => { self.vkCmdBindVertexBuffers2 = value; true }
            "vkCmdBlitImage2" => { self.vkCmdBlitImage2 = value; true }
            "vkCmdCopyBuffer2" => { self.vkCmdCopyBuffer2 = value; true }
            "vkCmdCopyBufferToImage2" => { self.vkCmdCopyBufferToImage2 = value; true }
            "vkCmdCopyImage2" => { self.vkCmdCopyImage2 = value; true }
            "vkCmdCopyImageToBuffer2" => { self.vkCmdCopyImageToBuffer2 = value; true }
            "vkCmdEndRendering" => { self.vkCmdEndRendering = value; true }
            "vkCmdPipelineBarrier2" => { self.vkCmdPipelineBarrier2 = value; true }
            "vkCmdResetEvent2" => { self.vkCmdResetEvent2 = value; true }
            "vkCmdResolveImage2" => { self.vkCmdResolveImage2 = value; true }
            "vkCmdSetCullMode" => { self.vkCmdSetCullMode = value; true }
            "vkCmdSetDepthBiasEnable" => { self.vkCmdSetDepthBiasEnable = value; true }
            "vkCmdSetDepthBoundsTestEnable" => { self.vkCmdSetDepthBoundsTestEnable = value; true }
            "vkCmdSetDepthCompareOp" => { self.vkCmdSetDepthCompareOp = value; true }
            "vkCmdSetDepthTestEnable" => { self.vkCmdSetDepthTestEnable = value; true }
            "vkCmdSetDepthWriteEnable" => { self.vkCmdSetDepthWriteEnable = value; true }
            "vkCmdSetEvent2" => { self.vkCmdSetEvent2 = value; true }
            "vkCmdSetFrontFace" => { self.vkCmdSetFrontFace = value; true }
            "vkCmdSetPrimitiveRestartEnable" => { self.vkCmdSetPrimitiveRestartEnable = value; true }
            "vkCmdSetPrimitiveTopology" => { self.vkCmdSetPrimitiveTopology = value; true }
            "vkCmdSetRasterizerDiscardEnable" => { self.vkCmdSetRasterizerDiscardEnable = value; true }
            "vkCmdSetScissorWithCount" => { self.vkCmdSetScissorWithCount = value; true }
            "vkCmdSetStencilOp" => { self.vkCmdSetStencilOp = value; true }
            "vkCmdSetStencilTestEnable" => { self.vkCmdSetStencilTestEnable = value; true }
            "vkCmdSetViewportWithCount" => { self.vkCmdSetViewportWithCount = value; true }
            "vkCmdWaitEvents2" => { self.vkCmdWaitEvents2 = value; true }
            "vkCmdWriteTimestamp2" => { self.vkCmdWriteTimestamp2 = value; true }
            "vkCreatePrivateDataSlot" => { self.vkCreatePrivateDataSlot = value; true }
            "vkDestroyPrivateDataSlot" => { self.vkDestroyPrivateDataSlot = value; true }
            "vkGetDeviceBufferMemoryRequirements" => { self.vkGetDeviceBufferMemoryRequirements = value; true }
            "vkGetDeviceImageMemoryRequirements" => { self.vkGetDeviceImageMemoryRequirements = value; true }
            "vkGetDeviceImageSparseMemoryRequirements" => { self.vkGetDeviceImageSparseMemoryRequirements = value; true }
            "vkGetPrivateData" => { self.vkGetPrivateData = value; true }
            "vkQueueSubmit2" => { self.vkQueueSubmit2 = value; true }
            "vkSetPrivateData" => { self.vkSetPrivateData = value; true }
            "vkCmdBindDescriptorSets2" => { self.vkCmdBindDescriptorSets2 = value; true }
            "vkCmdBindIndexBuffer2" => { self.vkCmdBindIndexBuffer2 = value; true }
            "vkCmdPushConstants2" => { self.vkCmdPushConstants2 = value; true }
            "vkCmdPushDescriptorSet" => { self.vkCmdPushDescriptorSet = value; true }
            "vkCmdPushDescriptorSet2" => { self.vkCmdPushDescriptorSet2 = value; true }
            "vkCmdPushDescriptorSetWithTemplate" => { self.vkCmdPushDescriptorSetWithTemplate = value; true }
            "vkCmdPushDescriptorSetWithTemplate2" => { self.vkCmdPushDescriptorSetWithTemplate2 = value; true }
            "vkCmdSetLineStipple" => { self.vkCmdSetLineStipple = value; true }
            "vkCmdSetRenderingAttachmentLocations" => { self.vkCmdSetRenderingAttachmentLocations = value; true }
            "vkCmdSetRenderingInputAttachmentIndices" => { self.vkCmdSetRenderingInputAttachmentIndices = value; true }
            "vkCopyImageToImage" => { self.vkCopyImageToImage = value; true }
            "vkCopyImageToMemory" => { self.vkCopyImageToMemory = value; true }
            "vkCopyMemoryToImage" => { self.vkCopyMemoryToImage = value; true }
            "vkGetDeviceImageSubresourceLayout" => { self.vkGetDeviceImageSubresourceLayout = value; true }
            "vkGetImageSubresourceLayout2" => { self.vkGetImageSubresourceLayout2 = value; true }
            "vkGetRenderingAreaGranularity" => { self.vkGetRenderingAreaGranularity = value; true }
            "vkMapMemory2" => { self.vkMapMemory2 = value; true }
            "vkTransitionImageLayout" => { self.vkTransitionImageLayout = value; true }
            "vkUnmapMemory2" => { self.vkUnmapMemory2 = value; true }
            "vkCmdDispatchGraphAMDX" => { self.vkCmdDispatchGraphAMDX = value; true }
            "vkCmdDispatchGraphIndirectAMDX" => { self.vkCmdDispatchGraphIndirectAMDX = value; true }
            "vkCmdDispatchGraphIndirectCountAMDX" => { self.vkCmdDispatchGraphIndirectCountAMDX = value; true }
            "vkCmdInitializeGraphScratchMemoryAMDX" => { self.vkCmdInitializeGraphScratchMemoryAMDX = value; true }
            "vkCreateExecutionGraphPipelinesAMDX" => { self.vkCreateExecutionGraphPipelinesAMDX = value; true }
            "vkGetExecutionGraphPipelineNodeIndexAMDX" => { self.vkGetExecutionGraphPipelineNodeIndexAMDX = value; true }
            "vkGetExecutionGraphPipelineScratchSizeAMDX" => { self.vkGetExecutionGraphPipelineScratchSizeAMDX = value; true }
            "vkAntiLagUpdateAMD" => { self.vkAntiLagUpdateAMD = value; true }
            "vkCmdWriteBufferMarkerAMD" => { self.vkCmdWriteBufferMarkerAMD = value; true }
            "vkCmdWriteBufferMarker2AMD" => { self.vkCmdWriteBufferMarker2AMD = value; true }
            "vkSetLocalDimmingAMD" => { self.vkSetLocalDimmingAMD = value; true }
            "vkCmdDrawIndexedIndirectCountAMD" => { self.vkCmdDrawIndexedIndirectCountAMD = value; true }
            "vkCmdDrawIndirectCountAMD" => { self.vkCmdDrawIndirectCountAMD = value; true }
            "vkGetShaderInfoAMD" => { self.vkGetShaderInfoAMD = value; true }
            "vkGetAndroidHardwareBufferPropertiesANDROID" => { self.vkGetAndroidHardwareBufferPropertiesANDROID = value; true }
            "vkGetMemoryAndroidHardwareBufferANDROID" => { self.vkGetMemoryAndroidHardwareBufferANDROID = value; true }
            "vkBindDataGraphPipelineSessionMemoryARM" => { self.vkBindDataGraphPipelineSessionMemoryARM = value; true }
            "vkCmdDispatchDataGraphARM" => { self.vkCmdDispatchDataGraphARM = value; true }
            "vkCreateDataGraphPipelineSessionARM" => { self.vkCreateDataGraphPipelineSessionARM = value; true }
            "vkCreateDataGraphPipelinesARM" => { self.vkCreateDataGraphPipelinesARM = value; true }
            "vkDestroyDataGraphPipelineSessionARM" => { self.vkDestroyDataGraphPipelineSessionARM = value; true }
            "vkGetDataGraphPipelineAvailablePropertiesARM" => { self.vkGetDataGraphPipelineAvailablePropertiesARM = value; true }
            "vkGetDataGraphPipelinePropertiesARM" => { self.vkGetDataGraphPipelinePropertiesARM = value; true }
            "vkGetDataGraphPipelineSessionBindPointRequirementsARM" => { self.vkGetDataGraphPipelineSessionBindPointRequirementsARM = value; true }
            "vkGetDataGraphPipelineSessionMemoryRequirementsARM" => { self.vkGetDataGraphPipelineSessionMemoryRequirementsARM = value; true }
            "vkBindTensorMemoryARM" => { self.vkBindTensorMemoryARM = value; true }
            "vkCmdCopyTensorARM" => { self.vkCmdCopyTensorARM = value; true }
            "vkCreateTensorARM" => { self.vkCreateTensorARM = value; true }
            "vkCreateTensorViewARM" => { self.vkCreateTensorViewARM = value; true }
            "vkDestroyTensorARM" => { self.vkDestroyTensorARM = value; true }
            "vkDestroyTensorViewARM" => { self.vkDestroyTensorViewARM = value; true }
            "vkGetDeviceTensorMemoryRequirementsARM" => { self.vkGetDeviceTensorMemoryRequirementsARM = value; true }
            "vkGetTensorMemoryRequirementsARM" => { self.vkGetTensorMemoryRequirementsARM = value; true }
            "vkGetTensorOpaqueCaptureDescriptorDataARM" => { self.vkGetTensorOpaqueCaptureDescriptorDataARM = value; true }
            "vkGetTensorViewOpaqueCaptureDescriptorDataARM" => { self.vkGetTensorViewOpaqueCaptureDescriptorDataARM = value; true }
            "vkCmdSetAttachmentFeedbackLoopEnableEXT" => { self.vkCmdSetAttachmentFeedbackLoopEnableEXT = value; true }
            "vkGetBufferDeviceAddressEXT" => { self.vkGetBufferDeviceAddressEXT = value; true }
            "vkGetCalibratedTimestampsEXT" => { self.vkGetCalibratedTimestampsEXT = value; true }
            "vkCmdSetColorWriteEnableEXT" => { self.vkCmdSetColorWriteEnableEXT = value; true }
            "vkCmdBeginConditionalRenderingEXT" => { self.vkCmdBeginConditionalRenderingEXT = value; true }
            "vkCmdEndConditionalRenderingEXT" => { self.vkCmdEndConditionalRenderingEXT = value; true }
            "vkCmdDebugMarkerBeginEXT" => { self.vkCmdDebugMarkerBeginEXT = value; true }
            "vkCmdDebugMarkerEndEXT" => { self.vkCmdDebugMarkerEndEXT = value; true }
            "vkCmdDebugMarkerInsertEXT" => { self.vkCmdDebugMarkerInsertEXT = value; true }
            "vkDebugMarkerSetObjectNameEXT" => { self.vkDebugMarkerSetObjectNameEXT = value; true }
            "vkDebugMarkerSetObjectTagEXT" => { self.vkDebugMarkerSetObjectTagEXT = value; true }
            "vkCmdSetDepthBias2EXT" => { self.vkCmdSetDepthBias2EXT = value; true }
            "vkCmdBindDescriptorBufferEmbeddedSamplersEXT" => { self.vkCmdBindDescriptorBufferEmbeddedSamplersEXT = value; true }
            "vkCmdBindDescriptorBuffersEXT" => { self.vkCmdBindDescriptorBuffersEXT = value; true }
            "vkCmdSetDescriptorBufferOffsetsEXT" => { self.vkCmdSetDescriptorBufferOffsetsEXT = value; true }
            "vkGetBufferOpaqueCaptureDescriptorDataEXT" => { self.vkGetBufferOpaqueCaptureDescriptorDataEXT = value; true }
            "vkGetDescriptorEXT" => { self.vkGetDescriptorEXT = value; true }
            "vkGetDescriptorSetLayoutBindingOffsetEXT" => { self.vkGetDescriptorSetLayoutBindingOffsetEXT = value; true }
            "vkGetDescriptorSetLayoutSizeEXT" => { self.vkGetDescriptorSetLayoutSizeEXT = value; true }
            "vkGetImageOpaqueCaptureDescriptorDataEXT" => { self.vkGetImageOpaqueCaptureDescriptorDataEXT = value; true }
            "vkGetImageViewOpaqueCaptureDescriptorDataEXT" => { self.vkGetImageViewOpaqueCaptureDescriptorDataEXT = value; true }
            "vkGetSamplerOpaqueCaptureDescriptorDataEXT" => { self.vkGetSamplerOpaqueCaptureDescriptorDataEXT = value; true }
            "vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT" => { self.vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT = value; true }
            "vkGetDeviceFaultInfoEXT" => { self.vkGetDeviceFaultInfoEXT = value; true }
            "vkCmdExecuteGeneratedCommandsEXT" => { self.vkCmdExecuteGeneratedCommandsEXT = value; true }
            "vkCmdPreprocessGeneratedCommandsEXT" => { self.vkCmdPreprocessGeneratedCommandsEXT = value; true }
            "vkCreateIndirectCommandsLayoutEXT" => { self.vkCreateIndirectCommandsLayoutEXT = value; true }
            "vkCreateIndirectExecutionSetEXT" => { self.vkCreateIndirectExecutionSetEXT = value; true }
            "vkDestroyIndirectCommandsLayoutEXT" => { self.vkDestroyIndirectCommandsLayoutEXT = value; true }
            "vkDestroyIndirectExecutionSetEXT" => { self.vkDestroyIndirectExecutionSetEXT = value; true }
            "vkGetGeneratedCommandsMemoryRequirementsEXT" => { self.vkGetGeneratedCommandsMemoryRequirementsEXT = value; true }
            "vkUpdateIndirectExecutionSetPipelineEXT" => { self.vkUpdateIndirectExecutionSetPipelineEXT = value; true }
            "vkUpdateIndirectExecutionSetShaderEXT" => { self.vkUpdateIndirectExecutionSetShaderEXT = value; true }
            "vkCmdSetDiscardRectangleEXT" => { self.vkCmdSetDiscardRectangleEXT = value; true }
            "vkCmdSetDiscardRectangleEnableEXT" => { self.vkCmdSetDiscardRectangleEnableEXT = value; true }
            "vkCmdSetDiscardRectangleModeEXT" => { self.vkCmdSetDiscardRectangleModeEXT = value; true }
            "vkDisplayPowerControlEXT" => { self.vkDisplayPowerControlEXT = value; true }
            "vkGetSwapchainCounterEXT" => { self.vkGetSwapchainCounterEXT = value; true }
            "vkRegisterDeviceEventEXT" => { self.vkRegisterDeviceEventEXT = value; true }
            "vkRegisterDisplayEventEXT" => { self.vkRegisterDisplayEventEXT = value; true }
            "vkGetMemoryHostPointerPropertiesEXT" => { self.vkGetMemoryHostPointerPropertiesEXT = value; true }
            "vkGetMemoryMetalHandleEXT" => { self.vkGetMemoryMetalHandleEXT = value; true }
            "vkGetMemoryMetalHandlePropertiesEXT" => { self.vkGetMemoryMetalHandlePropertiesEXT = value; true }
            "vkCmdEndRendering2EXT" => { self.vkCmdEndRendering2EXT = value; true }
            "vkAcquireFullScreenExclusiveModeEXT" => { self.vkAcquireFullScreenExclusiveModeEXT = value; true }
            "vkReleaseFullScreenExclusiveModeEXT" => { self.vkReleaseFullScreenExclusiveModeEXT = value; true }
            "vkGetDeviceGroupSurfacePresentModes2EXT" => { self.vkGetDeviceGroupSurfacePresentModes2EXT = value; true }
            "vkSetHdrMetadataEXT" => { self.vkSetHdrMetadataEXT = value; true }
            "vkCopyImageToImageEXT" => { self.vkCopyImageToImageEXT = value; true }
            "vkCopyImageToMemoryEXT" => { self.vkCopyImageToMemoryEXT = value; true }
            "vkCopyMemoryToImageEXT" => { self.vkCopyMemoryToImageEXT = value; true }
            "vkTransitionImageLayoutEXT" => { self.vkTransitionImageLayoutEXT = value; true }
            "vkResetQueryPoolEXT" => { self.vkResetQueryPoolEXT = value; true }
            "vkGetImageDrmFormatModifierPropertiesEXT" => { self.vkGetImageDrmFormatModifierPropertiesEXT = value; true }
            "vkCmdSetLineStippleEXT" => { self.vkCmdSetLineStippleEXT = value; true }
            "vkCmdDrawMeshTasksEXT" => { self.vkCmdDrawMeshTasksEXT = value; true }
            "vkCmdDrawMeshTasksIndirectEXT" => { self.vkCmdDrawMeshTasksIndirectEXT = value; true }
            "vkCmdDrawMeshTasksIndirectCountEXT" => { self.vkCmdDrawMeshTasksIndirectCountEXT = value; true }
            "vkExportMetalObjectsEXT" => { self.vkExportMetalObjectsEXT = value; true }
            "vkCmdDrawMultiEXT" => { self.vkCmdDrawMultiEXT = value; true }
            "vkCmdDrawMultiIndexedEXT" => { self.vkCmdDrawMultiIndexedEXT = value; true }
            "vkBuildMicromapsEXT" => { self.vkBuildMicromapsEXT = value; true }
            "vkCmdBuildMicromapsEXT" => { self.vkCmdBuildMicromapsEXT = value; true }
            "vkCmdCopyMemoryToMicromapEXT" => { self.vkCmdCopyMemoryToMicromapEXT = value; true }
            "vkCmdCopyMicromapEXT" => { self.vkCmdCopyMicromapEXT = value; true }
            "vkCmdCopyMicromapToMemoryEXT" => { self.vkCmdCopyMicromapToMemoryEXT = value; true }
            "vkCmdWriteMicromapsPropertiesEXT" => { self.vkCmdWriteMicromapsPropertiesEXT = value; true }
            "vkCopyMemoryToMicromapEXT" => { self.vkCopyMemoryToMicromapEXT = value; true }
            "vkCopyMicromapEXT" => { self.vkCopyMicromapEXT = value; true }
            "vkCopyMicromapToMemoryEXT" => { self.vkCopyMicromapToMemoryEXT = value; true }
            "vkCreateMicromapEXT" => { self.vkCreateMicromapEXT = value; true }
            "vkDestroyMicromapEXT" => { self.vkDestroyMicromapEXT = value; true }
            "vkGetDeviceMicromapCompatibilityEXT" => { self.vkGetDeviceMicromapCompatibilityEXT = value; true }
            "vkGetMicromapBuildSizesEXT" => { self.vkGetMicromapBuildSizesEXT = value; true }
            "vkWriteMicromapsPropertiesEXT" => { self.vkWriteMicromapsPropertiesEXT = value; true }
            "vkSetDeviceMemoryPriorityEXT" => { self.vkSetDeviceMemoryPriorityEXT = value; true }
            "vkGetPipelinePropertiesEXT" => { self.vkGetPipelinePropertiesEXT = value; true }
            "vkCreatePrivateDataSlotEXT" => { self.vkCreatePrivateDataSlotEXT = value; true }
            "vkDestroyPrivateDataSlotEXT" => { self.vkDestroyPrivateDataSlotEXT = value; true }
            "vkGetPrivateDataEXT" => { self.vkGetPrivateDataEXT = value; true }
            "vkSetPrivateDataEXT" => { self.vkSetPrivateDataEXT = value; true }
            "vkCmdSetSampleLocationsEXT" => { self.vkCmdSetSampleLocationsEXT = value; true }
            "vkGetShaderModuleCreateInfoIdentifierEXT" => { self.vkGetShaderModuleCreateInfoIdentifierEXT = value; true }
            "vkGetShaderModuleIdentifierEXT" => { self.vkGetShaderModuleIdentifierEXT = value; true }
            "vkCmdBindShadersEXT" => { self.vkCmdBindShadersEXT = value; true }
            "vkCreateShadersEXT" => { self.vkCreateShadersEXT = value; true }
            "vkDestroyShaderEXT" => { self.vkDestroyShaderEXT = value; true }
            "vkGetShaderBinaryDataEXT" => { self.vkGetShaderBinaryDataEXT = value; true }
            "vkReleaseSwapchainImagesEXT" => { self.vkReleaseSwapchainImagesEXT = value; true }
            "vkCmdBeginQueryIndexedEXT" => { self.vkCmdBeginQueryIndexedEXT = value; true }
            "vkCmdBeginTransformFeedbackEXT" => { self.vkCmdBeginTransformFeedbackEXT = value; true }
            "vkCmdBindTransformFeedbackBuffersEXT" => { self.vkCmdBindTransformFeedbackBuffersEXT = value; true }
            "vkCmdDrawIndirectByteCountEXT" => { self.vkCmdDrawIndirectByteCountEXT = value; true }
            "vkCmdEndQueryIndexedEXT" => { self.vkCmdEndQueryIndexedEXT = value; true }
            "vkCmdEndTransformFeedbackEXT" => { self.vkCmdEndTransformFeedbackEXT = value; true }
            "vkCreateValidationCacheEXT" => { self.vkCreateValidationCacheEXT = value; true }
            "vkDestroyValidationCacheEXT" => { self.vkDestroyValidationCacheEXT = value; true }
            "vkGetValidationCacheDataEXT" => { self.vkGetValidationCacheDataEXT = value; true }
            "vkMergeValidationCachesEXT" => { self.vkMergeValidationCachesEXT = value; true }
            "vkCreateBufferCollectionFUCHSIA" => { self.vkCreateBufferCollectionFUCHSIA = value; true }
            "vkDestroyBufferCollectionFUCHSIA" => { self.vkDestroyBufferCollectionFUCHSIA = value; true }
            "vkGetBufferCollectionPropertiesFUCHSIA" => { self.vkGetBufferCollectionPropertiesFUCHSIA = value; true }
            "vkSetBufferCollectionBufferConstraintsFUCHSIA" => { self.vkSetBufferCollectionBufferConstraintsFUCHSIA = value; true }
            "vkSetBufferCollectionImageConstraintsFUCHSIA" => { self.vkSetBufferCollectionImageConstraintsFUCHSIA = value; true }
            "vkGetMemoryZirconHandleFUCHSIA" => { self.vkGetMemoryZirconHandleFUCHSIA = value; true }
            "vkGetMemoryZirconHandlePropertiesFUCHSIA" => { self.vkGetMemoryZirconHandlePropertiesFUCHSIA = value; true }
            "vkGetSemaphoreZirconHandleFUCHSIA" => { self.vkGetSemaphoreZirconHandleFUCHSIA = value; true }
            "vkImportSemaphoreZirconHandleFUCHSIA" => { self.vkImportSemaphoreZirconHandleFUCHSIA = value; true }
            "vkGetPastPresentationTimingGOOGLE" => { self.vkGetPastPresentationTimingGOOGLE = value; true }
            "vkGetRefreshCycleDurationGOOGLE" => { self.vkGetRefreshCycleDurationGOOGLE = value; true }
            "vkCmdDrawClusterHUAWEI" => { self.vkCmdDrawClusterHUAWEI = value; true }
            "vkCmdDrawClusterIndirectHUAWEI" => { self.vkCmdDrawClusterIndirectHUAWEI = value; true }
            "vkCmdBindInvocationMaskHUAWEI" => { self.vkCmdBindInvocationMaskHUAWEI = value; true }
            "vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI" => { self.vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI = value; true }
            "vkCmdSubpassShadingHUAWEI" => { self.vkCmdSubpassShadingHUAWEI = value; true }
            "vkAcquirePerformanceConfigurationINTEL" => { self.vkAcquirePerformanceConfigurationINTEL = value; true }
            "vkCmdSetPerformanceMarkerINTEL" => { self.vkCmdSetPerformanceMarkerINTEL = value; true }
            "vkCmdSetPerformanceOverrideINTEL" => { self.vkCmdSetPerformanceOverrideINTEL = value; true }
            "vkCmdSetPerformanceStreamMarkerINTEL" => { self.vkCmdSetPerformanceStreamMarkerINTEL = value; true }
            "vkGetPerformanceParameterINTEL" => { self.vkGetPerformanceParameterINTEL = value; true }
            "vkInitializePerformanceApiINTEL" => { self.vkInitializePerformanceApiINTEL = value; true }
            "vkQueueSetPerformanceConfigurationINTEL" => { self.vkQueueSetPerformanceConfigurationINTEL = value; true }
            "vkReleasePerformanceConfigurationINTEL" => { self.vkReleasePerformanceConfigurationINTEL = value; true }
            "vkUninitializePerformanceApiINTEL" => { self.vkUninitializePerformanceApiINTEL = value; true }
            "vkBuildAccelerationStructuresKHR" => { self.vkBuildAccelerationStructuresKHR = value; true }
            "vkCmdBuildAccelerationStructuresIndirectKHR" => { self.vkCmdBuildAccelerationStructuresIndirectKHR = value; true }
            "vkCmdBuildAccelerationStructuresKHR" => { self.vkCmdBuildAccelerationStructuresKHR = value; true }
            "vkCmdCopyAccelerationStructureKHR" => { self.vkCmdCopyAccelerationStructureKHR = value; true }
            "vkCmdCopyAccelerationStructureToMemoryKHR" => { self.vkCmdCopyAccelerationStructureToMemoryKHR = value; true }
            "vkCmdCopyMemoryToAccelerationStructureKHR" => { self.vkCmdCopyMemoryToAccelerationStructureKHR = value; true }
            "vkCmdWriteAccelerationStructuresPropertiesKHR" => { self.vkCmdWriteAccelerationStructuresPropertiesKHR = value; true }
            "vkCopyAccelerationStructureKHR" => { self.vkCopyAccelerationStructureKHR = value; true }
            "vkCopyAccelerationStructureToMemoryKHR" => { self.vkCopyAccelerationStructureToMemoryKHR = value; true }
            "vkCopyMemoryToAccelerationStructureKHR" => { self.vkCopyMemoryToAccelerationStructureKHR = value; true }
            "vkCreateAccelerationStructureKHR" => { self.vkCreateAccelerationStructureKHR = value; true }
            "vkDestroyAccelerationStructureKHR" => { self.vkDestroyAccelerationStructureKHR = value; true }
            "vkGetAccelerationStructureBuildSizesKHR" => { self.vkGetAccelerationStructureBuildSizesKHR = value; true }
            "vkGetAccelerationStructureDeviceAddressKHR" => { self.vkGetAccelerationStructureDeviceAddressKHR = value; true }
            "vkGetDeviceAccelerationStructureCompatibilityKHR" => { self.vkGetDeviceAccelerationStructureCompatibilityKHR = value; true }
            "vkWriteAccelerationStructuresPropertiesKHR" => { self.vkWriteAccelerationStructuresPropertiesKHR = value; true }
            "vkBindBufferMemory2KHR" => { self.vkBindBufferMemory2KHR = value; true }
            "vkBindImageMemory2KHR" => { self.vkBindImageMemory2KHR = value; true }
            "vkGetBufferDeviceAddressKHR" => { self.vkGetBufferDeviceAddressKHR = value; true }
            "vkGetBufferOpaqueCaptureAddressKHR" => { self.vkGetBufferOpaqueCaptureAddressKHR = value; true }
            "vkGetDeviceMemoryOpaqueCaptureAddressKHR" => { self.vkGetDeviceMemoryOpaqueCaptureAddressKHR = value; true }
            "vkGetCalibratedTimestampsKHR" => { self.vkGetCalibratedTimestampsKHR = value; true }
            "vkCmdBlitImage2KHR" => { self.vkCmdBlitImage2KHR = value; true }
            "vkCmdCopyBuffer2KHR" => { self.vkCmdCopyBuffer2KHR = value; true }
            "vkCmdCopyBufferToImage2KHR" => { self.vkCmdCopyBufferToImage2KHR = value; true }
            "vkCmdCopyImage2KHR" => { self.vkCmdCopyImage2KHR = value; true }
            "vkCmdCopyImageToBuffer2KHR" => { self.vkCmdCopyImageToBuffer2KHR = value; true }
            "vkCmdResolveImage2KHR" => { self.vkCmdResolveImage2KHR = value; true }
            "vkCmdBeginRenderPass2KHR" => { self.vkCmdBeginRenderPass2KHR = value; true }
            "vkCmdEndRenderPass2KHR" => { self.vkCmdEndRenderPass2KHR = value; true }
            "vkCmdNextSubpass2KHR" => { self.vkCmdNextSubpass2KHR = value; true }
            "vkCreateRenderPass2KHR" => { self.vkCreateRenderPass2KHR = value; true }
            "vkCreateDeferredOperationKHR" => { self.vkCreateDeferredOperationKHR = value; true }
            "vkDeferredOperationJoinKHR" => { self.vkDeferredOperationJoinKHR = value; true }
            "vkDestroyDeferredOperationKHR" => { self.vkDestroyDeferredOperationKHR = value; true }
            "vkGetDeferredOperationMaxConcurrencyKHR" => { self.vkGetDeferredOperationMaxConcurrencyKHR = value; true }
            "vkGetDeferredOperationResultKHR" => { self.vkGetDeferredOperationResultKHR = value; true }
            "vkCreateDescriptorUpdateTemplateKHR" => { self.vkCreateDescriptorUpdateTemplateKHR = value; true }
            "vkDestroyDescriptorUpdateTemplateKHR" => { self.vkDestroyDescriptorUpdateTemplateKHR = value; true }
            "vkUpdateDescriptorSetWithTemplateKHR" => { self.vkUpdateDescriptorSetWithTemplateKHR = value; true }
            "vkCmdDispatchBaseKHR" => { self.vkCmdDispatchBaseKHR = value; true }
            "vkCmdSetDeviceMaskKHR" => { self.vkCmdSetDeviceMaskKHR = value; true }
            "vkGetDeviceGroupPeerMemoryFeaturesKHR" => { self.vkGetDeviceGroupPeerMemoryFeaturesKHR = value; true }
            "vkCreateSharedSwapchainsKHR" => { self.vkCreateSharedSwapchainsKHR = value; true }
            "vkCmdDrawIndexedIndirectCountKHR" => { self.vkCmdDrawIndexedIndirectCountKHR = value; true }
            "vkCmdDrawIndirectCountKHR" => { self.vkCmdDrawIndirectCountKHR = value; true }
            "vkCmdBeginRenderingKHR" => { self.vkCmdBeginRenderingKHR = value; true }
            "vkCmdEndRenderingKHR" => { self.vkCmdEndRenderingKHR = value; true }
            "vkCmdSetRenderingAttachmentLocationsKHR" => { self.vkCmdSetRenderingAttachmentLocationsKHR = value; true }
            "vkCmdSetRenderingInputAttachmentIndicesKHR" => { self.vkCmdSetRenderingInputAttachmentIndicesKHR = value; true }
            "vkGetFenceFdKHR" => { self.vkGetFenceFdKHR = value; true }
            "vkImportFenceFdKHR" => { self.vkImportFenceFdKHR = value; true }
            "vkGetFenceWin32HandleKHR" => { self.vkGetFenceWin32HandleKHR = value; true }
            "vkImportFenceWin32HandleKHR" => { self.vkImportFenceWin32HandleKHR = value; true }
            "vkGetMemoryFdKHR" => { self.vkGetMemoryFdKHR = value; true }
            "vkGetMemoryFdPropertiesKHR" => { self.vkGetMemoryFdPropertiesKHR = value; true }
            "vkGetMemoryWin32HandleKHR" => { self.vkGetMemoryWin32HandleKHR = value; true }
            "vkGetMemoryWin32HandlePropertiesKHR" => { self.vkGetMemoryWin32HandlePropertiesKHR = value; true }
            "vkGetSemaphoreFdKHR" => { self.vkGetSemaphoreFdKHR = value; true }
            "vkImportSemaphoreFdKHR" => { self.vkImportSemaphoreFdKHR = value; true }
            "vkGetSemaphoreWin32HandleKHR" => { self.vkGetSemaphoreWin32HandleKHR = value; true }
            "vkImportSemaphoreWin32HandleKHR" => { self.vkImportSemaphoreWin32HandleKHR = value; true }
            "vkCmdSetFragmentShadingRateKHR" => { self.vkCmdSetFragmentShadingRateKHR = value; true }
            "vkGetBufferMemoryRequirements2KHR" => { self.vkGetBufferMemoryRequirements2KHR = value; true }
            "vkGetImageMemoryRequirements2KHR" => { self.vkGetImageMemoryRequirements2KHR = value; true }
            "vkGetImageSparseMemoryRequirements2KHR" => { self.vkGetImageSparseMemoryRequirements2KHR = value; true }
            "vkCmdSetLineStippleKHR" => { self.vkCmdSetLineStippleKHR = value; true }
            "vkTrimCommandPoolKHR" => { self.vkTrimCommandPoolKHR = value; true }
            "vkGetDescriptorSetLayoutSupportKHR" => { self.vkGetDescriptorSetLayoutSupportKHR = value; true }
            "vkGetDeviceBufferMemoryRequirementsKHR" => { self.vkGetDeviceBufferMemoryRequirementsKHR = value; true }
            "vkGetDeviceImageMemoryRequirementsKHR" => { self.vkGetDeviceImageMemoryRequirementsKHR = value; true }
            "vkGetDeviceImageSparseMemoryRequirementsKHR" => { self.vkGetDeviceImageSparseMemoryRequirementsKHR = value; true }
            "vkCmdBindIndexBuffer2KHR" => { self.vkCmdBindIndexBuffer2KHR = value; true }
            "vkGetDeviceImageSubresourceLayoutKHR" => { self.vkGetDeviceImageSubresourceLayoutKHR = value; true }
            "vkGetImageSubresourceLayout2KHR" => { self.vkGetImageSubresourceLayout2KHR = value; true }
            "vkGetRenderingAreaGranularityKHR" => { self.vkGetRenderingAreaGranularityKHR = value; true }
            "vkCmdBindDescriptorSets2KHR" => { self.vkCmdBindDescriptorSets2KHR = value; true }
            "vkCmdPushConstants2KHR" => { self.vkCmdPushConstants2KHR = value; true }
            "vkCmdPushDescriptorSet2KHR" => { self.vkCmdPushDescriptorSet2KHR = value; true }
            "vkCmdPushDescriptorSetWithTemplate2KHR" => { self.vkCmdPushDescriptorSetWithTemplate2KHR = value; true }
            "vkCmdBindDescriptorBufferEmbeddedSamplers2EXT" => { self.vkCmdBindDescriptorBufferEmbeddedSamplers2EXT = value; true }
            "vkCmdSetDescriptorBufferOffsets2EXT" => { self.vkCmdSetDescriptorBufferOffsets2EXT = value; true }
            "vkMapMemory2KHR" => { self.vkMapMemory2KHR = value; true }
            "vkUnmapMemory2KHR" => { self.vkUnmapMemory2KHR = value; true }
            "vkAcquireProfilingLockKHR" => { self.vkAcquireProfilingLockKHR = value; true }
            "vkReleaseProfilingLockKHR" => { self.vkReleaseProfilingLockKHR = value; true }
            "vkCreatePipelineBinariesKHR" => { self.vkCreatePipelineBinariesKHR = value; true }
            "vkDestroyPipelineBinaryKHR" => { self.vkDestroyPipelineBinaryKHR = value; true }
            "vkGetPipelineBinaryDataKHR" => { self.vkGetPipelineBinaryDataKHR = value; true }
            "vkGetPipelineKeyKHR" => { self.vkGetPipelineKeyKHR = value; true }
            "vkReleaseCapturedPipelineDataKHR" => { self.vkReleaseCapturedPipelineDataKHR = value; true }
            "vkGetPipelineExecutableInternalRepresentationsKHR" => { self.vkGetPipelineExecutableInternalRepresentationsKHR = value; true }
            "vkGetPipelineExecutablePropertiesKHR" => { self.vkGetPipelineExecutablePropertiesKHR = value; true }
            "vkGetPipelineExecutableStatisticsKHR" => { self.vkGetPipelineExecutableStatisticsKHR = value; true }
            "vkWaitForPresentKHR" => { self.vkWaitForPresentKHR = value; true }
            "vkWaitForPresent2KHR" => { self.vkWaitForPresent2KHR = value; true }
            "vkCmdPushDescriptorSetKHR" => { self.vkCmdPushDescriptorSetKHR = value; true }
            "vkCmdTraceRaysIndirect2KHR" => { self.vkCmdTraceRaysIndirect2KHR = value; true }
            "vkCmdSetRayTracingPipelineStackSizeKHR" => { self.vkCmdSetRayTracingPipelineStackSizeKHR = value; true }
            "vkCmdTraceRaysIndirectKHR" => { self.vkCmdTraceRaysIndirectKHR = value; true }
            "vkCmdTraceRaysKHR" => { self.vkCmdTraceRaysKHR = value; true }
            "vkCreateRayTracingPipelinesKHR" => { self.vkCreateRayTracingPipelinesKHR = value; true }
            "vkGetRayTracingCaptureReplayShaderGroupHandlesKHR" => { self.vkGetRayTracingCaptureReplayShaderGroupHandlesKHR = value; true }
            "vkGetRayTracingShaderGroupHandlesKHR" => { self.vkGetRayTracingShaderGroupHandlesKHR = value; true }
            "vkGetRayTracingShaderGroupStackSizeKHR" => { self.vkGetRayTracingShaderGroupStackSizeKHR = value; true }
            "vkCreateSamplerYcbcrConversionKHR" => { self.vkCreateSamplerYcbcrConversionKHR = value; true }
            "vkDestroySamplerYcbcrConversionKHR" => { self.vkDestroySamplerYcbcrConversionKHR = value; true }
            "vkGetSwapchainStatusKHR" => { self.vkGetSwapchainStatusKHR = value; true }
            "vkAcquireNextImageKHR" => { self.vkAcquireNextImageKHR = value; true }
            "vkCreateSwapchainKHR" => { self.vkCreateSwapchainKHR = value; true }
            "vkDestroySwapchainKHR" => { self.vkDestroySwapchainKHR = value; true }
            "vkGetSwapchainImagesKHR" => { self.vkGetSwapchainImagesKHR = value; true }
            "vkQueuePresentKHR" => { self.vkQueuePresentKHR = value; true }
            "vkReleaseSwapchainImagesKHR" => { self.vkReleaseSwapchainImagesKHR = value; true }
            "vkCmdPipelineBarrier2KHR" => { self.vkCmdPipelineBarrier2KHR = value; true }
            "vkCmdResetEvent2KHR" => { self.vkCmdResetEvent2KHR = value; true }
            "vkCmdSetEvent2KHR" => { self.vkCmdSetEvent2KHR = value; true }
            "vkCmdWaitEvents2KHR" => { self.vkCmdWaitEvents2KHR = value; true }
            "vkCmdWriteTimestamp2KHR" => { self.vkCmdWriteTimestamp2KHR = value; true }
            "vkQueueSubmit2KHR" => { self.vkQueueSubmit2KHR = value; true }
            "vkGetSemaphoreCounterValueKHR" => { self.vkGetSemaphoreCounterValueKHR = value; true }
            "vkSignalSemaphoreKHR" => { self.vkSignalSemaphoreKHR = value; true }
            "vkWaitSemaphoresKHR" => { self.vkWaitSemaphoresKHR = value; true }
            "vkCmdDecodeVideoKHR" => { self.vkCmdDecodeVideoKHR = value; true }
            "vkCmdEncodeVideoKHR" => { self.vkCmdEncodeVideoKHR = value; true }
            "vkGetEncodedVideoSessionParametersKHR" => { self.vkGetEncodedVideoSessionParametersKHR = value; true }
            "vkBindVideoSessionMemoryKHR" => { self.vkBindVideoSessionMemoryKHR = value; true }
            "vkCmdBeginVideoCodingKHR" => { self.vkCmdBeginVideoCodingKHR = value; true }
            "vkCmdControlVideoCodingKHR" => { self.vkCmdControlVideoCodingKHR = value; true }
            "vkCmdEndVideoCodingKHR" => { self.vkCmdEndVideoCodingKHR = value; true }
            "vkCreateVideoSessionKHR" => { self.vkCreateVideoSessionKHR = value; true }
            "vkCreateVideoSessionParametersKHR" => { self.vkCreateVideoSessionParametersKHR = value; true }
            "vkDestroyVideoSessionKHR" => { self.vkDestroyVideoSessionKHR = value; true }
            "vkDestroyVideoSessionParametersKHR" => { self.vkDestroyVideoSessionParametersKHR = value; true }
            "vkGetVideoSessionMemoryRequirementsKHR" => { self.vkGetVideoSessionMemoryRequirementsKHR = value; true }
            "vkUpdateVideoSessionParametersKHR" => { self.vkUpdateVideoSessionParametersKHR = value; true }
            "vkCmdCuLaunchKernelNVX" => { self.vkCmdCuLaunchKernelNVX = value; true }
            "vkCreateCuFunctionNVX" => { self.vkCreateCuFunctionNVX = value; true }
            "vkCreateCuModuleNVX" => { self.vkCreateCuModuleNVX = value; true }
            "vkDestroyCuFunctionNVX" => { self.vkDestroyCuFunctionNVX = value; true }
            "vkDestroyCuModuleNVX" => { self.vkDestroyCuModuleNVX = value; true }
            "vkGetImageViewHandleNVX" => { self.vkGetImageViewHandleNVX = value; true }
            "vkGetImageViewHandle64NVX" => { self.vkGetImageViewHandle64NVX = value; true }
            "vkGetImageViewAddressNVX" => { self.vkGetImageViewAddressNVX = value; true }
            "vkCmdSetViewportWScalingNV" => { self.vkCmdSetViewportWScalingNV = value; true }
            "vkCmdBuildClusterAccelerationStructureIndirectNV" => { self.vkCmdBuildClusterAccelerationStructureIndirectNV = value; true }
            "vkGetClusterAccelerationStructureBuildSizesNV" => { self.vkGetClusterAccelerationStructureBuildSizesNV = value; true }
            "vkCmdConvertCooperativeVectorMatrixNV" => { self.vkCmdConvertCooperativeVectorMatrixNV = value; true }
            "vkConvertCooperativeVectorMatrixNV" => { self.vkConvertCooperativeVectorMatrixNV = value; true }
            "vkCmdCopyMemoryIndirectNV" => { self.vkCmdCopyMemoryIndirectNV = value; true }
            "vkCmdCopyMemoryToImageIndirectNV" => { self.vkCmdCopyMemoryToImageIndirectNV = value; true }
            "vkCmdCudaLaunchKernelNV" => { self.vkCmdCudaLaunchKernelNV = value; true }
            "vkCreateCudaFunctionNV" => { self.vkCreateCudaFunctionNV = value; true }
            "vkCreateCudaModuleNV" => { self.vkCreateCudaModuleNV = value; true }
            "vkDestroyCudaFunctionNV" => { self.vkDestroyCudaFunctionNV = value; true }
            "vkDestroyCudaModuleNV" => { self.vkDestroyCudaModuleNV = value; true }
            "vkGetCudaModuleCacheNV" => { self.vkGetCudaModuleCacheNV = value; true }
            "vkCmdSetCheckpointNV" => { self.vkCmdSetCheckpointNV = value; true }
            "vkGetQueueCheckpointDataNV" => { self.vkGetQueueCheckpointDataNV = value; true }
            "vkGetQueueCheckpointData2NV" => { self.vkGetQueueCheckpointData2NV = value; true }
            "vkCmdBindPipelineShaderGroupNV" => { self.vkCmdBindPipelineShaderGroupNV = value; true }
            "vkCmdExecuteGeneratedCommandsNV" => { self.vkCmdExecuteGeneratedCommandsNV = value; true }
            "vkCmdPreprocessGeneratedCommandsNV" => { self.vkCmdPreprocessGeneratedCommandsNV = value; true }
            "vkCreateIndirectCommandsLayoutNV" => { self.vkCreateIndirectCommandsLayoutNV = value; true }
            "vkDestroyIndirectCommandsLayoutNV" => { self.vkDestroyIndirectCommandsLayoutNV = value; true }
            "vkGetGeneratedCommandsMemoryRequirementsNV" => { self.vkGetGeneratedCommandsMemoryRequirementsNV = value; true }
            "vkCmdUpdatePipelineIndirectBufferNV" => { self.vkCmdUpdatePipelineIndirectBufferNV = value; true }
            "vkGetPipelineIndirectDeviceAddressNV" => { self.vkGetPipelineIndirectDeviceAddressNV = value; true }
            "vkGetPipelineIndirectMemoryRequirementsNV" => { self.vkGetPipelineIndirectMemoryRequirementsNV = value; true }
            "vkCreateExternalComputeQueueNV" => { self.vkCreateExternalComputeQueueNV = value; true }
            "vkDestroyExternalComputeQueueNV" => { self.vkDestroyExternalComputeQueueNV = value; true }
            "vkGetExternalComputeQueueDataNV" => { self.vkGetExternalComputeQueueDataNV = value; true }
            "vkGetMemoryRemoteAddressNV" => { self.vkGetMemoryRemoteAddressNV = value; true }
            "vkGetMemoryWin32HandleNV" => { self.vkGetMemoryWin32HandleNV = value; true }
            "vkCmdSetFragmentShadingRateEnumNV" => { self.vkCmdSetFragmentShadingRateEnumNV = value; true }
            "vkGetLatencyTimingsNV" => { self.vkGetLatencyTimingsNV = value; true }
            "vkLatencySleepNV" => { self.vkLatencySleepNV = value; true }
            "vkQueueNotifyOutOfBandNV" => { self.vkQueueNotifyOutOfBandNV = value; true }
            "vkSetLatencyMarkerNV" => { self.vkSetLatencyMarkerNV = value; true }
            "vkSetLatencySleepModeNV" => { self.vkSetLatencySleepModeNV = value; true }
            "vkCmdDecompressMemoryIndirectCountNV" => { self.vkCmdDecompressMemoryIndirectCountNV = value; true }
            "vkCmdDecompressMemoryNV" => { self.vkCmdDecompressMemoryNV = value; true }
            "vkCmdDrawMeshTasksIndirectNV" => { self.vkCmdDrawMeshTasksIndirectNV = value; true }
            "vkCmdDrawMeshTasksNV" => { self.vkCmdDrawMeshTasksNV = value; true }
            "vkCmdDrawMeshTasksIndirectCountNV" => { self.vkCmdDrawMeshTasksIndirectCountNV = value; true }
            "vkBindOpticalFlowSessionImageNV" => { self.vkBindOpticalFlowSessionImageNV = value; true }
            "vkCmdOpticalFlowExecuteNV" => { self.vkCmdOpticalFlowExecuteNV = value; true }
            "vkCreateOpticalFlowSessionNV" => { self.vkCreateOpticalFlowSessionNV = value; true }
            "vkDestroyOpticalFlowSessionNV" => { self.vkDestroyOpticalFlowSessionNV = value; true }
            "vkCmdBuildPartitionedAccelerationStructuresNV" => { self.vkCmdBuildPartitionedAccelerationStructuresNV = value; true }
            "vkGetPartitionedAccelerationStructuresBuildSizesNV" => { self.vkGetPartitionedAccelerationStructuresBuildSizesNV = value; true }
            "vkBindAccelerationStructureMemoryNV" => { self.vkBindAccelerationStructureMemoryNV = value; true }
            "vkCmdBuildAccelerationStructureNV" => { self.vkCmdBuildAccelerationStructureNV = value; true }
            "vkCmdCopyAccelerationStructureNV" => { self.vkCmdCopyAccelerationStructureNV = value; true }
            "vkCmdTraceRaysNV" => { self.vkCmdTraceRaysNV = value; true }
            "vkCmdWriteAccelerationStructuresPropertiesNV" => { self.vkCmdWriteAccelerationStructuresPropertiesNV = value; true }
            "vkCompileDeferredNV" => { self.vkCompileDeferredNV = value; true }
            "vkCreateAccelerationStructureNV" => { self.vkCreateAccelerationStructureNV = value; true }
            "vkCreateRayTracingPipelinesNV" => { self.vkCreateRayTracingPipelinesNV = value; true }
            "vkDestroyAccelerationStructureNV" => { self.vkDestroyAccelerationStructureNV = value; true }
            "vkGetAccelerationStructureHandleNV" => { self.vkGetAccelerationStructureHandleNV = value; true }
            "vkGetAccelerationStructureMemoryRequirementsNV" => { self.vkGetAccelerationStructureMemoryRequirementsNV = value; true }
            "vkGetRayTracingShaderGroupHandlesNV" => { self.vkGetRayTracingShaderGroupHandlesNV = value; true }
            "vkCmdSetExclusiveScissorEnableNV" => { self.vkCmdSetExclusiveScissorEnableNV = value; true }
            "vkCmdSetExclusiveScissorNV" => { self.vkCmdSetExclusiveScissorNV = value; true }
            "vkCmdBindShadingRateImageNV" => { self.vkCmdBindShadingRateImageNV = value; true }
            "vkCmdSetCoarseSampleOrderNV" => { self.vkCmdSetCoarseSampleOrderNV = value; true }
            "vkCmdSetViewportShadingRatePaletteNV" => { self.vkCmdSetViewportShadingRatePaletteNV = value; true }
            "vkCmdBindTileMemoryQCOM" => { self.vkCmdBindTileMemoryQCOM = value; true }
            "vkGetDynamicRenderingTilePropertiesQCOM" => { self.vkGetDynamicRenderingTilePropertiesQCOM = value; true }
            "vkGetFramebufferTilePropertiesQCOM" => { self.vkGetFramebufferTilePropertiesQCOM = value; true }
            "vkCmdBeginPerTileExecutionQCOM" => { self.vkCmdBeginPerTileExecutionQCOM = value; true }
            "vkCmdDispatchTileQCOM" => { self.vkCmdDispatchTileQCOM = value; true }
            "vkCmdEndPerTileExecutionQCOM" => { self.vkCmdEndPerTileExecutionQCOM = value; true }
            "vkGetScreenBufferPropertiesQNX" => { self.vkGetScreenBufferPropertiesQNX = value; true }
            "vkGetDescriptorSetHostMappingVALVE" => { self.vkGetDescriptorSetHostMappingVALVE = value; true }
            "vkGetDescriptorSetLayoutHostMappingInfoVALVE" => { self.vkGetDescriptorSetLayoutHostMappingInfoVALVE = value; true }
            "vkCmdSetDepthClampRangeEXT" => { self.vkCmdSetDepthClampRangeEXT = value; true }
            "vkCmdBindVertexBuffers2EXT" => { self.vkCmdBindVertexBuffers2EXT = value; true }
            "vkCmdSetCullModeEXT" => { self.vkCmdSetCullModeEXT = value; true }
            "vkCmdSetDepthBoundsTestEnableEXT" => { self.vkCmdSetDepthBoundsTestEnableEXT = value; true }
            "vkCmdSetDepthCompareOpEXT" => { self.vkCmdSetDepthCompareOpEXT = value; true }
            "vkCmdSetDepthTestEnableEXT" => { self.vkCmdSetDepthTestEnableEXT = value; true }
            "vkCmdSetDepthWriteEnableEXT" => { self.vkCmdSetDepthWriteEnableEXT = value; true }
            "vkCmdSetFrontFaceEXT" => { self.vkCmdSetFrontFaceEXT = value; true }
            "vkCmdSetPrimitiveTopologyEXT" => { self.vkCmdSetPrimitiveTopologyEXT = value; true }
            "vkCmdSetScissorWithCountEXT" => { self.vkCmdSetScissorWithCountEXT = value; true }
            "vkCmdSetStencilOpEXT" => { self.vkCmdSetStencilOpEXT = value; true }
            "vkCmdSetStencilTestEnableEXT" => { self.vkCmdSetStencilTestEnableEXT = value; true }
            "vkCmdSetViewportWithCountEXT" => { self.vkCmdSetViewportWithCountEXT = value; true }
            "vkCmdSetDepthBiasEnableEXT" => { self.vkCmdSetDepthBiasEnableEXT = value; true }
            "vkCmdSetLogicOpEXT" => { self.vkCmdSetLogicOpEXT = value; true }
            "vkCmdSetPatchControlPointsEXT" => { self.vkCmdSetPatchControlPointsEXT = value; true }
            "vkCmdSetPrimitiveRestartEnableEXT" => { self.vkCmdSetPrimitiveRestartEnableEXT = value; true }
            "vkCmdSetRasterizerDiscardEnableEXT" => { self.vkCmdSetRasterizerDiscardEnableEXT = value; true }
            "vkCmdSetAlphaToCoverageEnableEXT" => { self.vkCmdSetAlphaToCoverageEnableEXT = value; true }
            "vkCmdSetAlphaToOneEnableEXT" => { self.vkCmdSetAlphaToOneEnableEXT = value; true }
            "vkCmdSetColorBlendEnableEXT" => { self.vkCmdSetColorBlendEnableEXT = value; true }
            "vkCmdSetColorBlendEquationEXT" => { self.vkCmdSetColorBlendEquationEXT = value; true }
            "vkCmdSetColorWriteMaskEXT" => { self.vkCmdSetColorWriteMaskEXT = value; true }
            "vkCmdSetDepthClampEnableEXT" => { self.vkCmdSetDepthClampEnableEXT = value; true }
            "vkCmdSetLogicOpEnableEXT" => { self.vkCmdSetLogicOpEnableEXT = value; true }
            "vkCmdSetPolygonModeEXT" => { self.vkCmdSetPolygonModeEXT = value; true }
            "vkCmdSetRasterizationSamplesEXT" => { self.vkCmdSetRasterizationSamplesEXT = value; true }
            "vkCmdSetSampleMaskEXT" => { self.vkCmdSetSampleMaskEXT = value; true }
            "vkCmdSetTessellationDomainOriginEXT" => { self.vkCmdSetTessellationDomainOriginEXT = value; true }
            "vkCmdSetRasterizationStreamEXT" => { self.vkCmdSetRasterizationStreamEXT = value; true }
            "vkCmdSetConservativeRasterizationModeEXT" => { self.vkCmdSetConservativeRasterizationModeEXT = value; true }
            "vkCmdSetExtraPrimitiveOverestimationSizeEXT" => { self.vkCmdSetExtraPrimitiveOverestimationSizeEXT = value; true }
            "vkCmdSetDepthClipEnableEXT" => { self.vkCmdSetDepthClipEnableEXT = value; true }
            "vkCmdSetSampleLocationsEnableEXT" => { self.vkCmdSetSampleLocationsEnableEXT = value; true }
            "vkCmdSetColorBlendAdvancedEXT" => { self.vkCmdSetColorBlendAdvancedEXT = value; true }
            "vkCmdSetProvokingVertexModeEXT" => { self.vkCmdSetProvokingVertexModeEXT = value; true }
            "vkCmdSetLineRasterizationModeEXT" => { self.vkCmdSetLineRasterizationModeEXT = value; true }
            "vkCmdSetLineStippleEnableEXT" => { self.vkCmdSetLineStippleEnableEXT = value; true }
            "vkCmdSetDepthClipNegativeOneToOneEXT" => { self.vkCmdSetDepthClipNegativeOneToOneEXT = value; true }
            "vkCmdSetViewportWScalingEnableNV" => { self.vkCmdSetViewportWScalingEnableNV = value; true }
            "vkCmdSetViewportSwizzleNV" => { self.vkCmdSetViewportSwizzleNV = value; true }
            "vkCmdSetCoverageToColorEnableNV" => { self.vkCmdSetCoverageToColorEnableNV = value; true }
            "vkCmdSetCoverageToColorLocationNV" => { self.vkCmdSetCoverageToColorLocationNV = value; true }
            "vkCmdSetCoverageModulationModeNV" => { self.vkCmdSetCoverageModulationModeNV = value; true }
            "vkCmdSetCoverageModulationTableEnableNV" => { self.vkCmdSetCoverageModulationTableEnableNV = value; true }
            "vkCmdSetCoverageModulationTableNV" => { self.vkCmdSetCoverageModulationTableNV = value; true }
            "vkCmdSetShadingRateImageEnableNV" => { self.vkCmdSetShadingRateImageEnableNV = value; true }
            "vkCmdSetRepresentativeFragmentTestEnableNV" => { self.vkCmdSetRepresentativeFragmentTestEnableNV = value; true }
            "vkCmdSetCoverageReductionModeNV" => { self.vkCmdSetCoverageReductionModeNV = value; true }
            "vkGetImageSubresourceLayout2EXT" => { self.vkGetImageSubresourceLayout2EXT = value; true }
            "vkCmdSetVertexInputEXT" => { self.vkCmdSetVertexInputEXT = value; true }
            "vkCmdPushDescriptorSetWithTemplateKHR" => { self.vkCmdPushDescriptorSetWithTemplateKHR = value; true }
            "vkGetDeviceGroupPresentCapabilitiesKHR" => { self.vkGetDeviceGroupPresentCapabilitiesKHR = value; true }
            "vkGetDeviceGroupSurfacePresentModesKHR" => { self.vkGetDeviceGroupSurfacePresentModesKHR = value; true }
            "vkAcquireNextImage2KHR" => { self.vkAcquireNextImage2KHR = value; true }
            _ => false,
        }
    }

    pub fn is_known(name: &str) -> bool {
        DEVICE_TABLE_ENTRIES.iter().any(|e| e.name == name && e.kind == EntryKind::DeviceTable)
    }
    /// Number of non-null device entry points.
    pub fn count_loaded(&self) -> usize {
        DEVICE_TABLE_ENTRIES
            .iter()
            .filter(|e| e.kind == EntryKind::DeviceTable)
            .filter(|e| self.get(e.name).is_some())
            .count()
    }
    /// Zero the whole table, as `volkLoadDeviceTable` does before
    /// loading into it.
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_shape_matches_upstream() {
        assert_eq!(VOLK_HEADER_VERSION, 326);
        let real = DEVICE_TABLE_ENTRIES.iter().filter(|e| e.kind == EntryKind::DeviceTable).count();
        let padding: usize = DEVICE_TABLE_ENTRIES.iter().map(|e| e.padding).sum();
        assert_eq!(real, 635);
        assert!(padding > 0);
        assert_eq!(GLOBAL_PROTOTYPES.len(), 124);
        assert_eq!(DEVICE_GLOBAL_PROTOTYPES.len(), 635);
        // Every device-table entry also has a global prototype.
        for e in DEVICE_TABLE_ENTRIES.iter().filter(|e| e.kind == EntryKind::DeviceTable) {
            assert!(DEVICE_GLOBAL_PROTOTYPES.iter().any(|g| g.name == e.name), "{}", e.name);
        }
    }

    #[test]
    fn table_lookup_roundtrip() {
        fn dummy() {}
        let mut table = VolkDeviceTable::default();
        assert_eq!(table.count_loaded(), 0);
        assert!(table.set("vkQueueSubmit", Some(dummy)));
        assert!(table.get("vkQueueSubmit").is_some());
        assert_eq!(table.count_loaded(), 1);
        assert!(!table.set("vkNoSuchFunction", Some(dummy)));
        assert!(VolkDeviceTable::is_known("vkCreateDevice") == false);
        table.clear();
        assert_eq!(table.count_loaded(), 0);
    }
}
