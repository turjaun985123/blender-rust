//! Rust port of upstream Blender file `source/blender/shader_fx/FX_shader_types.hh` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/shader_fx/FX_shader_types.hh";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written";


/// eShaderFxType values relevant to registration order (None first).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum ShaderFxType {
    None = 0, Blur, Colorize, Flip, Glow, Pixel, Rim, Shadow, Swirl, Wave,
}
pub const NUM_SHADER_FX_TYPES: usize = 10;

/// Which ShaderFxTypeInfo callbacks a type provides (None = nullptr upstream).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FxCallbacks {
    pub copy_data: bool, pub init_data: bool, pub free_data: bool,
    pub is_disabled: bool, pub update_depsgraph: bool, pub depends_on_time: bool,
    pub foreach_id_link: bool, pub foreach_working_space_color: bool,
    pub panel_register: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShaderFxTypeInfo {
    pub name: &'static str,
    pub struct_name: &'static str,
    pub fx_type: ShaderFxType,
    pub is_gpencil_type: bool, // type == eShaderFxType_GpencilType for all effects here
    pub flags: u32,
    pub callbacks: FxCallbacks,
}

/// Extern type-info symbols declared upstream, in declaration order.
pub const DECLARED_TYPE_INFOS: [&str; 10] = [
    "shaderfx_Type_None", "shaderfx_Type_Blur", "shaderfx_Type_Colorize",
    "shaderfx_Type_Flip", "shaderfx_Type_Glow", "shaderfx_Type_Pixel",
    "shaderfx_Type_Rim", "shaderfx_Type_Shadow", "shaderfx_Type_Swirl",
    "shaderfx_Type_Wave",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn order() {
        assert_eq!(ShaderFxType::Wave as usize, 9);
        assert_eq!(DECLARED_TYPE_INFOS.len(), NUM_SHADER_FX_TYPES);
    }
}
