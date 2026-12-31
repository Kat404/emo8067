# Build and load pipeline — `#MEM=` and the `build` command

Objective: close the P0 feature-audit gap: apply the parsed `#MEM=` writes in
both loaders, unify the CLI and debugger load model, add a `build` command
that emits `.bin`/`.com`/`.exe` and companion `.binf`, and auto-select the
output type where the reference does. Branch: `feat/build-pipeline`, from
`docs/feature-audit` (which carries `odd/tasks/feature-audit.md`). Test
runner: `blood check`, `blood lint`, `blood test --all-reaching --release`,
`blood build`, `python3 tools/differential.py`.

## Specs

**S1 — Shared loader and `#MEM=`.** `emo8067.debug.machine` exposes one load
implementation used by both the debugger and the CLI (`--load`, `--load-seg`,
`--org`, `--ss`, `--sp`, `--ds` remain CLI overrides). Both loaders apply
`Program.memory` writes through `MemoryTarget.physical()` after loading the
image and before the registers are set; a write that spills past 1 MiB is a
clear load error. Existing defaults and all other loader behavior stay
identical.

**S2 — `build` command.** `emo8067 build <file.asm> [-o OUT] [--include DIR]…`
assembles the source, determines the output kind (`#make_*#` when present;
otherwise `Exe` when a `stack` segment is declared, else `Com` when the origin
is `0x100`), validates the build, and writes the artifact: raw bytes for
`Com`/`Bin`/`Boot`, `Program.exe_image()` for `Exe`. When `Program.binf()`
returns text it writes a sibling `.binf` (replacing the artifact extension).
Without `-o`, the artifact path is the source path with `.com`, `.bin` or
`.exe`. It prints `built <path>: <len> bytes` and returns 0; errors include
the source path and the assembler/build message and return 2.

**S3 — Tests, docs and gates.** Focused tests cover `#MEM=` in both loaders,
the shared defaults/overrides, build output bytes/MZ/binf for each output
kind, auto-selection, error paths and `--help`; README/HANDOFF and the task
log record the command and contraction. `blood check/lint/test`, hardware
gate, the 44 local state goldens and release builds stay green; the
`tools/differential.py` record is updated only for cases whose observable
behavior intentionally changed (`#MEM=` now applied).

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1 | Shared loader in `debug/machine.blood`, CLI migration, `#MEM=` writes, tests | inline | done | this commit |
| T2 | S2 | Output kind hint/segments in Program, CLI `build` command, binf/MZ writing, tests | inline | done | this commit |
| T3 | S3 | Docs, differential record check/update, all gates | inline | done | this commit |

## Log

**L1 — maintainer request, 2026-12-30, verbatim:**

> Empieza la auditoría ya que creo que nada más hiciste el plan ODD.

Starting the P0 item of `odd/tasks/feature-audit.md`.

**L2 — implementation evidence, 2026-12-30.** `emo8067.debug.machine` now
exports `LoadInput`/`LoadOptions`/`load_input`; the CLI and debugger both use
it, including `#MEM=` writes (`MemoryTarget.physical()` after the image and
before registers). `Program.segments` and `Program.build_output()` provide
the reference auto-selection (`stack` -> EXE, `ORG 100h` -> COM); the CLI
`build` command writes raw bytes or `Program.exe_image()`, writes the sibling
`.binf` when `Program.binf()` has text, and reports
`built <path>: <len> bytes`. Tests cover the shared `#MEM=` load, the CLI
`run --dump` over `#mem`, COM/BIN/EXE/auto-EXE artifacts and errors. The
`tests/differential/expected.json` record was updated only for the four
intentional changes: `--help`/no-args usage text, `bogus` usage text, and
`cli run binf.asm` now applying its `#MEM=` writes. Gates: `blood check
--frozen` ok, `blood lint` 0, `blood test --all-reaching --release` (see
final run), `python3 tools/differential.py` 158/0, release builds ok.
