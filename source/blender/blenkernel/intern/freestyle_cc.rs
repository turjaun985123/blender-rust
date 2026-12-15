//! Rust port of upstream Blender file `source/blender/blenkernel/intern/freestyle.cc` (commit 7d892b4e).
//! Self-contained: ID references (collection group, line style, script) are
//! modelled as handles with user counts, mirroring `id_us_plus/min`.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/freestyle.cc";
pub const ORIGINAL_LINES: u32 = 252;
pub const STATUS: &str = "written";
pub const FREESTYLE_CONTROL_EDITOR_MODE: i32 = 2;
pub const FREESTYLE_LINESET_CURRENT: i32 = 1 << 0;
pub const FREESTYLE_LINESET_ENABLED: i32 = 1 << 1;
pub const FREESTYLE_SEL_VISIBILITY: i32 = 1 << 0;
pub const FREESTYLE_SEL_EDGE_TYPES: i32 = 1 << 1;
pub const FREESTYLE_SEL_GROUP: i32 = 1 << 2;
pub const FREESTYLE_SEL_IMAGE_BORDER: i32 = 1 << 3;
pub const FREESTYLE_SEL_FACE_MARK: i32 = 1 << 4;
pub const FREESTYLE_FE_SILHOUETTE: i32 = 1 << 0;
pub const FREESTYLE_FE_BORDER: i32 = 1 << 1;
pub const FREESTYLE_FE_CREASE: i32 = 1 << 2;
pub const FREESTYLE_FE_RIDGE_VALLEY: i32 = 1 << 3;
pub const FREESTYLE_FE_SUGGESTIVE_CONTOUR: i32 = 1 << 5;
pub const FREESTYLE_FE_MATERIAL_BOUNDARY: i32 = 1 << 6;
pub const FREESTYLE_FE_CONTOUR: i32 = 1 << 7;
pub const FREESTYLE_FE_EXTERNAL_CONTOUR: i32 = 1 << 8;
pub const FREESTYLE_FE_EDGE_MARK: i32 = 1 << 9;
pub const FREESTYLE_QI_VISIBLE: i32 = 1;
/// `LIB_ID_CREATE_NO_USER_REFCOUNT` from the ID creation flags.
pub const LIB_ID_CREATE_NO_USER_REFCOUNT: i32 = 1 << 1;
/// An ID reference with a user count.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdRef { pub name: String, pub users: i32 }
impl IdRef {
    pub fn new(name: &str) -> Self { Self { name: name.to_string(), users: 1 } }
    pub fn user_plus(&mut self) { self.users += 1; }
    pub fn user_min(&mut self) { self.users -= 1; }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FreestyleLineSet {
    pub name: String,
    pub linestyle: Option<IdRef>,
    pub group: Option<IdRef>,
    pub flags: i32,
    pub selection: i32,
    pub qi: i32,
    pub qi_start: i32,
    pub qi_end: i32,
    pub edge_types: i32,
    pub exclude_edge_types: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FreestyleModuleConfig {
    pub script: Option<IdRef>,
    pub is_displayed: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FreestyleConfig {
    pub mode: i32,
    pub flags: i32,
    pub sphere_radius: f32,
    pub dkr_epsilon: f32,
    pub crease_angle: f32, // radians
    pub modules: Vec<FreestyleModuleConfig>,
    pub linesets: Vec<FreestyleLineSet>,
}
pub fn bke_freestyle_config_init(config: &mut FreestyleConfig) {
    config.mode = FREESTYLE_CONTROL_EDITOR_MODE;
    config.modules.clear();
    config.flags = 0;
    config.sphere_radius = 0.1;
    config.dkr_epsilon = 0.0;
    config.crease_angle = 134.43f32.to_radians();
    config.linesets.clear();
}
/// Release ID users (when `do_id_user`) and empty both lists.
pub fn bke_freestyle_config_free(config: &mut FreestyleConfig, do_id_user: bool) {
    for lineset in &mut config.linesets {
        if let Some(group) = &mut lineset.group {
            if do_id_user { group.user_min(); }
        }
        lineset.group = None;
        if let Some(linestyle) = &mut lineset.linestyle {
            if do_id_user { linestyle.user_min(); }
        }
        lineset.linestyle = None;
    }
    config.linesets.clear();
    config.modules.clear();
}
fn copy_lineset(lineset: &FreestyleLineSet, flag: i32) -> FreestyleLineSet {
    let mut new = lineset.clone();
    if flag & LIB_ID_CREATE_NO_USER_REFCOUNT == 0 {
        if let Some(l) = &mut new.linestyle { l.user_plus(); }
        if let Some(g) = &mut new.group { g.user_plus(); }
    }
    new
}
fn copy_module(module: &FreestyleModuleConfig) -> FreestyleModuleConfig { module.clone() }
pub fn bke_freestyle_config_copy(config: &FreestyleConfig, flag: i32) -> FreestyleConfig {
    FreestyleConfig {
        mode: config.mode, flags: config.flags,
        sphere_radius: config.sphere_radius, dkr_epsilon: config.dkr_epsilon,
        crease_angle: config.crease_angle,
        linesets: config.linesets.iter().map(|l| copy_lineset(l, flag)).collect(),
        modules: config.modules.iter().map(copy_module).collect(),
    }
}
/// Append a module (no script, displayed) and return its index.
pub fn bke_freestyle_module_add(config: &mut FreestyleConfig) -> usize {
    config.modules.push(FreestyleModuleConfig { script: None, is_displayed: 1 });
    config.modules.len() - 1
}
pub fn bke_freestyle_module_delete(config: &mut FreestyleConfig, index: usize) -> bool {
    if index >= config.modules.len() { return false; }
    config.modules.remove(index);
    true
}
/// Move a module by `direction` positions (clamped to the list, as
/// `BLI_listbase_link_move`); false when the index is not in the list.
pub fn bke_freestyle_module_move(config: &mut FreestyleConfig, index: usize,
                                direction: i32) -> bool {
    if index >= config.modules.len() { return false; }
    let target = (index as i32 + direction).clamp(0, config.modules.len() as i32 - 1) as usize;
    let module = config.modules.remove(index);
    config.modules.insert(target, module);
    true
}
/// Make `linesets[index].name` unique within the config by appending
/// `.001`, `.002`, ... (upstream `BLI_uniquename` with '.' separator).
pub fn bke_freestyle_lineset_unique_name(config: &mut FreestyleConfig, index: usize) {
    if index >= config.linesets.len() { return; }
    let base = config.linesets[index].name.clone();
    let taken = |name: &str, config: &FreestyleConfig| {
        config.linesets.iter().enumerate()
            .any(|(i, l)| i != index && l.name == name) };
    if !taken(&base, config) { return; }
    // Strip an existing numeric suffix before numbering, as uniquename does.
    let stem = match base.rfind('.') {
        Some(dot) if base[dot + 1..].chars().all(|c| c.is_ascii_digit())
            && base.len() - dot - 1 == 3 => &base[..dot],
        _ => &base[..],
    }.to_string();
    for n in 1..1000 {
        let candidate = format!("{stem}.{n:03}");
        if !taken(&candidate, config) {
            config.linesets[index].name = candidate;
            return;
        }
    }
}
/// Append a lineset with a fresh "LineStyle", upstream defaults, make it
/// active, and return its index. `name` overrides the default naming
/// ("LineSet", then "LineSet 2", ...).
pub fn bke_freestyle_lineset_add(config: &mut FreestyleConfig,
                                name: Option<&str>) -> usize {
    let lineset_index = config.linesets.len();
    let mut lineset = FreestyleLineSet {
        linestyle: Some(IdRef::new("LineStyle")),
        flags: FREESTYLE_LINESET_ENABLED,
        selection: FREESTYLE_SEL_VISIBILITY | FREESTYLE_SEL_EDGE_TYPES
            | FREESTYLE_SEL_IMAGE_BORDER,
        qi: FREESTYLE_QI_VISIBLE, qi_start: 0, qi_end: 100,
        edge_types: FREESTYLE_FE_SILHOUETTE | FREESTYLE_FE_BORDER | FREESTYLE_FE_CREASE,
        exclude_edge_types: 0, group: None,
        name: match name {
            Some(n) => n.to_string(),
            None if lineset_index > 0 => format!("LineSet {}", lineset_index + 1),
            None => "LineSet".to_string(),
        },
    };
    lineset.flags |= 0; // enabled flag set above; active set below
    config.linesets.push(lineset);
    bke_freestyle_lineset_set_active_index(config, lineset_index as i16);
    bke_freestyle_lineset_unique_name(config, lineset_index);
    lineset_index
}
pub fn bke_freestyle_lineset_delete(config: &mut FreestyleConfig, index: usize) -> bool {
    if index >= config.linesets.len() { return false; }
    let mut lineset = config.linesets.remove(index);
    if let Some(group) = &mut lineset.group { group.user_min(); }
    if let Some(linestyle) = &mut lineset.linestyle { linestyle.user_min(); }
    bke_freestyle_lineset_set_active_index(config, 0);
    true
}
pub fn bke_freestyle_lineset_get_active(config: &FreestyleConfig)
    -> Option<&FreestyleLineSet> {
    config.linesets.iter().find(|l| l.flags & FREESTYLE_LINESET_CURRENT != 0)
}
pub fn bke_freestyle_lineset_get_active_index(config: &FreestyleConfig) -> i16 {
    config.linesets.iter().position(|l| l.flags & FREESTYLE_LINESET_CURRENT != 0)
        .map_or(0, |i| i as i16)
}
pub fn bke_freestyle_lineset_set_active_index(config: &mut FreestyleConfig, index: i16) {
    for (i, lineset) in config.linesets.iter_mut().enumerate() {
        if i as i16 == index { lineset.flags |= FREESTYLE_LINESET_CURRENT; }
        else { lineset.flags &= !FREESTYLE_LINESET_CURRENT; }
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn config_lifecycle() {
        let mut config = FreestyleConfig::default();
        bke_freestyle_config_init(&mut config);
        assert_eq!(config.mode, FREESTYLE_CONTROL_EDITOR_MODE);
        assert!((config.sphere_radius - 0.1).abs() < 1e-6);
        let a = bke_freestyle_lineset_add(&mut config, None);
        let b = bke_freestyle_lineset_add(&mut config, Some("LineSet"));
        assert_eq!(config.linesets[a].name, "LineSet");
        assert_eq!(config.linesets[b].name, "LineSet.001");
        assert_eq!(bke_freestyle_lineset_get_active_index(&config), 1);
        assert_eq!(bke_freestyle_lineset_get_active(&config).unwrap().qi_end, 100);
        let copied = bke_freestyle_config_copy(&config, 0);
        assert_eq!(copied.linesets[0].linestyle.as_ref().unwrap().users, 2);
        assert!(bke_freestyle_lineset_delete(&mut config, b));
        assert_eq!(bke_freestyle_lineset_get_active_index(&config), 0);
        let m0 = bke_freestyle_module_add(&mut config);
        let _m1 = bke_freestyle_module_add(&mut config);
        assert!(bke_freestyle_module_move(&mut config, m0, 1));
        assert!(bke_freestyle_module_delete(&mut config, 0));
        assert!(!bke_freestyle_module_delete(&mut config, 9));
        bke_freestyle_config_free(&mut config, true);
        assert!(config.linesets.is_empty() && config.modules.is_empty()); } }
