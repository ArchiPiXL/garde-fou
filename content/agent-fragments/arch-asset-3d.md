# 3D Asset & Shader Pack Governance (`asset-3d`)

## Hygiene, Sources & Git LFS (`GF064`)

- Keep raw authoring files (`.blend`, `.spp`, `.psd`) inside `Sources/` (standalone 3D repo) or `Sources~/` (UPM/VPM package ignored by Unity import).
- Never commit Blender backups (`*.blend1`, `*.blend2`, `*.blend@`), Substance autosaves (`*_autosave_*.spp`), or OS temp files (`Thumbs.db`, `.DS_Store`, `ASSET3D-BACKUP-OR-TEMP-COMMITTED`).
- Track heavy 3D, texture, and audio binaries in `.gitattributes` via `filter=lfs diff=lfs merge=lfs -text` (`ASSET3D-MISSING-GIT-LFS-TRACKING`).
