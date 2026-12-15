//! Rust equivalent of upstream `wm_keymap.cc`: key-config/keymap/item
//! storage, diff & patch of user keymaps, modal keymaps, event-string
//! formatting, operator shortcut lookup, and final-configuration update,
//! over stand-in records. RNA/IDProperty/font/i18n effects are modelled as
//! property bags and recorded actions.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_keymap.cc";
pub const ORIGINAL_LINES: u32 = 2321;
pub const STATUS: &str = "written-partial: RNA/IDProperty operator-property storage, BLF glyph/i18n event strings, and dropbox/preferences redraw effects recorded or table-driven";

pub const KMAP_MAX_NAME: usize = 64;
pub const KMI_INACTIVE: u8 = 1 << 0;
pub const KMI_EXPANDED: u8 = 1 << 1;
pub const KMI_USER_MODIFIED: u8 = 1 << 2;
pub const KMI_UPDATE: u8 = 1 << 3;
pub const KMI_REPEAT_IGNORE: u8 = 1 << 4;
pub const KMI_TYPE_KEYBOARD: u8 = 0;
pub const KMI_TYPE_MOUSE: u8 = 1;
pub const KMI_TYPE_TEXTINPUT: u8 = 3;
pub const KMI_TYPE_TIMER: u8 = 4;
pub const KMI_TYPE_NDOF: u8 = 5;
pub const KEYMAP_MODAL: u16 = 1 << 0;
pub const KEYMAP_USER: u16 = 1 << 1;
pub const KEYMAP_EXPANDED: u16 = 1 << 2;
pub const KEYMAP_CHILDREN_EXPANDED: u16 = 1 << 3;
pub const KEYMAP_DIFF: u16 = 1 << 4;
pub const KEYMAP_USER_MODIFIED: u16 = 1 << 5;
pub const KEYMAP_UPDATE: u16 = 1 << 6;
pub const KEYMAP_TOOL: u16 = 1 << 7;
pub const KEYCONF_USER: u16 = 1 << 1;
pub const KEYCONF_INIT_DEFAULT: u16 = 1 << 2;

pub const KM_SHIFT: i32 = 1 << 0;
pub const KM_CTRL: i32 = 1 << 1;
pub const KM_ALT: i32 = 1 << 2;
pub const KM_OSKEY: i32 = 1 << 3;
pub const KM_HYPER: i32 = 1 << 4;
pub const KM_TEXTINPUT: i16 = -2;
pub const KM_ANY: i16 = -1;
pub const KM_NOTHING: i16 = 0;
pub const KM_PRESS: i16 = 1;
pub const KM_RELEASE: i16 = 2;
pub const KM_CLICK: i16 = 3;
pub const KM_DBL_CLICK: i16 = 4;
pub const KM_PRESS_DRAG: i16 = 5;
pub const KM_MOD_HELD: i8 = 1;

pub const SPACE_EMPTY: i16 = 0;
pub const SPACE_USERPREF: i16 = 19;
pub const RGN_TYPE_WINDOW: i16 = 0;
pub const RGN_TYPE_CHANNELS: i16 = 2;
pub const RGN_TYPE_UI: i16 = 4;
pub const RGN_TYPE_PREVIEW: i16 = 7;
pub const OPTYPE_MACRO: u32 = 1 << 3;

pub const LEFTMOUSE: i16 = 0x0001;
pub const TABLET_STYLUS: i16 = 0x001a;
pub const TABLET_ERASER: i16 = 0x001b;
pub const EVT_LEFTARROWKEY: i16 = 0x0089;
pub const EVT_DOWNARROWKEY: i16 = 0x008a;
pub const EVT_RIGHTARROWKEY: i16 = 0x008b;
pub const EVT_UPARROWKEY: i16 = 0x008c;
pub const EVT_OSKEY: i16 = 0x00ac;
pub const EVT_HYPER: i16 = 0x00b3;
pub const EVT_LEFTCTRLKEY: i16 = 0x00d4;
pub const EVT_LEFTALTKEY: i16 = 0x00d5;
pub const EVT_RIGHTALTKEY: i16 = 0x00d6;
pub const EVT_RIGHTCTRLKEY: i16 = 0x00d7;
pub const EVT_RIGHTSHIFTKEY: i16 = 0x00d8;
pub const EVT_LEFTSHIFTKEY: i16 = 0x00d9;
pub const EVT_ESCKEY: i16 = 0x00da;
pub const EVT_TABKEY: i16 = 0x00db;
pub const EVT_RETKEY: i16 = 0x00dc;
pub const EVT_SPACEKEY: i16 = 0x00dd;
pub const EVT_BACKSPACEKEY: i16 = 0x00df;
pub const TIMER: i16 = 0x0110;
pub const TIMER_MAX: i16 = 0x011f;
pub const EVT_F1KEY: i16 = 0x012c;
pub const EVT_F24KEY: i16 = 0x0143;
pub const NDOF_MOTION: i16 = 0x0190;
pub const NDOF_BUTTON_SAVE_V3: i16 = 0x01c0;
pub const EVT_ACTIONZONE_AREA: i16 = 0x5000;
pub const EVT_ACTIONZONE_REGION: i16 = 0x5001;
pub const EVT_ACTIONZONE_REGION_QUAD: i16 = 0x5002;
pub const EVT_ACTIONZONE_FULLSCREEN: i16 = 0x5011;

pub const EVT_TYPE_MASK_KEYBOARD_MODIFIER: i16 = 1 << 0;
pub const EVT_TYPE_MASK_KEYBOARD: i16 = 1 << 1;
pub const EVT_TYPE_MASK_MOUSE_WHEEL: i16 = 1 << 2;
pub const EVT_TYPE_MASK_MOUSE_GESTURE: i16 = 1 << 3;
pub const EVT_TYPE_MASK_MOUSE_BUTTON: i16 = 1 << 4;
pub const EVT_TYPE_MASK_MOUSE: i16 = 1 << 5;
pub const EVT_TYPE_MASK_NDOF: i16 = 1 << 6;
pub const EVT_TYPE_MASK_ACTIONZONE: i16 = 1 << 7;
pub const EVT_TYPE_MASK_ALL: i16 = EVT_TYPE_MASK_KEYBOARD
    | EVT_TYPE_MASK_MOUSE
    | EVT_TYPE_MASK_NDOF
    | EVT_TYPE_MASK_ACTIONZONE;

pub fn is_timer(t: i16) -> bool {
    (TIMER..=TIMER_MAX).contains(&t)
}
pub fn is_keyboard(t: i16) -> bool {
    (0x0020..=0x00ff).contains(&t) || (EVT_F1KEY..=EVT_F24KEY).contains(&t)
}
pub fn is_mouse(t: i16) -> bool {
    (0x0001..=0x0015).contains(&t)
}
pub fn is_ndof(t: i16) -> bool {
    (NDOF_MOTION..=NDOF_BUTTON_SAVE_V3).contains(&t)
}
pub fn is_actionzone(t: i16) -> bool {
    matches!(
        t,
        EVT_ACTIONZONE_AREA
            | EVT_ACTIONZONE_REGION
            | EVT_ACTIONZONE_REGION_QUAD
            | EVT_ACTIONZONE_FULLSCREEN
    )
}
pub fn is_key_modifier(t: i16) -> bool {
    (EVT_LEFTCTRLKEY..=EVT_LEFTSHIFTKEY).contains(&t) || matches!(t, EVT_OSKEY | EVT_HYPER)
}
/// `WM_event_type_mask_test` categories (wheel/gesture/button subranges).
pub fn event_type_mask_test(t: i16, mask: i16) -> bool {
    let mut m = 0i16;
    if is_key_modifier(t) {
        m |= EVT_TYPE_MASK_KEYBOARD_MODIFIER;
    }
    if is_keyboard(t) {
        m |= EVT_TYPE_MASK_KEYBOARD;
    }
    if is_mouse(t) {
        m |= EVT_TYPE_MASK_MOUSE;
        // WHEELUP..WHEELOUT 0x000a..=0x000d, wheel L/R 0x0014/0x0015.
        if (0x000a..=0x000d).contains(&t) || matches!(t, 0x0014 | 0x0015) {
            m |= EVT_TYPE_MASK_MOUSE_WHEEL;
        }
        // MOUSEPAN..MOUSESMARTZOOM 0x000e..=0x0010.
        if (0x000e..=0x0010).contains(&t) {
            m |= EVT_TYPE_MASK_MOUSE_GESTURE;
        }
        if matches!(t, 0x0001 | 0x0002 | 0x0003 | 0x0005 | 0x0006 | 0x0007 | 0x0008) {
            m |= EVT_TYPE_MASK_MOUSE_BUTTON;
        }
    }
    if is_ndof(t) {
        m |= EVT_TYPE_MASK_NDOF;
    }
    if is_actionzone(t) {
        m |= EVT_TYPE_MASK_ACTIONZONE;
    }
    m & mask != 0
}

