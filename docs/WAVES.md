# Conversion waves ledger

Standing orders (2026-12-15): "no build untill write 100% of codes",
"but push continuous", "kno thama thama thami nai sudhu push hobe eke eke
end to end" — write-only, no build/CI, push continuously, no stopping
between waves. Everything below is **written, unverified**. A file counts
only when its stub is replaced by a real implementation
(`STATUS = "written"`), or `"written-partial"` with named omissions.
Template/fake filler counts zero.

Total code files: **11,782**. Wave 1 (blenlib) detail: `docs/WAVE1.md`.

| Module | Written | Written-partial | Stub left | Rust lines | Batch commits |
|---|---:|---:|---:|---:|---|
| source/blender/blenlib (Wave 1) | 303 | 214 | 0 | 139,045 | see WAVE1.md |
| source/blender/bmesh (Wave 2) | 69 | 81 | 0 | 67,001 | b10 `0e8f1cf3`, b1 `de191899`, b5 `b5b91cc1`, b3 `289628af`, b7 `a7bc6580`, b8 `0ec32f6b`, b6 `03dc3f03`, b4 `b77516a9`, b9 `cf1544bf`, b2 log/marking/mesh/normals — bmesh complete |


| source/blender/blenkernel (Wave 3) | 121 | 477 | 0 | 262,523 | BK9 `f05eba9f`, BK4 `99ec2eb9`, BK5 `c7c45fec`, BK6 `73e12915`, BK3 geometry/grease-pencil/image/lib headers, BK7 action/anim intern, BK10 project/blendfile/boids/bpath, BK2 collection/curve/customdata headers, BK1 action/attribute/bake headers, BK8 annotations/armature/asset, BK15 curves, BK17 displist/dynamicpaint, BK12 collection/collision/color, BK14 cryptomatte/curve, BK11 brush/bvh/camera/cloth, BK16 customdata/data-transfer/deform, BK19 fluid/freestyle/geometry-components, BK18 editmesh/effect/fcurve, BK13 constraint/context/crazyspace, BK20 geometry-fields/set/grease-pencil, BK27 mask/material/mball/mesh-attrs, BK24 layer/lib-id, BK25 lib-override/query/remap/library, BK22 idprop/image, BK21 grease-pencil/icons/idprop, BK23 image/instances/key/lattice, BK30 modifier/movieclip/multires, BK28 mesh, BK29 mesh-mapping/mirror/normals/remap/validate, BK31 nla/node, BK34 ocean/outliner/packedfile/paint, BK35 particle, BK37 pbvh, BK32 node-runtime/socket/tree, BK39 rigidbody/scene/screen/shader-fx, BK33 node-zones/object, BK26 light/main/mask, BK40 shrinkwrap/softbody, BK38 pointcache/pointcloud/preferences/report, BK36 particle-system/path-templates/pbvh-bmesh, BK45 volume/workspace/world, BK41 sound/speaker/studiolight/subdiv, BK42 subdiv/text/texture/tracking-auto, BK44 unit/uvproject/vfont/volume, BK43 tracking/type-conversions/undo |

| source/blender/makesdna (Wave 4) | 71 | 43 | 0 | 107,100 | MD1 DNA ID/action/anim/armature/brush/camera, MD3 DNA meshdata/modifier/node/object, MD2 DNA curve/fluid/grease-pencil/image/mesh, MD5 DNA space/theme/userdef/view3d/wm, MD6 dna_genfile/parse/makesdna, MD4 DNA object/particle/scene/screen/sequence |

| source/blender/makesrna (Wave 5) | 17 | 125 | 0 | 210,163 | MR2 rna_ID/rna_access, MR1 RNA headers/makesrna, MR3 rna action/animation/armature-api, MR4 rna armature/asset/attribute/boid, MR7 rna define/depsgraph/dynamicpaint, MR5 rna brush/camera/cloth/collection, MR6 rna color/constraint/curve, MR11 rna mesh/meta, MR10 rna main/mask/material/mesh-api, MR9 rna image/key/lattice/light/linestyle, MR14 rna space/text/texture/tracking/ui-api, MR16 rna_scene, MR8 fcurve/fluid/grease-pencil/image-api, MR15 screen/sculpt/sequencer/shader/sound/space-api, MR13 ui/usd/userdef/vfont/volume, MR18 object/object-force/packedfile/palette/particle, MR19 nodes-geometry/shader/texture/nodetree/object-api, MR12 wm/workspace/world/xr/cleaner, MR17 path/pointcloud/pose/render/rigidbody/rna/scene-api, MR20 modifier/movieclip/nla/node-socket/interface/compositor/function |

