# Build listing sidecar — `.list`

Objective: close the last remaining sidecar from the feature audit by
emitting the emu8086-style listing beside the assembled artifact, in the same
change that carries the CodeGraph -> Graphify tooling cleanup. Branch:
`feat/listing` from `main` `d741cc4` (PR #20 merged), including `bd78237`
(`chore: replace CodeGraph with Graphify local index`). Test runner:
`blood check`, `blood lint`, `blood test --all-reaching --release src`,
`blood test --all-reaching --release gui/src`, `blood build`.

## Specs

**S1 — Listing renderer.** `emo8067.asm.sidecar.listing(program, name)`
returns the generated listing: the `EMU8086 GENERATED LISTING. MACHINE CODE
<- SOURCE.` header, file/version line, `[LINE] LOC: MACHINE CODE SOURCE`
columns, one row per original source line (`[%4d]`), a 4-hex-digit address
and up to 12 machine bytes (`XX ` each) beside the trimmed source text,
continuation rows of 12 bytes indented 16 spaces, and the closing `===`
rule. Macro calls aggregate all expanded bytes on the call line; lines with
no code show an empty code field.

**S2 — CLI `build`.** Writes `<output>.list` after the artifact, `.binf`
(when present) and the `.symbol`/`.debug`/`.~asm` sidecars; existing output
and error paths are unchanged.

**S3 — Tests, docs and gates.** Assembler sidecar tests cover code/no-code
lines, long-byte wrapping and macro aggregation; the CLI build test checks
`<output>.list`; README/feature-audit/HANDOFF are updated and all gates stay
green.

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1 | Listing renderer in `src/asm/sidecar.blood` | inline | done | this commit |
| T2 | S2 | CLI `build` writes `<output>.list` | inline | done | this commit |
| T3 | S3 | Tests, docs and full gates | inline | done | this commit |

## Log

**L1 — maintainer choice, 2026-12-31 (question tool):**

> Sidecar .list (Recommended)

**L2 — implementation evidence, 2026-12-31.** Added `sidecar.listing` and
`<output>.list` emission; two assembler tests and the CLI build assertion
cover the format. Gates: check/lint 0, root 597/597, GUI 59/59, differential
199/0, local goldens 85/85, release builds ok. The same branch carries the
CodeGraph removal and Graphify initialization commit (`bd78237`).

**L3 — assessment, 2026-12-31.** `gentle-ai review assess --base-ref
d741cc4 --committed-only` on this listing commit (including `bd78237`): risk `medium`,
`review_due` false (`under_budget`), left unreviewed.