pub type Properties = Vec<(String, String)>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyMapItem {
    pub idname: String,
    pub properties: Option<Properties>,
    /// Runtime RNA pointer exists (operator properties allocated).
    pub has_ptr: bool,
    /// Operator-type identity behind the pointer, for update checks.
    pub ptr_ot: Option<String>,
    pub propvalue: i32,
    pub propvalue_str: String,
    pub type_: i16,
    pub val: i16,
    pub shift: i8,
    pub ctrl: i8,
    pub alt: i8,
    pub oskey: i8,
    pub hyper: i8,
    pub keymodifier: i16,
    pub maptype: u8,
    pub direction: i8,
    pub flag: u8,
    pub id: i16,
}

impl KeyMapItem {
    pub fn copy(&self) -> Self {
        let mut n = self.clone();
        n.flag &= !KMI_UPDATE;
        if n.properties.is_some() {
            n.has_ptr = true;
            n.ptr_ot = Some(n.idname.clone());
        } else {
            n.has_ptr = false;
            n.ptr_ot = None;
        }
        n
    }
    pub fn free_data(&mut self) {
        self.has_ptr = false;
        self.ptr_ot = None;
        self.properties = None;
    }
    pub fn clear_runtime(&mut self) {
        let props = self.properties.take();
        self.has_ptr = false;
        self.ptr_ot = None;
        self.properties = props;
    }
    pub fn properties_set(&mut self) {
        if self.properties.is_none() {
            self.properties = Some(Vec::new());
        }
        self.has_ptr = true;
        self.ptr_ot = Some(self.idname.clone());
    }
    /// `known_operators`: idnames whose operator type currently exists.
    pub fn properties_update_ot(&mut self, keep_properties: bool, known_operators: &[String]) {
        if self.idname.is_empty() {
            debug_assert!(!self.has_ptr);
            return;
        }
        if !self.has_ptr {
            self.properties_set();
        } else if known_operators.iter().any(|o| o == &self.idname) {
            if self.ptr_ot.as_deref() != Some(self.idname.as_str()) {
                self.ptr_ot = Some(self.idname.clone());
                // Existing properties kept, sanitized in place upstream.
            }
        } else if keep_properties {
            self.clear_runtime();
        } else {
            self.free_data();
        }
    }
    pub fn properties_reset(&mut self, properties: Option<Properties>) {
        self.free_data();
        self.properties = properties;
        self.properties_set();
    }
    pub fn map_type_get(&self) -> u8 {
        if is_timer(self.type_) {
            KMI_TYPE_TIMER
        } else if is_keyboard(self.type_) {
            KMI_TYPE_KEYBOARD
        } else if is_mouse(self.type_) {
            KMI_TYPE_MOUSE
        } else if is_ndof(self.type_) {
            KMI_TYPE_NDOF
        } else if self.type_ == KM_TEXTINPUT {
            KMI_TYPE_TEXTINPUT
        } else if matches!(self.type_, TABLET_STYLUS | TABLET_ERASER) {
            KMI_TYPE_MOUSE
        } else {
            KMI_TYPE_KEYBOARD
        }
    }
}

