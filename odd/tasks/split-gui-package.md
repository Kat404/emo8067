# Split the GUI package from the core package

Objective: make the GUI (`pkg/ui`/`pkg/ui.app`) its own Blood workspace member so the core/asm/debug/CLI/TUI package no longer links `pkg/ui`, while keeping all 576 tests, builds, differential checks and CI green. Branch: `feat/split-gui-package`, based on `main` at `7c630ba`. Test runner: `blood check`, `blood lint`, `blood test --all-reaching --release`, `blood build`, `python3 tools/differential.py`.

## Specs

**S1 — Workspace split.** The repository root is a Blood workspace (`workspace.blood`) with two members: the root package `emo8067` (`src/{core,asm,debug,cli,tui}`) and `gui/` (`emo8067.gui`, `gui/src/*`). `toolchain: "0.0.26"` lives in `workspace.blood`; the root package entry stays `emo8067.cli.main` and the GUI entry stays `emo8067.gui.main`.

**S2 — No `pkg/ui` in the core package.** The root `package.blood` keeps only `terminal`, `tui` and `ui.tokens` dependencies (the TUI's own stack) and drops `ui`/`ui.app`. The GUI manifest declares the root path dependency plus `ui` (with `allow_ffi` and `blood_ui_live_relayout_cb`) and `ui.app` (with `allow_ffi`).

**S3 — Core gates do not need the GUI stack.** The Linux gate job and hardware gate install no Wayland/xkbcommon and run `blood check --frozen emo8067`, `blood lint emo8067` and `blood test --all-reaching --release emo8067`; the GUI gets its own Linux job that installs the GUI system packages, probes Clang 18+ (`-std=c23`) and runs the GUI check, tests, binaries and smoke run. The reference and portability jobs keep the full workspace matrix with the GUI packages installed.

**S4 — Documentation and lockfile.** `README.md`, `.coderabbit.yaml`, `odd/tooling.md`, `odd/HANDOFF.md` and the plan record the root/GUI split, package commands and platform/toolchain requirements; `package.lock` remains reproducible for the workspace and `blood pkg fetch` plus `git diff --exit-code -- package.lock` stays green.

**S5 — Verification.** The same behavioral gates stay green: workspace suite 576 passed / 0 failed (root + GUI), lint 0, differential 199 comparisons / 0 mismatches, Python transcription/extraction gates, full 646,000-case hardware test and release builds of CLI, TUI, screenshot, GUI and both oracles. A clean core-package run must not compile or link `pkg/ui`.

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1, S2 | Move `src/gui` into `gui/src`, add `workspace.blood` and `gui/package.blood`, adjust root manifest/toolchain and locks | inline | done | this commit |
| T2 | S3 | Split CI into core/CLI/TUI gate and GUI gate; remove GUI system packages from the core gates; update hardware gate | inline | done | this commit |
| T3 | S4 | Update README, tooling, handoff, CodeRabbit and plan docs | inline | done | this commit |
| T4 | S5 | Run workspace/package/CI/local gates, record evidence and fix any fallout | inline | done | this commit |

## Log

**L1 — maintainer request, 2026-12-30, verbatim:**

> Separar pkg/ui del core


**L2 — split landed, 2026-12-30.** Root package `emo8067` now depends only on `terminal`, `tui` and `ui.tokens`; `gui/` is the workspace member `emo8067.gui` with `pkg/ui`/`pkg/ui.app` and a path dependency on the root package. `workspace.blood` pins toolchain 0.0.26; root `package.blood` no longer carries `toolchain`. `blood check --frozen src` (533 tests), `blood test --all-reaching --release src` (533), `blood check --frozen gui/src` (43), `blood test --all-reaching --release gui/src` (43), workspace `blood check --frozen` and `blood lint` (0 findings) pass; binaries CLI/TUI/screenshot/asm-oracle build without linking Wayland/xkbcommon (`ldd` confirms), while GUI and screen oracle build and link `libwayland-client`/`libxkbcommon`. Python gates, `tools/differential.py` (199 comparisons, 0 mismatches) and the 646,000-case hardware test (6/6) pass. CI now has a core gate without GUI system packages, a dedicated GUI gate with Clang 18+ and Wayland/xkbcommon, the reference/portability jobs keep the full workspace, and the hardware gate installs only Clang.
