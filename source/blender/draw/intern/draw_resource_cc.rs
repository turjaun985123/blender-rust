//! Rust port of object/layer attribute synchronization.
//!
//! Sync copies the attribute value into the shared record and stamps
//! it with a hash code the shader uses to match attributes. Lookup
//! itself (dupli properties, custom properties, view-layer data) is
//! supplied by the caller through the resolver traits.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_resource.cc";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";

/// Uniform attribute descriptor from the GPU material.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GpuUniformAttr {
    pub name: String,
    pub hash_code: u32,
}

/// Layer attribute descriptor from the GPU material.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GpuLayerAttr {
    pub name: String,
    pub hash_code: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ObjectAttribute {
    pub data_x: f32,
    pub data_y: f32,
    pub data_z: f32,
    pub data_w: f32,
    pub hash_code: u32,
}

impl ObjectAttribute {
    pub fn data(&self) -> [f32; 4] {
        [self.data_x, self.data_y, self.data_z, self.data_w]
    }
    fn set_data(&mut self, data: [f32; 4]) {
        self.data_x = data[0];
        self.data_y = data[1];
        self.data_z = data[2];
        self.data_w = data[3];
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct LayerAttribute {
    pub data: [f32; 4],
    pub hash_code: u32,
    pub buffer_length: u32,
    pub _pad1: u32,
    pub _pad2: u32,
}

/// Object attribute lookup: instance properties first, then object
/// data, mirroring the Cycles-side lookup upstream mirrors.
pub trait ObjectAttributeResolver {
    fn find_rgba_attribute_by_attr(
        &self,
        attr: &GpuUniformAttr,
        instance_index: i32,
    ) -> Option<[f32; 4]>;
    fn find_rgba_attribute_by_name(
        &self,
        name: &str,
        use_dupli: bool,
        instance_index: i32,
    ) -> Option<[f32; 4]>;
    /// String hash matching the GPU node-graph attribute hashing.
    fn str_hash(&self, name: &str) -> u32;
}

/// View-layer attribute lookup.
pub trait LayerAttributeResolver {
    fn find_rgba_attribute(&self, name: &str) -> Option<[f32; 4]>;
}

impl ObjectAttribute {
    /// Sync from a material uniform attribute descriptor.
    pub fn sync_from_attr<R: ObjectAttributeResolver>(
        &mut self,
        resolver: &R,
        attr: &GpuUniformAttr,
        instance_index: i32,
    ) -> bool {
        self.hash_code = attr.hash_code;
        match resolver.find_rgba_attribute_by_attr(attr, instance_index) {
            Some(data) => {
                self.set_data(data);
                true
            }
            None => false,
        }
    }

    /// Sync by name. The hash packs the string hash shifted left with
    /// the dupli flag inverted in the low bit, matching how the GPU
    /// node graph registers uniform attributes.
    pub fn sync_from_name<R: ObjectAttributeResolver>(
        &mut self,
        resolver: &R,
        name: &str,
        use_dupli: bool,
        instance_index: i32,
    ) -> bool {
        self.hash_code = (resolver.str_hash(name) << 1) | u32::from(!use_dupli);
        match resolver.find_rgba_attribute_by_name(name, use_dupli, instance_index) {
            Some(data) => {
                self.set_data(data);
                true
            }
            None => false,
        }
    }
}

impl LayerAttribute {
    pub fn sync<R: LayerAttributeResolver>(&mut self, resolver: &R, attr: &GpuLayerAttr) -> bool {
        self.hash_code = attr.hash_code;
        match resolver.find_rgba_attribute(&attr.name) {
            Some(data) => {
                self.data = data;
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Resolver;
    impl ObjectAttributeResolver for Resolver {
        fn find_rgba_attribute_by_attr(
            &self,
            attr: &GpuUniformAttr,
            instance_index: i32,
        ) -> Option<[f32; 4]> {
            (attr.name == "tint" && instance_index == 2).then_some([1.0, 0.5, 0.25, 1.0])
        }
        fn find_rgba_attribute_by_name(
            &self,
            name: &str,
            _use_dupli: bool,
            _instance_index: i32,
        ) -> Option<[f32; 4]> {
            (name == "tint").then_some([0.0, 1.0, 0.0, 1.0])
        }
        fn str_hash(&self, _name: &str) -> u32 {
            0x1234
        }
    }
    impl LayerAttributeResolver for Resolver {
        fn find_rgba_attribute(&self, name: &str) -> Option<[f32; 4]> {
            (name == "ao").then_some([0.1, 0.2, 0.3, 1.0])
        }
    }

    #[test]
    fn sync_by_attr_and_name() {
        let mut attr = ObjectAttribute::default();
        let desc = GpuUniformAttr { name: "tint".into(), hash_code: 77 };
        assert!(attr.sync_from_attr(&Resolver, &desc, 2));
        assert_eq!(attr.hash_code, 77);
        assert_eq!(attr.data(), [1.0, 0.5, 0.25, 1.0]);
        assert!(!attr.sync_from_attr(&Resolver, &desc, 0));

        assert!(attr.sync_from_name(&Resolver, "tint", true, 0));
        assert_eq!(attr.hash_code, 0x1234 << 1);
        assert!(attr.sync_from_name(&Resolver, "tint", false, 0));
        assert_eq!(attr.hash_code, (0x1234 << 1) | 1);
        assert!(!attr.sync_from_name(&Resolver, "nope", false, 0));
    }

    #[test]
    fn sync_layer_attribute() {
        let mut layer = LayerAttribute::default();
        let desc = GpuLayerAttr { name: "ao".into(), hash_code: 9 };
        assert!(layer.sync(&Resolver, &desc));
        assert_eq!(layer.hash_code, 9);
        assert_eq!(layer.data, [0.1, 0.2, 0.3, 1.0]);
        let missing = GpuLayerAttr { name: "x".into(), hash_code: 10 };
        assert!(!layer.sync(&Resolver, &missing));
        assert_eq!(layer.hash_code, 10);
    }
}