fn props_equal(a: &KeyMapItem, b: &KeyMapItem) -> bool {
    // RNA_struct_equals with unset-matches-none: both pointers must agree on
    // set properties; a missing pointer only equals a missing pointer.
    match (&a.properties, &b.properties) {
        (Some(x), Some(y)) => x == y,
        (None, None) => true,
        _ => false,
    }
}
pub fn item_equals_result(a: &KeyMapItem, b: &KeyMapItem) -> bool {
    a.idname == b.idname
        && props_equal(a, b)
        && a.flag & KMI_INACTIVE == b.flag & KMI_INACTIVE
        && a.propvalue == b.propvalue
}
pub fn item_equals(a: &KeyMapItem, b: &KeyMapItem) -> bool {
    item_equals_result(a, b)
        && a.type_ == b.type_
        && a.val == b.val
        && a.shift == b.shift
        && a.ctrl == b.ctrl
        && a.alt == b.alt
        && a.oskey == b.oskey
        && a.hyper == b.hyper
        && a.keymodifier == b.keymodifier
        && a.maptype == b.maptype
        && (a.val != KM_PRESS_DRAG || a.direction == b.direction)
        && (!is_keyboard(a.type_) || a.flag & KMI_REPEAT_IGNORE == b.flag & KMI_REPEAT_IGNORE)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyMapDiffItem {
    pub add_item: Option<KeyMapItem>,
    pub remove_item: Option<KeyMapItem>,
}
impl KeyMapDiffItem {
    pub fn copy(&self) -> Self {
        Self {
            add_item: self.add_item.as_ref().map(KeyMapItem::copy),
            remove_item: self.remove_item.as_ref().map(KeyMapItem::copy),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyMap {
    pub idname: String,
    pub spaceid: i16,
    pub regionid: i16,
    pub flag: u16,
    pub owner_id: String,
    pub items: Vec<KeyMapItem>,
    pub diff_items: Vec<KeyMapDiffItem>,
    pub modal_items: Vec<EnumItem>,
    pub poll_result: Option<bool>,
    pub has_poll_modal_item: bool,
    pub kmi_id: i16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyMapItemParams {
    pub type_: i16,
    pub value: i16,
    /// Modifier bits, any-bits shifted by 8, or KM_ANY for all-any.
    pub modifier: i32,
    pub keymodifier: i16,
    pub direction: i8,
}
pub const fn params_mod_to_any(modifier: i32) -> i32 {
    modifier << 8
}

#[derive(Clone, Debug, PartialEq)]
pub enum KeymapAction {
    UpdateTag { keymap: Option<String>, item_id: Option<i16> },
    WarnEmptyKeymap { idname: String },
    LogError(String),
    Report { warning: bool, message: String },
    DropboxUpdate,
    TagRedrawUserpref,
}

fn trunc(s: &str, max: usize) -> String {
    s.chars().take(max.saturating_sub(1)).collect()
}

impl KeyMap {
    pub fn new(idname: &str, spaceid: i16, regionid: i16, owner_id: Option<&str>) -> Self {
        Self {
            idname: trunc(idname, KMAP_MAX_NAME),
            spaceid,
            regionid,
            owner_id: owner_id.map(|o| trunc(o, KMAP_MAX_NAME)).unwrap_or_default(),
            ..Default::default()
        }
    }
    pub fn copy_data(&self) -> Self {
        let mut n = self.clone();
        n.flag &= !(KEYMAP_UPDATE | KEYMAP_EXPANDED);
        n.diff_items = self.diff_items.iter().map(KeyMapDiffItem::copy).collect();
        n.items = self.items.iter().map(KeyMapItem::copy).collect();
        n
    }
    pub fn clear(&mut self) {
        self.diff_items.clear();
        self.items.clear();
    }
    pub fn is_match(&self, other: &KeyMap) -> bool {
        self.spaceid == other.spaceid && self.regionid == other.regionid && self.idname == other.idname
    }
    fn set_id(&mut self, kmi: &mut KeyMapItem) {
        self.kmi_id += 1;
        kmi.id = if self.flag & KEYMAP_USER == 0 { self.kmi_id } else { -self.kmi_id };
    }
    pub fn add_item(&mut self, idname: &str, params: &KeyMapItemParams) -> usize {
        let mut kmi = KeyMapItem { idname: trunc(idname, KMAP_MAX_NAME), ..Default::default() };
        keymap_event_set(&mut kmi, params);
        kmi.properties_set();
        self.set_id(&mut kmi);
        self.items.push(kmi);
        self.items.len() - 1
    }
    pub fn add_item_copy(&mut self, src: &KeyMapItem) -> usize {
        let mut kmi = src.copy();
        self.set_id(&mut kmi);
        self.items.push(kmi);
        self.items.len() - 1
    }
    pub fn remove_item(&mut self, index: usize) {
        if index < self.items.len() {
            self.items.remove(index);
        }
    }
    pub fn find_id(&self, id: i16) -> Option<usize> {
        self.items.iter().position(|k| k.id == id)
    }
    pub fn poll(&self, workspace_owner_ids: &[String], app_template: &str, actions: &mut Vec<KeymapAction>) -> bool {
        if !self.owner_id.is_empty()
            && !workspace_owner_ids.iter().any(|o| o == &self.owner_id)
        {
            return false;
        }
        if self.items.is_empty()
            && app_template.is_empty()
            && !self.idname.ends_with(" (fallback)")
            && self.idname != "Node Tool: Tweak"
            && self.idname != "Asset Shelf"
            && self.idname != "Asset Browser Main"
        {
            actions.push(KeymapAction::WarnEmptyKeymap { idname: self.idname.clone() });
        }
        self.poll_result.unwrap_or(true)
    }
    pub fn modal_add_item(&mut self, params: &KeyMapItemParams, value: i32) -> usize {
        let mut kmi = KeyMapItem { propvalue: value, ..Default::default() };
        keymap_event_set(&mut kmi, params);
        self.set_id(&mut kmi);
        self.items.push(kmi);
        self.items.len() - 1
    }
    pub fn modal_add_item_str(&mut self, params: &KeyMapItemParams, value: &str) -> usize {
        let mut kmi = KeyMapItem { propvalue_str: trunc(value, KMAP_MAX_NAME), ..Default::default() };
        keymap_event_set(&mut kmi, params);
        self.set_id(&mut kmi);
        self.items.push(kmi);
        self.items.len() - 1
    }
    pub fn modal_find_propvalue(&self, propvalue: i32) -> Option<usize> {
        self.modal_find_propvalue_from(None, propvalue)
    }
    pub fn modal_find_propvalue_from(&self, after: Option<usize>, propvalue: i32) -> Option<usize> {
        if self.flag & KEYMAP_MODAL == 0 {
            debug_assert!(false, "called with non modal keymap");
            return None;
        }
        let start = after.map_or(0, |i| i + 1);
        (start..self.items.len()).find(|&i| self.items[i].propvalue == propvalue)
    }
}

pub fn keymap_event_set(kmi: &mut KeyMapItem, params: &KeyMapItemParams) {
    kmi.type_ = params.type_;
    kmi.val = params.value;
    kmi.keymodifier = params.keymodifier;
    kmi.direction = params.direction;
    if params.modifier == i32::from(KM_ANY) {
        kmi.shift = KM_ANY as i8;
        kmi.ctrl = KM_ANY as i8;
        kmi.alt = KM_ANY as i8;
        kmi.oskey = KM_ANY as i8;
        kmi.hyper = KM_ANY as i8;
    } else {
        let modifier = params.modifier & 0xff;
        let any = params.modifier >> 8;
        debug_assert_eq!(modifier & any, 0);
        let pick = |bit: i32| -> i8 {
            if modifier & bit != 0 {
                KM_MOD_HELD
            } else if any & bit != 0 {
                KM_ANY as i8
            } else {
                KM_NOTHING as i8
            }
        };
        kmi.shift = pick(KM_SHIFT);
        kmi.ctrl = pick(KM_CTRL);
        kmi.alt = pick(KM_ALT);
        kmi.oskey = pick(KM_OSKEY);
        kmi.hyper = pick(KM_HYPER);
    }
}

/* Diff & patch. */
fn addon_add(keymap: &mut KeyMap, addonmap: &KeyMap) {
    // Upstream inserts each at head, reversing addon order.
    for kmi in &addonmap.items {
        let mut n = kmi.copy();
        keymap.set_id(&mut n);
        keymap.items.insert(0, n);
    }
}
fn find_item_equals(km: &KeyMap, needle: &KeyMapItem) -> Option<usize> {
    km.items.iter().position(|k| item_equals(k, needle))
}
fn find_item_equals_result(km: &KeyMap, needle: &KeyMapItem) -> Option<usize> {
    km.items.iter().position(|k| item_equals_result(k, needle))
}

pub fn keymap_diff(
    diff_km: &mut KeyMap,
    from_km: &KeyMap,
    to_km: &KeyMap,
    orig_km: &KeyMap,
    addon_km: Option<&KeyMap>,
    orig_expanded_sync: &mut Vec<(i16, bool)>,
) {
    for kmi in &from_km.items {
        let to_idx = to_km.find_id(kmi.id);
        match to_idx {
            None => diff_km.diff_items.push(KeyMapDiffItem {
                add_item: None,
                remove_item: Some(kmi.copy()),
            }),
            Some(ti) if !item_equals(kmi, &to_km.items[ti]) => {
                diff_km.diff_items.push(KeyMapDiffItem {
                    add_item: Some(to_km.items[ti].copy()),
                    remove_item: Some(kmi.copy()),
                });
            }
            _ => {}
        }
        if let Some(ti) = to_idx {
            let orig = orig_km
                .find_id(kmi.id)
                .map(|i| orig_km.items[i].id)
                .or_else(|| {
                    addon_km.and_then(|a| find_item_equals(a, kmi)).map(|i| addon_km.unwrap().items[i].id)
                });
            if let Some(orig_id) = orig {
                orig_expanded_sync.push((orig_id, to_km.items[ti].flag & KMI_EXPANDED != 0));
            }
        }
    }
    for kmi in &to_km.items {
        if kmi.id < 0 {
            diff_km.diff_items.push(KeyMapDiffItem {
                add_item: Some(kmi.copy()),
                remove_item: None,
            });
        }
    }
}

pub fn keymap_patch(km: &mut KeyMap, diff_km: &KeyMap) {
    for kmdi in &diff_km.diff_items {
        let mut remove_idx = kmdi.remove_item.as_ref().and_then(|r| {
            find_item_equals(km, r).or_else(|| find_item_equals_result(km, r))
        });
        if let Some(add) = &kmdi.add_item {
            let existing = find_item_equals(km, add);
            if existing.is_some() && existing == remove_idx {
                remove_idx = None;
            } else if existing.is_none() && (kmdi.remove_item.is_none() || remove_idx.is_some()) {
                let mut n = add.copy();
                n.flag |= KMI_USER_MODIFIED;
                if let Some(ri) = remove_idx {
                    n.flag &= !KMI_EXPANDED;
                    n.flag |= km.items[ri].flag & KMI_EXPANDED;
                    n.id = km.items[ri].id;
                    km.items.insert(ri, n);
                    remove_idx = Some(ri + 1);
                } else {
                    km.set_id(&mut n);
                    km.items.push(n);
                }
            }
        }
        if let Some(ri) = remove_idx {
            km.items.remove(ri);
        }
    }
}

pub fn list_find<'a>(list: &'a [KeyMap], idname: &str, spaceid: i16, regionid: i16) -> Option<&'a KeyMap> {
    list.iter().find(|km| {
        km.spaceid == spaceid
            && km.regionid == regionid
            && km.idname.chars().take(KMAP_MAX_NAME).eq(idname.chars().take(KMAP_MAX_NAME))
            && km.idname.len().min(KMAP_MAX_NAME) == idname.len().min(KMAP_MAX_NAME)
    })
}
pub fn list_find_spaceid_or_empty<'a>(
    list: &'a [KeyMap],
    idname: &str,
    spaceid: i16,
    regionid: i16,
) -> Option<&'a KeyMap> {
    list.iter().find(|km| {
        (km.spaceid == spaceid || km.spaceid == SPACE_EMPTY)
            && km.regionid == regionid
            && km.idname == idname
    })
}
fn list_find_index(list: &[KeyMap], idname: &str, spaceid: i16, regionid: i16) -> Option<usize> {
    list.iter()
        .position(|km| km.spaceid == spaceid && km.regionid == regionid && km.idname == idname)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyConfig {
    pub idname: String,
    pub flag: u16,
    pub keymaps: Vec<KeyMap>,
}
impl KeyConfig {
    pub fn ensure_keymap(&mut self, idname: &str, spaceid: i16, regionid: i16) -> usize {
        if let Some(i) = list_find_index(&self.keymaps, idname, spaceid, regionid) {
            return i;
        }
        self.keymaps.push(KeyMap::new(idname, spaceid, regionid, None));
        self.keymaps.len() - 1
    }
    pub fn remove_keymap(&mut self, index: usize) {
        if index < self.keymaps.len() {
            self.keymaps.remove(index);
        }
    }
    pub fn clear(&mut self) {
        self.keymaps.clear();
    }
    pub fn modal_find(&self, idname: &str) -> Option<&KeyMap> {
        self.keymaps.iter().find(|km| km.flag & KEYMAP_MODAL != 0 && km.idname == idname)
    }
}

/* Event strings. */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Unix,
    MacOs,
    MsWin,
}
/// Compact labels; glyph substitution depends on font coverage upstream, so
/// the text label is returned (recorded limitation in STATUS).
pub fn key_event_string(type_: i16, compact: bool, platform: Platform) -> &'static str {
    if compact {
        match type_ {
            EVT_LEFTSHIFTKEY | EVT_RIGHTSHIFTKEY => return "Shift",
            EVT_LEFTCTRLKEY | EVT_RIGHTCTRLKEY => {
                return if platform == Platform::MacOs { "^" } else { "Ctrl" }
            }
            EVT_LEFTALTKEY | EVT_RIGHTALTKEY => return "Alt",
            EVT_OSKEY => {
                return match platform {
                    Platform::MacOs => "Cmd",
                    Platform::MsWin => "Win",
                    Platform::Unix => "OS",
                }
            }
            EVT_TABKEY => return "Tab",
            EVT_BACKSPACEKEY => return "Bksp",
            EVT_ESCKEY => return "Esc",
            EVT_RETKEY => return "Enter",
            EVT_SPACEKEY => return "Space",
            EVT_LEFTARROWKEY => return "Left",
            EVT_UPARROWKEY => return "Up",
            EVT_RIGHTARROWKEY => return "Right",
            EVT_DOWNARROWKEY => return "Down",
            _ => {}
        }
    }
    event_type_name(type_).unwrap_or("")
}
/// Subset of the RNA event-type enum names needed by this file's logic;
/// unknown types yield empty, matching the upstream -1 lookup.
pub fn event_type_name(type_: i16) -> Option<&'static str> {
    Some(match type_ {
        0x0001 => "Left Mouse",
        0x0002 => "Middle Mouse",
        0x0003 => "Right Mouse",
        0x0004 => "Mouse Move",
        EVT_LEFTARROWKEY => "Left Arrow",
        EVT_DOWNARROWKEY => "Down Arrow",
        EVT_RIGHTARROWKEY => "Right Arrow",
        EVT_UPARROWKEY => "Up Arrow",
        EVT_OSKEY => "OS Key",
        EVT_HYPER => "Hyper",
        EVT_LEFTCTRLKEY => "Left Ctrl",
        EVT_LEFTALTKEY => "Left Alt",
        EVT_RIGHTALTKEY => "Right Alt",
        EVT_RIGHTCTRLKEY => "Right Ctrl",
        EVT_RIGHTSHIFTKEY => "Right Shift",
        EVT_LEFTSHIFTKEY => "Left Shift",
        EVT_ESCKEY => "Escape",
        EVT_TABKEY => "Tab",
        EVT_RETKEY => "Return",
        EVT_SPACEKEY => "Space",
        EVT_BACKSPACEKEY => "Back Space",
        _ => return None,
    })
}

