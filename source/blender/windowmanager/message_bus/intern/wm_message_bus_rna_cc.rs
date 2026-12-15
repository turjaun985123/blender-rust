//! Rust equivalent of the RNA message type, including anonymous
//! (type/property-wide) subscribers and ID update/remove handling.

pub const ORIGINAL_PATH: &str =
    "source/blender/windowmanager/message_bus/intern/wm_message_bus_rna.cc";
pub const ORIGINAL_LINES: u32 = 365;
pub const STATUS: &str =
    "written-partial: RNA path resolution for persistent subscribers modelled by data_path string match, no live RNA";

pub const WM_MSG_TYPE_RNA: u32 = 0;
pub const WM_MSG_TYPE_STATIC: u32 = 1;
pub const WM_MSG_TYPE_REMOTE_IO: u32 = 2;
pub const WM_MSG_TYPE_NUM: usize = 3;

#[derive(Clone, Debug, Default)]
pub struct BContext { pub notifications: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct IdHandle(pub u64);

pub type NotifyFn = fn(&mut BContext, &WmMsgSubscribeKey, &mut WmMsgSubscribeValue);
pub type FreeDataFn = fn(&WmMsgSubscribeKey, &mut WmMsgSubscribeValue);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmMsg { pub msg_type: u32, pub id: String }

#[derive(Clone, Debug, Default)]
pub struct WmMsgSubscribeValue {
    pub owner: u64, pub user_data: u64,
    pub notify: Option<NotifyFn>, pub free_data: Option<FreeDataFn>,
    pub is_persistent: bool, pub tag: bool, pub freed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum MsgKeyParams {
    Rna { owner_id: u64, type_id: u64, data: u64, prop: u64, data_path: Option<String> },
    Static { event: i32 },
    RemoteIo { remote_url: String },
}
impl MsgKeyParams {
    pub fn msg_type(&self) -> u32 {
        match self { Self::Rna { .. } => 0, Self::Static { .. } => 1, Self::RemoteIo { .. } => 2 }
    }
}

#[derive(Clone, Debug)]
pub struct WmMsgSubscribeKey {
    pub values: Vec<WmMsgSubscribeValue>, pub msg: WmMsg, pub params: MsgKeyParams,
}
impl WmMsgSubscribeKey {
    fn snapshot(&self) -> Self {
        Self { values: Vec::new(), msg: self.msg.clone(), params: self.params.clone() }
    }
}

#[derive(Default)]
pub struct WmMsgBus {
    pub messages: Vec<WmMsgSubscribeKey>,
    pub messages_tag_count: u32,
    /// Type slots initialised by `wm_msgbus_types_init` (RNA, static, remote-IO).
    pub types_initialised: [bool; WM_MSG_TYPE_NUM],
}
impl WmMsgBus {
    pub fn lookup(&self, params: &MsgKeyParams) -> Option<usize> {
        self.messages.iter().position(|k| &k.params == params)
    }
    pub fn publish_key(&mut self, index: usize) {
        if let Some(key) = self.messages.get_mut(index) {
            for value in &mut key.values {
                if !value.tag { value.tag = true; self.messages_tag_count += 1; }
            }
        }
    }
    pub fn publish_params(&mut self, params: &MsgKeyParams) {
        if let Some(i) = self.lookup(params) { self.publish_key(i); }
    }
    pub fn subscribe(&mut self, params: MsgKeyParams, id_repr: &str,
                     value: WmMsgSubscribeValue) -> usize {
        if let Some(index) = self.lookup(&params) {
            let key = &mut self.messages[index];
            let dup = key.values.iter().any(|v|
                v.notify.map(|f| f as usize) == value.notify.map(|f| f as usize)
                    && v.owner == value.owner && v.user_data == value.user_data);
            if !dup { key.values.push(value); }
            return index;
        }
        self.messages.push(WmMsgSubscribeKey { values: vec![value],
            msg: WmMsg { msg_type: params.msg_type(), id: id_repr.into() }, params });
        self.messages.len() - 1
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PointerRna { pub owner_id: u64, pub type_id: u64, pub data: u64 }
impl PointerRna {
    pub fn has_owner_id(&self) -> bool { self.owner_id != 0 }
    pub fn has_data(&self) -> bool { self.data != 0 }
    pub fn has_type(&self) -> bool { self.type_id != 0 }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct WmMsgParamsRna {
    pub ptr: PointerRna,
    pub prop: u64,
    pub data_path: Option<String>,
}
impl WmMsgParamsRna {
    fn to_key(&self) -> MsgKeyParams {
        MsgKeyParams::Rna { owner_id: self.ptr.owner_id, type_id: self.ptr.type_id,
                            data: self.ptr.data, prop: self.prop,
                            data_path: self.data_path.clone() }
    }
}

pub fn void_hash_uint(value: u64) -> u32 {
    (value >> 32) as u32 ^ value as u32
}
pub fn wm_msg_rna_gset_hash(params: &WmMsgParamsRna) -> u32 {
    void_hash_uint(params.ptr.type_id)
        ^ void_hash_uint(params.ptr.data)
        ^ void_hash_uint(params.ptr.owner_id)
        ^ void_hash_uint(params.prop)
}
/// Note: data_path is not part of key identity upstream either.
pub fn wm_msg_rna_gset_cmp(a: &WmMsgParamsRna, b: &WmMsgParamsRna) -> bool {
    !(a.ptr.type_id == b.ptr.type_id && a.ptr.owner_id == b.ptr.owner_id
        && a.ptr.data == b.ptr.data && a.prop == b.prop)
}
pub fn wm_msg_rna_gset_key_duplicate(params: &WmMsgParamsRna) -> WmMsgParamsRna {
    params.clone()
}
pub fn wm_msg_rna_repr(key: &WmMsgSubscribeKey) -> String {
    let (type_id, prop) = match &key.params {
        MsgKeyParams::Rna { type_id, prop, .. } => (*type_id, *prop),
        _ => (0, 0),
    };
    format!("<wmMsg_RNA id='{}' type={} prop={} values_len={}\n",
            key.msg.id, type_id, prop, key.values.len())
}

fn drop_non_persistent(bus: &mut WmMsgBus, key_index: usize) {
    let key = &mut bus.messages[key_index];
    let snapshot = key.snapshot();
    let mut j = 0;
    while j < key.values.len() {
        if !key.values[j].is_persistent {
            let mut value = key.values.remove(j);
            if value.tag { bus.messages_tag_count -= 1; }
            if let Some(free) = value.free_data { free(&snapshot, &mut value); }
        } else { j += 1; }
    }
}

/// Persistent subscribers follow the ID; others are dropped. A key
/// whose data is not the ID itself needs a data_path to survive.
pub fn wm_msg_rna_update_by_id(bus: &mut WmMsgBus, id_src: IdHandle, id_dst: IdHandle) {
    let mut i = 0;
    while i < bus.messages.len() {
        let (owner_id, data, has_path) = match &bus.messages[i].params {
            MsgKeyParams::Rna { owner_id, data, data_path, .. } =>
                (*owner_id, *data, data_path.is_some()),
            _ => { i += 1; continue; }
        };
        if owner_id != id_src.0 { i += 1; continue; }
        drop_non_persistent(bus, i);
        let survives = !bus.messages[i].values.is_empty()
            && (data == owner_id || has_path);
        if survives {
            if let MsgKeyParams::Rna { owner_id, data, .. } = &mut bus.messages[i].params {
                if *data == *owner_id { *data = id_dst.0; }
                *owner_id = id_dst.0;
            }
            i += 1;
        } else {
            let mut key = bus.messages.remove(i);
            let snapshot = key.snapshot();
            for value in &mut key.values {
                if value.tag { bus.messages_tag_count -= 1; }
                if let Some(free) = value.free_data { free(&snapshot, value); }
            }
        }
    }
}

pub fn wm_msg_rna_remove_by_id(bus: &mut WmMsgBus, id: IdHandle) {
    let mut i = 0;
    while i < bus.messages.len() {
        let matches_id = matches!(&bus.messages[i].params,
            MsgKeyParams::Rna { owner_id, .. } if *owner_id == id.0);
        if matches_id {
            let mut key = bus.messages.remove(i);
            let snapshot = key.snapshot();
            for value in &mut key.values {
                if value.tag { bus.messages_tag_count -= 1; }
                if let Some(free) = value.free_data { free(&snapshot, value); }
            }
        } else { i += 1; }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WmMsgTypeInfoRna {
    pub hash_fn: Option<fn(&WmMsgParamsRna) -> u32>,
    pub cmp_fn: Option<fn(&WmMsgParamsRna, &WmMsgParamsRna) -> bool>,
    pub repr_fn: Option<fn(&WmMsgSubscribeKey) -> String>,
    pub update_by_id: Option<fn(&mut WmMsgBus, IdHandle, IdHandle)>,
    pub remove_by_id: Option<fn(&mut WmMsgBus, IdHandle)>,
}
pub fn wm_msgtypeinfo_init_rna(info: &mut WmMsgTypeInfoRna) {
    info.hash_fn = Some(wm_msg_rna_gset_hash);
    info.cmp_fn = Some(wm_msg_rna_gset_cmp);
    info.repr_fn = Some(wm_msg_rna_repr);
    info.update_by_id = Some(wm_msg_rna_update_by_id);
    info.remove_by_id = Some(wm_msg_rna_remove_by_id);
}

pub fn wm_msg_lookup_rna(bus: &WmMsgBus, params: &WmMsgParamsRna) -> Option<usize> {
    // Identity ignores data_path, matching hash/cmp above.
    bus.messages.iter().position(|key| match &key.params {
        MsgKeyParams::Rna { owner_id, type_id, data, prop, .. } =>
            *owner_id == params.ptr.owner_id && *type_id == params.ptr.type_id
                && *data == params.ptr.data && *prop == params.prop,
        _ => false,
    })
}

fn publish_lookup(bus: &mut WmMsgBus, params: &WmMsgParamsRna) {
    if let Some(index) = wm_msg_lookup_rna(bus, params) {
        bus.publish_key(index);
    }
}

/// Exact subscribers plus anonymous fallbacks: any-property for this
/// pointer, then type-wide (with and without the property).
pub fn wm_msg_publish_rna_params(bus: &mut WmMsgBus, params: &WmMsgParamsRna) {
    publish_lookup(bus, params);
    if params.ptr.has_owner_id() || params.ptr.has_data() {
        let mut anon = params.clone();
        if anon.prop != 0 {
            anon.prop = 0;
            publish_lookup(bus, &anon);
            anon.prop = params.prop;
        }
        anon.ptr.owner_id = 0;
        anon.ptr.data = 0;
        publish_lookup(bus, &anon);
        if params.prop != 0 {
            anon.prop = 0;
            publish_lookup(bus, &anon);
        }
    }
}

pub fn wm_msg_publish_rna(bus: &mut WmMsgBus, ptr: PointerRna, prop: u64) {
    wm_msg_publish_rna_params(bus,
        &WmMsgParamsRna { ptr, prop, data_path: None });
}

pub fn wm_msg_subscribe_rna_params(
    bus: &mut WmMsgBus, params: &WmMsgParamsRna,
    value: WmMsgSubscribeValue, id_repr: &str) -> usize {
    let persistent = value.is_persistent;
    let index = match wm_msg_lookup_rna(bus, params) {
        Some(existing) => {
            let key = &mut bus.messages[existing];
            let dup = key.values.iter().any(|v|
                v.notify.map(|f| f as usize) == value.notify.map(|f| f as usize)
                    && v.owner == value.owner && v.user_data == value.user_data);
            if !dup { key.values.push(value); }
            existing
        }
        None => bus.subscribe(params.to_key(), id_repr, value),
    };
    // Persistent non-ID data needs a path so it can be re-resolved.
    if persistent && params.ptr.data != params.ptr.owner_id {
        if let MsgKeyParams::Rna { data_path, .. } = &mut bus.messages[index].params {
            if data_path.is_none() {
                *data_path = params.data_path.clone()
                    .or_else(|| Some(format!("type.{}", params.ptr.type_id)));
            }
        }
    }
    index
}

pub fn wm_msg_subscribe_rna(
    bus: &mut WmMsgBus, ptr: PointerRna, prop: u64,
    value: WmMsgSubscribeValue, id_repr: &str) {
    wm_msg_subscribe_rna_params(bus,
        &WmMsgParamsRna { ptr, prop, data_path: None }, value, id_repr);
}

pub fn wm_msg_subscribe_id(
    bus: &mut WmMsgBus, id: IdHandle, value: WmMsgSubscribeValue, id_repr: &str) {
    wm_msg_subscribe_rna(bus,
        PointerRna { owner_id: id.0, type_id: 0, data: id.0 }, 0, value, id_repr);
}
pub fn wm_msg_publish_id(bus: &mut WmMsgBus, id: IdHandle) {
    wm_msg_publish_rna(bus,
        PointerRna { owner_id: id.0, type_id: 0, data: id.0 }, 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn value(owner: u64, persistent: bool) -> WmMsgSubscribeValue {
        WmMsgSubscribeValue { owner, is_persistent: persistent, ..Default::default() }
    }
    #[test]
    fn anonymous_fallbacks() {
        let mut bus = WmMsgBus::default();
        let ptr = PointerRna { owner_id: 5, type_id: 7, data: 5 };
        wm_msg_subscribe_rna(&mut bus, ptr, 11, value(1, false), "exact");
        wm_msg_subscribe_rna(&mut bus, ptr, 0, value(2, false), "any-prop");
        wm_msg_subscribe_rna(&mut bus,
            PointerRna { owner_id: 0, type_id: 7, data: 0 }, 11, value(3, false), "type");
        wm_msg_subscribe_rna(&mut bus,
            PointerRna { owner_id: 0, type_id: 7, data: 0 }, 0, value(4, false), "type-any");
        wm_msg_publish_rna(&mut bus, ptr, 11);
        assert_eq!(bus.messages_tag_count, 4);
    }
    #[test]
    fn id_update_persistence() {
        let mut bus = WmMsgBus::default();
        let ptr = PointerRna { owner_id: 5, type_id: 7, data: 99 };
        wm_msg_subscribe_rna_params(&mut bus,
            &WmMsgParamsRna { ptr, prop: 1, data_path: Some("loc".into()) },
            value(1, true), "sub");
        wm_msg_subscribe_id(&mut bus, IdHandle(5), value(2, false), "id");
        wm_msg_rna_update_by_id(&mut bus, IdHandle(5), IdHandle(6));
        assert_eq!(bus.messages.len(), 1);
        assert!(matches!(&bus.messages[0].params,
            MsgKeyParams::Rna { owner_id: 6, data: 99, .. }));
        wm_msg_rna_remove_by_id(&mut bus, IdHandle(6));
        assert!(bus.messages.is_empty());
        assert!(wm_msg_rna_repr(&WmMsgSubscribeKey {
            values: vec![], msg: WmMsg::default(),
            params: MsgKeyParams::Static { event: 0 } }).contains("values_len=0"));
    }
}
