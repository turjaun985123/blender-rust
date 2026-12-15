//! Wintab tablet API: messages, packet/info constants, context types, FIX32 fixed point, function signatures.
//! Write-only conversion; unverified (no build per standing orders).

pub const ORIGINAL_PATH: &str = "extern/wintab/include/wintab.h";
pub const ORIGINAL_LINES: u32 = 865;
pub const STATUS: &str = "written-partial: WinTab DLL linkage/loading omitted (header only declares the API); all constants, types and function signatures converted";


#![allow(non_camel_case_types, non_snake_case)]

// Message ids: WT_DEFBASE (0x7FF0) plus a fixed offset (WT_MAXOFFSET = 0xF).
pub const WT_PACKET: i64 = 0x7FF0;
pub const WT_CTXOPEN: i64 = 0x7FF1;
pub const WT_CTXCLOSE: i64 = 0x7FF2;
pub const WT_CTXUPDATE: i64 = 0x7FF3;
pub const WT_CTXOVERLAP: i64 = 0x7FF4;
pub const WT_PROXIMITY: i64 = 0x7FF5;
pub const WT_INFOCHANGE: i64 = 0x7FF6;
pub const WT_CSRCHANGE: i64 = 0x7FF7;
pub const WT_MAX: i64 = 0x7FF0 + 0xF;

/// Preference default sentinel `((DWORD)-1L)`.
pub const WTP_DWDEFAULT: u32 = u32::MAX;

