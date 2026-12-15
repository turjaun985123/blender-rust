//! Rust mirror of `source/blender/editors/physics/dynamicpaint_ops.cc`:
//! surface-slot / type / output toggle operators and the bake job plan
//! over stand-in dynamic-paint modifier types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/physics/dynamicpaint_ops.cc";
pub const ORIGINAL_LINES: u32 = 532;
pub const STATUS: &str =
    "written-partial: DNA modifier/canvas/brush, UV surface creation, frame calculation, image output and WM job system replaced by stand-ins";

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub flags: &'static [&'static str],
    pub props: &'static [&'static str],
}
const REG_UNDO: &[&str] = &["OPTYPE_REGISTER", "OPTYPE_UNDO"];
const POLL: &str = "ED_operator_object_active_local_editable";
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Add Surface Slot", idname: "DPAINT_OT_surface_slot_add", description: "Add a new Dynamic Paint surface slot", poll: POLL, flags: REG_UNDO, props: &[] },
    OperatorDef { name: "Remove Surface Slot", idname: "DPAINT_OT_surface_slot_remove", description: "Remove the selected surface slot", poll: POLL, flags: REG_UNDO, props: &[] },
    OperatorDef { name: "Toggle Type Active", idname: "DPAINT_OT_type_toggle", description: "Toggle whether given type is active or not", poll: POLL, flags: REG_UNDO, props: &["type"] },
    OperatorDef { name: "Toggle Output Layer", idname: "DPAINT_OT_output_toggle", description: "Add or remove Dynamic Paint output data layer", poll: POLL, flags: REG_UNDO, props: &["output"] },
    // Bake registers without OPTYPE_UNDO upstream (job operator).
    OperatorDef { name: "Dynamic Paint Bake", idname: "DPAINT_OT_bake", description: "Bake dynamic paint image sequence surface", poll: POLL, flags: &["OPTYPE_REGISTER"], props: &[] },
];

