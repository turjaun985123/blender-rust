// Key-configuration and keymap API over stand-in records: keyconfigs
// own keymaps, keymaps own items, items bind an operator idname (or a
// modal value) to an event pattern. Update suppression/postponement
// are counters; reload/init effects are recorded actions.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/WM_keymap.hh";
pub const ORIGINAL_LINES: u32 = 248;
pub const STATUS: &str =
    "written-partial: event-type name table and context operator lookup recorded, not reproduced";

/// Modifier bits (same values as `WM_types.hh`).
pub const KM_SHIFT: i16 = 1 << 0;
pub const KM_CTRL: i16 = 1 << 1;
pub const KM_ALT: i16 = 1 << 2;
pub const KM_OSKEY: i16 = 1 << 3;
pub const KM_HYPER: i16 = 1 << 4;
pub const KM_MODIFIER_BITS: [i16; 5] = [KM_SHIFT, KM_CTRL, KM_ALT, KM_OSKEY, KM_HYPER];

pub const KM_ANY: i8 = -1;
pub const KM_NOTHING: i8 = 0;
pub const KM_PRESS: i8 = 1;
pub const KM_MOD_HELD: i8 = 1;

/// Shift a modifier bit into the "any state" half of
/// `KeyMapItem_Params::modifier`.
pub const fn kmi_params_mod_to_any(modifier: i16) -> i16 {
    modifier << 8
}
/// Read the "any state" half back out.
pub const fn kmi_params_mod_from_any(modifier: i16) -> i16 {
    modifier >> 8
}

/// Parameters for matching events when creating keymap items.
/// `modifier` combines held bits (`KM_SHIFT` etc.) with any-state bits
/// shifted by `kmi_params_mod_to_any`; `KM_ANY` as i16 means every
/// modifier is any-state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyMapItemParams {
    pub event_type: i16,
    pub value: i8,
    pub modifier: i16,
    pub keymodifier: i16,
    pub direction: i8,
}

impl KeyMapItemParams {
    /// Decode the five modifier fields (shift, ctrl, alt, oskey,
    /// hyper) as KM_ANY / KM_NOTHING / KM_MOD_HELD.
    pub fn modifier_fields(&self) -> [i8; 5] {
        if self.modifier == KM_ANY as i16 {
            return [KM_ANY; 5];
        }
        let held = self.modifier & 0xff;
        let any = kmi_params_mod_from_any(self.modifier) & 0xff;
        let mut fields = [KM_NOTHING; 5];
        for (i, bit) in KM_MODIFIER_BITS.iter().enumerate() {
            if any & bit != 0 {
                fields[i] = KM_ANY;
            } else if held & bit != 0 {
                fields[i] = KM_MOD_HELD;
            }
        }
        fields
    }
}

/// One key binding. For modal keymaps `propvalue`/`propvalue_str`
/// carry the modal value instead of an operator.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmKeyMapItem {
    pub id: i32,
    pub idname: String,
    pub event_type: i16,
    pub value: i8,
    /// shift, ctrl, alt, oskey, hyper.
    pub modifiers: [i8; 5],
    pub keymodifier: i16,
    pub direction: i8,
    pub active: bool,
    pub properties_id: u64,
    pub propvalue: i32,
    pub propvalue_str: Option<String>,
    /// Wrapper kind for menu/pie/panel/tool bindings.
    pub map_type: i32,
}

impl WmKeyMapItem {
    pub fn from_params(id: i32, idname: &str, params: &KeyMapItemParams) -> Self {
        Self {
            id,
            idname: idname.to_string(),
            event_type: params.event_type,
            value: params.value,
            modifiers: params.modifier_fields(),
            keymodifier: params.keymodifier,
            direction: params.direction,
            active: true,
            ..Default::default()
        }
    }

    /// Whether an event (type, value, held-modifier bits, keymodifier,
    /// direction) matches this item.
    pub fn matches(
        &self,
        event_type: i16,
        value: i8,
        held_modifiers: i16,
        keymodifier: i16,
        direction: i8,
    ) -> bool {
        if !self.active || self.event_type != event_type {
            return false;
        }
        if self.value != KM_ANY && value != KM_ANY && self.value != value {
            return false;
        }
        if self.keymodifier != 0 && self.keymodifier != keymodifier {
            return false;
        }
        if self.direction != KM_ANY && direction != KM_ANY && self.direction != direction {
            return false;
        }
        for (i, bit) in KM_MODIFIER_BITS.iter().enumerate() {
            let held = held_modifiers & bit != 0;
            match self.modifiers[i] {
                KM_ANY => {}
                KM_MOD_HELD if held => {}
                KM_NOTHING if !held => {}
                _ => return false,
            }
        }
        true
    }

