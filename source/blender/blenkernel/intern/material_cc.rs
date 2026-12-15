// Material data-block logic: material slots on objects/data, slot
// assignment/remapping/removal, grease-pencil material defaults,
// texture-paint slot collection from a node graph, the color-ramp blend
// modes, and the built-in default materials.
//
// Materials are referenced by name (stand-in for ID pointers); user
// counting is modelled explicitly so slot operations can be verified.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/material.cc";
pub const ORIGINAL_LINES: usize = 2417;
pub const STATUS: &str = "written-partial: ID/Main allocation, blend file IO, depsgraph \
    evaluation, shader node-tree runtime, GPU material/previews and evaluated-object data \
    omitted; slot management, remap, ramp blending, GP defaults and texpaint collection implemented";

// DNA_material_types.h ramp blend modes (verified against the header).
pub const MA_RAMP_BLEND: i32 = 0;
pub const MA_RAMP_ADD: i32 = 1;
pub const MA_RAMP_MULT: i32 = 2;
pub const MA_RAMP_SUB: i32 = 3;
pub const MA_RAMP_SCREEN: i32 = 4;
pub const MA_RAMP_DIV: i32 = 5;
pub const MA_RAMP_DIFF: i32 = 6;
pub const MA_RAMP_DARK: i32 = 7;
pub const MA_RAMP_LIGHT: i32 = 8;
pub const MA_RAMP_OVERLAY: i32 = 9;
pub const MA_RAMP_DODGE: i32 = 10;
pub const MA_RAMP_BURN: i32 = 11;
pub const MA_RAMP_HUE: i32 = 12;
pub const MA_RAMP_SAT: i32 = 13;
pub const MA_RAMP_VAL: i32 = 14;
pub const MA_RAMP_COLOR: i32 = 15;
pub const MA_RAMP_SOFT: i32 = 16;
pub const MA_RAMP_LINEAR: i32 = 17;
pub const MA_RAMP_EXCLUSION: i32 = 18;

// Grease-pencil material flags / modes (DNA_material_types.h, verified).
pub const GP_MATERIAL_FILL_PATTERN: i16 = 1 << 0;
pub const GP_MATERIAL_HIDE: i16 = 1 << 1;
pub const GP_MATERIAL_LOCKED: i16 = 1 << 2;
pub const GP_MATERIAL_STROKE_PATTERN: i16 = 1 << 7;
pub const GP_MATERIAL_MODE_LINE: i32 = 0;
pub const GP_MATERIAL_MODE_DOT: i32 = 1;
pub const GP_MATERIAL_MODE_SQUARE: i32 = 2;
pub const GP_MATERIAL_PLACEMENT_COUNT: i32 = 0;
pub const GP_MATERIAL_PLACEMENT_RADIUS: i32 = 1;
pub const GP_MATERIAL_PLACEMENT_DENSITY: i32 = 2;

// Material slot assignment targets (BKE_material.hh).
pub const BKE_MAT_ASSIGN_USERPREF: i32 = 0;
pub const BKE_MAT_ASSIGN_OBDATA: i32 = 1;
pub const BKE_MAT_ASSIGN_OBJECT: i32 = 2;

#[derive(Clone, Debug)]
pub struct MaterialGpencilStyle {
    pub flag: i16,
    pub stroke_rgba: [f32; 4],
    pub fill_rgba: [f32; 4],
    pub texture_scale: [f32; 2],
    pub texture_offset: [f32; 2],
    pub texture_pixsize: f32,
    pub mix_factor: f32,
    pub mode: i32,
    pub placement_mode: i32,
    pub placement_count: i32,
    pub placement_density: f32,
    pub placement_radius_spacing: f32,
    pub random_size_factor: f32,
    pub random_strength_factor: f32,
    pub random_rotation_factor: f32,
    pub random_hue_factor: f32,
    pub random_saturation_factor: f32,
    pub random_value_factor: f32,
    pub random_noise_scale: f32,
    pub random_noise_seed: i32,
}

