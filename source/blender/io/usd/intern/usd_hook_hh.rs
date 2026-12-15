//! Rust counterpart of upstream `usd_hook.hh`: declarations for invoking
//! registered USD import/export hook classes.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_hook.hh";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written";

use std::collections::BTreeMap;

/// Hook callback names recognized upstream.
pub const HOOK_ON_EXPORT: &str = "on_export";
pub const HOOK_ON_MATERIAL_EXPORT: &str = "on_material_export";
pub const HOOK_ON_IMPORT: &str = "on_import";
pub const HOOK_MATERIAL_IMPORT_POLL: &str = "material_import_poll";
pub const HOOK_ON_MATERIAL_IMPORT: &str = "on_material_import";

/// A registered hook class, modeled by the callbacks it defines. Each
/// callback returns `Ok(bool)` or an error message standing in for a
/// Python exception.
#[derive(Default)]
pub struct UsdHook {
    pub idname: String,
    pub name: String,
    pub on_export: Option<Box<dyn Fn(&SceneExportContext) -> Result<bool, String>>>,
    pub on_material_export:
        Option<Box<dyn Fn(&MaterialExportContext, &str, &str) -> Result<bool, String>>>,
    pub on_import: Option<Box<dyn Fn(&SceneImportContext) -> Result<bool, String>>>,
    pub material_import_poll:
        Option<Box<dyn Fn(&MaterialImportContext, &str) -> Result<bool, String>>>,
    pub on_material_import:
        Option<Box<dyn Fn(&MaterialImportContext, &str, &str) -> Result<bool, String>>>,
}

impl UsdHook {
    pub fn new(idname: &str, name: &str) -> Self {
        Self { idname: idname.into(), name: name.into(), ..Default::default() }
    }
    pub fn defines(&self, function_name: &str) -> bool {
        match function_name {
            HOOK_ON_EXPORT => self.on_export.is_some(),
            HOOK_ON_MATERIAL_EXPORT => self.on_material_export.is_some(),
            HOOK_ON_IMPORT => self.on_import.is_some(),
            HOOK_MATERIAL_IMPORT_POLL => self.material_import_poll.is_some(),
            HOOK_ON_MATERIAL_IMPORT => self.on_material_import.is_some(),
            _ => false,
        }
    }
}

/// Prim path -> Blender ID names, as handed to scene hooks.
pub type PrimMap = BTreeMap<String, Vec<String>>;

#[derive(Debug, Clone, Default)]
pub struct SceneExportContext {
    pub stage_path: String,
    pub depsgraph_id: String,
    pub prim_map: PrimMap,
}

#[derive(Debug, Clone, Default)]
pub struct SceneImportContext {
    pub stage_path: String,
    pub prim_map: PrimMap,
}

#[derive(Debug, Clone, Default)]
pub struct MaterialExportContext {
    pub stage_path: String,
    pub export_textures: bool,
    pub overwrite_textures: bool,
}

#[derive(Debug, Clone, Default)]
pub struct MaterialImportContext {
    pub stage_path: String,
    /// 0 = none, 1 = pack, 2 = copy (TexImportMode).
    pub import_textures_mode: i32,
    pub import_textures_dir: String,
    /// 0 = use existing, 1 = overwrite (TexNameCollisionMode).
    pub tex_name_collision_mode: i32,
}

/// Report sink standing in for `ReportList`.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Reports {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Interface declared by the upstream header; body in the `_cc` counterpart.
pub trait HookDispatch {
    fn register_hook_converters(&mut self);
    fn call_export_hooks(&mut self, ctx: &SceneExportContext, reports: &mut Reports);
    fn call_material_export_hooks(
        &mut self,
        ctx: &MaterialExportContext,
        material_name: &str,
        usd_material_path: &str,
        reports: &mut Reports,
    );
    fn call_import_hooks(&mut self, ctx: &SceneImportContext, reports: &mut Reports);
    fn have_material_import_hook(
        &mut self,
        ctx: &MaterialImportContext,
        usd_material_path: &str,
        reports: &mut Reports,
    ) -> bool;
    fn call_material_import_hooks(
        &mut self,
        ctx: &MaterialImportContext,
        material_name: &str,
        usd_material_path: &str,
        reports: &mut Reports,
    ) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defines_checks_callbacks() {
        let mut hook = UsdHook::new("MY_HOOK", "My Hook");
        assert!(!hook.defines(HOOK_ON_EXPORT));
        hook.on_export = Some(Box::new(|_| Ok(true)));
        assert!(hook.defines(HOOK_ON_EXPORT));
        assert!(!hook.defines("nonsense"));
    }
}
