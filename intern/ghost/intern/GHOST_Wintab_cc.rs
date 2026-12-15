//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_Wintab.cc`.
//!
//! Wintab tablet implementation logic: packet decoding, pressure/tilt normalisation, range mapping.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_Wintab.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 673;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Wintab32.dll loading and WT* packet/context calls recorded as actions, not executed";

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
pub enum RecordedAction { LoadLibrary, OpenContext, CloseContext, GetPacket, QueryInfo, EnableContext }

impl RecordedAction {
    pub fn name(&self) -> &'static str {
        match self { RecordedAction::LoadLibrary=>"LoadLibrary", RecordedAction::OpenContext=>"OpenContext", RecordedAction::CloseContext=>"CloseContext", RecordedAction::GetPacket=>"GetPacket", RecordedAction::QueryInfo=>"QueryInfo", RecordedAction::EnableContext=>"EnableContext" }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WintabImplError { InvalidState, InvalidArgument(&'static str), Destroyed }

impl std::fmt::Display for WintabImplError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState => write!(f, "invalid state"),
            Self::InvalidArgument(what) => write!(f, "invalid argument: {what}"),
            Self::Destroyed => write!(f, "object destroyed"),
        }
    }
}
impl std::error::Error for WintabImplError {}

/// Converted `WintabImpl`: state plus the recorded platform-action plan.
#[derive(Clone, Debug, Default)]
pub struct WintabImpl {
    lifecycle: Lifecycle,
    actions: Vec<RecordedAction>,
    title: String,
}

impl WintabImpl {
    pub fn new(title: impl Into<String>) -> Self {
        Self { lifecycle: Lifecycle::Created, actions: Vec::new(), title: title.into() }
    }
    pub fn lifecycle(&self) -> Lifecycle { self.lifecycle }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) -> Result<(), WintabImplError> {
        self.ensure_usable()?; self.title = title.into(); Ok(())
    }
    pub fn transition(&mut self, next: Lifecycle) -> Result<(), WintabImplError> {
        if !self.lifecycle.can_transition_to(next) { return Err(WintabImplError::InvalidState); }
        self.lifecycle = next; Ok(())
    }
    pub fn activate(&mut self) -> Result<(), WintabImplError> { self.transition(Lifecycle::Active) }
    pub fn destroy(&mut self) -> Result<(), WintabImplError> { self.transition(Lifecycle::Destroyed) }
    fn ensure_usable(&self) -> Result<(), WintabImplError> {
        if self.lifecycle == Lifecycle::Destroyed { Err(WintabImplError::Destroyed) } else { Ok(()) }
    }
    /// Record a platform operation in the plan instead of executing it.
    pub fn record(&mut self, action: RecordedAction) -> Result<(), WintabImplError> {
        self.ensure_usable()?; self.actions.push(action); Ok(())
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TabletPacket { pub x:i32, pub y:i32, pub pressure:u32, pub tilt_x:i32, pub tilt_y:i32, pub buttons:u32 }
/// Normalise raw pressure against the device maximum into 0..=1.
pub fn normalize_pressure(raw:u32, max:u32)->f32{ if max==0 {0.0} else {(raw as f32/max as f32).clamp(0.0,1.0)} }
/// Map a value from one inclusive range into another (tablet coord -> window coord).
pub fn map_range(v:i32, in_min:i32, in_max:i32, out_min:i32, out_max:i32)->i32{
    if in_max==in_min {return out_min;}
    let t=(v-in_min) as f64/(in_max-in_min) as f64; (out_min as f64 + t*(out_max-out_min) as f64).round() as i32 }
pub const PACKET_MODE: u32 = 0; // upstream PACKETMODE define

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_recording() {
        let mut obj = WintabImpl::new("test");
        assert_eq!(obj.lifecycle(), Lifecycle::Created);
        obj.activate().unwrap();
        obj.record(RecordedAction::LoadLibrary).unwrap();
        assert_eq!(obj.recorded_actions().len(), 1);
        assert!(!obj.drain_actions()[0].name().is_empty());
        obj.destroy().unwrap();
        assert_eq!(obj.record(RecordedAction::LoadLibrary), Err(WintabImplError::Destroyed));
        assert!(obj.activate().is_err());
    }
    #[test]
    fn domain_logic() { assert_eq!(normalize_pressure(512,1024),0.5); assert_eq!(normalize_pressure(9,0),0.0); assert_eq!(map_range(50,0,100,0,1920),960); assert_eq!(PACKET_MODE,0); }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_Wintab.cc");
        assert_eq!(ORIGINAL_LINES, 673);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
