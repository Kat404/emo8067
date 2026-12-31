# Upgrade the workspace to Blood 0.0.28

Objective: move the pinned Blood toolchain from 0.0.27 to 0.0.28, refresh the workspace lock and CI action pin, verify whether any source migration is needed, and record the evidence. Branch: `feat/blood-0.0.28` (on top of `main` at `cebbddc` after PR #10, #11 and #13). Test runner: `blood check`, `blood lint`, `blood test --all-reaching --release`, `blood build`, `python3 tools/differential.py`.

## Specs

**S1 — Toolchain and lock.** `workspace.blood` pins `toolchain: "0.0.28"`; `blood pkg update` refreshes the 15 locked dependencies to v0.0.28 commit `c3b7430d145ebedb7248e0b92a86780d14c8c211`, and CI pins the setup-blood action to the same commit.

**S2 — Migration audit.** Run `blood rewrite --to 0.0.28 --from 0.0.27` and inspect the 0.0.28 upgrade guide/API diff for behavior and API changes relevant to the emulator, assembler, debugger, CLI, TUI and GUI. Record any source change needed (or the verified 0-file result).

**S3 — Gates and docs.** `blood check --frozen` (workspace, `src`, `gui/src`), `blood lint` (0 findings), `blood test --all-reaching --release` (594 passed), the Python/differential gates and the 646,000-case hardware test stay green; README, `.coderabbit.yaml`, `odd/tooling.md`, `odd/HANDOFF.md` and both workflows state 0.0.28 and the v0.0.28 action pin.

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1 | Bump workspace pin, refresh `package.lock`, update CI action pin/version | inline | done | this commit |
| T2 | S2 | Run rewrite preview and audit upgrade guide/API diff; verify no source migration | inline | done | this commit |
| T3 | S3 | Run all local gates, update live docs, verify the merged tree | inline | done | this commit |

## Log

**L1 — maintainer request, 2026-12-30, verbatim:**

> Blood ya sacó su versión 0.0.28, ya hice 'blood update' y 'blod pkg update' así que diría que no es necesario que lo vuelvas a hacer.
> [Image 1] Tendremos que pasar a una versión nueva el proyecto nuevamente.

Image commands: `blood rewrite --to 0.0.28 --from 0.0.27` then the same with `--apply`.

**L2 — upgrade evidence, 2026-12-30.** Active toolchain: `blood 0.0.28 (#de7e0ab5, store vintage #b6a0044a)`. The lock was still on the 0.0.27 commit, so `BLOOD_TOOLCHAIN=local blood pkg update` refreshed all 15 deps to commit `c3b7430d145ebedb7248e0b92a86780d14c8c211` (tag `v0.0.28`); the setup-blood action pin was updated to the same commit in both workflows. `blood rewrite --to 0.0.28 --from 0.0.27 --apply` bumped `workspace.blood` from 0.0.27 to 0.0.28 and the re-run reports **0 files would change** with 3 `ui.Input` notes (`gui/src/ui_tests.blood:251,275,295`). The 0.0.28 notes list removed `crypto.openssl`/`tls.openssl` (unused here) and changed `ui.Input`/`ui.engine.Ephemera`/`ui.engine.ScrollAt` (the tree only constructs `ui.Input.Commit` literals and has no exhaustive `Wheel` patterns); the silent behavior changes (otel user-agent, `std.cli.report` write-error exit code, verify scheduler seed, audio/ui wheel easing) do not touch this tree, so no source edits are needed. Gates on the merged tree (including dos-mouse): workspace/root/GUI check ok; workspace/root/GUI lint 0; `blood test --all-reaching --release` 594/594 (551 root + 43 GUI); hardware gate 6/6 (2,689 sample + 646,000 full); differential 158 comparisons / 0 mismatches (41 goldens superseded by DOS/mouse services); generator/transcription/extraction-contract and `ruff format --check`/`ty check` pass (`ruff check` flags a pre-existing unused `noqa: RUF001` in `odd/research/verify_opcodes.py` with the installed ruff, untouched by this upgrade); all six release binaries build and run. The user's `blood update` left 0.0.28 as the default toolchain; no repeat update was run.
