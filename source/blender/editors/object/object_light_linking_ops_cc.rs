//! Rust conversion of `source/blender/editors/object/object_light_linking_ops.cc`
//! (upstream commit 7d892b4e): light-linking receiver/blocker collection
//! operators for emitter objects.
//! Operator definitions are data tables; logic runs over stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_light_linking_ops.cc";
pub const ORIGINAL_LINES: u32 = 299;
pub const STATUS: &str =
    "written-partial: DNA light-linking collections, RNA context and depsgraph tagging omitted";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
const RU: u32 = OPTYPE_REGISTER | OPTYPE_UNDO;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub flags: u32, pub properties: &'static [&'static str],
}
const fn op(name: &'static str, idname: &'static str, description: &'static str, properties: &'static [&'static str]) -> OperatorDef {
    OperatorDef { name, idname, description, flags: RU, properties }
}
pub const OPERATORS: &[OperatorDef] = &[
    op("New Light Linking Collection", "OBJECT_OT_light_linking_receiver_collection_new",
       "Create new light linking collection used by the active emitter", &[]),
    op("New Light Linking Collection", "OBJECT_OT_light_linking_blocker_collection_new",
       "Create new light linking collection used by the active emitter", &[]),
    op("Select Light Linking Receivers", "OBJECT_OT_light_linking_receivers_select",
       "Select all objects which receive light from this emitter", &[]),
    op("Select Light Linking Blockers", "OBJECT_OT_light_linking_blockers_select",
       "Select all objects which block light from this emitter", &[]),
    op("Link Receiver Objects to Emitter", "OBJECT_OT_light_linking_receivers_link",
       "Light link selected objects to the active emitter object", &["link_state"]),
    op("Link Blockers to Emitter", "OBJECT_OT_light_linking_blockers_link",
       "Light link selected blockers to the active emitter object", &["link_state"]),
    op("Remove From Light Linking Collection", "OBJECT_OT_light_linking_unlink_from_collection",
       "Remove this object or collection from the light linking collection", &[]),
];

/// Which of the emitter's two light-linking collections an op addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightLinkingKind { Receiver, Blocker }
impl LightLinkingKind {
    pub fn collection_name(self, emitter: &str) -> String {
        match self {
            Self::Receiver => format!("Light Linking {emitter}"),
            Self::Blocker => format!("Shadow Linking {emitter}"),
        }
    }
}

/// `link_state_items`: how linked objects interact with the emitter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkState { Include, Exclude }
impl LinkState {
    pub fn identifier(self) -> &'static str {
        match self { Self::Include => "INCLUDE", Self::Exclude => "EXCLUDE" }
    }
    pub fn from_identifier(s: &str) -> Option<Self> {
        match s { "INCLUDE" => Some(Self::Include), "EXCLUDE" => Some(Self::Exclude), _ => None }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LightLinkingEntry {
    /// Object or collection name.
    pub name: String,
    pub is_collection: bool,
    pub link_state: LinkState,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LightLinkingCollection {
    pub name: String,
    pub entries: Vec<LightLinkingEntry>,
}
impl LightLinkingCollection {
    pub fn new(name: &str) -> Self { Self { name: name.to_string(), entries: Vec::new() } }
    pub fn find(&self, name: &str) -> Option<&LightLinkingEntry> {
        self.entries.iter().find(|e| e.name == name)
    }
    /// Insert or update the link state of an entry; true when changed.
    pub fn link(&mut self, name: &str, is_collection: bool, state: LinkState) -> bool {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.name == name) {
            if entry.link_state == state && entry.is_collection == is_collection { return false; }
            entry.link_state = state;
            entry.is_collection = is_collection;
            return true;
        }
        self.entries.push(LightLinkingEntry { name: name.to_string(), is_collection, link_state: state });
        true
    }
    pub fn unlink(&mut self, name: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| e.name != name);
        self.entries.len() != before
    }
    pub fn object_names(&self) -> Vec<&str> {
        self.entries.iter().filter(|e| !e.is_collection).map(|e| e.name.as_str()).collect()
    }
}

/// An emitter object (light or emissive mesh) with its two collections.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Emitter {
    pub name: String,
    pub receivers: Option<LightLinkingCollection>,
    pub blockers: Option<LightLinkingCollection>,
}
impl Emitter {
    pub fn new(name: &str) -> Self { Self { name: name.to_string(), ..Default::default() } }
    pub fn collection(&self, kind: LightLinkingKind) -> Option<&LightLinkingCollection> {
        match kind { LightLinkingKind::Receiver => self.receivers.as_ref(),
                     LightLinkingKind::Blocker => self.blockers.as_ref() }
    }
    pub fn collection_mut(&mut self, kind: LightLinkingKind) -> Option<&mut LightLinkingCollection> {
        match kind { LightLinkingKind::Receiver => self.receivers.as_mut(),
                     LightLinkingKind::Blocker => self.blockers.as_mut() }
    }
}