impl Default for MaterialGpencilStyle {
    /// Defaults applied by `BKE_gpencil_material_attr_init`.
    fn default() -> Self {
        Self {
            flag: 0,
            stroke_rgba: [0.0, 0.0, 0.0, 1.0],
            fill_rgba: [0.0, 0.0, 0.0, 1.0],
            texture_scale: [1.0, 1.0],
            texture_offset: [-0.5, 0.0],
            texture_pixsize: 100.0,
            mix_factor: 0.5,
            mode: GP_MATERIAL_MODE_LINE,
            placement_mode: GP_MATERIAL_PLACEMENT_RADIUS,
            placement_count: 1,
            placement_density: 10.0,
            placement_radius_spacing: 100.0,
            random_size_factor: 0.0,
            random_strength_factor: 0.0,
            random_rotation_factor: 0.0,
            random_hue_factor: 0.0,
            random_saturation_factor: 0.0,
            random_value_factor: 0.0,
            random_noise_scale: 1.0,
            random_noise_seed: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TexPaintSlot {
    pub image_name: Option<String>,
    pub uv_name: String,
    pub material_index: i32,
}

#[derive(Clone, Debug)]
pub struct Material {
    pub name: String,
    pub users: i32,
    pub use_nodes: bool,
    pub diffuse_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub gp_style: Option<MaterialGpencilStyle>,
    pub texpaint_slots: Vec<TexPaintSlot>,
    pub preview_dirty: bool,
}

impl Material {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(), users: 0, use_nodes: true,
            diffuse_color: [0.8, 0.8, 0.8, 1.0], metallic: 0.0, roughness: 0.5,
            gp_style: None, texpaint_slots: Vec::new(), preview_dirty: false,
        }
    }
    pub fn copy_data(&self) -> Self {
        let mut copy = self.clone();
        copy.users = 0;
        copy
    }
}

/// Ensure grease-pencil settings exist, with upstream defaults.
pub fn gpencil_material_attr_init(ma: &mut Material) {
    if ma.gp_style.is_none() {
        ma.gp_style = Some(MaterialGpencilStyle::default());
    }
}

pub fn gpencil_material_add(name: &str) -> Material {
    let mut ma = Material::new(name);
    gpencil_material_attr_init(&mut ma);
    ma
}

// ---- Material slots ------------------------------------------------------
/// Slot list shared by objects and object-data, with per-slot link type
/// (true = linked to object, false = linked to data) and user counting
/// against a material registry.
#[derive(Clone, Debug, Default)]
pub struct MaterialSlots {
    pub slots: Vec<Option<String>>,
    pub link_to_object: Vec<bool>,
    /// 1-based active slot index, 0 = none.
    pub active: i32,
}

pub type MaterialRegistry = HashMap<String, Material>;

fn id_user_plus(registry: &mut MaterialRegistry, name: &Option<String>) {
    if let Some(name) = name {
        if let Some(ma) = registry.get_mut(name) {
            ma.users += 1;
        }
    }
}
fn id_user_minus(registry: &mut MaterialRegistry, name: &Option<String>) {
    if let Some(name) = name {
        if let Some(ma) = registry.get_mut(name) {
            ma.users -= 1;
        }
    }
}

impl MaterialSlots {
    pub fn len(&self) -> usize { self.slots.len() }
    pub fn is_empty(&self) -> bool { self.slots.is_empty() }

    /// 1-based slot access, as in the C API (`act`).
    pub fn get(&self, act: i32) -> Option<&str> {
        if act < 1 || act as usize > self.slots.len() {
            return None;
        }
        self.slots[act as usize - 1].as_deref()
    }

    pub fn sanitize_active_index(&mut self) {
        if self.slots.is_empty() {
            self.active = 0;
        } else {
            self.active = self.active.clamp(1, self.slots.len() as i32);
        }
    }

    /// Resize to `totcol` slots, adjusting user counts for removed slots.
    pub fn resize(&mut self, registry: &mut MaterialRegistry, totcol: usize, do_id_user: bool) {
        if totcol < self.slots.len() && do_id_user {
            for removed in &self.slots[totcol..] {
                id_user_minus(registry, removed);
            }
        }
        self.slots.resize(totcol, None);
        self.link_to_object.resize(totcol, false);
        self.sanitize_active_index();
    }

    pub fn append(&mut self, registry: &mut MaterialRegistry, material: Option<String>) {
        id_user_plus(registry, &material);
        self.slots.push(material);
        self.link_to_object.push(false);
        if self.active == 0 {
            self.active = 1;
        }
    }

    /// Remove slot at 0-based `index`, returning its material.
    pub fn pop(&mut self, registry: &mut MaterialRegistry, index: usize) -> Option<String> {
        if index >= self.slots.len() {
            return None;
        }
        let material = self.slots.remove(index);
        self.link_to_object.remove(index);
        id_user_minus(registry, &material);
        self.sanitize_active_index();
        material
    }