/// `type` enum (`rna_enum_prop_dynamicpaint_type_items`), default Canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DynamicPaintType {
    Canvas,
    Brush,
}
impl DynamicPaintType {
    pub const ITEMS: &[(Self, &'static str, &'static str)] = &[
        (Self::Canvas, "CANVAS", "Canvas"),
        (Self::Brush, "BRUSH", "Brush"),
    ];
}
/// `output` enum: 0 = A, 1 = B.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputToggle {
    A = 0,
    B = 1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceFormat {
    Vertex,
    Image,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceType {
    Paint,
    Weight,
    Displacement,
    Waves,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DynamicPaintSurface {
    pub name: String,
    pub format: SurfaceFormat,
    pub surface_type: SurfaceType,
    pub output_name: String,
    pub output_name2: String,
    pub image_output_path: String,
    pub start_frame: i32,
    pub end_frame: i32,
    pub current_frame: i32,
    /// MOD_DPAINT_OUT1 / OUT2 enable flags.
    pub output1: bool,
    pub output2: bool,
    pub baked: bool,
}
impl Default for DynamicPaintSurface {
    fn default() -> Self {
        Self {
            name: "Surface".into(),
            format: SurfaceFormat::Vertex,
            surface_type: SurfaceType::Paint,
            output_name: "dp_paintmap".into(),
            output_name2: "dp_wetmap".into(),
            image_output_path: String::new(),
            start_frame: 1,
            end_frame: 250,
            current_frame: 0,
            output1: false,
            output2: false,
            baked: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CanvasSettings {
    pub surfaces: Vec<DynamicPaintSurface>,
    pub active_surface: usize,
    pub baking: bool,
    pub error: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BrushSettings {
    pub paint_color: [f32; 3],
    pub wetness: f32,
}
/// Stand-in for the dynamic-paint modifier data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DynamicPaintModifier {
    pub canvas: Option<CanvasSettings>,
    pub brush: Option<BrushSettings>,
    /// Vertex-color / weight layers present on the object (output layers).
    pub layers: Vec<String>,
}

impl DynamicPaintModifier {
    /// `surface_slot_add_exec`: append surface, make it active.
    pub fn surface_slot_add(&mut self) -> bool {
        let Some(canvas) = &mut self.canvas else { return false };
        let mut surface = DynamicPaintSurface::default();
        if !canvas.surfaces.is_empty() {
            surface.name = format!("Surface.{:03}", canvas.surfaces.len());
        }
        canvas.surfaces.push(surface);
        canvas.active_surface = canvas.surfaces.len() - 1;
        true
    }
    /// `surface_slot_remove_exec`: remove active, active index steps back.
    pub fn surface_slot_remove(&mut self) -> bool {
        let Some(canvas) = &mut self.canvas else { return false };
        if canvas.surfaces.is_empty() || canvas.active_surface >= canvas.surfaces.len() {
            return false;
        }
        canvas.surfaces.remove(canvas.active_surface);
        canvas.active_surface = canvas.active_surface.saturating_sub(1);
        true
    }
    /// `type_toggle_exec`: toggling the active type removes it, toggling
    /// the other type creates it (canvas gets a first surface).
    pub fn type_toggle(&mut self, kind: DynamicPaintType) -> bool {
        match kind {
            DynamicPaintType::Canvas if self.canvas.is_some() => {
                self.canvas = None;
            }
            DynamicPaintType::Brush if self.brush.is_some() => {
                self.brush = None;
            }
            DynamicPaintType::Canvas => {
                let mut canvas = CanvasSettings::default();
                canvas.surfaces.push(DynamicPaintSurface::default());
                self.canvas = Some(canvas);
            }
            DynamicPaintType::Brush => {
                self.brush = Some(BrushSettings { paint_color: [0.0; 3], wetness: 1.0 });
            }
        }
        true
    }
    pub fn active_surface(&self) -> Option<&DynamicPaintSurface> {
        self.canvas.as_ref().and_then(|c| c.surfaces.get(c.active_surface))
    }
    /// `output_toggle_exec`: for vertex-format surfaces add/remove the
    /// named output layer; layer name depends on output A/B and type.
    /// Returns the layer name affected, if any.
    pub fn output_toggle(&mut self, output: OutputToggle) -> Option<String> {
        let surface = self.active_surface()?.clone();
        if surface.format != SurfaceFormat::Vertex {
            return None;
        }
        let name = match output {
            OutputToggle::A => surface.output_name.clone(),
            OutputToggle::B => surface.output_name2.clone(),
        };
        if name.is_empty() {
            return None;
        }
        if let Some(pos) = self.layers.iter().position(|l| *l == name) {
            self.layers.remove(pos);
        } else {
            self.layers.push(name.clone());
        }
        Some(name)
    }
    pub fn output_layer_exists(&self, output: OutputToggle) -> bool {
        let Some(surface) = self.active_surface() else { return false };
        let name = match output {
            OutputToggle::A => &surface.output_name,
            OutputToggle::B => &surface.output_name2,
        };
        self.layers.iter().any(|l| l == name)
    }
}

/// Bake job (`DynamicPaintBakeJob` + `dynamicPaint_bakeImageSequence` plan).
#[derive(Clone, Debug, PartialEq)]
pub struct BakeJob {
    pub start_frame: i32,
    pub end_frame: i32,
    pub output_paths: Vec<String>,
}
impl BakeJob {
    pub fn frame_count(&self) -> i32 {
        self.end_frame - self.start_frame + 1
    }
    /// Upstream progress: 0.1 for surface init, then linear to 1.0.
    pub fn progress(&self, frame: i32) -> f32 {
        let frames = self.frame_count().max(1) as f32;
        0.1 + 0.9 * (frame - self.start_frame) as f32 / frames
    }
}

fn join_path(dir: &str, file: &str) -> String {
    if dir.is_empty() || dir.ends_with('/') {
        format!("{dir}{file}")
    } else {
        format!("{dir}/{file}")
    }
}

/// Validate + plan a bake; sets `canvas.baking` and clears the error on
/// success, mirroring `dynamicpaint_bake_exec`.
pub fn bake_plan(modifier: &mut DynamicPaintModifier) -> Result<BakeJob, String> {
    let Some(canvas) = &mut modifier.canvas else {
        return Err("Bake failed: invalid canvas".into());
    };
    let Some(surface) = canvas.surfaces.get(canvas.active_surface).cloned() else {
        return Err("Bake failed: invalid canvas".into());
    };
    if surface.end_frame - surface.start_frame + 1 <= 0 {
        canvas.error = "No frames to bake".into();
        return Err(canvas.error.clone());
    }
    canvas.error.clear();
    canvas.baking = true;
    let mut output_paths = Vec::new();
    if surface.output1 {
        output_paths.push(join_path(&surface.image_output_path, &surface.output_name));
    }
    if surface.output2 && surface.surface_type == SurfaceType::Paint {
        output_paths.push(join_path(&surface.image_output_path, &surface.output_name2));
    }
    Ok(BakeJob { start_frame: surface.start_frame, end_frame: surface.end_frame, output_paths })
}

/// `dpaint_bake_endjob`: clear baking flag, surface data freed, report error.
pub fn bake_endjob(modifier: &mut DynamicPaintModifier) -> Option<String> {
    let canvas = modifier.canvas.as_mut()?;
    canvas.baking = false;
    if let Some(surface) = canvas.surfaces.get_mut(canvas.active_surface) {
        surface.baked = true;
    }
    if canvas.error.is_empty() {
        None
    } else {
        Some(format!("DynamicPaint: Bake failed: {}", canvas.error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn canvas_modifier() -> DynamicPaintModifier {
        let mut m = DynamicPaintModifier::default();
        m.type_toggle(DynamicPaintType::Canvas);
        m
    }
    #[test]
    fn slots_and_type_toggle() {
        let mut m = DynamicPaintModifier::default();
        assert!(!m.surface_slot_add());
        m.type_toggle(DynamicPaintType::Canvas);
        assert!(m.surface_slot_add());
        assert_eq!(m.canvas.as_ref().unwrap().active_surface, 1);
        assert!(m.surface_slot_remove());
        assert_eq!(m.canvas.as_ref().unwrap().active_surface, 0);
        m.type_toggle(DynamicPaintType::Canvas);
        assert!(m.canvas.is_none());
    }
    #[test]
    fn output_toggle_layers() {
        let mut m = canvas_modifier();
        assert_eq!(m.output_toggle(OutputToggle::A).as_deref(), Some("dp_paintmap"));
        assert!(m.output_layer_exists(OutputToggle::A));
        m.output_toggle(OutputToggle::A);
        assert!(!m.output_layer_exists(OutputToggle::A));
    }
    #[test]
    fn bake_plan_progress_and_end() {
        let mut m = canvas_modifier();
        {
            let s = &mut m.canvas.as_mut().unwrap().surfaces[0];
            s.start_frame = 1;
            s.end_frame = 10;
            s.output1 = true;
            s.image_output_path = "/tmp/out".into();
        }
        let job = bake_plan(&mut m).unwrap();
        assert_eq!(job.frame_count(), 10);
        assert_eq!(job.output_paths, ["/tmp/out/dp_paintmap"]);
        assert!((job.progress(1) - 0.1).abs() < 1e-6);
        assert!(m.canvas.as_ref().unwrap().baking);
        assert_eq!(bake_endjob(&mut m), None);
        assert!(!m.canvas.as_ref().unwrap().baking);
    }
}