    pub fn uses_event_modifier(&self, event_modifier: i16) -> bool {
        KM_MODIFIER_BITS.iter().enumerate().any(|(i, bit)| {
            event_modifier & bit != 0 && self.modifiers[i] == KM_MOD_HELD
        })
    }
}

/// Item comparison ignoring identity and properties.
pub fn keymap_item_compare(a: &WmKeyMapItem, b: &WmKeyMapItem) -> bool {
    a.idname == b.idname
        && a.event_type == b.event_type
        && a.value == b.value
        && a.modifiers == b.modifiers
        && a.keymodifier == b.keymodifier
        && a.direction == b.direction
}

/// Modal enum item (value + identifier), as in `EnumPropertyItem`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EnumPropertyItem {
    pub value: i32,
    pub identifier: String,
    pub name: String,
}

/// A named keymap for a space/region pair; modal keymaps also carry
/// their enum items and the operator they are assigned to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmKeyMap {
    pub idname: String,
    pub spaceid: i32,
    pub regionid: i32,
    pub items: Vec<WmKeyMapItem>,
    pub modal_items: Vec<EnumPropertyItem>,
    pub modal_operator: Option<String>,
    pub poll_result: bool,
    next_item_id: i32,
}

impl WmKeyMap {
    pub fn new(idname: &str, spaceid: i32, regionid: i32) -> Self {
        Self {
            idname: idname.to_string(),
            spaceid,
            regionid,
            poll_result: true,
            next_item_id: 1,
            ..Default::default()
        }
    }

    fn alloc_id(&mut self) -> i32 {
        let id = self.next_item_id;
        self.next_item_id += 1;
        id
    }

    /// Always adds an item; returns its id.
    pub fn add_item(&mut self, idname: &str, params: &KeyMapItemParams) -> i32 {
        let id = self.alloc_id();
        self.items.push(WmKeyMapItem::from_params(id, idname, params));
        id
    }

    pub fn add_item_copy(&mut self, src: &WmKeyMapItem) -> i32 {
        let id = self.alloc_id();
        let mut item = src.clone();
        item.id = id;
        self.items.push(item);
        id
    }

