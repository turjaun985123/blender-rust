//! Rust port of `source/blender/editors/animation/anim_filter_iter.cc`.
//!
//! Channel-tree iteration: expanded-row traversal with row indices
//! (for drawing and hit-testing), unconditional traversal, and
//! rule-filtered traversal (`ChannelVisitRule`).
//!
//! The channel tree is a stand-in owned tree; the traversal semantics
//! — collapse handling, row numbering, rule evaluation and the
//! ignore-children-of-visited short-circuit — are the original logic.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/anim_filter_iter.cc";
pub const ORIGINAL_LINES: u32 = 110;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationChannelType {
    Unknown,
    Data,
    Summary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelSettingKey {
    ModifiersEnabled,
    VisibleAnimEditor,
    VisibleV3d,
    Locked,
    Evaluate,
}

/// Stand-in animation channel. Summary channels own children; data
/// channels are leaves. Selection/lock/editable state stands in for
/// the channel API and settings the rules consult.
#[derive(Clone, Debug)]
pub struct AnimationChannel {
    pub label: String,
    pub channel_type: AnimationChannelType,
    pub children: Vec<AnimationChannel>,
    pub collapsed: bool,
    pub selected: bool,
    pub locked: bool,
    pub source_editable: bool,
}

impl AnimationChannel {
    pub fn data(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            channel_type: AnimationChannelType::Data,
            children: Vec::new(),
            collapsed: false,
            selected: false,
            locked: false,
            source_editable: true,
        }
    }

    pub fn summary(label: impl Into<String>, children: Vec<AnimationChannel>) -> Self {
        Self {
            label: label.into(),
            channel_type: AnimationChannelType::Summary,
            children,
            collapsed: false,
            selected: false,
            locked: false,
            source_editable: true,
        }
    }

    pub fn is_summary(&self) -> bool {
        self.channel_type == AnimationChannelType::Summary
    }

    pub fn is_collapsed(&self) -> bool {
        self.is_summary() && self.collapsed
    }

    pub fn is_selected(&self) -> bool {
        self.selected
    }

    pub fn is_setting_on(&self, key: ChannelSettingKey) -> bool {
        match key {
            ChannelSettingKey::Locked => self.locked,
            // Other settings are not consulted by the iterators.
            _ => false,
        }
    }

    pub fn is_source_editable(&self) -> bool {
        self.source_editable
    }
}

/// `ChannelVisitRule` bit flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChannelVisitRule(pub u32);

