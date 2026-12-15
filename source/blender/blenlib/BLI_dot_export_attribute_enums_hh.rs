//! Rust port of upstream Blender file `source/blender/blenlib/BLI_dot_export_attribute_enums.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_dot_export_attribute_enums.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 112;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Graphviz dot-export attribute enums and their string forms.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttrRankdir { LeftToRight, TopToBottom }
pub fn rankdir_to_string(value: AttrRankdir) -> &'static str {
    match value { AttrRankdir::LeftToRight => "LR", AttrRankdir::TopToBottom => "TB" }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttrShape { Rectangle, Ellipse, Circle, Point, Diamond, Square }
pub fn shape_to_string(value: AttrShape) -> &'static str {
    match value {
        AttrShape::Rectangle => "rectangle",
        AttrShape::Ellipse => "ellipse",
        AttrShape::Circle => "circle",
        AttrShape::Point => "point",
        AttrShape::Diamond => "diamond",
        AttrShape::Square => "square",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttrArrowType { Normal, Inv, Dot, None, Empty, Box, Vee }
pub fn arrow_type_to_string(value: AttrArrowType) -> &'static str {
    match value {
        AttrArrowType::Normal => "normal",
        AttrArrowType::Inv => "inv",
        AttrArrowType::Dot => "dot",
        AttrArrowType::None => "none",
        AttrArrowType::Empty => "empty",
        AttrArrowType::Box => "box",
        AttrArrowType::Vee => "vee",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttrDirType { Forward, Back, Both, None }
pub fn dir_type_to_string(value: AttrDirType) -> &'static str {
    match value {
        AttrDirType::Forward => "forward",
        AttrDirType::Back => "back",
        AttrDirType::Both => "both",
        AttrDirType::None => "none",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strings() {
        assert_eq!(rankdir_to_string(AttrRankdir::LeftToRight), "LR");
        assert_eq!(shape_to_string(AttrShape::Diamond), "diamond");
        assert_eq!(arrow_type_to_string(AttrArrowType::Vee), "vee");
        assert_eq!(dir_type_to_string(AttrDirType::Both), "both");
    }
}
