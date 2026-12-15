// Rust equivalent of the message-bus public declarations.
// Subscribers register under a key (RNA / static / remote-IO);
// publishing tags subscribers, handling runs their callbacks once.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/message_bus/wm_message_bus.hh";
pub const ORIGINAL_LINES: u32 = 301;
pub const STATUS: &str = "written";

pub const WM_MSG_TYPE_RNA: u32 = 0;
pub const WM_MSG_TYPE_STATIC: u32 = 1;
pub const WM_MSG_TYPE_REMOTE_IO: u32 = 2;
pub const WM_MSG_TYPE_NUM: usize = 3;

pub const WM_MSG_STATICTYPE_WINDOW_DRAW: i32 = 0;
pub const WM_MSG_STATICTYPE_SCREEN_EDIT: i32 = 1;
pub const WM_MSG_STATICTYPE_FILE_READ: i32 = 2;

#[derive(Clone, Debug, Default)]
pub struct BContext { pub notifications: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct IdHandle(pub u64);

pub type WmMsgNotifyFn = fn(&mut BContext, &WmMsgSubscribeKey, &mut WmMsgSubscribeValue);
pub type WmMsgSubscribeValueFreeDataFn = fn(&WmMsgSubscribeKey, &mut WmMsgSubscribeValue);
pub type WmMsgSubscribeValueUpdateIdFn =
    fn(&mut BContext, Option<IdHandle>, Option<IdHandle>, &mut WmMsgSubscribeValue);

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct WmMsg { pub msg_type: u32, pub id: String }

#[derive(Clone, Debug, Default)]
pub struct WmMsgSubscribeValue {
    pub owner: u64,
    pub user_data: u64,
    pub notify: Option<WmMsgNotifyFn>,
    pub update_id: Option<WmMsgSubscribeValueUpdateIdFn>,
    pub free_data: Option<WmMsgSubscribeValueFreeDataFn>,
    pub is_persistent: bool,
    pub tag: bool,
}

/// Identity of a subscription key, per message type.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum MsgKeyParams {
    Rna(WmMsgParamsRna),
    Static(WmMsgParamsStatic),
    RemoteIo(WmMsgParamsRemoteIo),
}
impl MsgKeyParams {
    pub fn msg_type(&self) -> u32 {
        match self {
            Self::Rna(_) => WM_MSG_TYPE_RNA,
            Self::Static(_) => WM_MSG_TYPE_STATIC,
            Self::RemoteIo(_) => WM_MSG_TYPE_REMOTE_IO,
        }
    }
}

