//! Screens, areas, regions and space types.
//!
//! A screen is a tiling of rectangular areas whose corners are shared
//! vertices joined by edges. This file implements the space/region type
//! registry, area/region lookup, the vertex/edge cleanup passes that
//! keep the tiling consistent, panel/state bookkeeping with LRU
//! eviction, header alignment and the 3D-view zoom conversion.
//! Vertices are referenced by index instead of pointer; the cleanup
//! passes remap indices exactly where upstream rewrites pointers.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/screen.cc";
pub const ORIGINAL_LINES: usize = 1893;
pub const STATUS: &str = "written-partial: blend-file read/write, RNA paths, gizmo-map and Python callbacks, per-space duplicate/free callbacks modelled as data; View3D sync reduced to camera/perspective fields";

// Verified against DNA_screen_types.h / BKE_screen.hh.
pub const SCREENNORMAL: i32 = 0;
pub const SCREENMAXIMIZED: i32 = 1;
pub const SCREENFULL: i32 = 2;
pub const TIME_ALL_3D_WIN: i32 = 1 << 1;
pub const TIME_ALL_ANIM_WIN: i32 = 1 << 2;
pub const HEADER_NO_PULLDOWN: i32 = 1 << 0;
pub const RGN_TYPE_WINDOW: i32 = 0;
pub const RGN_TYPE_HEADER: i32 = 1;
pub const RGN_TYPE_UI: i32 = 4;
pub const RGN_TYPE_TOOL_HEADER: i32 = 12;
pub const RGN_TYPE_FOOTER: i32 = 11;
pub const RGN_TYPE_ANY: i32 = -1;
pub const SPACE_TYPE_ANY: i32 = -1;
pub const RGN_FLAG_SEARCH_FILTER_SHOW: i32 = 1 << 13;
pub const REGION_FLAG_USE_PANEL_CATEGORIES: i32 = 1 << 0;
pub const REGION_FLAG_USE_PANEL_CATEGORY_TABS: i32 = 1 << 1;
pub const REGION_FLAG_USE_PANEL_CATEGORIES_SEARCH: i32 = 1 << 3;
pub const RGN_ALIGN_TOP: i32 = 1;
pub const RGN_ALIGN_BOTTOM: i32 = 2;
pub const SPACE_FILE: i32 = 5;
pub const SPACE_OUTLINER: i32 = 3;
pub const SPACE_PROPERTIES: i32 = 4;
pub const SPACE_USERPREF: i32 = 19;
pub const SPACE_VIEW3D: i32 = 1;
pub const SPACE_PROJECT: i32 = 24;
pub const RV3D_PERSP: i32 = 1;
pub const RV3D_CAMOB: i32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}

impl Rect {
    pub fn contains(&self, xy: [i32; 2]) -> bool {
        xy[0] >= self.xmin && xy[0] <= self.xmax && xy[1] >= self.ymin && xy[1] <= self.ymax
    }
}

/// A named UI state with a logical last-used clock (panel layout states,
/// active-item states, textbox states all share this shape upstream).
#[derive(Debug, Clone, PartialEq)]
pub struct NamedState {
    pub idname: String,
    pub last_used: u32,
    pub value: i64,
}

/// Find-or-create a state, stamping it with the next logical time and
/// evicting least-recently-used states beyond `max_kept`.
pub fn state_ensure<'a>(
    states: &'a mut Vec<NamedState>,
    clock: &mut u32,
    idname: &str,
    max_kept: usize,
) -> (&'a mut NamedState, bool) {
    *clock = clock.wrapping_add(1);
    if *clock == 0 {
        // Logical-time overflow: reset all stamps, as upstream does.
        for state in states.iter_mut() {
            state.last_used = 0;
        }
        *clock = 1;
    }
    let now = *clock;
    if let Some(pos) = states.iter().position(|s| s.idname == idname) {
        states[pos].last_used = now;
        return (&mut states[pos], false);
    }
    states.push(NamedState {
        idname: idname.to_string(),
        last_used: now,
        value: 0,
    });
    while states.len() > max_kept.max(1) {
        // Evict the least recently used, never the one just created.
        let victim = states[..states.len() - 1]
            .iter()
            .enumerate()
            .min_by_key(|(_, s)| s.last_used)
            .map(|(i, _)| i);
        match victim {
            Some(i) => {
                states.remove(i);
            }
            None => break,
        }
    }
    let last = states.len() - 1;
    (&mut states[last], true)
}

