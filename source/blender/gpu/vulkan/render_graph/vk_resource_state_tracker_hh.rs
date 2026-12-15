//! Device-level resource state tracking: modification stamps, image
//! layouts, ownership/ref counts and last access masks for barriers.
//! Header side: types plus the tracker's inline stamp/view accessors;
//! out-of-line operations are implemented here over local stand-ins so
//! the file stands alone.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/vk_resource_state_tracker.hh";
pub const ORIGINAL_LINES: u32 = 452;
pub const STATUS: &str = "written";

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub type VkAccessFlags = u32;
pub type VkPipelineStageFlags = u32;
pub type ResourceHandle = u64;
pub type ModificationStamp = u64;
pub type VkBuffer = u64;
pub type VkImage = u64;
pub type VkImageView = u64;
pub type VkBufferView = u64;
pub type VmaAllocation = u64;
pub const VK_NULL_HANDLE: u64 = 0;
pub const VK_ACCESS_NONE: VkAccessFlags = 0;
pub const VK_PIPELINE_STAGE_NONE: VkPipelineStageFlags = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkImageLayout {
    Undefined = 0,
    General = 1,
    ColorAttachmentOptimal = 2,
    DepthStencilAttachmentOptimal = 3,
    TransferSrcOptimal = 6,
    TransferDstOptimal = 7,
    PresentSrcKhr = 1_000_001_002,
    RenderingLocalReadKhr = 1_000_232_000,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ResourceWithStamp {
    pub handle: ResourceHandle,
    pub stamp: ModificationStamp,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkResourceType(pub u32);
impl VkResourceType {
    pub const NONE: Self = Self(0);
    pub const IMAGE: Self = Self(1 << 0);
    pub const BUFFER: Self = Self(1 << 1);
}
impl std::ops::BitOr for VkResourceType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl std::ops::BitAnd for VkResourceType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}

/// Last known barrier-relevant state of one resource version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkResourceBarrierState {
    pub vk_access: VkAccessFlags,
    pub vk_pipeline_stages: VkPipelineStageFlags,
    pub image_layout: VkImageLayout,
}
impl Default for VkResourceBarrierState {
    fn default() -> Self {
        Self { vk_access: VK_ACCESS_NONE, vk_pipeline_stages: VK_PIPELINE_STAGE_NONE, image_layout: VkImageLayout::Undefined }
    }
}
impl VkResourceBarrierState {
    /// True when the recorded access wrote, so the next read starts a new
    /// stamp and needs a barrier against this state.
    pub fn is_new_stamp(&self) -> bool {
        // shader/color/depth-stencil/transfer/host/memory write bits
        self.vk_access & (0x40 | 0x100 | 0x400 | 0x1000 | 0x4000 | 0x10000) != 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceView {
    Image(VkImageView),
    Buffer(VkBufferView),
}

#[derive(Clone, Debug)]
pub struct Resource {
    pub kind: VkResourceType,
    pub vk_buffer: VkBuffer,
    pub vk_image: VkImage,
    pub use_subresource_tracking_flag: bool,
    pub ref_count: i32,
    pub stamp: ModificationStamp,
    pub barrier_state: VkResourceBarrierState,
    pub views: Vec<ResourceView>,
    pub name: String,
}
impl Default for Resource {
    fn default() -> Self {
        Self {
            kind: VkResourceType::NONE,
            vk_buffer: VK_NULL_HANDLE,
            vk_image: VK_NULL_HANDLE,
            use_subresource_tracking_flag: false,
            ref_count: 0,
            stamp: 0,
            barrier_state: VkResourceBarrierState::default(),
            views: Vec::new(),
            name: String::new(),
        }
    }
}
impl Resource {
    pub fn use_subresource_tracking(&self) -> bool {
        self.kind != VkResourceType::BUFFER && self.use_subresource_tracking_flag
    }
}

/// A zero-ref resource handed to the caller for destruction; it stays
/// registered until `remove_image`/`remove_buffer`.
#[derive(Clone, Debug)]
pub struct DiscardableResource {
    pub handle: ResourceHandle,
    pub kind: VkResourceType,
    pub allocation: VmaAllocation,
    pub vk_buffer: VkBuffer,
    pub vk_image: VkImage,
    pub views: Vec<ResourceView>,
}
impl Default for DiscardableResource {
    fn default() -> Self {
        Self { handle: 0, kind: VkResourceType::NONE, allocation: VK_NULL_HANDLE, vk_buffer: VK_NULL_HANDLE, vk_image: VK_NULL_HANDLE, views: Vec::new() }
    }
}

/// Device-level tracking of buffers/images: modification stamps, image
/// layouts, ref counts and last access/stage for barrier generation.
/// The mutex lives here so tests can use the tracker without a device.
pub struct VkResourceStateTracker {
    pub resources: Vec<Resource>,
    pub allocations: Vec<VmaAllocation>,
    unused_handles: Vec<ResourceHandle>,
    image_resources: HashMap<VkImage, ResourceHandle>,
    discardable_handles: Vec<ResourceHandle>,
    pub mutex: Arc<Mutex<()>>,
    /// Device supports dynamic-rendering local read; stored here so the
    /// render graph works without an initialized device.
    pub use_dynamic_rendering_local_read: bool,
}

impl Default for VkResourceStateTracker {
    fn default() -> Self {
        Self {
            resources: Vec::new(),
            allocations: Vec::new(),
            unused_handles: Vec::new(),
            image_resources: HashMap::new(),
            discardable_handles: Vec::new(),
            mutex: Arc::new(Mutex::new(())),
            use_dynamic_rendering_local_read: false,
        }
    }
}

impl VkResourceStateTracker {
    fn create_resource_slot(&mut self) -> ResourceHandle {
        if let Some(handle) = self.unused_handles.pop() {
            self.resources[handle as usize] = Resource::default();
            self.allocations[handle as usize] = VK_NULL_HANDLE;
            handle
        } else {
            let handle = self.resources.len() as ResourceHandle;
            self.resources.push(Resource::default());
            self.allocations.push(VK_NULL_HANDLE);
            handle
        }
    }

    fn add_image_with_state(
        &mut self,
        vk_image: VkImage,
        use_subresource_tracking: bool,
        barrier_state: VkResourceBarrierState,
        allocation: VmaAllocation,
        name: Option<&str>,
    ) -> ResourceHandle {
        let mutex = self.mutex.clone();
        let _lock = mutex.lock().unwrap();
        debug_assert!(!self.image_resources.contains_key(&vk_image), "image added twice");
        let handle = self.create_resource_slot();
        self.image_resources.insert(vk_image, handle);
        let resource = &mut self.resources[handle as usize];
        resource.kind = VkResourceType::IMAGE;
        resource.vk_image = vk_image;
        resource.use_subresource_tracking_flag = use_subresource_tracking;
        resource.ref_count = 1;
        resource.stamp = 0;
        resource.barrier_state = barrier_state;
        if let Some(name) = name {
            resource.name = name.to_string();
        }
        self.allocations[handle as usize] = allocation;
        handle
    }

    pub fn add_image(&mut self, vk_image: VkImage, use_subresource_tracking: bool, allocation: VmaAllocation, name: Option<&str>) -> ResourceHandle {
        self.add_image_with_state(vk_image, use_subresource_tracking, VkResourceBarrierState::default(), allocation, name)
    }

    /// Aliased memory may still be in use: start from a full memory
    /// read/write state at all-commands stage so first use waits.
    pub fn add_aliased_image(&mut self, vk_image: VkImage, use_subresource_tracking: bool, allocation: VmaAllocation, name: Option<&str>) -> ResourceHandle {
        self.add_image_with_state(
            vk_image,
            use_subresource_tracking,
            VkResourceBarrierState {
                vk_access: 0x8000 | 0x10000,       // memory read|write
                vk_pipeline_stages: 0x10000,       // all commands
                image_layout: VkImageLayout::Undefined,
            },
            allocation,
            name,
        )
    }

    pub fn add_swapchain_image(&mut self, vk_image: VkImage, name: Option<&str>) -> ResourceHandle {
        self.add_image_with_state(
            vk_image,
            false,
            VkResourceBarrierState {
                vk_access: VK_ACCESS_NONE,
                vk_pipeline_stages: 0x400, // color attachment output
                image_layout: VkImageLayout::Undefined,
            },
            VK_NULL_HANDLE,
            name,
        )
    }

    pub fn add_buffer(&mut self, vk_buffer: VkBuffer, allocation: VmaAllocation, name: Option<&str>) -> ResourceHandle {
        let mutex = self.mutex.clone();
        let _lock = mutex.lock().unwrap();
        let handle = self.create_resource_slot();
        let resource = &mut self.resources[handle as usize];
        resource.kind = VkResourceType::BUFFER;
        resource.vk_buffer = vk_buffer;
        resource.ref_count = 1;
        resource.stamp = 0;
        resource.barrier_state = VkResourceBarrierState::default();
        if let Some(name) = name {
            resource.name = name.to_string();
        }
        self.allocations[handle as usize] = allocation;
        handle
    }

    pub fn register_view(&mut self, handle: ResourceHandle, view: ResourceView) {
        let mutex = self.mutex.clone();
        let _lock = mutex.lock().unwrap();
        self.get_resource_mut(handle).views.push(view);
    }

    /// Record a layout change performed outside the render graph.
    pub fn update_image_layout(&mut self, image_handle: ResourceHandle, layout: VkImageLayout) {
        let mutex = self.mutex.clone();
        let _lock = mutex.lock().unwrap();
        self.get_image_resource_mut(image_handle).barrier_state.image_layout = layout;
    }

    pub fn deref_resource(&mut self, handle: ResourceHandle) {
        let mutex = self.mutex.clone();
        let _lock = mutex.lock().unwrap();
        self.deref_resource_impl(handle);
    }

    /// Release one reference for each set usage bit, under one lock.
    pub fn deref_resources(&mut self, resource_usages: &[bool]) {
        let mutex = self.mutex.clone();
        let _lock = mutex.lock().unwrap();
        for (handle, used) in resource_usages.iter().enumerate() {
            if *used {
                self.deref_resource_impl(handle as ResourceHandle);
            }
        }
    }

    /// Caller must hold the tracker mutex (render-graph node building does).
    pub fn ref_resource_impl(&mut self, handle: ResourceHandle) {
        self.get_resource_mut(handle).ref_count += 1;
    }

    pub fn deref_resource_impl(&mut self, handle: ResourceHandle) {
        let resource = self.get_resource_mut(handle);
        debug_assert_ne!(resource.ref_count, 0);
        resource.ref_count -= 1;
        if resource.ref_count == 0 {
            debug_assert!(!self.discardable_handles.contains(&handle));
            self.discardable_handles.push(handle);
        }
    }

    /// Pop zero-ref resources; ones re-referenced since are kept for later.
    pub fn pop_discardable_resources(&mut self) -> Vec<DiscardableResource> {
        let mutex = self.mutex.clone();
        let _lock = mutex.lock().unwrap();
        let mut discardable = Vec::new();
        let mut keep = Vec::new();
        for handle in std::mem::take(&mut self.discardable_handles) {
            let resource = &mut self.resources[handle as usize];
            debug_assert!(resource.kind == VkResourceType::IMAGE || resource.kind == VkResourceType::BUFFER);
            if resource.ref_count != 0 {
                keep.push(handle);
                continue;
            }
            discardable.push(DiscardableResource {
                handle,
                kind: resource.kind,
                allocation: self.allocations[handle as usize],
                vk_buffer: if resource.kind == VkResourceType::BUFFER { resource.vk_buffer } else { VK_NULL_HANDLE },
                vk_image: if resource.kind == VkResourceType::IMAGE { resource.vk_image } else { VK_NULL_HANDLE },
                views: std::mem::take(&mut resource.views),
            });
        }
        self.discardable_handles = keep;
        discardable
    }

    fn clear_slot(&mut self, handle: ResourceHandle) {
        self.resources[handle as usize] = Resource::default();
        self.allocations[handle as usize] = VK_NULL_HANDLE;
        self.unused_handles.push(handle);
    }

    /// Unregister a buffer destroyed externally; returns its handle value.
    pub fn remove_buffer(&mut self, buffer_handle: ResourceHandle) -> VkBuffer {
        let mutex = self.mutex.clone();
        let _lock = mutex.lock().unwrap();
        debug_assert_eq!(self.resources[buffer_handle as usize].ref_count, 0);
        debug_assert!(!self.discardable_handles.contains(&buffer_handle));
        debug_assert!(self.resources[buffer_handle as usize].views.is_empty());
        let vk_buffer = self.get_buffer_resource(buffer_handle).vk_buffer;
        self.clear_slot(buffer_handle);
        vk_buffer
    }

    pub fn remove_image(&mut self, image_handle: ResourceHandle) {
        let mutex = self.mutex.clone();
        let _lock = mutex.lock().unwrap();
        debug_assert_eq!(self.resources[image_handle as usize].ref_count, 0);
        debug_assert!(self.resources[image_handle as usize].views.is_empty());
        let vk_image = self.get_image_resource(image_handle).vk_image;
        self.image_resources.remove(&vk_image);
        self.clear_slot(image_handle);
    }

    pub fn remove_swapchain_image(&mut self, image_handle: ResourceHandle) {
        let mutex = self.mutex.clone();
        let _lock = mutex.lock().unwrap();
        debug_assert_eq!(self.resources[image_handle as usize].ref_count, 1);
        debug_assert!(self.resources[image_handle as usize].views.is_empty());
        let vk_image = self.get_image_resource(image_handle).vk_image;
        self.image_resources.remove(&vk_image);
        self.clear_slot(image_handle);
    }

    pub fn get_vk_image(&self, image_handle: ResourceHandle) -> VkImage {
        let mutex = self.mutex.clone();
        let _lock = mutex.lock().unwrap();
        self.get_image_resource(image_handle).vk_image
    }

    /// Take registered views; caller destroys them.
    pub fn take_views(&mut self, handle: ResourceHandle) -> Vec<ResourceView> {
        let mutex = self.mutex.clone();
        let _lock = mutex.lock().unwrap();
        std::mem::take(&mut self.get_resource_mut(handle).views)
    }

    /// Current stamp, then bump: a writing node consumes the old stamp and
    /// publishes a new one for later nodes.
    pub fn get_image_and_increase_stamp(&mut self, vk_image: VkImage) -> ResourceWithStamp {
        let handle = self.image_resources[&vk_image];
        let stamp = self.resources[handle as usize].stamp;
        self.resources[handle as usize].stamp += 1;
        ResourceWithStamp { handle, stamp }
    }
    pub fn get_buffer_and_increase_stamp(&mut self, handle: ResourceHandle) -> ResourceWithStamp {
        let stamp = self.resources[handle as usize].stamp;
        self.resources[handle as usize].stamp += 1;
        ResourceWithStamp { handle, stamp }
    }
    /// Host wrote the buffer outside the graph; bump so transfers are not
    /// scheduled before readers of the host data.
    pub fn increase_buffer_stamp(&mut self, handle: ResourceHandle) {
        let mutex = self.mutex.clone();
        let _lock = mutex.lock().unwrap();
        self.resources[handle as usize].stamp += 1;
    }
    pub fn get_buffer(&self, handle: ResourceHandle) -> ResourceWithStamp {
        ResourceWithStamp { handle, stamp: self.resources[handle as usize].stamp }
    }
    pub fn get_image(&self, vk_image: VkImage) -> ResourceWithStamp {
        let handle = self.image_resources[&vk_image];
        ResourceWithStamp { handle, stamp: self.resources[handle as usize].stamp }
    }

    pub fn get_resource(&self, handle: ResourceHandle) -> &Resource {
        let resource = &self.resources[handle as usize];
        debug_assert!(resource.kind == VkResourceType::IMAGE || resource.kind == VkResourceType::BUFFER);
        resource
    }
    pub fn get_resource_mut(&mut self, handle: ResourceHandle) -> &mut Resource {
        let resource = &mut self.resources[handle as usize];
        debug_assert!(resource.kind == VkResourceType::IMAGE || resource.kind == VkResourceType::BUFFER);
        resource
    }
    pub fn get_image_resource(&self, handle: ResourceHandle) -> &Resource {
        let resource = &self.resources[handle as usize];
        debug_assert_eq!(resource.kind, VkResourceType::IMAGE);
        resource
    }
    pub fn get_image_resource_mut(&mut self, handle: ResourceHandle) -> &mut Resource {
        let resource = &mut self.resources[handle as usize];
        debug_assert_eq!(resource.kind, VkResourceType::IMAGE);
        resource
    }
    pub fn get_buffer_resource(&self, handle: ResourceHandle) -> &Resource {
        let resource = &self.resources[handle as usize];
        debug_assert_eq!(resource.kind, VkResourceType::BUFFER);
        resource
    }
    pub fn get_buffer_resource_mut(&mut self, handle: ResourceHandle) -> &mut Resource {
        let resource = &mut self.resources[handle as usize];
        debug_assert_eq!(resource.kind, VkResourceType::BUFFER);
        resource
    }

    pub fn debug_print(&self) -> String {
        format!(
            "VKResourceStateTracker\n resources=({}/{})\n images=({}/{})\n discardable=({}/{})\n unused=({}/{})\n",
            self.resources.len(), self.resources.capacity(),
            self.image_resources.len(), self.image_resources.capacity(),
            self.discardable_handles.len(), self.discardable_handles.capacity(),
            self.unused_handles.len(), self.unused_handles.capacity(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stamps_and_refcount_lifecycle() {
        let mut tracker = VkResourceStateTracker::default();
        let image = tracker.add_image(10, true, 0, Some("img"));
        let buffer = tracker.add_buffer(20, 0, None);
        assert_eq!(tracker.get_image(10).stamp, 0);
        assert_eq!(tracker.get_image_and_increase_stamp(10).stamp, 0);
        assert_eq!(tracker.get_image(10).stamp, 1);
        assert_eq!(tracker.get_buffer_and_increase_stamp(buffer).stamp, 0);
        tracker.increase_buffer_stamp(buffer);
        assert_eq!(tracker.get_buffer(buffer).stamp, 2);
        assert!(tracker.get_image_resource(image).use_subresource_tracking());
        assert!(!tracker.get_buffer_resource(buffer).use_subresource_tracking());

        tracker.register_view(image, ResourceView::Image(99));
        tracker.deref_resource(image);
        let popped = tracker.pop_discardable_resources();
        assert_eq!(popped.len(), 1);
        assert_eq!(popped[0].vk_image, 10);
        assert_eq!(popped[0].views.len(), 1);
        tracker.remove_image(image);
        // Slot is reused by the next registration.
        assert_eq!(tracker.add_buffer(30, 0, None), image);
        assert!(tracker.debug_print().contains("VKResourceStateTracker"));
    }

    #[test]
    fn aliased_and_swapchain_initial_state() {
        let mut tracker = VkResourceStateTracker::default();
        let aliased = tracker.add_aliased_image(1, false, 0, None);
        assert!(tracker.get_image_resource(aliased).barrier_state.is_new_stamp());
        let swap = tracker.add_swapchain_image(2, None);
        assert_eq!(tracker.get_image_resource(swap).barrier_state.vk_pipeline_stages, 0x400);
        tracker.remove_swapchain_image(swap);
    }
}
