# Upgrade the workspace to Blood 0.0.27

Objective: move the pinned Blood toolchain from 0.0.26 to 0.0.27, refresh the workspace lock and CI action pin, verify whether any source migration is needed, and record the evidence. Branch: `feat/blood-0.0.27` (on top of `feat/split-gui-package`). Test runner: `blood check`, `blood lint`, `blood test --all-reaching --release`, `blood build`, `python3 tools/differential.py`.

## Specs

**S1 — Toolchain and lock.** `workspace.blood` pins `toolchain: "0.0.27"`; `blood pkg update` refreshes the 15 locked dependencies to v0.0.27 commit `635fdfc3b31d20361847ba01d5da6d3fd8193937`, and CI pins the setup-blood action to the same commit.

**S2 — Migration audit.** Run `blood rewrite --to 0.0.27 --from 0.0.26` and inspect the 0.0.27 upgrade guide/API diff for behavior and API changes relevant to the emulator, assembler, debugger, CLI, TUI and GUI. Record any source change needed (or the verified 0-file result).

**S3 — Gates and docs.** `blood check --frozen` (workspace, `src`, `gui/src`), `blood lint` (0 findings), `blood test --all-reaching --release` (576 passed), the Python/differential gates and the 646,000-case hardware test stay green; README, `.coderabbit.yaml`, `odd/tooling.md`, `odd/HANDOFF.md` and both workflows state 0.0.27 and the v0.0.27 action pin. Remove the obsolete `~/.blood/toolchains/v0.0.25` directory locally.

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1 | Bump workspace pin, `blood pkg update`, update CI action pin/version | inline | done | this commit |
| T2 | S2 | Run rewrite preview and audit upgrade guide/API diff; verify no source migration | inline | done | this commit |
| T3 | S3 | Run all local gates, update live docs, delete old 0.0.25 toolchain | inline | done | this commit |

## Log

**L1 — maintainer request, 2026-12-30, verbatim:**

> Acabo de obtener la última versión de Blood, upgradea todo y verifica si necesitamos migrar algo (haz nueva rama).
> También como higiene borra la versión 0.0.25 del ~/.blood/

**L2 — upgrade evidence, 2026-12-30.** Installed toolchain: `blood 0.0.27 (#b574eb11, store vintage #b6a0044a)`. `blood pkg update` refreshed all 15 deps to commit `635fdfc3b31d20361847ba01d5da6d3fd8193937` (tag `v0.0.27`); setup-blood action pin updated to the same commit in both workflows. `blood rewrite --to 0.0.27 --from 0.0.26` reports **0 files would change**; the upgrade guide's relevant items (root Grant source, lint naming/repo rules, terminal legacy-LF decoding, std/pkg signature changes) require no source edits in this tree, and `blood lint` is 0 findings. Gates: workspace/root/GUI check ok; workspace/root/GUI lint 0; `blood test --all-reaching --release` 576/576; hardware gate 6/6 (2,689 sample + 646,000 full); differential 199 comparisons / 0 mismatches; generator/transcription/extraction-contract and ruff/ty checks pass; all product/probe binaries build. Local hygiene: `~/.blood/toolchains/v0.0.25` removed; `blood --version` and default point at 0.0.27.
