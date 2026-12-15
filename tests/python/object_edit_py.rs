//! Auto-smooth shading: repeated application keeps one modifier; flat/smooth remove it.
pub const ORIGINAL_PATH: &str = "tests/python/object_edit.py";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written-partial: bpy scene replaced by stand-in object/modifier list";
#[derive(Clone, Debug, Default)]
pub struct Scene { pub mode: String, pub meshes: Vec<String>,
    pub objects: Vec<MeshObject> }
#[derive(Clone, Debug, Default)]
pub struct MeshObject { pub name: String, pub modifiers: Vec<String>,
    pub smooth: bool }
impl Scene {
    pub fn set_up(&mut self) {
        if self.mode != "OBJECT" { self.mode = "OBJECT".into(); }
        self.meshes.clear();
        self.objects.clear();
    }
    pub fn primitive_cube_add(&mut self) {
        self.meshes.push("Cube".into());
        self.objects.push(MeshObject { name: "Cube".into(), ..Default::default() });
    }
    /// shade_auto_smooth is idempotent: one auto-smooth modifier at most.
    pub fn shade_auto_smooth(&mut self, use_auto_smooth: bool) {
        let ob = self.objects.last_mut().expect("active object");
        ob.smooth = true;
        if use_auto_smooth && !ob.modifiers.iter().any(|m| m == "AUTO_SMOOTH") {
            ob.modifiers.push("AUTO_SMOOTH".into());
        }
        if !use_auto_smooth {
            ob.modifiers.retain(|m| m != "AUTO_SMOOTH");
        }
    }
    pub fn shade_flat(&mut self) {
        let ob = self.objects.last_mut().expect("active object");
        ob.smooth = false;
        ob.modifiers.retain(|m| m != "AUTO_SMOOTH");
    }
    pub fn shade_smooth(&mut self) {
        let ob = self.objects.last_mut().expect("active object");
        ob.smooth = true;
        ob.modifiers.retain(|m| m != "AUTO_SMOOTH");
    }
    pub fn active_modifiers(&self) -> usize {
        self.objects.last().map(|o| o.modifiers.len()).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_auto_smooth_detection() {
        let mut scene = Scene { mode: "EDIT".into(), ..Default::default() };
        scene.set_up();
        assert_eq!(scene.mode, "OBJECT");
        scene.primitive_cube_add();
        for _ in 0..4 { scene.shade_auto_smooth(true); }
        assert_eq!(scene.active_modifiers(), 1);
        scene.shade_flat();
        assert_eq!(scene.active_modifiers(), 0);
        scene.shade_auto_smooth(true);
        scene.shade_smooth();
        assert_eq!(scene.active_modifiers(), 0);
    }
}