pub fn state_find<'a>(states: &'a [NamedState], idname: &str) -> Option<&'a NamedState> {
    states.iter().find(|s| s.idname == idname)
}

/// A panel instance; children nest.
#[derive(Debug, Clone, PartialEq)]
pub struct Panel {
    pub type_idname: String,
    pub layout_panel_states: Vec<NamedState>,
    pub layout_panel_states_clock: u32,
    pub children: Vec<Panel>,
}

impl Panel {
    pub fn new(type_idname: &str) -> Self {
        Self {
            type_idname: type_idname.to_string(),
            layout_panel_states: Vec::new(),
            layout_panel_states_clock: 0,
            children: Vec::new(),
        }
    }

    pub fn layout_state_ensure(&mut self, idname: &str, max_kept: usize) -> &mut NamedState {
        state_ensure(
            &mut self.layout_panel_states,
            &mut self.layout_panel_states_clock,
            idname,
            max_kept,
        )
        .0
    }
}

/// Deep-copy a panel list (runtime pointers upstream are recreated).
pub fn panel_list_copy(panels: &[Panel]) -> Vec<Panel> {
    panels
        .iter()
        .map(|panel| Panel {
            type_idname: panel.type_idname.clone(),
            layout_panel_states: panel.layout_panel_states.clone(),
            layout_panel_states_clock: panel.layout_panel_states_clock,
            children: panel_list_copy(&panel.children),
        })
        .collect()
}

/// One region of an area (header, toolbar, main window, ...).
#[derive(Debug, Clone, PartialEq)]
pub struct ARegion {
    pub regiontype: i32,
    pub alignment: i32,
    pub flag: i32,
    pub winrct: Rect,
    pub panels: Vec<Panel>,
    pub active_item_states: Vec<NamedState>,
    pub active_item_clock: u32,
    /// Opaque per-region data tag; `None` after copy when the region
    /// type has no duplicate callback and the data was temporary.
    pub regiondata: Option<u64>,
    pub has_gizmo_map: bool,
}

impl ARegion {
    pub fn new(regiontype: i32) -> Self {
        Self {
            regiontype,
            alignment: 0,
            flag: 0,
            winrct: Rect::default(),
            panels: Vec::new(),
            active_item_states: Vec::new(),
            active_item_clock: 0,
            regiondata: None,
            has_gizmo_map: false,
        }
    }

    pub fn active_item_state_ensure(&mut self, idname: &str, max_kept: usize) -> &mut NamedState {
        state_ensure(
            &mut self.active_item_states,
            &mut self.active_item_clock,
            idname,
            max_kept,
        )
        .0
    }

    pub fn active_item_state_find(&self, idname: &str) -> Option<&NamedState> {
        state_find(&self.active_item_states, idname)
    }
}

/// Registered region type within a space type.
#[derive(Debug, Clone)]
pub struct ARegionType {
    pub regionid: i32,
    pub flag: i32,
    pub lock: i32,
    pub do_lock: i32,
    pub has_duplicate_callback: bool,
    pub panel_type_idnames: Vec<String>,
}

impl ARegionType {
    pub fn new(regionid: i32) -> Self {
        Self {
            regionid,
            flag: 0,
            lock: 0,
            do_lock: 0,
            has_duplicate_callback: false,
            panel_type_idnames: Vec::new(),
        }
    }
}

/// Registered editor space type.
#[derive(Debug, Clone)]
pub struct SpaceType {
    pub spaceid: i32,
    pub name: String,
    pub regiontypes: Vec<ARegionType>,
    pub has_duplicate_callback: bool,
    pub has_free_callback: bool,
    pub has_foreach_id_callback: bool,
}

impl SpaceType {
    pub fn new(spaceid: i32, name: &str) -> Self {
        Self {
            spaceid,
            name: name.to_string(),
            regiontypes: Vec::new(),
            has_duplicate_callback: false,
            has_free_callback: false,
            has_foreach_id_callback: false,
        }
    }