    pub fn clear(&mut self, registry: &mut MaterialRegistry) {
        for slot in &self.slots {
            id_user_minus(registry, slot);
        }
        self.slots.clear();
        self.link_to_object.clear();
        self.active = 0;
    }

    /// Assign to 1-based slot `act`; grows the list if needed (upstream
    /// pads with empty slots). Returns false for act < 1.
    pub fn assign(&mut self, registry: &mut MaterialRegistry,
                  material: Option<String>, act: i32) -> bool {
        if act < 1 {
            return false;
        }
        if act as usize > self.slots.len() {
            self.resize(registry, act as usize, true);
        }
        let index = act as usize - 1;
        id_user_minus(registry, &self.slots[index]);
        id_user_plus(registry, &material);
        self.slots[index] = material;
        true
    }

    /// Index (1-based) of the first slot holding `material`, 0 if absent.
    pub fn index_get(&self, material: &str) -> i32 {
        self.slots.iter().position(|s| s.as_deref() == Some(material))
            .map(|i| i as i32 + 1).unwrap_or(0)
    }

    /// Like `index_get`, checking the hint slot first.
    pub fn index_get_with_hint(&self, material: &str, hint_index: i32) -> i32 {
        if self.get(hint_index) == Some(material) {
            return hint_index;
        }
        self.index_get(material)
    }

    /// Ensure `material` occupies a slot; returns its 1-based index.
    pub fn ensure(&mut self, registry: &mut MaterialRegistry, material: &str) -> i32 {
        let existing = self.index_get(material);
        if existing > 0 {
            return existing;
        }
        self.append(registry, Some(material.to_string()));
        self.slots.len() as i32
    }

    /// Is 1-based slot `actcol` referenced by any face material index?
    pub fn slot_used(&self, actcol: i32, face_material_indices: &[i32]) -> bool {
        actcol >= 1 && face_material_indices.iter().any(|&i| i == actcol - 1)
    }

    /// Add a slot (optionally making it active). Fails past the limit.
    pub fn slot_add(&mut self, set_active: bool) -> bool {
        const MAX_SLOTS: usize = 32767;
        if self.slots.len() >= MAX_SLOTS {
            return false;
        }
        self.slots.push(None);
        self.link_to_object.push(false);
        if set_active || self.active == 0 {
            self.active = self.slots.len() as i32;
        }
        true
    }

    /// Remove the active slot.
    pub fn slot_remove(&mut self, registry: &mut MaterialRegistry) -> bool {
        if self.active < 1 {
            return false;
        }
        self.pop(registry, self.active as usize - 1);
        true
    }

    /// Remove slots not referenced by face indices; remaps the face
    /// indices in place. Returns how many slots were removed. The first
    /// slot is always kept (upstream keeps at least one slot).
    pub fn remove_unused(&mut self, registry: &mut MaterialRegistry,
                         face_material_indices: &mut [i32]) -> usize {
        let mut used = vec![false; self.slots.len()];
        for &i in face_material_indices.iter() {
            if i >= 0 && (i as usize) < used.len() {
                used[i as usize] = true;
            }
        }
        if !used.is_empty() {
            used[0] = true;
        }
        let remap = self.retain_slots(registry, &used);
        for i in face_material_indices.iter_mut() {
            if *i >= 0 && (*i as usize) < remap.len() {
                *i = remap[*i as usize];
            }
        }
        used.iter().filter(|&&u| !u).count()
    }

    pub fn remove_all(&mut self, registry: &mut MaterialRegistry) -> usize {
        let count = self.slots.len();
        self.clear(registry);
        count
    }

    /// Keep only slots marked in `keep`; returns old-index -> new-index
    /// map (-1 for removed, which callers remap to 0 as upstream does).
    fn retain_slots(&mut self, registry: &mut MaterialRegistry, keep: &[bool]) -> Vec<i32> {
        let mut remap = vec![-1i32; self.slots.len()];
        let mut new_slots = Vec::new();
        let mut new_links = Vec::new();
        for (i, slot) in self.slots.drain(..).enumerate() {
            if keep.get(i).copied().unwrap_or(false) {
                remap[i] = new_slots.len() as i32;
                new_slots.push(slot);
                new_links.push(self.link_to_object[i]);
            } else {
                id_user_minus(registry, &slot);
            }
        }
        self.slots = new_slots;
        self.link_to_object = new_links;
        self.sanitize_active_index();
        remap
    }

