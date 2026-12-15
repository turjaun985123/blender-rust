//! Grease-pencil shader effects: type registry plus list operations
//! (create, copy, find, rename-uniquely, walk ID links).
//!
//! Each effect type registers static info (name, whether it is a
//! grease-pencil effect, edit-mode support, time dependence and which
//! ID slots it holds). Instances carry the common header plus a small
//! payload; user counts on referenced IDs are adjusted through caller
//! supplied counters so this file stays independent of the ID system.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/shader_fx.cc";
pub const ORIGINAL_LINES: usize = 298;
pub const STATUS: &str = "written-partial: blend-file read/write and per-type init/free/copy callbacks modelled as registry data; translation of effect names omitted";

/// Effect type ids, verified against `DNA_shader_fx_types.h`.
pub mod fx_type {
    pub const NONE: i32 = 0;
    pub const BLUR: i32 = 1;
    pub const FLIP: i32 = 2;
    pub const LIGHT_DEPRECATED: i32 = 3;
    pub const PIXEL: i32 = 4;
    pub const SWIRL: i32 = 5;
    pub const WAVE: i32 = 6;
    pub const RIM: i32 = 7;
    pub const COLORIZE: i32 = 8;
    pub const SHADOW: i32 = 9;
    pub const GLOW: i32 = 10;
    pub const NUM_SHADER_FX_TYPES: i32 = 11;
}

/// `ShaderFxData.mode` bits.
pub mod mode {
    pub const REALTIME: i32 = 1 << 0;
    pub const RENDER: i32 = 1 << 1;
    pub const EDITMODE: i32 = 1 << 2;
}

/// `ShaderFxData.flag` bits.
pub mod flag {
    pub const OVERRIDE_LIBRARY_LOCAL: i32 = 1 << 0;
}

/// Type-info flag: effect stays enabled in edit mode by default.
pub const TYPE_FLAG_ENABLE_IN_EDITMODE: i32 = 1 << 0;
/// Root panel expansion bit (`UI_PANEL_DATA_EXPAND_ROOT`).
pub const UI_PANEL_DATA_EXPAND_ROOT: i32 = 1 << 0;
/// Prefix for generated panel identifiers.
pub const SHADERFX_TYPE_PANEL_PREFIX: &str = "FX_PT_";
/// Flag suppressing user-count changes during create/copy/free.
pub const LIB_ID_CREATE_NO_USER_REFCOUNT: i32 = 1 << 0;
/// Callback flag marking an ID slot as a real user.
pub const IDWALK_CB_USER: i32 = 1 << 0;

/// Whether an effect type belongs to grease pencil or nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderFxCategory {
    None,
    Gpencil,
}

/// Static description of one effect type.
#[derive(Debug, Clone)]
pub struct ShaderFxTypeInfo {
    pub type_id: i32,
    pub name: &'static str,
    pub struct_name: &'static str,
    pub category: ShaderFxCategory,
    pub flags: i32,
    /// Names of ID slots instances of this type reference.
    pub id_slots: &'static [&'static str],
    /// Whether instances may depend on the current frame.
    pub depends_on_time: bool,
}

/// Registry standing in for the upstream static table.
#[derive(Debug, Default)]
pub struct ShaderFxRegistry {
    types: HashMap<i32, ShaderFxTypeInfo>,
}

impl ShaderFxRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, info: ShaderFxTypeInfo) {
        self.types.insert(info.type_id, info);
    }

    /// Look up type info. Unknown ids, the `None` type and types with an
    /// empty name all yield `None`, as upstream.
    pub fn get_info(&self, type_id: i32) -> Option<&ShaderFxTypeInfo> {
        if type_id <= 0 || type_id >= fx_type::NUM_SHADER_FX_TYPES {
            return None;
        }
        self.types.get(&type_id).filter(|info| !info.name.is_empty())
    }
}

/// Populate the registry with the built-in grease-pencil effects.
pub fn shaderfx_init(registry: &mut ShaderFxRegistry) {
    let builtins: &[(i32, &str, &str)] = &[
        (fx_type::BLUR, "Blur", "BlurShaderFxData"),
        (fx_type::FLIP, "Flip", "FlipShaderFxData"),
        (fx_type::PIXEL, "Pixelate", "PixelShaderFxData"),
        (fx_type::SWIRL, "Swirl", "SwirlShaderFxData"),
        (fx_type::WAVE, "Wave", "WaveShaderFxData"),
        (fx_type::RIM, "Rim", "RimShaderFxData"),
        (fx_type::COLORIZE, "Colorize", "ColorizeShaderFxData"),
        (fx_type::SHADOW, "Shadow", "ShadowShaderFxData"),
        (fx_type::GLOW, "Glow", "GlowShaderFxData"),
    ];
    for &(type_id, name, struct_name) in builtins {
        registry.register(ShaderFxTypeInfo {
            type_id,
            name,
            struct_name,
            category: ShaderFxCategory::Gpencil,
            flags: 0,
            id_slots: &[],
            depends_on_time: false,
        });
    }
}

