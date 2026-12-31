# Assembler edge cases — far near jumps, the MZ header and byte goldens

Objective: close the remaining assembler edge cases: pin the 16-bit wraparound
rule for `E9h` near jumps past ±32767 bytes, emit the DOS MZ header for
`#make_exe#`, and record the byte-golden status. Branch:
`feat/assembler-edge-cases`, from `main` at `7a30bb5`. Test runner:
`blood check`, `blood lint`, `blood test --all-reaching --release`,
`blood build`, `python3 tools/differential.py`.

## Specs

**S1 — `E9h` near jumps past ±32767 bytes.** Direct near `JMP` and the
rewritten conditional jumps encode their 16-bit relative displacement modulo
65536 (the 8086 adds the signed displacement to the 16-bit IP, wrapping inside
the 64 KiB segment). A target over 32767 bytes ahead or behind its jump must
assemble without overflow; the reference documentation says `JMP` can jump
anywhere in the current code segment (65,535 bytes), and the reference binary
has no unconditional-jump range error. The exact reference byte output past
32767 bytes is not measurable in this environment; the test pins the
documented 8086 wraparound rule.

**S2 — `#make_exe#` MZ image.** `Program.exe_image()` returns `Some(bytes)`
only for `#make_exe#`: a 512-byte DOS MZ header page followed by the program
bytes. The header follows the reference emitter fields: `MZ` magic, bytes on
last page = file size modulo 512, 512-byte pages = ceil(file size / 512),
relocations = 0, header paragraphs = `0x20`, minimum memory = 0, maximum
memory = `0xFFFF`, `SS` = `#SS` or 0, `SP` = `#SP` or `0xFFFE`, checksum = 0,
`IP` = `#IP` or the `END <label>` entry address or the program origin, `CS` =
`#CS` or 0, relocation table address = `0x001E`, overlay = 0, zero signature
bytes, and the reserved relocation area zero-filled to `0x01FF`.
`Program.entry` records the `END <label>` address (`None` when absent);
`Program.binf()` stays `None` for `#make_exe#`.

**S3 — Byte goldens and gates.** Reference-assembler byte goldens remain
unavailable (the reference is a PE32 Windows program with no runner here);
the local state goldens in `re/extracted/app/goldens` stay covered by
`tools/differential.py`. All 85 local examples still assemble, the existing
suite/differential/check/lint/build gates stay green, and the new edge cases
have focused tests.

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1 | Pin large near-jump wraparound with focused assembler tests | inline | done | this commit |
| T2 | S2 | Add `Program.entry` and `Program.exe_image()` with MZ header tests | inline | done | this commit |
| T3 | S3 | Run all gates, update README/docs and record byte-golden status | inline | done | this commit |

## Log

**L1 — maintainer selection, 2026-12-30, verbatim:**

> Edge cases del ensamblador

Selected from the question tool; the option described closing the assembler
pending items: `E9h` past 32767, `#make_exe#`, and byte comparison when
goldens are available.

**L2 — edge-case evidence, 2026-12-30.** The reference emitter's strings and
field order gave the header layout: 512-byte header page (`cparhdr = 0x20`),
`MZ`, bytes on last page, pages, relocations, min 0, max `0xFFFF`, SS/SP,
checksum 0, IP/CS, relocation address `0x001E`, overlay 0, two zero signature
bytes, reserved relocation area zero-filled to `0x01FF`. `Program.exe_image()`
builds that header plus the image for `#make_exe#`; `Program.entry` tracks the
`END <label>` label. Tests pin a forward near jump past 32767 bytes
(`E9 02 80` at origin 0, target 0x8005), a backward one past 32767 bytes
(`E9 FC 7F`), the MZ header fields and entry point, `#SS`/`#SP`/`#CS`/`#IP`
overrides, the exact-512-byte page case, and `.None` for non-EXE outputs.
`blood check --frozen` (workspace/src/gui) ok; `blood lint` (workspace/src/
gui) 0 findings; `blood test --all-reaching --release` 596/596; hardware gate
6/6; `python3 tools/differential.py` 158 comparisons / 0 mismatches (44 local
goldens compared, 41 superseded by DOS/mouse); release builds of CLI, TUI,
GUI and assembler oracle ok. Reference-assembler byte goldens still do not
exist here: `re/extracted/app/goldens` are emulator state snapshots, and the
reference is a PE32 Windows program with no wine/dosbox/dosemu runner; all 85
local examples still assemble, and no reference byte comparison was invented.
Remaining flat-model limits: segment names resolve to 0, so EXE relocations
are zero and the header uses `SS = #SS` or 0 with `SP = #SP` or `0xFFFE`.