    pub fn regiontype_from_id(&self, regionid: i32) -> Option<&ARegionType> {
        self.regiontypes.iter().find(|art| art.regionid == regionid)
    }
}

/// Registry of space types (upstream keeps this in a global).
#[derive(Debug, Default)]
pub struct SpaceTypeRegistry {
    types: Vec<SpaceType>,
}

impl SpaceTypeRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a space type; re-registering the same id is rejected and
    /// the existing registration is kept.
    pub fn register(&mut self, space_type: SpaceType) -> Result<(), String> {
        if let Some(existing) = self.from_id(space_type.spaceid) {
            return Err(format!("redefinition of spacetype {}", existing.name));
        }
        self.types.push(space_type);
        Ok(())
    }

    pub fn from_id(&self, spaceid: i32) -> Option<&SpaceType> {
        self.types.iter().find(|st| st.spaceid == spaceid)
    }

    pub fn exists(&self, spaceid: i32) -> bool {
        self.from_id(spaceid).is_some()
    }

    pub fn list(&self) -> &[SpaceType] {
        &self.types
    }

    pub fn free_all(&mut self) {
        self.types.clear();
    }

    /// Apply draw locks: a region type is locked when its lock mask
    /// intersects `lock_flags`; zero flags clear all locks.
    pub fn spacedata_draw_locks(&mut self, lock_flags: i32) {
        for st in &mut self.types {
            for art in &mut st.regiontypes {
                art.do_lock = if lock_flags != 0 {
                    art.lock & lock_flags
                } else {
                    0
                };
            }
        }
    }
}

pub fn regiontype_uses_category_tabs(region_type: &ARegionType) -> bool {
    region_type.regionid == RGN_TYPE_UI
        || region_type.flag & REGION_FLAG_USE_PANEL_CATEGORY_TABS != 0
}

pub fn regiontype_uses_categories(region_type: &ARegionType) -> bool {
    regiontype_uses_category_tabs(region_type)
        || region_type.flag & REGION_FLAG_USE_PANEL_CATEGORIES != 0
}

pub fn regiontype_uses_panel_categories_search(region_type: &ARegionType) -> bool {
    region_type.flag & REGION_FLAG_USE_PANEL_CATEGORIES_SEARCH != 0
}

pub fn region_panel_categories_search_filter_visible(
    region_type: &ARegionType,
    region: &ARegion,
) -> bool {
    regiontype_uses_panel_categories_search(region_type)
        && region.flag & RGN_FLAG_SEARCH_FILTER_SHOW != 0
}

/// A space instance inside an area. The first space in an area is active
/// and uses the area's region list; pushed spaces keep their own.
#[derive(Debug, Clone, PartialEq)]
pub struct SpaceLink {
    pub spacetype: i32,
    pub regionbase: Vec<ARegion>,
    /// Camera id for 3D views, used by the view sync below.
    pub camera: Option<u64>,
    pub scenelock: bool,
    pub has_local_view: bool,
    /// Perspective of the window region for 3D views.
    pub persp: i32,
}

impl SpaceLink {
    pub fn new(spacetype: i32) -> Self {
        Self {
            spacetype,
            regionbase: Vec::new(),
            camera: None,
            scenelock: false,
            has_local_view: false,
            persp: RV3D_PERSP,
        }
    }
}

/// Copy a region; region data survives only when the region type knows
/// how to duplicate it.
pub fn area_region_copy(space_type: Option<&SpaceType>, region: &ARegion) -> ARegion {
    let mut dst = region.clone();
    dst.panels = panel_list_copy(&region.panels);
    if region.regiondata.is_some() {
        let can_duplicate = space_type
            .and_then(|st| st.regiontype_from_id(region.regiontype))
            .is_some_and(|art| art.has_duplicate_callback);
        if !can_duplicate {
            dst.regiondata = None;
        }
    }
    dst
}

pub fn region_copylist(space_type: Option<&SpaceType>, src: &[ARegion]) -> Vec<ARegion> {
    src.iter()
        .map(|region| area_region_copy(space_type, region))
        .collect()
}

