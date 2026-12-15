# Scaffold mapping rules

This repository is a generated 1:1 mirror of the upstream Blender tree
(`https://projects.blender.org/blender/blender`, `main` at commit `7d892b4e`
when first scaffolded). It is a scaffold only: **0% converted**, and no
upstream code bodies are copied.

## Generator

`tools/scaffold_gen.py` reads `git -C <upstream> ls-files -z` and generates
the whole mirror plus `docs/manifest.tsv` and `docs/scaffold-stats.json`.
Re-run it after syncing the upstream checkout to refresh the mirror; it
removes the previous mirror (per the old manifest) before regenerating, and
asserts:

- scaffold file count == upstream tracked file count,
- zero exact target-path collisions (case-insensitive near-collisions are
  counted and reported, since the tree is developed on a case-sensitive
  filesystem).

`tools/verify_scaffold.py` re-checks the committed tree locally: manifest
rows == scaffold files == expected count, unique scaffold paths, no missing
files. (There is no CI: standing order is write-only, no build/CI until 100%
of the code is written, with continuous pushes as waves complete. Everything
is unverified until then.)

## Mapping

Folders mirror upstream exactly at the repository root (`source/`, `intern/`,
`extern/`, `scripts/`, `tests/`, `release/`, `build_files/`, `doc/`,
`tools/`, `locale/`, `assets/`, `lib/`, …). Every upstream file maps to
exactly one scaffold file in the same folder:

| Upstream file | Scaffold file | Contents |
| --- | --- | --- |
| Code: `.cc .cpp .c .h .hh .hpp .py .glsl .osl .mm .cmake`, `CMakeLists.txt` | `<stem>_<ext>.rs` (e.g. `BKE_mesh.cc` → `BKE_mesh_cc.rs`, `mesh.hh` → `mesh_hh.rs`, `CMakeLists.txt` → `CMakeLists_txt.rs`) | Rust stub: doc header with original path + upstream commit, `ORIGINAL_PATH`, `ORIGINAL_LINES`, `STATUS = "stub"`, and a TODO checklist of up to ~30 declared symbol names (class/struct/enum/function/`def`) regex-extracted from the original. Names only — no signatures, no bodies. |
| Everything else (`.blend .png .svg .exr .fbx .dat .po .txt .md .json …`) | `<original_name>.stub` | Text placeholder: original path, upstream commit, category, original byte size, and a note that binary/data content is not copied (upstream / Git LFS reference). |

The `<stem>_<ext>` form exists so `.cc`/`.hh` (and `.h`/`.hpp`) pairs in the
same folder never collide.

`docs/manifest.tsv` records one row per upstream file:
`original_path`, `scaffold_path`, `category` (`code`/`data`),
`original_lines` (counted for code and text files, `0` for binary data), and
`original_bytes`. For LFS-tracked files the byte size is the size present in
the scaffolded checkout (a pointer file if LFS content was not fetched).

## Root collisions

A few root files belong to this project, not to the mirror. The project files
win at the root, and the mirrored upstream counterparts still exist in stub
form so the manifest stays 1:1:

- `README.md` (project) vs upstream `README.md` → `README.md.stub`
- `CMakeLists.txt` → `CMakeLists_txt.rs` (no project file at that path)
- `COPYING` → `COPYING.stub`; the project license text is `LICENSE` (GPL-3.0)
- `.gitignore` (project) vs upstream `.gitignore` → `.gitignore.stub`
- `.gitmodules` → `.gitmodules.stub`
- There is deliberately **no** `.github/workflows/` in this repository
  (write-only standing order: no build/CI until 100% of code is written);
  upstream `.github/` files are mirrored as stubs only.

Project-only additions (not mirrored): `Cargo.toml`, `src/main.rs`,
`README.md`, `LICENSE`, `.gitignore`,
`docs/SCAFFOLD.md`, `docs/CONVERSION.md`, `docs/manifest.tsv`,
`docs/scaffold-stats.json`, `tools/scaffold_gen.py`,
`tools/verify_scaffold.py`. Note upstream has `doc/` (singular); project
docs live in `docs/`, so they never mix. Upstream `tools/` is mirrored, and
the two generator scripts sit alongside its stubs without colliding.

## Submodules and precompiled libraries

Upstream `lib/linux_x64`, `lib/linux_arm64`, `lib/macos_arm64`,
`lib/windows_x64` and `lib/windows_arm64` are submodules with
`update = none`; they were not downloaded for the scaffold. They are mirrored
as `lib/<name>.stub` placeholders like every other tracked entry. The
precompiled third-party libraries in them (FFmpeg, OpenEXR, USD, Alembic,
Embree, …) do not need converting to Rust — see `docs/CONVERSION.md`.

## What is not wired up

The mirrored `.rs` stubs are not part of the crate module tree. The root
`Cargo.toml` sets `autotests`/`autobenches`/`autoexamples = false` so the
mirrored `tests/` stubs are never compiled as test targets. Only the root CLI
(`src/main.rs`) builds today. Stubs get wired in per-module as conversion
waves land.