impl ChannelVisitRule {
    pub const SELECTED: Self = Self(1 << 0);
    pub const DATACHANNEL: Self = Self(1 << 1);
    pub const DATA_EDITABLE: Self = Self(1 << 2);
    pub const VISIBLE: Self = Self(1 << 3);
    pub const IGNORE_CHILDREN_OF_VISITED: Self = Self(1 << 4);
    pub const NONE: Self = Self(0);

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

impl std::ops::BitOr for ChannelVisitRule {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

fn foreach_expanded_recursive(
    channel: &AnimationChannel,
    mut row_index: i32,
    callback: &mut dyn FnMut(&AnimationChannel, i32),
) -> i32 {
    callback(channel, row_index);
    row_index += 1;
    if !channel.is_summary() || channel.is_collapsed() {
        return row_index;
    }
    for child in &channel.children {
        row_index = foreach_expanded_recursive(child, row_index, callback);
    }
    row_index
}

/// Visit every expanded (visible) channel with its row index.
/// Returns the number of rows visited. With `visit_root == false`
/// the root summary itself gets no row; a non-summary root then
/// visits nothing.
pub fn foreach_expanded(
    root: &AnimationChannel,
    visit_root: bool,
    callback: &mut dyn FnMut(&AnimationChannel, i32),
) -> i32 {
    if visit_root {
        return foreach_expanded_recursive(root, 0, callback);
    }
    if !root.is_summary() {
        return 0;
    }
    let mut row_index = 0;
    for child in &root.children {
        row_index = foreach_expanded_recursive(child, row_index, callback);
    }
    row_index
}

fn foreach_channel_recursive(
    channel: &AnimationChannel,
    callback: &mut dyn FnMut(&AnimationChannel),
) {
    callback(channel);
    if !channel.is_summary() {
        return;
    }
    for child in &channel.children {
        foreach_channel_recursive(child, callback);
    }
}

/// Visit the root summary and every descendant, collapsed or not.
pub fn foreach_channel_summary(
    root: &AnimationChannel,
    callback: &mut dyn FnMut(&AnimationChannel),
) {
    foreach_channel_recursive(root, callback);
}

/// Rule-filtered traversal. The callback runs only on channels
/// satisfying every rule bit; children are still descended into
/// (unless `IGNORE_CHILDREN_OF_VISITED` fired, or `VISIBLE` meets a
/// collapsed summary, whose children are not visible).
pub fn foreach_channel(
    channel: &AnimationChannel,
    visit_rule: ChannelVisitRule,
    callback: &mut dyn FnMut(&AnimationChannel),
) {
    let mut execute_callback = true;
    let mut visit_children = true;

    if visit_rule.contains(ChannelVisitRule::SELECTED) {
        execute_callback &= channel.is_selected();
    }
    if visit_rule.contains(ChannelVisitRule::DATACHANNEL) {
        execute_callback &= channel.channel_type == AnimationChannelType::Data;
    }
    if visit_rule.contains(ChannelVisitRule::DATA_EDITABLE) {
        execute_callback &= !channel.is_setting_on(ChannelSettingKey::Locked);
        execute_callback &= channel.is_source_editable();
    }

    if execute_callback {
        callback(channel);
        if visit_rule.contains(ChannelVisitRule::IGNORE_CHILDREN_OF_VISITED) {
            visit_children = false;
        }
    }

    if !channel.is_summary() || !visit_children {
        return;
    }
    if visit_rule.contains(ChannelVisitRule::VISIBLE) && channel.is_collapsed() {
        return;
    }
    for child in &channel.children {
        foreach_channel(child, visit_rule, callback);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> AnimationChannel {
        let mut collapsed = AnimationChannel::summary(
            "Collapsed",
            vec![AnimationChannel::data("hidden_key")],
        );
        collapsed.collapsed = true;
        let mut sel = AnimationChannel::data("loc_x");
        sel.selected = true;
        let mut locked = AnimationChannel::data("loc_y");
        locked.selected = true;
        locked.locked = true;
        AnimationChannel::summary(
            "Summary",
            vec![
                AnimationChannel::summary("Cube", vec![sel, locked]),
                collapsed,
                AnimationChannel::data("scale"),
            ],
        )
    }

    #[test]
    fn expanded_rows_skip_collapsed_children() {
        let root = tree();
        let mut rows = Vec::new();
        let count = foreach_expanded(&root, false, &mut |ch, row| {
            rows.push((row, ch.label.clone()));
        });
        assert_eq!(count, 5);
        assert_eq!(
            rows,
            vec![
                (0, "Cube".into()),
                (1, "loc_x".into()),
                (2, "loc_y".into()),
                (3, "Collapsed".into()),
                (4, "scale".into()),
            ]
        );
        // Visiting the root shifts every row by one.
        let count = foreach_expanded(&root, true, &mut |_, _| {});
        assert_eq!(count, 6);
        // Non-summary root without visit_root visits nothing.
        let leaf = AnimationChannel::data("x");
        assert_eq!(foreach_expanded(&leaf, false, &mut |_, _| {}), 0);
    }

    #[test]
    fn unconditional_traversal_reaches_collapsed_children() {
        let root = tree();
        let mut labels = Vec::new();
        foreach_channel_summary(&root, &mut |ch| labels.push(ch.label.clone()));
        assert_eq!(labels.len(), 7);
        assert!(labels.iter().any(|l| l == "hidden_key"));
    }

    #[test]
    fn rules_filter_callback_not_descent() {
        let root = tree();
        let mut labels = Vec::new();
        foreach_channel(
            &root,
            ChannelVisitRule::SELECTED | ChannelVisitRule::DATACHANNEL,
            &mut |ch| labels.push(ch.label.clone()),
        );
        assert_eq!(labels, vec!["loc_x", "loc_y"]);

        // DATA_EDITABLE additionally drops the locked channel.
        labels.clear();
        foreach_channel(
            &root,
            ChannelVisitRule::DATACHANNEL | ChannelVisitRule::DATA_EDITABLE,
            &mut |ch| labels.push(ch.label.clone()),
        );
        assert_eq!(labels, vec!["loc_x", "hidden_key", "scale"]);

        // VISIBLE stops descent into the collapsed summary.
        labels.clear();
        foreach_channel(
            &root,
            ChannelVisitRule::DATACHANNEL | ChannelVisitRule::VISIBLE,
            &mut |ch| labels.push(ch.label.clone()),
        );
        assert_eq!(labels, vec!["loc_x", "loc_y", "scale"]);
    }

    #[test]
    fn ignore_children_of_visited_prunes_subtrees() {
        let root = tree();
        let mut labels = Vec::new();
        // Root matches NONE rule, so its children are pruned at once.
        foreach_channel(
            &root,
            ChannelVisitRule::IGNORE_CHILDREN_OF_VISITED,
            &mut |ch| labels.push(ch.label.clone()),
        );
        assert_eq!(labels, vec!["Summary"]);
    }
}