/// One effect instance: common header plus referenced IDs by slot name.
#[derive(Debug, Clone, PartialEq)]
pub struct ShaderFxData {
    pub name: String,
    pub type_id: i32,
    pub mode: i32,
    pub flag: i32,
    pub ui_expand_flag: i32,
    pub error: Option<String>,
    pub id_refs: HashMap<String, u64>,
    /// Type-specific payload, copied wholesale by the generic copy.
    pub payload: Vec<u8>,
}

impl ShaderFxData {
    pub fn is_enabled(&self, is_render: bool) -> bool {
        (self.mode & mode::REALTIME != 0 && !is_render)
            || (self.mode & mode::RENDER != 0 && is_render)
    }

    /// True when the effect must be skipped because edit mode is active
    /// and the effect is not enabled there.
    pub fn skipped_in_editmode(&self, is_edit: bool) -> bool {
        self.mode & mode::EDITMODE == 0 && is_edit
    }
}

/// An object reduced to what effect code needs.
#[derive(Debug, Clone, Default)]
pub struct Object {
    pub is_override_library: bool,
    pub is_linked: bool,
    pub shader_fx: Vec<ShaderFxData>,
}

/// Create an effect of `type_id` with upstream defaults: realtime and
/// render enabled, local library-override flag, root panel expanded, and
/// edit mode too when the type asks for it. The name is the type name and
/// still needs uniquifying against the owning list.
pub fn shaderfx_new(registry: &ShaderFxRegistry, type_id: i32) -> Option<ShaderFxData> {
    let info = registry.get_info(type_id)?;
    let mut fx_mode = mode::REALTIME | mode::RENDER;
    if info.flags & TYPE_FLAG_ENABLE_IN_EDITMODE != 0 {
        fx_mode |= mode::EDITMODE;
    }
    Some(ShaderFxData {
        name: info.name.to_string(),
        type_id,
        mode: fx_mode,
        flag: flag::OVERRIDE_LIBRARY_LOCAL,
        ui_expand_flag: UI_PANEL_DATA_EXPAND_ROOT,
        error: None,
        id_refs: HashMap::new(),
        payload: Vec::new(),
    })
}

/// True when any effect on the object is a grease-pencil effect.
pub fn shaderfx_has_gpencil(registry: &ShaderFxRegistry, ob: &Object) -> bool {
    ob.shader_fx.iter().any(|fx| {
        registry
            .get_info(fx.type_id)
            .is_some_and(|info| info.category == ShaderFxCategory::Gpencil)
    })
}

/// Walk every ID slot of one effect, reporting `(slot, id, cb_flag)`.
pub fn shaderfx_foreach_id_link<F: FnMut(&str, u64, i32)>(
    registry: &ShaderFxRegistry,
    fx: &ShaderFxData,
    walk: &mut F,
) {
    if let Some(info) = registry.get_info(fx.type_id) {
        for slot in info.id_slots {
            if let Some(&id) = fx.id_refs.get(*slot) {
                walk(slot, id, IDWALK_CB_USER);
            }
        }
    }
}

/// Walk ID links of all effects on an object.
pub fn shaderfx_object_foreach_id_link<F: FnMut(&str, u64, i32)>(
    registry: &ShaderFxRegistry,
    ob: &Object,
    walk: &mut F,
) {
    for fx in &ob.shader_fx {
        shaderfx_foreach_id_link(registry, fx, walk);
    }
}

/// Adjust user counts for every referenced ID by `delta`, unless the
/// no-refcount flag is set.
fn adjust_user_counts(
    registry: &ShaderFxRegistry,
    fx: &ShaderFxData,
    create_flag: i32,
    delta: i32,
    user_counts: &mut HashMap<u64, i32>,
) {
    if create_flag & LIB_ID_CREATE_NO_USER_REFCOUNT != 0 {
        return;
    }
    shaderfx_foreach_id_link(registry, fx, &mut |_slot, id, cb_flag| {
        if cb_flag & IDWALK_CB_USER != 0 {
            *user_counts.entry(id).or_insert(0) += delta;
        }
    });
}

/// Free an effect, dropping user counts unless suppressed.
pub fn shaderfx_free_ex(
    registry: &ShaderFxRegistry,
    fx: ShaderFxData,
    create_flag: i32,
    user_counts: &mut HashMap<u64, i32>,
) {
    adjust_user_counts(registry, &fx, create_flag, -1, user_counts);
    // `fx` (including its error string) is dropped here.
}