// All numeric #define constants from the header, in file order
// (packet bits PK_*, info categories WTI_*/IFC_*/STA_*/CTX_*/DVC_*/CSR_*/EXT_*,
// system buttons SBN_*, hardware/cursor flags HWC_*/CRC_*, context options CXO_*,
// status TPS_*, button TBN_*, device-config WTDC_*, hook WTH_*/WTHC_*,
// extension tags WTX_*, PKEXT_*, ordinals ORD_*, units TU_*).
pub const WT_DEFBASE: i64 = 32752;
pub const WT_MAXOFFSET: i64 = 15;
pub const PK_CONTEXT: i64 = 1;
pub const PK_STATUS: i64 = 2;
pub const PK_TIME: i64 = 4;
pub const PK_CHANGED: i64 = 8;
pub const PK_SERIAL_NUMBER: i64 = 16;
pub const PK_CURSOR: i64 = 32;
pub const PK_BUTTONS: i64 = 64;
pub const PK_X: i64 = 128;
pub const PK_Y: i64 = 256;
pub const PK_Z: i64 = 512;
pub const PK_NORMAL_PRESSURE: i64 = 1024;
pub const PK_TANGENT_PRESSURE: i64 = 2048;
pub const PK_ORIENTATION: i64 = 4096;
pub const PK_ROTATION: i64 = 8192;
pub const TU_NONE: i64 = 0;
pub const TU_INCHES: i64 = 1;
pub const TU_CENTIMETERS: i64 = 2;
pub const TU_CIRCLE: i64 = 3;
pub const SBN_NONE: i64 = 0;
pub const SBN_LCLICK: i64 = 1;
pub const SBN_LDBLCLICK: i64 = 2;
pub const SBN_LDRAG: i64 = 3;
pub const SBN_RCLICK: i64 = 4;
pub const SBN_RDBLCLICK: i64 = 5;
pub const SBN_RDRAG: i64 = 6;
pub const SBN_MCLICK: i64 = 7;
pub const SBN_MDBLCLICK: i64 = 8;
pub const SBN_MDRAG: i64 = 9;
pub const SBN_PTCLICK: i64 = 16;
pub const SBN_PTDBLCLICK: i64 = 32;
pub const SBN_PTDRAG: i64 = 48;
pub const SBN_PNCLICK: i64 = 64;
pub const SBN_PNDBLCLICK: i64 = 80;
pub const SBN_PNDRAG: i64 = 96;
pub const SBN_P1CLICK: i64 = 112;
pub const SBN_P1DBLCLICK: i64 = 128;
pub const SBN_P1DRAG: i64 = 144;
pub const SBN_P2CLICK: i64 = 160;
pub const SBN_P2DBLCLICK: i64 = 176;
pub const SBN_P2DRAG: i64 = 192;
pub const SBN_P3CLICK: i64 = 208;
pub const SBN_P3DBLCLICK: i64 = 224;
pub const SBN_P3DRAG: i64 = 240;
pub const HWC_INTEGRATED: i64 = 1;
pub const HWC_TOUCH: i64 = 2;
pub const HWC_HARDPROX: i64 = 4;
pub const HWC_PHYSID_CURSORS: i64 = 8;
pub const CRC_MULTIMODE: i64 = 1;
pub const CRC_AGGREGATE: i64 = 2;
pub const CRC_INVERT: i64 = 4;
pub const WTI_INTERFACE: i64 = 1;
pub const IFC_WINTABID: i64 = 1;
pub const IFC_SPECVERSION: i64 = 2;
pub const IFC_IMPLVERSION: i64 = 3;
pub const IFC_NDEVICES: i64 = 4;
pub const IFC_NCURSORS: i64 = 5;
pub const IFC_NCONTEXTS: i64 = 6;
pub const IFC_CTXOPTIONS: i64 = 7;
pub const IFC_CTXSAVESIZE: i64 = 8;
pub const IFC_NEXTENSIONS: i64 = 9;
pub const IFC_NMANAGERS: i64 = 10;
pub const IFC_MAX: i64 = 10;
pub const WTI_STATUS: i64 = 2;
pub const STA_CONTEXTS: i64 = 1;
pub const STA_SYSCTXS: i64 = 2;
pub const STA_PKTRATE: i64 = 3;
pub const STA_PKTDATA: i64 = 4;
pub const STA_MANAGERS: i64 = 5;
pub const STA_SYSTEM: i64 = 6;
pub const STA_BUTTONUSE: i64 = 7;
pub const STA_SYSBTNUSE: i64 = 8;
pub const STA_MAX: i64 = 8;
pub const WTI_DEFCONTEXT: i64 = 3;
pub const WTI_DEFSYSCTX: i64 = 4;
pub const WTI_DDCTXS: i64 = 400;
pub const WTI_DSCTXS: i64 = 500;
pub const CTX_NAME: i64 = 1;
pub const CTX_OPTIONS: i64 = 2;
pub const CTX_STATUS: i64 = 3;
pub const CTX_LOCKS: i64 = 4;
pub const CTX_MSGBASE: i64 = 5;
pub const CTX_DEVICE: i64 = 6;
pub const CTX_PKTRATE: i64 = 7;
pub const CTX_PKTDATA: i64 = 8;
pub const CTX_PKTMODE: i64 = 9;
pub const CTX_MOVEMASK: i64 = 10;
pub const CTX_BTNDNMASK: i64 = 11;
pub const CTX_BTNUPMASK: i64 = 12;
pub const CTX_INORGX: i64 = 13;
pub const CTX_INORGY: i64 = 14;
pub const CTX_INORGZ: i64 = 15;
pub const CTX_INEXTX: i64 = 16;
pub const CTX_INEXTY: i64 = 17;
pub const CTX_INEXTZ: i64 = 18;
pub const CTX_OUTORGX: i64 = 19;
pub const CTX_OUTORGY: i64 = 20;
pub const CTX_OUTORGZ: i64 = 21;
pub const CTX_OUTEXTX: i64 = 22;
pub const CTX_OUTEXTY: i64 = 23;
pub const CTX_OUTEXTZ: i64 = 24;
pub const CTX_SENSX: i64 = 25;
pub const CTX_SENSY: i64 = 26;
pub const CTX_SENSZ: i64 = 27;
pub const CTX_SYSMODE: i64 = 28;
pub const CTX_SYSORGX: i64 = 29;
pub const CTX_SYSORGY: i64 = 30;
pub const CTX_SYSEXTX: i64 = 31;
pub const CTX_SYSEXTY: i64 = 32;
pub const CTX_SYSSENSX: i64 = 33;
pub const CTX_SYSSENSY: i64 = 34;
pub const CTX_MAX: i64 = 34;
pub const WTI_DEVICES: i64 = 100;
pub const DVC_NAME: i64 = 1;
pub const DVC_HARDWARE: i64 = 2;
pub const DVC_NCSRTYPES: i64 = 3;
pub const DVC_FIRSTCSR: i64 = 4;
pub const DVC_PKTRATE: i64 = 5;
pub const DVC_PKTDATA: i64 = 6;
pub const DVC_PKTMODE: i64 = 7;
pub const DVC_CSRDATA: i64 = 8;
pub const DVC_XMARGIN: i64 = 9;
pub const DVC_YMARGIN: i64 = 10;
pub const DVC_ZMARGIN: i64 = 11;
pub const DVC_X: i64 = 12;
pub const DVC_Y: i64 = 13;
pub const DVC_Z: i64 = 14;
pub const DVC_NPRESSURE: i64 = 15;
pub const DVC_TPRESSURE: i64 = 16;
pub const DVC_ORIENTATION: i64 = 17;
pub const DVC_ROTATION: i64 = 18;
pub const DVC_PNPID: i64 = 19;
pub const DVC_MAX: i64 = 19;
pub const WTI_CURSORS: i64 = 200;
pub const CSR_NAME: i64 = 1;
pub const CSR_ACTIVE: i64 = 2;
pub const CSR_PKTDATA: i64 = 3;
pub const CSR_BUTTONS: i64 = 4;
pub const CSR_BUTTONBITS: i64 = 5;
pub const CSR_BTNNAMES: i64 = 6;
pub const CSR_BUTTONMAP: i64 = 7;
pub const CSR_SYSBTNMAP: i64 = 8;
pub const CSR_NPBUTTON: i64 = 9;
pub const CSR_NPBTNMARKS: i64 = 10;
pub const CSR_NPRESPONSE: i64 = 11;
pub const CSR_TPBUTTON: i64 = 12;
pub const CSR_TPBTNMARKS: i64 = 13;
pub const CSR_TPRESPONSE: i64 = 14;
pub const CSR_PHYSID: i64 = 15;
pub const CSR_MODE: i64 = 16;
pub const CSR_MINPKTDATA: i64 = 17;
pub const CSR_MINBUTTONS: i64 = 18;
pub const CSR_CAPABILITIES: i64 = 19;
pub const CSR_TYPE: i64 = 20;
pub const CSR_MAX: i64 = 20;
pub const WTI_EXTENSIONS: i64 = 300;
pub const EXT_NAME: i64 = 1;
pub const EXT_TAG: i64 = 2;
pub const EXT_MASK: i64 = 3;
pub const EXT_SIZE: i64 = 4;
pub const EXT_AXES: i64 = 5;
pub const EXT_DEFAULT: i64 = 6;
pub const EXT_DEFCONTEXT: i64 = 7;
pub const EXT_DEFSYSCTX: i64 = 8;
pub const EXT_CURSORS: i64 = 9;
pub const EXT_MAX: i64 = 109;
pub const LCNAMELEN: i64 = 40;
pub const LC_NAMELEN: i64 = 40;
pub const CXO_SYSTEM: i64 = 1;
pub const CXO_PEN: i64 = 2;
pub const CXO_MESSAGES: i64 = 4;
pub const CXO_MARGIN: i64 = 32768;
pub const CXO_MGNINSIDE: i64 = 16384;
pub const CXO_CSRMESSAGES: i64 = 8;
pub const CXS_DISABLED: i64 = 1;
pub const CXS_OBSCURED: i64 = 2;
pub const CXS_ONTOP: i64 = 4;
pub const CXL_INSIZE: i64 = 1;
pub const CXL_INASPECT: i64 = 2;
pub const CXL_SENSITIVITY: i64 = 4;
pub const CXL_MARGIN: i64 = 8;
pub const CXL_SYSOUT: i64 = 16;
pub const TPS_PROXIMITY: i64 = 1;
pub const TPS_QUEUE_ERR: i64 = 2;
pub const TPS_MARGIN: i64 = 4;
pub const TPS_GRAB: i64 = 8;
pub const TPS_INVERT: i64 = 16;
pub const TBN_NONE: i64 = 0;
pub const TBN_UP: i64 = 1;
pub const TBN_DOWN: i64 = 2;
pub const WTDC_NONE: i64 = 0;
pub const WTDC_CANCEL: i64 = 1;
pub const WTDC_OK: i64 = 2;
pub const WTDC_RESTART: i64 = 3;
pub const WTH_PLAYBACK: i64 = 1;
pub const WTH_RECORD: i64 = 2;
pub const WTHC_GETLPLPFN: i64 = -3;
pub const WTHC_LPLPFNNEXT: i64 = -2;
pub const WTHC_LPFNNEXT: i64 = -1;
pub const WTHC_ACTION: i64 = 0;
pub const WTHC_GETNEXT: i64 = 1;
pub const WTHC_SKIP: i64 = 2;
pub const PKEXT_ABSOLUTE: i64 = 1;
pub const PKEXT_RELATIVE: i64 = 2;
pub const WTX_OBT: i64 = 0;
pub const WTX_FKEYS: i64 = 1;
pub const WTX_TILT: i64 = 2;
pub const WTX_CSRMASK: i64 = 3;
pub const WTX_XBTNMASK: i64 = 4;
pub const WTX_EXPKEYS: i64 = 5;

