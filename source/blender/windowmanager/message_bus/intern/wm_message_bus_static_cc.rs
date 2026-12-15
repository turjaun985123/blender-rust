//! Rust equivalent of the static-event message type.

pub const ORIGINAL_PATH: &str =
    "source/blender/windowmanager/message_bus/intern/wm_message_bus_static.cc";
pub const ORIGINAL_LINES: u32 = 135;
pub const STATUS: &str = "written";

pub const WM_MSG_STATICTYPE_WINDOW_DRAW: i32 = 0;
pub const WM_MSG_STATICTYPE_SCREEN_EDIT: i32 = 1;
pub const WM_MSG_STATICTYPE_FILE_READ: i32 = 2;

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
pub struct WmMsgParamsStatic { pub event: i32 }

pub fn wm_msg_static_gset_hash(params: &WmMsgParamsStatic) -> u32 {
    params.event as u32
}
/// Upstream cmp returns true when keys differ.
pub fn wm_msg_static_gset_cmp(a: &WmMsgParamsStatic, b: &WmMsgParamsStatic) -> bool {
    a.event != b.event
}
pub fn wm_msg_static_gset_key_duplicate(params: &WmMsgParamsStatic) -> WmMsgParamsStatic {
    *params
}
pub fn wm_msg_static_repr(key: &WmMsgSubscribeKey) -> String {
    format!("<wmMsg_Static id='{}' values_len={}\n", key.msg.id, key.values.len())
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WmMsgTypeInfoStatic {
    pub hash_fn: Option<fn(&WmMsgParamsStatic) -> u32>,
    pub cmp_fn: Option<fn(&WmMsgParamsStatic, &WmMsgParamsStatic) -> bool>,
    pub repr_fn: Option<fn(&WmMsgSubscribeKey) -> String>,
}
pub fn wm_msgtypeinfo_init_static(info: &mut WmMsgTypeInfoStatic) {
    info.hash_fn = Some(wm_msg_static_gset_hash);
    info.cmp_fn = Some(wm_msg_static_gset_cmp);
    info.repr_fn = Some(wm_msg_static_repr);
}

pub fn wm_msg_lookup_static(bus: &WmMsgBus, params: &WmMsgParamsStatic) -> Option<usize> {
    bus.lookup(&MsgKeyParams::Static { event: params.event })
}
pub fn wm_msg_publish_static_params(bus: &mut WmMsgBus, params: &WmMsgParamsStatic) {
    bus.publish_params(&MsgKeyParams::Static { event: params.event });
}
pub fn wm_msg_publish_static(bus: &mut WmMsgBus, event: i32) {
    wm_msg_publish_static_params(bus, &WmMsgParamsStatic { event });
}
pub fn wm_msg_subscribe_static_params(
    bus: &mut WmMsgBus, params: &WmMsgParamsStatic,
    value: WmMsgSubscribeValue, id_repr: &str) {
    bus.subscribe(MsgKeyParams::Static { event: params.event }, id_repr, value);
}
pub fn wm_msg_subscribe_static(
    bus: &mut WmMsgBus, event: i32, value: WmMsgSubscribeValue, id_repr: &str) {
    wm_msg_subscribe_static_params(bus, &WmMsgParamsStatic { event }, value, id_repr);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hash_cmp_and_roundtrip() {
        let a = WmMsgParamsStatic { event: WM_MSG_STATICTYPE_FILE_READ };
        assert_eq!(wm_msg_static_gset_hash(&a), 2);
        assert!(!wm_msg_static_gset_cmp(&a, &wm_msg_static_gset_key_duplicate(&a)));
        assert!(wm_msg_static_gset_cmp(&a, &WmMsgParamsStatic { event: 0 }));
        let mut info = WmMsgTypeInfoStatic::default();
        wm_msgtypeinfo_init_static(&mut info);
        assert!(info.hash_fn.is_some() && info.repr_fn.is_some());

        let mut bus = WmMsgBus::default();
        wm_msg_subscribe_static(&mut bus, WM_MSG_STATICTYPE_WINDOW_DRAW,
            WmMsgSubscribeValue { owner: 1, ..Default::default() }, "draw");
        assert!(wm_msg_lookup_static(&bus, &WmMsgParamsStatic { event: 0 }).is_some());
        wm_msg_publish_static(&mut bus, WM_MSG_STATICTYPE_WINDOW_DRAW);
        assert_eq!(bus.messages_tag_count, 1);
        assert!(wm_msg_static_repr(&bus.messages[0]).contains("values_len=1"));
    }
}