pub fn shaderfx_free(
    registry: &ShaderFxRegistry,
    fx: ShaderFxData,
    user_counts: &mut HashMap<u64, i32>,
) {
    shaderfx_free_ex(registry, fx, 0, user_counts);
}

/// Make `fx`'s name unique within `shaders` using the type name as base
/// and `.001`-style numeric suffixes.
pub fn shaderfx_unique_name(registry: &ShaderFxRegistry, shaders: &[ShaderFxData], fx: &mut ShaderFxData) {
    let Some(info) = registry.get_info(fx.type_id) else {
        return;
    };
    let taken = |name: &str| shaders.iter().any(|other| other.name == name);
    if !taken(info.name) {
        fx.name = info.name.to_string();
        return;
    }
    for n in 1..1000 {
        let candidate = format!("{}.{:03}", info.name, n);
        if !taken(&candidate) {
            fx.name = candidate;
            return;
        }
    }
}

/// Whether the effect's result can change with time.
pub fn shaderfx_depends_ontime(registry: &ShaderFxRegistry, fx: &ShaderFxData) -> bool {
    registry
        .get_info(fx.type_id)
        .is_some_and(|info| info.depends_on_time)
}

/// True for effects that came from the library on an override object:
/// either no specific effect was given, or it lacks the local flag.
pub fn shaderfx_is_nonlocal_in_liboverride(ob: &Object, fx: Option<&ShaderFxData>) -> bool {
    ob.is_override_library
        && fx.is_none_or(|fx| fx.flag & flag::OVERRIDE_LIBRARY_LOCAL == 0)
}

/// Panel identifier for an effect type, e.g. `FX_PT_Blur`.
pub fn shaderfx_type_panel_id(registry: &ShaderFxRegistry, type_id: i32) -> Option<String> {
    registry
        .get_info(type_id)
        .map(|info| format!("{SHADERFX_TYPE_PANEL_PREFIX}{}", info.name))
}

/// Expand the effect's root panel.
pub fn shaderfx_panel_expand(fx: &mut ShaderFxData) {
    fx.ui_expand_flag |= UI_PANEL_DATA_EXPAND_ROOT;
}

/// Generic payload copy: destination payload is replaced by the source's
/// (its previous payload is freed by dropping it).
pub fn shaderfx_copydata_generic(src: &ShaderFxData, dst: &mut ShaderFxData) {
    dst.payload = src.payload.clone();
    dst.id_refs = src.id_refs.clone();
}

/// Copy header fields and payload into `target`, adding user counts for
/// referenced IDs unless suppressed.
pub fn shaderfx_copydata_ex(
    registry: &ShaderFxRegistry,
    src: &ShaderFxData,
    target: &mut ShaderFxData,
    create_flag: i32,
    user_counts: &mut HashMap<u64, i32>,
) {
    target.mode = src.mode;
    target.flag = src.flag;
    target.ui_expand_flag = src.ui_expand_flag;
    shaderfx_copydata_generic(src, target);
    adjust_user_counts(registry, target, create_flag, 1, user_counts);
}

pub fn shaderfx_copydata(
    registry: &ShaderFxRegistry,
    src: &ShaderFxData,
    target: &mut ShaderFxData,
    user_counts: &mut HashMap<u64, i32>,
) {
    shaderfx_copydata_ex(registry, src, target, 0, user_counts);
}

/// Duplicate a whole effect list.
pub fn shaderfx_copy(
    registry: &ShaderFxRegistry,
    src: &[ShaderFxData],
    user_counts: &mut HashMap<u64, i32>,
) -> Vec<ShaderFxData> {
    src.iter()
        .map(|fx| {
            let mut copy = fx.clone();
            copy.error = None;
            shaderfx_copydata(registry, fx, &mut copy, user_counts);
            copy
        })
        .collect()
}

pub fn shaderfx_findby_type<'a>(ob: &'a Object, type_id: i32) -> Option<&'a ShaderFxData> {
    ob.shader_fx.iter().find(|fx| fx.type_id == type_id)
}

pub fn shaderfx_findby_name<'a>(ob: &'a Object, name: &str) -> Option<&'a ShaderFxData> {
    ob.shader_fx.iter().find(|fx| fx.name == name)
}

/// Names of structs a blend writer would emit, in list order. Stops at
/// the first unknown type, mirroring upstream's early return.
pub fn shaderfx_blend_write_struct_names<'a>(
    registry: &'a ShaderFxRegistry,
    fx_list: &[ShaderFxData],
) -> Vec<&'a str> {
    let mut names = Vec::new();
    for fx in fx_list {
        match registry.get_info(fx.type_id) {
            Some(info) => names.push(info.struct_name),
            None => break,
        }
    }
    names
}

