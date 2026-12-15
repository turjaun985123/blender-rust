//! Dynamic-override tree: rule/property hierarchy build (RNA path
//! grouping), mute/remove ops, drag-reorder of rules.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_dynamic_override_tree.cc";
pub const ORIGINAL_LINES: u32 = 725;
pub const STATUS: &str =
    "written-partial: AbstractTreeView rendering, RNA path resolution, operator invocation";

#[derive(Clone, Debug, PartialEq)]
pub struct RuleProperty {
    /// Parsed RNA path segments, e.g. ["location", "x"] or
    /// ["modifiers", "[\"Bevel\"]", "width"].
    pub rna_path: Vec<String>,
    pub muted: bool,
    pub override_value: String,
}
impl RuleProperty {
    pub fn path_string(&self) -> String {
        join_rna_path(&self.rna_path)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DynamicOverrideRule {
    pub name: String,
    pub target_id: Option<String>,
    pub properties: Vec<RuleProperty>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DynamicOverride {
    pub id: usize,
    pub rules: Vec<DynamicOverrideRule>,
}

/// Join parsed RNA path segments back into a path string.
pub fn join_rna_path(segments: &[String]) -> String {
    let mut out = String::new();
    for seg in segments {
        if seg.starts_with('[') {
            out.push_str(seg);
        } else {
            if !out.is_empty() {
                out.push('.');
            }
            out.push_str(seg);
        }
    }
    out
}

/// Split an RNA path into segments: `a.b["key"].c[0]` ->
/// ["a", "b", "[\"key\"]", "c", "[0]"].
pub fn parse_rna_path(path: &str) -> Vec<String> {
    let mut segments = Vec::new();
    let mut cur = String::new();
    let mut chars = path.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '.' => {
                if !cur.is_empty() {
                    segments.push(std::mem::take(&mut cur));
                }
            }
            '[' => {
                if !cur.is_empty() {
                    segments.push(std::mem::take(&mut cur));
                }
                let mut seg = String::from("[");
                let mut in_string = false;
                for c2 in chars.by_ref() {
                    seg.push(c2);
                    if c2 == '"' {
                        in_string = !in_string;
                    } else if c2 == ']' && !in_string {
                        break;
                    }
                }
                segments.push(seg);
            }
            _ => cur.push(c),
        }
    }
    if !cur.is_empty() {
        segments.push(cur);
    }
    segments
}

#[derive(Clone, Debug, PartialEq)]
pub enum TreeNode {
    Rule {
        rule_index: usize,
        label: String,
        children: Vec<TreeNode>,
    },
    /// Intermediate RNA path group (RNAPathViewItem).
    PathGroup {
        label: String,
        /// Property indices under this group.
        property_indices: Vec<usize>,
        children: Vec<TreeNode>,
    },
    Property {
        property_index: usize,
        label: String,
    },
}

/// Label slice for a property: last segment, extended backwards
/// while segments are index/key segments (upstream label logic).
pub fn property_label_segments(path: &[String]) -> Vec<String> {
    if path.is_empty() {
        return vec![];
    }
    let mut size = 1usize;
    while size < path.len() {
        let seg = &path[path.len() - size];
        if seg.starts_with('[') {
            size += 1;
            // A key segment also pulls in its owner name.
            if size < path.len() && !path[path.len() - size].starts_with('[') {
                size += 1;
            }
        } else {
            break;
        }
    }
    path[path.len() - size..].to_vec()
}

/// `build_tree_rule_property`: group properties by shared path prefix
/// (all but the label segments), recursively.
fn build_property_nodes(rule: &DynamicOverrideRule, indices: &[usize], depth: usize) -> Vec<TreeNode> {
    // Group by the segment at `depth` when it is not part of the label.
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    let mut leaves: Vec<TreeNode> = Vec::new();
    for &i in indices {
        let path = &rule.properties[i].rna_path;
        let label_len = property_label_segments(path).len();
        if depth + label_len >= path.len() {
            leaves.push(TreeNode::Property {
                property_index: i,
                label: join_rna_path(&property_label_segments(path)),
            });
        } else {
            let key = path[depth].clone();
            if let Some((_, group)) = groups.iter_mut().find(|(k, _)| *k == key) {
                group.push(i);
            } else {
                groups.push((key, vec![i]));
            }
        }
    }
    let mut nodes: Vec<TreeNode> = groups
        .into_iter()
        .map(|(key, group)| TreeNode::PathGroup {
            label: key,
            property_indices: group.clone(),
            children: build_property_nodes(rule, &group, depth + 1),
        })
        .collect();
    nodes.extend(leaves);
    nodes
}

/// `DynamicOverrideTreeView::build_tree` (+ build_tree_rule).
pub fn build_tree(dynoverride: &DynamicOverride) -> Vec<TreeNode> {
    dynoverride
        .rules
        .iter()
        .enumerate()
        .map(|(rule_index, rule)| TreeNode::Rule {
            rule_index,
            label: rule.name.clone(),
            children: build_property_nodes(
                rule,
                &(0..rule.properties.len()).collect::<Vec<_>>(),
                0,
            ),
        })
        .collect()
}

/// Rule row: target id selector + enable/remove buttons.
#[derive(Clone, Debug, PartialEq)]
pub struct RuleRow {
    pub label: String,
    pub target_id: Option<String>,
    pub remove_op: &'static str,
}
pub fn rule_row(rule: &DynamicOverrideRule) -> RuleRow {
    RuleRow {
        label: rule.name.clone(),
        target_id: rule.target_id.clone(),
        remove_op: "SCENE_OT_dynoverride_remove_rule",
    }
}

/// Path-group row mute state: checkbox reflects all-muted.
pub fn path_group_mute_icon(rule: &DynamicOverrideRule, property_indices: &[usize]) -> &'static str {
    let all_muted = !property_indices.is_empty()
        && property_indices
            .iter()
            .all(|&i| rule.properties[i].muted);
    if all_muted {
        "CHECKBOX_DEHLT"
    } else {
        "CHECKBOX_HLT"
    }
}