/// Copy a space list; spaces whose type has no duplicate callback (or is
/// unregistered) are dropped, matching upstream.
pub fn spacedata_copylist(registry: &SpaceTypeRegistry, src: &[SpaceLink]) -> Vec<SpaceLink> {
    let mut dst = Vec::new();
    for sl in src {
        if let Some(st) = registry.from_id(sl.spacetype) {
            if st.has_duplicate_callback {
                let mut copy = sl.clone();
                copy.regionbase = region_copylist(Some(st), &sl.regionbase);
                dst.push(copy);
            }
        }
    }
    dst
}

/// Screen vertex; areas and edges reference vertices by index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrVert {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrEdge {
    pub v1: usize,
    pub v2: usize,
}

/// One tiled area of a screen.
#[derive(Debug, Clone, PartialEq)]
pub struct ScrArea {
    /// Corner vertex indices: bottom-left, top-left, top-right,
    /// bottom-right in upstream order.
    pub v: [usize; 4],
    pub spacetype: i32,
    pub flag: i32,
    pub winx: i32,
    pub winy: i32,
    pub region_active_win: usize,
    pub spacedata: Vec<SpaceLink>,
    pub regionbase: Vec<ARegion>,
    /// Fullscreen-restore area id, cleared on copy.
    pub full: Option<u64>,
}

impl ScrArea {
    pub fn new(v: [usize; 4], spacetype: i32) -> Self {
        Self {
            v,
            spacetype,
            flag: 0,
            winx: 0,
            winy: 0,
            region_active_win: 0,
            spacedata: Vec::new(),
            regionbase: Vec::new(),
            full: None,
        }
    }

    pub fn find_region_type(&self, region_type: i32) -> Option<&ARegion> {
        self.regionbase.iter().find(|r| r.regiontype == region_type)
    }

    /// The active window region: the recorded index when it still points
    /// at a window region, otherwise the first window region.
    pub fn find_region_active_win(&self) -> Option<&ARegion> {
        if let Some(region) = self.regionbase.get(self.region_active_win) {
            if region.regiontype == RGN_TYPE_WINDOW {
                return Some(region);
            }
        }
        self.find_region_type(RGN_TYPE_WINDOW)
    }

    pub fn find_region_xy(&self, regiontype: i32, xy: [i32; 2]) -> Option<&ARegion> {
        self.regionbase.iter().find(|region| {
            (regiontype == RGN_TYPE_ANY || regiontype == region.regiontype)
                && region.winrct.contains(xy)
        })
    }
}

/// Copy area settings into `dst`: type, the pulldown flag bit, spaces
/// and regions; fullscreen-restore data is not carried over.
pub fn area_copy(registry: &SpaceTypeRegistry, dst: &mut ScrArea, src: &ScrArea) {
    dst.spacetype = src.spacetype;
    dst.full = None;
    dst.flag = (dst.flag & !HEADER_NO_PULLDOWN) | (src.flag & HEADER_NO_PULLDOWN);
    dst.spacedata = spacedata_copylist(registry, &src.spacedata);
    let st = registry.from_id(src.spacetype);
    dst.regionbase = region_copylist(st, &src.regionbase);
}

/// Find a region of `region_type` in a space, using the area's region
/// list when the space is the active (first) one.
pub fn spacedata_find_region_type<'a>(
    area: &'a ScrArea,
    space_index: usize,
    region_type: i32,
) -> Option<&'a ARegion> {
    let regions = if space_index == 0 {
        &area.regionbase
    } else {
        &area.spacedata.get(space_index)?.regionbase
    };
    regions.iter().find(|r| r.regiontype == region_type)
}

/// A whole screen layout.
#[derive(Debug, Clone, PartialEq)]
pub struct Screen {
    pub state: i32,
    pub flag: i32,
    pub winid: i32,
    pub do_draw: bool,
    pub do_refresh: bool,
    pub redraws_flag: i32,
    pub vertbase: Vec<ScrVert>,
    pub edgebase: Vec<ScrEdge>,
    pub areabase: Vec<ScrArea>,
    /// Screen-level regions (global areas' regions live here upstream).
    pub regionbase: Vec<ARegion>,
    pub scene: Option<u64>,
}

impl Default for Screen {
    fn default() -> Self {
        Self::new()
    }
}

