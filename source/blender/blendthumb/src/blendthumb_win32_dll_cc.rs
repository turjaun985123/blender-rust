//! Rust port of upstream Blender file `source/blender/blendthumb/src/blendthumb_win32_dll.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/blendthumb/src/blendthumb_win32_dll.cc";
pub const ORIGINAL_LINES: u32 = 281;
pub const STATUS: &str = "written-partial: COM class factory, registry writes and SHChangeNotify recorded as actions";


pub const S_OK: i32 = 0;
pub const S_FALSE: i32 = 1;
pub const E_OUTOFMEMORY: i32 = -2147024882;
pub const E_INVALIDARG: i32 = -2147024809;
pub const CLASS_E_NOAGGREGATION: i32 = -2147221232;   // 0x80040110
pub const CLASS_E_CLASSNOTAVAILABLE: i32 = -2147221231; // 0x80040111
pub const DLL_PROCESS_ATTACH: u32 = 1;

pub const SZ_CLSID_BLENDTHUMBHANDLER: &str = "{D45F043D-F17F-4e8a-8435-70971D9FA46D}";
pub const SZ_BLENDTHUMBHANDLER: &str = "Blender Thumbnail Handler";
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Guid { pub d1: u32, pub d2: u16, pub d3: u16, pub d4: [u8; 8] }
pub const CLSID_BLEND_THUMB_HANDLER: Guid = Guid {
    d1: 0xd45f043d, d2: 0xf17f, d3: 0x4e8a, d4: [0x84, 0x35, 0x70, 0x97, 0x1d, 0x9f, 0xa4, 0x6d] };
pub const SHELLEX_THUMBNAIL_GUID: &str = "{e357fccd-a995-4576-b01f-234630154e96}";

/// Module-global state (g_cRefModule, g_hInst presence).
#[derive(Debug, Clone, Copy, Default)]
pub struct Module { pub ref_count: i32, pub has_instance: bool }
impl Module {
    /// DllMain: on process attach store hInstance + DisableThreadLibraryCalls.
    pub fn dll_main(&mut self, reason: u32) -> (bool, bool) {
        let disable = reason == DLL_PROCESS_ATTACH;
        if disable { self.has_instance = true; }
        (true, disable)
    }
    pub fn can_unload_now(&self) -> i32 { if self.ref_count == 0 { S_OK } else { S_FALSE } }
    pub fn add_ref(&mut self) { self.ref_count += 1; }
    pub fn release(&mut self) { self.ref_count -= 1; }
}

/// CClassFactory: refcounted, holds module alive, rejects aggregation.
#[derive(Debug, Clone, Copy)]
pub struct ClassFactory { pub ref_count: i32 }
impl ClassFactory {
    pub fn new(m: &mut Module) -> Self { m.add_ref(); Self { ref_count: 1 } }
    pub fn add_ref(&mut self) -> i32 { self.ref_count += 1; self.ref_count }
    pub fn release(&mut self, m: &mut Module) -> i32 {
        self.ref_count -= 1;
        if self.ref_count == 0 { m.release(); } // destructor DllRelease
        self.ref_count
    }
    pub fn create_instance(&self, has_outer: bool) -> i32 {
        if has_outer { CLASS_E_NOAGGREGATION } else { S_OK } // else pfnCreate(riid, ppv)
    }
    pub fn lock_server(&self, m: &mut Module, lock: bool) -> i32 {
        if lock { m.add_ref(); } else { m.release(); } S_OK
    }
}

