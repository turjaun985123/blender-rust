//! Grease Pencil eyedropper (`UI_OT_eyedropper_grease_pencil_color`):
//! sample a color (with Ctrl/Shift material-mode shortcuts and drag
//! accumulation) and apply it as a new/existing GP material
//! (stroke/fill/both), palette color, or brush color.
//!
//! Screen sampling and ID creation are stand-ins/recorded; mode
//! resolution, similar-material/palette matching and modal flow are
//! real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/eyedroppers/eyedropper_grease_pencil_color.cc";
pub const ORIGINAL_LINES: u32 = 481;
pub const STATUS: &str = "written-partial: screen sampling, material/palette/brush ID creation recorded/stand-in";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { RunningModal, Finished, Cancelled, PassThrough }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i8)]
pub enum EyeMode { Material = 0, Palette = 1, Brush = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i8)]
pub enum MaterialMode { Stroke = 0, Fill = 1, Both = 2 }

pub const ITEMS_MODE: &[(i32, &str, &str)] = &[
    (0, "MATERIAL", "Material"), (1, "PALETTE", "Palette"), (2, "BRUSH", "Brush"),
];
pub const ITEMS_MATERIAL_MODE: &[(i32, &str, &str)] = &[
    (0, "STROKE", "Stroke"), (1, "FILL", "Fill"), (2, "BOTH", "Both"),
];

/// Ctrl = fill, Shift = both, otherwise the operator's material mode.
pub fn material_mode_from_event(base: MaterialMode, ctrl: bool, shift: bool) -> MaterialMode {
    if shift { MaterialMode::Both }
    else if ctrl { MaterialMode::Fill }
    else { base }
}

