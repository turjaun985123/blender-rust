//! Button drag sources: attaching payloads (ID, asset, RNA, path,
//! name, image) to buttons and starting a drag from one. WM drag
//! objects are stand-ins: payloads are owned values, freeing and
//! drag-start calls are recorded as actions in upstream order.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_drag.cc";
pub const ORIGINAL_LINES: u32 = 135;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DragType {
    #[default]
    None,
    Id,
    Asset,
    AssetList,
    Rna,
    Path,
    Name,
}

pub mod drag_flag {
    /// Payload owned by button, freed with it (`BUT_DRAGPOIN_FREE`).
    pub const POIN_FREE: u32 = 1 << 0;
    /// Drag image is the whole button (`BUT_DRAG_FULL_BUT`).
    pub const FULL_BUT: u32 = 1 << 1;
}

pub const ICON_NONE: i32 = 0;
pub const BUT_ICON_PREVIEW: i64 = 1 << 0;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AssetImportSettings {
    pub method: String,
    pub use_instance: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DragPayload {
    Id(u64),
    Asset { asset: u64, settings: AssetImportSettings },
    Rna(u64),
    Paths(Vec<String>),
    Name(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum DragAction {
    FreePayload(DragType),
    /// `def_but_icon` without UI_HAS_ICON: icon does not draw.
    DefButIcon { icon: i32, flag: i64 },
    CreateDrag { icon: i32, drag_type: DragType, free_data: bool },
    DragImage { image: u64, scale: f32 },
    DragPreviewIcon(i32),
    StartPreparedDrag,
    StartAssetListDrag,
    OverridePathWithSpaceFilePaths,
}

#[derive(Debug, Clone, Default)]
pub struct Button {
    pub icon: i32,
    pub drag_type: DragType,
    pub drag_flag: u32,
    pub payload: Option<DragPayload>,
    pub image: Option<u64>,
    pub image_scale: f32,
    pub drag_preview_icon_id: i32,
    pub actions: Vec<DragAction>,
}

impl Button {
    fn free_old(&mut self) -> bool {
        let owned = self.drag_flag & drag_flag::POIN_FREE != 0;
        if owned {
            self.actions.push(DragAction::FreePayload(self.drag_type));
        }
        self.payload = None;
        owned
    }
    fn def_but_icon(&mut self, icon: i32, flag: i64) {
        self.icon = icon;
        self.actions.push(DragAction::DefButIcon { icon, flag });
    }
    /// Borrowed-payload replace: free old if owned, clear ownership.
    fn set_borrowed(&mut self, ty: DragType, payload: DragPayload) {
        self.drag_type = ty;
        if self.free_old() {
            self.drag_flag &= !drag_flag::POIN_FREE;
        }
        self.payload = Some(payload);
    }
    /// Owned-payload replace: free old if owned, take ownership.
    fn set_owned(&mut self, ty: DragType, payload: DragPayload) {
        self.drag_type = ty;
        self.free_old();
        self.payload = Some(payload);
        self.drag_flag |= drag_flag::POIN_FREE;
    }
}

pub fn button_dragflag_enable(but: &mut Button, flag: u32) {
    but.drag_flag |= flag;
}
pub fn button_drag_set_id(but: &mut Button, id: u64) {
    but.set_borrowed(DragType::Id, DragPayload::Id(id));
}
pub fn button_drag_attach_image(but: &mut Button, image: u64, scale: f32) {
    but.image = Some(image);
    but.image_scale = scale;
    button_dragflag_enable(but, drag_flag::FULL_BUT);
}
pub fn button_drag_set_asset(
    but: &mut Button,
    asset: u64,
    settings: AssetImportSettings,
    icon: i32,
    preview_icon: i32,
) {
    but.drag_type = DragType::Asset;
    but.def_but_icon(icon, BUT_ICON_PREVIEW);
    // set_owned re-assigns type; keep upstream order icon-then-free.
    but.set_owned(DragType::Asset, DragPayload::Asset { asset, settings });
    but.drag_preview_icon_id = preview_icon;
}
pub fn button_drag_set_rna(but: &mut Button, ptr: u64) {
    but.set_borrowed(DragType::Rna, DragPayload::Rna(ptr));
}
pub fn button_drag_set_path(but: &mut Button, path: &str) {
    but.set_owned(DragType::Path, DragPayload::Paths(vec![path.to_string()]));
}
pub fn button_drag_set_name(but: &mut Button, name: &str) {
    but.set_borrowed(DragType::Name, DragPayload::Name(name.to_string()));
}
pub fn button_drag_set_image(but: &mut Button, path: &str, icon: i32, image: u64, scale: f32) {
    but.def_but_icon(icon, 0);
    button_drag_set_path(but, path);
    button_drag_attach_image(but, image, scale);
}
pub fn button_drag_free(but: &mut Button) {
    if but.payload.is_some() && but.drag_flag & drag_flag::POIN_FREE != 0 {
        but.actions.push(DragAction::FreePayload(but.drag_type));
        but.payload = None;
    }
}
pub fn button_drag_is_draggable(but: &Button) -> bool {
    but.payload.is_some()
}

/// Hand payload to a new drag, attach image else preview icon,
/// start it, then asset-list / path-override extras.
pub fn button_drag_start(but: &mut Button) -> Vec<DragAction> {
    let mut actions = vec![DragAction::CreateDrag {
        icon: but.icon,
        drag_type: but.drag_type,
        free_data: but.drag_flag & drag_flag::POIN_FREE != 0,
    }];
    but.payload = None; // drag owns it now
    if let Some(image) = but.image {
        actions.push(DragAction::DragImage { image, scale: but.image_scale });
    } else if but.drag_preview_icon_id != ICON_NONE {
        actions.push(DragAction::DragPreviewIcon(but.drag_preview_icon_id));
    }
    actions.push(DragAction::StartPreparedDrag);
    if matches!(but.drag_type, DragType::Asset | DragType::Id) {
        actions.push(DragAction::StartAssetListDrag);
    }
    if but.drag_type == DragType::Path {
        actions.push(DragAction::OverridePathWithSpaceFilePaths);
    }
    but.actions.extend(actions.iter().cloned());
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacing_owned_frees_once_borrowed_not_freed() {
        let mut b = Button::default();
        button_drag_set_path(&mut b, "/tmp/a.png");
        button_drag_set_id(&mut b, 7);
        assert_eq!(b.actions, vec![DragAction::FreePayload(DragType::Path)]);
        assert_eq!(b.drag_flag & drag_flag::POIN_FREE, 0);
        button_drag_free(&mut b);
        assert_eq!(b.actions.len(), 1);
    }
    #[test]
    fn asset_start_adds_asset_list_and_preview() {
        let mut b = Button::default();
        button_drag_set_asset(&mut b, 3, AssetImportSettings::default(), 11, 12);
        let a = button_drag_start(&mut b);
        assert!(matches!(a[0], DragAction::CreateDrag { free_data: true, .. }));
        assert!(a.contains(&DragAction::DragPreviewIcon(12)));
        assert!(a.contains(&DragAction::StartAssetListDrag));
        assert!(!button_drag_is_draggable(&b));
    }
    #[test]
    fn image_beats_preview_icon() {
        let mut b = Button::default();
        b.drag_preview_icon_id = 99;
        button_drag_set_image(&mut b, "/tmp/b.png", 5, 42, 0.5);
        assert_ne!(b.drag_flag & drag_flag::FULL_BUT, 0);
        let a = button_drag_start(&mut b);
        assert!(a.contains(&DragAction::DragImage { image: 42, scale: 0.5 }));
        assert!(a.contains(&DragAction::OverridePathWithSpaceFilePaths));
        assert!(!a.contains(&DragAction::DragPreviewIcon(99)));
    }
}
