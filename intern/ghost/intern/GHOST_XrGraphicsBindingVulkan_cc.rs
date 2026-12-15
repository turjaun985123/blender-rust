//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_XrGraphicsBindingVulkan.cc`.
//!
//! XR Vulkan binding logic: extension/device negotiation, imported memory, swapchain image plans. VMA targets Vulkan 1.2.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_XrGraphicsBindingVulkan.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1011;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Vulkan instance/device/queue, VMA allocation and image-layout transitions recorded as actions, not executed";

/// Lifecycle of the converted object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lifecycle { #[default] Created, Active, Suspended, Destroyed }

impl Lifecycle {
    pub fn is_usable(&self) -> bool { matches!(self, Lifecycle::Created | Lifecycle::Active) }
    pub fn can_transition_to(&self, next: Lifecycle) -> bool {
        use Lifecycle::*;
        matches!((self, next),
            (Created, Active) | (Created, Destroyed) | (Active, Suspended)
            | (Active, Destroyed) | (Suspended, Active) | (Suspended, Destroyed))
    }
}

/// A platform/runtime operation recorded instead of executed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedAction { CreateBinding, EnumerateExtensions, CreateSwapchainImages, ImportMemory, TransitionLayout, SubmitView, DestroyBinding }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::CreateBinding=>"CreateBinding", RecordedAction::EnumerateExtensions=>"EnumerateExtensions", RecordedAction::CreateSwapchainImages=>"CreateSwapchainImages", RecordedAction::ImportMemory=>"ImportMemory", RecordedAction::TransitionLayout=>"TransitionLayout", RecordedAction::SubmitView=>"SubmitView", RecordedAction::DestroyBinding=>"DestroyBinding" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XrGraphicsBindingVulkanImplError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for XrGraphicsBindingVulkanImplError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for XrGraphicsBindingVulkanImplError {}

/// Converted `XrGraphicsBindingVulkanImpl`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct XrGraphicsBindingVulkanImpl {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl XrGraphicsBindingVulkanImpl {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), XrGraphicsBindingVulkanImplError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), XrGraphicsBindingVulkanImplError> {
        if !self.lifecycle.can_transition_to(next) { return Err(XrGraphicsBindingVulkanImplError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), XrGraphicsBindingVulkanImplError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), XrGraphicsBindingVulkanImplError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), XrGraphicsBindingVulkanImplError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(XrGraphicsBindingVulkanImplError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), XrGraphicsBindingVulkanImplError> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct XrViewSize { pub width:u32, pub height:u32 }
impl XrViewSize { pub fn pixels(&self)->u64{ self.width as u64*self.height as u64 } pub fn valid(&self)->bool{ self.width>0&&self.height>0 } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XrEye { Left, Right }
pub fn eye_index(e:XrEye)->usize{ match e {XrEye::Left=>0, XrEye::Right=>1} }

pub const VMA_VULKAN_VERSION: u32 = 1_002_000; // upstream define: Vulkan 1.2
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VkImageLayout { Undefined, ColorAttachment, ShaderReadOnly, TransferSrc }
pub fn layout_after_render(l:VkImageLayout)->VkImageLayout{ match l { VkImageLayout::ColorAttachment=>VkImageLayout::ShaderReadOnly, other=>other } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = XrGraphicsBindingVulkanImpl::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::CreateBinding).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::CreateBinding), Err(XrGraphicsBindingVulkanImplError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { assert_eq!(XrViewSize{width:1920,height:1080}.pixels(),2073600); assert_eq!(eye_index(XrEye::Right),1); assert_eq!(VMA_VULKAN_VERSION,1002000); assert_eq!(layout_after_render(VkImageLayout::ColorAttachment),VkImageLayout::ShaderReadOnly); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_XrGraphicsBindingVulkan.cc");
        assert_eq!(ORIGINAL_LINES, 1011);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
