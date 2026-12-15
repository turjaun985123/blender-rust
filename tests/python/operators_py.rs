//! Mesh operator regression cases (bisect, bridge, decimate, delete, ...) as SpecMeshTest data.
pub const ORIGINAL_PATH: &str = "tests/python/operators.py";
pub const ORIGINAL_LINES: u32 = 1048;
pub const STATUS: &str = "written-partial: bpy mesh operators not executed; all spec cases preserved as data for the mesh_test harness model";
/// Central vertical loop of Suzanne (selection sets used by several cases).
pub const MONKEY_LOOP_VERT: &[usize] = &[68, 69, 71, 73, 74, 75, 76, 77, 90, 129, 136, 175, 188, 189, 198, 207, 216, 223, 230, 301, 302, 303, 304, 305, 306, 307, 308];
pub const MONKEY_LOOP_EDGE: &[usize] = &[131, 278, 299, 305, 307, 334, 337, 359, 384, 396, 399, 412, 415, 560, 567, 572, 577, 615, 622, 627, 632, 643, 648, 655, 660, 707];

#[derive(Clone, Debug, PartialEq)]
pub struct Spec { pub name: &'static str, pub test_object: &'static str,
    pub expected_object: &'static str, pub operations: &'static str,
    pub options: &'static str }

/// Every SpecMeshTest case from main(), operations kept as spec text
/// (OperatorSpecEditMode/OperatorSpec/ModifierSpec calls with parameters).
pub const TESTS: &[Spec] = &[
    Spec { name: "CubeBisect", test_object: "testCubeBisect", expected_object: "expectedCubeBisect", operations: "[OperatorSpecEditMode('bisect', {'plane_co': (0, 0, 0), 'plane_no': (0, 1, 1), 'clear_inner': True, 'use_fill': True}, 'FACE', {0, 1, 2, 3, 4, 5})]", options: "" },
    Spec { name: "CubeBlendFromShape", test_object: "testCubeBlendFromShape", expected_object: "expectedCubeBlendFromShape", operations: "[OperatorSpecEditMode('blend_from_shape', {'shape': 'Key 1'}, 'FACE', {0, 1, 2, 3, 4, 5})]", options: "" },
    Spec { name: "CubeBridgeEdgeLoop", test_object: "testCubeBrigeEdgeLoop", expected_object: "expectedCubeBridgeEdgeLoop", operations: "[OperatorSpecEditMode('bridge_edge_loops', {}, 'FACE', {0, 1})]", options: "" },
    Spec { name: "MonkeyDecimate", test_object: "testMonkeyDecimate", expected_object: "expectedMonkeyDecimate", operations: "[OperatorSpecEditMode('decimate', {'ratio': 0.1}, 'FACE', {i for i in range(500)})]", options: "" },
    Spec { name: "CubeDeleteVertices", test_object: "testCubeDeleteVertices", expected_object: "expectedCubeDeleteVertices", operations: "[OperatorSpecEditMode('delete', {}, 'VERT', {3})]", options: "" },
    Spec { name: "CubeDeleteFaces", test_object: "testCubeDeleteFaces", expected_object: "expectedCubeDeleteFaces", operations: "[OperatorSpecEditMode('delete', {}, 'FACE', {0})]", options: "" },
    Spec { name: "CubeDeleteEdges", test_object: "testCubeDeleteEdges", expected_object: "expectedCubeDeleteEdges", operations: "[OperatorSpecEditMode('delete', {}, 'EDGE', {0, 1, 2, 3})]", options: "" },
    Spec { name: "MonkeyDeleteEdgeLoopVertices", test_object: "testMokneyDeleteEdgeLoopVertices", expected_object: "expectedMonkeyDeleteEdgeLoopVertices", operations: "[OperatorSpecEditMode('delete_edgeloop', {}, 'VERT', MONKEY_LOOP_VERT)]", options: "" },
    Spec { name: "MonkeyDeleteEdgeLoopEdges", test_object: "testMokneyDeleteEdgeLoopEdges", expected_object: "expectedMonkeyDeleteEdgeLoopEdges", operations: "[OperatorSpecEditMode('delete_edgeloop', {}, 'EDGE', MONKEY_LOOP_EDGE)]", options: "" },
    Spec { name: "CubeDeleteLooseVertices", test_object: "testCubeDeleteLooseVertices", expected_object: "expectedCubeDeleteLooseVertices", operations: "[OperatorSpecEditMode('delete_loose', {'use_verts': True, 'use_edges': False, 'use_faces': False}, 'VERT', {i for i in range(12)})]", options: "" },
    Spec { name: "CubeDeleteLooseEdges", test_object: "testCubeDeleteLooseEdges", expected_object: "expectedCubeDeleteLooseEdges", operations: "[OperatorSpecEditMode('delete_loose', {'use_verts': False, 'use_edges': True, 'use_faces': False}, 'EDGE', {i for i in range(14)})]", options: "" },
    Spec { name: "CubeDeleteLooseFaces", test_object: "testCubeDeleteLooseFaces", expected_object: "expectedCubeDeleteLooseFaces", operations: "[OperatorSpecEditMode('delete_loose', {'use_verts': False, 'use_edges': False, 'use_faces': True}, 'FACE', {i for i in range(7)})]", options: "" },
    Spec { name: "CubeDissolveDegenerate", test_object: "testCubeDissolveDegenerate", expected_object: "expectedCubeDissolveDegenerate", operations: "[OperatorSpecEditMode('dissolve_degenerate', {}, 'VERT', {i for i in range(8)})]", options: "" },
    Spec { name: "CylinderDissolveEdges.UseVertsFalse", test_object: "testCylinderDissolveEdges", expected_object: "expectedCylinderDissolveEdges.DissolveNoVerts", operations: "[OperatorSpecEditMode('dissolve_edges', {'use_verts': False}, 'EDGE', {0, 5, 6, 9})]", options: "" },
    Spec { name: "CylinderDissolveEdges.AngleThrehsoldNoDissolve", test_object: "testCylinderDissolveEdges", expected_object: "expectedCylinderDissolveEdges.DissolveNoVerts", operations: "[OperatorSpecEditMode('dissolve_edges', {'use_verts': True, 'angle_threshold': 0}, 'EDGE', {0, 5, 6, 9})]", options: "" },
    Spec { name: "CylinderDissolveEdges.AngleThresholdSomeDissolve", test_object: "testCylinderDissolveEdges", expected_object: "expectedCylinderDissolveEdges.DissolveThresh.218166", operations: "[OperatorSpecEditMode('dissolve_edges', {'use_verts': True, 'angle_threshold': 0.218166}, 'EDGE', {0, 5, 6, 9})]", options: "" },
    Spec { name: "CylinderDissolveEdges.AngleThresholdAllDissolve", test_object: "testCylinderDissolveEdges", expected_object: "expectedCylinderDissolveEdges.DissolveAllVerts", operations: "[OperatorSpecEditMode('dissolve_edges', {'use_verts': True, 'angle_threshold': 3.14159}, 'EDGE', {0, 5, 6, 9})]", options: "" },
    Spec { name: "CubeDissolveFaces", test_object: "testCubeDissolveFaces", expected_object: "expectedCubeDissolveFaces", operations: "[OperatorSpecEditMode('dissolve_faces', {}, 'VERT', {5, 34, 47, 49, 83, 91, 95})]", options: "" },
    Spec { name: "SphereDissolveLimited", test_object: "testSphereDissolveLimited", expected_object: "expectedSphereDissolveLimited", operations: "[OperatorSpecEditMode('dissolve_limited', {'angle_limit': 0.610865}, 'FACE', {20, 23, 26, 29, 32})]", options: "" },
    Spec { name: "PlaneDissolveMode", test_object: "testPlaneDissolveMode", expected_object: "expectedPlaneDissolveMode", operations: "[OperatorSpecEditMode('dissolve_mode', {'use_verts': True}, 'FACE', {0, 1, 2, 10, 12, 13})]", options: "" },
    Spec { name: "CubeDissolveVerts", test_object: "testCubeDissolveVerts", expected_object: "expectedCubeDissolveVerts", operations: "[OperatorSpecEditMode('dissolve_verts', {}, 'VERT', {16, 20, 22, 23, 25})]", options: "" },
    Spec { name: "ConeDuplicateVertices", test_object: "testConeDuplicateVertices", expected_object: "expectedConeDuplicateVertices", operations: "[OperatorSpecEditMode('duplicate', {}, 'VERT', {i for i in range(33)} - {23})]", options: "" },
    Spec { name: "ConeDuplicateOneVertex", test_object: "testConeDuplicateOneVertex", expected_object: "expectedConeDuplicateOneVertex", operations: "[OperatorSpecEditMode('duplicate', {}, 'VERT', {23})]", options: "" },
    Spec { name: "ConeDuplicateFaces", test_object: "testConeDuplicateFaces", expected_object: "expectedConeDuplicateFaces", operations: "[OperatorSpecEditMode('duplicate', {}, 'FACE', {6, 9})]", options: "" },
    Spec { name: "ConeDuplicateEdges", test_object: "testConeDuplicateEdges", expected_object: "expectedConeDuplicateEdges", operations: "[OperatorSpecEditMode('duplicate', {}, 'EDGE', {i for i in range(64)})]", options: "" },
    Spec { name: "CylinderEdgeCollapse", test_object: "testCylinderEdgeCollapse", expected_object: "expectedCylinderEdgeCollapse", operations: "[OperatorSpecEditMode('edge_collapse', {}, 'EDGE', {1, 9, 4})]", options: "" },
    Spec { name: "CubeEdgeFaceAddFace", test_object: "testCubeEdgeFaceAddFace", expected_object: "expectedCubeEdgeFaceAddFace", operations: "[OperatorSpecEditMode('edge_face_add', {}, 'VERT', {1, 3, 4, 5, 7})]", options: "" },
    Spec { name: "CubeEdgeFaceAddEdge", test_object: "testCubeEdgeFaceAddEdge", expected_object: "expectedCubeEdgeFaceAddEdge", operations: "[OperatorSpecEditMode('edge_face_add', {}, 'VERT', {4, 5})]", options: "" },
    Spec { name: "CubeEdgeRotate", test_object: "testCubeEdgeRotate", expected_object: "expectedCubeEdgeRotate", operations: "[OperatorSpecEditMode('edge_rotate', {}, 'EDGE', {1})]", options: "" },
    Spec { name: "CubeEdgeSplit", test_object: "testCubeEdgeSplit", expected_object: "expectedCubeEdgeSplit", operations: "[OperatorSpecEditMode('edge_split', {}, 'EDGE', {2, 5, 8, 11, 14, 17, 20, 23})]", options: "" },
    Spec { name: "CubeEdgesSelectSharp", test_object: "testCubeEdgeSelectSharp", expected_object: "expectedCubeEdgeSelectSharp", operations: "[OperatorSpecEditMode('edges_select_sharp', {}, 'EDGE', {20})]", options: "" },
    Spec { name: "SphereEdgesSelectSharp", test_object: "testSphereEdgesSelectSharp", expected_object: "expectedSphereEdgeSelectSharp", operations: "[OperatorSpecEditMode('edges_select_sharp', {'sharpness': 0.25}, 'EDGE', {288})]", options: "" },
    Spec { name: "HoledSphereEdgesSelectSharp", test_object: "testHoledSphereEdgesSelectSharp", expected_object: "expectedHoledSphereEdgeSelectSharp", operations: "[OperatorSpecEditMode('edges_select_sharp', {'sharpness': 0.18}, 'VERT', {})]", options: "" },
    Spec { name: "EmptyMeshEdgesSelectSharp", test_object: "testEmptyMeshEdgeSelectSharp", expected_object: "expectedEmptyMeshEdgeSelectSharp", operations: "[OperatorSpecEditMode('edges_select_sharp', {}, 'VERT', {})]", options: "" },
    Spec { name: "MonkeyFaceMakePlanar", test_object: "testMonkeyFaceMakePlanar", expected_object: "expectedMonkeyFaceMakePlanar", operations: "[OperatorSpecEditMode('face_make_planar', {}, 'FACE', {i for i in range(500)})]", options: "" },
    Spec { name: "PlaneFaceSplitByEdges", test_object: "testPlaneFaceSplitByEdges", expected_object: "expectedPlaneFaceSplitByEdges", operations: "[OperatorSpecEditMode('face_split_by_edges', {}, 'VERT', {i for i in range(6)})]", options: "" },
    Spec { name: "CubeFacesSelectLinkedFlat", test_object: "testCubeFaceSelectLinkedFlat", expected_object: "expectedCubeFaceSelectLinkedFlat", operations: "[OperatorSpecEditMode('faces_select_linked_flat', {}, 'FACE', {7})]", options: "" },
    Spec { name: "PlaneFacesSelectLinkedFlat", test_object: "testPlaneFaceSelectLinkedFlat", expected_object: "expectedPlaneFaceSelectLinkedFlat", operations: "[OperatorSpecEditMode('faces_select_linked_flat', {}, 'VERT', {1})]", options: "" },
    Spec { name: "EmptyMeshFacesSelectLinkedFlat", test_object: "testEmptyMeshFaceSelectLinkedFlat", expected_object: "expectedEmptyMeshFaceSelectLinkedFlat", operations: "[OperatorSpecEditMode('faces_select_linked_flat', {}, 'VERT', {})]", options: "" },
    Spec { name: "IcosphereFill", test_object: "testIcosphereFill", expected_object: "expectedIcosphereFill", operations: "[OperatorSpecEditMode('fill', {}, 'EDGE', {20, 21, 22, 23, 24, 45, 46, 47, 48, 49})]", options: "" },
    Spec { name: "IcosphereFillUseBeautyFalse", test_object: "testIcosphereFillUseBeautyFalse", expected_object: "expectedIcosphereFillUseBeautyFalse", operations: "[OperatorSpecEditMode('fill', {'use_beauty': False}, 'EDGE', {20, 21, 22, 23, 24, 45, 46, 47, 48, 49})]", options: "" },
    Spec { name: "PlaneFillGrid", test_object: "testPlaneFillGrid", expected_object: "expectedPlaneFillGrid", operations: "[OperatorSpecEditMode('fill_grid', {}, 'EDGE', {1, 2, 3, 4, 5, 7, 9, 10, 11, 12, 13, 15})]", options: "" },
    Spec { name: "PlaneFillGridSimpleBlending", test_object: "testPlaneFillGridSimpleBlending", expected_object: "expectedPlaneFillGridSimpleBlending", operations: "[OperatorSpecEditMode('fill_grid', {'use_interp_simple': True}, 'EDGE', {1, 2, 3, 4, 5, 7, 9, 10, 11, 12, 13, 15})]", options: "" },
    Spec { name: "PlaneFillGridReplaceExistingTris", test_object: "testPlaneFillGridReplaceExisting", expected_object: "expectedPlaneFillGridReplaceExistingTris", operations: "[OperatorSpecEditMode('fill_grid', {}, 'EDGE', {44, 60, 45, 68, 43, 75, 76, 73, 74, 70, 33, 59, 35, 67})]", options: "" },
    Spec { name: "PlaneFillGridReplaceExistingQuads", test_object: "testPlaneFillGridReplaceExisting", expected_object: "expectedPlaneFillGridReplaceExistingQuads", operations: "[OperatorSpecEditMode('fill_grid', {}, 'FACE', {3, 4, 5, 9, 10, 11, 14, 15, 16})]", options: "" },
    Spec { name: "SphereFillHoles", test_object: "testSphereFillHoles", expected_object: "expectedSphereFillHoles", operations: "[OperatorSpecEditMode('fill_holes', {'sides': 9}, 'VERT', {i for i in range(481)})]", options: "" },
    Spec { name: "CubeShadeSmooth", test_object: "testCubeShadeSmooth", expected_object: "expectedCubeShadeSmooth", operations: "[OperatorSpecEditMode('faces_shade_smooth', {}, 'VERT', {i for i in range(8)})]", options: "" },
    Spec { name: "CubeShadeFlat", test_object: "testCubeShadeFlat", expected_object: "expectedCubeShadeFlat", operations: "[OperatorSpecEditMode('faces_shade_flat', {}, 'FACE', {i for i in range(6)})]", options: "" },
    Spec { name: "HideFace", test_object: "testCubeHideFace", expected_object: "expectedCubeHideFace", operations: "[OperatorSpecEditMode('hide', {}, 'FACE', {3})]", options: "" },
    Spec { name: "HideEdge", test_object: "testCubeHideEdge", expected_object: "expectedCubeHideEdge", operations: "[OperatorSpecEditMode('hide', {}, 'EDGE', {1})]", options: "" },
    Spec { name: "HideVertex", test_object: "testCubeHideVertex", expected_object: "expectedCubeHideVertex", operations: "[OperatorSpecEditMode('hide', {}, 'VERT', {0})]", options: "" },
    Spec { name: "CubeInset", test_object: "testCubeInset", expected_object: "expectedCubeInset", operations: "[OperatorSpecEditMode('inset', {'thickness': 0.2}, 'VERT', {5, 16, 17, 19, 20, 22, 23, 34, 47, 49, 50, 52, 59, 61, 62, 65, 83, 91, 95})]", options: "" },
    Spec { name: "CubeInsetEvenOffsetFalse", test_object: "testCubeInsetEvenOffsetFalse", expected_object: "expectedCubeInsetEvenOffsetFalse", operations: "[OperatorSpecEditMode('inset', {'thickness': 0.2, 'use_even_offset': False}, 'VERT', {5, 16, 17, 19, 20, 22, 23, 34, 47, 49, 50, 52, 59, 61, 62, 65, 83, 91, 95})]", options: "" },
    Spec { name: "CubeInsetDepth", test_object: "testCubeInsetDepth", expected_object: "expectedCubeInsetDepth", operations: "[OperatorSpecEditMode('inset', {'thickness': 0.2, 'depth': 0.2}, 'VERT', {5, 16, 17, 19, 20, 22, 23, 34, 47, 49, 50, 52, 59, 61, 62, 65, 83, 91, 95})]", options: "" },
    Spec { name: "GridInsetRelativeOffset", test_object: "testGridInsetRelativeOffset", expected_object: "expectedGridInsetRelativeOffset", operations: "[OperatorSpecEditMode('inset', {'thickness': 0.4, 'use_relative_offset': True}, 'FACE', {35, 36, 37, 45, 46, 47, 55, 56, 57})]", options: "" },
    Spec { name: "MokeyLoopMultiSelect", test_object: "testMonkeyLoopMultiSelect", expected_object: "expectedMonkeyLoopMultiSelect", operations: "[OperatorSpecEditMode('select_edge_loop_multi', {}, 'VERT', {355, 359, 73, 301, 302})]", options: "" },
    Spec { name: "HoledGridLoopMultiSelect", test_object: "testGridLoopMultiSelect", expected_object: "expectedGridLoopMultiSelect", operations: "[OperatorSpecEditMode('select_edge_loop_multi', {}, 'VERT', {257, 169, 202, 207, 274, 278, 63})]", options: "" },
    Spec { name: "EmptyMeshLoopMultiSelect", test_object: "testEmptyMeshLoopMultiSelect", expected_object: "expectedEmptyMeshLoopMultiSelect", operations: "[OperatorSpecEditMode('select_edge_loop_multi', {}, 'VERT', {})]", options: "" },
    Spec { name: "CubeMarkSeam", test_object: "testCubeMarkSeam", expected_object: "expectedCubeMarkSeam", operations: "[OperatorSpecEditMode('mark_seam', {}, 'EDGE', {1})]", options: "" },
    Spec { name: "CubeMergeNormals", test_object: "testCubeMergeNormals", expected_object: "expectedCubeMergeNormals", operations: "[OperatorSpecEditMode('merge_normals', {}, 'FACE', {3, 5})]", options: "" },
    Spec { name: "CubeQuadsConvertToTris", test_object: "testCubeQuadsConvertToTris", expected_object: "expectedCubeQuadsConvertToTris", operations: "[OperatorSpecEditMode('quads_convert_to_tris', {'quad_method': 'BEAUTY', 'ngon_method': 'BEAUTY'}, 'FACE', {0, 1, 2, 3, 4, 5})]", options: "" },
    Spec { name: "CircleSelectAll", test_object: "testCircleSelectAll", expected_object: "expectedCircleSelectAll", operations: "[OperatorSpecEditMode('select_all', {}, 'VERT', {1})]", options: "" },
    Spec { name: "IsolatedVertsSelectAll", test_object: "testIsolatedVertsSelectAll", expected_object: "expectedIsolatedVertsSelectAll", operations: "[OperatorSpecEditMode('select_all', {}, 'VERT', {})]", options: "" },
    Spec { name: "EmptyMeshSelectAll", test_object: "testEmptyMeshSelectAll", expected_object: "expectedEmptyMeshSelectAll", operations: "[OperatorSpecEditMode('select_all', {}, 'VERT', {})]", options: "" },
    Spec { name: "CubeSelectFacesBySide", test_object: "testCubeSelectFacesBySide", expected_object: "expectedCubeSelectFacesBySide", operations: "[OperatorSpecEditMode('select_face_by_sides', {'number': 4}, 'FACE', {})]", options: "" },
    Spec { name: "CubeSelectFacesBySideGreater", test_object: "testCubeSelectFacesBySideGreater", expected_object: "expectedCubeSelectFacesBySideGreater", operations: "[OperatorSpecEditMode('select_face_by_sides', {'number': 4, 'type': 'GREATER', 'extend': True}, 'FACE', {})]", options: "" },
    Spec { name: "CubeSelectFacesBySideLess", test_object: "testCubeSelectFacesBySideLess", expected_object: "expectedCubeSelectFacesBySideLess", operations: "[OperatorSpecEditMode('select_face_by_sides', {'number': 4, 'type': 'GREATER', 'extend': True}, 'FACE', {})]", options: "" },
    Spec { name: "CubeSelectInteriorFaces", test_object: "testCubeSelectInteriorFaces", expected_object: "expectedCubeSelectInteriorFaces", operations: "[OperatorSpecEditMode('select_face_by_sides', {'number': 4}, 'FACE', {})]", options: "" },
    Spec { name: "HoledCubeSelectInteriorFaces", test_object: "testHoledCubeSelectInteriorFaces", expected_object: "expectedHoledCubeSelectInteriorFaces", operations: "[OperatorSpecEditMode('select_face_by_sides', {'number': 4}, 'FACE', {})]", options: "" },
    Spec { name: "EmptyMeshSelectInteriorFaces", test_object: "testEmptyMeshSelectInteriorFaces", expected_object: "expectedEmptyMeshSelectInteriorFaces", operations: "[OperatorSpecEditMode('select_face_by_sides', {'number': 4}, 'FACE', {})]", options: "" },
    Spec { name: "MonkeySelectLess", test_object: "testMonkeySelectLess", expected_object: "expectedMonkeySelectLess", operations: "[OperatorSpecEditMode('select_less', {}, 'VERT', {2, 8, 24, 34, 44, 46, 48, 50, 52, 54, 56, 58, 60, 62, 64, 68, 69, 70, 71, 74, 75, 78, 80, 81, 82, 83, 90, 91, 93, 95, 97, 99, 101, 109, 111, 115, 117, 119, 121, 123, 125, 127, 129, 130, 131, 132, 133, 134, 135, 136, 138, 141, 143, 145, 147, 149, 151, 153, 155, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 181, 182, 184, 185, 186, 187, 188, 189, 190, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 206, 207, 208, 210, 216, 217, 218, 219, 220, 221, 222, 229, 230, 231, 233, 235, 237, 239, 241, 243, 245, 247, 249, 251, 253, 255, 257, 259, 263, 267, 269, 271, 275, 277, 289, 291, 293, 295, 309, 310, 311, 312, 316, 317, 318, 319, 320, 323, 325, 327, 329, 331, 341, 347, 349, 350, 351, 354, 356, 359, 361, 363, 365, 367, 369, 375, 379, 381, 382, 385, 386, 387, 388, 389, 390, 391, 392, 393, 394, 395, 396, 397, 398, 399, 400, 401, 402, 403, 404, 405, 406, 407, 408, 409, 410, 411, 412, 413, 414, 415, 416, 417, 418, 419, 420, 421, 423, 425, 426, 427, 428, 429, 430, 431, 432, 433, 434, 435, 436, 437, 438, 439, 440, 441, 442, 443, 444, 445, 446, 447, 448, 449, 450, 451, 452, 454, 455, 456, 457, 458, 459, 460, 461, 462, 463, 464, 471, 473, 474, 475, 476, 477, 478, 479, 480, 481, 482, 483, 484, 485, 486, 487, 488, 489, 490, 491, 492, 493, 495, 496, 497, 498, 499, 502, 505})]", options: "" },
    Spec { name: "HoledCubeSelectLess", test_object: "testHoledCubeSelectLess", expected_object: "expectedHoledCubeSelectLess", operations: "[OperatorSpecEditMode('select_face_by_sides', {}, 'FACE', {})]", options: "" },
    Spec { name: "EmptyMeshSelectLess", test_object: "testEmptyMeshSelectLess", expected_object: "expectedEmptyMeshSelectLess", operations: "[OperatorSpecEditMode('select_face_by_sides', {}, 'VERT', {})]", options: "" },
    Spec { name: "PlanesSelectLinked", test_object: "testPlanesSelectLinked", expected_object: "expectedPlanesSelectedLinked", operations: "[OperatorSpecEditMode('select_linked', {}, 'VERT', {7})]", options: "" },
    Spec { name: "CubesSelectLinked", test_object: "testCubesSelectLinked", expected_object: "expectedCubesSelectLinked", operations: "[OperatorSpecEditMode('select_linked', {}, 'VERT', {11})]", options: "" },
    Spec { name: "EmptyMeshSelectLinked", test_object: "testEmptyMeshSelectLinked", expected_object: "expectedEmptyMeshSelectLinked", operations: "[OperatorSpecEditMode('select_linked', {}, 'VERT', {})]", options: "" },
    Spec { name: "CircleSelect2nd", test_object: "testCircleSelect2nd", expected_object: "expectedCircleSelect2nd", operations: "[OperatorSpecEditMode('select_nth', {}, 'VERT', {i for i in range(32)})]", options: "" },
    Spec { name: "SymmetrySnap", test_object: "testPlaneSymmetrySnap", expected_object: "expectedPlaneSymmetrySnap", operations: "[OperatorSpecEditMode('symmetry_snap', {'direction': 'POSITIVE_X', 'threshold': 1, 'factor': 0.75, 'use_center': False}, 'VERT', {i for i in range(5)})]", options: "" },
    Spec { name: "SymmetrySnapCenter", test_object: "testPlaneSymmetrySnap", expected_object: "expectedPlaneSymmetrySnapCenter", operations: "[OperatorSpecEditMode('symmetry_snap', {'direction': 'NEGATIVE_X', 'threshold': 1, 'factor': 0.75, 'use_center': True}, 'VERT', {i for i in range(5)})]", options: "" },
    Spec { name: "Triangulate Faces", test_object: "testCubeTriangulate", expected_object: "expectedCubeTriangulate", operations: "[OperatorSpecEditMode('quads_convert_to_tris', {}, 'FACE', {i for i in range(6)})]", options: "" },
    Spec { name: "TrisToQuads 10 deg no topo", test_object: "testPlanesTrisToQuad", expected_object: "expectedPlanesTrisToQuad.10.notopo", operations: "[OperatorSpecEditMode('tris_convert_to_quads', {'face_threshold': 0.174533, 'shape_threshold': 0.174533, 'topology_influence': 0, 'deselect_joined': False, 'uvs': True, 'vcols': True, 'seam': True, 'sharp': True, 'materials': True}, 'VERT', {i for i in range(42)})]", options: "" },
    Spec { name: "TrisToQuads 10 deg negligible topo", test_object: "testPlanesTrisToQuad", expected_object: "expectedPlanesTrisToQuad.10.notopo", operations: "[OperatorSpecEditMode('tris_convert_to_quads', {'face_threshold': 0.174533, 'shape_threshold': 0.174533, 'topology_influence': 0.01, 'deselect_joined': False, 'uvs': True, 'vcols': True, 'seam': True, 'sharp': True, 'materials': True}, 'VERT', {i for i in range(42)})]", options: "" },
    Spec { name: "TrisToQuads 180 deg no topo", test_object: "testPlanesTrisToQuad", expected_object: "expectedPlanesTrisToQuad.180.notopo", operations: "[OperatorSpecEditMode('tris_convert_to_quads', {'face_threshold': 3.14159, 'shape_threshold': 3.14159, 'topology_influence': 0, 'deselect_joined': False, 'uvs': True, 'vcols': True, 'seam': True, 'sharp': True, 'materials': True}, 'VERT', {i for i in range(42)})]", options: "" },
    Spec { name: "TrisToQuads 180 deg topo", test_object: "testPlanesTrisToQuad", expected_object: "expectedPlanesTrisToQuad.180.topo", operations: "[OperatorSpecEditMode('tris_convert_to_quads', {'face_threshold': 3.14159, 'shape_threshold': 3.14159, 'topology_influence': 1, 'deselect_joined': False, 'uvs': True, 'vcols': True, 'seam': True, 'sharp': True, 'materials': True}, 'VERT', {i for i in range(42)})]", options: "" },
    Spec { name: "CubeFaceUnsubdivide", test_object: "testCubeUnsubdivide", expected_object: "expectedCubeUnsubdivide", operations: "[OperatorSpecEditMode('unsubdivide', {}, 'FACE', {i for i in range(6)})]", options: "" },
    Spec { name: "UVRotate", test_object: "testCubeUV", expected_object: "expectedCubeUVRotate", operations: "[OperatorSpecEditMode('uvs_rotate', {}, 'FACE', {2})]", options: "" },
    Spec { name: "UVRotateCCW", test_object: "testCubeUV", expected_object: "expectedCubeUVRotateCCW", operations: "[OperatorSpecEditMode('uvs_rotate', {'use_ccw': True}, 'FACE', {2})]", options: "" },
    Spec { name: "UVReverse", test_object: "testCubeUV", expected_object: "expectedCubeUVReverse", operations: "[OperatorSpecEditMode('uvs_reverse', {}, 'FACE', {2})]", options: "" },
    Spec { name: "UVAdd", test_object: "testCubeUV", expected_object: "expectedCubeUVAdd", operations: "[OperatorSpecEditMode('uv_texture_add', {}, 'FACE', {})]", options: "" },
    Spec { name: "UVRemove", test_object: "testCubeUV", expected_object: "expectedCubeUVRemove", operations: "[OperatorSpecEditMode('uv_texture_remove', {}, 'FACE', {})]", options: "" },
    Spec { name: "VertexConnectConcave", test_object: "testPlaneVertConnectConcave", expected_object: "expectedPlaneVertConnectConcave", operations: "[OperatorSpecEditMode('vert_connect_concave', {}, 'FACE', {0})]", options: "" },
    Spec { name: "VertexConnectConcaveConvexPentagon", test_object: "testPentagonVertConnectConcave", expected_object: "expectedPentagonVertConnectConcave", operations: "[OperatorSpecEditMode('vert_connect_concave', {}, 'FACE', {0})]", options: "" },
    Spec { name: "VertexConnectConcaveQuad", test_object: "testPlaneVertConnectConcaveQuad", expected_object: "expectedPlaneVertConnectConcaveQuad", operations: "[OperatorSpecEditMode('vert_connect_concave', {}, 'FACE', {0})]", options: "" },
    Spec { name: "VertexConnectNonplanar", test_object: "testPlaneVertConnectNonplanar", expected_object: "expectedPlaneVertConnectNonplanar", operations: "[OperatorSpecEditMode('vert_connect_nonplanar', {'angle_limit': 0.17453292}, 'VERT', {i for i in range(9)})]", options: "" },
    Spec { name: "VertexConnectNonplanarNgon", test_object: "testPlaneVertConnectNonplanarNgon", expected_object: "expectedPlaneVertConnectNonplanarNgon", operations: "[OperatorSpecEditMode('vert_connect_nonplanar', {'angle_limit': 0.218166}, 'VERT', {i for i in range(6)})]", options: "" },
    Spec { name: "CubeEdgeUnsubdivide", test_object: "testCubeEdgeUnsubdivide", expected_object: "expectedCubeEdgeUnsubdivide", operations: "[OperatorSpecEditMode('unsubdivide', {}, 'EDGE', {i for i in range(6)})]", options: "" },
    Spec { name: "UVSphereUnsubdivide", test_object: "testUVSphereUnsubdivide", expected_object: "expectedUVSphereUnsubdivide", operations: "[OperatorSpecEditMode('unsubdivide', {'iterations': 9}, 'FACE', {i for i in range(512)})]", options: "" },
    Spec { name: "PlaneVertConnectPath", test_object: "testPlaneVertConnectPath", expected_object: "expectedPlaneVertConnectPath", operations: "[OperatorSpecEditMode('vert_connect_path', {}, 'VERT', (0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14), select_history=True)]", options: "" },
    Spec { name: "LaplacianSmoothDefault", test_object: "testSphereLaplacianSmoothDefault", expected_object: "expectedSphereLaplacianSmoothDefault", operations: "[OperatorSpecEditMode('vertices_smooth_laplacian', {'preserve_volume': False}, 'VERT', {i for i in range(482)})]", options: "" },
    Spec { name: "LaplacianSmoothHighValues", test_object: "testSphereLaplacianSmoothHigh", expected_object: "expectedSphereLaplacianSmoothHigh", operations: "[OperatorSpecEditMode('vertices_smooth_laplacian', {'preserve_volume': False, 'repeat': 100, 'lambda_factor': 10.0}, 'VERT', {i for i in range(482)})]", options: "" },
    Spec { name: "LaplacianSmoothBorder", test_object: "testCubeLaplacianSmoothBorder", expected_object: "expectedCubeLaplacianSmoothBorder", operations: "[OperatorSpecEditMode('vertices_smooth_laplacian', {'preserve_volume': False, 'lambda_border': 1.0}, 'VERT', {i for i in range(25)})]", options: "" },
    Spec { name: "LaplacianSmoothHighBorder", test_object: "testCubeLaplacianSmoothHighBorder", expected_object: "expectedCubeLaplacianSmoothHighBorder", operations: "[OperatorSpecEditMode('vertices_smooth_laplacian', {'preserve_volume': False, 'lambda_border': 100.0}, 'VERT', {i for i in range(25)})]", options: "" },
    Spec { name: "LaplacianSmoothPreserveVolume", test_object: "testSphereLaplacianSmoothPreserveVol", expected_object: "expectedSphereLaplacianSmoothPreserveVol", operations: "[OperatorSpecEditMode('vertices_smooth_laplacian', {'preserve_volume': True}, 'VERT', {i for i in range(482)})]", options: "" },
    Spec { name: "WireFrameDefault", test_object: "testCubeWireframeDefault", expected_object: "expectedCubeWireframeDefault", operations: "[OperatorSpecEditMode('wireframe', {}, 'FACE', {i for i in range(6)})]", options: "" },
    Spec { name: "WireFrameAlt", test_object: "testCubeWireframeAlt", expected_object: "expectedCubeWireframeAlt", operations: "[OperatorSpecEditMode('wireframe', {'use_boundary': False, 'use_even_offset': False, 'use_relative_offset': True, 'use_replace': False, 'thickness': 0.3, 'offset': 0.3, 'use_crease': True, 'crease_weight': 0.01}, 'FACE', {i for i in range(6)})]", options: "" },
];

pub fn main_mode(argv: &[String]) -> Option<(&'static str, Option<String>)> {
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--run-all-tests" => return Some(("all", None)),
            "--run-test" => return Some(("one", argv.get(i + 1).cloned())),
            _ => i += 1,
        }
    }
    None
}
/// RunTest requires unique names; duplicates would raise before running.
pub fn duplicate_names() -> Vec<&'static str> {
    let mut seen = std::collections::BTreeSet::new();
    TESTS.iter().filter(|t| !seen.insert(t.name)).map(|t| t.name).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_operator_cases_present_and_unique() {
        assert_eq!(TESTS.len(), 105);
        assert!(duplicate_names().is_empty());
        assert!(TESTS.iter().all(|t| t.operations.contains("OperatorSpec")
            || t.operations.contains("ModifierSpec")));
    }
    #[test] fn monkey_loop_sets() {
        assert_eq!(MONKEY_LOOP_VERT.len(), 27);
        assert_eq!(MONKEY_LOOP_EDGE.len(), 26);
        assert!(MONKEY_LOOP_VERT.contains(&68));
    }
    #[test] fn known_cases_keep_parameters() {
        let bisect = TESTS.iter().find(|t| t.name == "CubeBisect").unwrap();
        assert_eq!(bisect.test_object, "testCubeBisect");
        assert!(bisect.operations.contains("bisect"));
        assert!(bisect.operations.contains("plane_no"));
        let decimate = TESTS.iter().find(|t| t.name == "MonkeyDecimate").unwrap();
        assert!(decimate.operations.contains("0.1"));
    }
    #[test] fn cli_modes() {
        assert_eq!(main_mode(&["--run-all-tests".into()]).unwrap().0, "all");
        assert_eq!(main_mode(&["--run-test".into(), "CubeBisect".into()])
            .unwrap().1.as_deref(), Some("CubeBisect"));
    }
}