#[allow(clippy::too_many_arguments)]
pub fn item_raw_to_string(
    shift: i8,
    ctrl: i8,
    alt: i8,
    oskey: i8,
    hyper: i8,
    keymodifier: i16,
    val: i16,
    type_: i16,
    compact: bool,
    platform: Platform,
) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    if shift == KM_MOD_HELD {
        parts.push(key_event_string(EVT_LEFTSHIFTKEY, true, platform));
        parts.push(" ");
    }
    if ctrl == KM_MOD_HELD {
        parts.push(key_event_string(EVT_LEFTCTRLKEY, true, platform));
        parts.push(" ");
    }
    if alt == KM_MOD_HELD {
        parts.push(key_event_string(EVT_LEFTALTKEY, true, platform));
        parts.push(" ");
    }
    if oskey == KM_MOD_HELD {
        parts.push(key_event_string(EVT_OSKEY, true, platform));
        parts.push(" ");
    }
    if hyper == KM_MOD_HELD {
        parts.push(key_event_string(EVT_HYPER, true, platform));
        parts.push(" ");
    }
    if keymodifier != 0 {
        parts.push(key_event_string(keymodifier, compact, platform));
        parts.push(" ");
    }
    let mut tail = String::new();
    if type_ != 0 {
        if val == KM_DBL_CLICK {
            tail.push_str("dbl-");
        } else if val == KM_PRESS_DRAG {
            tail.push_str("drag-");
        }
        tail.push_str(key_event_string(type_, compact, platform));
    }
    let mut out = parts.concat();
    out.push_str(&tail);
    if out.ends_with(' ') {
        out.pop();
    }
    Some(out)
}
pub fn item_to_string(kmi: &KeyMapItem, compact: bool, platform: Platform) -> Option<String> {
    item_raw_to_string(
        kmi.shift, kmi.ctrl, kmi.alt, kmi.oskey, kmi.hyper, kmi.keymodifier, kmi.val, kmi.type_,
        compact, platform,
    )
}
pub fn modal_items_to_string(km: Option<&KeyMap>, propvalue: i32, compact: bool, platform: Platform) -> Option<String> {
    let km = km?;
    let mut idx = km.modal_find_propvalue(propvalue)?;
    let mut result = String::new();
    loop {
        result.push_str(&item_to_string(&km.items[idx], compact, platform).unwrap_or_default());
        match km.modal_find_propvalue_from(Some(idx), propvalue) {
            Some(next) => {
                idx = next;
                result.push('/');
            }
            None => break,
        }
    }
    Some(result)
}

/* Shortcut lookup. */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpCallContext {
    ExecDefault,
    InvokeDefault,
    ExecRegionWin,
    InvokeRegionWin,
    ExecRegionChannels,
    InvokeRegionChannels,
    ExecRegionPreview,
    InvokeRegionPreview,
    Other,
}

pub fn item_find_in_keymap(
    keymap: &KeyMap,
    opname: &str,
    properties: Option<&Properties>,
    is_strict: bool,
    filter: Option<&dyn Fn(&KeyMap, &KeyMapItem) -> bool>,
) -> Option<usize> {
    for (i, kmi) in keymap.items.iter().enumerate() {
        if kmi.flag & KMI_INACTIVE != 0 || kmi.idname != opname {
            continue;
        }
        let matched = match properties {
            Some(props) => {
                kmi.has_ptr
                    && kmi.properties.as_ref().is_some_and(|kp| {
                        if is_strict {
                            kp == props
                        } else {
                            // Non-strict: set values in `props` must match;
                            // unset (absent) entries match anything.
                            props.iter().all(|(k, v)| {
                                kp.iter().find(|(kk, _)| kk == k).is_some_and(|(_, vv)| vv == v)
                            })
                        }
                    })
            }
            None => true,
        };
        if matched && filter.is_none_or(|f| f(keymap, kmi)) {
            return Some(i);
        }
    }
    None
}

pub struct HandlerLists<'a> {
    pub modal: Vec<&'a KeyMap>,
    pub window: Vec<&'a KeyMap>,
    pub area: Vec<&'a KeyMap>,
    pub region: Vec<&'a KeyMap>,
    pub region_window: Vec<&'a KeyMap>,
    pub region_channels: Vec<&'a KeyMap>,
    pub region_preview: Vec<&'a KeyMap>,
    pub has_window: bool,
    pub has_area: bool,
    pub has_region: bool,
    pub region_type: i16,
}
impl Default for HandlerLists<'_> {
    fn default() -> Self {
        Self {
            modal: Vec::new(),
            window: Vec::new(),
            area: Vec::new(),
            region: Vec::new(),
            region_window: Vec::new(),
            region_channels: Vec::new(),
            region_preview: Vec::new(),
            has_window: false,
            has_area: false,
            has_region: false,
            region_type: RGN_TYPE_WINDOW,
        }
    }
}

