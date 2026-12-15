//! Rust equivalent of upstream `node_geometry_volume_grid_search.cc`:
//! volume grid-name search for geometry node string sockets, driven by
//! evaluation-log volume info. Live context/UI are stand-ins.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_node/node_geometry_volume_grid_search.cc";
pub const ORIGINAL_LINES: u32 = 260;
pub const STATUS: &str =
    "written-partial: live eval-log/context access, fuzzy string search ranking and UI search-button creation modelled as stand-in data";

pub const MAX_NAME: usize = 64; // DNA_defs.h
pub const SOCK_STRING: i32 = 7; // DNA_node_types.h
pub const SOCK_GEOMETRY: i32 = 10;
/// Node that may create a new grid by typing a fresh name.
pub const STORE_NAMED_GRID_IDNAME: &str = "GeometryNodeStoreNamedGrid";

/// Volume grid data types (RNA volume grid enum identifiers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeGridType {
    Float,
    Int,
    Boolean,
    Float3,
    Int3,
    Unknown,
}

pub fn grid_data_type_string(ty: VolumeGridType) -> &'static str {
    match ty {
        VolumeGridType::Float => "Float",
        VolumeGridType::Int => "Integer",
        VolumeGridType::Boolean => "Boolean",
        VolumeGridType::Float3 => "Vector",
        VolumeGridType::Int3 => "Integer Vector",
        VolumeGridType::Unknown => "",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VolumeGridInfo {
    pub name: String,
    pub grid_type: VolumeGridType,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridSearchData {
    pub node_id: i32,
    pub socket_identifier: String,
    pub can_create_grid: bool,
}

impl GridSearchData {
    pub fn new(node_id: i32, socket_identifier: &str, node_idname: &str) -> Self {
        Self {
            node_id,
            socket_identifier: truncate_to_max_name(socket_identifier),
            can_create_grid: node_idname == STORE_NAMED_GRID_IDNAME,
        }
    }
}

pub fn truncate_to_max_name(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        if out.len() + ch.len_utf8() >= MAX_NAME {
            break;
        }
        out.push(ch);
    }
    out
}

/// Stand-in node context with logged volume grids per geometry input.
#[derive(Clone, Debug, Default)]
pub struct NodeContext {
    pub node_id: i32,
    pub has_tree_zones: bool,
    pub has_node_log: bool,
    pub input_grids: Vec<Option<Vec<VolumeGridInfo>>>,
}

pub fn get_grid_names_from_context(
    ctx: Option<&NodeContext>,
    data: &GridSearchData,
) -> Vec<VolumeGridInfo> {
    let Some(ctx) = ctx else { return Vec::new() };
    if ctx.node_id != data.node_id || !ctx.has_tree_zones || !ctx.has_node_log {
        return Vec::new();
    }
    let mut out: Vec<VolumeGridInfo> = Vec::new();
    for group in &ctx.input_grids {
        if let Some(grids) = group {
            for grid in grids {
                if !out.iter().any(|g| g.name == grid.name) {
                    out.push(grid.clone());
                }
            }
        }
    }
    out
}

/// One row in the search menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridSearchItem {
    /// Display text; grid rows carry a separator plus the type name.
    pub text: String,
    /// Value assigned to the socket when picked.
    pub value: String,
    pub icon: &'static str,
    pub has_separator: bool,
}

pub fn grid_search_item_add(item: &VolumeGridInfo) -> GridSearchItem {
    GridSearchItem {
        text: format!("{}\u{1f}{}", item.name, grid_data_type_string(item.grid_type)),
        value: item.name.clone(),
        icon: "NONE",
        has_separator: true,
    }
}

