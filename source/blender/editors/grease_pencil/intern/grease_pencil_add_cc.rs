//! Default Grease Pencil object contents: blank, the sample stroke,
//! and Suzanne. Material colour templates, layer/material assembly
//! order, drawing-data construction (offsets, attributes, transform)
//! and the sRGB-to-linear conversion are real over stand-ins.
//!
//! The bulk of the upstream file is baked point data (the 175-point
//! sample stroke and Suzanne's 700 fill / 516 line points with their
//! radii and opacities); those coordinate tables are not reproduced
//! here, only their shapes, counts, offsets structure and the
//! material/hide/fill-id assignment tables that index into them.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/grease_pencil/intern/grease_pencil_add.cc";
pub const ORIGINAL_LINES: u32 = 1295;
pub const STATUS: &str = "written-partial: baked sample-stroke and Suzanne position/radius/opacity coordinate tables omitted (shapes, counts and assignment tables kept)";

/// `ColorTemplate`: material name plus sRGB line/fill colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorTemplate {
    pub name: &'static str,
    pub line: [f32; 4],
    pub fill: [f32; 4],
}

const fn template(name: &'static str, rgba: [f32; 4]) -> ColorTemplate {
    ColorTemplate { name, line: rgba, fill: rgba }
}

pub const STROKE_MATERIAL_BLACK: ColorTemplate = template("Black", [0.0, 0.0, 0.0, 1.0]);
pub const STROKE_MATERIAL_WHITE: ColorTemplate = template("White", [1.0, 1.0, 1.0, 1.0]);
pub const STROKE_MATERIAL_RED: ColorTemplate = template("Red", [1.0, 0.0, 0.0, 1.0]);
pub const STROKE_MATERIAL_GREEN: ColorTemplate = template("Green", [0.0, 1.0, 0.0, 1.0]);
pub const STROKE_MATERIAL_BLUE: ColorTemplate = template("Blue", [0.0, 0.0, 1.0, 1.0]);
pub const FILL_MATERIAL_GREY: ColorTemplate = template("Grey", [0.5, 0.5, 0.5, 1.0]);

pub const MONKEY_MATERIAL_BLACK: ColorTemplate = template("Black", [0.0, 0.0, 0.0, 1.0]);
pub const MONKEY_MATERIAL_SKIN: ColorTemplate =
    template("Skin", [0.745, 0.502, 0.278, 1.0]);
pub const MONKEY_MATERIAL_SKIN_LIGHT: ColorTemplate =
    template("Skin_light", [0.914, 0.827, 0.635, 1.0]);
pub const MONKEY_MATERIAL_SKIN_SHADOW: ColorTemplate =
    template("Skin_shadow", [0.322, 0.29, 0.224, 0.5]);
pub const MONKEY_MATERIAL_EYES: ColorTemplate =
    template("Eyes", [0.847, 0.723, 0.599, 1.0]);

