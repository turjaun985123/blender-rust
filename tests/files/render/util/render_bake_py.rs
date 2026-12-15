//! Rust transcription of upstream `tests/files/render/util/render_bake.py`:
//! bake the scene (vertex-colors pass first when targeted there, multires
//! via its own operator) and save `bake_result` as `0001.png`.

pub const ORIGINAL_PATH: &str = "tests/files/render/util/render_bake.py";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";

/// One material node: only `show_texture` / `select` matter here.
#[derive(Clone, Copy, Debug, Default)]
pub struct Node {
    pub show_texture: bool,
    pub select: bool,
}

/// Stand-in for the `bpy`/scene surface `bake` drives.
pub trait BakeContext {
    /// `scene.render.bake.target` (`VERTEX_COLORS` / `IMAGE_TEXTURES`).
    fn bake_target(&self) -> &str;
    fn set_bake_target(&mut self, target: &str);
    /// `scene.cycles.bake_type`.
    fn cycles_bake_type(&self) -> &str;
    fn set_cycles_bake_type(&mut self, bake_type: &str);
    fn bake_use_multires(&self) -> bool;
    fn render_filepath(&self) -> &str;
    /// All material node trees (materials without one are skipped).
    fn material_nodes(&mut self) -> Vec<&mut Vec<Node>>;
    /// `bpy.ops.object.bake(type=...)`.
    fn bake_op(&mut self, bake_type: &str);
    /// `bpy.ops.object.bake_image()` (multires).
    fn bake_image_op(&mut self);
    /// `bpy.data.images["bake_result"].save_render(path, scene=scene)`.
    fn save_bake_result(&mut self, filepath: &str);
}

/// `bake(context)`.
pub fn bake<C: BakeContext>(context: &mut C) {
    // Make sure active texture node is selected as well (new in 5.0):
    // select exactly the nodes showing a texture.
    for nodes in context.material_nodes() {
        for node in nodes.iter_mut() {
            node.select = node.show_texture;
        }
    }

    if context.bake_target() == "VERTEX_COLORS" {
        // Bake to the vertex group first, then bake to an image. Assumes a
        // color attribute node with the baked attribute feeds the material
        // output, limiting vertex-group passes to specific data passes.
        let bake_type = context.cycles_bake_type().to_string();
        context.bake_op(&bake_type);
        context.set_bake_target("IMAGE_TEXTURES");
        context.set_cycles_bake_type("COMBINED");
    }

    if context.bake_use_multires() {
        // Multires baking calls a different function to bake images.
        context.bake_image_op();
    } else {
        let bake_type = context.cycles_bake_type().to_string();
        context.bake_op(&bake_type);
    }
    // Corresponding to how the regular rendering pipeline saves images.
    let filepath = format!("{}0001.png", context.render_filepath());
    context.save_bake_result(&filepath);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake {
        target: String,
        bake_type: String,
        multires: bool,
        materials: Vec<Vec<Node>>,
        calls: Vec<String>,
    }
    impl Fake {
        fn new(target: &str, multires: bool) -> Self {
            Fake {
                target: target.into(),
                bake_type: "DIFFUSE".into(),
                multires,
                materials: vec![vec![
                    Node { show_texture: true, select: false },
                    Node { show_texture: false, select: true },
                ]],
                calls: Vec::new(),
            }
        }
    }
    impl BakeContext for Fake {
        fn bake_target(&self) -> &str {
            &self.target
        }
        fn set_bake_target(&mut self, target: &str) {
            self.target = target.into();
        }
        fn cycles_bake_type(&self) -> &str {
            &self.bake_type
        }
        fn set_cycles_bake_type(&mut self, bake_type: &str) {
            self.bake_type = bake_type.into();
        }
        fn bake_use_multires(&self) -> bool {
            self.multires
        }
        fn render_filepath(&self) -> &str {
            "/out/render"
        }
        fn material_nodes(&mut self) -> Vec<&mut Vec<Node>> {
            self.materials.iter_mut().collect()
        }
        fn bake_op(&mut self, bake_type: &str) {
            self.calls.push(format!("bake {bake_type}"));
        }
        fn bake_image_op(&mut self) {
            self.calls.push("bake_image".into());
        }
        fn save_bake_result(&mut self, filepath: &str) {
            self.calls.push(format!("save {filepath}"));
        }
    }

    #[test]
    fn image_textures_single_bake() {
        let mut ctx = Fake::new("IMAGE_TEXTURES", false);
        bake(&mut ctx);
        assert_eq!(ctx.calls, vec!["bake DIFFUSE", "save /out/render0001.png"]);
        assert!(ctx.materials[0][0].select);
        assert!(!ctx.materials[0][1].select);
    }

    #[test]
    fn vertex_colors_bakes_twice_combined_second() {
        let mut ctx = Fake::new("VERTEX_COLORS", false);
        bake(&mut ctx);
        assert_eq!(
            ctx.calls,
            vec!["bake DIFFUSE", "bake COMBINED", "save /out/render0001.png"]
        );
        assert_eq!(ctx.target, "IMAGE_TEXTURES");
    }

    #[test]
    fn multires_uses_bake_image() {
        let mut ctx = Fake::new("IMAGE_TEXTURES", true);
        bake(&mut ctx);
        assert_eq!(ctx.calls, vec!["bake_image", "save /out/render0001.png"]);
    }
}
