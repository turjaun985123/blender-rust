//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_shader_fx.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Shader effect (grease-pencil FX) type registry. Omissions: DNA
//! ShaderFxData storage and panel registration internals.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_shader_fx.hh";
pub const ORIGINAL_LINES: u32 = 188;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShaderFxTypeType { #[default] NoneType, GpencilType }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShaderFxTypeFlag(pub u32);
impl ShaderFxTypeFlag {
    pub const SUPPORTS_EDITMODE: Self = Self(1 << 0);
    pub const ENABLE_IN_EDITMODE: Self = Self(1 << 2);
    pub const SINGLE: Self = Self(1 << 4);
    pub const NO_USER_ADD: Self = Self(1 << 5);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
}
pub const SHADERFX_TYPE_PANEL_PREFIX: &str = "FX_PT_";
/// eShaderFxMode bits referenced by the ACTIVE/EDIT macros.
pub const SHADER_FX_MODE_REALTIME: i32 = 1 << 0;
pub const SHADER_FX_MODE_RENDER: i32 = 1 << 1;
pub const SHADER_FX_MODE_EDITMODE: i32 = 1 << 2;
pub fn shader_fx_active(mode: i32, is_render: bool) -> bool {
    (mode & SHADER_FX_MODE_REALTIME != 0 && !is_render)
        || (mode & SHADER_FX_MODE_RENDER != 0 && is_render)
}
pub fn shader_fx_edit(mode: i32, is_edit: bool) -> bool {
    mode & SHADER_FX_MODE_EDITMODE == 0 && is_edit
}
#[derive(Clone, Debug, Default)]
pub struct ShaderFxData {
    pub name: String, pub fx_type: i32, pub mode: i32,
    pub depends_on_time: bool, pub disabled: bool,
}
#[derive(Clone, Debug, Default)]
pub struct ShaderFxTypeInfo {
    pub name: String, pub struct_name: String, pub struct_size: i32,
    pub kind: ShaderFxTypeType, pub flags: ShaderFxTypeFlag,
    pub hooks: Vec<&'static str>,
}
impl ShaderFxTypeInfo {
    pub fn panel_id(&self) -> String { format!("{SHADERFX_TYPE_PANEL_PREFIX}{}", self.struct_name) }
}
#[derive(Default)]
pub struct ShaderFxRegistry { infos: Vec<(i32, ShaderFxTypeInfo)> }
impl ShaderFxRegistry {
    pub fn register(&mut self, fx_type: i32, info: ShaderFxTypeInfo) { self.infos.push((fx_type, info)); }
    pub fn get_info(&self, fx_type: i32) -> Option<&ShaderFxTypeInfo> {
        self.infos.iter().find(|(t, _)| *t == fx_type).map(|(_, i)| i)
    }
    pub fn new_fx(&self, fx_type: i32) -> Option<ShaderFxData> {
        self.get_info(fx_type).map(|info| ShaderFxData {
            name: info.name.clone(), fx_type, ..Default::default() })
    }
}
pub fn find_by_type<'a>(list: &'a [ShaderFxData], fx_type: i32) -> Option<&'a ShaderFxData> {
    list.iter().find(|f| f.fx_type == fx_type)
}
pub fn find_by_name<'a>(list: &'a [ShaderFxData], name: &str) -> Option<&'a ShaderFxData> {
    list.iter().find(|f| f.name == name)
}
pub fn has_gpencil(list: &[ShaderFxData], reg: &ShaderFxRegistry) -> bool {
    list.iter().any(|f| reg.get_info(f.fx_type)
        .map(|i| i.kind == ShaderFxTypeType::GpencilType).unwrap_or(false))
}
pub fn depends_on_time(list: &[ShaderFxData]) -> bool { list.iter().any(|f| f.depends_on_time) }
/// Make `fx`'s name unique within `list` by numeric suffix (`.001`, ...).
pub fn unique_name(list: &[ShaderFxData], fx: &mut ShaderFxData) {
    if !list.iter().any(|f| f.name == fx.name) { return; }
    let base = fx.name.clone();
    for i in 1..1000 {
        let cand = format!("{base}.{i:03}");
        if !list.iter().any(|f| f.name == cand) { fx.name = cand; return; }
    }
}
pub fn copy_list(src: &[ShaderFxData]) -> Vec<ShaderFxData> { src.to_vec() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn unique_and_find() {
        let list = vec![ShaderFxData { name: "Blur".into(), fx_type: 1, ..Default::default() }];
        let mut fx = ShaderFxData { name: "Blur".into(), fx_type: 1, ..Default::default() };
        unique_name(&list, &mut fx);
        assert_eq!(fx.name, "Blur.001");
        assert!(find_by_name(&list, "Blur").is_some());
        assert!(shader_fx_edit(0, true) && !shader_fx_edit(SHADER_FX_MODE_EDITMODE, true));
    }
}
