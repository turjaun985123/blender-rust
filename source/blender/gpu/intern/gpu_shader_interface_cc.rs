//! Sorting shader inputs, applying image formats from descriptors and debug-printing an interface.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader_interface.cc";
pub const ORIGINAL_LINES: u32 = 152;
pub const STATUS: &str = "written";


#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum InputKind { Attribute, UniformBuffer, Uniform, StorageBuffer, Texture, Image, Constant }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShaderInput {
    pub kind: InputKind, pub name: String, pub binding: i32,
    pub location: i32, pub image_format: String,
}
impl ShaderInput {
    pub fn new(kind: InputKind, name: &str, binding: i32) -> Self {
        Self { kind, name: name.into(), binding, location: -1, image_format: String::new() }
    }
}
/// Sort one input list by binding, then name, so lookups are stable.
pub fn sort_input_list(inputs: &mut [ShaderInput]) {
    inputs.sort_by(|a, b| a.binding.cmp(&b.binding).then_with(|| a.name.cmp(&b.name)));
}
#[derive(Clone, Debug, Default)]
pub struct ShaderInterface {
    pub name: String,
    pub attributes: Vec<ShaderInput>,
    pub uniform_buffers: Vec<ShaderInput>,
    pub uniforms: Vec<ShaderInput>,
    pub storage_buffers: Vec<ShaderInput>,
    pub textures: Vec<ShaderInput>,
    pub images: Vec<ShaderInput>,
    pub constants: Vec<ShaderInput>,
}
impl ShaderInterface {
    pub fn sort_inputs(&mut self) {
        sort_input_list(&mut self.attributes);
        sort_input_list(&mut self.uniform_buffers);
        sort_input_list(&mut self.uniforms);
        sort_input_list(&mut self.storage_buffers);
        sort_input_list(&mut self.textures);
        sort_input_list(&mut self.images);
        sort_input_list(&mut self.constants);
    }
    pub fn total_inputs(&self) -> usize {
        self.attributes.len() + self.uniform_buffers.len() + self.uniforms.len()
            + self.storage_buffers.len() + self.textures.len()
            + self.images.len() + self.constants.len()
    }
    /// Copy declared image formats from descriptor pairs (name, format)
    /// onto matching image inputs; returns how many were applied.
    pub fn set_image_formats_from_info(&mut self, declared: &[(&str, &str)]) -> usize {
        let mut applied = 0;
        for input in &mut self.images {
            if let Some((_, format)) = declared.iter().find(|(n, _)| *n == input.name) {
                input.image_format = (*format).to_string();
                applied += 1;
            }
        }
        applied
    }
    pub fn debug_print(&self) -> String {
        let mut out = format!("ShaderInterface {}\n", self.name);
        let groups: [(&str, &[ShaderInput]); 7] = [
            ("attributes", &self.attributes),
            ("uniform buffers", &self.uniform_buffers),
            ("uniforms", &self.uniforms),
            ("storage buffers", &self.storage_buffers),
            ("textures", &self.textures),
            ("images", &self.images),
            ("constants", &self.constants),
        ];
        for (label, inputs) in groups {
            out.push_str(&format!("  {label}: {}\n", inputs.len()));
            for input in inputs {
                out.push_str(&format!("    [{}] {} binding={} location={}",
                    input.binding, input.name, input.binding, input.location));
                if !input.image_format.is_empty() {
                    out.push_str(&format!(" format={}", input.image_format));
                }
                out.push('\n');
            }
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sort_and_formats() {
        let mut iface = ShaderInterface { name: "demo".into(), ..Default::default() };
        iface.uniforms.push(ShaderInput::new(InputKind::Uniform, "b", 2));
        iface.uniforms.push(ShaderInput::new(InputKind::Uniform, "a", 1));
        iface.images.push(ShaderInput::new(InputKind::Image, "img", 0));
        iface.sort_inputs();
        assert_eq!(iface.uniforms[0].name, "a");
        assert_eq!(iface.set_image_formats_from_info(&[("img", "rgba8")]), 1);
        assert!(iface.debug_print().contains("format=rgba8"));
        assert_eq!(iface.total_inputs(), 3);
    }
}

