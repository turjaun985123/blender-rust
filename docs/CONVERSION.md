# Proposed conversion plan

Status: **scaffold only, 0% converted.** This document is the proposed order
of work for converting the mirrored stubs into real Rust, wave by wave. It is
a plan, not a claim that any of it exists yet.

Standing order (2026-12-15): **write-only mode** — "no build untill write
100% of codes", "but push continuous". Code is written file by file and
pushed continuously as waves complete; nothing is built and no CI runs until
100% of the code is written. Everything is unverified until then.

## Principles

- Convert bottom-up: low-level libraries first, editors and UI last, so each
  wave builds on already-converted foundations.
- One module per wave. A wave wires that module's stubs into the crate tree,
  replaces `STATUS = "stub"` with real implementations, and updates
  `docs/scaffold-stats.json` converted counts honestly — a file counts as
  converted only when its behavior is implemented and tested, not when its
  stub is renamed.
- Behavior parity is proven against upstream tests where they exist
  (`tests/` mirror), not assumed.
- License stays GPL-3.0, matching Blender as a whole.

## Proposed wave order

1. **`source/blender/blenlib`** — foundational containers, math, strings,
   threading helpers. Everything else depends on this.
2. **`source/blender/bmesh`** — the mesh data structure and operators.
3. **`source/blender/blenkernel`** — core data types (DNA/RNA-facing kernel):
   objects, meshes, materials, animation data.
4. **`source/blender/depsgraph`** — dependency graph evaluation.
5. **`source/blender/draw` + `source/blender/gpu`** — viewport drawing and
   the GPU abstraction (wgpu is the natural Rust backend).
6. **`source/blender/editors`** — operators and editor logic (mesh edit,
   sculpt, UV, animation editors, …).
7. **`source/blender/nodes` + `source/blender/geometry`** — Geometry Nodes
   and the geometry processing library.
8. **`source/blender/compositor`** — node compositor.
9. **`source/blender/io`** — import/export (glTF, USD, Alembic, FBX, …).
10. **`source/blender/python` + `scripts/`** — the `bpy` API surface and
    bundled Python addons/scripts. Keeping a Python compatibility layer
    (e.g. via PyO3) matters here, because the addon ecosystem is Python.

`intern/` (Cycles, Eevee-adjacent engines, physics, OpenSubdiv glue, …) and
`extern/` (bundled third-party code) convert alongside the waves that need
them, or stay as FFI bindings where a rewrite buys nothing.

## Third-party libraries: FFI vs pure Rust

The precompiled libraries under upstream `lib/linux_x64` (and siblings) are
third-party C/C++ dependencies — FFmpeg, OpenEXR, OpenImageIO, USD, Alembic,
Embree, OpenImageDenoise, OpenSubdiv, OpenVDB, MaterialX, Python, and more.
**They do not need to be converted to Rust.** The pragmatic path is hybrid:

- Keep them as C/C++ libraries and call them from Rust through FFI
  (`bindgen` for C APIs, `cxx` for C++), the same way most large Rust
  applications embed native libraries.
- Replace a dependency with a pure-Rust crate only where an equal-quality
  one exists (image codecs, compression, fonts are the easy wins).
- For USD, Alembic, OpenVDB, Embree, OpenImageDenoise, OSL and MaterialX
  there is currently no equal pure-Rust replacement; FFI (or dropping the
  feature) is the honest option, and pretending otherwise would stall the
  conversion.

"Pure Rust" is therefore a per-dependency decision, not a precondition. The
conversion target is Blender's own code (`source/`, `intern/`, `scripts/`);
the dependency layer is linked, not rewritten.

## Honest scope note

Blender is roughly 3.3 million lines of real code (C++, Python, headers;
excluding translations) built over decades. A faithful conversion is a
multi-year, many-contributor effort. This scaffold exists so that effort can
be tracked file by file against the complete upstream map — starting from an
honest 0%.
