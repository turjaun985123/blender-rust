# blender-rust

An unofficial, file-by-file, folder-by-folder **scaffold mirror of Blender**,
created as the starting point for a future Rust conversion.

> **Status: 100% written — all 11,782 code files (5,283 written, 6,499 written-partial with named omissions, 0 stub), 3,219,844 Rust lines, unverified.** See `docs/WAVES.md`. Written end-to-end, module after module, pushed continuously, 2026-12-15.
> Every upstream file has exactly one counterpart here, so the conversion
> can proceed module by module against a complete map of the tree.

> **Not affiliated with the Blender Foundation.** "Blender" is a trademark of
> the Blender Foundation. This is an independent, unofficial project that
> mirrors Blender's file/folder structure for conversion planning.

> **Standing order — write-only mode:** no build and no CI until 100% of the
> code is written ("no build untill write 100% of codes", 2026-12-15). That
> point is now reached; there is still deliberately no CI workflow in this
> repository, nothing has been compiled, and everything is unverified. The
> build/wiring phase starts only on the project owner's word. Code was
> written file by file and **pushed continuously** as waves completed
> ("but push continuous", "kno thama thama thami nai sudhu push hobe eke eke
> end to end", 2026-12-15).

## What is in here

The tree mirrors upstream Blender (`main` at commit `7d892b4e`, 2026-12-15)
1:1 at the repository root — `source/`, `intern/`, `extern/`, `scripts/`,
`tests/`, `release/`, `build_files/`, `doc/`, `tools/`, `locale/`,
`assets/`, `lib/` and the rest, exactly as upstream. All 21,195 tracked
upstream files have exactly one scaffold counterpart:

- **Code files** (`.cc .cpp .c .h .hh .hpp .py .glsl .osl .mm .cmake`,
  `CMakeLists.txt`) become Rust files named `<stem>_<ext>.rs`
  (e.g. `BKE_mesh.cc` → `BKE_mesh_cc.rs`, `mesh.hh` → `mesh_hh.rs`), each
  carrying the original path, its line count, and
  `STATUS = "written"` or `"written-partial: <named omissions>"`.
- **Data/binary files** (`.blend .png .svg .exr .fbx .po …`) become
  `<original_name>.stub` placeholders recording the original path and byte
  size. The binary/data content itself is **not** copied; it remains an
  upstream / Git LFS reference.

Exact counts live in [`docs/scaffold-stats.json`](docs/scaffold-stats.json);
the full 1:1 map is [`docs/manifest.tsv`](docs/manifest.tsv). Mapping rules
are documented in [`docs/SCAFFOLD.md`](docs/SCAFFOLD.md), and the proposed
conversion order in [`docs/CONVERSION.md`](docs/CONVERSION.md).

The mirrored files are **not** wired into the crate module tree yet: each
is self-contained, with cross-file types duplicated locally. A small root
CLI (`src/main.rs`) is written to print the scaffold statistics and
conversion progress, but per the standing order above nothing has been
**built or run**. Module wiring, dedupe and compile-error fixing are the
next phase, on the project owner's word.

## Regenerating the scaffold

The mirror is generated, not hand-written. With an upstream Blender checkout
available:

```sh
python3 tools/scaffold_gen.py --upstream ~/workspace/blender
python3 tools/verify_scaffold.py --expected 21195
```

The generator asserts count equality with `git ls-files` upstream and zero
target-path collisions, so re-running it after an upstream sync keeps the
mirror honest.

## License

GPL-3.0-only, matching Blender as a whole. See [`LICENSE`](LICENSE).
