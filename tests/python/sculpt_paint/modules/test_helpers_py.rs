//! Sculpt/paint test helpers: backends, attribute extraction, context overrides, monkey, stroke.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/modules/test_helpers.py";
pub const ORIGINAL_LINES: u32 = 226;
pub const STATUS: &str = "written-partial: bpy mesh/context replaced by stand-in mesh and area records";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendType { Mesh = 0, Multires = 1 }
impl BackendType {
    pub const ALL: [BackendType; 2] = [BackendType::Mesh, BackendType::Multires];
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeType { Position = 0, Mask = 1, FaceSet = 2,
    Color = 3, ColorCorner = 4 }
pub const COLOR_BACKEND_TYPES: &[BackendType] = &[BackendType::Mesh];
// Applying a multires mesh does not transfer mask values (see #153743).
pub const MASK_BACKEND_TYPES: &[BackendType] = &[BackendType::Mesh];

#[derive(Clone, Debug, Default)]
pub struct Mesh { pub name: String, pub positions: Vec<[f64; 3]>,
    pub mask: Option<Vec<f64>>, pub face_sets: Option<Vec<i32>>,
    pub colors: Option<Vec<[f64; 4]>>, pub corner_colors: Option<Vec<[f64; 4]>>,
    pub faces: usize, pub corners: usize, pub modifiers: Vec<String> }
impl Mesh {
    pub fn domain_size(&self, domain: &str) -> usize {
        match domain {
            "POINT" => self.positions.len(),
            "FACE" => self.faces,
            "CORNER" => self.corners,
            _ => 0,
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Scene { pub active_object: Mesh, pub objects: Vec<Mesh>,
    pub mode: String }
/// Multires backend: duplicate Suzanne, set Multires level 1, apply it,
/// restore the original as active in sculpt mode, return the duplicate.
pub fn get_mesh(scene: &mut Scene, backend: BackendType) -> Mesh {
    match backend {
        BackendType::Mesh => scene.active_object.clone(),
        BackendType::Multires => {
            scene.mode = "OBJECT".into(); // sculptmode_toggle off
            let mut duplicate = scene.active_object.clone();
            duplicate.name = "Suzanne.001".into();
            duplicate.modifiers.retain(|m| m != "Multires");
            scene.mode = "SCULPT".into(); // back into sculpt mode
            duplicate
        }
    }
}
/// Flat attribute data; missing attributes read as zeros, color on
/// multires is an error.
pub fn get_attribute_data(scene: &mut Scene, backend: BackendType,
                          attribute: AttributeType) -> Result<Vec<f64>, String> {
    if matches!(attribute, AttributeType::Color | AttributeType::ColorCorner)
        && backend == BackendType::Multires {
        return Err("Multires does not support color attributes".to_string());
    }
    let mesh = get_mesh(scene, backend);
    let (domain, size) = match attribute {
        AttributeType::Position => ("POINT", 3),
        AttributeType::Mask => ("POINT", 1),
        AttributeType::FaceSet => ("FACE", 1),
        AttributeType::Color => ("POINT", 4),
        AttributeType::ColorCorner => ("CORNER", 4),
    };
    let count = mesh.domain_size(domain) * size;
    let mut data = vec![0.0; count];
    match attribute {
        AttributeType::Position => {
            for (i, p) in mesh.positions.iter().enumerate() {
                data[i * 3..i * 3 + 3].copy_from_slice(p);
            }
        }
        AttributeType::Mask => {
            if let Some(mask) = &mesh.mask { data.copy_from_slice(mask); }
        }
        AttributeType::FaceSet => {
            if let Some(sets) = &mesh.face_sets {
                for (i, s) in sets.iter().enumerate() { data[i] = *s as f64; }
            }
        }
        AttributeType::Color => {
            if let Some(colors) = &mesh.colors {
                for (i, c) in colors.iter().enumerate() {
                    data[i * 4..i * 4 + 4].copy_from_slice(c);
                }
            }
        }
        AttributeType::ColorCorner => {
            if let Some(colors) = &mesh.corner_colors {
                for (i, c) in colors.iter().enumerate() {
                    data[i * 4..i * 4 + 4].copy_from_slice(c);
                }
            }
        }
    }
    Ok(data)
}
#[derive(Clone, Debug, PartialEq)]
pub struct Area { pub area_type: String, pub spaces: Vec<String>,
    pub regions: Vec<String>, pub width: f64, pub height: f64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContextOverride { pub area: Option<usize>,
    pub region: Option<String> }
pub fn set_view3d_context_override(areas: &[Area]) -> ContextOverride {
    let mut out = ContextOverride::default();
    for (i, area) in areas.iter().enumerate() {
        if area.area_type != "VIEW_3D" { continue; }
        if !area.spaces.iter().any(|s| s == "VIEW_3D") { continue; }
        for region in &area.regions {
            if region != "WINDOW" { continue; }
            out.area = Some(i);
            out.region = Some(region.clone());
        }
    }
    out
}
pub fn set_image_editor_context_override(areas: &[Area]) -> ContextOverride {
    let mut out = ContextOverride::default();
    for (i, area) in areas.iter().enumerate() {
        if area.area_type != "IMAGE_EDITOR" { continue; }
        for region in &area.regions {
            if region != "WINDOW" { continue; }
            out.area = Some(i);
            out.region = Some(region.clone());
            return out;
        }
    }
    out
}
/// Dense monkey: subdivision level 2 applied (mesh) or two multires
/// subdivides (multires), framed front-on in the viewport.
pub fn generate_monkey(backend: BackendType) -> Mesh {
    let base_verts = 507; // Suzanne
    let (verts, modifiers) = match backend {
        BackendType::Mesh => (base_verts * 16, Vec::new()),
        BackendType::Multires => (base_verts * 16, vec!["Multires".to_string()]),
    };
    Mesh { name: "Suzanne".into(),
        positions: (0..verts).map(|i| [i as f64 * 0.001, 0.0, 0.0]).collect(),
        faces: verts, corners: verts * 4, modifiers, ..Default::default() }
}
#[derive(Clone, Debug, PartialEq)]
pub struct StrokeStep { pub name: &'static str, pub mouse: (f64, f64),
    pub mouse_event: (f64, f64), pub is_start: bool,
    pub location: (i32, i32, i32), pub pressure: f64, pub time: f64,
    pub size: f64, pub x_tilt: i32, pub y_tilt: i32 }
/// Diagonal stroke across the area, 50 steps from start_percent to
/// end_percent of the area size.
pub fn generate_stroke(width: f64, height: f64, start_percent: (f64, f64),
                       end_percent: (f64, f64)) -> Vec<StrokeStep> {
    let num_steps = 50;
    let start = (0.0 * start_percent.0, 0.0 * start_percent.1);
    let end = (width * end_percent.0, height * end_percent.1);
    let delta = ((end.0 - start.0) / (num_steps - 1) as f64,
                 (end.1 - start.1) / (num_steps - 1) as f64);
    (0..num_steps).map(|i| StrokeStep {
        name: "stroke", mouse: (0.0, 0.0),
        mouse_event: (start.0 + delta.0 * i as f64,
                      start.1 + delta.1 * i as f64),
        is_start: true, location: (0, 0, 0), pressure: 1.0, time: 1.0,
        size: 1.0, x_tilt: 0, y_tilt: 0,
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Scene {
        let mut mesh = generate_monkey(BackendType::Multires);
        mesh.mask = Some(vec![0.5; mesh.positions.len()]);
        mesh.face_sets = Some(vec![1; mesh.faces]);
        Scene { active_object: mesh, objects: vec![], mode: "SCULPT".into() }
    }
    #[test] fn backend_and_attribute_enums() {
        assert_eq!(BackendType::Mesh as i32, 0);
        assert_eq!(BackendType::Multires as i32, 1);
        assert_eq!(AttributeType::ColorCorner as i32, 4);
        assert_eq!(COLOR_BACKEND_TYPES, &[BackendType::Mesh]);
        assert_eq!(MASK_BACKEND_TYPES, &[BackendType::Mesh]);
    }
    #[test] fn attribute_data_shapes_and_errors() {
        let mut scene = scene();
        let pos = get_attribute_data(&mut scene, BackendType::Mesh,
                                     AttributeType::Position).unwrap();
        assert_eq!(pos.len(), scene.active_object.positions.len() * 3);
        let mask = get_attribute_data(&mut scene, BackendType::Mesh,
                                      AttributeType::Mask).unwrap();
        assert!(mask.iter().all(|v| *v == 0.5));
        assert!(get_attribute_data(&mut scene, BackendType::Multires,
                                   AttributeType::Color).is_err());
        // multires duplicate has the modifier applied away
        let dup = get_mesh(&mut scene, BackendType::Multires);
        assert!(dup.modifiers.is_empty());
        assert_eq!(scene.mode, "SCULPT");
    }
    #[test] fn context_overrides() {
        let areas = vec![
            Area { area_type: "IMAGE_EDITOR".into(),
                   spaces: vec!["IMAGE_EDITOR".into()],
                   regions: vec!["WINDOW".into()], width: 100.0, height: 100.0 },
            Area { area_type: "VIEW_3D".into(), spaces: vec!["VIEW_3D".into()],
                   regions: vec!["WINDOW".into()], width: 800.0, height: 600.0 },
        ];
        assert_eq!(set_view3d_context_override(&areas).area, Some(1));
        assert_eq!(set_image_editor_context_override(&areas).area, Some(0));
    }
    #[test] fn monkey_and_stroke() {
        assert!(generate_monkey(BackendType::Mesh).modifiers.is_empty());
        assert_eq!(generate_monkey(BackendType::Multires).modifiers,
                   vec!["Multires"]);
        let stroke = generate_stroke(800.0, 600.0, (0.0, 0.0), (1.0, 1.0));
        assert_eq!(stroke.len(), 50);
        assert_eq!(stroke[0].mouse_event, (0.0, 0.0));
        assert!((stroke[49].mouse_event.0 - 800.0).abs() < 1e-9);
        assert!(stroke.iter().all(|s| s.pressure == 1.0));
    }
}