/// Post-read fixups: clear errors, drop effects whose type no longer
/// exists, and clear the local-override flag on linked objects.
pub fn shaderfx_blend_read_data_fixup(
    registry: &ShaderFxRegistry,
    fx_list: &mut Vec<ShaderFxData>,
    ob_is_linked: bool,
) {
    fx_list.retain(|fx| registry.get_info(fx.type_id).is_some());
    for fx in fx_list.iter_mut() {
        fx.error = None;
        if ob_is_linked {
            fx.flag &= !flag::OVERRIDE_LIBRARY_LOCAL;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry() -> ShaderFxRegistry {
        let mut reg = ShaderFxRegistry::new();
        shaderfx_init(&mut reg);
        reg
    }

    #[test]
    fn new_effect_defaults() {
        let reg = registry();
        let fx = shaderfx_new(&reg, fx_type::BLUR).unwrap();
        assert_eq!(fx.name, "Blur");
        assert_eq!(fx.mode, mode::REALTIME | mode::RENDER);
        assert_eq!(fx.flag, flag::OVERRIDE_LIBRARY_LOCAL);
        assert_eq!(fx.ui_expand_flag, UI_PANEL_DATA_EXPAND_ROOT);
        assert!(shaderfx_new(&reg, fx_type::NONE).is_none());
        assert!(shaderfx_new(&reg, 999).is_none());
    }

    #[test]
    fn unique_names_and_lookup() {
        let reg = registry();
        let mut ob = Object::default();
        for _ in 0..3 {
            let mut fx = shaderfx_new(&reg, fx_type::GLOW).unwrap();
            shaderfx_unique_name(&reg, &ob.shader_fx, &mut fx);
            ob.shader_fx.push(fx);
        }
        let names: Vec<&str> = ob.shader_fx.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["Glow", "Glow.001", "Glow.002"]);
        assert!(shaderfx_has_gpencil(&reg, &ob));
        assert!(shaderfx_findby_type(&ob, fx_type::GLOW).is_some());
        assert!(shaderfx_findby_name(&ob, "Glow.001").is_some());
        assert_eq!(
            shaderfx_type_panel_id(&reg, fx_type::BLUR).as_deref(),
            Some("FX_PT_Blur")
        );
    }

    #[test]
    fn copy_and_free_adjust_user_counts() {
        let mut reg = registry();
        reg.register(ShaderFxTypeInfo {
            type_id: fx_type::SHADOW,
            name: "Shadow",
            struct_name: "ShadowShaderFxData",
            category: ShaderFxCategory::Gpencil,
            flags: TYPE_FLAG_ENABLE_IN_EDITMODE,
            id_slots: &["object"],
            depends_on_time: true,
        });
        let mut fx = shaderfx_new(&reg, fx_type::SHADOW).unwrap();
        assert!(fx.mode & mode::EDITMODE != 0);
        assert!(shaderfx_depends_ontime(&reg, &fx));
        fx.id_refs.insert("object".into(), 42);

        let mut counts = HashMap::new();
        let copies = shaderfx_copy(&reg, std::slice::from_ref(&fx), &mut counts);
        assert_eq!(counts.get(&42), Some(&1));
        shaderfx_free(&reg, copies.into_iter().next().unwrap(), &mut counts);
        assert_eq!(counts.get(&42), Some(&0));

        // Suppressed refcounting leaves counts alone.
        shaderfx_free_ex(&reg, fx, LIB_ID_CREATE_NO_USER_REFCOUNT, &mut counts);
        assert_eq!(counts.get(&42), Some(&0));
    }

    #[test]
    fn liboverride_and_read_fixup() {
        let reg = registry();
        let mut ob = Object {
            is_override_library: true,
            is_linked: true,
            shader_fx: vec![
                shaderfx_new(&reg, fx_type::WAVE).unwrap(),
                ShaderFxData {
                    name: "Gone".into(),
                    type_id: fx_type::LIGHT_DEPRECATED,
                    mode: 0,
                    flag: flag::OVERRIDE_LIBRARY_LOCAL,
                    ui_expand_flag: 0,
                    error: Some("boom".into()),
                    id_refs: HashMap::new(),
                    payload: Vec::new(),
                },
            ],
        };
        assert!(shaderfx_is_nonlocal_in_liboverride(&ob, None));
        assert!(!shaderfx_is_nonlocal_in_liboverride(
            &ob,
            Some(&ob.shader_fx[0])
        ));
        shaderfx_blend_read_data_fixup(&reg, &mut ob.shader_fx, ob.is_linked);
        assert_eq!(ob.shader_fx.len(), 1);
        assert_eq!(ob.shader_fx[0].flag & flag::OVERRIDE_LIBRARY_LOCAL, 0);
        assert!(shaderfx_is_nonlocal_in_liboverride(
            &ob,
            Some(&ob.shader_fx[0])
        ));
    }
}
