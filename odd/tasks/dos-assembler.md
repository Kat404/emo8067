# P2 — DOS extras, virtual floppies and assembler polish

Objective: close the P2 items of `odd/tasks/feature-audit.md`: DOS
`48h`/`4Eh`/`4Fh`/`57h`, virtual floppy images and `INT 13h`, and the
remaining assembler polish (`.RADIX`, decimal suffix, FASM/MASM contract,
byte-golden status). Branch: `feat/build-pipeline` (PR #16). Test runner:
`blood check`, `blood lint`, `blood test --all-reaching --release`,
`blood build`, `python3 tools/differential.py`.

## Specs

**S1 — DOS extras.** Implement `INT 21h/48h` allocate paragraphs (bump
allocator, `BX=0`/overflow returns error 8), `4Eh`/`4Fh` find first/next with
8.3 wildcard matching and DTA (`1Ah` set DTA, standard 43-byte fields), and
`57h` get/set file time/date on existing handles. `05h` routes to an attached
printer device when one is present and falls back to the DOS output stream
otherwise. Keep the DOS filesystem in-memory as the documented deliberate
divergence from the reference host `vdrive`.

**S2 — Virtual floppies.** `Cpu` carries four optional `FLOPPY_SIZE`
1.44 MiB images (`FloppyState`); `INT 13h` `00h/02h/03h` validates nonzero
count, CHS bounds and drive presence, reads/writes sectors through `ES:BX`,
sets CF/AH/AL, and marks a write dirty. The CLI accepts `--floppy N:PATH`
and auto-attaches `FLOPPY_0..3` from the working directory when present,
writing dirty images back; `write-boot <floppy-image> <boot-file>` installs a
512-byte boot sector (creating a blank 1.44 MiB image when missing).

**S3 — Assembler polish.** `.RADIX 2|8|10|16` rewrites subsequent bare
digit tokens into explicit `0x…` literals, preserves suffixes/comments/string
literals and removes the directive line; `d`/`D` decimal literals parse.
`#fasm#`/`#masm#` are documented as recognised compatibility markers whose
external assemblers are not bundled (the internal assembler handles the
source), and reference byte goldens remain unavailable. Sidecar
`.symbol`/`.debug`/`.list` formats stay deferred because the reference format
is not evidenced; this is recorded rather than invented.

**S4 — Snapshots and gates.** The intentional reset-memory/ROM/BDA changes
update the local state goldens and `expected.json` record; `tools/differential.py`
also knows the DOS input wait entry (`F400:0200`) when deriving exit code 3.
All Blood check/lint/test, hardware, differential and release build gates
stay green.

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1 | DOS 48/4E/4F/57 + DTA, printer routing, tests | inline | done | this commit |
| T2 | S2 | Floppy core, INT 13h, CLI `--floppy`/auto-load/writeback, `write-boot`, tests | inline | done | this commit |
| T3 | S3 | `.RADIX`, `d` suffix, FASM/MASM contract, sidecar decision, tests | inline | done | this commit |
| T4 | S4 | Golden/expected updates, docs and gates | inline | done | this commit |

## Log

**L1 — maintainer request, 2026-12-30, verbatim:**

> ¿Qué P's nos faltan? Pregúntame cómo proceder, quiero que completes completamente la auditoría sin interrupciones

The maintainer chose P1+P2 and push+PR without merge.

**L2 — P2 evidence, 2026-12-30.** DOS now provides `48h` (bump allocator),
`4Eh`/`4Fh` (8.3 wildcard find with an explicit DTA set by `1Ah`, standard
43-byte fields) and `57h` (per-file time/date); `05h` routes to an attached
printer device or the DOS output stream. `FloppyState` holds four optional
1.44 MiB images; `INT 13h` validates CHS/count/drive, transfers 512-byte
sectors through `ES:BX`, updates CF/AH/AL and marks writes dirty. The CLI
accepts `--floppy N:PATH`, auto-loads `FLOPPY_0..3` from the working
directory, writes dirty images back, and `write-boot` installs a 512-byte
sector (creating a blank image). `.RADIX 2|8|10|16` rewrites later bare
digit tokens to `0x…` while preserving suffixes/comments/strings; `d`/`D`
decimal literals parse. `#fasm#`/`#masm#` are documented compatibility markers
without bundled external assemblers; reference byte goldens remain
unavailable; `.symbol`/`.debug`/`.list` sidecar formats remain deferred as
not evidenced. The intentional IVT/BDA/BIOS changes moved the local state
goldens (all 85 regenerated, 0 superseded) and `expected.json` (199
comparisons, 0 mismatches). Gates: check/lint 0, `blood test --all-reaching
--release` 616/616, hardware 6/6, differential 199/0, release builds ok.


**L3 — PR #16 review corrections, 2026-12-31.** DOS fixes from the review:
find calls require an explicit DTA, return full ASCIIZ 8.3 names, apply the
CX attribute mask, include directories when requested, keep independent
search state per DTA, compare parent directories, match `*.*` extensionless
names and report the largest free block in BX on 48h failure; allocations
skip loader-reserved image/`#MEM` ranges and stay within 640 KiB usable RAM.
`.RADIX` now ignores comments, fixed hash directives processed in expanded
source order and handles negative hex literals. See `odd/tasks/pr16-review.md`.
