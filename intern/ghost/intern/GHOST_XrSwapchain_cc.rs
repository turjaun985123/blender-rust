//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_XrSwapchain.cc`.
//!
//! XR swapchain logic: image ring acquisition and release ordering.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_XrSwapchain.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 146;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OpenXR xrCreateSwapchain/acquire/wait/release image calls recorded as actions, not executed";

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
pub enum RecordedAction { CreateSwapchain, AcquireImage, WaitImage, ReleaseImage, DestroySwapchain }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::CreateSwapchain=>"CreateSwapchain", RecordedAction::AcquireImage=>"AcquireImage", RecordedAction::WaitImage=>"WaitImage", RecordedAction::ReleaseImage=>"ReleaseImage", RecordedAction::DestroySwapchain=>"DestroySwapchain" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XrSwapchainImplError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for XrSwapchainImplError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for XrSwapchainImplError {}

/// Converted `XrSwapchainImpl`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct XrSwapchainImpl {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl XrSwapchainImpl {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), XrSwapchainImplError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), XrSwapchainImplError> {
        if !self.lifecycle.can_transition_to(next) { return Err(XrSwapchainImplError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), XrSwapchainImplError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), XrSwapchainImplError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), XrSwapchainImplError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(XrSwapchainImplError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), XrSwapchainImplError> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SwapchainRing { pub image_count:u32, pub next:u32, pub acquired:Option<u32> }
impl SwapchainRing {
  pub fn acquire(&mut self)->Option<u32>{ if self.image_count==0||self.acquired.is_some(){return None;}
    let i=self.next; self.next=(self.next+1)%self.image_count; self.acquired=Some(i); Some(i) }
  pub fn release(&mut self)->Option<u32>{ self.acquired.take() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = XrSwapchainImpl::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::CreateSwapchain).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::CreateSwapchain), Err(XrSwapchainImplError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { let mut r=SwapchainRing{image_count:3,next:0,acquired:None}; assert_eq!(r.acquire(),Some(0)); assert_eq!(r.acquire(),None); assert_eq!(r.release(),Some(0)); assert_eq!(r.acquire(),Some(1)); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_XrSwapchain.cc");
        assert_eq!(ORIGINAL_LINES, 146);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