/// DllGetClassObject lookup over the supported-class table.
pub fn dll_get_class_object(clsid: Guid, alloc_ok: bool) -> i32 {
    if clsid != CLSID_BLEND_THUMB_HANDLER { return CLASS_E_CLASSNOTAVAILABLE; }
    if !alloc_ok { return E_OUTOFMEMORY; }
    S_OK
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegValue { Sz(String), Dword(u32) }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryEntry { pub root: &'static str, pub key: String,
                           pub value_name: Option<&'static str>, pub value: RegValue }
impl RegistryEntry {
    /// Byte size passed to RegSetValueExW; unsupported types are E_INVALIDARG upstream.
    pub fn data_size(&self) -> usize {
        match &self.value { RegValue::Sz(s) => (s.chars().count() + 1) * 2, RegValue::Dword(_) => 4 }
    }
}

/// DllRegisterServer entries (HKCU), in upstream order.
pub fn register_entries(module_path: &str) -> Vec<RegistryEntry> {
    let clsid_key = format!(r"Software\Classes\CLSID\{SZ_CLSID_BLENDTHUMBHANDLER}");
    let inproc = format!(r"{clsid_key}\InProcServer32");
    vec![
        RegistryEntry { root: "HKEY_CURRENT_USER", key: clsid_key, value_name: None,
                        value: RegValue::Sz(SZ_BLENDTHUMBHANDLER.into()) },
        RegistryEntry { root: "HKEY_CURRENT_USER", key: inproc.clone(), value_name: None,
                        value: RegValue::Sz(module_path.into()) },
        RegistryEntry { root: "HKEY_CURRENT_USER", key: inproc, value_name: Some("ThreadingModel"),
                        value: RegValue::Sz("Apartment".into()) },
        RegistryEntry { root: "HKEY_CURRENT_USER", key: r"Software\Classes\.blend\".into(),
                        value_name: Some("Treatment"), value: RegValue::Dword(0) },
        RegistryEntry { root: "HKEY_CURRENT_USER",
                        key: format!(r"Software\Classes\.blend\ShellEx\{SHELLEX_THUMBNAIL_GUID}"),
                        value_name: None, value: RegValue::Sz(SZ_CLSID_BLENDTHUMBHANDLER.into()) },
    ]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    GetModuleFileName,
    CreateRegKeyAndSetValue(RegistryEntry),
    ShellChangeNotifyAssocChanged, // invalidate cached blank thumbnails
    DeleteRegTree(String),
}

/// Register: stops at first failure; notifies shell only on full success.
pub fn register_plan(module_path: Option<&str>, results: &[bool]) -> (bool, Vec<Action>) {
    let Some(path) = module_path else { return (false, vec![Action::GetModuleFileName]) };
    let mut acts = vec![Action::GetModuleFileName];
    for (entry, ok) in register_entries(path).into_iter().zip(results.iter().chain(std::iter::repeat(&true))) {
        acts.push(Action::CreateRegKeyAndSetValue(entry));
        if !ok { return (false, acts); }
    }
    acts.push(Action::ShellChangeNotifyAssocChanged);
    (true, acts)
}

/// Unregister: delete both trees; ERROR_FILE_NOT_FOUND counts as success.
pub fn unregister_keys() -> Vec<String> {
    vec![format!(r"Software\Classes\CLSID\{SZ_CLSID_BLENDTHUMBHANDLER}"),
         format!(r"Software\Classes\.blend\ShellEx\{SHELLEX_THUMBNAIL_GUID}")]
}
pub fn unregister_ok(results: &[Result<(), i32>]) -> bool {
    const ERROR_FILE_NOT_FOUND: i32 = 2;
    results.iter().all(|r| matches!(r, Ok(()) | Err(ERROR_FILE_NOT_FOUND)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn module_and_factory_refs() {
        let mut m = Module::default();
        assert_eq!(m.dll_main(DLL_PROCESS_ATTACH), (true, true));
        assert_eq!(m.can_unload_now(), S_OK);
        let mut f = ClassFactory::new(&mut m);
        assert_eq!(m.can_unload_now(), S_FALSE);
        assert_eq!(f.create_instance(true), CLASS_E_NOAGGREGATION);
        f.release(&mut m); assert_eq!(m.can_unload_now(), S_OK);
    }
    #[test] fn registry_plan() {
        let (ok, acts) = register_plan(Some(r"C:\BlendThumb.dll"), &[true; 5]);
        assert!(ok); assert_eq!(acts.len(), 7);
        assert!(!register_plan(Some("x"), &[true, false]).0);
        assert!(unregister_ok(&[Ok(()), Err(2)]));
        assert_eq!(dll_get_class_object(CLSID_BLEND_THUMB_HANDLER, true), S_OK);
    }
}
