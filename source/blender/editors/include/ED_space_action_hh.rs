//! Action editor space runtime: channel-sync flag plus the
//! animfilter runtime cache, and accessors for the data channels /
//! summary tree shown by the editor. Channel data is a stand-in
//! arena; sync-flag invalidation logic is real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_space_action.hh";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written-partial: animfilter channel building recorded as actions";

pub mod runtime_flag {
    pub const NEED_CHAN_SYNC: u8 = 1 << 0;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Channel {
    pub id: u64,
    pub name: String,
    pub selected: bool,
    pub visible: bool,
    pub summary: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ChannelArena {
    pub channels: Vec<Channel>,
    pub generation: u64,
}
impl ChannelArena {
    pub fn visible_selected(&self) -> Vec<u64> {
        self.channels.iter().filter(|c| c.visible && c.selected).map(|c| c.id).collect()
    }
    pub fn summary_channels(&self) -> Vec<&Channel> {
        self.channels.iter().filter(|c| c.summary).collect()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ActionSpaceAction {
    RebuildChannels,
    RebuildSummaryTree,
}

#[derive(Clone, Debug, Default)]
pub struct SpaceActionRuntime {
    pub flag: u8,
    pub data_channels: ChannelArena,
    pub summary_tree: ChannelArena,
}
impl SpaceActionRuntime {
    pub fn new() -> Self {
        Self { flag: runtime_flag::NEED_CHAN_SYNC, ..Default::default() }
    }
    pub fn needs_chan_sync(&self) -> bool { self.flag & runtime_flag::NEED_CHAN_SYNC != 0 }
    pub fn tag_chan_sync(&mut self) { self.flag |= runtime_flag::NEED_CHAN_SYNC; }
    /// Data channels, rebuilding (recorded) first when tagged.
    pub fn get_data_channels(&mut self, rebuilt: Vec<Channel>) -> (&ChannelArena, Vec<ActionSpaceAction>) {
        let mut actions = Vec::new();
        if self.needs_chan_sync() {
            self.data_channels.channels = rebuilt;
            self.data_channels.generation += 1;
            self.flag &= !runtime_flag::NEED_CHAN_SYNC;
            actions.push(ActionSpaceAction::RebuildChannels);
        }
        (&self.data_channels, actions)
    }
    /// Summary tree derived from the data channels: one summary entry
    /// per selected visible channel group name prefix.
    pub fn get_summary_tree(&mut self) -> (&ChannelArena, Vec<ActionSpaceAction>) {
        let mut actions = Vec::new();
        if self.summary_tree.generation != self.data_channels.generation {
            let mut seen: Vec<String> = Vec::new();
            self.summary_tree.channels.clear();
            for ch in self.data_channels.channels.iter().filter(|c| c.visible) {
                let group = ch.name.split('.').next().unwrap_or(&ch.name).to_string();
                if !seen.contains(&group) {
                    seen.push(group.clone());
                    self.summary_tree.channels.push(Channel {
                        id: ch.id, name: group, selected: ch.selected,
                        visible: true, summary: true });
                }
            }
            self.summary_tree.generation = self.data_channels.generation;
            actions.push(ActionSpaceAction::RebuildSummaryTree);
        }
        (&self.summary_tree, actions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sync_then_summary() {
        let mut rt = SpaceActionRuntime::new();
        let chans = vec![
            Channel { id: 1, name: "loc.x".into(), selected: true, visible: true, summary: false },
            Channel { id: 2, name: "loc.y".into(), selected: false, visible: true, summary: false },
            Channel { id: 3, name: "rot.z".into(), selected: true, visible: false, summary: false },
        ];
        let (arena, actions) = rt.get_data_channels(chans);
        assert_eq!(arena.visible_selected(), vec![1]);
        assert_eq!(actions.len(), 1);
        let (summary, _) = rt.get_summary_tree();
        assert_eq!(summary.channels.len(), 1);
        assert_eq!(summary.channels[0].name, "loc");
        assert!(!rt.needs_chan_sync());
    }
}