impl Screen {
    pub fn new() -> Self {
        let mut screen = Self {
            state: SCREENNORMAL,
            flag: 0,
            winid: 0,
            do_draw: false,
            do_refresh: false,
            redraws_flag: 0,
            vertbase: Vec::new(),
            edgebase: Vec::new(),
            areabase: Vec::new(),
            regionbase: Vec::new(),
            scene: None,
        };
        screen.init_data();
        screen
    }

    pub fn init_data(&mut self) {
        self.do_draw = true;
        self.do_refresh = true;
        self.redraws_flag = TIME_ALL_3D_WIN | TIME_ALL_ANIM_WIN;
    }

    /// Deep copy with vertex indices remapped to the copy's own list
    /// (identity here, since indices are positional, but areas/edges are
    /// rebuilt through the mapping so the semantics stay explicit).
    pub fn copy_data(&self, registry: &SpaceTypeRegistry) -> Screen {
        let remap: Vec<usize> = (0..self.vertbase.len()).collect();
        let mut dst = Screen {
            state: SCREENNORMAL,
            flag: self.flag,
            winid: 0,
            do_draw: true,
            do_refresh: true,
            redraws_flag: TIME_ALL_3D_WIN | TIME_ALL_ANIM_WIN,
            vertbase: self.vertbase.clone(),
            edgebase: self
                .edgebase
                .iter()
                .map(|e| ScrEdge {
                    v1: remap[e.v1],
                    v2: remap[e.v2],
                })
                .collect(),
            areabase: Vec::new(),
            regionbase: Vec::new(),
            scene: self.scene,
        };
        for area_src in &self.areabase {
            let mut area_dst = ScrArea::new(
                [
                    remap[area_src.v[0]],
                    remap[area_src.v[1]],
                    remap[area_src.v[2]],
                    remap[area_src.v[3]],
                ],
                area_src.spacetype,
            );
            area_dst.winx = area_src.winx;
            area_dst.winy = area_src.winy;
            area_copy(registry, &mut area_dst, area_src);
            dst.areabase.push(area_dst);
        }
        dst
    }

    pub fn find_edge(&self, v1: usize, v2: usize) -> Option<usize> {
        self.edgebase
            .iter()
            .position(|e| scredge_equals(e.v1, e.v2, v1, v2))
    }

    /// Merge vertices sharing a position; edges and area corners are
    /// remapped to the first vertex at each position.
    pub fn remove_double_scrverts(&mut self) {
        let mut first_at: HashMap<(i32, i32), usize> = HashMap::new();
        let mut remap = vec![0usize; self.vertbase.len()];
        let mut kept: Vec<ScrVert> = Vec::new();
        for (i, vert) in self.vertbase.iter().enumerate() {
            match first_at.get(&(vert.x, vert.y)) {
                Some(&kept_index) => remap[i] = kept_index,
                None => {
                    first_at.insert((vert.x, vert.y), kept.len());
                    remap[i] = kept.len();
                    kept.push(*vert);
                }
            }
        }
        self.vertbase = kept;
        for edge in &mut self.edgebase {
            edge.v1 = remap[edge.v1];
            edge.v2 = remap[edge.v2];
        }
        for area in &mut self.areabase {
            for corner in &mut area.v {
                *corner = remap[*corner];
            }
        }
    }

    /// Drop duplicate edges (either orientation counts as the same).
    pub fn remove_double_scredges(&mut self) {
        let mut kept: Vec<ScrEdge> = Vec::new();
        for edge in self.edgebase.drain(..) {
            if !kept
                .iter()
                .any(|e| scredge_equals(e.v1, e.v2, edge.v1, edge.v2))
            {
                kept.push(edge);
            }
        }
        self.edgebase = kept;
    }

    /// Drop edges not used by any area border. Returns the number of
    /// area borders whose edge was missing (upstream prints an error).
    pub fn remove_unused_scredges(&mut self) -> usize {
        let mut used = vec![false; self.edgebase.len()];
        let mut missing = 0;
        for area in &self.areabase {
            for i in 0..4 {
                let (a, b) = (area.v[i], area.v[(i + 1) % 4]);
                match self.find_edge(a, b) {
                    Some(index) => used[index] = true,
                    None => missing += 1,
                }
            }
        }
        let mut index = 0;
        self.edgebase.retain(|_| {
            let keep = used[index];
            index += 1;
            keep
        });
        missing
    }

