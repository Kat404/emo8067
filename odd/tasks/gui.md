> **Historical Rust-era plan — superseded and kept for the record.** The
> implementation is now the Blood package on `main` (PR #9 merged at
> `e6fc1ef`, 2026-12-30). See `README.md` and `odd/tasks/blood-rewrite.md`.

# The GUI — the debugger's second face

Objective: the debugger gets a window. The same panels the TUI draws, in a
window a person can click, with the guest's screen drawn as real pixels —
because the panel model is already the product and ratatui and egui are two
renderers of it. Branch: `feat/gui` (from `feat/graphics-modes`'s tip). Delivery:
five work units, one commit each, one independent verifier. Test runner:
`cargo nextest run --workspace`.

**Risk: item 3 and item 5** — the unit adds the heaviest dependency the
project has ever taken (eframe pulls winit and wgpu), and it moves shared
state out of the TUI crate into the debug crate, which every front end
consumes.

Written 2026-11-25, after the maintainer chose the unit: "T18: la GUI".

## Why this and not more

The project's own research recommended the opposite — "TUI primary, GUI
secondary" (`odd/research/features-and-ux.md` §4.3) — and the maintainer
chose the GUI anyway. That is the decision, and this unit is its shape.

The research's rule still governs what a GUI here is: "the GUI is secondary
and deferred, and it should be built as a *view layer over the same panel
model the TUI defines*, not as a separate design. If the panel model is
wrong, a GUI makes it wrong twice as expensively. **The panel model is the
product; ratatui and egui are two renderers of it**" (§4.3). The crate
already says so: `emo8067-debug`'s own doc reads "the TUI and the GUI are two
renderers of the same model", and `Panels::of(cpu, ui)` reads "Nothing here
reads a terminal: the same call serves the TUI and the GUI".

The reference solved the same problem with **37 forms** (`re/FINDINGS.md:21`),
most of them small modal viewers, and the research's own lesson is to invert
that: "That is the main UI lesson to invert" (§4.2).

## The three decisions, the maintainer's own words

- **"La GUI de depuración, al lado de la TUI"** — the debugging GUI,
  beside the TUI. The reference is a debugger first: its screen window is a
  passive viewer of the guest's page, and the TUI's existing surface covers
  every panel the reference has **except** the source *editor* and the build
  pipeline — and this project has neither.
- **"egui 0.36.2 y el MSRV sube a 1.95"** — the version the plan already
  names (`odd/tasks/emu8067-foss.md:75`), with `App::ui` + `App::logic`
  and **not** the tutorial's `App::update`, which does not compile on 0.36
  (`odd/research/documentation-guide.md:834`-`:851`). The workspace's
  declared floor rises from 1.85 to 1.95, which is honest: ratatui 0.30.2
  already declares 1.88, so the floor was already below the TUI's.
- **"La GUI primero"** — T17 (packaging and CI) waits.

## Specs

- **S1** — The GUI is a **second renderer of the same panel model**, not a
  second design. The machine is read for the screen in exactly one place,
  `Panels::of(cpu, ui)` (`crates/debug/src/panels.rs:471`-`:501`), and the
  GUI draws what the TUI draws. The GUI adds no second reading of the
  machine's memory, no second disassembly, and no second evaluator.
- **S2** — The GUI is its own crate, `emo8067-gui`, and it depends on
  `emo8067-core`, `emo8067-debug` and `emo8067-asm` — **and on nothing
  else of the project's own**. `emo8067-core` and `emo8067-asm` keep their
  empty `[dependencies]`: "the core never formats a string, never opens a
  socket, and never knows a window exists"
  (`odd/research/features-and-ux.md:604`-`:607`). The GUI is a consumer of
  the core, never its dependency.
- **S3** — The toolkit is `egui`/`eframe` **0.36.2**, with eframe's default
  features **off** (`default-features = false`), so the crate's own features
  are exactly `default_fonts`, `glow`, `wayland`, `wgpu` and `x11` — and not
  `default`. **`glow` is one of them, and it is deliberate**: the window
  comes up on the Vulkan path first and the OpenGL one second, so a host
  with no usable Vulkan adapter — a VM, a CI image, a vendor-locked GPU —
  still gets a window (`crates/gui/src/window.rs`), and **both** paths were
  seen to open a window on this machine. eframe's own `wgpu` feature brings
  `egui-wgpu` and `wgpu_no_default_features` with it, and those are
  eframe's doing and not the crate's choice. **eframe's `accesskit` feature
  stays off**, because the accessibility story this project has is the
  TUI's (`odd/research/documentation-guide.md:869`-`:873`); egui 0.36.2
  depends on the accesskit *crate* unconditionally, so the crate is in the
  tree and the platform bridge is not. `arboard` and `smithay-clipboard`
  arrive with egui-winit's `clipboard` feature, which is eframe's own
  choice and not trimmable without patching eframe. The workspace's
  `rust-version` rises to **1.95**, the version egui 0.36.2 declares. The
  entry point is `eframe::run_native` and the app is `App::ui(ui, frame)`
  plus `App::logic` — **never** `App::update`.

- **S3a** — **The floor's rise is not a metadata change.** Clippy applies
  what the declared floor allows, so at 1.95 two lints it suppressed at
  1.85 become live (`collapsible_if`, which suggests let-chains, and
  `manual_is_multiple_of`, which suggests `is_multiple_of`). The sites
  that trip them are the project's own, and the project writes them the
  way the new floor wants them written — the lints are **not** muted
  workspace-wide.
- **S4** — The window carries the debugger's panels: the disassembly, the
  registers and the flags, the memory window, the stack, the conditions,
  the console and the source strip. That is the TUI's set, and the TUI's
  set is the reference's set minus the editor and the build pipeline.
- **S5** — **The guest's screen is drawn as real pixels.** In the graphical
  mode the window shows the framebuffer's 320×200 pixels, one pixel to a
  pixel, with the DAC's own colours — the one thing the GUI does better than
  the TUI, which draws blocks of pixels coloured with the average of the
  block (`odd/research/features-and-ux.md:333`). In the text modes it is
  the character grid, as the TUI draws it.
- **S6** — **Every panel is one click away.** No keymap is needed to reach
  a panel: that is the research's own argument for the GUI — "the dock at
  the bottom right: variables, stack, devices and the guest screen are one
  click away without a keymap. That is the accessibility and discoverability
  argument for the GUI" (§4.2). The GUI keeps the TUI's keyboard shortcuts
  as well; it does not replace them.
- **S7** — **The state the two front ends share moves into
  `emo8067-debug`.** Today it does not: the per-pane cursors live in the
  TUI's `App` (`crates/tui/src/app.rs:208`-`:266`), the console's **parser**
  lives in the TUI crate (`crates/tui/src/console.rs:238`-`:270`), and the
  edit, goto and condition prompts are the TUI's own windows. The GUI needs
  all three, so they move to the crate the panel model already lives in —
  **moved, not duplicated**.
- **S8** — The console is the reference's: its ten words and the
  expression evaluator that goes with them
  (`crates/debug/src/expr.rs:494`-`:516`). The GUI parses the same words
  and refuses the same five refusals (`re/FINDINGS.md:76`).
- **S9** — The GUI's actions mirror the TUI's: step, step back, step over,
  run to the next breakpoint, the breakpoints, the watchpoints, the
  conditions, the edit, the goto, the console and the guest's screen. The
  **guest's keys reach the guest** through the BIOS's own door — the same
  `push_key` the TUI uses — and not by writing the machine's memory.
- **S10** — The core is untouched: the GUI reads the machine through
  `Cpu`'s public surface (the registers, the memory, the history, the stop
  reason, the BIOS's video state) and nothing else.
- **S11** — The tree stays green, and the TUI keeps working: the GUI is a
  new crate and a new binary; the runner and the CLI do not change (S12),
  and the TUI's own tests keep passing — except where S7 moves the console
  and the cursors, which move with their tests.
- **S12** — The headless runner and the CLI do not change **in behaviour**.
  The GUI is a front end; the runner must keep working over SSH and in CI,
  which is the research's own reason for the TUI being primary
  (`odd/research/features-and-ux.md:324`-`:334`). The CLI's *source* may
  change for the floor's lints (S3a), and the verifier's own differential
  proves the behaviour is byte-identical: the golden dump, the
  disassembly, the missing file's refusal and the help text are the same
  bytes as the baseline's.

- **S13** — The docs move with the change: `design/DESIGN.md` gains the
  window's shape and says that the panel model is the product, and the
  handoff's "Where the tree stands" carries the new front end.

## Out of scope

- **The source editor and the build pipeline.** The reference's shape
  (b) needs both, and this project has neither: the assembler has no
  `#make_bin#`, `#make_com#`, `#mem=...#` or `#directive=` yet
  (`odd/HANDOFF.md:756`-`:764`), and the `.symbol`, `.debug` and `.binf`
  sidecars do not exist.
- **The reference's 37 forms**, and the multi-window arrangement the
  research calls "exactly the failure mode to avoid" (§4.2).
- **Accessibility.** egui renders to a canvas and a screen reader sees an
  unlabelled bitmap; the research is blunt that "accessibility work is a
  separate project" (§4.2). The TUI keeps that story.
- **T17**, packaging and CI. The maintainer chose the GUI first.

## Tasks

- **T1** — The crate, the dependency and the first window. S2, S3, S10:
  the workspace gains `crates/gui` (`emo8067-gui`), egui/eframe 0.36.2
  with eframe's defaults off, the MSRV at 1.95, `eframe::run_native`, and
  a window that draws the disassembly from `Panels::of`. The core and the
  assembler keep their empty dependency lists.
- **T2** — The shared state. S7, S8: the per-pane cursors, the console's
  parser and the prompts' state move into `emo8067-debug`, with their
  tests; the TUI uses them from there.
- **T3** — The panels. S4, S6: the registers and the flags, the memory
  window, the stack, the conditions and the source strip get their widgets,
  and every panel is reachable without a keymap.
- **T4** — The guest's screen. S5: the 320×200 framebuffer as real pixels
  with the DAC's colours, and the text modes as the character grid.
- **T5** — The actions and the keys. S9, S12, S13: the debugger's
  actions, the guest's keys through the BIOS's door, the docs, and the
  handoff. **Three work units, in this order, all inline.**
  - **T5a — the debugger's controller moves into `emo8067-debug`.** The
    actions live in the TUI's `App` today (`crates/tui/src/app.rs`,
    1 522 lines), and the GUI has none of them: it can draw the panels
    and it cannot drive the machine. The actions are the debugger's, not
    the TUI's, so they move **moved, not duplicated** (S7's rule) into a
    `Debugger` that owns the machine, the breakpoints, the console, the
    UI's state and the status. The TUI's `App` keeps its own surface —
    its keymap, its panes, its windows — and calls the controller.
    *Route: delegated to `gentle-ai-worker`.* Trigger evidence: the
    **parallelism** reason does not apply — the units are dependent and
    share edit surfaces, T5b needs T5a's controller and T5a touches the
    crate T5b builds on — but the **context backstop** does: this
    session's parent context is long, and T5a is the next bounded unit
    to keep thin. The parent owns the commits. Status: **done**, and
    verified by an independent verifier that found no blocker.
  - **T5b — the GUI's actions.** Every action of S9 reaches the machine
    through the shared controller: step, step back, step over, run to
    the next breakpoint, the breakpoints, the watchpoints, the
    conditions, the edit, the goto, the console and the guest's screen.
    The panels' own snapshot is invalidated when the machine moves.
    *Route: inline.*
  - **T5c — the guest's keys and the docs.** The keys reach the guest
    through the BIOS's own `push_key` door — the same one the TUI uses —
    and never by writing the machine's memory (S9). The docs move with
    the change (S13): `design/DESIGN.md` gains the window's shape and
    says that the panel model is the product, and the handoff's "Where
    the tree stands" carries the new front end. *Route: inline.*

