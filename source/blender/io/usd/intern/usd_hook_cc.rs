//! Rust counterpart of upstream `usd_hook.cc`: hook registry, context
//! records handed to hooks, and the invokers for each hook function.
//! Python callbacks are modeled as Rust closures returning
//! `Result<bool, String>`; an `Err` stands in for a Python exception.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_hook.cc";
pub const ORIGINAL_LINES: u32 = 684;
pub const STATUS: &str =
    "written-partial: Python/boost::python invocation and RNA pointer conversion substituted by closures and name records";

use std::collections::BTreeMap;

pub const HOOK_ON_EXPORT: &str = "on_export";
pub const HOOK_ON_MATERIAL_EXPORT: &str = "on_material_export";
pub const HOOK_ON_IMPORT: &str = "on_import";
pub const HOOK_MATERIAL_IMPORT_POLL: &str = "material_import_poll";
pub const HOOK_ON_MATERIAL_IMPORT: &str = "on_material_import";

pub type PrimMap = BTreeMap<String, Vec<String>>;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneExportContext {
    pub stage_path: String,
    pub depsgraph_id: String,
    pub prim_map: PrimMap,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneImportContext {
    pub stage_path: String,
    pub prim_map: PrimMap,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaterialExportContext {
    pub stage_path: String,
    pub export_textures: bool,
    pub overwrite_textures: bool,
    /// Image name -> exported asset path (empty on error), filled by the
    /// caller's texture exporter.
    pub texture_asset_paths: BTreeMap<String, String>,
}

impl MaterialExportContext {
    /// Asset path for a texture image; empty for non-images/errors.
    pub fn export_texture(&self, image_name: Option<&str>, is_image: bool) -> String {
        if !is_image {
            return String::new();
        }
        let Some(name) = image_name else { return String::new() };
        self.texture_asset_paths.get(name).cloned().unwrap_or_default()
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaterialImportContext {
    pub stage_path: String,
    pub import_textures_mode: i32,
    pub import_textures_dir: String,
    pub tex_name_collision_mode: i32,
    /// Asset path -> imported local path, filled by the caller.
    pub imported_paths: BTreeMap<String, String>,
    /// Whether an asset needs importing (package-relative/URI).
    pub needs_import: Vec<String>,
}

pub const TEX_IMPORT_NONE: i32 = 0;
pub const TEX_IMPORT_PACK: i32 = 1;
pub const TEX_IMPORT_COPY: i32 = 2;

impl MaterialImportContext {
    /// Import a texture asset if needed; returns (path, is_temporary).
    pub fn import_texture(&self, asset_path: &str) -> (String, bool) {
        if !self.needs_import.iter().any(|p| p == asset_path) {
            return (asset_path.into(), false);
        }
        let import_path = self
            .imported_paths
            .get(asset_path)
            .cloned()
            .unwrap_or_else(|| asset_path.into());
        if import_path == asset_path {
            return (asset_path.into(), false);
        }
        (import_path, self.import_textures_mode == TEX_IMPORT_PACK)
    }
}

#[derive(Default)]
pub struct UsdHook {
    pub idname: String,
    pub name: String,
    /// Stand-in for the Python object; `None` skips invocation upstream.
    pub has_python_object: bool,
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
        Self {
            idname: idname.into(),
            name: name.into(),
            has_python_object: true,
            ..Default::default()
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Reports {
    pub errors: Vec<String>,
}

/// Hook registry plus converter-registration state.
#[derive(Default)]
pub struct HookRegistry {
    hooks: Vec<UsdHook>,
    converters_registered: bool,
}

impl HookRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.hooks.is_empty()
    }

    pub fn register_hook(&mut self, hook: UsdHook) {
        if self.find_hook_name(&hook.idname).is_some() {
            return;
        }
        self.hooks.push(hook);
    }

    pub fn unregister_hook(&mut self, idname: &str) {
        self.hooks.retain(|hook| hook.idname != idname);
    }

    pub fn find_hook_name(&self, idname: &str) -> Option<&UsdHook> {
        if self.hooks.is_empty() || idname.is_empty() {
            return None;
        }
        self.hooks.iter().find(|hook| hook.idname == idname)
    }

    /// Register type converters once, and only when hooks exist.
    pub fn register_hook_converters(&mut self) -> bool {
        if self.hooks.is_empty() || self.converters_registered {
            return self.converters_registered;
        }
        self.converters_registered = true;
        true
    }

    fn report_error(&self, hook: &UsdHook, reports: &mut Reports) {
        reports.errors.push(format!(
            "An exception occurred invoking USD hook '{}'. Please see the console for details",
            hook.name
        ));
    }

    pub fn call_export_hooks(&self, ctx: &SceneExportContext, reports: &mut Reports) {
        for hook in &self.hooks {
            if !hook.has_python_object {
                continue;
            }
            if let Some(callback) = &hook.on_export {
                if callback(ctx).is_err() {
                    self.report_error(hook, reports);
                }
            }
        }
    }

    pub fn call_material_export_hooks(
        &self,
        ctx: &MaterialExportContext,
        material_name: &str,
        usd_material_path: &str,
        reports: &mut Reports,
    ) {
        for hook in &self.hooks {
            if !hook.has_python_object {
                continue;
            }
            if let Some(callback) = &hook.on_material_export {
                if callback(ctx, material_name, usd_material_path).is_err() {
                    self.report_error(hook, reports);
                }
            }
        }
    }

    pub fn call_import_hooks(&self, ctx: &SceneImportContext, reports: &mut Reports) {
        for hook in &self.hooks {
            if !hook.has_python_object {
                continue;
            }
            if let Some(callback) = &hook.on_import {
                if callback(ctx).is_err() {
                    self.report_error(hook, reports);
                }
            }
        }
    }

    /// True if any hook claims it can convert the material. Polling
    /// stops calling further hooks once one returns true.
    pub fn have_material_import_hook(
        &self,
        ctx: &MaterialImportContext,
        usd_material_path: &str,
        reports: &mut Reports,
    ) -> bool {
        let mut result = false;
        for hook in &self.hooks {
            if result {
                break;
            }
            if !hook.has_python_object {
                continue;
            }
            if let Some(callback) = &hook.material_import_poll {
                match callback(ctx, usd_material_path) {
                    Ok(value) => result = value,
                    Err(_) => self.report_error(hook, reports),
                }
            }
        }
        result
    }

    /// True if any hook converted the material; all hooks are called.
    pub fn call_material_import_hooks(
        &self,
        ctx: &MaterialImportContext,
        material_name: &str,
        usd_material_path: &str,
        reports: &mut Reports,
    ) -> bool {
        let mut result = false;
        for hook in &self.hooks {
            if !hook.has_python_object {
                continue;
            }
            if let Some(callback) = &hook.on_material_import {
                match callback(ctx, material_name, usd_material_path) {
                    Ok(value) => result |= value,
                    Err(_) => self.report_error(hook, reports),
                }
            }
        }
        result
    }
}

/// Build the import prim map from readers (object + data paths) and the
/// material path map, as `call_import_hooks` does upstream.
pub fn build_import_prim_map(
    readers: &[(String, String, Option<String>)], // (object path, object id, data id)
    data_prim_paths: &BTreeMap<String, String>,   // object path -> data prim path
    usd_path_to_mat: &BTreeMap<String, String>,
) -> PrimMap {
    let mut prim_map: PrimMap = BTreeMap::new();
    for (object_path, object_id, data_id) in readers {
        prim_map.entry(object_path.clone()).or_default().push(object_id.clone());
        if let Some(data_id) = data_id {
            let data_path = data_prim_paths
                .get(object_path)
                .cloned()
                .unwrap_or_else(|| object_path.clone());
            prim_map.entry(data_path).or_default().push(data_id.clone());
        }
    }
    for (path, material) in usd_path_to_mat {
        prim_map.entry(path.clone()).or_default().push(material.clone());
    }
    prim_map
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn registry_dedupes_and_finds() {
        let mut registry = HookRegistry::new();
        assert!(!registry.register_hook_converters());
        registry.register_hook(UsdHook::new("MY_HOOK", "Mine"));
        registry.register_hook(UsdHook::new("MY_HOOK", "Duplicate"));
        assert!(registry.find_hook_name("MY_HOOK").is_some());
        assert!(registry.find_hook_name("").is_none());
        assert!(registry.register_hook_converters());
        registry.unregister_hook("MY_HOOK");
        assert!(registry.is_empty());
    }

    #[test]
    fn export_hooks_and_error_reporting() {
        let calls = Rc::new(Cell::new(0));
        let calls2 = Rc::clone(&calls);
        let mut registry = HookRegistry::new();
        let mut good = UsdHook::new("GOOD", "Good");
        good.on_export = Some(Box::new(move |_| {
            calls2.set(calls2.get() + 1);
            Ok(true)
        }));
        registry.register_hook(good);
        let mut bad = UsdHook::new("BAD", "Bad");
        bad.on_export = Some(Box::new(|_| Err("boom".into())));
        registry.register_hook(bad);
        let mut skipped = UsdHook::new("SKIP", "Skip");
        skipped.has_python_object = false;
        skipped.on_export = Some(Box::new(|_| Err("never".into())));
        registry.register_hook(skipped);

        let mut reports = Reports::default();
        registry.call_export_hooks(&SceneExportContext::default(), &mut reports);
        assert_eq!(calls.get(), 1);
        assert_eq!(reports.errors.len(), 1);
        assert!(reports.errors[0].contains("'Bad'"));
    }

    #[test]
    fn material_poll_short_circuits() {
        let calls = Rc::new(Cell::new(0));
        let calls2 = Rc::clone(&calls);
        let mut registry = HookRegistry::new();
        let mut first = UsdHook::new("FIRST", "First");
        first.material_import_poll = Some(Box::new(|_, _| Ok(true)));
        registry.register_hook(first);
        let mut second = UsdHook::new("SECOND", "Second");
        second.material_import_poll = Some(Box::new(move |_, _| {
            calls2.set(calls2.get() + 1);
            Ok(true)
        }));
        registry.register_hook(second);
        let mut reports = Reports::default();
        assert!(registry.have_material_import_hook(
            &MaterialImportContext::default(),
            "/Mat",
            &mut reports
        ));
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn texture_context_helpers() {
        let mut ctx = MaterialImportContext {
            import_textures_mode: TEX_IMPORT_PACK,
            needs_import: vec!["pkg://env.exr".into()],
            ..Default::default()
        };
        ctx.imported_paths.insert("pkg://env.exr".into(), "/tmp/env.exr".into());
        assert_eq!(ctx.import_texture("pkg://env.exr"), ("/tmp/env.exr".into(), true));
        assert_eq!(ctx.import_texture("/local/env.exr"), ("/local/env.exr".into(), false));

        let mut export_ctx = MaterialExportContext::default();
        export_ctx.texture_asset_paths.insert("env".into(), "./textures/env.exr".into());
        assert_eq!(export_ctx.export_texture(Some("env"), true), "./textures/env.exr");
        assert_eq!(export_ctx.export_texture(Some("env"), false), "");
        assert_eq!(export_ctx.export_texture(None, true), "");
    }
}
