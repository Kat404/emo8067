# The four open pull requests' review findings — verify, correct, publish

Objective: correct every comment, observation and correction signalled on the four open stacked pull requests, each in its own pull request, before any further construction outside them. Branches: `feat/bios-keyboard` (#2), `feat/graphics-modes` (#4), `feat/gui` (#5), `feat/ci` (#3). Delivery: the existing stack — every unit is a commit on its own pull request's head branch, no new pull request; strategy `ask-on-risk`. Test runner: `cargo nextest run --workspace`, with `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --all-features -- -D warnings` as gates; the 85-example gate and the 646 000-capture gate stand aside (their inputs are gitignored).

Test-first policy for every unit: write the RED test for the finding first. A finding whose test does not go red is false — it is skipped with its reason in the Log, never "fixed" anyway. Every commit is GPG-signed and carries no `Co-Authored-By` and no `Signed-off-by` trailer.

## Specs

**S1 — the keyboard's host writes are visible to the rewind (PR #2).**
Sources: CodeRabbit thread `4789826128` on `crates/tui/src/app.rs:518`; the audit comment's must-fix 1. `Cpu::push_key` writes three BIOS data bytes outside the journal (`crates/core/src/bios.rs` `push_key`), and `Cpu::step_back` restores only `undo.writes` (`crates/core/src/lib.rs` `step_back`), so after a rewind the guest's read is undone while the host's write survives and the ring can re-deliver a consumed keystroke or hide a queued one from `keys_waiting()`.
Acceptance: a test that pushes a key, steps until the guest reads it with `AH = 00h`, rewinds one step, and asserts head, tail, the eight entries and `keys_waiting()` are consistent — through `push_key` and `step_back`, never the buffer internals. Normal rewinds without intervening input keep working.
Check: `cargo nextest run --workspace`.

**S2 — a full ring does not drop host keys silently (PR #2).**
Source: the audit comment's must-fix 2. `crates/tui/src/app.rs` `forward_to_guest` discards the `bool` that `push_key` returns when the nine-slot ring is full; the CLI already checks it (`crates/cli/src/main.rs`).
Acceptance: with eight stale keys queued, a further keystroke is not lost without a signal: the user is told, and the guest is not lied to. The test goes through `forward_to_guest`'s public surface and asserts the signal.
Check: `cargo nextest run --workspace`.

**S3 — keys typed while the guest is not asking for one are not delivered (PR #2).**
Source: the audit comment's must-fix 3; the maintainer's decision: "Reenviar solo con la máquina corriendo"; and CodeRabbit's thread `4804194476` on this document, which found that "started and not finished" still lets a browsing key through after the first step. The maintainer's decision of 2026-12-04, verbatim: "Solo cuando el guest pide una tecla".
Acceptance: a key is forwarded only while the guest is asking for one — the machine sits at the BIOS keyboard's entry `F400:01C0` with nothing waiting in the buffer. A key typed while browsing the listing never reaches the buffer, before or after the first step. The rule is recorded where S18, `design/DESIGN.md` and `odd/HANDOFF.md` state the forwarding rule.
Check: `cargo nextest run --workspace`.

**S4 — the keyboard unit's tests and documents say what is true (PR #2).**
Source: the audit comment's should-fix list. (1) "the corpus is the evidence in the repository" is false — `re/extracted/` is gitignored — at `crates/core/src/bios.rs:136`, `crates/tui/src/app.rs:1534`, `crates/core/tests/bios.rs:1184`, `odd/tasks/video-bios.md:209`, `odd/HANDOFF.md:44` and `:693`; say "local gold, not committed". (2) `crates/core/tests/verify_keyboard.rs:333` lists `0x0012` — the valid size — among the invalid sizes, and the buffer is empty there, so the case asserts nothing and its message is false. (3) `crates/core/tests/bios.rs:133-148`'s `press()` writes the buffer internals and re-implements the wrap arithmetic instead of calling `Cpu::push_key`. (4) There is no core-level wrap-around test: add one that pushes 8, reads 1, pushes 1 and asserts the tail wrapped back to `0040:001E`. (5) `crates/core/src/bios.rs` `set_zero_flag` writes `SS:SP+4` unconditionally — correct for a real `INT` frame, but a guest reaching `F400:01C0` without an `INT` writes into arbitrary guest stack memory: document or guard it. (6) `crates/cli/src/main.rs:329`'s "N of the script's keys never reached the guest" counts only the unpushed tail; keys still waiting in the buffer are not counted. (7) A character with no set-1 code gets scan code 0 (`crates/core/src/bios.rs:390`, `crates/cli/src/main.rs:432`); state it in the `--keys` help. (8) `crates/core/src/bios.rs:119` and `odd/tasks/video-bios.md:191` say "seven entries, all of video" — two of the seven are not video (`0040:0010` equipment list, `0040:0013` memory size).
Acceptance: each of the eight claims is either corrected in the tree or, where the correction is a documented decision, recorded in this document's Log.
Check: `cargo nextest run --workspace`, plus `cargo fmt --all --check` and clippy.

**S5 — the keyboard unit's advisories (PR #2).**
Source: the audit comment's advisory list. (1) `crates/tui/src/app.rs:459`: `'q'` never reaches the guest, so a guest reading a line of text can never receive that letter. (2) `crates/tui/src/app.rs:435-441`: in the takeover `':'` opens the console, which then swallows every later key. (3) The CLI's exit status cannot distinguish "the step budget ran out while waiting for a key" from success. (4) A run that exhausts its budget waiting for input can fill the rewind journal with retries at the same BIOS address and evict earlier records, so `F6` cannot recover the pre-wait state.
Acceptance: each advisory is corrected or recorded as a decision with its reason in the Log.
Check: `cargo nextest run --workspace`.

**S6 — the graphics unit's test and documents say what is true (PR #4).**
Sources: CodeRabbit thread `4789826715` on `crates/core/tests/verify_graphics.rs:404`; the audit comment's should-fix 1, 2, 3, 5, 6. (1) The S27 test writes `13h` to `0040:0063` on one machine and then asserts the pixel service on a **fresh** machine from `calls`, so the assertion would pass even if writing `13h` at `0040:0063` did make the machine graphical: move the `CRTC_PORT` write into the `calls` setup callback and run the pixel service on that same machine. (2) The mode byte's **value** `13h` (`crates/core/src/bios.rs:639`) is presented as the IBM's own in the doc comment at `:145`, `odd/HANDOFF.md:89` and the PR body, while the offset is already declared an assumption at `bios.rs:148-150`: cite a source that shows `13h`, or state plainly that the value is this project's convention. (3) `0040:0063` is described as a port address at `odd/tasks/video-bios.md:320` and `odd/HANDOFF.md:753-754`; it is the byte that holds the CRTC base port number. (4) `odd/tasks/video-bios.md:330` (S28) still says "16 evenly spaced gray shades" while the shipped table is the VGA ladder. (5) Three undocumented fidelity gaps: a mode set does not clear the text page nor home the cursor; the text services are not gated on the mode; a guest that scribbles `13h` at `0040:0049` without `AH = 00h` gets the pixel functions with the text geometry of 80 columns — document each as a deliberate divergence or implement the IBM behaviour.
Acceptance: the S27 test runs the pixel service on the machine that carries `13h` at `0040:0063`; the four documentation claims are corrected; the three fidelity gaps are documented as deliberate divergences or implemented.
Check: `cargo nextest run --workspace`.

**S7 — the TUI's palette oracle is independent of the implementation (PR #4).**
Source: the audit comment's should-fix 4. `crates/tui/tests/verify_graphics.rs:80-337` is a byte-for-byte copy of `crates/tui/src/theme.rs:78-330`, so a transcription error present in both is invisible.
Acceptance: the oracle is transcribed independently, as `crates/core/tests/vga_dac_published.rs` already does, and a mutation of the implementation's table fails the oracle.
Check: `cargo nextest run --workspace`, plus a mutation check of one entry.

**S8 — the screen panel does not copy the framebuffer byte by byte (PR #4).**
Source: the audit comment's should-fix 7 and 8. `crates/debug/src/panels.rs:650-656` copies the 64 000-byte framebuffer one `read_u8` at a time; `Panels::of` builds `ScreenView` unconditionally, so in mode `13h` a 64 000-byte read and allocation happens even when a key handler only needs the disassembly length.
Acceptance: the framebuffer is copied in one slice; the screen view is not built when nothing reads it, or the cost is documented as deliberate.
Check: `cargo nextest run --workspace`.

**S9 — the right panel keeps every condition reachable (PR #5).**
Sources: the audit comment's blocker 1; CodeRabbit thread `4789871628` on `crates/gui/src/ui.rs:848`. `crates/gui/src/ui.rs:796-800` computes `below = (stack.len() + conditions.len() + 4) as f32 * row_height` and `height = (ui.available_height() - below).max(MEMORY_MINIMUM)`, so when `below` exceeds the available height the content becomes taller than the panel and the `SidePanel`'s clip rect cuts the stack and the conditions away; the comment above the code claims the opposite and `crates/gui/tests/verifier_independent_layout_probe.rs:139-146` only ever adds one breakpoint.
Acceptance: the stack and the conditions get their own bounded scroll area (or `below` is capped and scrolled inside it); a probe adds **20** breakpoints and watchpoints at 960x640 and 800x600 and asserts every condition row is inside the panel's clip rect and reachable by scrolling; short lists stay visible without scrolling.
Check: `cargo nextest run --workspace`.

**S10 — the GUI can move a panel cursor (PR #5).**
Sources: the audit comment's blocker 2; CodeRabbit thread `4789871619` (Major) on `crates/gui/src/ui.rs:766`. `crates/gui/src/app.rs` reads `ui.register_cursor`, `ui.flag_cursor` and `ui.condition_cursor` but nothing in `crates/gui/src` writes them; the register and flag grids draw their rows as plain labels. Register edits always target the first register, flag edits the first flag, condition edits the first condition, and `F9` can only toggle a breakpoint at the current instruction.
Acceptance: a click on a register, flag or condition row sets the matching shared cursor to that row's index, and the existing edit paths then target that row. `odd/tasks/gui.md` S9's "the GUI's actions mirror the TUI's" becomes true as written.
Check: `cargo nextest run --workspace`, plus a probe that selects a row and edits it.

**S11 — the controller's bookkeeping survives rewinds and loads (PR #5).**
Sources: CodeRabbit threads `4789871474`, `4789871490`, `4789871509` and `4789871521`; verified by the explorer. (1) `Debugger::load` (`crates/debug/src/debugger.rs:124-132`) keeps `finished`, `steps`, `executed`, `last_ran`, `status` from the previous program and `step` early-returns on `finished`, so a load after a halt never runs instruction one; a failed load leaves the old program intact. (2) `step_back` takes `last_ran` and retains away that address, so a second rewind removes nothing and one rewind of a loop's latest visit deletes the single deduped mark an earlier visit still justifies. (3) `steps` is incremented only in the `Ok` arm while `step_back` always decrements, so rewinding a faulted instruction decrements a step that was never counted. (4) `Edit::Condition { segment, offset, text }` (`crates/debug/src/panels.rs:120-127`) carries no kind or index, so a prompt opened on a watchpoint commits to the first breakpoint at that address, and two entries sharing an address are indistinguishable.
Acceptance: (1) `load` resets the execution state and the stop status after a successful load and keeps the old machine intact on a failed one. (2) Execution marks track every visit and a rewind removes only the last occurrence, leaving the marks unchanged when the CPU refuses a rewind — the maintainer's decision: "arreglar las marcas". (3) `steps` is decremented only for a step that was counted. (4) A condition prompt refuses a non-breakpoint entry, is bound to the selected breakpoint, and rejects the commit if that breakpoint was removed or replaced; an edit to an unchanged breakpoint still succeeds and the row preview stays scoped to that breakpoint.
Check: `cargo nextest run --workspace`.

**S12 — the GUI's input routing is correct (PR #5).**
Sources: CodeRabbit threads `4789871555`, `4789871563`, `4789871574` and `4789871582`; verified by the explorer. (1) `guest_key` (`crates/gui/src/app.rs:353`) and `guest_character` (`:371`) call `push_key` without `self.refresh()`, so the snapshot is stale. (2) `logic` (`:543`) clones `input.events` and dispatches all of them, and eframe 0.36.2's `update_logic_only` saves and re-prepends the raw input, so a hidden pass handles a retained `F8` and the next pass handles it again. (3) The key arm's guard (`:551`) uses `typing` captured once before the loop and omits `prompt_is_up()`, so in one batch `Text("g")` opens the goto and `ArrowLeft` still reaches the guest. (4) `crates/gui/src/ui.rs:235` returns a window-relative cursor while `:809` compares it with the row index `0..7`, so after a goto no byte is highlighted.
Acceptance: (1) the panels refresh after accepted guest input in both paths. (2) Events are dispatched only on a real UI pass, so a logic-only pass cannot execute a retained key twice, while a new visible pass still processes a new `F8`. (3) `prompt_is_up()` joins the non-function-key guard, preserving the explicit function-key exception. (4) The row cursor is row-relative and the first row still highlights.
Check: `cargo nextest run --workspace`.

**S13 — the GUI unit's tests prove what their names claim (PR #5).**
Sources: CodeRabbit threads `4789871527` and `4789871541`; the audit comment's should-fix list. (1) `crates/debug/tests/framebuffer_is_row_major.rs:107-114` uses the symmetric coordinate (1,1) and never pins offset 201, and its doc comment's column-major arithmetic is wrong. (2) `crates/debug/tests/the_shared_state_is_the_debug_crate_s.rs:199-205` describes `missing an operand` as both the project's and the reference's wording while the reference list says `stack overflow`. (3) `crates/tui/tests/verifier_t5c_the_tui_s_keys_are_the_baseline_s.rs` contains zero `assert` statements, so the S12 differential is not a gate. (4) `crates/tui/tests/shared_controller.rs:135-160` compares two hardcoded name lists, so adding a field to `App` tomorrow passes the test and shadows the controller's field through the `Deref`.
Acceptance: (1) an asymmetric coordinate with the marker asserted at the expected offset only, and the wrong arithmetic corrected. (2) The comment states the difference. (3) The baseline is written to a golden file in the tree, or the six values are asserted. (4) The guard detects a real shadowing field.
Check: `cargo nextest run --workspace`, plus one mutation per guard.

**S14 — the GUI does not rebuild its picture every frame, and its panels stay reachable (PR #5).**
Sources: the audit comment's should-fix list; CodeRabbit thread `4789871642`. (1) `crates/gui/src/ui.rs:552-556` and `:481-504` allocate and fill a fresh `Vec<Color32>` of 64 000 entries every frame, compare the whole slice against the cached `Arc` and copy the pixels twice more on change; `text_galley` (`:604-640`) rebuilds and re-shapes a 2000-cell `LayoutJob` every frame in text mode. (2) `ui.rs:906`'s disassembly `ScrollArea` is unbounded, so the source strip is pushed out of the central panel below the opening window size. (3) The header's "screen" button calls `open_screen_window` (open only) while `X` toggles, so the guest's screen cannot be closed with the mouse.
Acceptance: (1) the pixels and the galley are cached by framebuffer hash or frame id and reused. (2) The source strip's height is reserved before the disassembly is laid out, or both live in one scroll container. (3) The mouse can close the guest's screen.
Check: `cargo nextest run --workspace`, plus the layout probe at 960x640, 800x600 and 1400x1000.

**S15 — the GUI unit's claims match the tree (PR #5).**
Source: the audit comment's should-fix list and nits. (1) The PR body says the TUI's suite passes "unedited — its twelve pre-existing test files are byte-identical to the baseline's"; there are ten pre-existing files and two were edited with mechanical field-path renames. (2) "Nothing is written twice" is not literally true: `condition_entry()` exists twice, byte-identical (`crates/tui/src/app.rs:583`, `crates/gui/src/app.rs:246`), and the edit-prompt payload is built twice. (3) `odd/HANDOFF.md:462` says "973 passed" while `odd/tasks/gui.md:243` says "993 passed" for the same tree. (4) `crates/gui/Cargo.toml:22` requires `tracing-subscriber = "0.3.20"` while `gui.md` L3 says 0.3.23. (5) `crates/gui/src/app.rs:227-233`: `open_edit` with the Condition target and no breakpoints returns silently. (6) `crates/gui/tests/verifier_the_shadows_keep_the_controllers_signatures.rs:37-96` parses the GUI's source and pins implementation shape. (7) `crates/debug/src/panels.rs:58`: `Ui::screen_page` is unreachable through the controller. (8) The workspace build compiles Wayland on every gate run; `odd/tasks/gui.md` L3 overstates the requirement and `odd/tooling.md:128` still says `rust-version = 1.85` while `Cargo.toml:15` says 1.95.
Acceptance: every claim is corrected in the PR body, the documents or the tree, or recorded as a decision with its reason in the Log.
Check: `cargo nextest run --workspace`, plus a read-back of the corrected claims.

**S16 — the floor job follows the declared MSRV (PR #3).**
Sources: CodeRabbit thread `4789799286` on `.github/workflows/ci.yml:96`; the audit comment's should-fix 1. The job is named `Floor (rust 1.95)` and uses `dtolnay/rust-toolchain@1.95`: it names the version and never reads `rust-version` from `Cargo.toml`, so `odd/tasks/ci.md` S2 is unmet, `ci.md:106` (T4/A1) describes behaviour the file does not have, T4 carries no `Status:` line, and the PR body's claim is false.
Acceptance: the job reads the workspace `rust-version` after checkout and passes that value to the toolchain installation and to the job's displayed version; `ci.md` S2/T4, T4's `Status:` line and the PR body say what the file does.
Check: `cargo nextest run --workspace` is unaffected; the workflow file is read back and the claim is checked against it.

**S17 — the capture cache cannot mix sources (PR #3).**
Sources: CodeRabbit thread `4789799297` on `odd/research/extract_capture_oracle.py:75`; the audit comment's should-fix 2. The cache accepts captures by filename and gzip signature before the selected URL is consulted, `main` is a silent fallback at `:73-75`, and `:78` keeps a second independent copy of the same commit, so a local pinned rerun can reuse captures from a previous source and still report the fixed source commit.
Acceptance: the cache is namespaced by the complete base URL, the script fails loudly when `CAPTURES_BASE` is unset under CI, and it asserts `BASE.endswith(SOURCE_COMMIT)`; cache reuse is preserved when the base URL stays the same.
Check: the script's own tests or a run against two different bases.

**S18 — the workflows are hardened (PR #3).**
Source: the audit comment's should-fix 3 to 8. (1) No job in `ci.yml` has a timeout, so a hung `cargo nextest run --workspace` or the screenshot step holds a runner for GitHub's six-hour default. (2) Every action is pinned by mutable tag and `dtolnay/rust-toolchain@stable` floats the compiler, while `taiki-e/install-action@v2` installs the newest nextest. (3) `hardware-gate.yml` triggers on `push: branches: [main]`, a weekly cron and `workflow_dispatch` — there is no `pull_request`, so a pull request that breaks the 646 000-case gate merges green. (4) `ci.yml:167` sets `continue-on-error` at job level on `advisories`, so a tool-install failure leaves the run green. (5) The release binaries are built and never executed: the "program runs" step runs the debug profile and the matrix builds release while running the debug suite. (6) `ci.yml:15` `push:` has no filter, `hardware-gate.yml` has no `concurrency`, the apt block is duplicated verbatim in both Linux jobs, and nextest does not run doctests.
Acceptance: each item is corrected in the workflow files, or recorded as a decision with its reason in the Log.
Check: the workflow files are read back; `actionlint` if it is available.

**S19 — the CI unit's documents match the tree (PR #3).**
Source: the audit comment's should-fix 9. `odd/tasks/ci.md:126-129` says "the fetch that has no retry (A10 and A11)" while `extract_capture_oracle.py:164-176` already retries three times; `odd/tooling.md:128` says `rust-version = 1.85` while `Cargo.toml:13` says 1.95.
Acceptance: both statements are corrected.
Check: a read-back of both documents against the tree.

**S20 — each pull request is published after its own batch.**
The maintainer's decisions: "Sí, rebase y force-push a ambos remotos" and "Sí, responder y resolver".
Acceptance: after the last unit of a pull request, the branches above it are rebased onto it, every branch is pushed to GitHub (`origin`) and Codeberg, and every CodeRabbit thread of that pull request is answered with the commit that corrects it — or with the reason it was skipped — and marked resolved.
Check: `gh pr view <n> --json headRefOid,mergeable` and the thread states.

**S21 — the takeover does not forward the debugger's execution keys (PR #2).**
Source: CodeRabbit's thread `4804194464` (Major) on `crates/tui/src/app.rs:533`; the maintainer's decision, verbatim: "En la toma, las teclas de ejecución no se reenvían". In the takeover every key was forwarded, so `F8` stepped the machine and then wrote a keystroke into the guest's buffer, and that write threw the journal's records away: the next `F6` could not undo the step, and a second `F6` deleted what was left.
Acceptance: in the takeover `F5`, `F6`, `F7` and `F8` act on the machine and are not forwarded; characters and arrows still reach the guest, and `Ctrl-C` still quits. Repeated rewinds work while the takeover is open. The documents that state the takeover's rule say what the code does.
Check: `cargo nextest run --workspace`.

**S22 — the malformed-layout tests cannot pass on an ordinary empty buffer (PR #2).**
Source: CodeRabbit's thread `4804194457` on `crates/core/tests/verify_keyboard.rs:298-344`. The size loop never queued a key, so each case reported empty because the buffer started empty, and removing the size validation would not have changed the results; most malformed-offset cases set the head and the tail equal, which the read path treats as empty.
Acceptance: a key is queued before one layout field is corrupted; each invalid layout asserts that the service reports empty and that `push_key` returns `false`; `0x0012` stays as a valid control that still returns the queued key.
Check: `cargo nextest run --workspace`.

**S23 — only a guest that waits counts as waiting (PR #2).**
Source: CodeRabbit's thread `4804680914` on `crates/cli/src/main.rs`. The predicate that chose exit code 3 did not ask which function the guest wanted: `AH = 01h` only asks whether a key is there and answers at once, so a run whose budget ended inside that check left with the code of a guest that was waiting.
Acceptance: the question is asked in one place, `Cpu::asking_for_a_key`, and it is asked with `AH = 00h` in it — only that function waits on an empty buffer. The TUI's forwarding and the runner's exit code ask the same question.
Check: `cargo nextest run --workspace`.

**S24 — exit code 0 does not promise a halt (PR #2).**
Source: CodeRabbit's thread `4804680901` on `crates/cli/src/main.rs`. A run whose budget ran out outside a keyboard wait returns `0`, so a caller can mistake an unfinished run for a completed program.
Acceptance: `0` is described as the runner's successful outcome, which also covers a budget exhausted outside a keyboard wait, in the runner's `--help` and in `odd/tasks/headless-runner.md`.
Check: a read-back of the help and of the document against the code.

**S25 — the repository's CodeRabbit configuration parses (every PR).**
Source: every CodeRabbit comment on every pull request carries the warning "`.coderabbit.yaml` has a parsing error and default settings were used instead", with the parser's own message: `duplicated mapping key in ".coderabbit.yaml" (145:5)`. The `gitleaks` key is written twice — once in the group of the tools that are on and once in the group of the tools that are off — so the configuration the maintainer wrote never reached the reviewer that was meant to use it.
Acceptance: the file has no duplicated mapping key and parses; the warning is gone from the next review. The fix rides the stack, so it lands on `main` when PR #2 merges.
Check: the file parses with a loader that refuses duplicated keys.

## Tasks

| ID | Spec | Route | Status | Commit |
|---|---|---|---|---|
| T1 | S1, S2, S3 | inline | done | `48b9c93` |
| T2 | S4 | delegated (gentle-ai-worker) | done | `7db8fe8` |
| T3 | S5 | delegated (gentle-ai-worker) | done | `b38206d` |
| T4 | S20 (PR #2) | inline | pending | — |
| T5 | S6 | inline (parent) | done | `2a90ffe` |
| T6 | S7 | inline (parent) | done | `ddd9dd6` |
| T7 | S8 | inline (parent) | done | `09dbbde` |
| T8 | S20 (PR #4) | inline (parent) | done | `ec6056b` |
| T9 | S9 | inline | pending | — |
| T10 | S10 | inline | pending | — |
| T11 | S11 | inline | pending | — |
| T12 | S12 | inline | pending | — |
| T13 | S13 | inline | pending | — |
| T14 | S14 | inline | pending | — |
| T15 | S15 | inline | pending | — |
| T16 | S20 (PR #5) | inline | pending | — |
| T17 | S16 | inline | pending | — |
| T18 | S17 | inline | pending | — |
| T19 | S18 | inline | pending | — |
| T20 | S19 | inline | pending | — |
| T21 | S20 (PR #3) | inline | pending | — |
| T22 | S3 (amended) | delegated (gentle-ai-worker) | done | `4a7fb84` |
| T23 | S21 | delegated (gentle-ai-worker) | done | `4a7fb84` |
| T24 | S22 | delegated (gentle-ai-worker) | done | `2821aba` |
| T25 | S23 | inline (parent) | done | `a946017` |
| T26 | S24 | inline (parent) | done | `a946017` |
| T27 | S25 | inline (parent) | done | `ea707d7` |

## Log

**L1** — the maintainer's request, verbatim:

> Verifica los comentarios, observaciones y correciones señaladas en cada uno de los PRs abiertos dentro de nuestro proyecto.
> Planea la correción y aplicación de cada una de ellas en su respectivo PR antes de seguir progresando con la construcción del proyecto fuera de estos PRs.

**L2** — verification, 2026-12-04. The four heads are unchanged since the audit (`c03097b` #2, `0daaa4a` #4, `18cfdd7` #5, `f46afc8` #3), so every audited finding still stands; all 17 CodeRabbit review threads are `resolved=false` and `outdated=false`. The 11 findings of #5 that the audit had left unverified were verified by a read-only explorer: 9 confirmed, 1 partially true (the symmetric coordinate in `framebuffer_is_row_major.rs:107-114`, whose asymmetric cases are already pinned at `:74-98`), 1 **false** — the "Enter delivered twice" claim, because egui-winit 0.36.2 never emits `Event::Text("\r")` (`is_printable_char` rejects control characters). The three must-fix items of #2 were re-confirmed by reading `c03097b`. Nothing was executed: the explorer had `bash` denied, so the empirical proof of every "reasoned, not measured" claim arrives with the RED test of its unit.

**L3** — the maintainer's decisions, 2026-12-04, verbatim:

> "Los tres niveles (los ~65 hallazgos)"
> "Sí, rebase y force-push a ambos remotos"
> "Sí, responder y resolver"
> "Reenviar solo con la máquina corriendo + arreglar las marcas (Recomendado)"

**L4** — route declaration. Every task starts inline: each unit is one understood change on its own branch, and the stack is sequential because each pull request's batch must be rebased onto the one below it. The context backstop and the parallel-writer trigger are the only reasons that will move a unit to a delegated writer; the parent owns git, the rebases and the pushes.

**L5** — forecast. About 3 000 authored changed lines across 21 tasks, well over the 400-line heuristic; the units are cut by behaviour, not by size, and the delivery strategy is `ask-on-risk` on the existing stack — no new pull request is opened.

**L6** — a known environmental failure, 2026-12-04. `emo8067-cli::examples every_example_leaves_the_state_it_is_pinned_to` fails on `feat/bios-keyboard` with all 85 examples reported as changed. It fails identically with every change of this unit stashed, so it is not this unit's: the pinned state and the local goldens (`re/extracted/`, gitignored) disagree. The audit did not see it because its sandbox had no goldens and the gate stood aside. The gate is not this plan's to fix, and every unit reports it as pre-existing.

**L7** — T1 is in, 2026-12-04. The three must-fix items of PR #2, in `48b9c93`. **The journal choice**: CodeRabbit allowed either recording the host's three writes in the journal or discarding the records that precede a successful `push_key`; this tree takes the second, because recording them would make `Cpu::step_back` undo a write that was not an instruction, and the TUI's `step_back` would then decrement `steps` and drop an execution mark for a keypress. The rewind refuses instead, and the status line says `the history was discarded by a key the host wrote`. **The running rule**: the machine executes only inside `step` and `run_to_the_next_breakpoint`, and neither polls the keyboard, so "running" is `steps > 0 && !finished` — the state the guest is left in between two of the user's runs. **Evidence**: RED at `c03097b` on the three new tests; GREEN 827 of 828, `cargo fmt --all --check` exit 0, `cargo clippy --workspace --all-targets --all-features -- -D warnings` exit 0, the 646 000-capture gate green. The suite's existing S18 tests were updated to the new rule: a machine that has not started takes no keys.

**L8** — T2 is in, 2026-12-04, in `7db8fe8`, written by a delegated worker in the isolated worktree `pr2-reviews` (the main checkout is shared with a second writer and is not touched). All eight findings of S4: the corpus claim in six places, the two non-video entries of the BIOS data area, the valid size `0x0012` out of the invalid list (with a keystroke waiting in the ring before the size is scribbled), `press()` gone in favour of `Cpu::push_key`, the new wrap-around test, `set_zero_flag` documented rather than guarded, the CLI's count now the refused tail plus `keys_waiting()`, and the `--keys` help's scan code 0. **Evidence**: RED on `keys_left_waiting_in_the_ring_are_counted_as_keys_that_never_reached_the_guest` (empty stderr before the count changed); GREEN 830 of 830, fmt and clippy exit 0. **Native assessment** over the diff: `risk: medium`, `review_due: false`, `review_due_reason: under_budget` — no review started, and the boundary stays where it is. In this worktree `re/extracted/` is absent, so the 85-example gate has no inputs and stands aside; the pre-existing failure of L6 therefore does not appear here.

**L9** — T3 is verified, 2026-12-04. S5's four advisories, written by a delegated worker and checked by an independent verifier, because the unit names high-risk item 3: the runner's exit status is a contract others consume. **A1** — in the takeover `q` is the guest's key and `Ctrl-C` quits; **A2** — `:` is the guest's key there, and the console is reached by closing the takeover first; **A3** — the runner returns `3` when the step budget ran out while the guest was asking for a key, `0` for a budget spent without waiting for one, and `1` and `2` are unchanged; **A4** — a documented limit in `odd/tasks/video-bios.md`, and no journal policy changed. **The verifier's own evidence**: 833 of 833 and 239 of 239 green, fmt and clippy exit 0, seventeen probes of its own — sixteen green on the candidate and eight RED at the baseline `1d8a01c` — and nine pre-existing runner command forms byte-identical on both binaries, only the exit code and the `--help` block differing. **No blockers.** The native assessment reads the diff as `risk: medium`, `review_due: false`, `review_due_reason: under_budget`. The verifier's probes are added to the tree as `crates/tui/tests/verifier_t3_s5_takeover_keys.rs` and `crates/cli/tests/verifier_t3_s5_exit_codes.rs`, less the one probe whose premise was false.

**L10** — follow-ups the verifier found, 2026-12-04. All six were reproduced identically at the baseline `1d8a01c`, so none is T3's defect, and none is in the sixty-five findings this plan was cut from: (1) closing the takeover with `x` or `Esc` also delivers that key to a running guest; (2) while the help or the goto prompt is open in the takeover `Ctrl-C` is swallowed, so "`Ctrl-C` is the way out" holds only with no prompt open — worth its own unit, because A1 made `Ctrl-C` the only exit; (3) `q` in the takeover of a machine that takes no keys neither quits nor arrives, and the status bar's hint covers it; (4) a budget spent at the keyboard's entry with a key waiting returns `0`, which is what `odd/tasks/headless-runner.md` says; (5) `odd/tasks/tui.md:916` and `odd/HANDOFF.md:270` still say "`q` quits" unqualified, in dated history; (6) `odd/tasks/video-bios.md:643` is still accurate.

**L11** — the second writer, 2026-12-04. `feat/gui` moved to `b2814e8` (`test(gui): the X key toggles the guest's screen`) and `feat/ci` to `8b041ac` (`docs: T4 is covered by the pull requests' review plan`): another session is working from this same document on PRs #5 and #3. `feat/bios-keyboard` and `feat/graphics-modes` have not moved. **T4 is therefore narrowed**: this plan lands only PR #2's batch on `feat/bios-keyboard` — a branch nobody else touches — and answers and resolves PR #2's CodeRabbit thread; the rebase and force-push of the upper branches is not done, because it would overwrite that session's commits.

**L12** — CodeRabbit re-reviewed PR #2, 2026-12-04, after `c27ba52` landed on both remotes. Thread `4789826128` is marked addressed and resolved. Three new threads, and this plan's answer to each:

- `4804194457` (Minor, `crates/core/tests/verify_keyboard.rs:298-344`) — the malformed-layout tests pass on an ordinary empty buffer, because the size loop never queued a key and most malformed-offset cases set the head and the tail equal. **T24**, spec **S22**. Test quality, corrected without a decision.
- `4804194464` (**Major**, `crates/tui/src/app.rs:533`) — in the takeover the debugger's execution keys were forwarded, and each successful `push_key` threw the journal's records away, so a repeated rewind broke. The maintainer's decision, verbatim: *"En la toma, las teclas de ejecución no se reenvían"*. **T23**, spec **S21**.
- `4804194476` (**Major**, `odd/tasks/pr-reviews.md:113`) — `the_guest_is_running` excluded only the state before the first step, so a key typed while browsing still reached the guest afterwards. The maintainer's decision, verbatim: *"Solo cuando el guest pide una tecla"* — the machine sits at the BIOS keyboard's entry `F400:01C0` with nothing waiting. **T22**, and **S3 is amended** to say it.

T1's journal choice stands; the takeover's forwarding of the execution keys is what made it visible, and T23 removes that.

**L13** — T22, T23 and T24 are in, 2026-12-04. The worker that wrote them ran out of tokens in the middle of the unit; the parent finished it: the status bar's new hints were too long for the machine's state to stay visible at 40 columns (the takeover screen test caught it), clippy's `manual_range_patterns` wanted a range instead of `F(5 | 6 | 7 | 8)`, and the test file kept a helper nothing used. **T22** — the core answers "is the machine asking for a key" in one place, `Cpu::asking_for_a_key`: not halted, `CS == F400`, `IP == 01C0`, nothing waiting; the TUI forwards a key only then, and the runner's exit code 3 asks the same question. **T23** — in the takeover `F5`, `F6`, `F7` and `F8` act on the machine and are not forwarded, so no keystroke is written after a step, the journal keeps its records, and a repeated rewind works with the takeover open. **T24** — each malformed layout case queues a keystroke, scribbles one field at a time so the ends are not equal, and asserts empty **and** `push_key` false; `0012h` stays the valid control. **Evidence**: RED by differential — with the three source files reverted and the new tests in place, `s18_a_key_typed_while_the_guest_is_not_asking_does_not_reach_it`, `s18_a_key_typed_while_a_key_is_waiting_does_not_reach_the_guest` and `vt3_the_debugger_keys_still_act_in_the_takeover` fail; GREEN 850 of 850, fmt and clippy exit 0. **T24's mutation**: with the size validation and the ring layout validation removed from the core, `s14_a_guest_that_scribbles_the_size_word_sees_an_empty_buffer` and `s14_a_guest_that_scribbles_the_ends_sees_an_empty_buffer` fail — under that mutation they passed before this unit.

**L14** — a third review round, 2026-12-04, at 19:14 UTC, two more threads on PR #2, both on the runner's exit code that T3 added. The worker that wrote T22–T24 had run out of tokens, so the parent wrote these two units itself. **S23** — the predicate that chose exit code 3 never asked which function the guest wanted, so `AH = 01h` — which only asks whether a key is there and answers at once — left a run with the code of a guest that was waiting. The question is asked now in one place, `Cpu::asking_for_a_key`, and it is asked with `AH = 00h` in it: only that function waits on an empty buffer. **S24** — exit code 0 is the runner's successful outcome and it does not promise a halt: a run whose budget ran out anywhere else ends with 0 as well, and the help and `odd/tasks/headless-runner.md` say so now. **Evidence**: RED on `s18_the_machine_asks_for_a_key_only_when_ah_is_00h`, `a_run_that_spends_its_budget_in_the_key_check_is_still_a_success` and `vt3_the_help_names_the_four_exit_codes`; GREEN 852 of 852, fmt and clippy exit 0.

**L15** — PR #4 is corrected, 2026-12-04, in three units written by the parent. **The integration came first**: PR #4's branch was rebased onto the new `feat/bios-keyboard` (`05edaef`), and three files conflicted — the runner's count of the keys that never reached the guest (the base's count is the refused tail plus the keys still waiting, and it won), the runner's test of that count, and the core's keyboard tests, where PR #4's own `press()` helper was rewritten to go through `Cpu::push_key` so the unit's rule holds on both sides of the stack. After the rebase: 890 of 890 green, fmt and clippy exit 0. **T5** — the S27 test asks the pixel service on the machine that carries `13h` at `0040:0063`, the mode byte's value is declared this project's own convention, `0040:0063` is the byte that holds the 6845's base port, S28 names the VGA ladder's greys, and the three divergences from the IBM (no text page cleared, no cursor homed, the text services not gated on the mode, and a scribbled `13h` with eighty columns of text geometry) are written down in the core. **T6** — the palette oracle says that its values are transcribed from the published page's own `VGA_PALETTE VgaColors[256]` literal and not from the implementation, and it names the ladder. **T7** — the framebuffer is copied in one slice instead of sixty-four thousand reads, and the screen view's cost is said out loud. **The mutations that prove them**: with the mode also read from `0040:0063`, `s27_the_mode_is_one_byte_at_0040_0049_and_not_at_0040_0063` fails; with the DAC's twentieth entry moved by one, `s28_the_palette_is_the_published_table_every_entry` fails. Both passed before their units.
**L16** — T27 is in, 2026-12-04: the repository's own CodeRabbit configuration did not parse. Every review on every pull request carried the warning "`.coderabbit.yaml` has a parsing error and default settings were used instead", and the parser's own message named the line: `duplicated mapping key in ".coderabbit.yaml" (145:5)`. The `gitleaks` key was written twice — once among the tools that are on and once among the tools that are off — so the settings the maintainer wrote on 2026-12-04 never reached the reviewer meant to use them. The duplicate is gone, and the file parses with a loader that refuses duplicated keys. **The fix rides the stack**: PR #2 is the branch that merges into `main` first, so the configuration is whole on `main` when PR #2 lands.