    /// Permute slots by `order` (new position -> old index), as when
    /// sorting slots; face indices are remapped accordingly.
    pub fn remap(&mut self, order: &[usize], face_material_indices: &mut [i32]) {
        if order.len() != self.slots.len() {
            return;
        }
        let old_slots = self.slots.clone();
        let old_links = self.link_to_object.clone();
        let mut old_to_new = vec![0i32; order.len()];
        for (new_i, &old_i) in order.iter().enumerate() {
            self.slots[new_i] = old_slots[old_i].clone();
            self.link_to_object[new_i] = old_links[old_i];
            old_to_new[old_i] = new_i as i32;
        }
        for i in face_material_indices.iter_mut() {
            if *i >= 0 && (*i as usize) < old_to_new.len() {
                *i = old_to_new[*i as usize];
            }
        }
    }

    /// Number of slots that hold a material (used count for evaluation).
    pub fn used_count(&self) -> usize {
        self.slots.iter().filter(|s| s.is_some()).count()
    }

    /// Highest 0-based index holding a material, if any.
    pub fn index_max(&self) -> Option<usize> {
        self.slots.iter().rposition(|s| s.is_some())
    }
}

/// Copy slot list from src to dst (user counts adjusted).
pub fn materials_copy(dst: &mut MaterialSlots, src: &MaterialSlots,
                      registry: &mut MaterialRegistry) {
    dst.clear(registry);
    for (slot, link) in src.slots.iter().zip(&src.link_to_object) {
        id_user_plus(registry, slot);
        dst.slots.push(slot.clone());
        dst.link_to_object.push(*link);
    }
    dst.active = src.active;
    dst.sanitize_active_index();
}

/// Make object and data slot lists the same length (pad the shorter).
pub fn materials_sync_length(object: &mut MaterialSlots, data: &mut MaterialSlots,
                             registry: &mut MaterialRegistry) {
    let target = object.len().max(data.len());
    object.resize(registry, target, true);
    data.resize(registry, target, true);
}

/// Compute, for each src slot, the dst slot with the same material
/// (adding it to dst when missing) — material remap between objects.
pub fn material_remap_calc(dst: &mut MaterialSlots, src: &MaterialSlots,
                           registry: &mut MaterialRegistry) -> Vec<i32> {
    src.slots.iter().map(|slot| match slot {
        Some(name) => dst.ensure(registry, name) - 1,
        None => 0,
    }).collect()
}

/// Remap face material-index attribute values through `remap`
/// (clamping out-of-range indices to 0, as the attribute remap does).
pub fn material_attr_indices_remap(indices: &mut [i32], remap: &[i32]) {
    for i in indices.iter_mut() {
        *i = if *i >= 0 && (*i as usize) < remap.len() {
            remap[*i as usize]
        } else {
            0
        };
    }
}

// ---- Color ramp blending -------------------------------------------------

pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> [f32; 3] {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let mut h = if delta == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / delta) % 6.0
    } else if max == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };
    h /= 6.0;
    if h < 0.0 {
        h += 1.0;
    }
    let s = if max == 0.0 { 0.0 } else { delta / max };
    [h, s, max]
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
    if s == 0.0 {
        return [v, v, v];
    }
    let h = (h - h.floor()) * 6.0;
    let i = h.floor() as i32;
    let f = h - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i % 6 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