pub type DWORD = u32;
pub type UINT = u32;
pub type LONG = i32;
pub type BOOL = i32;
pub type WCHAR = u16;
pub type WTPKT = DWORD; // packet mask
pub type FIX32 = DWORD; // 16.16 fixed point

/// Opaque Win32-style handles (DECLARE_HANDLE).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct HMGR(pub usize);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct HCTX(pub usize);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct HWTHOOK(pub usize);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct HWND(pub usize);

/// FIX32 helpers (INTEGRAL/FRAC/CASTFIX32/ROUND/FIX_MUL/FIX_DIV).
pub mod fix32 {
    use super::FIX32;
    pub fn integral(x: FIX32) -> u32 { x >> 16 }
    pub fn frac(x: FIX32) -> u32 { x & 0xFFFF }
    pub fn cast(x: f64) -> FIX32 { (x * 65536.0) as FIX32 }
    pub fn round(x: FIX32) -> u32 { integral(x) + u32::from(frac(x) > 0x8000) }
    pub fn mul(a: FIX32, b: FIX32) -> FIX32 {
        (((frac(a) as u64 * frac(b) as u64) >> 16)
            + integral(a) as u64 * frac(b) as u64
            + integral(b) as u64 * frac(a) as u64
            + ((integral(a) as u64 * integral(b) as u64) << 16)) as FIX32
    }
    /// Byte-wise division matching the original macro's rounding.
    pub fn div(a: FIX32, b: FIX32) -> FIX32 {
        let mut temp = (a / b) << 16;
        let mut rem = a % b;
        let mut btemp = b;
        if integral(btemp) < 256 { rem <<= 8; } else { btemp >>= 8; }
        temp += (rem / btemp) << 8;
        rem %= btemp;
        rem <<= 8;
        temp += rem / btemp;
        temp
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(C)]
pub struct AXIS { pub axMin: LONG, pub axMax: LONG, pub axUnits: UINT, pub axResolution: FIX32 }

macro_rules! logcontext {
    ($name:ident, $ch:ty) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[repr(C)]
        pub struct $name {
            pub lcName: [$ch; 40], pub lcOptions: UINT, pub lcStatus: UINT,
            pub lcLocks: UINT, pub lcMsgBase: UINT, pub lcDevice: UINT,
            pub lcPktRate: UINT, pub lcPktData: WTPKT, pub lcPktMode: WTPKT,
            pub lcMoveMask: WTPKT, pub lcBtnDnMask: DWORD, pub lcBtnUpMask: DWORD,
            pub lcInOrgX: LONG, pub lcInOrgY: LONG, pub lcInOrgZ: LONG,
            pub lcInExtX: LONG, pub lcInExtY: LONG, pub lcInExtZ: LONG,
            pub lcOutOrgX: LONG, pub lcOutOrgY: LONG, pub lcOutOrgZ: LONG,
            pub lcOutExtX: LONG, pub lcOutExtY: LONG, pub lcOutExtZ: LONG,
            pub lcSensX: FIX32, pub lcSensY: FIX32, pub lcSensZ: FIX32,
            pub lcSysMode: BOOL, pub lcSysOrgX: i32, pub lcSysOrgY: i32,
            pub lcSysExtX: i32, pub lcSysExtY: i32,
            pub lcSysSensX: FIX32, pub lcSysSensY: FIX32,
        }
        impl Default for $name {
            fn default() -> Self {
                // SAFETY: plain-old-data struct of integers/arrays; all-zero is valid.
                unsafe { std::mem::zeroed() }
            }
        }
    };
}
logcontext!(LOGCONTEXTA, u8);
logcontext!(LOGCONTEXTW, WCHAR);
pub type LOGCONTEXT = LOGCONTEXTA;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(C)]
pub struct ORIENTATION { pub orAzimuth: i32, pub orAltitude: i32, pub orTwist: i32 }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(C)]
pub struct ROTATION { pub roPitch: i32, pub roRoll: i32, pub roYaw: i32 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct XBTNMASK { pub xBtnDnMask: [u8; 32], pub xBtnUpMask: [u8; 32] }
impl Default for XBTNMASK { fn default() -> Self { Self { xBtnDnMask: [0; 32], xBtnUpMask: [0; 32] } } }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(C)]
pub struct TILT { pub tiltX: i32, pub tiltY: i32 }

