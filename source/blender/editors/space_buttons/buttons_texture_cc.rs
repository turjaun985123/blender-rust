//! Texture-user templates for the Properties editor.
//! Original: `source/blender/editors/space_buttons/buttons_texture.cc` (707 lines).
//! STATUS: written-partial — omitted: live RNA/node-tree traversal, ID
//! remapping, actual uiLayout widget creation, notifier dispatch.
//! Modelled as user-collection logic + layout plans over stand-ins.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_buttons/buttons_texture.cc";
pub const ORIGINAL_LINES: u32 = 707;
pub const STATUS: &str = "written-partial";
// DNA verified: DNA_space_enums.h BCONTEXT_TEXTURE=6, SB_TEX_USER_LIMITED=1<<3.
pub const BCONTEXT_TEXTURE: i16 = 6;
pub const SB_TEX_USER_LIMITED: u8 = 1 << 3;
pub const MAX_MTEX: usize = 18;
pub const ID_TE: u16 = u16::from_be_bytes(*b"TE");
pub const ID_MA: u16 = u16::from_be_bytes(*b"MA");
pub const ID_WO: u16 = u16::from_be_bytes(*b"WO");
pub const ID_LA: u16 = u16::from_be_bytes(*b"LA");
pub const ID_BR: u16 = u16::from_be_bytes(*b"BR");
pub const ID_LS: u16 = u16::from_be_bytes(*b"LS");
pub const ID_OB: u16 = u16::from_be_bytes(*b"OB");
pub const ID_SCE: u16 = u16::from_be_bytes(*b"SC");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureUserKind { NodeSocket, RnaProperty, Node, MTexSlot, ModifierGeoNodes, Brush, LineStyle, ParticleSettings, ForceField, World, Lamp, Material }

#[derive(Clone, Debug, PartialEq)]
pub struct TextureUser {
    pub kind: TextureUserKind, pub owner_name: String, pub label: String,
    pub icon: &'static str, pub texture_name: Option<String>,
    pub slot_index: Option<usize>, pub active: bool,
}
impl TextureUser {
    pub fn new(kind: TextureUserKind, owner: &str, label: &str) -> Self {
        Self { kind, owner_name: owner.into(), label: label.into(), icon: icon_for_kind(kind),
               texture_name: None, slot_index: None, active: false }
    }
    pub fn display_label(&self) -> String {
        match &self.texture_name { Some(t) => format!("{}: {}", self.label, t), None => self.label.clone() }
    }
}
pub fn icon_for_kind(k: TextureUserKind) -> &'static str {
    match k {
        TextureUserKind::Brush => "BRUSH_DATA",
        TextureUserKind::ForceField => "FORCE_TEXTURE",
        TextureUserKind::Node | TextureUserKind::NodeSocket => "NODE_TEXTURE",
        TextureUserKind::Material => "MATERIAL",
        TextureUserKind::World => "WORLD",
        TextureUserKind::Lamp => "LIGHT",
        _ => "TEXTURE",
    }
}

#[derive(Clone, Debug, Default)]
pub struct TextureContext {
    pub users: Vec<TextureUser>, pub active_index: Option<usize>,
    pub limited: bool, pub tex_flag: u8,
}
impl TextureContext {
    pub fn add(&mut self, mut user: TextureUser) {
        if self.users.iter().any(|u| u.kind == user.kind && u.owner_name == user.owner_name && u.slot_index == user.slot_index) { return; }
        if user.active && self.active_index.is_none() { self.active_index = Some(self.users.len()); }
        if self.is_limited() { user.label = user.owner_name.clone(); }
        self.users.push(user);
    }
    pub fn active_user(&self) -> Option<&TextureUser> {
        self.active_index.and_then(|i| self.users.get(i)).or_else(|| self.users.first())
    }
    pub fn set_active(&mut self, index: usize) -> bool {
        if index >= self.users.len() { return false; }
        for (i, u) in self.users.iter_mut().enumerate() { u.active = i == index; }
        self.active_index = Some(index); true
    }
    pub fn is_limited(&self) -> bool { self.tex_flag & SB_TEX_USER_LIMITED != 0 || self.limited }
}