/// Blend `col` into `r_col` by `fac` using a MA_RAMP_* mode. Alpha is
/// only touched by the plain blend mode, matching upstream.
pub fn ramp_blend(blend_type: i32, r_col: &mut [f32; 4], fac: f32, col: [f32; 4]) {
    let facm = 1.0 - fac;
    match blend_type {
        MA_RAMP_BLEND => {
            for i in 0..4 {
                r_col[i] = facm * r_col[i] + fac * col[i];
            }
        }
        MA_RAMP_ADD => for i in 0..3 { r_col[i] += fac * col[i]; },
        MA_RAMP_MULT => for i in 0..3 { r_col[i] *= facm + fac * col[i]; },
        MA_RAMP_SCREEN => for i in 0..3 {
            r_col[i] = 1.0 - (facm + fac * (1.0 - col[i])) * (1.0 - r_col[i]);
        },
        MA_RAMP_OVERLAY => for i in 0..3 {
            r_col[i] = if r_col[i] < 0.5 {
                r_col[i] * (facm + 2.0 * fac * col[i])
            } else {
                1.0 - (facm + 2.0 * fac * (1.0 - col[i])) * (1.0 - r_col[i])
            };
        },
        MA_RAMP_SUB => for i in 0..3 { r_col[i] -= fac * col[i]; },
        MA_RAMP_DIV => for i in 0..3 {
            if col[i] != 0.0 {
                r_col[i] = facm * r_col[i] + fac * r_col[i] / col[i];
            }
        },
        MA_RAMP_DIFF => for i in 0..3 {
            r_col[i] = facm * r_col[i] + fac * (r_col[i] - col[i]).abs();
        },
        MA_RAMP_EXCLUSION => for i in 0..3 {
            r_col[i] = (facm * r_col[i]
                + fac * (r_col[i] + col[i] - 2.0 * r_col[i] * col[i])).max(0.0);
        },
        MA_RAMP_DARK => for i in 0..3 {
            r_col[i] = r_col[i].min(col[i]) * fac + r_col[i] * facm;
        },
        MA_RAMP_LIGHT => for i in 0..3 {
            r_col[i] = r_col[i].max(col[i]) * fac + r_col[i] * facm;
        },
        MA_RAMP_DODGE => for i in 0..3 {
            if r_col[i] != 0.0 {
                let tmp = 1.0 - fac * col[i];
                r_col[i] = if tmp <= 0.0 || r_col[i] / tmp > 1.0 {
                    1.0
                } else {
                    r_col[i] / tmp
                };
            }
        },
        MA_RAMP_BURN => for i in 0..3 {
            let tmp = facm + fac * col[i];
            r_col[i] = if tmp <= 0.0 {
                0.0
            } else {
                (1.0 - (1.0 - r_col[i]) / tmp).clamp(0.0, 1.0)
            };
        },
        MA_RAMP_HUE => {
            let col_hsv = rgb_to_hsv(col[0], col[1], col[2]);
            if col_hsv[1] != 0.0 {
                let r_hsv = rgb_to_hsv(r_col[0], r_col[1], r_col[2]);
                let tmp = hsv_to_rgb(col_hsv[0], r_hsv[1], r_hsv[2]);
                for i in 0..3 {
                    r_col[i] = facm * r_col[i] + fac * tmp[i];
                }
            }
        }
        MA_RAMP_SAT => {
            let r_hsv = rgb_to_hsv(r_col[0], r_col[1], r_col[2]);
            if r_hsv[1] != 0.0 {
                let col_hsv = rgb_to_hsv(col[0], col[1], col[2]);
                let tmp = hsv_to_rgb(r_hsv[0], facm * r_hsv[1] + fac * col_hsv[1], r_hsv[2]);
                r_col[..3].copy_from_slice(&tmp);
            }
        }
        MA_RAMP_VAL => {
            let r_hsv = rgb_to_hsv(r_col[0], r_col[1], r_col[2]);
            let col_hsv = rgb_to_hsv(col[0], col[1], col[2]);
            let tmp = hsv_to_rgb(r_hsv[0], r_hsv[1], facm * r_hsv[2] + fac * col_hsv[2]);
            r_col[..3].copy_from_slice(&tmp);
        }
        MA_RAMP_COLOR => {
            let col_hsv = rgb_to_hsv(col[0], col[1], col[2]);
            let r_hsv = rgb_to_hsv(r_col[0], r_col[1], r_col[2]);
            let tmp = hsv_to_rgb(col_hsv[0], col_hsv[1], r_hsv[2]);
            for i in 0..3 {
                r_col[i] = facm * r_col[i] + fac * tmp[i];
            }
        }
        MA_RAMP_SOFT => for i in 0..3 {
            // Soft light (Pegtop formulation used by upstream).
            let blended = (1.0 - 2.0 * col[i]) * r_col[i] * r_col[i]
                + 2.0 * col[i] * r_col[i];
            r_col[i] = facm * r_col[i] + fac * blended;
        },
        MA_RAMP_LINEAR => for i in 0..3 {
            // Linear light.
            let blended = r_col[i] + 2.0 * col[i] - 1.0;
            r_col[i] = facm * r_col[i] + fac * blended;
        },
        _ => {}
    }
}

