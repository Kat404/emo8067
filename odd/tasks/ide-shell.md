# P3 — IDE shell (workspace utilities)

Objective: start the P3 IDE shell on top of the native Blood `ui` package
routed in PR #16: embedded New-menu templates, symbol (label) viewer, base
converter, ASCII charmap and HTML export, with the GUI still driven through
`ui.app`. Source editor/syntax highlighting and split views remain follow-ups
because the pinned `ui.app.Runner` does not drive `ui.SharedDocument` editor
sessions directly. Branch: `feat/ide-shell` stacked on `feat/build-pipeline`
(PR #16). Test runner: `blood check`, `blood lint`, `blood test
--all-reaching --release`, `blood build`, `python3 tools/differential.py`.

## Specs

**S1 — Embedded templates.** `emo8067.gui.ide.templates()` exposes the four
reference New-menu templates (COM, EXE, BIN, BOOT) as built-in source strings.
The GUI `new` button opens the template panel and a template click assembles
and loads it into a fresh debugger, replacing the program and the exported
source.

**S2 — Symbol viewer.** `emo8067.gui.ui.symbol_rows` renders the assembled
program's `names` as label rows (`name` + `HHHH` address). The `symbols` button
toggles a panel that lists them, or says `no symbols` when none exist.

**S3 — Base converter and ASCII charmap.** `emo8067.gui.ide.parse_number`
accepts decimal, `0x`/`$`/`h` hex, `0b`/`b` binary and `0o`/`o`/`q` octal
(with underscores); `base_rows` renders DEC/HEX/BIN/OCT. The `tools` panel has
a number field and a 16-row ASCII table (`00 .` … `7F .`) built by
`ascii_table`.

**S4 — HTML export.** `emo8067.gui.ide.html_document` renders escaped source
into a standalone HTML page; `html_path_for` replaces the source extension
with `.html`. The `export HTML` button queues the export and the runner's main
loop flushes it with `std.sys.Fs` through `emo8067.gui.app.flush_export`,
setting the debugger status on success or failure.

**S5 — Gates.** Existing GUI/CLI/TUI/core tests, lint/check and differential
comparisons remain green.

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1, S4 | `ide.blood` templates, number/base/ASCII/HTML helpers, path helper | inline | done | this commit |
| T2 | S1-S4 | App fields/messages/template loading/export flush, header buttons and panels, main-loop flush | inline | done | this commit |
| T3 | S5 | Pure, app and headless UI tests; docs and full gates | inline | done | this commit |

## Log

**L1 — maintainer request, 2026-12-31, verbatim:**

> ¿No habíamos porteado la GUI al paquete nativo de ui de Blood?
> No mergees el PR aún, CodeRabbit lo está revisando, de mientras sigamos
> construyendo.

The GUI is already on the native `ui`/`ui.app` Blood packages
(`gui/package.blood`, `odd/tasks/split-gui-package.md`); this unit continues
the deferred P3 IDE shell on a separate branch so PR #16's review stays
untouched.

**L2 — P3 workspace utilities landed, 2026-12-31.** `gui/src/ide.blood` adds
the four embedded templates (COM, EXE, BIN, BOOT), number parsing and
DEC/HEX/BIN/OCT rows, the 16-row ASCII table, HTML escaping/document/path
helpers; all four templates assemble to their expected output kinds. The GUI
gained New/Tools/Symbols/Export HTML header actions, template loading into a
fresh debugger, the converter + ASCII panel, the label viewer and queued HTML
export flushed from the runner loop (`emo8067.gui.app.flush_export`), with
tests in `gui/src/ide_tests.blood`, `gui/src/app_tests.blood` and
`gui/src/ui_tests.blood`. The tree passes check/lint (0 findings) and
`blood test --all-reaching --release` (625/625). Remaining P3 follow-ups:
source editor/syntax highlighting and split views (the pinned
`ui.app.Runner` does not drive `ui.SharedDocument` editor sessions directly),
examples browser scanning host directories, and the GUI virtual-drive menu.


**L3 — follow-up, 2026-12-31.** The source editor and split views landed on
`feat/ide-editor` (`odd/tasks/ide-editor.md`) using the Blood 0.0.29
callback-based `View.editor` API (`SharedDocument.apply_change`), so the
earlier `ui.app.Runner` limitation no longer applies to this path.