fn find_in_handlers<'a>(
    lists: &[&'a KeyMap],
    opname: &str,
    properties: Option<&Properties>,
    is_strict: bool,
    filter: Option<&dyn Fn(&KeyMap, &KeyMapItem) -> bool>,
    owner_ids: &[String],
    actions: &mut Vec<KeymapAction>,
) -> Option<(&'a KeyMap, usize)> {
    for km in lists {
        if km.poll(owner_ids, "", actions) {
            if let Some(i) = item_find_in_keymap(km, opname, properties, is_strict, filter) {
                return Some((km, i));
            }
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
pub fn item_find<'a>(
    handlers: &HandlerLists<'a>,
    opname: &str,
    opcontext: OpCallContext,
    properties: Option<&Properties>,
    is_strict_in: bool,
    operator_flag: Option<u32>,
    operator_prop: Option<&str>,
    filter: Option<&dyn Fn(&KeyMap, &KeyMapItem) -> bool>,
    owner_ids: &[String],
    actions: &mut Vec<KeymapAction>,
) -> Option<(&'a KeyMap, usize)> {
    let is_strict = is_strict_in
        && operator_flag.is_none_or(|f| f & OPTYPE_MACRO == 0);
    let search = |props: Option<&Properties>,
                  actions: &mut Vec<KeymapAction>|
     -> Option<(&'a KeyMap, usize)> {
        if handlers.has_window {
            if let Some(r) = find_in_handlers(&handlers.modal, opname, props, is_strict, filter, owner_ids, actions) {
                return Some(r);
            }
            if let Some(r) = find_in_handlers(&handlers.window, opname, props, is_strict, filter, owner_ids, actions) {
                return Some(r);
            }
        }
        if handlers.has_area {
            if let Some(r) = find_in_handlers(&handlers.area, opname, props, is_strict, filter, owner_ids, actions) {
                return Some(r);
            }
        }
        match opcontext {
            OpCallContext::ExecRegionWin | OpCallContext::InvokeRegionWin => {
                if handlers.has_area {
                    let list = if handlers.has_region && handlers.region_type == RGN_TYPE_WINDOW {
                        &handlers.region
                    } else {
                        &handlers.region_window
                    };
                    return find_in_handlers(list, opname, props, is_strict, filter, owner_ids, actions);
                }
                None
            }
            OpCallContext::ExecRegionChannels | OpCallContext::InvokeRegionChannels => {
                let list = if handlers.region_type == RGN_TYPE_CHANNELS {
                    &handlers.region
                } else {
                    &handlers.region_channels
                };
                find_in_handlers(list, opname, props, is_strict, filter, owner_ids, actions)
            }
            OpCallContext::ExecRegionPreview | OpCallContext::InvokeRegionPreview => {
                let list = if handlers.region_type == RGN_TYPE_PREVIEW {
                    &handlers.region
                } else {
                    &handlers.region_preview
                };
                find_in_handlers(list, opname, props, is_strict, filter, owner_ids, actions)
            }
            _ => {
                if handlers.has_region {
                    find_in_handlers(&handlers.region, opname, props, is_strict, filter, owner_ids, actions)
                } else {
                    None
                }
            }
        }
    };
    if let Some(r) = search(properties, actions) {
        return Some(r);
    }
    // Enum-menu prop retry with that property unset.
    if let (Some(props), Some(prop)) = (properties, operator_prop) {
        if props.iter().any(|(k, _)| k == prop) {
            let reduced: Properties =
                props.iter().filter(|(k, _)| k != prop).cloned().collect();
            return search(Some(&reduced), actions);
        }
    }
    None
}

fn filter_is_visible(_km: &KeyMap, kmi: &KeyMapItem) -> bool {
    !key_event_string(kmi.type_, false, Platform::Unix).is_empty() && !is_actionzone(kmi.type_)
}
#[allow(clippy::too_many_arguments)]
pub fn key_event_operator_string(
    handlers: &HandlerLists,
    opname: &str,
    opcontext: OpCallContext,
    properties: Option<&Properties>,
    is_strict: bool,
    operator_flag: Option<u32>,
    operator_prop: Option<&str>,
    owner_ids: &[String],
    platform: Platform,
    actions: &mut Vec<KeymapAction>,
) -> Option<String> {
    let (km, i) = item_find(
        handlers,
        opname,
        opcontext,
        properties,
        is_strict,
        operator_flag,
        operator_prop,
        Some(&filter_is_visible),
        owner_ids,
        actions,
    )?;
    item_to_string(&km.items[i], false, platform)
}
#[allow(clippy::too_many_arguments)]
pub fn key_event_operator<'a>(
    handlers: &HandlerLists<'a>,
    opname: &str,
    opcontext: OpCallContext,
    properties: Option<&Properties>,
    include_mask: i16,
    exclude_mask: i16,
    operator_flag: Option<u32>,
    operator_prop: Option<&str>,
    owner_ids: &[String],
    actions: &mut Vec<KeymapAction>,
) -> Option<(&'a KeyMap, usize)> {
    let use_mask = include_mask != EVT_TYPE_MASK_ALL || exclude_mask != 0;
    let filter = |km: &KeyMap, kmi: &KeyMapItem| {
        (!use_mask
            || (event_type_mask_test(kmi.type_, include_mask)
                && !event_type_mask_test(kmi.type_, exclude_mask)))
            && filter_is_visible(km, kmi)
    };
    item_find(
        handlers,
        opname,
        opcontext,
        properties,
        true,
        operator_flag,
        operator_prop,
        Some(&filter),
        owner_ids,
        actions,
    )
}
pub fn key_event_operator_from_keymap(
    keymap: &KeyMap,
    opname: &str,
    properties: Option<&Properties>,
    include_mask: i16,
    exclude_mask: i16,
) -> Option<usize> {
    let use_mask = include_mask != EVT_TYPE_MASK_ALL || exclude_mask != 0;
    let filter = |km: &KeyMap, kmi: &KeyMapItem| {
        (!use_mask
            || (event_type_mask_test(kmi.type_, include_mask)
                && !event_type_mask_test(kmi.type_, exclude_mask)))
            && filter_is_visible(km, kmi)
    };
    item_find_in_keymap(keymap, opname, properties, true, Some(&filter))
}

/// Conflict test; `map_type` applies userdef event mapping to both types.
pub fn item_compare(
    k1: &KeyMapItem,
    k2: &KeyMapItem,
    map_type: impl Fn(i16) -> i16,
) -> bool {
    if k1.flag & KMI_INACTIVE != 0 || k2.flag & KMI_INACTIVE != 0 {
        return false;
    }
    let (t1, t2) = (map_type(k1.type_), map_type(k2.type_));
    if t1 != KM_ANY && t2 != KM_ANY && t1 != t2 {
        return false;
    }
    if k1.val != KM_ANY && k2.val != KM_ANY {
        if k1.val == KM_CLICK && !matches!(k2.val, KM_PRESS | KM_RELEASE | KM_CLICK) {
            return false;
        }
        if k2.val == KM_CLICK && !matches!(k1.val, KM_PRESS | KM_RELEASE | KM_CLICK) {
            return false;
        }
        if k1.val != k2.val {
            return false;
        }
        if k1.val == KM_PRESS_DRAG && k1.direction != k2.direction {
            return false;
        }
    }
    for (a, b) in [
        (k1.shift, k2.shift),
        (k1.ctrl, k2.ctrl),
        (k1.alt, k2.alt),
        (k1.oskey, k2.oskey),
        (k1.hyper, k2.hyper),
    ] {
        if i16::from(a) != KM_ANY && i16::from(b) != KM_ANY && a != b {
            return false;
        }
    }
    k1.keymodifier == k2.keymodifier
}

pub fn bool_as_string(test: bool) -> &'static str {
    if test { "ON" } else { "OFF" }
}

/* Manager: configs, update machinery, restore, match. */
pub const UPDATE_RECONFIGURE: u8 = 1 << 0;
pub const UPDATE_OPERATORTYPE: u8 = 1 << 1;
pub const UPDATE_POSTPONE: u8 = 1 << 2;

#[derive(Clone, Debug, Default)]
pub struct KeymapManager {
    pub keyconfigs: Vec<KeyConfig>,
    pub defaultconf: Option<String>,
    pub userconf: Option<String>,
    pub addonconf: Option<String>,
    /// `U.user_keymaps` (diff storage in preferences).
    pub user_keymaps: Vec<KeyMap>,
    pub keyconfigstr: String,
    pub init_flag_keyconfig: bool,
    pub user_dirty: bool,
    pub app_template: String,
    pub workspace_owner_ids: Vec<String>,
    pub known_operators: Vec<String>,
    pub update_flag: u8,
    suppress_flag: u8,
    suppress_count: i8,
    pub actions: Vec<KeymapAction>,
}

