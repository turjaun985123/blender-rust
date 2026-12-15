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
| source/blender/bmesh (Wave 2) | 21 | 24 | 105 | 14,228 | b10 `0e8f1cf3`, b1 `de191899`, b5 uvselect/walkers/operators |

Cumulative: 324 written + 238 written-partial + 11,220 stub = 11,782.
