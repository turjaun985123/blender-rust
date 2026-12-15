//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_NDOFManagerCocoa.mm`.
//!
//! macOS NDOF via the 3Dconnexion client framework, dynamically
//! loaded: handler registration, client registration with old/new
//! driver mask selection, and device-state callback conversion.
//! dlopen/dlsym and framework calls are recorded actions; the packed
//! device-state layout and axis/button conversion are converted.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_NDOFManagerCocoa.mm";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 281;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: dlopen/dlsym of 3DconnexionClient and NSBundle version read are recorded stand-ins; callback conversion and mask selection converted";

pub const DRIVER_PATH: &str =
    "/Library/Frameworks/3DconnexionClient.framework/3DconnexionClient";
/// 3DxMacCore version at/above which the driver is "new"
/// (3DxWare v10.8.4 r3716, `kConnexionCmdAppEvent` support).
pub const NEW_DRIVER_MINIMAL_VERSION: &str = "1.3.4.473";

pub const K_CONNEXION_CLIENT_MODE_TAKE_OVER: u16 = 1;
pub const K_CONNEXION_MASK_ALL: u32 = 0x3fff;
pub const K_CONNEXION_MASK_AXIS: u32 = 0x3f00;
pub const K_CONNEXION_MASK_NO_BUTTONS: u32 = 0x0;
pub const K_CONNEXION_MASK_ALL_BUTTONS: u32 = 0xffff_ffff;
pub const K_CONNEXION_CMD_HANDLE_BUTTONS: u16 = 2;
pub const K_CONNEXION_CMD_HANDLE_AXIS: u16 = 3;
pub const K_CONNEXION_CMD_APP_SPECIFIC: u16 = 10;
pub const K_CONNEXION_CMD_APP_EVENT: u16 = 11;
/// `'3dSR'`
pub const K_CONNEXION_MSG_DEVICE_STATE: u32 = 0x3364_5352;
/// `'3did'`
pub const K_CONNEXION_CTL_GET_DEVICE_ID: u32 = 0x3364_6964;
/// `'blnd'` client signature.
pub const CLIENT_SIGNATURE: u32 = 0x626c_6e64;
/// Pascal-string client name upstream passes (`\007blender`).
pub const CLIENT_NAME_PASCAL: &[u8] = b"\x07blender";

/// Driver entry points resolved with `dlsym`, in load order. Only
/// `SetConnexionHandlers` gates `driver_loaded` upstream; the rest
/// are loaded unchecked (a missing one would crash on use).
pub const DRIVER_FUNCTIONS: [&str; 6] = [
    "SetConnexionHandlers",
    "CleanupConnexionHandlers",
    "RegisterConnexionClient",
    "SetConnexionClientButtonMask",
    "UnregisterConnexionClient",
    "ConnexionClientControl",
];

/// `ConnexionDeviceState`, packed to 2-byte alignment upstream.
/// Axis order: TX, TY, TZ, RX, RY, RZ.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConnexionDeviceState {
    pub version: u16,
    pub client: u16,
    pub command: u16,
    pub param: i16,
    pub value: i32,
    pub time: u64,
    pub report: [u8; 8],
    pub app_event_pressed: u16,
    pub axis: [i16; 6],
    pub address: u16,
    pub buttons: u32,
}
impl ConnexionDeviceState {
    /// Packed size with 2-byte alignment.
    pub const PACKED_SIZE: usize = 48;
}

/// Compare dotted version strings the way `NSString compare:` does
/// for these numeric versions (lexicographic on components here).
pub fn version_at_least(version: &str, minimum: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        s.split('.').map(|p| p.parse().unwrap_or(0)).collect()
    };
    parse(version) >= parse(minimum)
}