pub fn compare_v3v3(a: [f32; 3], b: [f32; 3], eps: f32) -> bool {
    (a[0] - b[0]).abs() <= eps && (a[1] - b[1]).abs() <= eps && (a[2] - b[2]).abs() <= eps
}
pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GpMaterial {
    pub name: String,
    pub stroke_rgba: [f32; 4],
    pub fill_rgba: [f32; 4],
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Palette { pub name: String, pub colors: Vec<[f32; 4]> }

/// Find a similar material in the object's slots for the mode.
pub fn find_similar_material(materials: &[GpMaterial], color: [f32; 3],
                             mat_mode: MaterialMode) -> Option<usize> {
    materials.iter().position(|ma| {
        let found_stroke = compare_v3v3(
            [ma.stroke_rgba[0], ma.stroke_rgba[1], ma.stroke_rgba[2]], color, 0.01);
        let found_fill = compare_v3v3(
            [ma.fill_rgba[0], ma.fill_rgba[1], ma.fill_rgba[2]], color, 0.01);
        match mat_mode {
            MaterialMode::Stroke => found_stroke,
            MaterialMode::Fill => found_fill,
            MaterialMode::Both => found_stroke && found_fill,
        }
    })
}

#[derive(Clone, Debug, PartialEq)]
pub enum GpAction {
    AddModalHandler,
    CursorModalRestore,
    SelectMaterial { index: usize },
    CreateMaterial { name: String, stroke: Option<[f32; 3]>, fill: Option<[f32; 3]> },
    CreatePalette { name: String },
    AddPaletteColor { color: [f32; 4] },
    SelectPaletteColor { index: usize },
    SetBrushColor { color: [f32; 3] },
    WorkspaceStatus { mode: MaterialMode },
    UndoPush { name: String },
}

#[derive(Clone, Debug)]
pub struct EyedropperGreasePencil {
    pub display: Option<String>,
    pub accum_start: bool,
    pub accum_col: [f32; 3],
    pub accum_tot: i32,
    pub color: [f32; 3],
    pub mode: EyeMode,
    pub mat_mode: MaterialMode,
    pub materials: Vec<GpMaterial>,
    pub active_material: Option<usize>,
    pub palette: Option<Palette>,
    pub active_palette_color: Option<usize>,
    pub brush_color: [f32; 3],
    pub actions: Vec<GpAction>,
}

impl Default for EyedropperGreasePencil {
    fn default() -> Self {
        Self { display: None, accum_start: false, accum_col: [0.0; 3], accum_tot: 0,
            color: [0.0; 3], mode: EyeMode::Material, mat_mode: MaterialMode::Stroke,
            materials: Vec::new(), active_material: None, palette: None,
            active_palette_color: None, brush_color: [0.0; 3], actions: Vec::new() }
    }
}

impl EyedropperGreasePencil {
    pub fn init(mode: EyeMode, mat_mode: MaterialMode, display_device: Option<&str>) -> Self {
        Self { mode, mat_mode, display: display_device.map(Into::into), ..Default::default() }
    }
    /// Sample display-referred color, convert to scene linear, accumulate.
    pub fn sample(&mut self, display_col: [f32; 3]) -> [f32; 3] {
        let col = [srgb_to_linear(display_col[0]), srgb_to_linear(display_col[1]),
                   srgb_to_linear(display_col[2])];
        if self.accum_start {
            for i in 0..3 { self.accum_col[i] += col[i]; }
            self.accum_tot += 1;
            let n = self.accum_tot as f32;
            self.color = [self.accum_col[0] / n, self.accum_col[1] / n, self.accum_col[2] / n];
        } else {
            self.color = col;
        }
        self.color
    }
    pub fn add_material(&mut self, color: [f32; 3], mat_mode: MaterialMode) {
        if let Some(index) = find_similar_material(&self.materials, color, mat_mode) {
            self.active_material = Some(index);
            self.actions.push(GpAction::SelectMaterial { index });
            return;
        }
        let stroke = matches!(mat_mode, MaterialMode::Stroke | MaterialMode::Both)
            .then_some(color);
        let fill = matches!(mat_mode, MaterialMode::Fill | MaterialMode::Both)
            .then_some(color);
        let name = format!("Material.{}", self.materials.len());
        self.materials.push(GpMaterial {
            name: name.clone(),
            stroke_rgba: stroke.map_or([0.0, 0.0, 0.0, 1.0], |c| [c[0], c[1], c[2], 1.0]),
            fill_rgba: fill.map_or([0.0, 0.0, 0.0, 1.0], |c| [c[0], c[1], c[2], 1.0]),
        });
        self.active_material = Some(self.materials.len() - 1);
        self.actions.push(GpAction::CreateMaterial { name, stroke, fill });
        self.actions.push(GpAction::UndoPush { name: "Grease Pencil Eyedropper".into() });
    }
    pub fn add_palette_color(&mut self, color: [f32; 3]) {
        if self.palette.is_none() {
            self.palette = Some(Palette { name: "Grease Pencil".into(), colors: Vec::new() });
            self.actions.push(GpAction::CreatePalette { name: "Grease Pencil".into() });
        }
        let palette = self.palette.as_mut().unwrap();
        let rgba = [color[0], color[1], color[2], 1.0];
        if let Some(index) = palette.colors.iter().position(|c| {
            compare_v3v3([c[0], c[1], c[2]], color, 0.01)
        }) {
            self.active_palette_color = Some(index);
            self.actions.push(GpAction::SelectPaletteColor { index });
            return;
        }
        palette.colors.push(rgba);
        self.active_palette_color = Some(palette.colors.len() - 1);
        self.actions.push(GpAction::AddPaletteColor { color: rgba });
    }
    pub fn apply(&mut self, ctrl: bool, shift: bool) {
        let color = self.color;
        match self.mode {
            EyeMode::Material => {
                let mat_mode = material_mode_from_event(self.mat_mode, ctrl, shift);
                self.add_material(color, mat_mode);
            }
            EyeMode::Palette => self.add_palette_color(color),
            EyeMode::Brush => {
                self.brush_color = color;
                self.actions.push(GpAction::SetBrushColor { color });
            }
        }
    }
    pub fn invoke(&mut self) -> OperatorStatus {
        self.actions.push(GpAction::AddModalHandler);
        OperatorStatus::RunningModal
    }
    pub fn cancel(&mut self) {
        self.actions.push(GpAction::CursorModalRestore);
    }
    pub fn modal(&mut self, modal_value: Option<i32>, mouse_move: bool,
                 display_col: [f32; 3], ctrl: bool, shift: bool) -> OperatorStatus {
        match modal_value {
            Some(3) => { // SAMPLE_BEGIN
                self.accum_start = true;
                self.accum_col = [0.0; 3];
                self.accum_tot = 0;
                self.sample(display_col);
                OperatorStatus::RunningModal
            }
            Some(4) => { // SAMPLE_RESET
                self.accum_start = false;
                self.accum_tot = 0;
                self.color = [0.0; 3];
                OperatorStatus::RunningModal
            }
            Some(1) => { self.cancel(); OperatorStatus::Cancelled }
            Some(2) => {
                self.sample(display_col);
                self.apply(ctrl, shift);
                self.actions.push(GpAction::CursorModalRestore);
                OperatorStatus::Finished
            }
            _ if mouse_move => {
                self.sample(display_col);
                self.actions.push(GpAction::WorkspaceStatus {
                    mode: material_mode_from_event(self.mat_mode, ctrl, shift) });
                OperatorStatus::RunningModal
            }
            _ => OperatorStatus::PassThrough,
        }
    }
    pub fn exec(&mut self, display_col: [f32; 3]) -> OperatorStatus {
        self.sample(display_col);
        self.apply(false, false);
        OperatorStatus::Finished
    }
}

pub fn eyedropper_grease_pencil_poll(active_is_grease_pencil: bool) -> bool {
    active_is_grease_pencil
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorType {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub invoke: &'static str, pub modal: &'static str, pub cancel: &'static str,
    pub exec: &'static str, pub poll: &'static str, pub flag: &'static str,
    pub properties: &'static [(&'static str, &'static str, &'static str)],
}
pub fn operator_type() -> OperatorType {
    OperatorType { name: "Grease Pencil Eyedropper",
        idname: "UI_OT_eyedropper_grease_pencil_color",
        description: "Sample a color from the Blender Window and create Grease Pencil material",
        invoke: "eyedropper_grease_pencil_invoke", modal: "eyedropper_grease_pencil_modal",
        cancel: "eyedropper_grease_pencil_cancel", exec: "eyedropper_grease_pencil_exec",
        poll: "eyedropper_grease_pencil_poll", flag: "OPTYPE_UNDO | OPTYPE_BLOCKING",
        properties: &[("mode", "Mode", "MATERIAL"),
                      ("material_mode", "Material Mode", "STROKE")] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn material_create_and_reuse() {
        let mut eye = EyedropperGreasePencil::init(
            EyeMode::Material, MaterialMode::Stroke, Some("sRGB"));
        eye.exec([1.0, 0.0, 0.0]);
        assert_eq!(eye.materials.len(), 1);
        assert_eq!(eye.materials[0].stroke_rgba, [1.0, 0.0, 0.0, 1.0]);
        eye.exec([1.0, 0.0, 0.0]);
        assert_eq!(eye.materials.len(), 1);
        // Shift = both stroke+fill: existing stroke-only does not match Both.
        eye.modal(Some(2), false, [1.0, 0.0, 0.0], false, true);
        assert_eq!(eye.materials.len(), 2);
        assert_eq!(material_mode_from_event(MaterialMode::Stroke, true, false),
                   MaterialMode::Fill);
    }
    #[test]
    fn palette_and_brush_modes() {
        let mut eye = EyedropperGreasePencil::init(
            EyeMode::Palette, MaterialMode::Stroke, None);
        eye.exec([0.0, 1.0, 0.0]);
        eye.exec([0.0, 1.0, 0.0]);
        assert_eq!(eye.palette.as_ref().unwrap().colors.len(), 1);
        let mut brush = EyedropperGreasePencil::init(
            EyeMode::Brush, MaterialMode::Stroke, None);
        brush.exec([0.0, 0.0, 1.0]);
        assert_eq!(brush.brush_color, [0.0, 0.0, 1.0]);
        assert_eq!(operator_type().flag, "OPTYPE_UNDO | OPTYPE_BLOCKING");
    }
}