/// Toggle mute for a group: if all muted, unmute all; else mute all.
pub fn toggle_mute_group(rule: &mut DynamicOverrideRule, property_indices: &[usize]) -> bool {
    let all_muted = !property_indices.is_empty()
        && property_indices.iter().all(|&i| rule.properties[i].muted);
    for &i in property_indices {
        rule.properties[i].muted = !all_muted;
    }
    !all_muted
}

pub const OP_REMOVE_RULE: &str = "SCENE_OT_dynoverride_remove_rule";
pub const OP_REMOVE_RULE_PROPERTY: &str = "SCENE_OT_dynoverride_remove_rule_property";
pub const OP_TOGGLE_MUTE: &str = "SCENE_OT_dynoverride_toggle_mute_rule_property";

/// Tree-view header buttons (add/remove rule or property).
#[derive(Clone, Debug, PartialEq)]
pub struct TreeViewButtons {
    pub add_icon: &'static str,
    pub remove_op: Option<&'static str>,
}
pub fn tree_view_buttons(has_active_rule: bool, has_active_property: bool) -> TreeViewButtons {
    TreeViewButtons {
        add_icon: "ADD",
        remove_op: if has_active_property {
            Some(OP_REMOVE_RULE_PROPERTY)
        } else if has_active_rule {
            Some(OP_REMOVE_RULE)
        } else {
            None
        },
    }
}