| source/blender/nodes (Wave 10) | 407 | 331 | 0 | 188,460 | NOD1 shader-tex/vector/volume + texture nodes, NOD2 shader bsdf..tangent, NOD3 intern/shader-materialx/bsdf, NOD4 node_declaration/exec/socket, NOD5 geometry_nodes zones/lazy_function, NOD6, NOD7, NOD8, NOD9, NOD10, NOD11, nodes, nodes, nodes, nodes, NOD16, NOD17 |

| source/blender/modifiers (Wave 8) | 48 | 61 | 0 | 20,769 | MOD1 wireframe + lineart, MOD2 solidify..weld, MOD3 nodes/ocean/shrinkwrap/solidify, MOD4 grease_pencil/hook/lineart/multires, MOD5 displace/grease_pencil, MOD6 armature/array/bevel/boolean (module complete) |

| source/blender/depsgraph (Wave 6) | 84 | 45 | 0 | 26,076 | DG3 cmake/headers/builder, DG1 node/eval/query/tag/light/physics, DG2 builder-relations/pipeline/debug |

| source/blender/geometry (Wave 7) | 61 | 64 | 0 | 16,093 | GEO1 uv/volume/tests/xpbd, GEO2 mesh/curves/instances, GEO3 mesh bevel/boolean/primitives, GEO4 headers/curves (module complete) |

| source/blender/functions (Wave 7) | 9 | 35 | 0 | 13,472 | FN1 multi-function/field/lazy-function, FN2 field/lazy/multi-function (functions complete) |

| source/blender/gpu (Wave 12) | 213 | 492 | 0 | 161,148 | GPU1 vulkan ray-tracing..work-in-flight, GPU2 vulkan context..query, GPU3 vulkan render_graph/common, GPU4 tests/render_graph nodes, GPU5 material/nodes/python shaders, GPU6 shaders/material, GPU7 shaders common/compat, GPU8 shader_tool tests/common shaders, GPU9 shader_tool preprocessor/processor, GPU10, GPU11, GPU12, gpu, gpu, gpu, gpu, GPU17, GPU19, GPU18 |

| source/blender/compositor (Wave 15) | 251 | 124 | 0 | 100,596 | COM1 shaders/infos/library/utilities, COM2 intern/shaders, COM3 algorithms/cached_resources/intern, COM4 algorithms/headers (module complete) |

| source/blender/animrig (Wave 9) | 14 | 39 | 0 | 19,033 | ANIM1 animdata/bone-collections/evaluation/keyframing/nla/pose, ANIM2 action/animdata (animrig complete) |

| source/blender/sequencer (Wave 16) | 21 | 76 | 0 | 21,466 | SEQ1 render/scene-strip/sequencer/sound/strip-*, SEQ2 cache/effects/modifiers/proxy, SEQ3 headers/cache (module complete) |

