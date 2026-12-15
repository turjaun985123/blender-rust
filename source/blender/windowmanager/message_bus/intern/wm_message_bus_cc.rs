//! Rust equivalent of the core message-bus implementation.

pub const ORIGINAL_PATH: &str =
    "source/blender/windowmanager/message_bus/intern/wm_message_bus.cc";
pub const ORIGINAL_LINES: u32 = 235;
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

/// Initialise the three built-in message types, in upstream order.
pub fn wm_msgbus_types_init(bus: &mut WmMsgBus) {
    bus.types_initialised = [true; WM_MSG_TYPE_NUM];
}

pub fn wm_msgbus_create() -> WmMsgBus {
    let mut bus = WmMsgBus::default();
    wm_msgbus_types_init(&mut bus);
    bus
}

pub fn wm_msgbus_destroy(bus: &mut WmMsgBus) {
    for key in &mut bus.messages {
        let snapshot = key.snapshot();
        for value in &mut key.values {
            if let Some(free) = value.free_data { free(&snapshot, value); }
            value.freed = true;
        }
    }
    bus.messages.clear();
    bus.messages_tag_count = 0;
}

/// Drop every subscription belonging to `owner`, then empty keys.
pub fn wm_msgbus_clear_by_owner(bus: &mut WmMsgBus, owner: u64) {
    for key in &mut bus.messages {
        let snapshot = key.snapshot();
        let mut i = 0;
        while i < key.values.len() {
            if key.values[i].owner == owner {
                let mut value = key.values.remove(i);
                if value.tag { bus.messages_tag_count -= 1; }
                if let Some(free) = value.free_data { free(&snapshot, &mut value); }
            } else { i += 1; }
        }
    }
    bus.messages.retain(|key| !key.values.is_empty());
}

pub fn wm_msg_dump(bus: &WmMsgBus, info_str: &str) -> String {
    let mut out = format!(">>>> {info_str}\n");
    for key in &bus.messages {
        out.push_str(&format!("<wmMsg type={} id='{}' values_len={}\n",
                              key.msg.msg_type, key.msg.id, key.values.len()));
    }
    out.push_str(&format!("<<<< {info_str}\n"));
    out
}

/// Run each tagged subscriber once, clearing tags as they fire.
pub fn wm_msgbus_handle(bus: &mut WmMsgBus, ctx: &mut BContext) {
    if bus.messages_tag_count == 0 { return; }
    for key_index in 0..bus.messages.len() {
        for value_index in 0..bus.messages[key_index].values.len() {
            if bus.messages[key_index].values[value_index].tag {
                let snapshot = bus.messages[key_index].snapshot();
                let value = &mut bus.messages[key_index].values[value_index];
                if let Some(notify) = value.notify { notify(ctx, &snapshot, value); }
                value.tag = false;
                bus.messages_tag_count -= 1;
            }
        }
    }
    debug_assert_eq!(bus.messages_tag_count, 0);
    bus.messages_tag_count = 0;
}

pub fn wm_msg_subscribe_with_key(
    bus: &mut WmMsgBus, params: MsgKeyParams, id_repr: &str,
    value: WmMsgSubscribeValue) -> usize {
    debug_assert!(!id_repr.is_empty());
    bus.subscribe(params, id_repr, value)
}

pub fn wm_msg_publish_with_key(bus: &mut WmMsgBus, key_index: usize) {
    bus.publish_key(key_index);
}

/// RNA keys follow an ID rename/replace; other types ignore it.
/// Non-persistent subscribers are dropped, persistent ones re-pointed.
pub fn wm_msg_id_update(bus: &mut WmMsgBus, id_src: IdHandle, id_dst: IdHandle) {
    let mut i = 0;
    while i < bus.messages.len() {
        let is_src = matches!(&bus.messages[i].params,
            MsgKeyParams::Rna { owner_id, .. } if *owner_id == id_src.0);
        if !is_src { i += 1; continue; }
        let key = &mut bus.messages[i];
        let snapshot = key.snapshot();
        let mut j = 0;
        while j < key.values.len() {
            if !key.values[j].is_persistent {
                let mut value = key.values.remove(j);
                if value.tag { bus.messages_tag_count -= 1; }
                if let Some(free) = value.free_data { free(&snapshot, &mut value); }
            } else { j += 1; }
        }
        if key.values.is_empty() {
            bus.messages.remove(i);
            continue;
        }
        if let MsgKeyParams::Rna { owner_id, data, .. } = &mut key.params {
            if *data == *owner_id { *data = id_dst.0; }
            *owner_id = id_dst.0;
        }
        i += 1;
    }
}

pub fn wm_msg_id_remove(bus: &mut WmMsgBus, id: IdHandle) {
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

pub fn wm_msg_subscribe_value_free(
    key: &mut WmMsgSubscribeKey, value_index: usize) -> Option<WmMsgSubscribeValue> {
    if value_index >= key.values.len() { return None; }
    let snapshot = key.snapshot();
    let mut value = key.values.remove(value_index);
    if let Some(free) = value.free_data { free(&snapshot, &mut value); }
    value.freed = true;
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn notify(ctx: &mut BContext, _k: &WmMsgSubscribeKey, _v: &mut WmMsgSubscribeValue) {
        ctx.notifications += 1;
    }
    fn value(owner: u64, persistent: bool) -> WmMsgSubscribeValue {
        WmMsgSubscribeValue { owner, notify: Some(notify),
                              is_persistent: persistent, ..Default::default() }
    }
    #[test]
    fn publish_handle_clear() {
        let mut bus = wm_msgbus_create();
        assert!(bus.types_initialised.iter().all(|t| *t));
        let key = wm_msg_subscribe_with_key(&mut bus,
            MsgKeyParams::Static { event: 0 }, "draw", value(1, false));
        wm_msg_subscribe_with_key(&mut bus,
            MsgKeyParams::Static { event: 0 }, "draw", value(1, false));
        assert_eq!(bus.messages[key].values.len(), 1);
        wm_msg_publish_with_key(&mut bus, key);
        wm_msg_publish_with_key(&mut bus, key);
        assert_eq!(bus.messages_tag_count, 1);
        let mut ctx = BContext::default();
        wm_msgbus_handle(&mut bus, &mut ctx);
        assert_eq!(ctx.notifications, 1);
        assert!(wm_msg_dump(&bus, "x").contains("values_len=1"));
        wm_msgbus_clear_by_owner(&mut bus, 1);
        assert!(bus.messages.is_empty());
    }
    #[test]
    fn id_update_and_remove() {
        let mut bus = wm_msgbus_create();
        let params = MsgKeyParams::Rna { owner_id: 5, type_id: 1, data: 5,
                                         prop: 0, data_path: None };
        bus.subscribe(params, "rna", value(1, true));
        bus.subscribe(MsgKeyParams::Rna { owner_id: 5, type_id: 1, data: 5,
                                          prop: 2, data_path: None },
                      "rna2", value(2, false));
        wm_msg_id_update(&mut bus, IdHandle(5), IdHandle(6));
        assert_eq!(bus.messages.len(), 1, "non-persistent key dropped");
        assert!(matches!(&bus.messages[0].params,
            MsgKeyParams::Rna { owner_id: 6, data: 6, .. }));
        wm_msg_id_remove(&mut bus, IdHandle(6));
        assert!(bus.messages.is_empty());
        wm_msgbus_destroy(&mut bus);
    }
}