/// Client/button masks: new drivers consume buttons and report app
/// events, so only axes are forwarded and buttons fully masked out;
/// old drivers forward everything.
pub fn masks_for_driver(has_new_driver: bool) -> (u32, u32) {
    if has_new_driver {
        (K_CONNEXION_MASK_AXIS, K_CONNEXION_MASK_NO_BUTTONS)
    } else {
        (K_CONNEXION_MASK_ALL, K_CONNEXION_MASK_ALL_BUTTONS)
    }
}

/// Recorded driver/manager actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CocoaNdofAction {
    Dlopen(String),
    Dlsym(&'static str),
    SetHandlers,
    RegisterClient { signature: u32, mode: u16, mask: u32 },
    SetButtonMask { client_id: u16, mask: u32 },
    UnregisterClient { client_id: u16 },
    CleanupHandlers,
    Dlclose,
    GetDeviceId { client_id: u16 },
    SetDevice { vendor: u16, product: u16 },
    UpdateTranslation([i32; 3], u64),
    UpdateRotation([i32; 3], u64),
    UpdateButtonsBitmask(i32, u64),
    UpdateButton(i32, bool, u64),
    NotifyExternalEventProcessed,
}

/// `GHOST_NDOFManagerCocoa` model with its file-static driver state.
#[derive(Clone, Debug, Default)]
pub struct NdofManagerCocoa {
    pub driver_loaded: bool,
    pub client_id: u16,
    pub actions: Vec<CocoaNdofAction>,
}
impl NdofManagerCocoa {
    /// Constructor: load driver, install handlers, register client.
    /// `handler_error` is the `SetConnexionHandlers` result; non-zero
    /// aborts registration but leaves `driver_loaded` set upstream.
    pub fn new(
        module_present: bool,
        set_handlers_present: bool,
        handler_error: u16,
        driver_version: &str,
        assigned_client_id: u16,
    ) -> Self {
        let mut manager = Self::default();
        manager.load_driver_functions(module_present, set_handlers_present);
        if !manager.driver_loaded {
            return manager;
        }
        manager.actions.push(CocoaNdofAction::SetHandlers);
        if handler_error != 0 {
            return manager;
        }
        let has_new_driver = version_at_least(driver_version, NEW_DRIVER_MINIMAL_VERSION);
        let (client_mask, button_mask) = masks_for_driver(has_new_driver);
        manager.client_id = assigned_client_id;
        manager.actions.push(CocoaNdofAction::RegisterClient {
            signature: CLIENT_SIGNATURE,
            mode: K_CONNEXION_CLIENT_MODE_TAKE_OVER,
            mask: client_mask,
        });
        manager.actions.push(CocoaNdofAction::SetButtonMask {
            client_id: manager.client_id,
            mask: button_mask,
        });
        manager
    }

    fn load_driver_functions(&mut self, module_present: bool, set_handlers_present: bool) {
        if self.driver_loaded {
            return;
        }
        self.actions.push(CocoaNdofAction::Dlopen(DRIVER_PATH.to_string()));
        if !module_present {
            return;
        }
        self.actions.push(CocoaNdofAction::Dlsym(DRIVER_FUNCTIONS[0]));
        if set_handlers_present {
            self.driver_loaded = true;
        }
        if self.driver_loaded {
            for name in &DRIVER_FUNCTIONS[1..] {
                self.actions.push(CocoaNdofAction::Dlsym(name));
            }
        }
    }

    /// Destructor sequence, only when the driver loaded.
    pub fn shutdown(&mut self) {
        if self.driver_loaded {
            self.actions.push(CocoaNdofAction::UnregisterClient {
                client_id: self.client_id,
            });
            self.actions.push(CocoaNdofAction::CleanupHandlers);
            self.actions.push(CocoaNdofAction::Dlclose);
            self.driver_loaded = false;
        }
    }

    pub fn available(&self) -> bool {
        self.driver_loaded
    }