/// Rule editor buttons (context layout): name, target, property
/// path + override value rows.
#[derive(Clone, Debug, PartialEq)]
pub struct RuleButtons {
    pub props: Vec<String>,
}
pub fn rule_buttons(rule: &DynamicOverrideRule, active_property: Option<usize>) -> RuleButtons {
    let mut props = vec!["name".to_string(), "target_id".to_string()];
    if let Some(i) = active_property {
        if i < rule.properties.len() {
            props.push("rna_path".to_string());
            props.push("override".to_string());
        }
    }
    RuleButtons { props }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropLocation {
    Before,
    After,
    Into,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DragRule {
    pub dynoverride_id: usize,
    pub rule_index: usize,
}

/// `DynamicOverrideDropTarget::can_drop`.
pub fn can_drop(dynoverride: &DynamicOverride, drag: DragRule, is_rule_drag: bool) -> bool {
    is_rule_drag && drag.dynoverride_id == dynoverride.id
}
pub fn drop_tooltip(
    dynoverride: &DynamicOverride,
    drag: DragRule,
    drop_index: usize,
    location: DropLocation,
) -> String {
    let drag_name = &dynoverride.rules[drag.rule_index].name;
    let drop_name = &dynoverride.rules[drop_index].name;
    match location {
        DropLocation::Before => format!("Move {drag_name} above {drop_name}"),
        DropLocation::After => format!("Move {drag_name} below {drop_name}"),
        DropLocation::Into => String::new(),
    }
}

/// `on_drop` / rule_move: reorder rules, false for self/into/foreign.
pub fn on_drop(
    dynoverride: &mut DynamicOverride,
    drag: DragRule,
    drop_index: usize,
    location: DropLocation,
) -> Option<usize> {
    if !can_drop(dynoverride, drag, true) || drag.rule_index == drop_index {
        return None;
    }
    if location == DropLocation::Into {
        return None;
    }
    let rule = dynoverride.rules.remove(drag.rule_index);
    let mut to = drop_index;
    if drag.rule_index < to {
        to -= 1;
    }
    let insert_at = match location {
        DropLocation::Before => to,
        DropLocation::After => to + 1,
        DropLocation::Into => unreachable!(),
    };
    dynoverride.rules.insert(insert_at, rule);
    Some(insert_at)
}

/// `template_dynamic_override_tree`: None without an active object
/// dynamic override.
pub fn template_dynamic_override_tree(
    dynoverride: Option<&DynamicOverride>,
) -> Option<Vec<TreeNode>> {
    dynoverride.map(build_tree)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> DynamicOverride {
        DynamicOverride {
            id: 1,
            rules: vec![
                DynamicOverrideRule {
                    name: "Rule A".into(),
                    target_id: Some("Cube".into()),
                    properties: vec![
                        RuleProperty {
                            rna_path: parse_rna_path("location.x"),
                            muted: false,
                            override_value: "1.0".into(),
                        },
                        RuleProperty {
                            rna_path: parse_rna_path("location.y"),
                            muted: true,
                            override_value: "2.0".into(),
                        },
                        RuleProperty {
                            rna_path: parse_rna_path("modifiers[\"Bevel\"].width"),
                            muted: false,
                            override_value: "0.1".into(),
                        },
                    ],
                },
                DynamicOverrideRule {
                    name: "Rule B".into(),
                    target_id: None,
                    properties: vec![],
                },
            ],
        }
    }
    #[test]
    fn path_parse_and_join() {
        let segs = parse_rna_path("modifiers[\"Bevel\"].width");
        assert_eq!(segs, vec!["modifiers", "[\"Bevel\"]", "width"]);
        assert_eq!(join_rna_path(&segs), "modifiers[\"Bevel\"].width");
        assert_eq!(
            property_label_segments(&parse_rna_path("pose.bones[\"Arm\"].location")),
            vec!["location"]
        );
        assert_eq!(
            property_label_segments(&parse_rna_path("a[0]")),
            vec!["a", "[0]"]
        );
    }
    #[test]
    fn tree_groups_by_prefix() {
        let tree = build_tree(&sample());
        assert_eq!(tree.len(), 2);
        if let TreeNode::Rule { children, .. } = &tree[0] {
            // "location" group + "modifiers" group.
            assert_eq!(children.len(), 2);
            assert!(matches!(&children[0], TreeNode::PathGroup { label, .. } if label == "location"));
        } else {
            panic!("expected rule node");
        }
    }
    #[test]
    fn mute_toggle_group() {
        let mut dynoverride = sample();
        let rule = &mut dynoverride.rules[0];
        assert_eq!(path_group_mute_icon(rule, &[0, 1]), "CHECKBOX_HLT");
        assert!(toggle_mute_group(rule, &[0, 1]));
        assert_eq!(path_group_mute_icon(rule, &[0, 1]), "CHECKBOX_DEHLT");
        assert!(!toggle_mute_group(rule, &[0, 1]));
    }
    #[test]
    fn drop_reorders_rules() {
        let mut dynoverride = sample();
        let drag = DragRule {
            dynoverride_id: 1,
            rule_index: 1,
        };
        assert_eq!(
            drop_tooltip(&dynoverride, drag, 0, DropLocation::Before),
            "Move Rule B above Rule A"
        );
        assert_eq!(on_drop(&mut dynoverride, drag, 0, DropLocation::Before), Some(0));
        assert_eq!(dynoverride.rules[0].name, "Rule B");
        let foreign = DragRule {
            dynoverride_id: 9,
            rule_index: 0,
        };
        assert!(on_drop(&mut dynoverride, foreign, 1, DropLocation::After).is_none());
        assert!(on_drop(&mut dynoverride, drag, 0, DropLocation::Into).is_none());
    }
}
