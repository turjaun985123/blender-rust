//! Rust port of point-cloud sub-pass setup.
//!
//! The setup binds a dummy buffer to every sampler the shader may
//! read (so no binding is left dangling, which some drivers reject),
//! then replaces the position/radius and attribute bindings with the
//! real buffers unless the cloud is empty. Gaussian splats forward
//! to their own setup.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_pointcloud.cc";
pub const ORIGINAL_LINES: u32 = 134;
pub const STATUS: &str = "written";

pub const OB_POINTCLOUD: i16 = 28;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i16)]
pub enum PointCloudType {
    #[default]
    Points = 0,
    GSplat = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointCloud {
    pub id: u64,
    pub cloud_type: PointCloudType,
    pub totpoint: i32,
}

/// Vertex buffer record. The dummy buffer holds one zero `float4`
/// under a `float4` attribute named "dummy", buffer-texture only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VertBuf {
    pub id: u64,
    pub vertex_len: u32,
    pub is_dummy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch {
    pub id: u64,
    pub has_elements: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GpuMaterialAttribute {
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GpuMaterial {
    pub attributes: Vec<GpuMaterialAttribute>,
}

/// Object reference as the setup sees it: type tag plus evaluated data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectRef {
    pub object_type: i16,
    pub pointcloud: PointCloud,
}

/// Resource handle range passed through to sub-pass setup.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceHandleRange {
    pub start: u32,
    pub len: u32,
}

/// Module state: just the shared dummy vertex buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointCloudModule {
    pub dummy_vbo: VertBuf,
}

impl PointCloudModule {
    pub fn new(dummy_id: u64) -> Self {
        Self { dummy_vbo: create_dummy_vbo(dummy_id) }
    }
}

pub fn create_dummy_vbo(id: u64) -> VertBuf {
    // One vertex, `float4` attribute "dummy" filled with zeros,
    // static usage restricted to buffer-texture binding.
    VertBuf { id, vertex_len: 1, is_dummy: true }
}

/// Draw data holding the lazily created module.
#[derive(Clone, Debug, Default)]
pub struct DrwData {
    pub pointcloud_module: Option<PointCloudModule>,
    next_dummy_id: u64,
}

impl DrwData {
    pub fn new() -> Self {
        Self { pointcloud_module: None, next_dummy_id: 1 }
    }
}

/// Create the module on first use.
pub fn drw_pointcloud_init(data: &mut DrwData) {
    if data.pointcloud_module.is_none() {
        let id = data.next_dummy_id;
        data.next_dummy_id += 1;
        data.pointcloud_module = Some(PointCloudModule::new(id));
    }
}

pub fn drw_pointcloud_module_free(module: &mut Option<PointCloudModule>) {
    *module = None;
}

/// A sub-pass that records texture bindings. Both the main and simple
/// pass flavors implement this; the setup below is generic over it,
/// mirroring the upstream template.
pub trait SubPass {
    fn bind_texture(&mut self, name: &str, buffer: VertBuf);
}

/// Recording sub-pass used by both flavors in this port.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordingSubPass {
    pub bindings: Vec<(String, VertBuf)>,
}

impl SubPass for RecordingSubPass {
    fn bind_texture(&mut self, name: &str, buffer: VertBuf) {
        self.bindings.push((name.to_string(), buffer));
    }
}

/// Cache lookups the setup needs, supplied by the cache owner.
pub trait PointCloudCache {
    fn position_and_radius_get(&mut self, pointcloud: &PointCloud) -> Option<VertBuf>;
    fn surface_get(&mut self, pointcloud: &PointCloud) -> Option<Batch>;
    fn evaluated_attribute(&mut self, pointcloud: &PointCloud, name: &str) -> Option<VertBuf>;
    /// Sampler name for a material attribute (curves naming rule).
    fn attribute_sampler_name(&self, attribute_name: &str) -> String;
}

/// Samplers always bound to the dummy buffer first.
pub const DUMMY_SAMPLERS: [&str; 5] = ["u", "au", "a", "c", "ac"];

/// Shared implementation behind both pass flavors. `gsplat_setup`
/// stands in for the Gaussian-splat forwarding call.
pub fn pointcloud_sub_pass_setup_implementation<P, C, F>(
    sub_pass: &mut P,
    object_ref: &ObjectRef,
    _res_handle: ResourceHandleRange,
    gpu_material: Option<&GpuMaterial>,
    module: &PointCloudModule,
    cache: &mut C,
    gsplat_setup: F,
) -> Option<Batch>
where
    P: SubPass,
    C: PointCloudCache,
    F: FnOnce(&mut P, &ObjectRef, ResourceHandleRange, Option<&GpuMaterial>) -> Option<Batch>,
{
    debug_assert_eq!(object_ref.object_type, OB_POINTCLOUD);
    let pointcloud = &object_ref.pointcloud;
    if pointcloud.cloud_type == PointCloudType::GSplat {
        return gsplat_setup(sub_pass, object_ref, _res_handle, gpu_material);
    }

    // An empty cloud must not draw, but bindings still execute, so
    // every sampler gets the dummy buffer.
    let is_empty = pointcloud.totpoint == 0;
    for name in DUMMY_SAMPLERS {
        sub_pass.bind_texture(name, module.dummy_vbo);
    }

    let pos_rad = cache.position_and_radius_get(pointcloud);
    sub_pass.bind_texture(
        "ptcloud_pos_rad_tx",
        if is_empty { module.dummy_vbo } else { pos_rad.unwrap_or(module.dummy_vbo) },
    );

    if let Some(material) = gpu_material {
        for attr in &material.attributes {
            let sampler_name = cache.attribute_sampler_name(&attr.name);
            let buffer = cache.evaluated_attribute(pointcloud, &attr.name);
            let bound = match buffer {
                Some(buf) if !is_empty => buf,
                _ => module.dummy_vbo,
            };
            sub_pass.bind_texture(&sampler_name, bound);
        }
    }

    cache.surface_get(pointcloud)
}

