# Build sidecars — `.symbol`, `.debug`, `*.~asm`

Objective: close the last P0 feature-audit gap by emitting the
emu8086-compatible sidecar files beside the assembled artifact. Branch:
`feat/sidecars` from `main` @ `58cf492`. Test runner: `blood check`,
`blood lint`, `blood test --all-reaching --release src`,
`blood test --all-reaching --release gui/src`, `blood build`.

## Specs

**S1 — Program model.** `emo8067.asm.program.Program` keeps the assembled
`source` text and a `symbols` list (`Symbol { name, address, size, kind }`
with `SymbolKind` `Var`/`Label`/`Near`). Data directives record `Var` with
size 1/2/4 (`db`/`dw`/`dd`), `PROC` labels record `Near`, other labels
record `Label`. Existing `Program.names` and all existing assembly behavior
stay unchanged.

**S2 — Sidecar renderers.** `emo8067.asm.sidecar` renders:
- `symbol_table(program, name)`: the reference's plain-text table
  (`< THE SYMBOL TABLE >`, `====` rules, tab-separated columns
  `Name/Offset/Size/Type/Segment`, 5-digit uppercase hex offsets, rows
  `VAR`/`LABEL`/`NEAR`, `-1` size for non-VAR, `(NOSEG)` segment, `< END >`).
- `debug_bytes(program)`: 24-byte little-endian records, one per source
  line: `offset` and `length` (bytes of the source line including its
  newline), `line_start` and `line_end` (0-based source line index),
  `address_start` and `address_end` (inclusive machine addresses, or
  `0xFFFFFFFF`/0 when the line emits no code).
- `original_source(program)`: the assembled source text verbatim.

**S3 — CLI `build`.** After writing the artifact (and sibling `.binf` when
present), `emo8067 build` writes `<output>.symbol`, `<output>.debug` and
`<output>.~asm`. Existing artifact bytes, `.binf` behavior, output message
and error paths stay unchanged; a sidecar write failure reports
`<path>: could not write file`.

**S4 — Tests, docs and gates.** Focused assembler tests cover symbols and
debug records (labels, variables, `PROC`, macro expansion); CLI tests cover
the three files; README/HANDOFF and the task log record the formats and
divergences. `blood check`, `blood lint`, both test suites, the hardware
gate, `tools/differential.py` and release builds stay green.

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1, S2 | Program source/symbols + `src/asm/sidecar.blood` renderers | inline | done | this commit |
| T2 | S3 | CLI `build` sidecar emission + tests | inline | done | this commit |
| T3 | S4 | README/HANDOFF docs and full gates | inline | done | this commit |

## Log

**L1 — maintainer decision, 2026-12-31 (question tool, saved in memory
#5125):**

> Sidecars .symbol/.debug (Recommended)

**L2 — format evidence, 2026-12-31.** Reference `compiler.html` names the
files. A public emu8086 4.08 artifact set
(`justinepj/deal-or-no-deal-EMU8086` @ `57429a7f`) shows the `.symbol`
table layout and the `.debug` 24-byte record layout (source byte range,
line range, address range); the reference `.debug` covers expanded listing
lines whereas this project emits one record per original source line.

**L3 — implementation evidence, 2026-12-31.** `Program` now carries
`source` and `symbols` (`SymbolKind`: `Var`/`Label`/`Near`); `db`/`dw`/`dd`
record 1/2/4-byte `VAR` rows, `PROC` labels record `NEAR`, other labels
`LABEL`. `src/asm/sidecar.blood` renders the symbol table, the 24-byte
`.debug` records and the original source; `emo8067 build` writes
`<output>.symbol`, `<output>.debug` and `<output>.~asm` after the artifact
and `.binf`. Tests cover the three renderers (including macro expansion) and
the CLI sidecar files. Gates: `blood check --frozen src`/`gui/src` ok,
`blood lint src`/`gui/src` 0 findings, root suite 595/595, GUI suite 59/59,
`tools/differential.py` 199 comparisons / 0 mismatches, 85/85 local goldens,
release builds of CLI/TUI/asm-oracle/GUI ok.

**L4 — assessment, 2026-12-31.** `gentle-ai review assess --base-ref
58cf492 --committed-only` on `30c6176`: risk `medium`
(`executable_change`), `review_due` false (`under_budget`), left unreviewed.