// ---- Texture paint slots -------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShaderNodeKind {
    ImageTexture,
    UvMap,
    Group { nodes: Vec<ShaderNode> },
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShaderNode {
    pub kind: ShaderNodeKind,
    pub image_name: Option<String>,
    pub uv_name: String,
    pub active: bool,
}

pub const PAINT_SLOT_FILTER_ALL: u32 = 0;
pub const PAINT_SLOT_FILTER_UV: u32 = 1 << 0;

/// Collect image-texture nodes (recursing into groups) as paint slots.
pub fn texpaint_slots_collect(nodes: &[ShaderNode], material_index: i32,
                              filter: u32) -> Vec<TexPaintSlot> {
    let mut slots = Vec::new();
    collect_recursive(nodes, material_index, filter, &mut slots);
    slots
}

fn collect_recursive(nodes: &[ShaderNode], material_index: i32, filter: u32,
                     slots: &mut Vec<TexPaintSlot>) {
    for node in nodes {
        match &node.kind {
            ShaderNodeKind::Group { nodes: inner } => {
                collect_recursive(inner, material_index, filter, slots);
            }
            ShaderNodeKind::ImageTexture => {
                if filter & PAINT_SLOT_FILTER_UV != 0 && node.uv_name.is_empty() {
                    continue;
                }
                slots.push(TexPaintSlot {
                    image_name: node.image_name.clone(),
                    uv_name: node.uv_name.clone(),
                    material_index,
                });
            }
            _ => {}
        }
    }
}

/// Refresh a material's paint-slot cache from its node graph.
pub fn texpaint_slot_refresh_cache(ma: &mut Material, nodes: &[ShaderNode]) {
    ma.texpaint_slots = texpaint_slots_collect(nodes, 0, PAINT_SLOT_FILTER_ALL);
}

/// Find the (group path, node index) of the image node backing a slot.
pub fn texpaint_slot_find_node<'a>(nodes: &'a [ShaderNode],
                                  image_name: &str) -> Option<&'a ShaderNode> {
    for node in nodes {
        match &node.kind {
            ShaderNodeKind::Group { nodes: inner } => {
                if let Some(found) = texpaint_slot_find_node(inner, image_name) {
                    return Some(found);
                }
            }
            ShaderNodeKind::ImageTexture if node.image_name.as_deref() == Some(image_name) => {
                return Some(node);
            }
            _ => {}
        }
    }
    None
}

// ---- Default materials ---------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefaultMaterialKind { Empty, Surface, Volume, Holdout, Gpencil, Gsplat }

/// Built-in fallback materials, created on demand upstream and freed at
/// exit; here constructed fresh with their characteristic settings.
pub fn material_default(kind: DefaultMaterialKind) -> Material {
    let mut ma = match kind {
        DefaultMaterialKind::Empty => Material::new("Default Empty"),
        DefaultMaterialKind::Surface => {
            let mut ma = Material::new("Default Surface");
            ma.diffuse_color = [0.8, 0.8, 0.8, 1.0];
            ma.roughness = 0.5;
            ma
        }
        DefaultMaterialKind::Volume => Material::new("Default Volume"),
        DefaultMaterialKind::Holdout => {
            let mut ma = Material::new("Default Holdout");
            ma.diffuse_color = [0.0, 0.0, 0.0, 0.0];
            ma
        }
        DefaultMaterialKind::Gpencil => gpencil_material_add("Default GPencil"),
        DefaultMaterialKind::Gsplat => Material::new("Default GSplat"),
    };
    ma.preview_dirty = false;
    ma
}