impl KeymapManager {
    pub fn new() -> Self {
        Self::default()
    }
    fn config_index(&self, idname: &str) -> Option<usize> {
        self.keyconfigs.iter().position(|c| c.idname == idname)
    }
    pub fn keyconfig_new(&mut self, idname: &str, user_defined: bool) -> usize {
        debug_assert!(self.config_index(idname).is_none());
        self.keyconfigs.push(KeyConfig {
            idname: trunc(idname, KMAP_MAX_NAME),
            flag: if user_defined { KEYCONF_USER } else { 0 },
            keymaps: Vec::new(),
        });
        self.keyconfigs.len() - 1
    }
    pub fn keyconfig_ensure(&mut self, idname: &str, user_defined: bool) -> usize {
        if let Some(i) = self.config_index(idname) {
            if self.defaultconf.as_deref() == Some(idname) {
                // Keep modal items/poll: clear items only.
                for km in &mut self.keyconfigs[i].keymaps {
                    km.clear();
                }
            } else {
                self.keyconfigs[i].clear();
            }
            return i;
        }
        self.keyconfig_new(idname, user_defined)
    }
    pub fn keyconfig_remove(&mut self, idname: &str) {
        let Some(i) = self.config_index(idname) else { return };
        if self.keyconfigstr == idname {
            if let Some(d) = self.defaultconf.clone() {
                self.keyconfigstr = d;
            }
            self.user_dirty = true;
            self.update_tag(None, None);
        }
        self.keyconfigs.remove(i);
        for slot in [&mut self.defaultconf, &mut self.userconf, &mut self.addonconf] {
            if slot.as_deref() == Some(idname) {
                *slot = None;
            }
        }
    }
    pub fn keyconfig_active(&self) -> Option<&str> {
        if self.config_index(&self.keyconfigstr).is_some() {
            Some(&self.keyconfigstr)
        } else {
            self.defaultconf.as_deref()
        }
    }
    pub fn keyconfig_set_active(&mut self, idname: &str) {
        self.keyconfig_update(false);
        self.keyconfigstr = trunc(idname, KMAP_MAX_NAME);
        if self.init_flag_keyconfig {
            self.user_dirty = true;
        }
        self.update_tag(None, None);
        self.keyconfig_update(false);
    }

    pub fn update_tag(&mut self, keymap: Option<(&str, i16, i16)>, item: Option<(&str, i16)>) {
        self.update_flag |= UPDATE_RECONFIGURE;
        if let Some((idname, spaceid, regionid)) = keymap {
            for kc in &mut self.keyconfigs {
                for km in &mut kc.keymaps {
                    if km.idname == idname && km.spaceid == spaceid && km.regionid == regionid {
                        km.flag |= KEYMAP_UPDATE;
                    }
                }
            }
        }
        if let Some((km_idname, item_id)) = item {
            for kc in &mut self.keyconfigs {
                for km in &mut kc.keymaps {
                    if km.idname == km_idname {
                        for kmi in &mut km.items {
                            if kmi.id == item_id {
                                kmi.flag |= KMI_UPDATE;
                            }
                        }
                    }
                }
            }
        }
        self.actions.push(KeymapAction::UpdateTag {
            keymap: keymap.map(|k| k.0.to_string()),
            item_id: item.map(|i| i.1),
        });
    }
    pub fn update_operatortype_tag(&mut self) {
        self.update_flag |= UPDATE_OPERATORTYPE;
    }
    pub fn update_suppress_begin(&mut self) {
        debug_assert_eq!(self.suppress_count, 0);
        self.suppress_count += 1;
        self.suppress_flag = self.update_flag;
    }
    pub fn update_suppress_end(&mut self) {
        debug_assert_eq!(self.suppress_count, 1);
        self.suppress_count -= 1;
        self.update_flag = self.suppress_flag;
        self.suppress_flag = 0;
    }
    pub fn update_postpone_begin(&mut self) {
        self.update_flag |= UPDATE_POSTPONE;
    }
    pub fn update_postpone_end(&mut self) {
        self.update_flag &= !UPDATE_POSTPONE;
    }

    fn config_keymaps(&self, name: &Option<String>) -> Vec<KeyMap> {
        name.as_ref()
            .and_then(|n| self.config_index(n))
            .map(|i| self.keyconfigs[i].keymaps.clone())
            .unwrap_or_default()
    }
    fn preset_keymap(&self, km: &KeyMap) -> Option<KeyMap> {
        let active = self.keyconfig_active().map(str::to_string);
        let active_maps = self.config_keymaps(&active);
        if let Some(found) = list_find(&active_maps, &km.idname, km.spaceid, km.regionid) {
            return Some(found.clone());
        }
        let default_maps = self.config_keymaps(&self.defaultconf);
        list_find(&default_maps, &km.idname, km.spaceid, km.regionid).cloned()
    }

    pub fn modalkeymap_ensure(
        &mut self,
        config: &str,
        idname: &str,
        items: &[EnumItem],
    ) -> Option<usize> {
        let ci = self.config_index(config)?;
        let ki = self.keyconfigs[ci].ensure_keymap(idname, SPACE_EMPTY, RGN_TYPE_WINDOW);
        self.keyconfigs[ci].keymaps[ki].flag |= KEYMAP_MODAL;
        if self.defaultconf.as_deref() != Some(config) {
            let default_maps = self.config_keymaps(&self.defaultconf);
            if let Some(d) = list_find(&default_maps, idname, SPACE_EMPTY, RGN_TYPE_WINDOW) {
                let (mi, poll, pmi) = (d.modal_items.clone(), d.poll_result, d.has_poll_modal_item);
                let km = &mut self.keyconfigs[ci].keymaps[ki];
                km.modal_items = mi;
                km.poll_result = poll;
                km.has_poll_modal_item = pmi;
            }
        }
        if !items.is_empty() {
            self.keyconfigs[ci].keymaps[ki].modal_items = items.to_vec();
        }
        Some(ki)
    }
    /// Assign modal keymap to an operator; unknown operator logs an error.
    pub fn modalkeymap_assign(&mut self, opname: &str) -> bool {
        if self.known_operators.iter().any(|o| o == opname) {
            true
        } else {
            self.actions
                .push(KeymapAction::LogError(format!("unknown operator '{opname}' in modal keymap")));
            false
        }
    }
    fn user_modal_keymap_set_items(&self, km: &mut KeyMap) {
        if km.flag & KEYMAP_MODAL == 0 || !km.modal_items.is_empty() {
            return;
        }
        let default_maps = self.config_keymaps(&self.defaultconf);
        let Some(d) = list_find(&default_maps, &km.idname, SPACE_EMPTY, RGN_TYPE_WINDOW) else {
            return;
        };
        km.modal_items = d.modal_items.clone();
        km.poll_result = d.poll_result;
        km.has_poll_modal_item = d.has_poll_modal_item;
        if !km.modal_items.is_empty() {
            let items = km.modal_items.clone();
            for kmi in &mut km.items {
                if !kmi.propvalue_str.is_empty() {
                    if let Some(it) = items.iter().find(|it| it.identifier == kmi.propvalue_str) {
                        kmi.propvalue = it.value;
                    }
                    kmi.propvalue_str.clear();
                }
            }
        }
    }

    pub fn keymap_active(&self, keymap: Option<&KeyMap>) -> Option<KeyMap> {
        let keymap = keymap?;
        let user_maps = self.config_keymaps(&self.userconf);
        if let Some(km) = list_find(&user_maps, &keymap.idname, keymap.spaceid, keymap.regionid) {
            return Some(km.clone());
        }
        Some(keymap.clone())
    }
    pub fn find_all(&self, idname: &str, spaceid: i16, regionid: i16) -> Option<KeyMap> {
        let user_maps = self.config_keymaps(&self.userconf);
        list_find(&user_maps, idname, spaceid, regionid).cloned()
    }
    pub fn find_all_spaceid_or_empty(&self, idname: &str, spaceid: i16, regionid: i16) -> Option<KeyMap> {
        let user_maps = self.config_keymaps(&self.userconf);
        list_find_spaceid_or_empty(&user_maps, idname, spaceid, regionid).cloned()
    }