#[derive(Clone, Debug)]
pub struct WmMsgSubscribeKey {
    pub values: Vec<WmMsgSubscribeValue>,
    pub msg: WmMsg,
    pub params: MsgKeyParams,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct WmMsgParamsStatic { pub event: i32 }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct WmMsgStatic { pub head: WmMsg, pub params: WmMsgParamsStatic }
#[derive(Clone, Debug)]
pub struct WmMsgSubscribeKeyStatic { pub values: Vec<WmMsgSubscribeValue>, pub msg: WmMsgStatic }

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct WmMsgParamsRemoteIo { pub remote_url: String }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct WmMsgRemoteIo { pub head: WmMsg, pub params: WmMsgParamsRemoteIo }
#[derive(Clone, Debug)]
pub struct WmMsgSubscribeKeyRemoteIo {
    pub values: Vec<WmMsgSubscribeValue>, pub msg: WmMsgRemoteIo,
}

/// RNA pointer stand-in: type/owner/data identities, 0 means null.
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
    /// Property identity; 0 matches any property.
    pub prop: u64,
    pub data_path: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct WmMsgRna { pub head: WmMsg, pub params: WmMsgParamsRna }
#[derive(Clone, Debug)]
pub struct WmMsgSubscribeKeyRna { pub values: Vec<WmMsgSubscribeValue>, pub msg: WmMsgRna }

/// Per-type behaviour table (hash/cmp/duplicate/free/repr + ID hooks),
/// expressed as plain function pointers over key parameters.
#[derive(Clone, Copy, Debug, Default)]
pub struct WmMsgTypeInfo {
    pub hash_fn: Option<fn(&MsgKeyParams) -> u32>,
    pub cmp_fn: Option<fn(&MsgKeyParams, &MsgKeyParams) -> bool>,
    pub key_duplicate_fn: Option<fn(&MsgKeyParams) -> MsgKeyParams>,
    pub update_by_id: Option<fn(&mut WmMsgBus, IdHandle, IdHandle)>,
    pub remove_by_id: Option<fn(&mut WmMsgBus, IdHandle)>,
    pub repr_fn: Option<fn(&WmMsgSubscribeKey) -> String>,
}

#[derive(Default)]
pub struct WmMsgBus {
    pub types: [WmMsgTypeInfo; WM_MSG_TYPE_NUM],
    pub messages: Vec<WmMsgSubscribeKey>,
    pub messages_tag_count: u32,
}

impl WmMsgBus {
    pub fn wm_msgbus_create() -> Self {
        let mut bus = Self::default();
        bus.wm_msgbus_types_init();
        bus
    }
    pub fn wm_msgbus_types_init(&mut self) {
        // Registration of the three built-in types happens in their
        // own modules; here the slots are reset to a known state.
        self.types = [WmMsgTypeInfo::default(); WM_MSG_TYPE_NUM];
    }
    pub fn wm_msgbus_destroy(&mut self) {
        self.messages.clear();
        self.messages_tag_count = 0;
    }
    pub fn lookup(&self, params: &MsgKeyParams) -> Option<usize> {
        self.messages.iter().position(|key| &key.params == params)
    }
    /// Subscribe, de-duplicating identical (notify, owner, user_data).
    pub fn wm_msg_subscribe_with_key(
        &mut self, params: MsgKeyParams, id_repr: &str, value: WmMsgSubscribeValue,
    ) -> usize {
        if let Some(index) = self.lookup(&params) {
            let key = &mut self.messages[index];
            let duplicate = key.values.iter().any(|v| {
                v.notify.map(|f| f as usize) == value.notify.map(|f| f as usize)
                    && v.owner == value.owner && v.user_data == value.user_data
            });
            if !duplicate { key.values.push(value); }
            return index;
        }
        self.messages.push(WmMsgSubscribeKey {
            values: vec![value],
            msg: WmMsg { msg_type: params.msg_type(), id: id_repr.into() },
            params,
        });
        self.messages.len() - 1
    }
    pub fn wm_msg_publish_with_key(&mut self, key_index: usize) {
        if let Some(key) = self.messages.get_mut(key_index) {
            for value in &mut key.values {
                if !value.tag {
                    value.tag = true;
                    self.messages_tag_count += 1;
                }
            }
        }
    }
    pub fn publish_params(&mut self, params: &MsgKeyParams) {
        if let Some(index) = self.lookup(params) {
            self.wm_msg_publish_with_key(index);
        }
    }
    /// Run tagged callbacks once each; no-op when nothing is tagged.
    pub fn wm_msgbus_handle(&mut self, ctx: &mut BContext) {
        if self.messages_tag_count == 0 { return; }
        for key_index in 0..self.messages.len() {
            for value_index in 0..self.messages[key_index].values.len() {
                if self.messages[key_index].values[value_index].tag {
                    // Split borrows: snapshot key identity for the call.
                    let key_snapshot = WmMsgSubscribeKey {
                        values: Vec::new(),
                        msg: self.messages[key_index].msg.clone(),
                        params: self.messages[key_index].params.clone(),
                    };
                    let value = &mut self.messages[key_index].values[value_index];
                    if let Some(notify) = value.notify {
                        notify(ctx, &key_snapshot, value);
                    }
                    value.tag = false;
                    self.messages_tag_count -= 1;
                }
            }
        }
        self.messages_tag_count = 0;
    }
    pub fn wm_msgbus_clear_by_owner(&mut self, owner: u64) {
        for key in &mut self.messages {
            let mut i = 0;
            while i < key.values.len() {
                if key.values[i].owner == owner {
                    let mut value = key.values.remove(i);
                    if value.tag { self.messages_tag_count -= 1; }
                    if let Some(free) = value.free_data {
                        let snapshot = WmMsgSubscribeKey {
                            values: Vec::new(), msg: key.msg.clone(),
                            params: key.params.clone() };
                        free(&snapshot, &mut value);
                    }
                } else { i += 1; }
            }
        }
        self.messages.retain(|key| !key.values.is_empty());
    }
    pub fn wm_msg_dump(&self, info: &str) -> String {
        let mut out = format!(">>>> {info}\n");
        for key in &self.messages {
            out.push_str(&format!("<wmMsg type={} id='{}' values_len={}\n",
                                  key.msg.msg_type, key.msg.id, key.values.len()));
        }
        out.push_str(&format!("<<<< {info}\n"));
        out
    }
    pub fn wm_msg_id_update(&mut self, id_src: IdHandle, id_dst: IdHandle) {
        for info in self.types {
            if let Some(update) = info.update_by_id { update(self, id_src, id_dst); }
        }
    }
    pub fn wm_msg_id_remove(&mut self, id: IdHandle) {
        for info in self.types {
            if let Some(remove) = info.remove_by_id { remove(self, id); }
        }
    }
    // Static / remote-IO / RNA convenience wrappers.
    pub fn wm_msg_publish_static(&mut self, event: i32) {
        self.publish_params(&MsgKeyParams::Static(WmMsgParamsStatic { event }));
    }
    pub fn wm_msg_subscribe_static(
        &mut self, event: i32, value: WmMsgSubscribeValue, id_repr: &str) {
        self.wm_msg_subscribe_with_key(
            MsgKeyParams::Static(WmMsgParamsStatic { event }), id_repr, value);
    }
    pub fn wm_msg_publish_remote_io(&mut self, remote_url: &str) {
        self.publish_params(&MsgKeyParams::RemoteIo(
            WmMsgParamsRemoteIo { remote_url: remote_url.into() }));
    }
    pub fn wm_msg_subscribe_remote_io(
        &mut self, remote_url: &str, value: WmMsgSubscribeValue, id_repr: &str) {
        self.wm_msg_subscribe_with_key(MsgKeyParams::RemoteIo(
            WmMsgParamsRemoteIo { remote_url: remote_url.into() }), id_repr, value);
    }
    pub fn wm_msg_publish_rna(&mut self, ptr: PointerRna, prop: u64) {
        self.publish_params(&MsgKeyParams::Rna(WmMsgParamsRna {
            ptr, prop, data_path: None }));
    }
    pub fn wm_msg_subscribe_rna(
        &mut self, ptr: PointerRna, prop: u64, value: WmMsgSubscribeValue, id_repr: &str) {
        self.wm_msg_subscribe_with_key(MsgKeyParams::Rna(WmMsgParamsRna {
            ptr, prop, data_path: None }), id_repr, value);
    }
    pub fn wm_msg_subscribe_id(
        &mut self, id: IdHandle, value: WmMsgSubscribeValue, id_repr: &str) {
        self.wm_msg_subscribe_rna(
            PointerRna { owner_id: id.0, type_id: 0, data: id.0 }, 0, value, id_repr);
    }
    pub fn wm_msg_publish_id(&mut self, id: IdHandle) {
        self.wm_msg_publish_rna(
            PointerRna { owner_id: id.0, type_id: 0, data: id.0 }, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn notify(ctx: &mut BContext, _k: &WmMsgSubscribeKey, _v: &mut WmMsgSubscribeValue) {
        ctx.notifications += 1;
    }
    fn value(owner: u64) -> WmMsgSubscribeValue {
        WmMsgSubscribeValue { owner, notify: Some(notify), ..Default::default() }
    }
    #[test]
    fn subscribe_publish_handle_dedupe() {
        let mut bus = WmMsgBus::wm_msgbus_create();
        bus.wm_msg_subscribe_static(WM_MSG_STATICTYPE_WINDOW_DRAW, value(1), "a");
        bus.wm_msg_subscribe_static(WM_MSG_STATICTYPE_WINDOW_DRAW, value(1), "a");
        assert_eq!(bus.messages[0].values.len(), 1, "duplicate subscription ignored");
        bus.wm_msg_publish_static(WM_MSG_STATICTYPE_WINDOW_DRAW);
        bus.wm_msg_publish_static(WM_MSG_STATICTYPE_WINDOW_DRAW);
        assert_eq!(bus.messages_tag_count, 1, "tagging is idempotent");
        let mut ctx = BContext::default();
        bus.wm_msgbus_handle(&mut ctx);
        assert_eq!(ctx.notifications, 1);
        assert_eq!(bus.messages_tag_count, 0);
        assert!(bus.wm_msg_dump("t").contains("values_len=1"));
    }
    #[test]
    fn clear_by_owner() {
        let mut bus = WmMsgBus::wm_msgbus_create();
        bus.wm_msg_subscribe_remote_io("https://x", value(1), "r");
        bus.wm_msg_subscribe_id(IdHandle(9), value(2), "i");
        bus.wm_msg_publish_remote_io("https://x");
        bus.wm_msgbus_clear_by_owner(1);
        assert_eq!(bus.messages.len(), 1);
        assert_eq!(bus.messages_tag_count, 0);
        bus.wm_msg_publish_id(IdHandle(9));
        let mut ctx = BContext::default();
        bus.wm_msgbus_handle(&mut ctx);
        assert_eq!(ctx.notifications, 1);
    }
}