/// Build menu rows: a free-text row for a new name (or a clear row for an
/// empty query after the first pass), then matching existing grids.
/// The first opening does not filter, only orders.
pub fn volume_grid_search_add_items(
    query: &str,
    can_create_grid: bool,
    grids: &[VolumeGridInfo],
    is_first: bool,
) -> Vec<GridSearchItem> {
    let mut items = Vec::new();
    if !query.is_empty() {
        if !grids.iter().any(|g| g.name == query) {
            items.push(GridSearchItem {
                text: query.to_string(),
                value: query.to_string(),
                icon: if can_create_grid { "ADD" } else { "NONE" },
                has_separator: false,
            });
        }
    } else if !is_first {
        items.push(GridSearchItem {
            text: String::new(),
            value: String::new(),
            icon: "X",
            has_separator: false,
        });
    }
    let effective = if is_first { "" } else { query };
    let q = effective.to_lowercase();
    // Prefix matches rank before substring matches, stable otherwise.
    let mut ranked: Vec<(u8, usize, &VolumeGridInfo)> = grids
        .iter()
        .enumerate()
        .filter_map(|(i, g)| {
            let name = g.name.to_lowercase();
            if q.is_empty() || name.starts_with(&q) {
                Some((0, i, g))
            } else if name.contains(&q) {
                Some((1, i, g))
            } else {
                None
            }
        })
        .collect();
    ranked.sort_by_key(|(rank, i, _)| (*rank, *i));
    for (_, _, grid) in ranked {
        items.push(grid_search_item_add(grid));
    }
    items
}

pub fn grid_search_update_fn(
    animation_playing: bool,
    ctx: Option<&NodeContext>,
    data: &GridSearchData,
    query: &str,
    is_first: bool,
) -> Vec<GridSearchItem> {
    if animation_playing {
        return Vec::new();
    }
    let grids = get_grid_names_from_context(ctx, data);
    volume_grid_search_add_items(query, data.can_create_grid, &grids, is_first)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridSearchOutcome {
    pub socket_value: String,
    pub undo_label: &'static str,
}

pub fn grid_search_exec_fn(
    animation_playing: bool,
    item: Option<&str>,
) -> Option<GridSearchOutcome> {
    if animation_playing {
        return None;
    }
    let item = item?;
    Some(GridSearchOutcome {
        socket_value: truncate_to_max_name(item),
        undo_label: "Assign Grid Name",
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridSearchButton {
    pub data: GridSearchData,
    pub placeholder: String,
    pub property: &'static str,
    pub results_are_suggestions: bool,
    pub separator: &'static str,
}

pub fn node_geometry_add_volume_grid_search_button(
    node_id: i32,
    node_idname: &str,
    socket_identifier: &str,
    placeholder: &str,
) -> GridSearchButton {
    GridSearchButton {
        data: GridSearchData::new(node_id, socket_identifier, node_idname),
        placeholder: placeholder.to_string(),
        property: "default_value",
        results_are_suggestions: true,
        separator: " \u{25b6} ",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grids() -> Vec<VolumeGridInfo> {
        vec![
            VolumeGridInfo { name: "density".into(), grid_type: VolumeGridType::Float },
            VolumeGridInfo { name: "velocity".into(), grid_type: VolumeGridType::Float3 },
            VolumeGridInfo { name: "density".into(), grid_type: VolumeGridType::Float },
        ]
    }

    #[test]
    fn collect_dedupes() {
        let ctx = NodeContext {
            node_id: 2,
            has_tree_zones: true,
            has_node_log: true,
            input_grids: vec![Some(grids()), None],
        };
        let data = GridSearchData::new(2, "Name", STORE_NAMED_GRID_IDNAME);
        assert!(data.can_create_grid);
        assert_eq!(get_grid_names_from_context(Some(&ctx), &data).len(), 2);
    }

    #[test]
    fn new_name_row_and_icons() {
        let g = grids();
        let items = volume_grid_search_add_items("smoke", true, &g, false);
        assert_eq!(items[0].value, "smoke");
        assert_eq!(items[0].icon, "ADD");
        let items = volume_grid_search_add_items("smoke", false, &g, false);
        assert_eq!(items[0].icon, "NONE");
        // Exact existing name: no free-text row.
        let items = volume_grid_search_add_items("density", true, &g, false);
        assert!(items.iter().all(|i| i.has_separator));
    }

    #[test]
    fn clear_row_only_after_first() {
        let g = grids();
        assert!(volume_grid_search_add_items("", true, &g, true)
            .iter()
            .all(|i| i.icon != "X"));
        let items = volume_grid_search_add_items("", true, &g, false);
        assert_eq!(items[0].icon, "X");
    }

    #[test]
    fn type_strings_and_exec() {
        assert_eq!(grid_data_type_string(VolumeGridType::Float3), "Vector");
        let item = grid_search_item_add(&grids()[0]);
        assert!(item.text.contains("density") && item.text.contains("Float"));
        let out = grid_search_exec_fn(false, Some("density")).unwrap();
        assert_eq!(out.undo_label, "Assign Grid Name");
        assert!(grid_search_exec_fn(true, Some("density")).is_none());
    }
}