/// sRGB channel to linear (`srgb_to_linearrgb_v4`, alpha untouched).
pub fn srgb_to_linear_rgba(rgba: [f32; 4]) -> [f32; 4] {
    fn channel(c: f32) -> f32 {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    [channel(rgba[0]), channel(rgba[1]), channel(rgba[2]), rgba[3]]
}

/// Baked-data shapes (tables themselves omitted, see module docs).
pub const STROKE_POINT_COUNT: usize = 175;
pub const STROKE_OFFSETS: &[i32] = &[0, 175];
pub const MONKEY_FILL_POINT_COUNT: usize = 700;
pub const MONKEY_FILL_CURVE_COUNT: usize = 13;
pub const MONKEY_LINE_POINT_COUNT: usize = 516;
pub const MONKEY_LINE_CURVE_COUNT: usize = 15;

/// Suzanne line strokes: all black, strokes 9 and 10 are hidden fill
/// guides belonging to fills 1 and 2.
pub const MONKEY_LINE_HIDE_STROKES: &[bool] = &[
    false, false, false, false, false, false, false, false, false, true, true, false, false,
    false, false,
];
pub const MONKEY_LINE_FILL_IDS: &[i32] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 0, 0, 0, 0];
/// Suzanne fill strokes: hidden guides at 0, 8, 10 with fill ids
/// 1, 2, 3; material roles per fill curve in creation order.
pub const MONKEY_FILL_HIDE_STROKES: &[bool] = &[
    true, false, false, false, false, false, false, false, true, false, true, false, false,
];
pub const MONKEY_FILL_FILL_IDS: &[i32] = &[1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 3, 0, 0];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonkeyMaterial {
    Black,
    Eyes,
    Skin,
    SkinLight,
    SkinShadow,
}
pub const MONKEY_FILL_MATERIALS: &[MonkeyMaterial] = &[
    MonkeyMaterial::Skin,
    MonkeyMaterial::SkinShadow,
    MonkeyMaterial::SkinShadow,
    MonkeyMaterial::SkinLight,
    MonkeyMaterial::SkinLight,
    MonkeyMaterial::SkinLight,
    MonkeyMaterial::SkinLight,
    MonkeyMaterial::SkinLight,
    MonkeyMaterial::Eyes,
    MonkeyMaterial::SkinShadow,
    MonkeyMaterial::Eyes,
    MonkeyMaterial::SkinShadow,
    MonkeyMaterial::SkinShadow,
];

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    EnsureMaterial { name: &'static str, index: usize },
    SetActiveMaterialSlot { slot: usize },
    AddLayer { name: &'static str },
    SetActiveLayer { name: &'static str },
    InsertFrame { layer: &'static str, frame_number: i32 },
    SetDrawingStrokes { layer: &'static str, points: usize, curves: usize },
    TagTopologyChanged { layer: &'static str },
}

/// Stand-in object material slots, ensured by name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaterialSlots {
    pub names: Vec<&'static str>,
    pub line_colors: Vec<[f32; 4]>,
    pub fill_colors: Vec<[f32; 4]>,
    /// `object.actcol` (1-based).
    pub active_slot: usize,
}

impl MaterialSlots {
    /// `add_material_from_template`: ensure by name, then overwrite
    /// line/fill colours with the linearised template colours.
    pub fn add_from_template(&mut self, pct: &ColorTemplate) -> (usize, Action) {
        let index = match self.names.iter().position(|n| *n == pct.name) {
            Some(index) => index,
            None => {
                self.names.push(pct.name);
                self.line_colors.push([0.0; 4]);
                self.fill_colors.push([0.0; 4]);
                self.names.len() - 1
            }
        };
        self.line_colors[index] = srgb_to_linear_rgba(pct.line);
        self.fill_colors[index] = srgb_to_linear_rgba(pct.fill);
        (index, Action::EnsureMaterial { name: pct.name, index })
    }
}

/// Drawing data as built by `create_drawing_data`: poly curves,
/// transformed positions, radius/opacity point attributes, cyclic
/// all false, per-curve material, optional hide-stroke and fill-id.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingData {
    pub positions: Vec<[f32; 3]>,
    pub radii: Vec<f32>,
    pub opacities: Vec<f32>,
    pub offsets: Vec<i32>,
    pub materials: Vec<i32>,
    pub cyclic: Vec<bool>,
    pub hide_strokes: Vec<bool>,
    pub fill_ids: Vec<i32>,
}

impl DrawingData {
    pub fn curves_num(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }
    pub fn points_num(&self) -> usize {
        self.offsets.last().copied().unwrap_or(0).max(0) as usize
    }
}

/// `create_drawing_data`. Returns `None` when the spans disagree with
/// the offsets (upstream would assert / read out of bounds).
pub fn create_drawing_data(
    positions: &[[f32; 3]],
    radii: &[f32],
    opacities: &[f32],
    offsets: &[i32],
    materials: &[i32],
    hide_strokes: &[bool],
    fill_ids: &[i32],
    matrix: &[[f32; 4]; 4],
) -> Option<DrawingData> {
    let points = *offsets.last()? as usize;
    let curves = offsets.len() - 1;
    if positions.len() != points
        || radii.len() != points
        || opacities.len() != points
        || materials.len() != curves
        || (!hide_strokes.is_empty() && hide_strokes.len() != curves)
        || (!fill_ids.is_empty() && fill_ids.len() != curves)
        || offsets.windows(2).any(|w| w[1] < w[0])
    {
        return None;
    }
    let transformed = positions
        .iter()
        .map(|p| {
            [
                matrix[0][0] * p[0] + matrix[1][0] * p[1] + matrix[2][0] * p[2] + matrix[3][0],
                matrix[0][1] * p[0] + matrix[1][1] * p[1] + matrix[2][1] * p[2] + matrix[3][1],
                matrix[0][2] * p[0] + matrix[1][2] * p[1] + matrix[2][2] * p[2] + matrix[3][2],
            ]
        })
        .collect();
    Some(DrawingData {
        positions: transformed,
        radii: radii.to_vec(),
        opacities: opacities.to_vec(),
        offsets: offsets.to_vec(),
        materials: materials.to_vec(),
        cyclic: vec![false; curves],
        hide_strokes: hide_strokes.to_vec(),
        fill_ids: fill_ids.to_vec(),
    })
}

pub const IDENTITY: [[f32; 4]; 4] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// `create_blank`: black material active, one "Layer" layer made
/// active with a frame inserted.
pub fn create_blank(slots: &mut MaterialSlots, frame_number: i32) -> Vec<Action> {
    let (index, ensure) = slots.add_from_template(&STROKE_MATERIAL_BLACK);
    slots.active_slot = index + 1;
    vec![
        ensure,
        Action::SetActiveMaterialSlot { slot: index + 1 },
        Action::AddLayer { name: "Layer" },
        Action::SetActiveLayer { name: "Layer" },
        Action::InsertFrame { layer: "Layer", frame_number },
    ]
}

/// `create_stroke`: six palette materials (black active), "Color" and
/// "Lines" layers with "Lines" active, frames in both, and the
/// 175-point sample stroke drawn into "Lines".
pub fn create_stroke(slots: &mut MaterialSlots, frame_number: i32) -> Vec<Action> {
    let mut actions = Vec::new();
    let (black, ensure) = slots.add_from_template(&STROKE_MATERIAL_BLACK);
    actions.push(ensure);
    for template in [
        &STROKE_MATERIAL_WHITE,
        &STROKE_MATERIAL_RED,
        &STROKE_MATERIAL_GREEN,
        &STROKE_MATERIAL_BLUE,
        &FILL_MATERIAL_GREY,
    ] {
        actions.push(slots.add_from_template(template).1);
    }
    slots.active_slot = black + 1;
    actions.push(Action::SetActiveMaterialSlot { slot: black + 1 });
    actions.push(Action::AddLayer { name: "Color" });
    actions.push(Action::AddLayer { name: "Lines" });
    actions.push(Action::SetActiveLayer { name: "Lines" });
    actions.push(Action::InsertFrame { layer: "Lines", frame_number });
    actions.push(Action::InsertFrame { layer: "Color", frame_number });
    actions.push(Action::SetDrawingStrokes {
        layer: "Lines",
        points: STROKE_POINT_COUNT,
        curves: 1,
    });
    actions.push(Action::TagTopologyChanged { layer: "Lines" });
    actions
}

/// `create_suzanne`: five monkey materials (black active), "Fills"
/// and "Lines" layers with "Lines" active, frames and baked drawings
/// in both, topology tagged on both.
pub fn create_suzanne(slots: &mut MaterialSlots, frame_number: i32) -> Vec<Action> {
    let mut actions = Vec::new();
    let (black, ensure) = slots.add_from_template(&MONKEY_MATERIAL_BLACK);
    actions.push(ensure);
    for template in [
        &MONKEY_MATERIAL_EYES,
        &MONKEY_MATERIAL_SKIN,
        &MONKEY_MATERIAL_SKIN_LIGHT,
        &MONKEY_MATERIAL_SKIN_SHADOW,
    ] {
        actions.push(slots.add_from_template(template).1);
    }
    slots.active_slot = black + 1;
    actions.push(Action::SetActiveMaterialSlot { slot: black + 1 });
    actions.push(Action::AddLayer { name: "Fills" });
    actions.push(Action::AddLayer { name: "Lines" });
    actions.push(Action::SetActiveLayer { name: "Lines" });
    actions.push(Action::InsertFrame { layer: "Lines", frame_number });
    actions.push(Action::InsertFrame { layer: "Fills", frame_number });
    actions.push(Action::SetDrawingStrokes {
        layer: "Lines",
        points: MONKEY_LINE_POINT_COUNT,
        curves: MONKEY_LINE_CURVE_COUNT,
    });
    actions.push(Action::SetDrawingStrokes {
        layer: "Fills",
        points: MONKEY_FILL_POINT_COUNT,
        curves: MONKEY_FILL_CURVE_COUNT,
    });
    actions.push(Action::TagTopologyChanged { layer: "Lines" });
    actions.push(Action::TagTopologyChanged { layer: "Fills" });
    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_and_linearisation() {
        assert_eq!(srgb_to_linear_rgba([0.0, 1.0, 0.5, 0.5])[0], 0.0);
        assert_eq!(srgb_to_linear_rgba([0.0, 1.0, 0.5, 0.5])[1], 1.0);
        let grey = srgb_to_linear_rgba(FILL_MATERIAL_GREY.line)[0];
        assert!((grey - 0.2140).abs() < 0.001);
        assert_eq!(MONKEY_FILL_MATERIALS.len(), MONKEY_FILL_CURVE_COUNT);
        assert_eq!(MONKEY_LINE_HIDE_STROKES.len(), MONKEY_LINE_CURVE_COUNT);
        assert_eq!(MONKEY_FILL_FILL_IDS.iter().filter(|id| **id != 0).count(), 3);
    }

    #[test]
    fn creation_sequences() {
        let mut slots = MaterialSlots::default();
        let actions = create_blank(&mut slots, 1);
        assert_eq!(slots.active_slot, 1);
        assert_eq!(actions.len(), 5);

        let mut slots = MaterialSlots::default();
        create_stroke(&mut slots, 7);
        assert_eq!(
            slots.names,
            vec!["Black", "White", "Red", "Green", "Blue", "Grey"]
        );

        let mut slots = MaterialSlots::default();
        let actions = create_suzanne(&mut slots, 3);
        assert_eq!(slots.names.len(), 5);
        assert!(actions.contains(&Action::SetDrawingStrokes {
            layer: "Fills",
            points: 700,
            curves: 13,
        }));
        // Ensuring an existing material reuses its slot.
        let (index, _) = slots.add_from_template(&MONKEY_MATERIAL_BLACK);
        assert_eq!(index, 0);
        assert_eq!(slots.names.len(), 5);
    }

    #[test]
    fn drawing_data_validation() {
        let positions = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]];
        let data = create_drawing_data(
            &positions,
            &[0.1, 0.2],
            &[1.0, 1.0],
            &[0, 2],
            &[0],
            &[],
            &[],
            &IDENTITY,
        )
        .unwrap();
        assert_eq!(data.curves_num(), 1);
        assert_eq!(data.points_num(), 2);
        assert_eq!(data.cyclic, vec![false]);
        assert!(create_drawing_data(
            &positions,
            &[0.1],
            &[1.0, 1.0],
            &[0, 2],
            &[0],
            &[],
            &[],
            &IDENTITY
        )
        .is_none());
    }
}