    pub fn keyconfig_update_on_startup(&mut self) {
        self.update_flag &= !UPDATE_OPERATORTYPE;
        self.keyconfig_update_ex(false);
    }
    pub fn keyconfig_update(&mut self, keep_properties: bool) {
        self.keyconfig_update_ex(keep_properties);
    }
    pub fn keyconfig_update_ex(&mut self, keep_properties: bool) {
        if self.update_flag == 0 || self.update_flag & UPDATE_POSTPONE != 0 {
            return;
        }
        let mut compat_update = false;
        let mut dropbox_update = false;
        if self.update_flag & UPDATE_OPERATORTYPE != 0 {
            let known = self.known_operators.clone();
            let update_list = |list: &mut [KeyMap]| {
                for km in list.iter_mut() {
                    for kmi in &mut km.items {
                        kmi.properties_update_ot(keep_properties, &known);
                    }
                    for kmdi in &mut km.diff_items {
                        if let Some(a) = &mut kmdi.add_item {
                            a.properties_update_ot(keep_properties, &known);
                        }
                        if let Some(r) = &mut kmdi.remove_item {
                            r.properties_update_ot(keep_properties, &known);
                        }
                    }
                }
            };
            update_list(&mut self.user_keymaps);
            for kc in &mut self.keyconfigs {
                update_list(&mut kc.keymaps);
            }
            dropbox_update = true;
            self.update_flag &= !UPDATE_OPERATORTYPE;
        }
        if self.update_flag & UPDATE_RECONFIGURE != 0 {
            for km in &mut self.user_keymaps {
                if km.flag & KEYMAP_MODAL == 0 {
                    for kmdi in &mut km.diff_items {
                        if let Some(a) = &mut kmdi.add_item {
                            a.properties_set();
                        }
                        if let Some(r) = &mut kmdi.remove_item {
                            r.properties_set();
                        }
                    }
                    for kmi in &mut km.items {
                        kmi.properties_set();
                    }
                }
            }
            // Diff modified userconf keymaps into U.user_keymaps.
            let user_maps = self.config_keymaps(&self.userconf);
            let addon_maps = self.config_keymaps(&self.addonconf);
            for km in &user_maps {
                let mut km = km.clone();
                let mut updated = km.flag & KEYMAP_UPDATE != 0;
                km.flag &= !KEYMAP_UPDATE;
                for kmi in &mut km.items {
                    updated |= kmi.flag & KMI_UPDATE != 0;
                    kmi.flag &= !KMI_UPDATE;
                }
                if updated {
                    if let Some(defaultmap) = self.preset_keymap(&km) {
                        let addonmap =
                            list_find(&addon_maps, &km.idname, km.spaceid, km.regionid).cloned();
                        self.diff_update(&defaultmap, addonmap.as_ref(), &km);
                    }
                }
            }
            // Rebuild userconf from default + addon + user preferences.
            let default_maps = self.config_keymaps(&self.defaultconf);
            let mut rebuilt: Vec<KeyMap> = Vec::new();
            for km in &default_maps {
                let Some(mut defaultmap) = self.preset_keymap(km) else { continue };
                self.user_modal_keymap_set_items(&mut defaultmap);
                let addonmap =
                    list_find(&addon_maps, &km.idname, km.spaceid, km.regionid).cloned();
                let usermap =
                    list_find(&self.user_keymaps, &km.idname, km.spaceid, km.regionid).cloned();
                compat_update |= usermap.as_ref().is_some_and(|u| u.flag & KEYMAP_DIFF == 0);
                let mut kmn = patch_update(
                    &user_maps,
                    &defaultmap,
                    addonmap.as_ref(),
                    usermap.as_ref(),
                );
                kmn.modal_items = km.modal_items.clone();
                kmn.poll_result = km.poll_result;
                kmn.has_poll_modal_item = km.has_poll_modal_item;
                rebuilt.push(kmn);
            }
            if let Some(user_name) = self.userconf.clone() {
                if let Some(ci) = self.config_index(&user_name) {
                    // Preserve userconf keymaps not covered by defaults.
                    for old in &self.keyconfigs[ci].keymaps {
                        if list_find_index(&rebuilt, &old.idname, old.spaceid, old.regionid).is_none()
                            && list_find_index(&default_maps, &old.idname, old.spaceid, old.regionid).is_none()
                        {
                            rebuilt.push(old.clone());
                        }
                    }
                    self.keyconfigs[ci].keymaps = rebuilt;
                }
            }
            dropbox_update = true;
            self.update_flag &= !UPDATE_RECONFIGURE;
        }
        debug_assert_eq!(self.update_flag, 0);
        if compat_update {
            self.update_tag(None, None);
            self.keyconfig_update(keep_properties);
        }
        if dropbox_update {
            self.actions.push(KeymapAction::DropboxUpdate);
        }
    }

    fn diff_update(&mut self, defaultmap: &KeyMap, addonmap: Option<&KeyMap>, km: &KeyMap) {
        let origmap = defaultmap.clone();
        let mut effective = defaultmap.clone();
        if let Some(addon) = addonmap {
            effective = defaultmap.copy_data();
            addon_add(&mut effective, addon);
        }
        if let Some(i) = list_find_index(&self.user_keymaps, &km.idname, km.spaceid, km.regionid) {
            self.user_keymaps.remove(i);
        }
        let mut diffmap = KeyMap::new(&km.idname, km.spaceid, km.regionid, None);
        diffmap.flag |= KEYMAP_DIFF;
        if effective.flag & KEYMAP_MODAL != 0 {
            diffmap.flag |= KEYMAP_MODAL;
        }
        let mut sync = Vec::new();
        keymap_diff(&mut diffmap, &effective, km, &origmap, addonmap, &mut sync);
        if !diffmap.diff_items.is_empty() {
            self.user_keymaps.push(diffmap);
        }
    }

    pub fn item_restore_to_default(&mut self, keymap: &mut KeyMap, item_index: usize) {
        let Some(mut defaultmap) = self.preset_keymap(keymap) else { return };
        let addon_maps = self.config_keymaps(&self.addonconf);
        if let Some(addon) =
            list_find(&addon_maps, &keymap.idname, keymap.spaceid, keymap.regionid).cloned()
        {
            defaultmap = defaultmap.copy_data();
            addon_add(&mut defaultmap, &addon);
        }
        let Some(orig_idx) = defaultmap.find_id(keymap.items[item_index].id) else { return };
        let orig = defaultmap.items[orig_idx].clone();
        let kmi = &mut keymap.items[item_index];
        if orig.idname != kmi.idname {
            kmi.idname = orig.idname.clone();
            kmi.properties_reset(None);
        }
        if orig.properties.is_some() {
            kmi.properties = orig.properties.clone();
            kmi.has_ptr = true;
            kmi.ptr_ot = Some(kmi.idname.clone());
        }
        kmi.propvalue = orig.propvalue;
        kmi.type_ = orig.type_;
        kmi.val = orig.val;
        kmi.shift = orig.shift;
        kmi.ctrl = orig.ctrl;
        kmi.alt = orig.alt;
        kmi.oskey = orig.oskey;
        kmi.hyper = orig.hyper;
        kmi.keymodifier = orig.keymodifier;
        kmi.maptype = orig.maptype;
        kmi.flag = (kmi.flag & !(KMI_REPEAT_IGNORE | KMI_INACTIVE))
            | (orig.flag & (KMI_REPEAT_IGNORE | KMI_INACTIVE));
        let (km_id, item_id) = (keymap.idname.clone(), kmi.id);
        self.update_tag(Some((&km_id, keymap.spaceid, keymap.regionid)), Some((&km_id, item_id)));
    }
    pub fn keymap_restore_to_default(&mut self, keymap: &KeyMap) {
        if let Some(i) =
            list_find_index(&self.user_keymaps, &keymap.idname, keymap.spaceid, keymap.regionid)
        {
            self.user_keymaps.remove(i);
            self.update_tag(None, None);
            self.keyconfig_update(false);
        }
    }

