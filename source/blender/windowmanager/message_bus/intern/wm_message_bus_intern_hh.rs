//! Rust equivalent of the internal message-bus declarations.

pub const ORIGINAL_PATH: &str =
    "source/blender/windowmanager/message_bus/intern/wm_message_bus_intern.hh";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written";

pub const WM_MSG_TYPE_RNA: u32 = 0;
pub const WM_MSG_TYPE_STATIC: u32 = 1;
pub const WM_MSG_TYPE_REMOTE_IO: u32 = 2;
pub const WM_MSG_TYPE_NUM: usize = 3;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmMsg {
    pub msg_type: u32,
    pub id: String,
}

#[derive(Clone, Debug, Default)]
pub struct WmMsgSubscribeValue {
    pub owner: u64,
    pub user_data: u64,
    pub is_persistent: bool,
    pub tag: bool,
    pub freed: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WmMsgSubscribeKey {
    pub values: Vec<WmMsgSubscribeValue>,
    pub msg: WmMsg,
}

/// Generic key: header plus the message payload that follows it.
#[derive(Clone, Debug, Default)]
pub struct WmMsgSubscribeKeyGeneric {
    pub head_values: Vec<WmMsgSubscribeValue>,
    pub msg: WmMsg,
}

pub fn wm_msg_subscribe_value_msg_cast(key: &WmMsgSubscribeKeyGeneric) -> &WmMsg {
    &key.msg
}
pub fn wm_msg_subscribe_value_msg_cast_mut(key: &mut WmMsgSubscribeKeyGeneric) -> &mut WmMsg {
    &mut key.msg
}

/// The bus: keys in insertion order, one hash set per message type
/// (modelled as key indices), plus the pending-tag count.
#[derive(Clone, Debug, Default)]
pub struct WmMsgBus {
    pub messages_gset: [Vec<usize>; WM_MSG_TYPE_NUM],
    pub messages: Vec<WmMsgSubscribeKey>,
    pub messages_tag_count: u32,
}

impl WmMsgBus {
    pub fn new() -> Self { Self::default() }
    pub fn rebuild_gsets(&mut self) {
        for set in &mut self.messages_gset { set.clear(); }
        for (index, key) in self.messages.iter().enumerate() {
            let ty = key.msg.msg_type as usize;
            if ty < WM_MSG_TYPE_NUM { self.messages_gset[ty].push(index); }
        }
    }
}

/// Remove one subscriber value. The caller maintains `messages_tag_count`.
pub fn wm_msg_subscribe_value_free(
    key: &mut WmMsgSubscribeKey, value_index: usize) -> Option<WmMsgSubscribeValue> {
    if value_index >= key.values.len() { return None; }
    let mut value = key.values.remove(value_index);
    value.freed = true;
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cast_and_free() {
        let mut generic = WmMsgSubscribeKeyGeneric {
            msg: WmMsg { msg_type: WM_MSG_TYPE_STATIC, id: "x".into() },
            ..Default::default() };
        assert_eq!(wm_msg_subscribe_value_msg_cast(&generic).msg_type, 1);
        wm_msg_subscribe_value_msg_cast_mut(&mut generic).id = "y".into();
        assert_eq!(generic.msg.id, "y");

        let mut key = WmMsgSubscribeKey {
            values: vec![WmMsgSubscribeValue { owner: 7, ..Default::default() }],
            ..Default::default() };
        assert!(wm_msg_subscribe_value_free(&mut key, 0).unwrap().freed);
        assert!(wm_msg_subscribe_value_free(&mut key, 0).is_none());
    }
    #[test]
    fn gsets_group_by_type() {
        let mut bus = WmMsgBus::new();
        for ty in [WM_MSG_TYPE_RNA, WM_MSG_TYPE_STATIC, WM_MSG_TYPE_RNA] {
            bus.messages.push(WmMsgSubscribeKey {
                msg: WmMsg { msg_type: ty, id: String::new() }, ..Default::default() });
        }
        bus.rebuild_gsets();
        assert_eq!(bus.messages_gset[0], vec![0, 2]);
        assert_eq!(bus.messages_gset[1], vec![1]);
        assert!(bus.messages_gset[2].is_empty());
    }
}
