//! Rust mirror of `source/blender/gpu/opengl/gl_shader_interface.cc`.
//! Both constructors (program introspection and create-info) over
//! stand-in reflection data; binding assignment and masks are upstream's.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_shader_interface.cc";
pub const ORIGINAL_LINES: u32 = 580;
pub const STATUS: &str =
    "written-partial: real GL program reflection calls replaced by recorded actions over supplied reflection data";

pub type GlEnum = u32;
pub type GlUint = u32;
pub const GL_CURRENT_PROGRAM: GlEnum = 0x8B8D;
pub const GL_UNIFORM_TYPE: GlEnum = 0x8A37;
pub const GL_BUFFER_BINDING: GlEnum = 0x9302;
pub const GL_SHADER_STORAGE_BLOCK: GlEnum = 0x92E6;

/// Sampler uniform types that receive a texture-unit binding.
pub const SAMPLER_TYPES: &[GlEnum] = &[
    0x8B5D, 0x8B5E, 0x8B5F, 0x8B60, 0x900C, // 1D 2D 3D CUBE CUBE_MAP_ARRAY_ARB
    0x8B61, 0x8B62, 0x8DC0, 0x8DC1, 0x8DC3, 0x8DC4, 0x9108, 0x9109, 0x8DC5, 0x8DC2,
    0x8DC9, 0x8DCA, 0x8DCB, 0x8DCC, 0x8DCE, 0x8DCF, 0x910A, 0x910B, 0x8DD0, // INT_
    0x8DD1, 0x8DD2, 0x8DD3, 0x8DD4, 0x8DD6, 0x8DD7, 0x910C, 0x910D, 0x8DD8, // UINT_
];
/// Image uniform types that receive an image-unit binding.
pub const IMAGE_TYPES: &[GlEnum] = &[
    0x904C, 0x904D, 0x904E, 0x9050, 0x9051, 0x9052, 0x9053, 0x9054,
    0x9058, 0x9059, 0x905A, 0x905C, 0x905D, 0x905E, 0x905F, 0x9060,
    0x9064, 0x9065, 0x9066, 0x9068, 0x9069, 0x906A, 0x906B, 0x906C,
];
pub fn is_sampler_type(t: GlEnum) -> bool { SAMPLER_TYPES.contains(&t) }
pub fn is_image_type(t: GlEnum) -> bool { IMAGE_TYPES.contains(&t) }