#[cfg(test)]
mod tests {
    use super::*;
    fn registry() -> MaterialRegistry {
        ["A", "B", "C"].iter()
            .map(|n| (n.to_string(), Material::new(n))).collect()
    }
    #[test]
    fn slot_assign_resize_users() {
        let mut reg = registry();
        let mut slots = MaterialSlots::default();
        assert!(slots.assign(&mut reg, Some("A".into()), 1));
        assert!(slots.assign(&mut reg, Some("B".into()), 3));
        assert_eq!(slots.len(), 3);
        assert_eq!(slots.get(2), None);
        assert_eq!(reg["A"].users, 1);
        slots.resize(&mut reg, 1, true);
        assert_eq!(reg["B"].users, 0);
        assert_eq!(slots.index_get("A"), 1);
        assert_eq!(slots.ensure(&mut reg, "C"), 2);
        assert_eq!(slots.ensure(&mut reg, "C"), 2);
        assert_eq!(reg["C"].users, 1);
    }
    #[test]
    fn remove_unused_remaps_faces() {
        let mut reg = registry();
        let mut slots = MaterialSlots::default();
        for name in ["A", "B", "C"] {
            slots.append(&mut reg, Some(name.into()));
        }
        let mut faces = vec![0, 2, 2, 0];
        assert_eq!(slots.remove_unused(&mut reg, &mut faces), 1);
        assert_eq!(slots.slots.len(), 2);
        assert_eq!(faces, vec![0, 1, 1, 0]);
        assert_eq!(reg["B"].users, 0);
        assert!(slots.slot_used(2, &faces));
        assert!(!slots.slot_used(3, &faces));
    }
    #[test]
    fn remap_and_sync() {
        let mut reg = registry();
        let mut src = MaterialSlots::default();
        src.append(&mut reg, Some("B".into()));
        src.append(&mut reg, Some("A".into()));
        let mut dst = MaterialSlots::default();
        dst.append(&mut reg, Some("A".into()));
        let remap = material_remap_calc(&mut dst, &src, &mut reg);
        assert_eq!(remap, vec![1, 0]);
        let mut indices = vec![0, 1, 5];
        material_attr_indices_remap(&mut indices, &remap);
        assert_eq!(indices, vec![1, 0, 0]);
        let mut object = MaterialSlots::default();
        materials_sync_length(&mut object, &mut dst, &mut reg);
        assert_eq!(object.len(), dst.len());
    }
    #[test]
    fn ramp_modes() {
        let mut col = [0.5, 0.5, 0.5, 1.0];
        ramp_blend(MA_RAMP_BLEND, &mut col, 1.0, [1.0, 0.0, 0.0, 0.5]);
        assert_eq!(col, [1.0, 0.0, 0.0, 0.5]);
        let mut col = [0.5, 0.25, 1.0, 1.0];
        ramp_blend(MA_RAMP_MULT, &mut col, 1.0, [0.5, 0.5, 0.5, 1.0]);
        assert_eq!(col[..3], [0.25, 0.125, 0.5]);
        let mut col = [1.0, 0.0, 0.0, 1.0];
        ramp_blend(MA_RAMP_HUE, &mut col, 1.0, [0.0, 1.0, 0.0, 1.0]);
        assert!(col[1] > 0.99 && col[0] < 0.01);
        // Every mode runs without panic and keeps alpha except blend.
        for mode in 0..=18 {
            let mut c = [0.3, 0.6, 0.9, 0.7];
            ramp_blend(mode, &mut c, 0.5, [0.9, 0.1, 0.4, 1.0]);
            if mode != MA_RAMP_BLEND {
                assert_eq!(c[3], 0.7);
            }
        }
        let hsv = rgb_to_hsv(1.0, 0.0, 0.0);
        assert_eq!(hsv_to_rgb(hsv[0], hsv[1], hsv[2]), [1.0, 0.0, 0.0]);
    }
    #[test]
    fn gpencil_and_texpaint() {
        let ma = gpencil_material_add("GP");
        let style = ma.gp_style.unwrap();
        assert_eq!(style.texture_pixsize, 100.0);
        assert_eq!(style.placement_mode, GP_MATERIAL_PLACEMENT_RADIUS);
        let nodes = vec![
            ShaderNode { kind: ShaderNodeKind::ImageTexture,
                         image_name: Some("tex".into()), uv_name: "UVMap".into(), active: true },
            ShaderNode { kind: ShaderNodeKind::Group { nodes: vec![
                ShaderNode { kind: ShaderNodeKind::ImageTexture,
                             image_name: Some("inner".into()), uv_name: String::new(), active: false },
            ]}, image_name: None, uv_name: String::new(), active: false },
        ];
        assert_eq!(texpaint_slots_collect(&nodes, 0, PAINT_SLOT_FILTER_ALL).len(), 2);
        assert_eq!(texpaint_slots_collect(&nodes, 0, PAINT_SLOT_FILTER_UV).len(), 1);
        assert!(texpaint_slot_find_node(&nodes, "inner").is_some());
        assert_eq!(material_default(DefaultMaterialKind::Holdout).diffuse_color[3], 0.0);
    }
}
