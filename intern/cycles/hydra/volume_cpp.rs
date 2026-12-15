//! Rust port of `intern/cycles/hydra/volume.cpp`: binding Hydra volume
//! fields (OpenVDB assets) as voxel attributes on the Cycles volume.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/volume.cpp";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written-partial: scene-index field lookup and Volume attribute/grid merge are stand-ins";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DirtyBits(pub u32);
impl DirtyBits {
    pub const CLEAN: Self = Self(0);
    pub const PRIM_ID: Self = Self(1 << 0);
    pub const TRANSFORM: Self = Self(1 << 1);
    pub const MATERIAL_ID: Self = Self(1 << 2);
    pub const VISIBILITY: Self = Self(1 << 3);
    pub const INSTANCER: Self = Self(1 << 4);
    pub const VOLUME_FIELD: Self = Self(1 << 5);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
    pub fn union(self, o: Self) -> Self { Self(self.0 | o.0) }
}
pub fn initial_dirty_bits_mask() -> DirtyBits {
    DirtyBits::PRIM_ID.union(DirtyBits::TRANSFORM).union(DirtyBits::MATERIAL_ID)
        .union(DirtyBits::VISIBILITY).union(DirtyBits::INSTANCER)
        .union(DirtyBits::VOLUME_FIELD)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeStandard { None, Density, Color, Temperature, Velocity }
/// Standard volume attribute for a field name, if one exists.
pub fn name_volume_standard(name: &str) -> AttributeStandard {
    match name {
        "density" => AttributeStandard::Density,
        "color" => AttributeStandard::Color,
        "temperature" => AttributeStandard::Temperature,
        "velocity" => AttributeStandard::Velocity,
        _ => AttributeStandard::None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldBinding {
    pub field_name: String,
    pub field_path: Option<String>,
    pub image_handle: Option<u64>, // None: bprim lookup failed
    pub standard_needed: bool,
    pub name_needed: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoxelAttribute {
    pub name: String,
    pub standard: AttributeStandard,
    pub image_handle: u64,
}

#[derive(Clone, Debug, Default)]
pub struct HdCyclesVolume {
    pub id: String,
    pub object_space: bool,
    pub attributes: Vec<VoxelAttribute>,
    pub grids_merged: u32,
}
impl HdCyclesVolume {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), ..Default::default() }
    }
    /// Populate returns the rebuild flag. Density is object-space by
    /// USD/Hydra convention, set on every populate.
    pub fn populate(&mut self, bits: DirtyBits, bindings: &[FieldBinding]) -> bool {
        self.object_space = true;
        if !bits.contains(DirtyBits::VOLUME_FIELD) { return false; }
        for binding in bindings {
            if binding.field_path.is_none() { continue; }
            let Some(handle) = binding.image_handle else { continue };
            let std = name_volume_standard(&binding.field_name);
            let needed = (std != AttributeStandard::None && binding.standard_needed)
                || binding.name_needed;
            if needed {
                self.attributes.push(VoxelAttribute {
                    name: binding.field_name.clone(), standard: std,
                    image_handle: handle,
                });
            }
        }
        self.grids_merged += 1; // merge_grids after binding
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn binds_needed_fields_and_rebuilds() {
        let mut v = HdCyclesVolume::new("/smoke");
        let bindings = vec![
            FieldBinding { field_name: "density".into(),
                field_path: Some("/density".into()), image_handle: Some(1),
                standard_needed: true, name_needed: false },
            FieldBinding { field_name: "flame".into(),
                field_path: Some("/flame".into()), image_handle: Some(2),
                standard_needed: false, name_needed: false },
            FieldBinding { field_name: "temperature".into(),
                field_path: None, image_handle: Some(3),
                standard_needed: true, name_needed: true },
        ];
        assert!(v.populate(initial_dirty_bits_mask(), &bindings));
        assert!(v.object_space);
        assert_eq!(v.attributes.len(), 1);
        assert_eq!(v.attributes[0].standard, AttributeStandard::Density);
        assert_eq!(v.grids_merged, 1);
        assert!(!v.populate(DirtyBits::CLEAN, &bindings));
    }
}