    /// Menu / pie-menu / panel / tool wrappers around `add_item`,
    /// distinguished by `map_type` (0 = operator, 1 = menu,
    /// 2 = pie menu, 3 = panel, 4 = tool).
    pub fn add_wrapped(&mut self, map_type: i32, idname: &str, params: &KeyMapItemParams) -> i32 {
        let id = self.add_item(idname, params);
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            item.map_type = map_type;
        }
        id
    }
    pub fn add_menu(&mut self, idname: &str, params: &KeyMapItemParams) -> i32 {
        self.add_wrapped(1, idname, params)
    }
    pub fn add_menu_pie(&mut self, idname: &str, params: &KeyMapItemParams) -> i32 {
        self.add_wrapped(2, idname, params)
    }
    pub fn add_panel(&mut self, idname: &str, params: &KeyMapItemParams) -> i32 {
        self.add_wrapped(3, idname, params)
    }
    pub fn add_tool(&mut self, idname: &str, params: &KeyMapItemParams) -> i32 {
        self.add_wrapped(4, idname, params)
    }

    pub fn remove_item(&mut self, id: i32) -> bool {
        let before = self.items.len();
        self.items.retain(|i| i.id != id);
        self.items.len() != before
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    pub fn item_find_id(&self, id: i32) -> Option<&WmKeyMapItem> {
        self.items.iter().find(|i| i.id == id)
    }

    pub fn item_map_type_get(&self, id: i32) -> Option<i32> {
        self.item_find_id(id).map(|i| i.map_type)
    }

    pub fn uses_event_modifier(&self, event_modifier: i16) -> bool {
        self.items.iter().any(|i| i.uses_event_modifier(event_modifier))
    }

    /// Find the item in this (base) keymap matching an item from
    /// another keymap, e.g. the user item for an add-on binding.
    pub fn item_find_match<'a>(
        &'a self,
        _km_match: &WmKeyMap,
        kmi_match: &WmKeyMapItem,
    ) -> Option<&'a WmKeyMapItem> {
        self.items.iter().find(|i| keymap_item_compare(i, kmi_match))
    }

    /// First item bound to an operator, honoring include/exclude
    /// event-type masks (bit `event_type` of each mask; types above
    /// 31 always pass the include test and never the exclude test).
    pub fn event_operator_from_keymap(
        &self,
        opname: &str,
        include_mask: i16,
        exclude_mask: i16,
    ) -> Option<&WmKeyMapItem> {
        self.items.iter().find(|i| {
            if i.idname != opname || !i.active {
                return false;
            }
            if i.event_type < 0 || i.event_type >= 16 {
                return true;
            }
            let bit = 1i16 << i.event_type;
            (include_mask == 0 || include_mask & bit != 0) && exclude_mask & bit == 0
        })
    }

    // Modal keymap operations.

    pub fn modal_add_item(&mut self, params: &KeyMapItemParams, value: i32) -> i32 {
        let id = self.add_item("", params);
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            item.propvalue = value;
        }
        id
    }

    pub fn modal_add_item_str(&mut self, params: &KeyMapItemParams, value: &str) -> i32 {
        let id = self.add_item("", params);
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            item.propvalue_str = Some(value.to_string());
        }
        id
    }

    pub fn modal_find_propvalue(&self, propvalue: i32) -> Option<&WmKeyMapItem> {
        self.items.iter().find(|i| i.propvalue == propvalue)
    }

    pub fn modal_assign(&mut self, opname: &str) {
        self.modal_operator = Some(opname.to_string());
    }

    /// Human-readable bindings for one modal value.
    pub fn modal_items_to_string(&self, propvalue: i32, compact: bool) -> Option<String> {
        let parts: Vec<String> = self
            .items
            .iter()
            .filter(|i| i.propvalue == propvalue)
            .filter_map(|i| keymap_item_to_string(i, compact))
            .collect();
        if parts.is_empty() {
            None
        } else {
            Some(parts.join(", "))
        }
    }
}

/// A key configuration: a set of keymaps, user-defined or built-in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmKeyConfig {
    pub idname: String,
    pub user_defined: bool,
    pub keymaps: Vec<WmKeyMap>,
    /// Modal keymaps live alongside regular ones.
    pub modal_keymaps: Vec<WmKeyMap>,
}

impl WmKeyConfig {
    pub fn new(idname: &str, user_defined: bool) -> Self {
        Self { idname: idname.to_string(), user_defined, ..Default::default() }
    }

    pub fn clear(&mut self) {
        self.keymaps.clear();
        self.modal_keymaps.clear();
    }

    pub fn keymap_ensure(&mut self, idname: &str, spaceid: i32, regionid: i32) -> &mut WmKeyMap {
        if let Some(pos) = keymap_list_find(&self.keymaps, idname, spaceid, regionid) {
            return &mut self.keymaps[pos];
        }
        self.keymaps.push(WmKeyMap::new(idname, spaceid, regionid));
        self.keymaps.last_mut().expect("just pushed")
    }

