//! Rust equivalent of the remote-IO (URL keyed) message type.

pub const ORIGINAL_PATH: &str =
    "source/blender/windowmanager/message_bus/intern/wm_message_bus_remote_io.cc";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written";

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

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct WmMsgParamsRemoteIo { pub remote_url: String }

/// String hash in the spirit of the upstream byte hash (FNV-1a here;
/// only equality of hashes for equal strings is relied upon).
pub fn wm_msg_remote_io_gset_hash(params: &WmMsgParamsRemoteIo) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in params.remote_url.bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}
pub fn wm_msg_remote_io_gset_cmp(a: &WmMsgParamsRemoteIo, b: &WmMsgParamsRemoteIo) -> bool {
    a.remote_url != b.remote_url
}
pub fn wm_msg_remote_io_gset_key_duplicate(
    params: &WmMsgParamsRemoteIo) -> WmMsgParamsRemoteIo {
    params.clone()
}
pub fn wm_msg_remote_io_repr(key: &WmMsgSubscribeKey) -> String {
    format!("<wmMsg_RemoteIO id='{}' values_len={}\n", key.msg.id, key.values.len())
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WmMsgTypeInfoRemoteIo {
    pub hash_fn: Option<fn(&WmMsgParamsRemoteIo) -> u32>,
    pub cmp_fn: Option<fn(&WmMsgParamsRemoteIo, &WmMsgParamsRemoteIo) -> bool>,
    pub repr_fn: Option<fn(&WmMsgSubscribeKey) -> String>,
}
pub fn wm_msgtypeinfo_init_remote_io(info: &mut WmMsgTypeInfoRemoteIo) {
    info.hash_fn = Some(wm_msg_remote_io_gset_hash);
    info.cmp_fn = Some(wm_msg_remote_io_gset_cmp);
    info.repr_fn = Some(wm_msg_remote_io_repr);
}

pub fn wm_msg_lookup_remote_io(
    bus: &WmMsgBus, params: &WmMsgParamsRemoteIo) -> Option<usize> {
    bus.lookup(&MsgKeyParams::RemoteIo { remote_url: params.remote_url.clone() })
}
pub fn wm_msg_publish_remote_io_params(bus: &mut WmMsgBus, params: &WmMsgParamsRemoteIo) {
    bus.publish_params(&MsgKeyParams::RemoteIo { remote_url: params.remote_url.clone() });
}
pub fn wm_msg_publish_remote_io(bus: &mut WmMsgBus, remote_url: &str) {
    wm_msg_publish_remote_io_params(bus,
        &WmMsgParamsRemoteIo { remote_url: remote_url.into() });
}
pub fn wm_msg_subscribe_remote_io_params(
    bus: &mut WmMsgBus, params: &WmMsgParamsRemoteIo,
    value: WmMsgSubscribeValue, id_repr: &str) {
    bus.subscribe(MsgKeyParams::RemoteIo { remote_url: params.remote_url.clone() },
                  id_repr, value);
}
pub fn wm_msg_subscribe_remote_io(
    bus: &mut WmMsgBus, remote_url: &str, value: WmMsgSubscribeValue, id_repr: &str) {
    wm_msg_subscribe_remote_io_params(bus,
        &WmMsgParamsRemoteIo { remote_url: remote_url.into() }, value, id_repr);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn url_keyed_roundtrip() {
        let a = WmMsgParamsRemoteIo { remote_url: "https://example.invalid/a".into() };
        let b = wm_msg_remote_io_gset_key_duplicate(&a);
        assert_eq!(wm_msg_remote_io_gset_hash(&a), wm_msg_remote_io_gset_hash(&b));
        assert!(!wm_msg_remote_io_gset_cmp(&a, &b));
        let mut bus = WmMsgBus::default();
        wm_msg_subscribe_remote_io(&mut bus, &a.remote_url,
            WmMsgSubscribeValue { owner: 3, ..Default::default() }, "dl");
        assert!(wm_msg_lookup_remote_io(&bus, &a).is_some());
        wm_msg_publish_remote_io(&mut bus, "https://example.invalid/other");
        assert_eq!(bus.messages_tag_count, 0);
        wm_msg_publish_remote_io(&mut bus, &a.remote_url);
        assert_eq!(bus.messages_tag_count, 1);
        assert!(wm_msg_remote_io_repr(&bus.messages[0]).contains("values_len=1"));
    }
}