    /// Drop vertices no edge references, remapping indices.
    pub fn remove_unused_scrverts(&mut self) {
        let mut used = vec![false; self.vertbase.len()];
        for edge in &self.edgebase {
            used[edge.v1] = true;
            used[edge.v2] = true;
        }
        let mut remap = vec![usize::MAX; self.vertbase.len()];
        let mut kept = Vec::new();
        for (i, vert) in self.vertbase.iter().enumerate() {
            if used[i] {
                remap[i] = kept.len();
                kept.push(*vert);
            }
        }
        self.vertbase = kept;
        for edge in &mut self.edgebase {
            edge.v1 = remap[edge.v1];
            edge.v2 = remap[edge.v2];
        }
        for area in &mut self.areabase {
            for corner in &mut area.v {
                if remap[*corner] != usize::MAX {
                    *corner = remap[*corner];
                }
            }
        }
    }

    pub fn find_region_type(&self, region_type: i32) -> Option<&ARegion> {
        self.regionbase.iter().find(|r| r.regiontype == region_type)
    }

    pub fn find_region_xy(&self, regiontype: i32, xy: [i32; 2]) -> Option<&ARegion> {
        self.regionbase.iter().find(|region| {
            (regiontype == RGN_TYPE_ANY || regiontype == region.regiontype)
                && region.winrct.contains(xy)
        })
    }

    /// Index of the area owning the space at `(area, space)` identity,
    /// expressed here as a position lookup.
    pub fn find_area_from_space(&self, area_index: usize, space_index: usize) -> Option<usize> {
        self.areabase
            .get(area_index)
            .filter(|area| space_index < area.spacedata.len())
            .map(|_| area_index)
    }

    /// Largest area of the given type (or any) meeting a minimum size.
    pub fn find_big_area(&self, spacetype: i32, min: i32) -> Option<&ScrArea> {
        let mut big: Option<&ScrArea> = None;
        let mut maxsize = 0i64;
        for area in &self.areabase {
            if spacetype == SPACE_TYPE_ANY || spacetype == area.spacetype {
                if min <= area.winx && min <= area.winy {
                    let size = i64::from(area.winx) * i64::from(area.winy);
                    if size > maxsize {
                        maxsize = size;
                        big = Some(area);
                    }
                }
            }
        }
        big
    }

    /// Area containing `xy`, tested against outer corner vertices. The
    /// first containing area decides: if its type does not match, the
    /// search stops, as upstream.
    pub fn find_area_xy(&self, spacetype: i32, xy: [i32; 2]) -> Option<&ScrArea> {
        for area in &self.areabase {
            let v1 = self.vertbase[area.v[0]];
            let v2 = self.vertbase[area.v[1]];
            let v4 = self.vertbase[area.v[3]];
            if xy[0] >= v1.x && xy[0] <= v4.x && xy[1] >= v1.y && xy[1] <= v2.y {
                if spacetype == SPACE_TYPE_ANY || spacetype == area.spacetype {
                    return Some(area);
                }
                break;
            }
        }
        None
    }

    pub fn find_main_region_at_xy(&self, space_type: i32, xy: [i32; 2]) -> Option<&ARegion> {
        self.find_area_xy(space_type, xy)?
            .find_region_xy(RGN_TYPE_WINDOW, xy)
    }

    pub fn is_fullscreen_area(&self) -> bool {
        self.state == SCREENMAXIMIZED || self.state == SCREENFULL
    }

    pub fn is_used(&self) -> bool {
        self.winid != 0
    }