    pub fn keymap_remove(&mut self, idname: &str, spaceid: i32, regionid: i32) -> bool {
        if let Some(pos) = keymap_list_find(&self.keymaps, idname, spaceid, regionid) {
            self.keymaps.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn modalkeymap_ensure(
        &mut self,
        idname: &str,
        items: &[EnumPropertyItem],
    ) -> &mut WmKeyMap {
        if let Some(pos) = self.modal_keymaps.iter().position(|k| k.idname == idname) {
            return &mut self.modal_keymaps[pos];
        }
        let mut km = WmKeyMap::new(idname, 0, 0);
        km.modal_items = items.to_vec();
        self.modal_keymaps.push(km);
        self.modal_keymaps.last_mut().expect("just pushed")
    }

    pub fn modalkeymap_find(&self, idname: &str) -> Option<&WmKeyMap> {
        self.modal_keymaps.iter().find(|k| k.idname == idname)
    }
}

/// Index of a keymap in a list, matching idname/space/region.
pub fn keymap_list_find(
    keymaps: &[WmKeyMap],
    idname: &str,
    spaceid: i32,
    regionid: i32,
) -> Option<usize> {
    keymaps
        .iter()
        .position(|k| k.idname == idname && k.spaceid == spaceid && k.regionid == regionid)
}

/// Like `keymap_list_find`, but a keymap with empty space/region
/// (0/0) also matches any requested space/region.
pub fn keymap_list_find_spaceid_or_empty(
    keymaps: &[WmKeyMap],
    idname: &str,
    spaceid: i32,
    regionid: i32,
) -> Option<usize> {
    keymap_list_find(keymaps, idname, spaceid, regionid).or_else(|| {
        keymaps.iter().position(|k| {
            k.idname == idname && k.spaceid == 0 && (k.regionid == 0 || k.regionid == regionid)
        })
    })
}

/// Window-manager level keyconfig state: all configs, the active one,
/// update suppression/postponement counters and recorded actions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyConfigState {
    pub configs: Vec<WmKeyConfig>,
    pub active_idname: Option<String>,
    pub suppress_depth: u32,
    pub postpone_depth: u32,
    pub update_tagged: bool,
    pub actions: Vec<String>,
}

impl KeyConfigState {
    pub fn keyconfig_new(&mut self, idname: &str, user_defined: bool) -> usize {
        self.configs.push(WmKeyConfig::new(idname, user_defined));
        self.configs.len() - 1
    }

    pub fn keyconfig_ensure(&mut self, idname: &str, user_defined: bool) -> usize {
        if let Some(pos) = self.configs.iter().position(|c| c.idname == idname) {
            return pos;
        }
        self.keyconfig_new(idname, user_defined)
    }

    pub fn keyconfig_remove(&mut self, idname: &str) -> bool {
        if let Some(pos) = self.configs.iter().position(|c| c.idname == idname) {
            self.configs.remove(pos);
            if self.active_idname.as_deref() == Some(idname) {
                self.active_idname = None;
            }
            true
        } else {
            false
        }
    }

    pub fn keyconfig_set_active(&mut self, idname: &str) -> bool {
        if self.configs.iter().any(|c| c.idname == idname) {
            self.active_idname = Some(idname.to_string());
            true
        } else {
            false
        }
    }

    pub fn active_config(&self) -> Option<&WmKeyConfig> {
        let active = self.active_idname.as_deref()?;
        self.configs.iter().find(|c| c.idname == active)
    }

    /// Search every config (active first) for a keymap.
    pub fn keymap_find_all(
        &self,
        idname: &str,
        spaceid: i32,
        regionid: i32,
        spaceid_or_empty: bool,
    ) -> Option<&WmKeyMap> {
        fn find<'a>(
            c: &'a WmKeyConfig,
            idname: &str,
            spaceid: i32,
            regionid: i32,
            spaceid_or_empty: bool,
        ) -> Option<&'a WmKeyMap> {
            let pos = if spaceid_or_empty {
                keymap_list_find_spaceid_or_empty(&c.keymaps, idname, spaceid, regionid)
            } else {
                keymap_list_find(&c.keymaps, idname, spaceid, regionid)
            };
            pos.map(|p| &c.keymaps[p])
        }
        if let Some(active) = self.active_config() {
            if let Some(km) = find(active, idname, spaceid, regionid, spaceid_or_empty) {
                return Some(km);
            }
        }
        self.configs.iter().find_map(|c| find(c, idname, spaceid, regionid, spaceid_or_empty))
    }

    /// The active (user) counterpart of a keymap from another config.
    pub fn keymap_active<'a>(&'a self, keymap: &WmKeyMap) -> Option<&'a WmKeyMap> {
        self.active_config()?
            .keymaps
            .iter()
            .find(|k| {
                k.idname == keymap.idname
                    && k.spaceid == keymap.spaceid
                    && k.regionid == keymap.regionid
            })
    }

    pub fn update_suppress_begin(&mut self) {
        self.suppress_depth += 1;
    }
    pub fn update_suppress_end(&mut self) {
        self.suppress_depth = self.suppress_depth.saturating_sub(1);
    }
    pub fn update_postpone_begin(&mut self) {
        self.postpone_depth += 1;
    }
    pub fn update_postpone_end(&mut self) {
        self.postpone_depth = self.postpone_depth.saturating_sub(1);
    }

    pub fn update_tag(&mut self) {
        self.update_tagged = true;
    }

    /// Run a keyconfig update unless suppressed; a postponed update
    /// stays tagged until postponement ends. `keep_properties`
    /// preserves properties of operators that cannot be found.
    pub fn keyconfig_update_ex(&mut self, keep_properties: bool) -> bool {
        if self.suppress_depth > 0 {
            return false;
        }
        if self.postpone_depth > 0 {
            self.update_tagged = true;
            return false;
        }
        self.update_tagged = false;
        self.actions.push(format!("keyconfig_update(keep_properties={keep_properties})"));
        true
    }

    pub fn keyconfig_update(&mut self) -> bool {
        self.keyconfig_update_ex(false)
    }

    pub fn keyconfig_init(&mut self) {
        self.actions.push("keyconfig_init".to_string());
    }
    pub fn keyconfig_reload(&mut self) {
        self.actions.push("keyconfig_reload".to_string());
        self.keyconfig_update();
    }
    pub fn keyconfig_update_on_startup(&mut self) {
        self.keyconfig_update();
    }
    pub fn keyconfig_update_operatortype_tag(&mut self) {
        self.update_tag();
    }
    pub fn keymap_fix_linking(&mut self) {
        self.actions.push("keymap_fix_linking".to_string());
    }

    /// Restore a keymap's items from the built-in (non-user) config.
    pub fn keymap_restore_to_default(&mut self, idname: &str, spaceid: i32, regionid: i32) -> bool {
        let default_items = self
            .configs
            .iter()
            .filter(|c| !c.user_defined)
            .find_map(|c| {
                keymap_list_find(&c.keymaps, idname, spaceid, regionid)
                    .map(|p| c.keymaps[p].items.clone())
            });
        let Some(items) = default_items else { return false };
        if let Some(active) = self.active_idname.clone() {
            if let Some(config) = self.configs.iter_mut().find(|c| c.idname == active) {
                let km = config.keymap_ensure(idname, spaceid, regionid);
                km.items = items;
                return true;
            }
        }
        false
    }
}