/// Shader value types (`shader::Type` stand-in, declaration order).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ShaderType {
    #[default] Float, Float2, Float3, Float4, Float3x3, Float4x4,
    Uint, Uint2, Uint3, Uint4, Int, Int2, Int3, Int4, Bool,
}
/// `gpu_type_from_gl_type`; unsupported matrices assert + float.
pub fn gpu_type_from_gl_type(gl_type: GlEnum) -> ShaderType {
    match gl_type {
        0x1406 => ShaderType::Float,       // FLOAT
        0x8B50 => ShaderType::Float2,      // FLOAT_VEC2
        0x8B51 => ShaderType::Float3,
        0x8B52 => ShaderType::Float4,
        0x8B5B => ShaderType::Float3x3,    // FLOAT_MAT3
        0x8B5C => ShaderType::Float4x4,    // FLOAT_MAT4
        0x1405 => ShaderType::Uint,        // UNSIGNED_INT
        0x8DC6 => ShaderType::Uint2,
        0x8DC7 => ShaderType::Uint3,
        0x8DC8 => ShaderType::Uint4,
        0x1404 => ShaderType::Int,
        0x8B53 => ShaderType::Int2,
        0x8B54 => ShaderType::Int3,
        0x8B55 => ShaderType::Int4,
        0x8B56 => ShaderType::Bool,
        // FLOAT_MAT2 / MAT2x3 / MAT2x4 / MAT3x2 / MAT3x4 / MAT4x2 / MAT4x3
        0x8B5A | 0x8B65 | 0x8B66 | 0x8B67 | 0x8B68 | 0x8B69 | 0x8B6A => {
            debug_assert!(false, "unsupported attribute matrix type");
            ShaderType::Float
        }
        _ => { debug_assert!(false); ShaderType::Float }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShaderInput { pub name: String, pub location: i32, pub binding: i32 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GlAction {
    UseProgram { program: GlUint },
    UniformBlockBinding { program: GlUint, block_index: u32, binding: u32 },
    Uniform1i { location: i32, value: i32 },
    VaoCacheRemove { cache_id: u64 },
}

/// Reflection data a driver would report for one program.
#[derive(Clone, Debug, Default)]
pub struct ProgramReflection {
    pub attrs: Vec<(String, GlEnum, i32)>,          // name, type, location
    pub uniform_blocks: Vec<(String, Vec<u32>)>,    // name, member uniform indices
    pub uniforms: Vec<(String, GlEnum, i32)>,       // name, type, location
    pub ssbos: Vec<(String, i32)>,                  // name, binding
    pub builtin_uniform_locations: Vec<i32>,
    pub builtin_block_names: Vec<String>,
    /// Reported max name lengths (0 triggers the 256 workaround).
    pub max_name_lens: [i32; 4],
}
/// Create-info data for the second constructor.
#[derive(Clone, Debug, Default)]
pub struct CreateInfoStandIn {
    pub vertex_inputs: Vec<(String, i32, ShaderType)>, // name, index, type
    pub push_constants: Vec<(String, i32)>,            // name, GL location
    pub specialization_constants: Vec<String>,
    pub resources: Vec<ResourceStandIn>,
    pub geometry_resources: Vec<ResourceStandIn>,
    pub builtin_uniform_names: Vec<String>,
    pub builtin_block_names: Vec<String>,
    pub shader_builtins: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindType { UniformBuffer, StorageBuffer, Sampler, Image, AccelerationStructure }
#[derive(Clone, Debug)]
pub struct ResourceStandIn { pub bind_type: BindType, pub name: String, pub slot: i32 }

/// `GLShaderInterface`.
#[derive(Clone, Debug, Default)]
pub struct GlShaderInterface {
    pub attrs: Vec<ShaderInput>,
    pub ubos: Vec<ShaderInput>,
    pub uniforms: Vec<ShaderInput>,
    pub ssbos: Vec<ShaderInput>,
    pub constants: Vec<ShaderInput>,
    pub enabled_attr_mask: u16,
    pub enabled_ubo_mask: u16,
    pub enabled_tex_mask: u64,
    pub enabled_ima_mask: u64,
    pub enabled_ssbo_mask: u64,
    pub ssbo_attr_mask: u32,
    pub attr_types: [u8; 16],
    pub builtins: Vec<i32>,
    pub builtin_blocks: Vec<i32>,
    pub shader_builtins: u64,
    pub refs: Vec<Option<u64>>,
    pub actions: Vec<GlAction>,
    /// Effective name-buffer size after the driver-bug workaround.
    pub name_buffer_len: usize,
}
impl GlShaderInterface {
    fn sort_inputs(&mut self) {
        // Upstream sorts each input class by name for binary search.
        for list in [&mut self.attrs, &mut self.ubos, &mut self.uniforms,
                     &mut self.ssbos, &mut self.constants] {
            list.sort_by(|a, b| a.name.cmp(&b.name));
        }
    }
    pub fn attr_get(&self, name: &str) -> Option<&ShaderInput> {
        self.attrs.iter().find(|a| a.name == name)
    }
    pub fn ubo_get(&self, name: &str) -> Option<&ShaderInput> {
        self.ubos.iter().find(|a| a.name == name)
    }
    pub fn uniform_get(&self, name: &str) -> Option<&ShaderInput> {
        self.uniforms.iter().find(|a| a.name == name)
    }

    /// Constructor from program reflection. Consecutive bindings are
    /// assigned to blocks/samplers/images (Vulkan-mimicking); SSBO
    /// bindings are queried. UBO member uniforms are excluded.
    pub fn from_program(program: GlUint, last_program: GlUint,
                        refl: &ProgramReflection) -> Self {
        let mut iface = Self::default();
        iface.actions.push(GlAction::UseProgram { program }); // for glUniform
        debug_assert!(refl.uniform_blocks.len() <= 16, "enabled_ubo_mask_ is u16");
        // Intel HD 4600 driver bug: max name length reported as 0.
        let counts = [refl.attrs.len(), refl.uniform_blocks.len(),
                      refl.uniforms.len(), refl.ssbos.len()];
        let mut max_lens = refl.max_name_lens;
        for i in 0..4 {
            if counts[i] > 0 && max_lens[i] == 0 { max_lens[i] = 256; }
        }
        let ubo_member_count: usize =
            refl.uniform_blocks.iter().map(|(_, m)| m.len()).sum();
        let uniform_len = refl.uniforms.len() - ubo_member_count;
        iface.name_buffer_len = counts[0] * max_lens[0] as usize
            + counts[1] * max_lens[1] as usize
            + uniform_len * max_lens[2] as usize
            + counts[3] * max_lens[3] as usize;
        let in_block: Vec<bool> = {
            let mut v = vec![false; refl.uniforms.len()];
            for (_, members) in &refl.uniform_blocks {
                for &m in members { if let Some(slot) = v.get_mut(m as usize) { *slot = true; } }
            }
            v
        };

        for (name, ty, location) in &refl.attrs {
            if *location == -1 { continue; } // gl_VertexID etc.
            iface.enabled_attr_mask |= 1 << location;
            iface.attr_types[*location as usize] = gpu_type_from_gl_type(*ty) as u8;
            iface.attrs.push(ShaderInput { name: name.clone(),
                                           location: *location, binding: *location });
        }
        for (i, (name, _)) in refl.uniform_blocks.iter().enumerate() {
            // block_binding: consecutive index.
            iface.actions.push(GlAction::UniformBlockBinding {
                program, block_index: i as u32, binding: i as u32 });
            iface.enabled_ubo_mask |= 1 << i;
            iface.ubos.push(ShaderInput { name: name.clone(),
                                          location: i as i32, binding: i as i32 });
        }
        let (mut sampler, mut image) = (0i32, 0i32);
        for (i, (name, ty, location)) in refl.uniforms.iter().enumerate() {
            if in_block[i] { continue; }
            let mut binding = -1;
            if is_sampler_type(*ty) {
                binding = sampler;
                iface.actions.push(GlAction::Uniform1i { location: *location, value: binding });
                sampler += 1;
                iface.enabled_tex_mask |= 1u64 << binding;
            } else if is_image_type(*ty) {
                binding = image;
                iface.actions.push(GlAction::Uniform1i { location: *location, value: binding });
                image += 1;
                iface.enabled_ima_mask |= 1u64 << binding;
            }
            iface.uniforms.push(ShaderInput { name: name.clone(),
                                              location: *location, binding });
        }
        for (name, binding) in &refl.ssbos {
            if *binding != -1 { iface.enabled_ssbo_mask |= 1u64 << binding; }
            iface.ssbos.push(ShaderInput { name: name.clone(),
                                           location: *binding, binding: *binding });
        }
        iface.builtins = refl.builtin_uniform_locations.clone();
        iface.sort_inputs();
        iface.builtin_blocks = refl.builtin_block_names.iter()
            .map(|n| iface.ubo_get(n).map_or(-1, |b| b.binding)).collect();
        iface.actions.push(GlAction::UseProgram { program: last_program });
        iface
    }

    /// Constructor from create-info: slots come from the info, push
    /// constant locations are queried, builtins resolved after sorting.
    pub fn from_create_info(program: GlUint, last_program: GlUint,
                            info: &CreateInfoStandIn) -> Self {
        let mut iface = Self::default();
        iface.shader_builtins = info.shader_builtins;
        let ubo_len = info.resources.iter()
            .filter(|r| r.bind_type == BindType::UniformBuffer).count();
        debug_assert!(ubo_len <= 16, "enabled_ubo_mask_ is u16");
        iface.actions.push(GlAction::UseProgram { program });

        for (name, index, ty) in &info.vertex_inputs {
            iface.enabled_attr_mask |= 1 << index;
            iface.attr_types[*index as usize] = *ty as u8;
            iface.attrs.push(ShaderInput { name: name.clone(),
                                           location: *index, binding: *index });
        }
        for res in &info.resources {
            if res.bind_type == BindType::UniformBuffer {
                iface.enabled_ubo_mask |= 1 << res.slot;
                iface.ubos.push(ShaderInput { name: res.name.clone(),
                                              location: res.slot, binding: res.slot });
            }
        }
        for res in &info.resources {
            match res.bind_type {
                BindType::Sampler => {
                    iface.enabled_tex_mask |= 1u64 << res.slot;
                    iface.uniforms.push(ShaderInput { name: res.name.clone(),
                        location: -1, binding: res.slot });
                }
                BindType::Image => {
                    iface.enabled_ima_mask |= 1u64 << res.slot;
                    iface.uniforms.push(ShaderInput { name: res.name.clone(),
                        location: -1, binding: res.slot });
                }
                BindType::AccelerationStructure =>
                    debug_assert!(false, "acceleration structure on GL"),
                _ => {}
            }
        }
        for (name, location) in &info.push_constants {
            iface.uniforms.push(ShaderInput { name: name.clone(),
                                              location: *location, binding: -1 });
        }
        for res in &info.resources {
            if res.bind_type == BindType::StorageBuffer {
                iface.enabled_ssbo_mask |= 1 << res.slot;
                iface.ssbos.push(ShaderInput { name: res.name.clone(),
                                               location: res.slot, binding: res.slot });
            }
        }
        for res in &info.geometry_resources {
            debug_assert_eq!(res.bind_type, BindType::StorageBuffer,
                "only storage buffers at geometry frequency");
            iface.ssbo_attr_mask |= 1 << res.slot;
        }
        for (i, name) in info.specialization_constants.iter().enumerate() {
            iface.constants.push(ShaderInput { name: name.clone(),
                                               location: i as i32, binding: -1 });
        }
        iface.sort_inputs();
        iface.builtins = info.builtin_uniform_names.iter()
            .map(|n| iface.uniform_get(n).map_or(-1, |u| u.location)).collect();
        iface.builtin_blocks = info.builtin_block_names.iter()
            .map(|n| iface.ubo_get(n).map_or(-1, |b| b.binding)).collect();
        iface.actions.push(GlAction::UseProgram { program: last_program });
        iface
    }

    /// Destructor: notify VAO caches.
    pub fn destroy(&mut self) {
        for cache in self.refs.iter().flatten() {
            self.actions.push(GlAction::VaoCacheRemove { cache_id: *cache });
        }
        self.refs.clear();
    }
    pub fn ref_add(&mut self, cache_id: u64) {
        if let Some(slot) = self.refs.iter_mut().find(|s| s.is_none()) {
            *slot = Some(cache_id);
        } else { self.refs.push(Some(cache_id)); }
    }
    pub fn ref_remove(&mut self, cache_id: u64) {
        if let Some(slot) = self.refs.iter_mut().find(|s| **s == Some(cache_id)) {
            *slot = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn from_program_assigns_bindings() {
        let refl = ProgramReflection {
            attrs: vec![("pos".into(), 0x8B51, 0), ("gl_VertexID".into(), 0x1404, -1)],
            uniform_blocks: vec![("Globals".into(), vec![0])],
            uniforms: vec![("member".into(), 0x1406, -1),
                           ("tex".into(), 0x8B5E, 5),
                           ("img".into(), 0x904D, 6),
                           ("scale".into(), 0x1406, 7)],
            ssbos: vec![("buf".into(), 3), ("unbound".into(), -1)],
            builtin_uniform_locations: vec![7],
            builtin_block_names: vec!["Globals".into(), "Missing".into()],
            max_name_lens: [0, 8, 8, 8],
        };
        let iface = GlShaderInterface::from_program(9, 1, &refl);
        assert_eq!(iface.attrs.len(), 1);
        assert_eq!(iface.uniforms.len(), 3); // block member excluded
        assert_eq!(iface.uniform_get("tex").unwrap().binding, 0);
        assert_eq!(iface.uniform_get("img").unwrap().binding, 0);
        assert_eq!(iface.enabled_tex_mask, 1);
        assert_eq!(iface.enabled_ima_mask, 1);
        assert_eq!(iface.enabled_ssbo_mask, 1 << 3);
        assert_eq!(iface.builtin_blocks, vec![0, -1]);
        assert!(iface.name_buffer_len >= 256); // workaround applied
    }
    #[test]
    fn from_create_info_slots_and_builtins() {
        let info = CreateInfoStandIn {
            vertex_inputs: vec![("pos".into(), 0, ShaderType::Float3)],
            push_constants: vec![("ModelMatrix".into(), 4)],
            specialization_constants: vec!["USE_X".into()],
            resources: vec![
                ResourceStandIn { bind_type: BindType::Sampler, name: "tex".into(), slot: 2 },
                ResourceStandIn { bind_type: BindType::StorageBuffer, name: "buf".into(), slot: 1 },
            ],
            geometry_resources: vec![
                ResourceStandIn { bind_type: BindType::StorageBuffer, name: "g".into(), slot: 5 }],
            builtin_uniform_names: vec!["ModelMatrix".into(), "nope".into()],
            ..Default::default()
        };
        let iface = GlShaderInterface::from_create_info(9, 0, &info);
        assert_eq!(iface.enabled_tex_mask, 1 << 2);
        assert_eq!(iface.ssbo_attr_mask, 1 << 5);
        assert_eq!(iface.builtins, vec![4, -1]);
        assert_eq!(iface.constants[0].location, 0);
    }
}