/// light_linking_collection_new_exec: create the collection if missing;
/// existing collection is kept (operator is idempotent upstream).
pub fn light_linking_collection_new_exec(emitter: &mut Emitter, kind: LightLinkingKind) -> bool {
    if emitter.collection(kind).is_some() { return false; }
    let collection = LightLinkingCollection::new(&kind.collection_name(&emitter.name));
    match kind {
        LightLinkingKind::Receiver => emitter.receivers = Some(collection),
        LightLinkingKind::Blocker => emitter.blockers = Some(collection),
    }
    true
}

/// light_linking_select_exec: names to select — direct object entries plus
/// members of collection entries (resolved by the caller).
pub fn light_linking_select_exec(
    emitter: &Emitter, kind: LightLinkingKind,
    collection_members: &dyn Fn(&str) -> Vec<String>,
) -> Vec<String> {
    let Some(collection) = emitter.collection(kind) else { return Vec::new() };
    let mut selected: Vec<String> = Vec::new();
    for entry in &collection.entries {
        if entry.is_collection {
            for member in collection_members(&entry.name) {
                if !selected.contains(&member) { selected.push(member); }
            }
        } else if !selected.contains(&entry.name) {
            selected.push(entry.name.clone());
        }
    }
    selected
}

/// light_linking_link_exec: ensure the collection exists, then link every
/// selected object with the given state. The emitter itself is skipped.
pub fn light_linking_link_exec(
    emitter: &mut Emitter, kind: LightLinkingKind,
    selected: &[String], state: LinkState,
) -> usize {
    light_linking_collection_new_exec(emitter, kind);
    let emitter_name = emitter.name.clone();
    let Some(collection) = emitter.collection_mut(kind) else { return 0 };
    let mut changed = 0;
    for name in selected {
        if name == &emitter_name { continue; }
        if collection.link(name, false, state) { changed += 1; }
    }
    changed
}

/// light_linking_unlink_from_collection_exec.
pub fn light_linking_unlink_from_collection_exec(
    emitter: &mut Emitter, kind: LightLinkingKind, name: &str,
) -> bool {
    emitter.collection_mut(kind).is_some_and(|c| c.unlink(name))
}

/// Effective interaction: excluded entries win over included ones, and an
/// object absent from a non-empty receiver collection receives no light.
pub fn receives_light(emitter: &Emitter, object: &str) -> bool {
    match &emitter.receivers {
        None => true,
        Some(collection) => match collection.find(object) {
            Some(entry) => entry.link_state == LinkState::Include,
            None => collection.entries.is_empty(),
        },
    }
}
pub fn blocks_light(emitter: &Emitter, object: &str) -> bool {
    match &emitter.blockers {
        None => true,
        Some(collection) => match collection.find(object) {
            Some(entry) => entry.link_state == LinkState::Include,
            None => collection.entries.is_empty(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn create_link_select_unlink() {
        let mut e = Emitter::new("Sun");
        assert!(light_linking_collection_new_exec(&mut e, LightLinkingKind::Receiver));
        assert!(!light_linking_collection_new_exec(&mut e, LightLinkingKind::Receiver));
        let changed = light_linking_link_exec(
            &mut e, LightLinkingKind::Receiver,
            &["Cube".into(), "Sun".into()], LinkState::Include);
        assert_eq!(changed, 1);
        assert!(receives_light(&e, "Cube"));
        assert!(!receives_light(&e, "Suzanne"));
        let selected = light_linking_select_exec(&e, LightLinkingKind::Receiver, &|_| Vec::new());
        assert_eq!(selected, vec!["Cube".to_string()]);
        assert!(light_linking_unlink_from_collection_exec(&mut e, LightLinkingKind::Receiver, "Cube"));
    }
    #[test]
    fn exclude_state() {
        let mut e = Emitter::new("Lamp");
        light_linking_link_exec(&mut e, LightLinkingKind::Blocker, &["Wall".into()], LinkState::Exclude);
        assert!(!blocks_light(&e, "Wall"));
        assert_eq!(LinkState::from_identifier("EXCLUDE"), Some(LinkState::Exclude));
    }
}