    /// `DeviceAdded`: query device id, split vendor/product halves.
    pub fn device_added(&mut self, control_result: i32) {
        self.actions.push(CocoaNdofAction::GetDeviceId { client_id: self.client_id });
        let vendor = (control_result >> 16) as i16 as u16;
        let product = (control_result & 0xffff) as i16 as u16;
        self.actions.push(CocoaNdofAction::SetDevice { vendor, product });
    }

    /// `DeviceRemoved`: no-op upstream (debug print only).
    pub fn device_removed(&mut self) {}

    /// `DeviceEvent`: only device-state messages addressed to this
    /// client are acted on. Axis conversion to Blender view coords:
    /// translation `(ax0, -ax2, ax1)`, rotation `(-ax3, ax5, -ax4)`.
    pub fn device_event(&mut self, msg_type: u32, state: &ConnexionDeviceState, now_ms: u64) {
        if msg_type != K_CONNEXION_MSG_DEVICE_STATE || state.client != self.client_id {
            return;
        }
        match state.command {
            K_CONNEXION_CMD_HANDLE_AXIS => {
                let a = state.axis.map(|v| v as i32);
                self.actions.push(CocoaNdofAction::UpdateTranslation(
                    [a[0], -a[2], a[1]],
                    now_ms,
                ));
                self.actions.push(CocoaNdofAction::UpdateRotation(
                    [-a[3], a[5], -a[4]],
                    now_ms,
                ));
                self.actions.push(CocoaNdofAction::NotifyExternalEventProcessed);
            }
            K_CONNEXION_CMD_HANDLE_BUTTONS => {
                self.actions.push(CocoaNdofAction::UpdateButtonsBitmask(
                    state.buttons as i32,
                    now_ms,
                ));
                self.actions.push(CocoaNdofAction::NotifyExternalEventProcessed);
            }
            K_CONNEXION_CMD_APP_EVENT => {
                self.actions.push(CocoaNdofAction::UpdateButton(
                    state.value,
                    state.app_event_pressed != 0,
                    now_ms,
                ));
                self.actions.push(CocoaNdofAction::NotifyExternalEventProcessed);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn masks_and_version() {
        assert_eq!(masks_for_driver(true), (K_CONNEXION_MASK_AXIS, 0));
        assert_eq!(masks_for_driver(false), (K_CONNEXION_MASK_ALL, u32::MAX));
        assert!(version_at_least("1.3.4.473", NEW_DRIVER_MINIMAL_VERSION));
        assert!(version_at_least("1.4.0", NEW_DRIVER_MINIMAL_VERSION));
        assert!(!version_at_least("1.3.4.472", NEW_DRIVER_MINIMAL_VERSION));
    }
    #[test]
    fn lifecycle_and_events() {
        let mut m = NdofManagerCocoa::new(true, true, 0, "1.3.4.473", 7);
        assert!(m.available());
        let state = ConnexionDeviceState {
            client: 7,
            command: K_CONNEXION_CMD_HANDLE_AXIS,
            axis: [1, 2, 3, 4, 5, 6],
            ..Default::default()
        };
        m.device_event(K_CONNEXION_MSG_DEVICE_STATE, &state, 500);
        assert!(m.actions.contains(&CocoaNdofAction::UpdateTranslation([1, -3, 2], 500)));
        assert!(m.actions.contains(&CocoaNdofAction::UpdateRotation([-4, 6, -5], 500)));
        // Foreign client is ignored.
        let foreign = ConnexionDeviceState { client: 9, ..state };
        let before = m.actions.len();
        m.device_event(K_CONNEXION_MSG_DEVICE_STATE, &foreign, 600);
        assert_eq!(m.actions.len(), before);
        m.device_added(0x046d_c62bu32 as i32);
        assert!(m.actions.contains(&CocoaNdofAction::SetDevice {
            vendor: 0x046d,
            product: 0xc62b
        }));
        m.shutdown();
        assert!(!m.available());
        assert!(!NdofManagerCocoa::new(false, false, 0, "0", 0).available());
    }
}
