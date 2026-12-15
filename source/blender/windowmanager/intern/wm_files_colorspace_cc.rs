//! Rust equivalent of upstream `wm_files_colorspace.cc`: the
//! "Set Blend File Working Color Space" operator over stand-in records.
//! OCIO/IMB color management, render/cache freeing, image/clip cache
//! invalidation, depsgraph tagging and the confirm popup are recorded
//! actions, not executed; safety checks, no-op detection, property
//! defaults and the notifier set are real logic.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_files_colorspace.cc";
pub const ORIGINAL_LINES: u32 = 212;
pub const STATUS: &str =
    "written-partial: OCIO working-space switch/conversion, render+sequencer cache freeing, image/clip invalidation and confirm popup recorded, not executed";

pub const OPERATOR_RUNNING_MODAL: u32 = 1 << 0;
pub const OPERATOR_CANCELLED: u32 = 1 << 1;
pub const OPERATOR_FINISHED: u32 = 1 << 2;
pub const OPERATOR_PASS_THROUGH: u32 = 1 << 3;
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const NOTE_CATEGORY: u32 = 0xff00_0000;
pub const NOTE_DATA: u32 = 0x00ff_0000;
pub const NOTE_SUBTYPE: u32 = 0x0000_ff00;
pub const NOTE_ACTION: u32 = 0x0000_00ff;

/// The four notifiers the exec path emits, in upstream order:
/// NC_SCENE|ND_SEQUENCER, NC_SCENE|ND_RENDER_OPTIONS, NC_SCENE|ND_NODES,
/// NC_WINDOW.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotifierKind {
    SceneSequencer,
    SceneRenderOptions,
    SceneNodes,
    Window,
}
pub const EXEC_NOTIFIERS: [NotifierKind; 4] = [
    NotifierKind::SceneSequencer,
    NotifierKind::SceneRenderOptions,
    NotifierKind::SceneNodes,
    NotifierKind::Window,
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkingSpaceItem {
    pub index: i32,
    pub name: String,
    pub label: String,
}

/// `working_space_itemf`: items come from the color-management config.
pub fn working_space_itemf(config_items: &[WorkingSpaceItem]) -> Vec<WorkingSpaceItem> {
    config_items.to_vec()
}

/// `IMB_colormanagement_working_space_get_indexed_name`: unknown index
/// yields "", which exec treats as a no-op.
pub fn working_space_indexed_name<'a>(items: &'a [WorkingSpaceItem], index: i32) -> &'a str {
    items.iter().find(|i| i.index == index).map(|i| i.name.as_str()).unwrap_or("")
}

