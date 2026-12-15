# Build ledger

Build phase ordered 2026-12-15 ("start the build phase — blenlib first,
with the CI ledger"), after 100% of the code was written (11,782/11,782
files, 0 stubs; see `docs/WAVES.md`). GitHub Actions CI is the only judge —
nothing is built locally. Progress is a number going down: the compiler
error count per module, recorded after every CI run. A module is done only
when its `cargo check` and then `cargo test` jobs are green in CI;
`written-partial` files are completed inside their module's turn and
verified by that green check, never ahead of it.

## Module order

blenlib -> makesdna -> makesrna -> blenkernel -> bmesh ->
depsgraph/geometry/functions -> modifiers/animrig -> nodes ->
draw/gpu -> compositor/sequencer/io/imbuf -> editors/windowmanager ->
python/asset_system/freestyle -> intern/* -> extern/* ->
scripts/tests/build_files/doc/tools/release remainder.

Each module is wired as an isolated crate under `crates/<module>/` whose
generated `src/lib.rs` (tools/gen_crate_modules.py) declares every mirror
file as its own namespaced module via `#[path]`, so self-contained
duplicate types do not collide during measurement and fixing.

## blenlib (517 files)

| Date | Commit | CI run | Command | Errors | Warnings | Files w/ errors | Verdict |
|---|---|---|---|---|---|---|---|
| 2026-12-15 | 19febe80 | 49560328522 | cargo check | **1024 (baseline)** | 0 | 237 | failure — 1021× E0753 (`//!` inner doc comments mid-file), 3 other |
| 2026-12-15 | d3dc18c5 | 49560528799 | cargo check | **3** | 0 | 3 | failure — mechanical `//!`->`//` in 517 files cleared 1021; 3 syntax errors remain (all in tests/) |
| 2026-12-15 | 1f42ebe2 | 49560735364 | cargo check | **4** | 0 | 4 | failure — parse errors were masking more: 3 uncommented prose lines + unclosed delimiter |
| 2026-12-15 | 1f35a173 | 49560935819 | cargo check | **20** | 19 | 7 | failure — syntax clean, semantic errors surface (orphan impls, RefCell !Sync, macro token mixup, …) |
| 2026-12-15 | 70bb7f0b | 49561188882 | cargo check | **124** | 28 | 44 | failure — next layer surfaces (E0369 divide T/T ×25, borrow errors, trait bounds…); ci_check now lists every file + compact errors for fixer partitioning |
| 2026-12-15 | b83f49a3 | 49562044184 | cargo check | **3** | 28 | 1 | failure — 124->3; all in BLI_any_hh (CloneAny trait-object receivers) |
| 2026-12-15 | 0919f6f2 | 49562319910 | cargo check | **0** | 32 | 0 | **SUCCESS — blenlib check green** (1024 baseline -> 0) |
| 2026-12-15 | 7f19cb66 | 49562563355 | cargo test | **417 (test baseline)** | 67 | 20 | failure — check step green in same run; test-compile errors (E0015 const ×234 in mesh_intersect_test, E0423 type-alias constructors ×90, $crate macro paths, …) |
| 2026-12-15 | 87db65e2 | 49563329899 | cargo test | 0 compile errors; **test binary SIGABRT** | 72 | 0 | failure — 2,523 tests compiled; misaligned MemHead write in RawAllocator (alignment=1) aborted the binary, masking all other results |
| 2026-12-15 | 4aefa623 | 49563680027 | cargo test (debug) | — | | | **cancelled by coordinator after >12m** with no test output: either a hanging test or debug-profile slowness (100M-iteration half tests etc.). Test step switched to `--release` + 25m timeout + `--nocapture` so the next run identifies where it stalls |
| 2026-12-15 | 999a0c51 | 49566449880 | cargo test (release) | — | | | **cancelled after >10m**, still no output (python buffering hid progress). Test steps split by module group (root/intern/test-files), 8m timeout each, `python3 -u` |
| 2026-12-15 | ee153cb3 | 49568753912 | cargo test root group | 14 failed / 333 passed (347) | 72 | 14 files | failure — root group finishes in 0.03s, so the hang is in intern or test-files group (skipped after failure; steps now `if: !cancelled()`). Real bugs: bit_span OOB, generic_pointer/value_map type check, index_mask ops, math_color whitepoint unwrap, geom projection planes, matrix determinant/euler, mesh_boolean union count, polyfill concave area, system queries, unique_sorted_indices range, vector append/insert, vector_list OOB |
| 2026-12-15 | 1fc7b3e5 | 49569987104 | cargo test all groups | root 346/347, intern 268/283, test-files timeout 8m | 72 | | failure — hang identified: tests__bli_delaunay_2d_test_cc random_poly tests (>60s, 4 tests); 881 tests ok before timeout. Remaining failures: unique_sorted_indices split assert, 15 intern, color x4, convexhull x3, delaunay overlap, array copy_assignment |
| 2026-12-15 | e876cd33 | 49573862919 | cargo test | 4 compile errors, 1 file | 70 | 1 | failure — delaunay subject: `.sign()` vs sign field, borrow in gcd shift; check green |
| 2026-12-15 | 4c9e2005 | 49574205371 | cargo test | root 347/347, intern 283/283, test-files 1812/1839 (54 ignored, 24.3s) | 74 | | failure — delaunay hang fixed; 27 failures in test-files: matrix x6, interp x5, rotation_types x4, delaunay two_face2 x2, index_mask_expression x2, math_base x2, ghash, math_color, math_geom_hh, math_rotation, task_graph, unique_sorted_indices |
| 2026-12-15 | 14cc210a | 49575790448 | cargo test | 5 compile errors, 2 files | 70 | 2 | failure — test fn names shadow subject fns (math_color), ghash borrow in drain loop; check green |
| 2026-12-15 | 900afc8d | 49576246356 | cargo check + test | 0 errors | 33/74 | 0 | **success — blenlib GREEN: check 0, tests 347+283+1839=2469 passed, 54 ignored** |

## makesdna (114 files, source/blender/makesdna)

Wired 2026-12-15 after blenlib green. Pre-wiring: 1,136 `//!` lines and 83 mid-file `#![allow]` inner attributes converted to comments (tools/fix_inner_doc.py). Isolated crate `crates/makesdna`.

| Date | Commit | CI run | Command | Errors | Warnings | Files | Verdict |
|---|---|---|---|---|---|---|---|
| 2026-12-15 | bf553905 | 49576967820 | cargo check | 1113 | 60 | 46 | baseline — bitorassign naming 596, large-array Default 81, c_void Clone/Eq, enum discriminants, const ops |
| 2026-12-15 | 6db740f4 | 49577510643 | cargo check | 818 | 60 | 68 | failure — derive removal cascaded into parent structs; manual Clone/PartialEq for c_void structs instead |
| 2026-12-15 | 86464260 | 49578105712 | cargo check | 393 | 60 | 47 | failure — semantic layer: matches! patterns, const flag OR, C++ float suffix/value-init leaks, enum aliases, Clone field drops |
| 2026-12-15 | a37f73fa | 49579731578 | cargo check | 7 | 45 | 4 | failure — last layer: conflicting PartialEq, const OR, ptr eq, vec arity; test-compile 18/6 incl. UI_SCALE_FAC macros |
| 2026-12-15 | e3ff975a | 49580297656 | cargo check | 4 | 45 | 2 | failure — match/&& precedence in generated eq; SolidLight col/spec arity |
| 2026-12-15 | 7416fba5 | 49580880743 | cargo check + test | 0 | 52/104 | 0 | **success — makesdna GREEN: check 0, tests 273+7=280 passed** |

## makesrna (142 files, source/blender/makesrna)

Wired 2026-12-15 after makesdna green. Pre-wiring: 963 `//!`/`#![` lines converted to comments. Isolated crate `crates/makesrna` (rna_modifier_cc.rs 1.3 MB data-heavy file inside).

| Date | Commit | CI run | Command | Errors | Warnings | Files | Verdict |
|---|---|---|---|---|---|---|---|
| 2026-12-15 | 1337f636 | 49581433680 | cargo check | 47 | 18 | 29 | baseline — template lifetime errors (enum_by_identifier, properties_of), match-arm expressions in makesrna_cc |
| 2026-12-15 | 7d302559 | 49582008984 | cargo check | 2 | 38 | 2 | failure — 1<<31 enum values overflow i32; test-compile 9/4 (fn shadow, temporary) |
| 2026-12-15 | ba1ab9e7 | 49582660386 | cargo check + test | 0 check; 15 test failures | 38/76 | 14 | failure — intern 654 passed/15 failed, root 34 passed |
| 2026-12-15 | 3a21e07f | 49583582071 | cargo check + test | 0 | 38/76 | 0 | **success — makesrna GREEN: check 0, tests 34+669=703 passed** |

## blenkernel (598 files, source/blender/blenkernel)

Wired 2026-12-15 after makesrna green. Pre-wiring: 3,340 `//!`/`#![` lines converted to comments, 1 prose header line fixed. Isolated crate `crates/blenkernel`.

| Date | Commit | CI run | Command | Errors | Warnings | Files | Verdict |
|---|---|---|---|---|---|---|---|
| 2026-12-15 | 370571bd | 49584428112 | cargo check | 105 | 11 | 60 | baseline — borrow/lifetime/derive layer, no mechanical mass errors |
| 2026-12-15 | 69e5f2fe | 49585711249 | cargo check | 2 | 11 | 2 | failure — temporary borrow, token drop; test-compile 12/7 |
| 2026-12-15 | 90fc146c | 49586692688 | cargo check + test | 0 check; 55 test failures | 11/22 | 41 | failure — root 255/5, intern 1498/50 |
| 2026-12-15 | 8f32df0c | 49588787906 | cargo check + test | 0 | 11/22 | 0 | **success — blenkernel GREEN: check 0, tests 260+1548=1808 passed** |

## bmesh (150 files, source/blender/bmesh)

Wired 2026-12-15 after blenkernel green. Isolated crate `crates/bmesh`.

| Date | Commit | CI run | Command | Errors | Warnings | Files | Verdict |
|---|---|---|---|---|---|---|---|
| 2026-12-15 | 81b2cd21 | 49589704376 | cargo check | 47 | 3 | 15 | baseline — missing BMO slot subtype consts 26, borrow/index layer |
| 2026-12-15 | bafaf8e1 | 49591244975 | cargo check | 0 | 3 | 0 | check green; test-compile 6 errors/5 files (debug_assertions gates vs release tests) |
| 2026-12-15 | 3f02006f | 49592307629 | cargo check + test | 0 check; 35 test failures | 3/6 | 23 | failure — main 197/22, rest 149/13 |
| 2026-12-15 | 46e14f93 | 49594528372 | cargo check + test | 0 | 3/6 | 0 | **success — bmesh GREEN: check 0, tests 219+162=381 passed** |

## depsgraph (129 files, source/blender/depsgraph)

Wired 2026-12-15 after bmesh green. Isolated crate `crates/depsgraph`.

| Date | Commit | CI run | Command | Errors | Warnings | Files | Verdict |
|---|---|---|---|---|---|---|---|

## geometry (125 files, source/blender/geometry)

Wired 2026-12-15 after bmesh green. Isolated crate `crates/geometry`.

| Date | Commit | CI run | Command | Errors | Warnings | Files | Verdict |
|---|---|---|---|---|---|---|---|

## functions (44 files, source/blender/functions)

Wired 2026-12-15 after bmesh green. Isolated crate `crates/functions`.

| Date | Commit | CI run | Command | Errors | Warnings | Files | Verdict |
|---|---|---|---|---|---|---|---|
| 2026-12-15 | f2f62e8f | 49595399539 | cargo check | depsgraph 1, geometry 1, functions 7 | 0 | 1/1/4 | baselines — tiny; test-compile depsgraph 8, geometry 2, functions 18 |
| 2026-12-15 | 15e5ecfd | 49596847527 | cargo check + test | depsgraph 0/3 fail, functions 0/4 fail, geometry 26 | 0 | 9 | failure — geometry parse layer x<- spacing; depsgraph/functions test failures |
| 2026-12-15 | a8d5df0f | 49598379201 | cargo check + test | depsgraph GREEN 257, functions GREEN 87, geometry 0 check/13 fail | 4/8 | 0 | failure — geometry test failures only |
| 2026-12-15 | c9acf5a5 | 49599601397 | cargo check + test | 0 | 4/8 | 0 | **success — geometry GREEN: check 0, tests 80+97=177 passed (depsgraph/functions stay green)** |

## modifiers (109 files, source/blender/modifiers)

Wired 2026-12-15 after geometry green. Isolated crate `crates/modifiers`.

| Date | Commit | CI run | Command | Errors | Warnings | Files | Verdict |
|---|---|---|---|---|---|---|---|

## animrig (53 files, source/blender/animrig)

Wired 2026-12-15 after geometry green. Isolated crate `crates/animrig`.

| Date | Commit | CI run | Command | Errors | Warnings | Files | Verdict |
|---|---|---|---|---|---|---|---|
| 2026-12-15 | c8aca8e2 | 49600400133 | cargo check + test | modifiers check 2, animrig check 1; test-compile modifiers 4, animrig 16 | 0 | 2/1 | baselines — tiny; deref/borrow/match-arms/test-shadow |
| 2026-12-15 | 91c0ec1e | 49601986548 | cargo check + test | check 0/0; modifiers tests 259 pass/10 fail, animrig 211 pass/6 fail, bmesh 1 flaky fail (fills_two_disconnected_loops, was green twice) | 0 | 0 | failure — test failures only; earlier modules stay green except bmesh flake |
| 2026-12-15 | 5cfdb453 | 49603311647 | cargo check + test | animrig GREEN 29+188=217, bmesh green again 219+162; modifiers check 2 errors/1 file (closure borrow lineart_cpu), test-compile 4 | 0 | 1 | failure — modifiers compile only |

## nodes (738 files, source/blender/nodes)

Wired 2026-12-15 after animrig green (modifiers borrow fix in same push). Isolated crate `crates/nodes`.

| Date | Commit | CI run | Command | Errors | Warnings | Files | Verdict |
|---|---|---|---|---|---|---|---|
| 2026-12-15 | fb49edc9 | 49604401297 | cargo check + test | modifiers GREEN 8+261=269, animrig stays green; nodes baseline check 87 errors/83 files, test-compile 176/84 | 1 | 83 | failure — nodes baseline: 61x SocketDecl Eq template, 9x stray-v fragments, ~17 singles |
| 2026-12-15 | 6b2c93e6 | 49605318670 | cargo check + test | nodes check 0 (87->0); test-compile 1 error/1 file (test borrow gizmos) | 3 | 1 | failure — test-compile only |
| 2026-12-15 | abbddf60 | 49606357857 | cargo check + test | nodes check 0; tests 1525 pass/12 fail (composite 6, root 4, geometry 1, shader 1; function+texture green) | 4 | 0 | failure — nodes test failures only |
| 2026-12-15 | 6d6f9bfd | 49607448347 | cargo check + test | 0 | 2 | 0 | **success — nodes GREEN: check 0, tests 270+160+65+798+186+58=1537 passed; all 11 modules green** |

## draw (565 files, source/blender/draw) + gpu (705 files, source/blender/gpu)

Wired 2026-12-15 after nodes green. Isolated crates `crates/draw` (564 modules; 3.7 MB eevee_lut isolated in `crates/draw-eevee-lut`) and `crates/gpu`.

| Date | Commit | CI run | Command | Errors | Warnings | Files | Verdict |
|---|---|---|---|---|---|---|---|
| 2026-12-15 | 519ef360 | 49608358481 | cargo check + test | draw check 5/5, gpu check 1/1 (all parse); eevee-lut GREEN check 0 test 1; test-compile draw 10, gpu 2 | 0 | 6 | baselines — tiny |
| 2026-12-15 | 7014dcc5 | 49609078151 | cargo check + test | draw check 1/1 (raw string), gpu check 90/28 (parse fix unmasked layer); test-compile draw 2, gpu 189/33 | 5 | 29 | failure |
| 2026-12-15 | fe564667 | 49610360992 | cargo check + test | gpu check 0 (90->0), test-compile 1/1; draw check 1/1 raw-string (rustc parse-abort masks siblings: 25 reversed terminators found+fixed mechanically) | 5 | 2 | failure |
| 2026-12-16 | 512c6313 | 49611173179 | cargo check + test | draw check 10/8; gpu check 0, root 71 + intern 135 green, backends 6 test failures (shader_tool/shaders steps skipped after backend failure) | 19 | 8 | failure |
| 2026-12-16 | 6b615d14 | 49612593203 | cargo check + test | draw check 0, tests 1030 pass/23 fail; gpu check 0, root+intern green, backends 378/380 then timeout — 2 hanging gl_state tests | 19 | 0 | failure |
| 2026-12-16 | 427f3a35 | 49614100155 | cargo check + test | draw 1052 pass/1 fail; gpu backends GREEN 380 (hang fixed), shader_tool 236/16, shaders 1016/5 | 19 | 0 | failure |
| 2026-12-16 | cbee4997 | 49615077230 | cargo check + test | draw GREEN 7+638+408=1053 (+lut 1); gpu shader_tool 248/4, shaders 1018/3 (4 distinct files) | 19 | 0 | failure — gpu shader_tool only |
| 2026-12-16 | f95840f2 | 49616218181 | cargo check + test | 0 | 19/5 | 0 | **success — draw GREEN 1053+lut1, gpu GREEN 71+135+380+252+1021=1859; 13 modules green** |

## compositor (375) + sequencer (97) + io (350) + imbuf (156)

Wired 2026-12-16 after draw+gpu green. Isolated crates per module.

| Date | Commit | CI run | Command | Errors | Warnings | Files | Verdict |
|---|---|---|---|---|---|---|---|
| 2026-12-16 | b966a0c6 | 49617059335 | cargo check + test | baselines: compositor 1/1, sequencer 2/2, io 14/7, imbuf 10/9 | 1 | 19 | failure |
| 2026-12-16 | 8750da73 | 49618035126 | cargo check + test | compositor check 0 tests 502/5, imbuf check 0 tests 299/11, io check 0 test-compile 2/2, sequencer check 5/5 | 1 | 7 | failure |
| 2026-12-16 | 6a503474 | 49619487384 | cargo check + test | **compositor GREEN 507, imbuf GREEN 310**; sequencer check 0 tests 199/4, io check 0 tests 493/12, blenlib ustring flake 1 | 1 | 17 | failure |
| 2026-12-16 | 7be5d170 | 49621344632 | cargo check + test | **ALL GREEN: compositor 507, sequencer 203, io 505, imbuf 310; overall CI success, 17 modules green** | 0 | 0 | success |

## editors (1250) + windowmanager (81)

Wired 2026-12-16 after compositor/sequencer/io/imbuf green (17 modules).
Isolated crates per module.

| Date | Commit | CI run | Command | Errors | Warnings | Files | Verdict |
|---|---|---|---|---|---|---|---|
| 2026-12-16 | dadeb94c | 49622440106 | cargo check + test | baselines: editors check 4/3 test-compile 8/3, windowmanager check 12/8 test-compile 24/8 | 152 | 11 | failure |
| 2026-12-16 | c672f5a0 | 49623538666 | cargo check + test | editors check 1/1 parse, windowmanager check 0 tests 271/8 | 153 | 8 | failure |
| 2026-12-16 | 820cc369 | 49624568907 | cargo check + test | **windowmanager GREEN 279**; editors check 1/1 parse (masked layer) | 153 | 1 | failure |
| 2026-12-16 | 7a674e2b | 49625626126 | cargo check + test | editors check 1/1 parse (mask_select extra brace x2) | 0 | 1 | failure |
| 2026-12-16 | f118b979 | 49626617545 | cargo check + test | editors check 1/1 parse (mask_shapekey); delimiter scan found 1 more masked file | 0 | 2 | failure |
| 2026-12-16 | b1b15f51 | 49627658453 | cargo check + test | editors check 125/58 semantic layer, test-compile 134/59 | 7 | 59 | failure |
| 2026-12-16 | f7e24a0d | 49629195544 | cargo check + test | editors check 3/3, test-compile 24/15 | 10 | 15 | failure |
| 2026-12-16 | 10220c88 | 49630202715 | cargo check + test | editors check 1/1 dangerous_implicit_autorefs, test-compile 2/1 | 18 | 1 | failure |
| 2026-12-16 | bc9b5a2c | 49631146537 | cargo check + test | editors check 1/1 autoref persists via Vec index, test-compile 2/1 | 18 | 1 | failure |