| source/blender/editors (Wave 13) | 416 | 834 | 0 | 322,695 | ED1 uvedit select/smart-stitch/unwrap, ED3 transform-orientations/snap/undo/util, ED4 transform modes/ops, ED2 util/uvedit, ED10 view3d edit/gizmo/header/iterators/navigate, ED6 transform-convert, ED7 transform core/constraints/convert, ED11 space_view3d/buttons/camera/cursor/draw/dropboxes, ED8 view3d select/snap/utils/view/vr, ED14 space_sequencer/spreadsheet, ED15 sequencer edit/modifier/ops/preview/proxy/retiming/scopes, ED13 spreadsheet/statusbar/text, ED9 view3d navigate/ops/placement/project, ED17 space_outliner tree, ED22 space_image/space_info/space_nla, ED5 transform convert/gizmo/modes, ED12 space_text/topbar/userpref/view3d, ED19 space_node/outliner, ED20 space_node draw/edit/group/ops, ED18 outliner draw/edit/select/sync, ED21 space_nla/space_node add/copy, ED23 space_graph/space_image, ED25 space_file/space_graph, ED24 space_graph edit/select/view, ED16 outliner tree/space_project/script/sequencer, ED26 space_file, ED27 space_clip/console/file, ED28 space_buttons/space_clip, ED29 space_action/space_buttons, ED30 sculpt_paint paint/sound, ED31 sculpt_paint mesh sculpt, ED32, ED33 (10 sculpt mesh), ED34, ED35, ED36, ED37, editors, editors, editors, editors, ED42, ED43, ED44, ED45, ED46, ED47, ED48, ED49, ED50, ED51, ED52, editors ED53, editors ED54, editors ED55, editors ED56, editors ED57, editors ED58, editors ED59, editors ED60, editors ED62, editors ED64, editors ED63, editors ED65, editors ED61, editors ED67, editors ED68, editors ED70, editors ED77, editors ED69, editors ED74, editors ED72, editors ED71, ED74 (9 files), ED73 (12 files), ED76 (6 files), ED75 (14 files), ED66 (13 files) |

| source/blender/asset_system (Wave 20) | 13 | 34 | 0 | 18,200 | AST1 catalog/library/remote/tests, AST2 asset catalog (asset_system complete) |

| source/blender/python (Wave 19) | 24 | 185 | 0 | 28,410 | PY1 mathutils/rna-dump, PY2 bpy/mathutils, PY3 bpy_rna core, PY4 bpy_operator/props/callback, PY5 bpy_app/handlers/msgbus, PY6 gpu_py/bpy_app, PY7 (28 generic/gpu_py), PY8 (18 bmesh_py), PY9 |

| scripts (Wave 25) | 212 | 619 | 0 | 267,678 | SCR1 bl_ui/keyingsets/nodeitems/templates, SCR2 bl_ui time/toolsystem/topbar/userpref, SCR3 bl_ui space_*, SCR4 bl_ui properties/space_clip, SCR5 bl_ui properties, SCR6 bl_ui properties_data/node_add, SCR7, SCR8, SCR9, SCR10, SCR11, scripts, scripts, SCR14, SCR15, SCR16, SCR17, SCR18, SCR19, SCR20, scripts SCR22, scripts SCR21, scripts SCR23, scripts SCR24, scripts SCR26, scripts SCR25, scripts SCR27 |

| extern (Wave 24) | 658 | 636 | 0 | 229,534 | EXT1 wcwidth/wintab/xdnd/xxhash, EXT2 vulkan-memory-allocator/wcwidth-cmake, EXT3 ufbx/volk/vma-cmake, EXT4 ufbx_c, EXT5 toml11, EXT6 rangetree/renderdoc/tinygltf, EXT7 quadriflow/rangetree, EXT8, EXT9, EXT10, EXT11, EXT12, extern, extern, extern, extern, EXT17, EXT18, EXT19, EXT20, EXT21, EXT22, EXT23, EXT24, EXT27, EXT25, EXT26, EXT28, extern EXT30, extern EXT29, extern EXT31, extern EXT33, extern EXT32, extern EXT34, extern EXT35, extern EXT37, extern EXT36, extern EXT38, extern EXT41, extern EXT40, extern EXT39, extern EXT42, extern EXT47, extern EXT43, extern EXT46, extern EXT45, extern EXT44, extern EXT49, extern EXT48, extern EXT51, extern EXT52, EXT50 (107 files) |

| intern/cycles (Wave 22) | 512 | 427 | 0 | 147,708 | CYC1 util md5..xml, CYC2 util hash..math, CYC3 subd/test/util, CYC4 scene/session/subd, CYC5 shader_nodes/stats, CYC6 scene object/shader/graph, CYC7 scene hair/image/light/mesh, CYC8, CYC9, CYC10, CYC11, CYC12, intern/cycles, intern/cycles, intern/cycles, CYC16, CYC17, CYC18, CYC19, CYC20, CYC21, CYC22, intern/cycles CYC23, intern/cycles CYC24 |