/// `..._get_named_index`; -1 when unknown (the property default).
pub fn working_space_named_index(items: &[WorkingSpaceItem], name: &str) -> i32 {
    items.iter().find(|i| i.name == name).map(|i| i.index).unwrap_or(-1)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorSpaceContext {
    pub scene_linear_name: String,
    pub background_jobs_running: bool,
    pub modified_images_unsaved: bool,
    pub scene_count: usize,
    pub image_count: usize,
    pub movieclip_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetWorkingColorSpaceProps {
    pub convert_colors: bool,
    pub working_space: i32,
}
impl Default for SetWorkingColorSpaceProps {
    fn default() -> Self {
        Self { convert_colors: true, working_space: -1 }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColorSpaceAction {
    StopViewportRenders,
    FreePersistentRenderData,
    SetWorkingSpace(String),
    ConvertColors { depsgraph_tag: bool },
    FreeRenderResults,
    ClearSequencerCaches { scenes: usize },
    InvalidateImages { images: usize },
    InvalidateMovieClips { clips: usize },
    Notify(NotifierKind),
    ReportWarning(String),
    ConfirmPopup { title: String, message: String },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorSpaceOutcome {
    pub status: u32,
    pub actions: Vec<ColorSpaceAction>,
    pub new_scene_linear_name: Option<String>,
}

/// `wm_set_working_space_check_safe`: jobs first, then modified images.
pub fn check_safe(ctx: &ColorSpaceContext, actions: &mut Vec<ColorSpaceAction>) -> bool {
    if ctx.background_jobs_running {
        actions.push(ColorSpaceAction::ReportWarning(
            "Can't change working space while jobs are running".to_string(),
        ));
        return false;
    }
    if ctx.modified_images_unsaved {
        actions.push(ColorSpaceAction::ReportWarning(
            "Can't change working space with modified images, save them first".to_string(),
        ));
        return false;
    }
    true
}

/// `wm_set_working_color_space_exec`.
pub fn exec(ctx: &ColorSpaceContext, props: &SetWorkingColorSpaceProps, items: &[WorkingSpaceItem]) -> ColorSpaceOutcome {
    let mut out = ColorSpaceOutcome::default();
    let working_space = working_space_indexed_name(items, props.working_space);
    if !check_safe(ctx, &mut out.actions) {
        out.status = OPERATOR_CANCELLED;
        return out;
    }
    if working_space.is_empty() || working_space == ctx.scene_linear_name {
        out.status = OPERATOR_CANCELLED;
        return out;
    }
    out.actions.push(ColorSpaceAction::StopViewportRenders);
    out.actions.push(ColorSpaceAction::FreePersistentRenderData);
    out.actions.push(ColorSpaceAction::SetWorkingSpace(working_space.to_string()));
    if props.convert_colors {
        out.actions.push(ColorSpaceAction::ConvertColors { depsgraph_tag: true });
    }
    out.new_scene_linear_name = Some(working_space.to_string());
    out.actions.push(ColorSpaceAction::FreeRenderResults);
    out.actions.push(ColorSpaceAction::ClearSequencerCaches { scenes: ctx.scene_count });
    out.actions.push(ColorSpaceAction::InvalidateImages { images: ctx.image_count });
    out.actions.push(ColorSpaceAction::InvalidateMovieClips { clips: ctx.movieclip_count });
    for kind in EXEC_NOTIFIERS {
        out.actions.push(ColorSpaceAction::Notify(kind));
    }
    out.status = OPERATOR_FINISHED;
    out
}

/// `wm_set_working_color_space_invoke`: unset (-1) resolves to the config
/// default; equal-to-current cancels; otherwise confirm popup.
pub fn invoke(
    ctx: &ColorSpaceContext,
    props: &SetWorkingColorSpaceProps,
    items: &[WorkingSpaceItem],
    default_working_space: &str,
) -> (ColorSpaceOutcome, SetWorkingColorSpaceProps) {
    let mut out = ColorSpaceOutcome::default();
    let mut props = *props;
    if !check_safe(ctx, &mut out.actions) {
        out.status = OPERATOR_CANCELLED;
        return (out, props);
    }
    if props.working_space == -1 {
        props.working_space = working_space_named_index(items, default_working_space);
    }
    if working_space_indexed_name(items, props.working_space) == ctx.scene_linear_name {
        out.status = OPERATOR_CANCELLED;
        return (out, props);
    }
    out.actions.push(ColorSpaceAction::ConfirmPopup {
        title: "Apply".to_string(),
        message: "To match renders with the previous working space as closely as possible, \
                  colors in all materials, lights and geometry must be converted.\n\n\
                  Some node graphs cannot be converted accurately and may need manual fix-ups."
            .to_string(),
    });
    out.status = OPERATOR_RUNNING_MODAL;
    (out, props)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorType {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flag: u32,
    pub has_exec: bool,
    pub has_invoke: bool,
    pub main_property: &'static str,
}
pub fn wm_ot_set_working_color_space() -> OperatorType {
    OperatorType {
        name: "Set Blend File Working Color Space",
        idname: "WM_OT_set_working_color_space",
        description: "Change the working color space of all colors in this blend file",
        flag: OPTYPE_UNDO | OPTYPE_REGISTER,
        has_exec: true,
        has_invoke: true,
        main_property: "working_space",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub identifier: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub kind: &'static str,
    pub default_bool: bool,
    pub default_enum: i32,
    pub translation_context: Option<&'static str>,
}
pub const PROPERTIES: [PropertyDef; 2] = [
    PropertyDef {
        identifier: "convert_colors",
        label: "Convert Colors in All Data-blocks",
        description: "Change colors in all data-blocks to the new working space",
        kind: "bool",
        default_bool: true,
        default_enum: 0,
        translation_context: None,
    },
    PropertyDef {
        identifier: "working_space",
        label: "Working Space",
        description: "Color space to set",
        kind: "enum",
        default_bool: false,
        default_enum: -1,
        translation_context: Some("Color Management"),
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    fn items() -> Vec<WorkingSpaceItem> {
        vec![
            WorkingSpaceItem { index: 0, name: "Linear Rec.709".into(), label: "Linear".into() },
            WorkingSpaceItem { index: 1, name: "ACEScg".into(), label: "ACEScg".into() },
        ]
    }
    fn ctx() -> ColorSpaceContext {
        ColorSpaceContext {
            scene_linear_name: "Linear Rec.709".into(),
            scene_count: 2,
            image_count: 3,
            movieclip_count: 1,
            ..Default::default()
        }
    }
    #[test]
    fn exec_switches_and_notifies_in_order() {
        let props = SetWorkingColorSpaceProps { convert_colors: true, working_space: 1 };
        let out = exec(&ctx(), &props, &items());
        assert_eq!(out.status, OPERATOR_FINISHED);
        assert_eq!(out.new_scene_linear_name.as_deref(), Some("ACEScg"));
        let notifies: Vec<_> = out.actions.iter().filter_map(|a| match a {
            ColorSpaceAction::Notify(k) => Some(*k),
            _ => None,
        }).collect();
        assert_eq!(notifies, EXEC_NOTIFIERS.to_vec());
    }
    #[test]
    fn exec_noop_and_unsafe_cancel() {
        let same = SetWorkingColorSpaceProps { convert_colors: true, working_space: 0 };
        assert_eq!(exec(&ctx(), &same, &items()).status, OPERATOR_CANCELLED);
        let unknown = SetWorkingColorSpaceProps { convert_colors: true, working_space: 99 };
        assert_eq!(exec(&ctx(), &unknown, &items()).status, OPERATOR_CANCELLED);
        let mut busy = ctx();
        busy.background_jobs_running = true;
        let props = SetWorkingColorSpaceProps { convert_colors: false, working_space: 1 };
        let out = exec(&busy, &props, &items());
        assert_eq!(out.status, OPERATOR_CANCELLED);
        assert!(matches!(out.actions[0], ColorSpaceAction::ReportWarning(_)));
    }
    #[test]
    fn invoke_resolves_default_then_confirms() {
        let (out, props) = invoke(&ctx(), &SetWorkingColorSpaceProps::default(), &items(), "ACEScg");
        assert_eq!(props.working_space, 1);
        assert_eq!(out.status, OPERATOR_RUNNING_MODAL);
        let (out2, _) = invoke(&ctx(), &SetWorkingColorSpaceProps::default(), &items(), "Linear Rec.709");
        assert_eq!(out2.status, OPERATOR_CANCELLED);
    }
}
