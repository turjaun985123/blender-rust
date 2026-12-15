//! Packet structure generator: fields selected by a PACKETDATA mask, pressure signedness by PACKETMODE.
//! Write-only conversion; unverified (no build per standing orders).

pub const ORIGINAL_PATH: &str = "extern/wintab/include/pktdef.h";
pub const ORIGINAL_LINES: u32 = 236;
pub const STATUS: &str = "written";


#![allow(non_camel_case_types, non_snake_case)]

// Packet-data bits (from wintab.h, duplicated so this file is standalone).
pub const PK_CONTEXT: u32 = 0x0001;
pub const PK_STATUS: u32 = 0x0002;
pub const PK_TIME: u32 = 0x0004;
pub const PK_CHANGED: u32 = 0x0008;
pub const PK_SERIAL_NUMBER: u32 = 0x0010;
pub const PK_CURSOR: u32 = 0x0020;
pub const PK_BUTTONS: u32 = 0x0040;
pub const PK_X: u32 = 0x0080;
pub const PK_Y: u32 = 0x0100;
pub const PK_Z: u32 = 0x0200;
pub const PK_NORMAL_PRESSURE: u32 = 0x0400;
pub const PK_TANGENT_PRESSURE: u32 = 0x0800;
pub const PK_ORIENTATION: u32 = 0x1000;
pub const PK_ROTATION: u32 = 0x2000;
pub const PKEXT_ABSOLUTE: u32 = 1;
pub const PKEXT_RELATIVE: u32 = 2;
pub const WTI_EXTENSIONS: u32 = 300;
pub const EXT_TAG: u32 = 2;

pub type HCTX = usize;
pub type WTPKT = u32;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(C)]
pub struct ORIENTATION { pub orAzimuth: i32, pub orAltitude: i32, pub orTwist: i32 }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(C)]
pub struct ROTATION { pub roPitch: i32, pub roRoll: i32, pub roYaw: i32 }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(C)]
pub struct TILT { pub tiltX: i32, pub tiltY: i32 }

/// Full packet with every field the generator can emit, in original
/// field order. `DATA`/`MODE` are the PACKETDATA/PACKETMODE masks;
/// fields whose bit is clear in `DATA` are simply unused (the C version
/// omits them at preprocessing time — see `wire_size` for the packed
/// size the C struct would have, and `define_packet!` for named types).
/// Pressure is stored signed; in absolute mode values are the unsigned
/// reading reinterpreted, exactly the bits the C union of layouts sees.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(C)]
pub struct Packet<const DATA: u32, const MODE: u32> {
    pub pkContext: HCTX,
    pub pkStatus: u32,
    pub pkTime: u32,
    pub pkChanged: WTPKT,
    pub pkSerialNumber: u32,
    pub pkCursor: u32,
    pub pkButtons: u32,
    pub pkX: i32,
    pub pkY: i32,
    pub pkZ: i32,
    pub pkNormalPressure: i32,
    pub pkTangentPressure: i32,
    pub pkOrientation: ORIENTATION,
    pub pkRotation: ROTATION,
    pub pkFKeys: u32,
    pub pkTilt: TILT,
    pub pkExpKeys: [u16; 4],
}

impl<const DATA: u32, const MODE: u32> Packet<DATA, MODE> {
    pub const fn has(bit: u32) -> bool { DATA & bit != 0 }
    /// True when a pressure field is relative (signed) per PACKETMODE.
    pub const fn pressure_relative(bit: u32) -> bool { MODE & bit != 0 }
    /// Packed byte size of the C struct generated for `DATA`
    /// (extension fields excluded; add them via `ext_wire_size`).
    pub const fn wire_size() -> usize {
        let mut n = 0;
        let bits = [PK_CONTEXT, PK_STATUS, PK_TIME, PK_CHANGED, PK_SERIAL_NUMBER,
                    PK_CURSOR, PK_BUTTONS, PK_X, PK_Y, PK_Z,
                    PK_NORMAL_PRESSURE, PK_TANGENT_PRESSURE];
        let mut i = 0;
        while i < bits.len() { if Self::has(bits[i]) { n += 4; } i += 1; }
        if Self::has(PK_ORIENTATION) { n += 12; }
        if Self::has(PK_ROTATION) { n += 12; }
        n
    }
    pub const fn ext_wire_size(fkeys: bool, tilt: bool, expkeys: bool) -> usize {
        (if fkeys { 4 } else { 0 }) + (if tilt { 8 } else { 0 })
            + (if expkeys { 8 } else { 0 })
    }
}

/// Generate a named packet type, the Rust analogue of defining
/// PACKETNAME/PACKETDATA/PACKETMODE and including the header again:
/// `define_packet!(MoePacket, PK_X | PK_Y | PK_BUTTONS, PK_BUTTONS);`
#[macro_export]
macro_rules! define_packet {
    ($name:ident, $data:expr, $mode:expr) => {
        pub type $name = Packet<{ $data }, { $mode }>;
    };
}

/// ScanExts from the header's example: find the category offset of the
/// extension whose EXT_TAG equals `tag`, given a WTInfo-like probe that
/// returns the tag at `WTI_EXTENSIONS + i` or None past the end.
/// Returns 0xFFFF when not found, as the original does.
pub fn scan_exts(tag: u32, mut probe: impl FnMut(u32) -> Option<u32>) -> u32 {
    let mut i = 0u32;
    while let Some(found) = probe(WTI_EXTENSIONS + i) {
        if found == tag { return i; }
        i += 1;
    }
    0xFFFF
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn packet_masks() {
        type P = Packet<{ PK_X | PK_Y | PK_BUTTONS }, { PK_BUTTONS }>;
        assert_eq!(P::wire_size(), 12);
        assert!(P::has(PK_X) && !P::has(PK_Z));
        assert!(!P::pressure_relative(PK_NORMAL_PRESSURE));
        type Q = Packet<{ PK_NORMAL_PRESSURE | PK_ORIENTATION }, { PK_NORMAL_PRESSURE }>;
        assert_eq!(Q::wire_size(), 16);
        assert!(Q::pressure_relative(PK_NORMAL_PRESSURE));
        assert_eq!(P::ext_wire_size(true, true, true), 20);
    }
    #[test] fn scan() {
        let tags = [10u32, 20, 30];
        assert_eq!(scan_exts(20, |c| tags.get((c - WTI_EXTENSIONS) as usize).copied()), 1);
        assert_eq!(scan_exts(99, |c| tags.get((c - WTI_EXTENSIONS) as usize).copied()), 0xFFFF);
    }
}
