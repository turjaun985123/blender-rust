//! Delete-active-frame operator for legacy annotations. Poll requires
//! an active layer with an active frame; exec resolves the frame at
//! (or before) the scene's current frame, deletes it, and records the
//! depsgraph tag + notifier as actions over stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/editors/gpencil_legacy/gpencil_edit.cc";
pub const ORIGINAL_LINES: u32 = 110;
pub const STATUS: &str = "written";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
/// `GP_GETFRAME_USE_PREV`: fall back to the previous keyframe.
pub const GP_GETFRAME_USE_PREV: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flag: u32,
    pub exec: &'static str,
    pub poll: &'static str,
}

/// `GPENCIL_OT_annotation_active_frame_delete`.
pub const OPERATOR: OperatorDef = OperatorDef {
    name: "Delete Active Frame",
    idname: "GPENCIL_OT_annotation_active_frame_delete",
    description: "Delete the active frame for the active Annotation Layer",
    flag: OPTYPE_REGISTER | OPTYPE_UNDO,
    exec: "gpencil_actframe_delete_exec",
    poll: "annotation_actframe_delete_poll",
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    ReportError(&'static str),
    DeleteLayerFrame { layer: usize, frame_number: i32 },
    TagDepsgraph { recalc: &'static str },
    Notify { category: &'static str },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatorStatus {
    Finished,
    Cancelled,
}

/// Stand-in annotation layer: sorted keyframe numbers + active frame.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnnotationLayer {
    pub frames: Vec<i32>,
    pub active_frame: Option<i32>,
}

impl AnnotationLayer {
    /// Frame at `cfra`, or the latest frame before it when
    /// `GP_GETFRAME_USE_PREV` is set; `None` if neither exists.
    pub fn frame_get(&self, cfra: i32, flags: u32) -> Option<i32> {
        if self.frames.contains(&cfra) {
            return Some(cfra);
        }
        if flags & GP_GETFRAME_USE_PREV != 0 {
            return self.frames.iter().copied().filter(|f| *f < cfra).max();
        }
        None
    }
    pub fn delete_frame(&mut self, frame_number: i32) -> bool {
        if let Some(pos) = self.frames.iter().position(|f| *f == frame_number) {
            self.frames.remove(pos);
            if self.active_frame == Some(frame_number) {
                self.active_frame = self.frames.last().copied();
            }
            true
        } else {
            false
        }
    }
}

/// `annotation_actframe_delete_poll`.
pub fn poll(active_layer: Option<&AnnotationLayer>) -> bool {
    matches!(active_layer, Some(layer) if layer.active_frame.is_some())
}

/// `gpencil_actframe_delete_exec`. Note the upstream check order: the
/// frame is resolved first, then missing data / layer / frame report
/// and cancel (missing data is reported before missing frame).
pub fn exec(
    has_data: bool,
    layer_index: Option<usize>,
    layer: Option<&mut AnnotationLayer>,
    current_frame: i32,
) -> (OperatorStatus, Vec<Action>) {
    let resolved = layer
        .as_deref()
        .and_then(|l| l.frame_get(current_frame, GP_GETFRAME_USE_PREV));
    if !has_data {
        return (
            OperatorStatus::Cancelled,
            vec![Action::ReportError("No Grease Pencil data")],
        );
    }
    let (Some(index), Some(layer), Some(frame_number)) = (layer_index, layer, resolved) else {
        return (
            OperatorStatus::Cancelled,
            vec![Action::ReportError("No active frame to delete")],
        );
    };
    layer.delete_frame(frame_number);
    (
        OperatorStatus::Finished,
        vec![
            Action::DeleteLayerFrame {
                layer: index,
                frame_number,
            },
            Action::TagDepsgraph {
                recalc: "ID_RECALC_TRANSFORM | ID_RECALC_GEOMETRY",
            },
            Action::Notify {
                category: "NC_GPENCIL | ND_DATA | NA_EDITED",
            },
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer() -> AnnotationLayer {
        AnnotationLayer {
            frames: vec![1, 10, 20],
            active_frame: Some(10),
        }
    }

    #[test]
    fn poll_and_frame_lookup() {
        assert!(poll(Some(&layer())));
        assert!(!poll(None));
        let mut no_active = layer();
        no_active.active_frame = None;
        assert!(!poll(Some(&no_active)));
        assert_eq!(layer().frame_get(15, GP_GETFRAME_USE_PREV), Some(10));
        assert_eq!(layer().frame_get(15, 0), None);
        assert_eq!(layer().frame_get(0, GP_GETFRAME_USE_PREV), None);
    }

    #[test]
    fn exec_paths() {
        let mut l = layer();
        let (status, actions) = exec(true, Some(0), Some(&mut l), 12);
        assert_eq!(status, OperatorStatus::Finished);
        assert_eq!(l.frames, vec![1, 20]);
        assert_eq!(actions.len(), 3);

        let mut l = layer();
        let (status, actions) = exec(false, Some(0), Some(&mut l), 12);
        assert_eq!(status, OperatorStatus::Cancelled);
        assert_eq!(actions, vec![Action::ReportError("No Grease Pencil data")]);
        assert_eq!(l.frames.len(), 3);

        let (status, _) = exec(true, None, None, 12);
        assert_eq!(status, OperatorStatus::Cancelled);
        assert_eq!(OPERATOR.flag, OPTYPE_REGISTER | OPTYPE_UNDO);
    }
}