| source/blender/windowmanager (Wave 14) | 27 | 54 | 0 | 35,845 | WM1 ime/message-bus/headers/xr, WM2 platform/playanim/window, WM3 wm_jobs/keymap/operators, WM4 wm_event_system/files/gesture, WM5 gizmo/wm_cursors/dragdrop, WM6 (8, module complete) |

| source/blender/io (Wave 17) | 118 | 232 | 0 | 58,495 | IO1 usd-writers/wavefront-obj, IO2 usd reader/skel/writers, IO3 usd capi/readers, IO4 ply/spz/stl/usd-hydra, IO5 grease_pencil/otio/ply, IO6 alembic/fbx/common, IO7, IO8 (4, module complete) |

| source/blender/draw (Wave 11) | 301 | 264 | 0 | 131,203 | DRW1 shaders/tests, DRW2 view/volume/mesh-extractors/shaders, DRW3 intern manager/pass/pbvh/view, DRW4 intern cache/command/context/manager, DRW5 draw_cache_impl curves/gp/gsplat, DRW6 workbench/draw_cache extract, DRW7 overlay/select/workbench shaders, DRW8 overlay engine/shaders, DRW9 overlay headers, DRW10 gpencil/image/overlay armature, DRW11 (54 eevee shaders/gpencil), DRW12, DRW13, DRW14, DRW15, DRW16, draw |

| source/blender/imbuf (Wave 18) | 61 | 95 | 0 | 22,640 | IMB1 movie/opencolorio/tests, IMB2 rectop..movie_write_audio, IMB3 colormanagement/formats/oiio/openexr, IMB4 colormanagement/cineon/types, IMB5 cmake/cache (imbuf complete) |

| tests (Wave 26) | 118 | 272 | 0 | 136,508 | TST1 view_layer/workbench/utils, TST2 ui_simulate/view_layer, TST3 python tests sculpt/physics, TST4 python tests usd/gltf/mesh, TST5, TST6, TST7, TST8, tests |

| source/blender/freestyle (Wave 21) | 434 | 92 | 0 | 39,017 | FRE1 view_map/winged_edge, FRE2 view_map detectors/iterators, FRE3 stroke/system/view_map, FRE4 python predicates/scene_graph/stroke, FRE5 python UnaryFunction, FRE6 python Interface0D/iterators/shaders, FRE7 python BPy core, FRE8, FRE9 |

| intern/ghost (Wave 23) | 88 | 64 | 0 | 27,727 | GH1 (36 window/XR), GH2, GH3, GH4, GH5, intern/ghost |

| intern/libmv (Wave 23) | 130 | 42 | 0 | 30,925 | LMV1, LMV2, LMV3 |

| intern/mantaflow (Wave 23) | 8 | 2 | 0 | 3,087 | MAN1 |

| intern/itasc (Wave 23) | 66 | 15 | 0 | 28,990 | ITA1, ITA2 (module complete) |

| intern/rigidbody (Wave 23) | 3 | 2 | 0 | 3,881 | RBD1 (module complete) |

| intern/opensubdiv (Wave 23) | 22 | 16 | 0 | 4,917 | OSD1 (module complete) |

| intern/openvdb (Wave 23) | 2 | 2 | 0 | 786 | intern/openvdb |

| intern/mikktspace (Wave 23) | 4 | 1 | 0 | 1,727 | intern/mikktspace |

| intern/dualcon (Wave 23) | 7 | 9 | 0 | 4,143 | intern/dualcon, intern/dualcon |

| intern/clog (Wave 23) | 3 | 0 | 0 | 2,236 | intern/clog |

| intern/sky (Wave 23) | 4 | 4 | 0 | 2,798 | intern/sky |

| intern/iksolver (Wave 23) | 10 | 2 | 0 | 4,146 | intern/iksolver |

| intern/guardedalloc (Wave 23) | 6 | 10 | 0 | 4,747 | intern/guardedalloc |

| intern/slim (Wave 23) | 19 | 3 | 0 | 3,741 | intern/slim |

