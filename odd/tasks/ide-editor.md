# P3.2 — Source editor and split views

Objective: close the main remaining P3 IDE-shell gap on top of Blood 0.0.29:
an editable source document, split editor panes, assemble/run integration and
source syntax highlighting, all over the native `ui`/`ui.app` GUI. Branch:
`feat/ide-editor` on `main` `1ff9cf3` (after PR #17). Test runner:
`blood check`, `blood lint`, `blood test --all-reaching --release`,
`blood build`, `python3 tools/differential.py`.

## Specs

**S1 — Source document and editor.** The GUI owns a `ui.SharedDocument`
mounted in a main `View.editor` pane using the 0.0.29 callback API
(`ui.EditorChange` -> `emo8067.gui.app.apply_editor_change` ->
`SharedDocument.apply_change`). Loading a file/template creates a fresh
document; editor changes update `app.source` and mark the document modified.
The editor uses the monospace face and keeps the shared document's undo/redo,
selection and clipboard behaviour.

**S2 — Split views.** The editor bar's `split`/`unsplit` control mounts and
renders a second `View.editor` over the same `SharedDocument` in a side-by-side
row; both panes share committed text and edits through
`SharedDocument.apply_change`.

**S3 — Assemble and run integration.** The editor bar offers `assemble` and
`assemble & run`: compile `document.text()` into a fresh debugger without
replacing the document, refresh panels/rows and clear the dirty mark; the run
variant then runs to the next breakpoint.

**S4 — Source highlighting.** `emo8067.gui.ide.line_tokens` classifies asm
lines into comment, string, number, keyword, register, label and plain tokens
while preserving every byte. The existing source strip renders those token
classes with theme colours. Per-token styling inside `ui.SharedDocument` is
not exposed by `ui` 0.0.29, so the editable pane keeps one monospace style;
this limit is recorded rather than hidden.

**S5 — Tests and gates.** Pure tokenizer tests, app document/edit/compile/split
tests and headless Scene editor typing/undo/assemble/split tests stay green;
check/lint, full suite, hardware, differential and release builds pass.

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1-S3 | App SharedDocument/panes/editor state, compile+run, split controls | inline | done | this commit |
| T2 | S1, S4 | UI editor panel, split row, header toggle, tokenized source strip and ide tokenizer | inline | done | this commit |
| T3 | S5 | ide/app/ui tests, docs and full gates | inline | done | this commit |

## Log

**L1 — maintainer choice, 2026-12-31 (question tool):**

> P3: editor + split views (Recommended)

The option description was: close the main IDE parity gap with a source editor
(highlighting, shortcuts/undo, split views) integrated with compile/run.

**L2 — P3.2 evidence, 2026-12-31.** `gui/src/app.blood` now carries the
SharedDocument, mounted primary/split panes, editor open/split/dirty state,
`apply_editor_change`, `compile_document`, `assemble_and_run` and document
reset on file/template load. `gui/src/ui.blood` adds the editor header action,
editor bar (`assemble`, `assemble & run`, `split`), single/split `View.editor`
layout and syntax-coloured source rows; `gui/src/ide.blood` adds `line_tokens`.
Tests: `ide_tests.blood` tokenizer round trip/classes; `app_tests.blood`
document load/edit/compile/split; `ui_tests.blood` headless editor toggle,
typing, undo, assemble, split controls and both pane surfaces. Gates:
check/lint 0, full suite 646/646, hardware 6/6, differential 199/0, release
builds ok. Limitation: `ui` 0.0.29 `SharedDocument` has no per-token style
spans, so the editable pane is monospace-only; syntax colouring is rendered
in the read-only source strip.

**L3 — PR #18 CodeRabbit fixes, 2026-12-31.** The editor status now reads
`modified`, `assembled` or `unmodified` (never `saved` without a file write);
source-strip token labels sit in a zero-gap nested row so adjacent tokens keep
their exact spacing; keyword classification derives from
`emo8067.asm.forms()` slash aliases plus `directives.NAMES` and parser aliases
(covering CBW/AAA/DAA/JCXZ/REPE/REPNE); `compile_document` preserves fitting
breakpoints (current CS and image range) and watchpoints while dropping stale
breakpoints, with file/template loads still resetting fully. HANDOFF count is
646. Gates: check/lint 0, 646/646 tests, hardware 6/6, differential 199/0,
release builds ok.
