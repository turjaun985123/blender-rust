# Wave 1 — blenlib code writing ledger

Standing orders (user, 2026-12-15): "no build untill write 100% of codes" +
"but push continuous". Write-only: no build, no CI, zero CI runs until 100%
of code is written. Everything here is **written, unverified**.

Scope: `source/blender/blenlib` — 517 files, 206,166 original lines
(manifest count; upstream Blender main 7d892b4e). Partitioned into 25
thematic batches (~10k original lines each): math 1–5, containers-memory
6–9, string-path-file 10–11, threading-time-system 12, spatial-geometry
13–16, platform-core 17, misc 18–20, tests 21–25.

Status meanings: `written` = public API + core logic implemented in Rust;
`written-partial` = implemented with named omissions in the file;
`stub` = scaffold only. Template/generic filler counts zero.

| Batch | Area | Files | Written | Partial | Rust lines | Commit |
|---|---|---|---|---|---|---|
| 5 | math (small) | 9 | 7 | 2 | 1,298 | 54e7d514 |
| 9 | containers-memory (small) | 45 | 25 | 20 | 3,158 | 9ce3ae4f |
| 6 | containers-memory | 7 | 0 | 7 | 3,225 | 417479a5 |

| 1 | math | 2 | 0 | 2 | 3,145 | 5116e57f |

| 7 | containers-memory | 16 | 3 | 13 | 3,699 | 4a163866 |

| 10 | string-path-file | 9 | 5 | 4 | 5,220 | 839cf36c |

| 3 | math | 12 | 7 | 5 | 4,328 | 2cd2beb0 |

| 2 | math | 6 | 2 | 4 | 6,887 | c73520f1 |

| 4 | math | 45 | 32 | 13 | 4,887 | 0d751b73 |

| 13 | spatial-geometry | 1 | 1 | 0 | 11,401 | 05e1888c |

| 8 | containers-memory | 45 | 42 | 3 | 10,015 | fd3382a7 |

| 20 | misc | 16 | 10 | 6 | 1,406 | fe8c33b0 |

| 17 | platform-core | 27 | 15 | 12 | 3,491 | 15c7c1d9 |

| 15 | spatial-geometry | 6 | 0 | 6 | 3,018 | 5eff07b8 |

| 16 | spatial-geometry | 20 | 5 | 15 | 3,051 | 6281a5a1 |

| 12 | threading-time-system | 37 | 16 | 21 | 6,331 | ba65d71b |

| 14 | spatial-geometry | 3 | 0 | 3 | 4,767 | e631f084 |

| 18 | misc | 22 | 8 | 14 | 6,707 | 916e85e6 |

| 11 | string-path-file | 39 | 26 | 13 | 7,388 | 60508fe8 |

| 19 | misc | 45 | 27 | 18 | 8,115 | ae52bc68 |

| 25 | tests | 25 | 25 | 0 | 2,784 | 5f734669 |

| 24 | tests | 45 | 17 | 28 | 2,200 | 900d16b2 |

| 23 | tests | 21 | 20 | 1 | 10,035 | 75677795 |

| 21 | tests | 4 | 4 | 0 | 11,924 | e5ad1f14 |

| 22 | tests | 10 | 6 | 4 | 10,564 | f5e5a674 |

Cumulative: 303 written + 214 written-partial of 517; 0 stub remaining.
Wave 1 writing complete 2026-12-15: all 517 blenlib files written (303 written + 214 written-partial, 0 stub), 139,045 Rust lines in `source/blender/blenlib/**/*.rs` (including 11,401 lines of SMAA texture data). Written, unverified — no build, no CI, per standing order. Partials carry named omissions in-file (exact-arithmetic fallbacks, allocator/layout internals, TBB/parallel semantics, platform FFI, zstd/gzip codecs, GMP-bounded rationals, noise hash-table identity).
