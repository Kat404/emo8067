# PR #16 — CodeRabbit review corrections

Objective: analyse, verify and resolve every CodeRabbit finding on PR #16
(`feat/build-pipeline`), add focused regression tests, keep the local
differential/golden record accurate, and push the fixes back to the same PR.
Branch: `feat/build-pipeline` (PR #16). Test runner: `blood check`,
`blood lint`, `blood test --all-reaching --release`, `blood build`,
`python3 tools/differential.py`.

## Specs

**S1 — Correct every review finding on the changed PR surface.** The five
major findings (duplicate floppy backing paths, default DTA over the IVT,
loaded memory excluded from allocations, ASCIIZ DTA filename, floppy range
validation) and the twenty-one minor/trivial findings (radix edge cases,
INT 19 handler preservation, printer ROM entry, device path matching,
journaled floppy reads, DOS search semantics, differential wait matching,
provenance and documentation) are fixed with regression tests.

**S2 — Keep the PR record honest.** Intentional reset-layout changes (the
printer ROM entry byte at `F400:0400`) refresh the affected local goldens and
the ten CLI `--golden` differential cases; the expected-file provenance
distinguishes refreshed Blood-runner cases from unchanged Rust-oracle cases.

**S3 — Gates stay green on the same PR.** Check/lint, tests, hardware gate,
differential and release builds pass; the fixes are committed and pushed to
`feat/build-pipeline`.

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1 | Assembler radix/literal and CLI/build/floppy/INT19 fixes + tests | inline | done | this commit |
| T2 | S1 | BIOS printer entry/shared carry/device path, floppy journal/bounds, DOS DTA/search/allocator fixes + tests | inline | done | this commit |
| T3 | S2, S3 | Differential wait parsing, expected provenance, local goldens, docs and full gates | inline | done | this commit |

## Log

**L1 — maintainer request, 2026-12-31, verbatim:**

> - Ve, analiza, verifica y rectifica todos los findings, comentarios y review que CodeRabbit devolvió al PR #16 para luego empezar a corregirlos, mejorarlos y construir su correción
> - Una vez terminado lo anterior asegúrate de subir los nuevos cambios al mismo PR

CodeRabbit returned 25 inline findings (5 major, 19 minor, 1 trivial) and one
additional comment on `tests/differential/expected.json`.

**L2 — all findings addressed, 2026-12-31.** Major fixes: duplicate `--floppy`
drives are rejected before attachment; the default DTA is unconfigured until
`INT 21h/1Ah` and find calls without one fail with error 9 without touching
the IVT; the loader reserves the loaded image and `#MEM` writes, and the
allocator skips reserved ranges within the 640 KiB usable limit while
returning the largest free block in BX on error 8; the DTA returns the full
ASCIIZ uppercase 8.3 name; floppy transfers validate the complete memory range
and disk reads use the journal-aware `Memory.store_at`, verified by rewind.
Minor/trivial fixes: `.radix` comments/hash directives/negative hex/macro
expansion order; `INT 19h` only stops on the reset vector; printer `INT 17h`
has a real `F400:0400` entry and service; `#start=` matching uses the file
stem only; DOS searches carry per-DTA state, attribute mask, directory
candidates, parent-directory comparison, `*.*` extensionless matching and
ASCIIZ names; shared interrupt-frame carry helpers replace the duplicated
BIOS/DOS copies; `tools/differential.py` mirrors `asking_for_a_key()` for
exit code 3; the expected-file provenance records 32 initial PR refreshes
plus 10 review-refresh CLI `--golden` cases and the 72 unchanged Rust-oracle
cases; all 85 local goldens were regenerated for the new `F4400` ROM row.
Gates: check/lint 0, `blood test --all-reaching --release` 633/633, hardware
6/6, differential 199/0, release builds ok.
