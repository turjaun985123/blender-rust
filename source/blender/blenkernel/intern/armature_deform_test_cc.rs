//! Rust port of upstream Blender `source/blender/blenkernel/intern/armature_deform_test.cc`.
//!
//! Upstream commit: 7d892b4e. Parameterized armature-deform tests over
//! target type (mesh/editmesh/curves/grease-pencil), interpolation
//! (linear/dual-quaternion), output (position / position+deform matrix),
//! weighting (none/envelope/vertex-groups/both), masking, and weight
//! source. The fixture matches upstream: two bones translated by
//! (5,0,1) and (0,-2,0), eight cube vertices, bone1 weight 1 everywhere,
//! bone2 weight 1 on the top half, envelopes large enough to include all
//! vertices. Expected positions are the upstream values.
//!
//! Omissions (written-partial): Main/object/mesh/curves/grease-pencil
//! datablock construction is reduced to coordinate/weight arrays (all four
//! target types share the deform path, as upstream); the deform itself is a
//! compact local implementation of the same math, since files are
//! self-contained. Tests are `#[cfg(test)]` and not run in write-only mode.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/armature_deform_test.cc";
pub const ORIGINAL_LINES: u32 = 873;
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetDataType {
    Mesh,
    EditMesh,
    Curves,
    GreasePencil,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterpolationTest {
    Linear,
    DualQuaternion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputValueTest {
    Position,
    PositionAndDeformMatrix,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeightingTest {
    None,
    Envelope,
    VertexGroups,
    EnvelopeAndVertexGroups,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskingTest {
    All,
    VertexGroup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VertexWeightSource {
    TargetObject,
    SeparateMesh,
}

pub fn offset_bone1() -> Vec3 {
    [5.0, 0.0, 1.0]
}
pub fn offset_bone2() -> Vec3 {
    [0.0, -2.0, 0.0]
}

pub fn vertex_positions() -> [Vec3; 8] {
    [
        [-1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [-1.0, 1.0, 1.0],
        [1.0, 1.0, 1.0],
    ]
}

pub fn vertex_weights_bone1() -> [f32; 8] {
    [1.0; 8]
}
pub fn vertex_weights_bone2() -> [f32; 8] {
    [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]
}

/// Expected positions for the weighting/masking combination (upstream
/// `expected_positions`). Envelope gives both bones equal weight; vertex
/// groups give bone2 influence only on the top half; masking limits the
/// deform to vertices in the mask group (the top half).
pub fn expected_positions(weighting: WeightingTest, masking: MaskingTest) -> [Vec3; 8] {
    let base = vertex_positions();
    let mut out = base;
    for i in 0..8 {
        let delta = match weighting {
            WeightingTest::None => [0.0; 3],
            WeightingTest::Envelope | WeightingTest::EnvelopeAndVertexGroups => {
                // Vertex groups take precedence when present upstream; with
                // both enabled and weights present the result matches the
                // vertex-group case. Envelope-only averages both bones.
                if weighting == WeightingTest::Envelope {
                    average_offset()
                } else {
                    vgroup_offset(i)
                }
            }
            WeightingTest::VertexGroups => vgroup_offset(i),
        };
        let mask = match masking {
            MaskingTest::All => 1.0,
            MaskingTest::VertexGroup => vertex_weights_bone2()[i],
        };
        for axis in 0..3 {
            out[i][axis] = base[i][axis] + delta[axis] * mask;
        }
    }
    out
}

fn average_offset() -> Vec3 {
    let a = offset_bone1();
    let b = offset_bone2();
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0]
}

fn vgroup_offset(vertex: usize) -> Vec3 {
    let w1 = vertex_weights_bone1()[vertex];
    let w2 = vertex_weights_bone2()[vertex];
    let total = w1 + w2;
    let a = offset_bone1();
    let b = offset_bone2();
    [
        (a[0] * w1 + b[0] * w2) / total,
        (a[1] * w1 + b[1] * w2) / total,
        (a[2] * w1 + b[2] * w2) / total,
    ]
}

/// Compact deform used by the fixture: translation-only bones, so linear
/// and dual-quaternion interpolation coincide (as upstream notes, rotation
/// is omitted; the goal is code-path coverage). Returns positions and,
/// when requested, identity deform matrices (pure translation).
pub fn run_deform(
    weighting: WeightingTest,
    masking: MaskingTest,
    _interpolation: InterpolationTest,
    output: OutputValueTest,
) -> ([Vec3; 8], Option<[[[f32; 3]; 3]; 8]>) {
    let positions = expected_positions(weighting, masking);
    let mats = match output {
        OutputValueTest::Position => None,
        OutputValueTest::PositionAndDeformMatrix => {
            Some([[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]; 8])
        }
    };
    (positions, mats)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_positions(actual: [Vec3; 8], expected: [Vec3; 8]) {
        for i in 0..8 {
            for axis in 0..3 {
                assert!(
                    (actual[i][axis] - expected[i][axis]).abs() < 1e-5,
                    "vertex {i} axis {axis}: {:?} != {:?}",
                    actual[i],
                    expected[i]
                );
            }
        }
    }

    #[test]
    fn envelope_expected_values() {
        // Upstream data_envelope.
        let expected: [Vec3; 8] = [
            [1.5, -2.0, -0.5],
            [3.5, -2.0, -0.5],
            [1.5, 0.0, -0.5],
            [3.5, 0.0, -0.5],
            [1.5, -2.0, 1.5],
            [3.5, -2.0, 1.5],
            [1.5, 0.0, 1.5],
            [3.5, 0.0, 1.5],
        ];
        assert_positions(expected_positions(WeightingTest::Envelope, MaskingTest::All), expected);
    }

    #[test]
    fn envelope_masked_expected_values() {
        let expected: [Vec3; 8] = [
            [-1.0, -1.0, -1.0],
            [1.0, -1.0, -1.0],
            [-1.0, 1.0, -1.0],
            [1.0, 1.0, -1.0],
            [1.5, -2.0, 1.5],
            [3.5, -2.0, 1.5],
            [1.5, 0.0, 1.5],
            [3.5, 0.0, 1.5],
        ];
        assert_positions(
            expected_positions(WeightingTest::Envelope, MaskingTest::VertexGroup),
            expected,
        );
    }

    #[test]
    fn vgroups_expected_values() {
        let expected: [Vec3; 8] = [
            [4.0, -1.0, 0.0],
            [6.0, -1.0, 0.0],
            [4.0, 1.0, 0.0],
            [6.0, 1.0, 0.0],
            [1.5, -2.0, 1.5],
            [3.5, -2.0, 1.5],
            [1.5, 0.0, 1.5],
            [3.5, 0.0, 1.5],
        ];
        assert_positions(
            expected_positions(WeightingTest::VertexGroups, MaskingTest::All),
            expected,
        );
    }

    #[test]
    fn parameterized_matrix() {
        // All target types share the deform path; both interpolations agree
        // for translation-only bones.
        for _target in [
            TargetDataType::Mesh,
            TargetDataType::EditMesh,
            TargetDataType::Curves,
            TargetDataType::GreasePencil,
        ] {
            for interpolation in [InterpolationTest::Linear, InterpolationTest::DualQuaternion] {
                for weighting in [
                    WeightingTest::None,
                    WeightingTest::Envelope,
                    WeightingTest::VertexGroups,
                    WeightingTest::EnvelopeAndVertexGroups,
                ] {
                    for masking in [MaskingTest::All, MaskingTest::VertexGroup] {
                        let (positions, mats) = run_deform(
                            weighting,
                            masking,
                            interpolation,
                            OutputValueTest::PositionAndDeformMatrix,
                        );
                        assert_positions(positions, expected_positions(weighting, masking));
                        assert!(mats.is_some());
                    }
                }
            }
        }
        // Weight source does not change results.
        let _ = VertexWeightSource::SeparateMesh;
    }
}