/// Guess a keymap idname from an operator name: the prefix before the
/// first `_` maps to the conventional keymap for that editor.
pub fn keymap_guess_opname(opname: &str) -> Option<&'static str> {
    let prefix = opname.split('_').next()?;
    Some(match prefix {
        "VIEW3D" => "3D View",
        "IMAGE" => "Image",
        "NODE" => "Node Editor",
        "SEQUENCER" => "Sequencer",
        "GRAPH" => "Graph Editor",
        "DOPESHEET" => "Dopesheet",
        "NLA" => "NLA Editor",
        "TEXT" => "Text",
        "CONSOLE" => "Console",
        "OUTLINER" => "Outliner",
        "FILE" => "File Browser",
        "CLIP" => "Clip",
        "MASK" => "Mask Editing",
        "WM" => "Window",
        "SCREEN" => "Screen",
        _ => return None,
    })
}

/// Modifier display names in field order (shift, ctrl, alt, oskey,
/// hyper); compact forms are single tokens.
pub fn modifier_names(compact: bool) -> [&'static str; 5] {
    if compact {
        ["Shift", "Ctrl", "Alt", "OSKey", "Hyper"]
    } else {
        ["Shift", "Control", "Alt", "OS Key", "Hyper"]
    }
}

/// Raw binding to string from modifier fields; `key_name` is the
/// already-resolved event-type name (the full event-name table lives
/// with the event types). Returns `None` for an unset key.
pub fn keymap_item_raw_to_string(
    modifiers: [i8; 5],
    keymodifier_name: Option<&str>,
    value: i8,
    key_name: Option<&str>,
    compact: bool,
) -> Option<String> {
    let key = key_name?;
    let names = modifier_names(compact);
    let mut parts: Vec<String> = Vec::new();
    for (i, field) in modifiers.iter().enumerate() {
        if *field == KM_MOD_HELD {
            parts.push(names[i].to_string());
        }
    }
    if let Some(km) = keymodifier_name {
        parts.push(km.to_string());
    }
    parts.push(key.to_string());
    let mut text = parts.join(if compact { "+" } else { " + " });
    if value == 2 {
        text.push_str(if compact { " (release)" } else { " (on release)" });
    }
    Some(text)
}

