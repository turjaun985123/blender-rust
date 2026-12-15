//! Geometry-backed spreadsheet data source declarations.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_data_source_geometry.hh";
pub const ORIGINAL_LINES: u32 = 194;
pub const STATUS: &str = "written-partial: geometry-set/component storage replaced by local stand-in attribute tables; OpenVDB grid handle omitted";

use std::collections::BTreeMap;

/// Attribute domains (mirrors the kernel domain ordering used by the editor).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AttrDomain {
    #[default] Point = 0, Edge = 1, Face = 2, Corner = 3, Curve = 4, Instance = 5, Layer = 6,
}
impl AttrDomain {
    pub fn label(self) -> &'static str {
        match self {
            Self::Point => "Point", Self::Edge => "Edge", Self::Face => "Face",
            Self::Corner => "Face Corner", Self::Curve => "Curve",
            Self::Instance => "Instance", Self::Layer => "Layer",
        }
    }
}

/// Geometry component kinds shown in the data-set tree.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum GeometryComponentType {
    #[default] Mesh = 0, PointCloud = 1, Instances = 2, Curve = 3, Volume = 4, GreasePencil = 5,
}
impl GeometryComponentType {
    pub fn label(self) -> &'static str {
        match self {
            Self::Mesh => "Mesh", Self::PointCloud => "Point Cloud",
            Self::Instances => "Instances", Self::Curve => "Curves",
            Self::Volume => "Volume", Self::GreasePencil => "Grease Pencil",
        }
    }
    /// Domains offered for this component in the spreadsheet.
    pub fn domains(self) -> &'static [AttrDomain] {
        match self {
            Self::Mesh => &[AttrDomain::Point, AttrDomain::Edge, AttrDomain::Face, AttrDomain::Corner],
            Self::PointCloud => &[AttrDomain::Point],
            Self::Instances => &[AttrDomain::Instance],
            Self::Curve => &[AttrDomain::Point, AttrDomain::Curve],
            Self::Volume => &[],
            Self::GreasePencil => &[AttrDomain::Point, AttrDomain::Curve, AttrDomain::Layer],
        }
    }
}

/// Closure input/output selector (DNA: none=0, input, output).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum SpreadsheetClosureInputOutput { #[default] None = 0, Input = 1, Output = 2 }

/// One attribute column in a stand-in component table.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeColumn {
    pub name: String,
    pub domain: AttrDomain,
    pub data_type: String,
    pub row_count: usize,
    pub is_internal: bool,
}

/// Stand-in for a geometry set: components keyed by type, each a list of
/// attribute columns plus per-domain row counts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometrySetStandIn {
    pub components: BTreeMap<u8, Vec<AttributeColumn>>,
    pub domain_sizes: BTreeMap<(u8, u8), usize>,
    pub instance_count: usize,
}
impl GeometrySetStandIn {
    pub fn has_component(&self, t: GeometryComponentType) -> bool {
        self.components.contains_key(&(t as u8))
    }
    pub fn domain_size(&self, t: GeometryComponentType, d: AttrDomain) -> usize {
        self.domain_sizes.get(&(t as u8, d as u8)).copied().unwrap_or(0)
    }
}

/// Declaration-level description of each concrete data source kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataSourceKind {
    Geometry, Volume, VolumeGrid, List, Bundle, ClosureSignature, SingleValue,
}
impl DataSourceKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Geometry => "Geometry", Self::Volume => "Volume",
            Self::VolumeGrid => "Volume Grid", Self::List => "List",
            Self::Bundle => "Bundle", Self::ClosureSignature => "Closure",
            Self::SingleValue => "Value",
        }
    }
    pub const ALL: [Self; 7] = [
        Self::Geometry, Self::Volume, Self::VolumeGrid, Self::List,
        Self::Bundle, Self::ClosureSignature, Self::SingleValue,
    ];
}

/// Icon id stand-ins returned for instance references.
pub const ICON_NONE: i32 = 0;
pub const ICON_GEOMETRY_SET: i32 = 1;
pub const ICON_OUTLINER_COLLECTION: i32 = 2;
pub const ICON_OBJECT_DATA: i32 = 3;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mesh_domains() {
        assert_eq!(GeometryComponentType::Mesh.domains().len(), 4);
        assert_eq!(AttrDomain::Corner.label(), "Face Corner");
    }
    #[test]
    fn stand_in_sizes() {
        let mut g = GeometrySetStandIn::default();
        g.domain_sizes.insert((0, 0), 8);
        assert_eq!(g.domain_size(GeometryComponentType::Mesh, AttrDomain::Point), 8);
        assert_eq!(g.domain_size(GeometryComponentType::Curve, AttrDomain::Point), 0);
    }
}