pub fn buttons_texture_user_socket_property_add(ctx: &mut TextureContext, node: &str, socket: &str, tex: Option<&str>, active: bool) {
    let mut u = TextureUser::new(TextureUserKind::NodeSocket, node, socket);
    u.texture_name = tex.map(str::to_string); u.active = active; ctx.add(u);
}
pub fn buttons_texture_user_property_add(ctx: &mut TextureContext, owner: &str, label: &str, tex: Option<&str>) {
    let mut u = TextureUser::new(TextureUserKind::RnaProperty, owner, label);
    u.texture_name = tex.map(str::to_string); ctx.add(u);
}
pub fn buttons_texture_user_node_add(ctx: &mut TextureContext, node: &str, active_tex: bool, tex: Option<&str>) {
    let mut u = TextureUser::new(TextureUserKind::Node, node, node);
    u.texture_name = tex.map(str::to_string); u.active = active_tex; ctx.add(u);
}
pub fn buttons_texture_user_mtex_add(ctx: &mut TextureContext, owner: &str, slot: usize, tex: Option<&str>) {
    if slot >= MAX_MTEX { return; }
    let mut u = TextureUser::new(TextureUserKind::MTexSlot, owner, &format!("Slot {}", slot + 1));
    u.slot_index = Some(slot); u.texture_name = tex.map(str::to_string); ctx.add(u);
}
pub fn buttons_texture_users_find_nodetree(ctx: &mut TextureContext, nodes: &[(&str, bool, Option<&str>)]) {
    for (n, a, t) in nodes { buttons_texture_user_node_add(ctx, n, *a, *t); }
}
pub fn buttons_texture_modifier_geonodes_users_add(ctx: &mut TextureContext, modifier: &str, sockets: &[(&str, Option<&str>)]) {
    for (s, t) in sockets {
        let mut u = TextureUser::new(TextureUserKind::ModifierGeoNodes, modifier, s);
        u.texture_name = t.map(str::to_string); ctx.add(u);
    }
}
pub fn buttons_texture_modifier_foreach(ctx: &mut TextureContext, modifiers: &[(&str, &[(&str, Option<&str>)])]) {
    for (n, s) in modifiers { buttons_texture_modifier_geonodes_users_add(ctx, n, s); }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextSource { Material, World, Lamp, Brush, LineStyle, Object, Scene, None }
pub fn context_source_for_id_type(id_type: u16) -> ContextSource {
    match id_type {
        ID_MA => ContextSource::Material, ID_WO => ContextSource::World,
        ID_LA => ContextSource::Lamp, ID_BR => ContextSource::Brush,
        ID_LS => ContextSource::LineStyle, ID_OB => ContextSource::Object,
        ID_SCE => ContextSource::Scene, _ => ContextSource::None,
    }
}
pub fn buttons_texture_context_compute(limited: bool, tex_flag: u8, collected: Vec<TextureUser>) -> TextureContext {
    let mut ctx = TextureContext { limited, tex_flag, ..Default::default() };
    for u in collected { ctx.add(u); }
    if ctx.active_index.is_none() && !ctx.users.is_empty() {
        ctx.active_index = Some(0); ctx.users[0].active = true;
    }
    ctx
}

#[derive(Clone, Debug, PartialEq)]
pub enum LayoutItem {
    Label { text: String, icon: &'static str },
    Menu { text: String, icon: &'static str, items: Vec<String> },
    IdTemplate { id_type: u16, text: String },
    Operator { idname: &'static str, text: String, icon: &'static str },
    Preview { texture: String },
}
pub fn template_texture_user_menu(ctx: &TextureContext) -> LayoutItem {
    LayoutItem::Menu {
        text: ctx.active_user().map(|u| u.display_label()).unwrap_or_else(|| "Texture".into()),
        icon: "TEXTURE",
        items: ctx.users.iter().map(|u| u.display_label()).collect(),
    }
}
pub fn template_texture_select(ctx: &TextureContext) -> Vec<LayoutItem> {
    let mut out = vec![template_texture_user_menu(ctx)];
    if let Some(a) = ctx.active_user() {
        out.push(LayoutItem::IdTemplate { id_type: ID_TE, text: a.texture_name.clone().unwrap_or_default() });
    }
    out
}
pub fn ui_template_texture_user(ctx: &TextureContext) -> Vec<LayoutItem> {
    if ctx.users.is_empty() {
        return vec![LayoutItem::Label { text: "No texture users".into(), icon: "NONE" }];
    }
    template_texture_select(ctx)
}
pub fn template_texture_show(ctx: &TextureContext) -> Vec<LayoutItem> {
    let mut out = Vec::new();
    if let Some(tex) = ctx.active_user().and_then(|u| u.texture_name.clone()) {
        out.push(LayoutItem::Preview { texture: tex });
    }
    out.push(LayoutItem::Operator { idname: "texture.new", text: "New".into(), icon: "ADD" });
    out
}
pub fn ui_template_texture_show(ctx: &TextureContext) -> Vec<LayoutItem> { template_texture_show(ctx) }
pub fn find_area_properties(is_properties: bool) -> bool { is_properties }
pub fn find_space_properties(has: bool) -> bool { has }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn dedupe_and_active() {
        let mut c = TextureContext::default();
        buttons_texture_user_mtex_add(&mut c, "Mat", 0, Some("Tex"));
        buttons_texture_user_mtex_add(&mut c, "Mat", 0, Some("Tex"));
        buttons_texture_user_mtex_add(&mut c, "Mat", MAX_MTEX, None);
        assert_eq!(c.users.len(), 1); assert!(c.set_active(0)); assert!(!c.set_active(9));
    }
    #[test] fn dispatch_and_menu() {
        assert_eq!(context_source_for_id_type(ID_BR), ContextSource::Brush);
        let ctx = buttons_texture_context_compute(false, 0, vec![TextureUser::new(TextureUserKind::Material, "M", "Diffuse")]);
        assert_eq!(ctx.active_index, Some(0));
        assert_eq!(ui_template_texture_user(&ctx).len(), 2);
        assert_eq!(BCONTEXT_TEXTURE, 6);
    }
}