    /// Reset header/footer alignment from the user preference; a few
    /// editor types always keep headers on top and footers at the bottom.
    pub fn header_alignment_reset(&mut self, header_at_bottom: bool) {
        let header_alignment = if header_at_bottom {
            RGN_ALIGN_BOTTOM
        } else {
            RGN_ALIGN_TOP
        };
        for area in &mut self.areabase {
            let pinned = matches!(
                area.spacetype,
                SPACE_FILE | SPACE_USERPREF | SPACE_OUTLINER | SPACE_PROPERTIES | SPACE_PROJECT
            );
            for region in &mut area.regionbase {
                if region.regiontype == RGN_TYPE_HEADER
                    || region.regiontype == RGN_TYPE_TOOL_HEADER
                {
                    region.alignment = if pinned {
                        RGN_ALIGN_TOP
                    } else {
                        header_alignment
                    };
                }
                if region.regiontype == RGN_TYPE_FOOTER {
                    region.alignment = if pinned || !header_at_bottom {
                        RGN_ALIGN_BOTTOM
                    } else {
                        RGN_ALIGN_TOP
                    };
                }
            }
        }
        self.do_refresh = true;
    }

    /// RNA-style path of an area, e.g. `areas[2]`.
    pub fn path_to_area(&self, area_index: usize) -> Option<String> {
        if area_index < self.areabase.len() {
            Some(format!("areas[{area_index}]"))
        } else {
            None
        }
    }

    /// RNA-style path of a space, e.g. `areas[2].spaces[0]`.
    pub fn path_to_space(&self, area_index: usize, space_index: usize) -> Option<String> {
        let area = self.areabase.get(area_index)?;
        if space_index < area.spacedata.len() {
            Some(format!("areas[{area_index}].spaces[{space_index}]"))
        } else {
            None
        }
    }
}

pub fn scredge_equals(a1: usize, a2: usize, b1: usize, b2: usize) -> bool {
    (a1 == b1 && a2 == b2) || (a1 == b2 && a2 == b1)
}

/// Sync a scene-locked 3D view to the scene camera; losing the camera
/// drops camera perspective back to plain perspective.
pub fn view3d_sync(space: &mut SpaceLink, scene_camera: Option<u64>) {
    if space.scenelock && !space.has_local_view {
        space.camera = scene_camera;
        if space.camera.is_none() && space.persp == RV3D_CAMOB {
            space.persp = RV3D_PERSP;
        }
    }
}

/// Sync every 3D view on the screen to the scene camera.
pub fn view3d_scene_sync(screen: &mut Screen, scene_camera: Option<u64>) {
    for area in &mut screen.areabase {
        for space in &mut area.spacedata {
            if space.spacetype == SPACE_VIEW3D {
                view3d_sync(space, scene_camera);
            }
        }
    }
}

/// Camera zoom value to scale factor (the classic keypad-zoom curve).
pub fn view3d_zoom_to_fac(camzoom: f32) -> f32 {
    let base = std::f32::consts::SQRT_2 + camzoom / 50.0;
    base * base / 4.0
}

