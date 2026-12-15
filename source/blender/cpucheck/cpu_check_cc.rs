//! Rust port of upstream Blender file `source/blender/cpucheck/cpu_check.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/cpucheck/cpu_check.cc";
pub const ORIGINAL_LINES: u32 = 140;
pub const STATUS: &str = "written-partial: CPUID instruction, Windows registry/MessageBox/IsProcessorFeaturePresent and constructor/DllMain entry recorded as actions; feature logic implemented";


/// One CPUID result: [eax, ebx, ecx, edx]. Host executes the instruction.
pub type CpuidResult = [i32; 4];

pub const LEAF_MAX_BASIC: i32 = 0;
pub const LEAF_FEATURES: i32 = 1;
pub const LEAF_MAX_EXTENDED: i32 = 0x8000_0000u32 as i32;
pub const LEAF_BRAND: [i32; 3] = [0x8000_0002u32 as i32, 0x8000_0003u32 as i32, 0x8000_0004u32 as i32];
pub const SSE42_ECX_BIT: u32 = 20;

/// cpu_supports_sse42 from the two CPUID reads (max leaf, then leaf 1 ECX bit 20).
pub fn cpu_supports_sse42(max_leaf: i32, leaf1: CpuidResult) -> bool {
    max_leaf >= 1 && (leaf1[2] & (1i32 << SSE42_ECX_BIT)) != 0
}

/// Brand string from leaves 0x80000002..4, leading spaces trimmed; None if unsupported.
pub fn cpu_brand_string(max_extended: i32, leaves: [CpuidResult; 3]) -> Option<String> {
    if max_extended < LEAF_BRAND[2] { return None; }
    let mut buf = [0u8; 49];
    for (i, leaf) in leaves.iter().enumerate() {
        for (j, reg) in leaf.iter().enumerate() {
            buf[i * 16 + j * 4..i * 16 + j * 4 + 4].copy_from_slice(&reg.to_le_bytes());
        }
    }
    let s = String::from_utf8_lossy(&buf);
    Some(s.trim_start_matches(' ').trim_end_matches('\0').to_string())
}

pub const ARM_REGISTRY_KEY: &str = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0";
pub const ARM_REGISTRY_VALUE: &str = "ProcessorNameString";
pub const PF_ARM_V81_ATOMIC: u32 = 34; // PF_ARM_V81_ATOMIC_INSTRUCTIONS_AVAILABLE
pub const PF_ARM_V82_DP: u32 = 43;     // PF_ARM_V82_DP_INSTRUCTIONS_AVAILABLE

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch { X64, Arm64, Other }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Cpuid { leaf: i32 },
    ReadRegistryBrand,                 // RegGetValueA (ARM64 Windows)
    IsProcessorFeaturePresent(u32),
    MessageBoxError { title: String, body: &'static str },
    PrintError { text: String },
    Exit(i32),
}

pub const SSE42_MESSAGE: &str = "Blender requires a CPU with SSE42 support.";
pub const ARM_MESSAGE: &str =
    "Blender requires an ARMv8.2 CPU with LSE atomics and dot product support.";

/// Windows check (DllMain DLL_PROCESS_ATTACH -> cpu_check_win32).
pub fn cpu_check_win32(arch: Arch, sse42: bool, arm_features: (bool, bool),
                       brand: Option<&str>) -> Vec<Action> {
    let title = format!("Unsupported CPU - {}", brand.unwrap_or(""));
    match arch {
        Arch::X64 if !sse42 => vec![
            Action::MessageBoxError { title, body: SSE42_MESSAGE }, Action::Exit(-1)],
        // FP16 deliberately unchecked: older Windows reports it absent.
        Arch::Arm64 if !(arm_features.0 && arm_features.1) => vec![
            Action::IsProcessorFeaturePresent(PF_ARM_V81_ATOMIC),
            Action::IsProcessorFeaturePresent(PF_ARM_V82_DP),
            Action::MessageBoxError { title, body: ARM_MESSAGE }, Action::Exit(-1)],
        _ => vec![],
    }
}

/// Non-MSVC constructor check (x86_64 only).
pub fn cpu_check_constructor(arch: Arch, sse42: bool, brand: Option<&str>) -> Vec<Action> {
    if arch == Arch::X64 && !sse42 {
        vec![Action::PrintError {
                text: format!("Unsupported CPU - {}\n{SSE42_MESSAGE}", brand.unwrap_or("")) },
             Action::Exit(-1)]
    } else { vec![] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sse42_bit() {
        assert!(cpu_supports_sse42(1, [0, 0, 1 << 20, 0]));
        assert!(!cpu_supports_sse42(0, [0, 0, 1 << 20, 0]));
        assert!(!cpu_supports_sse42(7, [0, 0, 0, 0]));
    }
    #[test] fn brand_trim() {
        let leaf = |s: &str| { let mut r = [0i32; 4];
            for (i, c) in s.as_bytes().chunks(4).enumerate() {
                let mut b = [0u8; 4]; b[..c.len()].copy_from_slice(c); r[i] = i32::from_le_bytes(b); } r };
        let brand = cpu_brand_string(LEAF_BRAND[2],
            [leaf("  AMD Ryzen"), leaf(" 5 PRO"), leaf("")]).unwrap();
        assert!(brand.starts_with("AMD Ryzen"));
        assert_eq!(cpu_brand_string(0, [[0; 4]; 3]), None);
    }
    #[test] fn checks() {
        assert!(cpu_check_win32(Arch::X64, true, (false, false), None).is_empty());
        assert_eq!(cpu_check_win32(Arch::Arm64, false, (true, false), Some("X")).last(),
                   Some(&Action::Exit(-1)));
        assert!(cpu_check_constructor(Arch::Other, false, None).is_empty());
    }
}