| intern/memutil (Wave 23) | 7 | 3 | 0 | 2,684 | intern/memutil |

| intern/profile (Wave 23) | 2 | 0 | 0 | 650 | intern/profile |

| intern/uriconvert (Wave 23) | 3 | 0 | 0 | 454 | intern/uriconvert |

| intern/utfconv (Wave 23) | 5 | 0 | 0 | 1,737 | intern/utfconv |

| build_files (Wave 27) | 149 | 69 | 0 | 77,310 | build_files, build_files, build_files |

| intern/libc_compat (Wave 23) | 1 | 1 | 0 | 551 | intern/libc_compat |

| intern/dbus_dynload (Wave 23) | 2 | 4 | 0 | 1,367 | intern/dbus_dynload |

| intern/draco_bridge (Wave 23) | 5 | 2 | 0 | 1,904 | intern/draco_bridge |

| intern/ktx_bridge (Wave 23) | 4 | 3 | 0 | 1,598 | intern/ktx_bridge |

| intern/eigen (Wave 23) | 6 | 4 | 0 | 1,878 | intern/eigen |

| intern/meshoptimizer_bridge (Wave 23) | 4 | 3 | 0 | 1,190 | intern/meshoptimizer_bridge |

| intern/quadriflow (Wave 23) | 2 | 1 | 0 | 719 | intern/quadriflow |

| intern/renderdoc_dynload (Wave 23) | 2 | 1 | 0 | 510 | intern/renderdoc_dynload |

| intern/wayland_dynload (Wave 23) | 6 | 4 | 0 | 1,909 | intern/wayland_dynload |

| source/blender/render (Wave 27) | 10 | 34 | 0 | 11,419 | render, REN2 |

| doc (Wave 27) | 10 | 119 | 0 | 6,299 | doc, doc |

| tools (Wave 27) | 47 | 49 | 0 | 132,765 | tools, TOO2, TOO3, TOO4 |

| release (Wave 27) | 1 | 8 | 0 | 3,935 | release |

| source/blender/simulation (Wave 27) | 5 | 4 | 0 | 5,300 | SRC_simulation |

| source/blender/blenfont (Wave 27) | 4 | 11 | 0 | 4,972 | SRC_blenfont |

| source/blender/blenloader (Wave 27) | 15 | 28 | 0 | 27,232 | SRC_blenloader, SRC_blenloader2, SRC_blenloader3, SRC_blenloader4, SRC_blenloader5, SRC_blenloader6 |

| source/blender/blentranslation (Wave 27) | 12 | 0 | 0 | 3,245 | SRC_blentranslation |

| source/blender/blenloader_core (Wave 27) | 7 | 0 | 0 | 1,613 | SRC_blenloader_core |

| source/blender/ikplugin (Wave 27) | 6 | 2 | 0 | 2,144 | SRC_ikplugin |

| source/blender/blendthumb (Wave 27) | 2 | 7 | 0 | 901 | SRC_blendthumb |

| source/blender/cpucheck (Wave 27) | 0 | 2 | 0 | 150 | SRC_cpucheck |

| source/blender/datatoc (Wave 27) | 1 | 1 | 0 | 116 | SRC_datatoc |

| source/blender/shader_fx (Wave 27) | 3 | 12 | 0 | 987 | SRC_shader_fx |

| root/misc CMakeLists (Wave 27) | 4 | 0 | 0 | 2,965 | ROOT2 (4 files: root, source, source/blender, intern) |

| source/creator (Wave 27) | 3 | 4 | 0 | 6,611 | ROOT1 (7 files) |

Cumulative: 5,283 written (incl. 2 gpu files with `STATUS = "written: <note>"`) + 6,499 written-partial + 0 stub = 11,782 code files, 3,219,844 Rust lines.

**100% written, 2026-12-15.** Clean-tree recount on the final commit: every one of the 11,782 code files carries `STATUS = "written"` or `"written-partial: <named omissions>"`; zero stubs remain. Nothing has been built, tested or run, and there is no CI workflow — per the standing order, the build/wiring phase starts only on the user's word. Files are self-contained (cross-file types duplicated locally); module wiring, dedupe and compile-error fixing are that next phase.