## Log

- **L12 (2026-12-02).** **The correction is in: a prompt takes the keyboard, and
  the letters are characters.**
  - **Two advisories, and both were this project's own errors.** The
    independent verifier that T5c owed found **no blocker** and every
    spec met, but it measured two things the unit got wrong.
  - **A prompt that is up is modal.** The edit and the goto ask egui for
    the keyboard while they are up, and the app routes the characters into
    the prompt that is open, so the guest's keyboard never gets a word of
    what the user types into it. Before, the prompt's text stayed empty
    and **the guest received the keystrokes instead**: the rule was the
    TUI's and the consequence was not, because the TUI's prompts are
    modal and egui focuses a field when it is clicked.
  - **The console's command line is deliberately not modal.** It is always
    on screen, so a standing request for the keyboard would take it from
    the guest for the whole session, and the guest's keys would never
    arrive — the feature T5c exists for. It keeps egui's own focus, and
    the app's guard gives it its keys while it has the keyboard.
  - **The debugger's letters are decided by the CHARACTER**, the way the
    TUI decides them. **One list** now, from which both the keymap and
    the text path are derived: there is no second list to drift, and a
    shifted letter is the guest's character and does nothing to the
    debugger. Before, shift+W set the watchpoint **and** reached the
    guest, because the keymap bound the key and the text path excluded
    the character.
  - **The keys probe now asserts what the keys DO** instead of reading the
    GUI's source text: F8 steps and counts on the controller, F6 steps
    back, F9 sets a breakpoint, w sets a watchpoint, e opens the edit, g
    opens the goto, x opens the guest's screen, and none of them reaches
    the guest. The previous version pinned the literal `egui::Key::W =>`
    arm, which constrained the **implementation** rather than the
    behaviour, and would have broken any one-list refactor. **A probe of
    one unit dictating the shape of the next** is on the record twice now,
    and this is the fix for the second time.
  - **The RED and the GREEN.** The two measurements fail first — the
    prompt's text is empty and the guest has the four keystrokes; the
    shifted letter sets the watchpoint and reaches the guest. Both pass
    now, the GUI's crate is 92 passed and 0 failed, and the whole suite
    is **987 passed and 0 failed** at that head (the 993 count belongs to
    `feat/ci`, after PR #3 added its tests). The TUI's suite passes: its
    ten pre-existing test files exist, eight are byte-identical to the
    baseline and two (`drawing.rs`, `screen.rs`) were edited with
    mechanical field-path renames, and the six lines its baseline probe
    prints are byte-identical to the verifier's recorded baseline.
  - **The verifier's three probes are in the tree**, copied unedited: the
    guest's keys take the BIOS's own door, the scan codes are the set 1,
    and the TUI's keys are the baseline's keys.

- **L11 (2026-12-01).** **T5c is in: the guest's keys reach the guest, and the
  docs moved with it.** The GUI unit is closed.
  - **The door is the BIOS's, and it is one.** The keystroke goes into the
    keyboard buffer the BIOS keeps in its data area, with the scan code
    of the IBM PC's set 1 and the ASCII character the guest reads —
    **never a write to the machine's memory to fake a keystroke** (S9).
    The door is the controller's new `push_key`, and the TUI's
    `forward_to_guest` calls that same door instead of the machine's, so
    the two front ends fill the guest's keyboard one way and not two.
  - **The GUI's rule is the TUI's**: a key the debugger does not bind is
    the guest's. The characters arrive as egui's text events and each
    ASCII character is the guest's, with the core's own scan code, so a
    shifted character carries the code of the key it was made on. The
    special keys are the TUI's table mirrored, and every constant comes
    from the core. A key the set has no code for is skipped, as the TUI
    skips it: it would reach the guest as a NUL the guest cannot tell
    from a real one.
  - **The RED and the GREEN.** The new test fails four of four at the
    baseline — the keystroke is not waiting in the BIOS's buffer, the
    character does not carry the set 1 scan code, the guest's `INT 16h`
    reads no scan code, and the debugger's own key did not even reach the
    debugger, because the old `logic` took only the first key of a frame.
    Four of four pass now, and they observe the door **the way the guest
    does**: the buffer's ASCII and scan code at `0040:001E` and `001F`,
    the **tail advanced** — which a hand-written buffer would not do —
    and the guest's `INT 16h` reading `AH` as the scan code and `AL` as
    the character.
  - **The PRESERVE.** The suite is **973 passed and 0 failed**, the
    verifier's six probe files still pass unedited, the TUI's suite is
    untouched and passes unedited, and the core, the assembler and the
    CLI are not touched at all (S12).
  - **The docs (S13).** `design/DESIGN.md` is the debugger's design now:
    it gained the section that says **the panel model is the product**
    — ratatui and egui are two renderers of it — and the section that
    draws the window's shape, and the TUI's own sections are kept,
    because they are still true. The handoff's "Where the tree stands"
    carries the second front end.
  - **The keys the two front ends must agree on and do not.** In the GUI,
    `q`, `?`, `1`–`5`, `b`, `:`, `Tab`, `Esc`, the arrows and `PageUp`
    and `PageDown` reach the guest, because the GUI binds none of them:
    it has no panes, no focus and no windows. Most of that follows from
    what the GUI is; **the arrows are the one that matters**, because
    the TUI's takeover sends them to the guest precisely because the
    guest wants them most. The GUI's cursor is what settles it.
  - **Two advisories the writer raised himself, and they are the shape's
    price.** The keymap binds the debugger's **keys** while the text
    path excludes its **characters**, so a fifth debugger letter would
    have to be added to both lists; and shift+letter does both in the
    GUI — the watchpoint *and* the guest's character — where the TUI
    gives only the guest's character. The second is the previous unit's
    keys probe holding the shape: it pins the `egui::Key::W` arm, so the
    keymap could not be folded into one list without breaking it. **A
    probe of one unit dictating the shape of the next** is the pattern
    to watch, and it is now twice on the record.

- **L10 (2026-12-01).** **T5b is in: the GUI drives the machine.**
  - **The gap T5a left.** The GUI could draw the panels and nothing else:
    no step, no breakpoint, no edit, no goto, no console. It held the
    pieces apart — its own machine, its own breakpoints, its own console,
    its own UI's state — so it was a second debugger that could not drive
    anything.
  - **The GUI holds the same controller the TUI holds**, and derefs to it
    the same way, so the two front ends are one debugger with two faces.
    The state and the actions live in the debug crate, once. Every action
    is a **delegation to the controller and a rebuild of the snapshot**:
    step, step back, step over, run to the next breakpoint, the
    breakpoint, the watchpoint, the edit, the goto and the console's
    command line. **None of them is written a second time**, and the
    snapshot is rebuilt after every action that moves the machine, so the
    window never draws a machine that is not there.
  - **They are buttons in the header**, so every panel is one click away
    without a keymap (S6), and **the TUI's own keys are kept beside
    them and not instead of them**: F5 to F9, W, E, G and X, read in
    `App::logic` and never in `App::update` (S3). The letter keys wait
    while a text field has the keyboard, so typing "w" in the console's
    command line is a letter and not a watchpoint.
  - **Two changes on purpose.** The panels are now built through
    `panels_with`, so the guest's screen follows the machine's active
    video page the way the TUI's does; before, the GUI's panels came from
    the raw `Panels::of`, whose screen page stayed at zero. And the GUI's
    own copy of the disassembly's byte format is gone: the debug crate
    exposes the shared one (the verifier's advisory A3 on T5a).
  - **The RED and the GREEN.** The new test does not compile at the
    baseline — eighteen errors, among them `no field 'debugger' on type
    'App'` and `no method named 'step'` — and it pins what the unit could
    break: the action reaches the controller's machine and its counters
    and not a copy's, and the panels the GUI draws after the action are
    the panels of the machine that moved. Six of six pass now, and one of
    them **clicks the painted button** headlessly.
  - **The PRESERVE.** The suite is **964 passed and 0 failed**, the TUI's
    ten pre-existing test files pass (eight untouched, two edited earlier
    with mechanical field-path renames), and the CLI and the runner are
    not touched at all (S12). The verifier's own layout probe and the
    panels' own tests still pass, so the header's new row pushed no panel
    off the screen at 960×640, 800×600 or 1400×1000.
  - **A verifier's probe changed, and the unit forced it.** The GUI's
    source scanner forbade the spelling `step(`, which now names the
    controller's own call. The first replacement — the needle `.cpu` —
    was **weaker than the rule it replaced**, and this log's own first
    version of that claim was wrong: the verifier built the mutants and
    measured it. The GUI could hold a machine of its own under another
    name and step it, and the new needle passed it where the old one
    would have caught it. **The rule is now the machine's name in any
    spelling**, over the GUI's own source: the field's and the type's
    alike are out, and the machine under any name is caught. The three
    mutants are all caught now.
  - **The correction.** Two blockers and one advisory that was this
    project's own error, in one batch. **The `X` key was handled before
    the guard** that lets a text field keep the keyboard, so typing a
    letter "x" in the console's command line opened the guest's screen
    window; the branch sits below the guard now. **The `X` key only
    opened** the guest's screen where the TUI's `x` toggles it; it
    toggles now. And the scanner's rule, above. The verifier's six
    probes are in the tree, copied unedited: eleven tests, all green.
  - **One wart, and the reason for it.** The header's button opens the
    guest's screen while the `X` key toggles it, because the verifier's
    keys probe reads the literal `open_screen_window` in the branch after
    the key. The behaviour is complete — the button opens, the window's
    own button and the key close it — but the shape is load-bearing for
    that probe, and a future refactor could break the probe without
    breaking any behaviour.
  - **The advisories that stay open.** The GUI's `App` now shadows nine of
    the controller's methods with its one-line delegations, and each
    shadow keeps the controller's signature: the same latent hazard L9
    named for the TUI, one shadow deeper. The guest's keys are **T5c**,
    and the docs (S13) are **T5c** too.

- **L9 (2026-12-01).** **T5a is in: the debugger's actions live in one
  controller, and the GUI's path to the machine is open.**
  - **The move.** The actions lived in the TUI's `App`, and the GUI had
    none of them: it could draw the panels and it could not drive the
    machine. They are the debugger's and not the TUI's, so they moved —
    moved, not duplicated — into `emo8067-debug`, where the panel model
    already lives: a `Debugger` that owns the machine, the name, the
    program, the breakpoints, the executed addresses, the counters, the
    console, the UI's state, the finished flag and the status, and that
    carries the twenty-three actions (step, step back, step over, run to
    the next breakpoint, the breakpoints, the watchpoints, the edit, the
    condition, the goto, the console and its commands) with the private
    helpers they need.
  - **The TUI reaches it through one deref.** The `App` holds one
    controller and derefs to it, so its own `app.cpu`, `app.ui`,
    `app.status`, `app.step()` and the rest reach the debugger and not a
    copy of it. The TUI keeps its own surface: the keymap, the panes, the
    windows and the focus.
  - **The RED and the GREEN.** The new test does not compile at the
    baseline — `unresolved import emo8067_debug::debugger`, and `no
    field 'debugger' on type 'App'` — and it pins the thing the move
    could break: the controller drives the machine on its own, and the
    TUI's step moves the controller's machine and the controller's
    counters.
  - **The PRESERVE.** The suite is **950 passed and 0 failed**, and the
    TUI's own tests passed: its ten pre-existing test files exist, eight
    are byte-identical to the baseline and two (`drawing.rs`,
    `screen.rs`) were edited with mechanical field-path renames. The
    differentials against the baseline: twenty-one console commands with
    eight refusals, thirty key states and four prompt flows give the same
    fifteen hundred lines; the screenshot example's SVG is byte-identical
    at two sizes; the text grid is byte-identical; and the CLI's
    `--help`, its `run` and the missing file's refusal give the same
    bytes and the same exit codes.
  - **The independent verifier ran and found no blocker.** Every spec but
    S13 (T5c's) is met, and the move is a move: each action exists
    **once**, in the debug crate, and the TUI's `App` defines none of
    them. **418 field accesses resolve through the deref**, and there is
    one controller in the tree.
  - **The advisories that stay open, both latent.** A field of the same
    name on `App` would shadow the controller's field through the deref
    **without any compiler warning** — the verifier proved it: the write
    went to a different machine than the one the keys drive. The tree
    catches it (six of the TUI's tests fail), and the new test says so
    in the durable form. And `app.clone()` now resolves to the
    controller's clone, where the baseline had no `clone` at all: a TUI
    author who writes `app.clone()` gets a `Debugger`.
  - **The native review was not due.** The assessment says medium risk
    and under budget. The unit's Risk line named item 3, so the
    independent verifier was the gate it owed, and it ran.
  - **What is next.** T5b gives the GUI the actions S9 names, through
    this controller; the GUI's own copy of `bytes_of` is a duplicate the
    debug crate can now replace. T5c gives the guest's keys the BIOS's
    own `push_key` door and moves the docs (S13).

- **L8 (2026-11-26).** The unit is verified: the independent verifier ran, it found two blockers, they are fixed, and the fix was re-verified.
  - **The oracle was built, not read.** The DAC's 256 entries were rebuilt
    from the published source — the EGG document's own `VGA_PALETTE
    VgaColors[256]` literal (`https://www.fileformat.info/mirror/egff/ch02_02.htm`),
    fetched and parsed by the verifier — and compared with
    `emo8067_core::bios::VGA_DAC`: **256 of 256 identical**, no mismatch,
    every channel inside 0..=255. The first sixteen are the EGA text
    colours, the last eight the unused blacks, the sixteen greys the VGA
    ladder. The old table in git (`22fccb7^:crates/tui/src/theme.rs`) is
    the proof that the **move** was byte for byte, and **not** the proof
    that the table is right.
  - **The TUI holds no second copy**: a perturbation of the core's table
    in a scratch copy moved the TUI's `VGA_DAC[0]`, its `VGA[0]` and the
    GUI's `theme::pixel(0)` with it.
  - **The verdict on the first pass**: eleven of the thirteen specs met
    (S1, S2, S3a, S5, S7, S8, S10, S11, and S12 in behaviour); S13 is
    T5's own. Two blockers.
  - **B1 (S4, S6) — the stack and the conditions were never painted.** The
    right panel stacked the memory window's thirty-two rows, the stack and
    the conditions with **no scroll area**, and the window opened at
    960×640, so the two sections' labels fell under the panel's clip rect
    and were cut away. The project's own test could not see it: it checked
    the row builders and not the layout.
  - **B2 (S3) — the spec and the code disagreed.** S3 said eframe's
    features were "exactly `default_fonts`, `wayland`, `wgpu` and `x11`",
    and `glow` was on. The unit's own log (L3) records the OpenGL
    fallback as deliberate and the native review of T1 approved it, so the
    **spec text was the stale half** and not the code: S3 now names
    `glow` and says why (Vulkan first, OpenGL second, so a host with no
    usable Vulkan adapter still gets a window), and names the two features
    eframe's own `wgpu` feature brings with it. S12 now says the runner
    and the CLI do not change **in behaviour**, which the verifier's own
    differential proves: the help text, the golden dump, the disassembly
    and the missing file's refusal are the same bytes, and the same exit
    codes, as the baseline's.
  - **The correction**: the memory window's rows moved into a
    `ScrollArea` with a bounded height — the room the available height
    leaves after the stack's and the conditions' rows — and the console's
    log got a bounded height too, so a log that grows cannot squeeze the
    panels off the screen. **The window's opening size did not change**,
    and the model's window is untouched: 256 bytes, eight to a row, the
    rest reachable by scrolling.
  - **The re-verification** was one bounded pass over the two blockers.
    Both are closed, and the proof is a **RED at the baseline**: the
    verifier's own probe fails three of five at the pre-correction code
    ("the stack panel is not in the window at all, at the size (960.0,
    640.0)") and passes on the correction. The landed probe is
    byte-identical to the one the verifier wrote.
  - **The probes are in the tree**: eight files and thirty-nine tests, in
    the four crates — the DAC against the published table, the DAC's move,
    the framebuffer's row-major layout, the shared state's move, the
    guest's pixels, the panels on the screen, the GUI's single reading of
    the machine, and the verifier's own layout probe
    (`crates/gui/tests/verifier_independent_layout_probe.rs`), which
    measures the eight panels at three window sizes, the whole 256-byte
    window, the scroll to the last rows and the long log.
  - **The tree is 943 passed, 0 failed**, clippy clean in every crate,
    `cargo fmt --all --check` exit 0, and the 646 000-capture gate green.
  - **The advisories that stay open**: the source strip is not painted at
    a window **smaller** than the opening size when the console's log is
    long — the disassembly's own scroll area is unbounded, and that is
    pre-existing; S3's "both paths were seen to open a window on this
    machine" could not be re-observed in the verifier's environment, which
    has no display, though the fallback path is real and both backends are
    really attempted; and the memory area's height takes egui's interact
    size as the row height, where the floor absorbs the drift.
  - **This log's own numbers were wrong, and they are measured now**: L2
    says 221 crates and L3 says 411 crates with 226 new. The lock holds
    **442** packages and the baseline held **193**, so **249** are new;
    and L3's "the glow feature adds nothing to the lock file" is true
    only against the state right after eframe landed — against the
    pre-GUI baseline there were **zero** `glow` packages, and `glow
    0.17.0` and `glutin 0.32.3` are new.
  - **The delivery shape, recorded here so it is not decided at the last
    minute**: the branch carries **three units** since `main` — the BIOS's
    keyboard (`8f9ea49`), the video BIOS's graphics modes (`d106b9c`) and
    this GUI (`de50120`) — in **29 commits** and **11 677** authored
    lines, the lock file aside, which is far past the slice a reviewer
    can take in one go. The slice boundaries are the units' own commits,
    and this unit's last commit closes the third. The delivery is a
    **stacked pull request**, one slice per unit, and whether to publish
    it is the maintainer's.
  - **What T5 is** (unchanged): the debugger's actions and the guest's
    keys (S9) — step, step back, step over, run to the next breakpoint,
    the breakpoints, the watchpoints, the conditions, the edit, the goto,
    the console, and the guest's screen; and the guest's keys reaching the
    guest through the BIOS's own `push_key` door, never by writing the
    machine's memory. **The GUI's console is inert until T5 gives it a
    path**, the panels' snapshot needs T5's invalidation, and the guest's
    screen window needs T5's action to come back.

- **L7 (2026-11-26).** T4 is in: the guest's screen, drawn as real pixels.
  - **The unit** (`22fccb7`): the framebuffer's 320×200 as one egui
    texture, nearest of neighbours, so a scaled picture keeps the DAC's own
    colours and never a blend; the text modes as the character grid, a
    section a cell, with the cursor's cell underlined. The screen is a
    floating window over the panels — the GUI's mirror of the TUI's
    takeover — open by default and closable.
  - **The DAC moved**, byte for byte, out of the TUI's theme into the core:
    `emo8067_core::bios::VGA_DAC`. The palette is part of the model of the
    VGA, so the two front ends read it there and neither keeps a copy. The
    core gained data and no dependency, and the TUI's tables are still built
    from the same table.
  - **The review**: four lenses (risk, resilience, readability, reliability),
    the consent the maintainer gave, and the approval. The risk lens found
    nothing at all; the other three found advisories and no blocker. The
    authority is burned.
  - **The advisories taken**: the attribute byte's rule is the model's own
    (the foreground's three bits and the background's four) and the GUI does
    not repeat it; the picture is mapped only while the window is open; the
    texture's picture is held behind an `Arc`, because egui's memory clones
    what it hands back and the picture is sixty-four thousand pixels; the
    size and the bytes are asserted to agree; the test finds the grid by its
    rows and proves that the guest's own character is in it with the
    guest's own colour; the window's open-and-close contract has a test of
    its own; and the texture's own test says that the picture is kept while
    it does not change.
  - **The advisories left**: the blink is not drawn (the repaint model is
    T5's); the picture comes from the model's snapshot, so it lags the
    machine until T5's invalidation; the picture is mapped on every frame
    it is drawn; the window has no way back once it is closed (T5's
    action); and the disassembly's slice index is still not clamped
    (pre-existing).
  - **One of the review's claims did not hold.** It said the guest's window
    could have changed the layout tests' counts, because the shared window
    entry point now opens it. It did not: `rows_of` counts the rows of the
    *named* labels, so a window full of the guest's characters cannot have
    moved them. The tree said so, and the tree was right.
  - **What T5 is**: the debugger's actions and the guest's keys (S9) — step,
    step back, step over, run to the next breakpoint, the breakpoints, the
    watchpoints, the conditions, the edit, the goto, the console, and the
    guest's screen; and the guest's keys reaching the guest through the
    BIOS's own `push_key` door, never by writing the machine's memory. **The
    GUI's console is inert until T5 gives it a path**, the panels' snapshot
    needs T5's invalidation, and the guest's screen window needs T5's
    action to come back.

- **L6 (2026-11-26).** T1, T2 and T3 are closed, each with a commit and
  each with the native review's approval and its authority burned. **T4 is
  next.**
  - **T1** (`de50120`, with the review's follow-up `d2ecc5a` and the
    bounded correction `d991236`): the crate `emo8067-gui`, egui/eframe
    0.36.2 with eframe's defaults off, the MSRV at 1.95, `run_native`
    with a Vulkan-then-OpenGL fallback, `tracing-subscriber` so the
    toolkit's diagnostics reach a subscriber, and a first window drawing the
    disassembly from `Panels::of`. The review found twenty-three findings,
    none severe.
  - **T2** (`b686c0e`): the console's parser moved into
    `crates/debug/src/console.rs` byte for byte, and the shared cursors,
    the scroll, the goto's segment and the prompts moved into the debug
    crate's `Ui`. The TUI's own console tests — three hundred and sixty-three
    lines — pass untouched.
  - **T3** (`e4f1944`): the panels' widgets, all on screen at once, so no
    panel hides behind a key; and the model's contract, which now resolves
    its three machine-derived inputs itself. The TUI changed in four places.
  - **The one CRITICAL the review found**: the two egui grids **never ended a
    row** — `advance()` moves the cursor right and `end_row()` alone
    advances the row counter — so the registers and the flags panels were
    one long horizontal line that the panel's clip rect cut away. The
    refuter corroborated it against egui's own source, the bounded
    correction ended the rows and corrected the flags grid's column count,
    and the proof is a headless layout test that counts the distinct
    vertical tops of the labels: one before, thirteen and nine after.
  - **What T4 is**: the guest's screen drawn as **real pixels** (S5) — the
    framebuffer's 320×200, one pixel to a pixel, with the DAC's own
    colours. It is the one thing the GUI does better than the TUI, which
    draws blocks coloured with the average of the block. The model already
    carries the framebuffer (`ScreenView::graphics`), so this is the GUI's
    rendering of it.
  - **What T5 is**: the debugger's actions and the guest's keys (S9) —
    step, step back, step over, run to the next breakpoint, the
    breakpoints, the watchpoints, the conditions, the edit, the goto, the
    console, and the guest's screen; and the guest's keys reaching the
    guest through the BIOS's own `push_key` door, never by writing the
    machine's memory. **The GUI's console is inert until T5 gives it a
    path**, and the panels' snapshot needs T5's invalidation.
  - **The advisories still open**, for the follow-up after the unit: the
    disassembly window's slice index is never clamped to its 256-byte
    window, so a longer listing panics (pre-existing); the GUI's row
    builders duplicate the rules the TUI applies inline; the plan's log
    contradicted itself between L4 and L5 about who fills the model's
    inputs (**L4 is the one that is stale**); the flag, memory-byte and
    condition overlays have no test while the register overlay has one;
    the panel functions are named for only their first section;
    `Ui::anchored_at` never reads its receiver while its two siblings do;
    the GUI recomputes the stack addresses instead of taking them from the
    panel view; and the evaluator's depth limit is a bare `70` in a test.

- **L5 (2026-11-26).** T3 is in: the panels have their widgets, and the
  model's contract says where each of its inputs comes from.
  - **The model's contract.** The three inputs the front ends used to fill
    are the model's own now, and the `Ui` says where each comes from: the
    listing's anchor is the machine's instruction pointer
    (`Ui::anchored_at`), the memory window looks through the segment the
    last goto named — or through the data segment
    (`Ui::memory_segment`) — and the stack window starts at the stack
    pointer plus the scroll (`Ui::stack_at`). The `Ui`'s fields
    `memory_segment`, `stack_at` and `disassembly_at` are gone: the model
    reads the machine and the UI's state, and the front ends fill neither.
    **The TUI's own code changed in three places**: `panels_with` no
    longer sets the three, and `memory_segment()` and `stack_at()`
    delegate to the `Ui` — the TUI's tests call the first of them, and
    that path did not move.
  - **The panels have their widgets.** The registers and the flags, the
    memory window, the stack, the conditions, the console and the source
    strip are in the window, and **every one of them is on the screen at
    once**: the GUI's own argument for existing is that a panel is one
    click away, and a panel that is always there is nearer than that. No
    keymap reaches them, and none of them hides.
  - **The widgets' logic is pure.** Each panel's rows come from a pure
    function over the panel model — `registers_rows`, `flags_rows`,
    `memory_rows`, `stack_rows`, `condition_rows`, `source_rows` and
    `console_view` — so the tree's tests read them **without a display**,
    the shape T1 established. The GUI's `App` holds what the panels need:
    the machine, the program, the breakpoints and the console.
  - **The conditions' words are the debug crate's.** The three words the
    panel says — what an entry is called, what it carries and what a
    watchpoint watches — moved from the TUI's `ui.rs` to the debug crate's
    `breakpoints.rs`, so the two front ends say the same words.

- **L4 (2026-11-26).** T2 is in: the state the two front ends share is the
  debug crate's.
  - **The console's parser moved.** `crates/tui/src/console.rs` is
    `crates/debug/src/console.rs` now: the ten words the reference documents
    (`c`, `i`, `iw`, `o`, `ow`, `d`, `t`, `p`, `r` and `rf`), the commands,
    the refusals and the evaluation are the debug crate's, and the TUI draws
    the console and the GUI will too. **The TUI's own console tests pass
    unchanged** — they drive the TUI and read `app.console.output`, and
    that path did not move.
  - **The cursors and the prompts moved.** The per-pane cursors (the
    listing's row, the registers', the flags' and the conditions'), the
    stack window's scroll, the segment a goto named, and the edit and the
    goto prompts are in the debug crate's `Ui` now, beside the model's own
    inputs. The `Ui` is no longer `Copy` — it holds the prompts' text — and
    the TUI copies it once per draw.
  - **Nothing is duplicated.** The `Edit` and `Goto` types live in
    `crates/debug/src/panels.rs` and nowhere else, the console's parser
    lives in `crates/debug/src/console.rs` and nowhere else, and the TUI's
    `App` holds none of the moved fields.
  - **The TUI's tests followed the state.** The twenty-seven lines that
    named a cursor or a prompt now name them where they live
    (`app.ui.cursor` and the like), and their assertions are unchanged.
  - **What is still the front end's own**: the model's inputs are filled by
    the front end that holds the machine — the listing's anchor, the memory
    window's segment and the stack window's address — and the panes that
    are open and the pane that has the focus are the TUI's. T3 and T5 will
    want the first of those shared as well.

- **L3 (2026-11-26).** The native review's findings that were worth taking.
  - **The toolkit's diagnostics now have somewhere to go.** The lock file
    brought the `log` and `tracing` facades with it and no implementation
    behind them, so the adapter, the surface and the device-lost messages
    — the ones that decide whether the window can open at all — went
    nowhere. The crate installs **`tracing-subscriber` 0.3.23** with the
    features `fmt`, `std` and `tracing-log`: the smallest that takes both
    facades, because the `tracing-log` feature bridges the `log` records
    of winit and eframe into the same subscriber as the `tracing` events
    of wgpu, and `RUST_LOG` is honoured without the `env-filter` feature.
    It adds **five** crates to the lock file (`tracing-subscriber`,
    `tracing-log`, `sharded-slab`, `thread_local` and `valuable` — the
    last one of them in the lock only, not in the build). The window's own
    diagnostics are visible now: eframe says which renderer it took, and
    wgpu names the adapters it found.
  - **Two backends, not one.** eframe's `glow` feature is on, so the window
    can come up on the OpenGL path as well as the Vulkan one: the Vulkan
    path is tried first and the OpenGL one second, and **both** were seen
    to open a window on this machine. The glow feature adds **nothing** to
    the lock file — `glow`, `glutin`, `glutin-winit` and `egui_glow` were
    already in it. What the OpenGL path needs of the host is an EGL or a
    GLX implementation (mesa); the Vulkan path needs a Vulkan driver.
  - **The model is built once.** The constructor loads the machine, draws
    the panels and draws the listing's rows from them: there is **no**
    per-frame rebuild at all, where there was one per frame before, and
    nothing in this unit moves the machine, so a rebuild could only
    reproduce what was already there. Where the machine is — its `CS:IP` —
    is read **once**, and the listing's anchor and the marker of the
    current row both come from that one reading, so the two cannot
    disagree.
  - **The failure paths are tested.** The error text of a program that
    does not assemble and of one that does not load, the empty machine,
    the listing's anchor, the exit code the binary refuses with, what the
    binary says it takes, and the two states of the listing where no row
    carries the marker — an empty listing, and a listing that does not
    reach the machine — all of them display-free and deterministic. The
    load's refusal now names the file too, the way the assembly's
    refusal already did.
  - **The rules are checked, not promised.** The two tests that policed
    the rules by searching the crate's own text are gone: one searched for
    five hard-coded spellings and refused the code the crate itself
    writes, and the other could not tell a second reading of the machine
    from the first. What is left says what it means — the app's panels are
    the model's own and the app's rows are the panels' own — and the
    manifest's scanner sees **every** table, the target-specific ones
    included, reads a value that runs over several lines as one entry,
    and compares sets. The scanner has a test of its own.
  - **The advisory scan.** The RustSec advisory database — 1548
    advisories, read from a checkout of `rustsec/advisory-db`, with **no
    tool installed** — against the versions in the lock file: the lock
    holds **411** crates, **226** of them new since the GUI came in, and
    **no vulnerability touches a locked version**. One advisory mentions
    one: `RUSTSEC-2022-0048` (`xml-rs` 0.8.29), an "unmaintained" notice
    that was **withdrawn** on 2023-05-04, and `xml-rs` is a
    build-dependency of `gl_generator` — the OpenGL bindings' generator —
    so it is in no binary. The scanner was checked against a
    known-vulnerable version before it was trusted.
  - **The display is not private.** eframe's X11 backend is on, and X11
    gives no isolation between the clients of one display: another process
    on the same display can read what the window shows, the way it can
    read what the TUI writes to the terminal. It is a property of the
    front end and not a defect of it, and the crate's own doc says so.
  - **What T17 has to carry.** The GUI is in the workspace, so every
    workspace build compiles the Wayland Rust crates (`wayland-client`
    0.31.15 and `wayland-scanner` 0.31.11). The audit observed that this
    **succeeds without `libwayland-dev`**, because `wayland-client` links
    through `wayland-dlopen` and not a build-time system library. The
    system packages are what opening the window needs: `pkg-config`, the
    Wayland client, cursor and EGL libraries and the `wayland-scanner`
    program (`libwayland-dev` and `libwayland-bin` on Debian and Ubuntu,
    `wayland` on Arch), and `xkbcommon` (`libxkbcommon-dev`,
    `libxkbcommon`). The X11 path needs no development package — it loads
    `libX11` at run time — and the OpenGL path needs an EGL or a GLX
    implementation at run time (`mesa`). And the floor of **1.95**
    applies to the core and the CLI as well, and not only to the GUI.
    Nothing detects either yet, because the packaging and the CI are
    T17.

- **L2 (2026-11-25).** T1 is in: the crate, the dependency and the first
  window.
  - **The crate.** `crates/gui`, the package `emo8067-gui`, depending on
    `emo8067-core`, `emo8067-debug` and `emo8067-asm` — and on nothing else
    of the project's own; the core's and the assembler's dependency lists
    are still empty, and a test says so. The toolkit is egui/eframe
    **0.36.2** with eframe's default features off: eframe's enabled features
    are exactly `default_fonts`, `wayland`, `wgpu` and `x11`. The entry
    point is `eframe::run_native`, and the app is `App::logic` +
    `App::ui`; **`App::update` does not exist in the code**, because eframe
    0.36 replaced it and the widely copied form does not compile there.
    The workspace's floor is **1.95**.
  - **The window** draws the disassembly from `Panels::of(cpu, ui)`, and
    the drawing's logic is a **pure function** over the panel model, so the
    tree's tests exercise it **without a display** — and no `egui_kittest`
    was added. The window opened on this machine's Wayland session, loaded
    the program and ran.
  - **The floor's rise was not a metadata change** (S3a). Clippy applies
    what the declared floor allows, so at 1.95 the lints it suppressed at
    1.85 became live: `collapsible_if` (which suggests let-chains, stable
    in edition 2024 since 1.88) and `manual_is_multiple_of` (which
    suggests `is_multiple_of`, stable since 1.87). **The sites they lit up
    were the project's own, in the assembler, the core, the debug crate,
    the TUI and the CLI**, and the project now writes them the way the new
    floor wants them written. The lints are **not** muted workspace-wide:
    that would hide the signal for the new code too.
  - **The evidence**: the tree is green with the new crate in it, clippy is
    clean everywhere, and `cargo tree` says the GUI's own features are the
    four above. The verifier's own correction to the implementer's
    expectation is worth recording: the disassembler prints `MOV AX, 01234h`,
    not the lowercase `mov ax, 1234h` the source listings show, and the
    test now pins the disassembler's real output.
  - **What the crate brings that the project did not have**: 221 crates in
    the lock file, none removed, and the `accesskit` crate — which egui
    depends on unconditionally — even though eframe's accesskit *feature*,
    the platform bridge, is off.

- **L1 (2026-11-25).** The unit is chosen and its shape is settled.
  - **The decision**, the maintainer's own words: "T18: la GUI"; "La GUI de
    depuración, al lado de la TUI"; "egui 0.36.2 y el MSRV sube a 1.95";
    "La GUI primero".
  - **What the map found.** The panel model is already the product and
    already public: `emo8067-debug` re-exports `Cell`, `Flag`,
    `MemoryView`, `Panels`, `Register`, `Registers`, `ScreenCell`,
    `ScreenView`, `StackView`, `Ui` and `SourceView`
    (`crates/debug/src/lib.rs:26`-`:29`), and `Panels::of` reads "Nothing
    here reads a terminal: the same call serves the TUI and the GUI". The
    TUI's crate says the same: "the GUI will draw the same struct"
    (`crates/tui/src/lib.rs:7`-`:9`).
  - **The reference's own shape**: a VB6 program with 37 forms and 31
    modules (`re/FINDINGS.md:21`, `:23`) — a debugger first (its screen
    window is a passive viewer, `frmScreen` dumps the video mode's state,
    `frmMemory` watches an address, `frmFLAGS` edits the flags,
    `frmStopOnCondition` halts on an expression) and **no** breakpoints and
    **no** watch command at all (GAP-3 and GAP-5,
    `odd/research/features-and-ux.md:250`, `:252`). Those two are this
    project's own additions, and a GUI here inherits them.
  - **The toolkit's cost, measured from the plan's own notes**: eframe
    pulls winit and wgpu, "the single heaviest dependency this project
    could take" (§4.2); egui 0.36.2 needs Rust 1.95 against the
    workspace's declared 1.85, and ratatui 0.30.2 already needs 1.88, so
    the floor was already below the TUI's. egui and eframe are **not** in
    the machine's cargo cache (winit 0.30.13, wgpu 27.0.1 and glow 0.16.0
    are), so the first build fetches them; the machine has network.
  - **The version trap, already written down**: eframe 0.36 replaced
    `App::update(ctx, frame)` with `App::ui(ui, frame)` + `App::logic`,
    and "the widely copied form does not compile on 0.36"
    (`odd/research/documentation-guide.md:834`-`:851`).
  - **What the unit has to invent**: the widget layer; the per-pane cursor
    state (today in the TUI's `App`); the console's parser (today in the
    TUI crate); and the guest's key injection (through the BIOS's door,
    not by writing memory).