/// Inverse of [`view3d_zoom_to_fac`].
pub fn view3d_zoom_from_fac(zoomfac: f32) -> f32 {
    ((4.0 * zoomfac).sqrt() - std::f32::consts::SQRT_2) * 50.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_area_screen() -> Screen {
        // Two side-by-side areas sharing the middle edge; one duplicate
        // vertex and one stray edge/vertex to clean up.
        let mut screen = Screen::new();
        screen.vertbase = vec![
            ScrVert { x: 0, y: 0 },
            ScrVert { x: 0, y: 100 },
            ScrVert { x: 50, y: 100 },
            ScrVert { x: 50, y: 0 },
            ScrVert { x: 100, y: 100 },
            ScrVert { x: 100, y: 0 },
            ScrVert { x: 50, y: 0 }, // duplicate of 3
            ScrVert { x: 999, y: 999 },
        ];
        screen.edgebase = vec![
            ScrEdge { v1: 0, v2: 1 },
            ScrEdge { v1: 1, v2: 2 },
            ScrEdge { v1: 2, v2: 6 },
            ScrEdge { v1: 6, v2: 0 },
            ScrEdge { v1: 3, v2: 2 },
            ScrEdge { v1: 2, v2: 4 },
            ScrEdge { v1: 4, v2: 5 },
            ScrEdge { v1: 5, v2: 3 },
            ScrEdge { v1: 0, v2: 7 }, // unused
            ScrEdge { v1: 1, v2: 0 }, // duplicate of first
        ];
        let mut left = ScrArea::new([0, 1, 2, 6], SPACE_VIEW3D);
        left.winx = 50;
        left.winy = 100;
        let mut right = ScrArea::new([3, 2, 4, 5], SPACE_PROPERTIES);
        right.winx = 50;
        right.winy = 100;
        screen.areabase = vec![left, right];
        screen
    }

    #[test]
    fn cleanup_passes() {
        let mut screen = two_area_screen();
        screen.remove_double_scrverts();
        assert_eq!(screen.vertbase.len(), 7);
        screen.remove_double_scredges();
        // Shared middle edge (2-3) appeared in both orientations.
        assert_eq!(screen.edgebase.len(), 8);
        assert_eq!(screen.remove_unused_scredges(), 0);
        assert_eq!(screen.edgebase.len(), 7);
        screen.remove_unused_scrverts();
        assert_eq!(screen.vertbase.len(), 6);
        assert!(screen.find_edge(2, 3).is_some());
    }

    #[test]
    fn registry_and_categories() {
        let mut registry = SpaceTypeRegistry::new();
        let mut st = SpaceType::new(SPACE_VIEW3D, "View3D");
        let mut ui = ARegionType::new(RGN_TYPE_UI);
        ui.lock = 0b11;
        st.regiontypes.push(ui);
        st.regiontypes.push(ARegionType::new(RGN_TYPE_WINDOW));
        registry.register(st).unwrap();
        assert!(registry.exists(SPACE_VIEW3D));
        assert!(registry
            .register(SpaceType::new(SPACE_VIEW3D, "Again"))
            .is_err());
        let ui = registry
            .from_id(SPACE_VIEW3D)
            .unwrap()
            .regiontype_from_id(RGN_TYPE_UI)
            .unwrap();
        assert!(regiontype_uses_category_tabs(ui));
        assert!(regiontype_uses_categories(ui));
        registry.spacedata_draw_locks(0b01);
        assert_eq!(
            registry.from_id(SPACE_VIEW3D).unwrap().regiontypes[0].do_lock,
            0b01
        );
        registry.spacedata_draw_locks(0);
        assert_eq!(
            registry.from_id(SPACE_VIEW3D).unwrap().regiontypes[0].do_lock,
            0
        );
    }

    #[test]
    fn lookup_and_zoom() {
        let screen = two_area_screen();
        assert!(screen.find_area_xy(SPACE_VIEW3D, [25, 50]).is_some());
        // First containing area has the wrong type: search stops.
        assert!(screen.find_area_xy(SPACE_PROPERTIES, [25, 50]).is_none());
        assert!(screen.find_big_area(SPACE_TYPE_ANY, 10).is_some());
        assert!(screen.find_big_area(SPACE_TYPE_ANY, 60).is_none());
        for camzoom in [-30.0f32, 0.0, 17.5, 50.0] {
            let round_trip = view3d_zoom_from_fac(view3d_zoom_to_fac(camzoom));
            assert!((round_trip - camzoom).abs() < 1e-3, "{camzoom} -> {round_trip}");
        }
        assert!((view3d_zoom_to_fac(0.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn header_alignment_and_state_lru() {
        let mut screen = two_area_screen();
        for area in &mut screen.areabase {
            area.regionbase = vec![
                ARegion::new(RGN_TYPE_HEADER),
                ARegion::new(RGN_TYPE_FOOTER),
            ];
        }
        screen.header_alignment_reset(true);
        // View3D follows the preference; Properties stays pinned.
        assert_eq!(screen.areabase[0].regionbase[0].alignment, RGN_ALIGN_BOTTOM);
        assert_eq!(screen.areabase[0].regionbase[1].alignment, RGN_ALIGN_TOP);
        assert_eq!(screen.areabase[1].regionbase[0].alignment, RGN_ALIGN_TOP);
        assert_eq!(screen.areabase[1].regionbase[1].alignment, RGN_ALIGN_BOTTOM);

        let mut states = Vec::new();
        let mut clock = 0;
        for name in ["a", "b", "c"] {
            state_ensure(&mut states, &mut clock, name, 2);
        }
        assert_eq!(states.len(), 2);
        assert!(state_find(&states, "a").is_none());
        assert!(state_find(&states, "c").is_some());
    }
}