/// Binding to string using a caller-supplied event-name resolver.
pub fn keymap_item_to_string_with(
    item: &WmKeyMapItem,
    compact: bool,
    key_name: impl Fn(i16) -> Option<&'static str>,
) -> Option<String> {
    keymap_item_raw_to_string(
        item.modifiers,
        if item.keymodifier != 0 { key_name(item.keymodifier) } else { None },
        item.value,
        key_name(item.event_type),
        compact,
    )
}

/// Binding to string with a minimal built-in name table for common
/// mouse/escape/space events; unknown types yield `None`.
pub fn keymap_item_to_string(item: &WmKeyMapItem, compact: bool) -> Option<String> {
    keymap_item_to_string_with(item, compact, key_event_string)
}

/// Minimal event-name lookup (full table: event types module).
pub fn key_event_string(event_type: i16) -> Option<&'static str> {
    Some(match event_type {
        0x0001 => "Left Mouse",
        0x0002 => "Middle Mouse",
        0x0003 => "Right Mouse",
        0x0004 => "Mouse Move",
        0x000a => "Wheel Up",
        0x000b => "Wheel Down",
        0x00da => "Esc",
        0x00dd => "Space",
        _ => return None,
    })
}

pub fn bool_as_string(test: bool) -> &'static str {
    if test {
        "True"
    } else {
        "False"
    }
}

/// Reset an item's properties, taking ownership of the replacement.
pub fn keymap_item_properties_reset(item: &mut WmKeyMapItem, properties_id: u64) {
    item.properties_id = properties_id;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> KeyMapItemParams {
        KeyMapItemParams {
            event_type: 0x0001,
            value: KM_PRESS,
            modifier: KM_CTRL | kmi_params_mod_to_any(KM_SHIFT),
            keymodifier: 0,
            direction: KM_ANY,
        }
    }

    #[test]
    fn modifier_decoding_and_matching() {
        let p = params();
        assert_eq!(p.modifier_fields(), [KM_ANY, KM_MOD_HELD, 0, 0, 0]);
        let item = WmKeyMapItem::from_params(1, "object.select", &p);
        assert!(item.matches(0x0001, KM_PRESS, KM_CTRL, 0, KM_ANY));
        assert!(item.matches(0x0001, KM_PRESS, KM_CTRL | KM_SHIFT, 0, KM_ANY));
        assert!(!item.matches(0x0001, KM_PRESS, 0, 0, KM_ANY));
        assert!(!item.matches(0x0001, KM_PRESS, KM_CTRL | KM_ALT, 0, KM_ANY));
        assert!(item.uses_event_modifier(KM_CTRL));
        assert_eq!(
            KeyMapItemParams { modifier: KM_ANY as i16, ..p }.modifier_fields(),
            [KM_ANY; 5]
        );
    }

    #[test]
    fn keymap_and_config_flow() {
        let mut state = KeyConfigState::default();
        let user = state.keyconfig_ensure("Blender", true);
        assert_eq!(state.keyconfig_ensure("Blender", true), user);
        assert!(state.keyconfig_set_active("Blender"));
        let km = state.configs[user].keymap_ensure("3D View", 1, 0);
        let id = km.add_item("object.select", &params());
        assert!(km.item_find_id(id).is_some());
        assert!(state.keymap_find_all("3D View", 1, 0, false).is_some());
        assert!(state.keymap_find_all("3D View", 2, 0, true).is_none());
        // Suppression blocks updates; postponement keeps the tag.
        state.update_suppress_begin();
        assert!(!state.keyconfig_update());
        state.update_suppress_end();
        state.update_postpone_begin();
        assert!(!state.keyconfig_update());
        assert!(state.update_tagged);
        state.update_postpone_end();
        assert!(state.keyconfig_update());
        assert!(!state.update_tagged);
    }

    #[test]
    fn modal_and_strings() {
        let mut config = WmKeyConfig::new("Blender", true);
        let items = [EnumPropertyItem {
            value: 1,
            identifier: "CONFIRM".into(),
            name: "Confirm".into(),
        }];
        let km = config.modalkeymap_ensure("Transform Modal Map", &items);
        km.modal_assign("transform.translate");
        km.modal_add_item(&params(), 1);
        assert!(km.modal_find_propvalue(1).is_some());
        assert_eq!(km.modal_items_to_string(1, true).as_deref(), Some("Ctrl+Left Mouse"));
        assert_eq!(keymap_guess_opname("VIEW3D_OT_cursor"), Some("3D View"));
        assert_eq!(bool_as_string(true), "True");
    }
}