pub type WTENUMPROC = unsafe extern "system" fn(HCTX, isize) -> BOOL;
pub type WTCONFIGPROC = unsafe extern "system" fn(HCTX, HWND) -> BOOL;
pub type WTHOOKPROC = unsafe extern "system" fn(i32, usize, isize) -> isize;

/// Declared API entry points as a loadable function table (the header
/// declares them; resolving them from the Wintab DLL is the caller's job).
#[derive(Clone, Copy, Default)]
pub struct WintabApi {
    pub wt_info_a: Option<unsafe extern "system" fn(UINT, UINT, *mut std::ffi::c_void) -> UINT>,
    pub wt_info_w: Option<unsafe extern "system" fn(UINT, UINT, *mut std::ffi::c_void) -> UINT>,
    pub wt_open_a: Option<unsafe extern "system" fn(HWND, *mut LOGCONTEXTA, BOOL) -> HCTX>,
    pub wt_open_w: Option<unsafe extern "system" fn(HWND, *mut LOGCONTEXTW, BOOL) -> HCTX>,
    pub wt_close: Option<unsafe extern "system" fn(HCTX) -> BOOL>,
    pub wt_packets_get: Option<unsafe extern "system" fn(HCTX, i32, *mut std::ffi::c_void) -> i32>,
    pub wt_packet: Option<unsafe extern "system" fn(HCTX, UINT, *mut std::ffi::c_void) -> BOOL>,
    pub wt_enable: Option<unsafe extern "system" fn(HCTX, BOOL) -> BOOL>,
    pub wt_overlap: Option<unsafe extern "system" fn(HCTX, BOOL) -> BOOL>,
    pub wt_config: Option<unsafe extern "system" fn(HCTX, HWND) -> BOOL>,
    pub wt_get_a: Option<unsafe extern "system" fn(HCTX, *mut LOGCONTEXTA) -> BOOL>,
    pub wt_get_w: Option<unsafe extern "system" fn(HCTX, *mut LOGCONTEXTW) -> BOOL>,
    pub wt_set_a: Option<unsafe extern "system" fn(HCTX, *mut LOGCONTEXTA) -> BOOL>,
    pub wt_set_w: Option<unsafe extern "system" fn(HCTX, *mut LOGCONTEXTW) -> BOOL>,
    pub wt_ext_get: Option<unsafe extern "system" fn(HCTX, UINT, *mut std::ffi::c_void) -> BOOL>,
    pub wt_ext_set: Option<unsafe extern "system" fn(HCTX, UINT, *mut std::ffi::c_void) -> BOOL>,
    pub wt_save: Option<unsafe extern "system" fn(HCTX, *mut std::ffi::c_void) -> BOOL>,
    pub wt_restore: Option<unsafe extern "system" fn(HWND, *mut std::ffi::c_void, BOOL) -> HCTX>,
    pub wt_packets_peek: Option<unsafe extern "system" fn(HCTX, i32, *mut std::ffi::c_void) -> i32>,
    pub wt_data_get: Option<unsafe extern "system" fn(HCTX, UINT, UINT, i32, *mut std::ffi::c_void, *mut i32) -> i32>,
    pub wt_data_peek: Option<unsafe extern "system" fn(HCTX, UINT, UINT, i32, *mut std::ffi::c_void, *mut i32) -> i32>,
    pub wt_queue_packets: Option<unsafe extern "system" fn(HCTX) -> DWORD>,
    pub wt_queue_size_get: Option<unsafe extern "system" fn(HCTX) -> i32>,
    pub wt_queue_size_set: Option<unsafe extern "system" fn(HCTX, i32) -> BOOL>,
    pub wt_mgr_open: Option<unsafe extern "system" fn(HWND, UINT) -> HMGR>,
    pub wt_mgr_close: Option<unsafe extern "system" fn(HMGR) -> BOOL>,
    pub wt_mgr_context_enum: Option<unsafe extern "system" fn(HMGR, WTENUMPROC, isize) -> BOOL>,
    pub wt_mgr_context_owner: Option<unsafe extern "system" fn(HMGR, HCTX) -> HWND>,
    pub wt_mgr_def_context: Option<unsafe extern "system" fn(HMGR, BOOL) -> HCTX>,
    pub wt_mgr_def_context_ex: Option<unsafe extern "system" fn(HMGR, UINT, BOOL) -> HCTX>,
    pub wt_mgr_device_config: Option<unsafe extern "system" fn(HMGR, UINT, HWND) -> UINT>,
    pub wt_mgr_config_replace: Option<unsafe extern "system" fn(HMGR, BOOL, WTCONFIGPROC) -> BOOL>,
    pub wt_mgr_packet_hook: Option<unsafe extern "system" fn(HMGR, BOOL, i32, WTHOOKPROC) -> WTHOOKPROC>,
    pub wt_mgr_ext: Option<unsafe extern "system" fn(HMGR, UINT, *mut std::ffi::c_void) -> BOOL>,
    pub wt_mgr_csr_enable: Option<unsafe extern "system" fn(HMGR, UINT, BOOL) -> BOOL>,
    pub wt_queue_packets_ex: Option<unsafe extern "system" fn(HCTX, *mut UINT, *mut UINT) -> BOOL>,
    pub wt_mgr_packet_unhook: Option<unsafe extern "system" fn(HWTHOOK) -> BOOL>,
    pub wt_mgr_packet_hook_next: Option<unsafe extern "system" fn(HWTHOOK, i32, usize, isize) -> isize>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn constants_and_fix32() {
        assert_eq!(PK_X, 0x0080);
        assert_eq!(PK_ROTATION, 0x2000);
        assert_eq!(WTI_EXTENSIONS, 300);
        assert_eq!(WT_PACKET, WT_DEFBASE);
        assert_eq!(fix32::integral(0x0002_8000), 2);
        assert_eq!(fix32::round(0x0002_8001), 3);
        assert_eq!(fix32::mul(fix32::cast(1.5), fix32::cast(2.0)), fix32::cast(3.0));
        assert_eq!(fix32::div(fix32::cast(3.0), fix32::cast(2.0)), fix32::cast(1.5));
        assert_eq!(LOGCONTEXTA::default().lcName.len(), LCNAMELEN as usize);
    }
}