    /// RNA-facing match lookup between user and addon/active keymaps.
    pub fn item_find_match(
        &mut self,
        km_base: &KeyMap,
        km_match: &KeyMap,
        kmi_match_index: usize,
    ) -> Option<usize> {
        if self.update_flag != 0 {
            self.actions.push(KeymapAction::Report {
                warning: true,
                message: "KeyMap item result may be incorrect since an update is pending, call `context.window_manager.keyconfigs.update()` to ensure matches can be found.".into(),
            });
        }
        if std::ptr::eq(km_base, km_match) {
            self.actions.push(KeymapAction::Report {
                warning: false,
                message: "KeyMaps are equal".into(),
            });
            return None;
        }
        if !km_base.is_match(km_match) {
            self.actions.push(KeymapAction::Report {
                warning: false,
                message: format!(
                    "KeyMap \"{}\" does not match \"{}\"",
                    km_base.idname, km_match.idname
                ),
            });
            return None;
        }
        let user_maps = self.config_keymaps(&self.userconf);
        let addon_maps = self.config_keymaps(&self.addonconf);
        let active_name = self.keyconfig_active().map(str::to_string);
        let active_maps = self.config_keymaps(&active_name);
        #[derive(PartialEq)]
        enum Kind {
            Unknown,
            User,
            Addon,
            Active,
        }
        let base_kind = if km_base.flag & KEYMAP_USER != 0
            && list_find(&user_maps, &km_base.idname, km_base.spaceid, km_base.regionid)
                .is_some_and(|km| km.items.len() == km_base.items.len() && km.flag == km_base.flag)
        {
            Kind::User
        } else {
            Kind::Unknown
        };
        let match_kind = if km_match.flag & KEYMAP_USER == 0 {
            if list_find(&addon_maps, &km_match.idname, km_match.spaceid, km_match.regionid)
                .is_some()
            {
                Kind::Addon
            } else if list_find(&active_maps, &km_match.idname, km_match.spaceid, km_match.regionid)
                .is_some()
            {
                Kind::Active
            } else {
                Kind::Unknown
            }
        } else {
            Kind::Unknown
        };
        if base_kind == Kind::Unknown {
            self.actions.push(KeymapAction::Report {
                warning: false,
                message: format!("KeyMap \"{}\" (base) must be a user keymap", km_base.idname),
            });
            return None;
        }
        if match_kind == Kind::Unknown {
            self.actions.push(KeymapAction::Report {
                warning: false,
                message: format!(
                    "KeyMap \"{}\" (other) must be an add-on or active keymap",
                    km_base.idname
                ),
            });
            return None;
        }
        if kmi_match_index >= km_match.items.len() {
            self.actions.push(KeymapAction::Report {
                warning: false,
                message: format!("KeyMap \"{}\" item not part of the keymap", km_base.idname),
            });
            return None;
        }
        let kmi_id = if match_kind == Kind::Addon {
            let defaultmap = self.preset_keymap(km_base)?;
            defaultmap.kmi_id + kmi_match_index as i16 + 1
        } else {
            km_match.items[kmi_match_index].id
        };
        km_base.find_id(kmi_id)
    }
}

fn patch_update(
    existing: &[KeyMap],
    defaultmap: &KeyMap,
    addonmap: Option<&KeyMap>,
    usermap: Option<&KeyMap>,
) -> KeyMap {
    let prev = list_find(existing, &defaultmap.idname, defaultmap.spaceid, defaultmap.regionid);
    let expanded = prev.map_or(0, |km| km.flag & (KEYMAP_EXPANDED | KEYMAP_CHILDREN_EXPANDED));
    let expanded_ids: Vec<i16> = prev
        .map(|km| {
            km.items
                .iter()
                .filter(|k| k.flag & KMI_EXPANDED != 0)
                .map(|k| k.id)
                .collect()
        })
        .unwrap_or_default();
    let mut km;
    if let Some(user) = usermap.filter(|u| u.flag & KEYMAP_DIFF == 0) {
        km = user.copy_data();
        for kmi in &mut km.items {
            let orig = find_item_equals(defaultmap, kmi)
                .or_else(|| find_item_equals_result(defaultmap, kmi));
            if let Some(oi) = orig {
                kmi.id = defaultmap.items[oi].id;
            } else {
                kmi.id = -km.kmi_id;
                km.kmi_id += 1;
            }
        }
        km.flag |= KEYMAP_UPDATE;
    } else {
        km = defaultmap.copy_data();
    }
    if let Some(addon) = addonmap {
        addon_add(&mut km, addon);
    }
    if usermap.is_some() {
        km.flag |= KEYMAP_USER_MODIFIED;
    }
    km.flag |= KEYMAP_USER | expanded;
    if let Some(user) = usermap.filter(|u| u.flag & KEYMAP_DIFF != 0) {
        keymap_patch(&mut km, user);
    }
    // Restore expanded flags in item order.
    let mut ids = expanded_ids.iter();
    let mut next = ids.next();
    for kmi in &mut km.items {
        if next == Some(&kmi.id) {
            kmi.flag |= KMI_EXPANDED;
            next = ids.next();
            if next.is_none() {
                break;
            }
        }
    }
    km
}

#[cfg(test)]
mod tests {
    use super::*;
    fn params(type_: i16, modifier: i32) -> KeyMapItemParams {
        KeyMapItemParams { type_, value: KM_PRESS, modifier, keymodifier: 0, direction: 0 }
    }
    #[test]
    fn add_item_ids_and_event_set() {
        let mut km = KeyMap::new("Window", SPACE_EMPTY, RGN_TYPE_WINDOW, None);
        let i = km.add_item("WM_OT_save", &params(EVT_SPACEKEY, KM_CTRL | params_mod_to_any(KM_SHIFT)));
        assert_eq!(km.items[i].id, 1);
        assert_eq!(km.items[i].ctrl, KM_MOD_HELD);
        assert_eq!(km.items[i].shift, KM_ANY as i8);
        assert_eq!(km.items[i].alt, KM_NOTHING as i8);
        km.flag |= KEYMAP_USER;
        let j = km.add_item("WM_OT_open", &params(EVT_SPACEKEY, KM_ANY as i32));
        assert_eq!(km.items[j].id, -2);
        assert_eq!(km.items[j].hyper, KM_ANY as i8);
        assert_eq!(item_to_string(&km.items[i], false, Platform::Unix).as_deref(), Some("Ctrl Space"));
    }
    #[test]
    fn diff_and_patch_roundtrip() {
        let mut default = KeyMap::new("Window", SPACE_EMPTY, RGN_TYPE_WINDOW, None);
        default.add_item("WM_OT_a", &params(EVT_SPACEKEY, 0));
        default.add_item("WM_OT_b", &params(EVT_TABKEY, 0));
        let mut user = default.copy_data();
        user.flag |= KEYMAP_USER;
        user.items[0].ctrl = KM_MOD_HELD;
        user.add_item("WM_OT_c", &params(EVT_ESCKEY, 0)); // negative id
        let mut diff = KeyMap::new("Window", SPACE_EMPTY, RGN_TYPE_WINDOW, None);
        diff.flag |= KEYMAP_DIFF;
        let mut sync = Vec::new();
        keymap_diff(&mut diff, &default, &user, &default, None, &mut sync);
        assert_eq!(diff.diff_items.len(), 2);
        let mut patched = default.copy_data();
        keymap_patch(&mut patched, &diff);
        assert_eq!(patched.items.len(), 3);
        assert_eq!(patched.items[0].ctrl, KM_MOD_HELD);
        assert!(patched.items.iter().any(|k| k.idname == "WM_OT_c"));
    }
    #[test]
    fn compare_and_map_type() {
        let mut a = KeyMapItem { type_: EVT_SPACEKEY, val: KM_CLICK, ..Default::default() };
        let mut b = a.clone();
        b.val = KM_PRESS;
        assert!(!item_compare(&a, &b, |t| t)); // click vs press: vals differ
        b.val = KM_CLICK;
        assert!(item_compare(&a, &b, |t| t));
        a.flag |= KMI_INACTIVE;
        assert!(!item_compare(&a, &b, |t| t));
        assert_eq!(KeyMapItem { type_: TIMER, ..Default::default() }.map_type_get(), KMI_TYPE_TIMER);
        assert_eq!(KeyMapItem { type_: KM_TEXTINPUT, ..Default::default() }.map_type_get(), KMI_TYPE_TEXTINPUT);
        assert_eq!(bool_as_string(true), "ON");
    }
    #[test]
    fn manager_update_rebuilds_userconf() {
        let mut m = KeymapManager::new();
        let d = m.keyconfig_new("Blender", false);
        m.defaultconf = Some("Blender".into());
        let u = m.keyconfig_new("User", true);
        m.userconf = Some("User".into());
        let a = m.keyconfig_new("Addon", false);
        m.addonconf = Some("Addon".into());
        m.keyconfigs[d].ensure_keymap("Window", SPACE_EMPTY, RGN_TYPE_WINDOW);
        m.keyconfigs[d].keymaps[0].add_item("WM_OT_a", &params(EVT_SPACEKEY, 0));
        let _ = (u, a);
        m.update_tag(None, None);
        m.keyconfig_update(false);
        let user = m.find_all("Window", SPACE_EMPTY, RGN_TYPE_WINDOW).unwrap();
        assert_eq!(user.items.len(), 1);
        assert!(user.flag & KEYMAP_USER != 0);
        assert_eq!(m.update_flag, 0);
    }
}