/// Main-pass flavor.
pub fn pointcloud_sub_pass_setup_main<C, F>(
    sub_pass: &mut RecordingSubPass,
    object_ref: &ObjectRef,
    res_handle: ResourceHandleRange,
    gpu_material: Option<&GpuMaterial>,
    module: &PointCloudModule,
    cache: &mut C,
    gsplat_setup: F,
) -> Option<Batch>
where
    C: PointCloudCache,
    F: FnOnce(&mut RecordingSubPass, &ObjectRef, ResourceHandleRange, Option<&GpuMaterial>)
        -> Option<Batch>,
{
    pointcloud_sub_pass_setup_implementation(
        sub_pass, object_ref, res_handle, gpu_material, module, cache, gsplat_setup,
    )
}

/// Simple-pass flavor; identical logic, different pass type upstream.
pub fn pointcloud_sub_pass_setup_simple<C, F>(
    sub_pass: &mut RecordingSubPass,
    object_ref: &ObjectRef,
    res_handle: ResourceHandleRange,
    gpu_material: Option<&GpuMaterial>,
    module: &PointCloudModule,
    cache: &mut C,
    gsplat_setup: F,
) -> Option<Batch>
where
    C: PointCloudCache,
    F: FnOnce(&mut RecordingSubPass, &ObjectRef, ResourceHandleRange, Option<&GpuMaterial>)
        -> Option<Batch>,
{
    pointcloud_sub_pass_setup_implementation(
        sub_pass, object_ref, res_handle, gpu_material, module, cache, gsplat_setup,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Cache;
    impl PointCloudCache for Cache {
        fn position_and_radius_get(&mut self, _pc: &PointCloud) -> Option<VertBuf> {
            Some(VertBuf { id: 10, vertex_len: 3, is_dummy: false })
        }
        fn surface_get(&mut self, _pc: &PointCloud) -> Option<Batch> {
            Some(Batch { id: 20, has_elements: true })
        }
        fn evaluated_attribute(&mut self, _pc: &PointCloud, name: &str) -> Option<VertBuf> {
            (name == "color").then_some(VertBuf { id: 11, vertex_len: 3, is_dummy: false })
        }
        fn attribute_sampler_name(&self, name: &str) -> String {
            format!("a{name}")
        }
    }

    fn object_ref(totpoint: i32, cloud_type: PointCloudType) -> ObjectRef {
        ObjectRef {
            object_type: OB_POINTCLOUD,
            pointcloud: PointCloud { id: 1, cloud_type, totpoint },
        }
    }

    #[test]
    fn module_created_once() {
        let mut data = DrwData::new();
        drw_pointcloud_init(&mut data);
        let first = data.pointcloud_module;
        drw_pointcloud_init(&mut data);
        assert_eq!(data.pointcloud_module, first);
        drw_pointcloud_module_free(&mut data.pointcloud_module);
        assert!(data.pointcloud_module.is_none());
    }

    #[test]
    fn bindings_use_real_buffers_when_non_empty() {
        let module = PointCloudModule::new(99);
        let material = GpuMaterial {
            attributes: vec![
                GpuMaterialAttribute { name: "color".into() },
                GpuMaterialAttribute { name: "missing".into() },
            ],
        };
        let mut pass = RecordingSubPass::default();
        let batch = pointcloud_sub_pass_setup_main(
            &mut pass,
            &object_ref(3, PointCloudType::Points),
            ResourceHandleRange::default(),
            Some(&material),
            &module,
            &mut Cache,
            |_, _, _, _| None,
        );
        assert_eq!(batch.unwrap().id, 20);
        let names: Vec<&str> = pass.bindings.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["u", "au", "a", "c", "ac", "ptcloud_pos_rad_tx", "acolor", "amissing"]);
        assert_eq!(pass.bindings[5].1.id, 10);
        assert_eq!(pass.bindings[6].1.id, 11);
        assert!(pass.bindings[7].1.is_dummy);
    }

    #[test]
    fn empty_cloud_binds_only_dummy() {
        let module = PointCloudModule::new(99);
        let mut pass = RecordingSubPass::default();
        pointcloud_sub_pass_setup_simple(
            &mut pass,
            &object_ref(0, PointCloudType::Points),
            ResourceHandleRange::default(),
            None,
            &module,
            &mut Cache,
            |_, _, _, _| None,
        );
        assert!(pass.bindings.iter().all(|(_, buf)| buf.is_dummy));
    }

    #[test]
    fn gsplat_forwards() {
        let module = PointCloudModule::new(99);
        let mut pass = RecordingSubPass::default();
        let batch = pointcloud_sub_pass_setup_main(
            &mut pass,
            &object_ref(3, PointCloudType::GSplat),
            ResourceHandleRange::default(),
            None,
            &module,
            &mut Cache,
            |_, _, _, _| Some(Batch { id: 42, has_elements: true }),
        );
        assert_eq!(batch.unwrap().id, 42);
        assert!(pass.bindings.is_empty());
    }
}
