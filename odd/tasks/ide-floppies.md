# P3.3 — Virtual drives and examples browser

Objective: close the P3 GUI workflow gaps around virtual floppy drives and
local examples on top of the native `ui`/`ui.app` GUI. Branch:
`feat/ide-floppies` on `main` `e97d01b` (after PR #18). Test runner:
`blood check`, `blood lint`, `blood test --all-reaching --release`,
`blood build`, `python3 tools/differential.py`.

## Specs

**S1 — Virtual drives.** Core gains `Cpu.clear_floppy_dirty`,
`Cpu.copy_floppies_from` and `Cpu.boot_from_floppy` (sector 0 -> 0000:7C00,
CS:IP=0000:7C00, SS:SP=0000:7C00). The GUI auto-loads existing `FLOPPY_0..3`
images from the working directory, keeps their backing paths, adds a
`floppies` header toggle and panel with per-drive `mount`, `new`, `eject`,
`write boot` (memory at 0x7C00 -> sector 0) and `boot` actions. File work is
queued through `PendingDrive` and flushed by `flush_io` from the runner loop;
dirty images write back to their backing path and clears the dirty bit.
Assembling/opening sources preserves attached floppy state.

**S2 — Examples browser.** At startup the GUI scans
`re/extracted/app/examples` for `.asm` entries (missing directory is silent).
The `examples` header toggle shows a scrollable list; selecting one queues
`open_path` with `re/extracted/app/inc`, loads the source into the debugger
and editor, and refreshes the document.

**S3 — Tests and gates.** Core boot test, app floppy lifecycle and
auto-load/example-load tests, and headless UI panel/action tests pass; full
check/lint/suite/hardware/differential/build gates stay green.

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1 | Core boot/clear/copy helpers + GUI floppy state/actions/panels/IO flush | inline | done | this commit |
| T2 | S2 | Examples scan, queued open_path with include dir, examples panel | inline | done | this commit |
| T3 | S3 | Tests, docs and full gates | inline | done | this commit |

## Log

**L1 — maintainer choice, 2026-12-31 (question tool):**

> P3.3 floppies + ejemplos (Recommended)

**L2 — P3.3 evidence, 2026-12-31.** Added `Cpu.clear_floppy_dirty`,
`Cpu.copy_floppies_from`, `Cpu.boot_from_floppy` and a boot test; the GUI
tracks `FLOPPY_0..3` backing files, exposes mount/new/eject/write-boot/boot
in the virtual-drives panel, queues file actions for `flush_io` (also flushing
dirty images and exports), preserves floppies across compile/open, scans local
examples and loads them with includes. Tests cover the core boot path, app
mount/new/write-boot/boot/eject, auto-load and example loading, and headless
drive/example panels. Gates: check/lint 0, 650/650 tests, hardware 6/6,
differential 199/0, release builds ok.
