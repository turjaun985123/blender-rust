// Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_hair.cc`.
// Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_hair.cc";
pub const ORIGINAL_LINES: u32 = 333;
pub const STATUS: &str = "written-partial: Alembic OCurves sample write and particle path caches behind AbcHairProvider trait; parent/child selection, UV/normal lookup and axis conversion preserved";

#[derive(Clone, Debug, Default)]
pub struct AbcWriterConstructorArgs {
    pub abc_parent_path: String,
    pub abc_name: String,
    pub abc_path: String,
    pub time_sampling_index_shapes: u32,
}

pub const PART_FROM_VERT: i16 = 0;
pub const PART_FROM_FACE: i16 = 1;
pub const PART_DRAW_PARENT: i32 = 1 << 8;
pub const PART_CHILD_PARTICLES: i16 = 1;
#[derive(Clone, Debug, Default)]
pub struct HairParticle {
    pub num: i32,
    pub num_dmcache: i32,
    pub fuv: [f32; 4],
    /// Path points in world space; steps = segments + 1 upstream.
    pub path: Vec<[f32; 3]>,
}
#[derive(Clone, Debug, Default)]
pub struct ChildParticle {
    pub num: i32,
    pub parent: usize,
    pub fuv: [f32; 4],
    pub path: Vec<[f32; 3]>,
}
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub vert_normals: Vec<[f32; 3]>,
    /// Legacy faces (v1, v2, v3, v4); v4 == 0 marks a triangle.
    pub faces: Vec<[u32; 4]>,
    /// Per-face corner UVs, parallel to `faces`.
    pub face_uvs: Option<Vec<[[f32; 2]; 4]>>,
}
#[derive(Clone, Debug, Default)]
pub struct HairSample {
    pub verts: Vec<[f32; 3]>,
    pub hvertices: Vec<i32>,
    pub uv_values: Vec<[f32; 2]>,
    pub norm_values: Vec<[f32; 3]>,
}
pub trait AbcHairProvider {
    fn create_curves(&mut self, parent_path: &str, name: &str, timesample_index: u32) -> String;
    fn write_curves_sample(&mut self, abc_path: &str, sample: &HairSample);
    /// World to object-space transform for path points.
    fn world_to_object(&self, co: [f32; 3]) -> [f32; 3];
    /// Interpolate UV/normal on a face (psys_interpolate_* upstream).
    fn interpolate_face(&self, mesh: &MeshData, face_index: usize, fuv: [f32; 4]) -> ([f32; 2], [f32; 3]);
    fn warn(&mut self, message: &str);
}
#[derive(Clone, Debug, Default)]
pub struct HierarchyContext {
    pub object_name: String,
    pub mesh: Option<MeshData>,
    pub has_pathcache: bool,
    pub has_childcache: bool,
    pub childtype: i16,
    pub draw_flag: i32,
    pub from: i16,
    pub particles: Vec<HairParticle>,
    pub children: Vec<ChildParticle>,
}
pub fn to_yup(v: [f32; 3]) -> [f32; 3] {
    [v[0], v[2], -v[1]]
}
#[derive(Clone, Debug)]
pub struct AbcHairWriter {
    pub args: AbcWriterConstructorArgs,
    pub abc_curves_path: String,
    pub timesample_index: u32,
    pub uv_warning_shown: bool,
}
impl AbcHairWriter {
    pub fn new(args: AbcWriterConstructorArgs) -> Self {
        let timesample_index = args.time_sampling_index_shapes;
        Self { args, abc_curves_path: String::new(), timesample_index, uv_warning_shown: false }
    }
    pub fn create_alembic_objects<P: AbcHairProvider>(&mut self, provider: &mut P) {
        self.abc_curves_path = provider.create_curves(&self.args.abc_parent_path, &self.args.abc_name, self.timesample_index);
    }
    pub fn alembic_object_path(&self) -> &str { &self.abc_curves_path }
    pub fn abc_prop_for_custom_props(&self) -> String { format!("{}.userProperties", self.abc_curves_path) }
    pub fn check_is_animated(&self) -> bool { true }
    pub fn do_write<P: AbcHairProvider>(&mut self, provider: &mut P, context: &HierarchyContext) {
        let Some(mesh) = &context.mesh else { return };
        let mut sample = HairSample::default();
        if context.has_pathcache {
            let export_children = context.has_childcache && context.childtype != 0;
            if !export_children || context.draw_flag & PART_DRAW_PARENT != 0 {
                self.write_hair_sample(provider, context, mesh, &mut sample);
            }
            if export_children {
                self.write_hair_child_sample(provider, context, mesh, &mut sample);
            }
        }
        provider.write_curves_sample(&self.abc_curves_path.clone(), &sample);
    }
    fn append_path<P: AbcHairProvider>(&self, provider: &P, path: &[[f32; 3]], sample: &mut HairSample) {
        sample.hvertices.push(path.len() as i32);
        for co in path {
            sample.verts.push(to_yup(provider.world_to_object(*co)));
        }
    }
    pub fn write_hair_sample<P: AbcHairProvider>(
        &mut self,
        provider: &mut P,
        context: &HierarchyContext,
        mesh: &MeshData,
        sample: &mut HairSample,
    ) {
        if mesh.face_uvs.is_none() && !self.uv_warning_shown {
            provider.warn(&format!("No UV set found for underlying geometry of {}", context.object_name));
            self.uv_warning_shown = true;
        }
        for particle in &context.particles {
            if context.from == PART_FROM_FACE && mesh.face_uvs.is_some() {
                let num = if particle.num_dmcache >= 0 { particle.num_dmcache } else { particle.num };
                if (num as usize) < mesh.faces.len() && num >= 0 {
                    let (uv, normal) = provider.interpolate_face(mesh, num as usize, particle.fuv);
                    sample.uv_values.push(uv);
                    sample.norm_values.push(to_yup(normal));
                } else {
                    provider.warn(&format!("Particle to faces overflow ({}/{})", num, mesh.faces.len()));
                }
            } else if context.from == PART_FROM_VERT && mesh.face_uvs.is_some() {
                let num = if particle.num_dmcache >= 0 { particle.num_dmcache } else { particle.num };
                let face_uvs = mesh.face_uvs.as_ref().unwrap();
                'faces: for (n, face) in mesh.faces.iter().enumerate() {
                    for o in 0..4 {
                        if o > 2 && face[o] == 0 {
                            break;
                        }
                        if face[o] as i32 == num {
                            sample.uv_values.push(face_uvs[n][o]);
                            let normal = mesh.vert_normals[face[o] as usize];
                            sample.norm_values.push(to_yup(normal));
                            break 'faces;
                        }
                    }
                }
            }
            self.append_path(provider, &particle.path, sample);
        }
    }
    pub fn write_hair_child_sample<P: AbcHairProvider>(
        &mut self,
        provider: &mut P,
        context: &HierarchyContext,
        mesh: &MeshData,
        sample: &mut HairSample,
    ) {
        for child in &context.children {
            if context.from == PART_FROM_FACE
                && context.childtype != PART_CHILD_PARTICLES
                && mesh.face_uvs.is_some()
            {
                if child.num < 0 {
                    provider.warn("Child particle has unknown face index, skipping child hair.");
                    continue;
                }
                let (uv, normal) = provider.interpolate_face(mesh, child.num as usize, child.fuv);
                sample.uv_values.push(uv);
                sample.norm_values.push(to_yup(normal));
            } else {
                if !sample.uv_values.is_empty() {
                    let uv = sample.uv_values[child.parent];
                    sample.uv_values.push(uv);
                }
                if !sample.norm_values.is_empty() {
                    let normal = sample.norm_values[child.parent];
                    sample.norm_values.push(normal);
                }
            }
            self.append_path(provider, &child.path, sample);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake { samples: Vec<HairSample>, warnings: Vec<String> }
    impl AbcHairProvider for Fake {
        fn create_curves(&mut self, p: &str, n: &str, _t: u32) -> String { format!("{p}/{n}") }
        fn write_curves_sample(&mut self, _p: &str, s: &HairSample) { self.samples.push(s.clone()); }
        fn world_to_object(&self, co: [f32; 3]) -> [f32; 3] { co }
        fn interpolate_face(&self, _m: &MeshData, _f: usize, _fuv: [f32; 4]) -> ([f32; 2], [f32; 3]) {
            ([0.5, 0.5], [0.0, 0.0, 1.0])
        }
        fn warn(&mut self, m: &str) { self.warnings.push(m.to_string()); }
    }
    fn make_context() -> HierarchyContext {
        HierarchyContext {
            object_name: "Emitter".into(),
            mesh: Some(MeshData {
                positions: vec![[0.0; 3]; 3],
                vert_normals: vec![[0.0, 0.0, 1.0]; 3],
                faces: vec![[0, 1, 2, 0]],
                face_uvs: Some(vec![[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 0.0]]]),
            }),
            has_pathcache: true,
            from: PART_FROM_FACE,
            particles: vec![HairParticle {
                num: 0, num_dmcache: -1, fuv: [0.0; 4],
                path: vec![[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            }],
            ..Default::default()
        }
    }
    #[test]
    fn parent_hair_sample() {
        let mut w = AbcHairWriter::new(AbcWriterConstructorArgs::default());
        let mut provider = Fake::default();
        assert!(w.check_is_animated());
        w.do_write(&mut provider, &make_context());
        let sample = &provider.samples[0];
        assert_eq!(sample.hvertices, vec![2]);
        assert_eq!(sample.verts[1], [0.0, 0.0, -1.0]);
        assert_eq!(sample.uv_values, vec![[0.5, 0.5]]);
        assert_eq!(sample.norm_values, vec![[0.0, 1.0, 0.0]]);
    }
    #[test]
    fn children_replace_parents_without_draw_flag() {
        let mut w = AbcHairWriter::new(AbcWriterConstructorArgs::default());
        let mut provider = Fake::default();
        let mut context = make_context();
        context.has_childcache = true;
        context.childtype = PART_CHILD_PARTICLES;
        context.children = vec![ChildParticle {
            num: 0, parent: 0, fuv: [0.0; 4],
            path: vec![[1.0, 0.0, 0.0]],
        }];
        w.do_write(&mut provider, &context);
        // Parent skipped, only the child strand is written.
        assert_eq!(provider.samples[0].hvertices, vec![1]);
        context.draw_flag = PART_DRAW_PARENT;
        w.do_write(&mut provider, &context);
        assert_eq!(provider.samples[1].hvertices, vec![2, 1]);
    }
    #[test]
    fn missing_mesh_and_uv_warning() {
        let mut w = AbcHairWriter::new(AbcWriterConstructorArgs::default());
        let mut provider = Fake::default();
        let mut context = make_context();
        context.mesh = None;
        w.do_write(&mut provider, &context);
        assert!(provider.samples.is_empty());
        let mut context2 = make_context();
        context2.mesh.as_mut().unwrap().face_uvs = None;
        w.do_write(&mut provider, &context2);
        w.do_write(&mut provider, &context2);
        assert_eq!(provider.warnings.len(), 1);
        assert!(w.uv_warning_shown);
    }
}
