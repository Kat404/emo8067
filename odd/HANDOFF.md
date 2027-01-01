# Session handoff — emo8067

Written 2026-10-15 at the end of a long session, and kept current since: the
2026-10-19 work is folded into it, and the 2026-10-23 silicon and full-capture
units with it, and the 2026-11-10 unit that closed the three families the
full-capture gate left, and the 2026-11-21 unit that gave the TUI its memory
window, and the 2026-11-24 unit that gave it the guest's screen, and the
2026-11-25 unit that gave the BIOS its keyboard.
Everything below is a claim with a source; anything marked **UNRESOLVED** is
a real open item, not a reminder.

## Where the 2026-12-28 Blood rewrite is

**Current state (2026-12-31):** the Blood workspace is pinned to 0.0.29
(`workspace.blood`, lock refreshed to v0.0.29 commit
`e81cbcb1b714fe58b5f7105029795fb684385674`; `blood rewrite` reports 0 files to
change). `main` is at `58cf492` (PR #16, #17, #18 and #19 merged, including the
CodeRabbit review fixes, the P3.1/P3.2 IDE-shell utilities and the P3.3
virtual-drive panel and local examples browser); branch `feat/sidecars`
carries the `.symbol`/`.debug`/`*.~asm` build sidecars
(`odd/tasks/sidecars.md`). Branch `feat/dos-robot-persistence` adds the
CLI host-backed vdrive (`--vdrive`/`EMU8067_VDRIVE`) and robot 9x6 map
persistence (`odd/tasks/dos-robot-persistence.md`). The Blood workspace has
660 tests (root 601 + GUI 59), lint 0 findings, 199 differential comparisons, the full 646,000-case
capture gate green and release builds of CLI/TUI/GUI/asm-oracle green. The
root package `emo8067` (core/asm/debug/CLI/TUI) has no `pkg/ui` dependency;
the GUI is the `gui/` workspace member `emo8067.gui`. The assembler now emits
the DOS MZ EXE image for `#make_exe#` and pins the 16-bit near-jump
wraparound (`odd/tasks/assembler-edge-cases.md`). The CLI has a `build`
command (`odd/tasks/build-pipeline.md`), the CLI and debugger share one loader
and apply `#MEM=` writes before execution. P1/P2 feature parity is merged on
`main` (PR #16): full BIOS vector/BDA layout and extra BIOS interrupts, floppy
images/`INT 13h`/`write-boot`, virtual device wiring and host IRQ, DOS
`48h/4Eh/4Fh/57h`, `.RADIX`, and updated local goldens
(`odd/tasks/bios-devices.md`, `odd/tasks/dos-assembler.md`). P3.1 IDE-shell
workspace utilities are merged on `main` (PR #17): embedded templates, base
converter/ASCII charmap, symbol viewer and HTML export over `ui`/`ui.app`
(`odd/tasks/ide-shell.md`). P3.2 source editor and split views are merged on
`main` (PR #18, `odd/tasks/ide-editor.md`). P3.3 virtual drives and examples
browser are merged on `main` (PR #19, `odd/tasks/ide-floppies.md`). The CLI
`build` command emits the sidecars `odd/tasks/sidecars.md` records
(`<output>.symbol`, `<output>.debug`, `<output>.~asm`).

The rewrite plan and log live in `odd/tasks/blood-rewrite.md`.
The tree is 100% Blood: the T16 cutover `8383657` removed the Rust crates,
Cargo manifests and Rust-only CI, and T17 `8e19edb` collapsed the scaffold
into one root `emo8067` package under `src/{core,asm,debug,cli,tui,gui}`
(Blood 0.0.29 pinned since the upgrade; `blood check`, `blood test --all-reaching`,
`blood lint` and `blood build` are green). `README.md` documents the Blood
layout/platforms (Linux x86-64 `x86-64-v3`/`generic` and macOS arm64; Windows
x86-64 experimental and not gated, maintainer decision 2026-12-28). T2 ported
the core foundation (flags, registers, memory, ModR/M) in `95d82dc`, with
30 Blood tests green; `6d31ec8` ported the step journal (36 Blood tests). `60967b2` ported
`Cpu::step`/`step_back`/`rewind`/`interrupt` and the core instruction slice;
`bb2afa3` completed the execution families, the 64-test exec suite and the
19 journal probes; `0dc0b9c` replaced the bus stub with the real devices and
the wire protocol; `a5333fa` ported the complete BIOS (28 tests) and
`269785f` the Unix device socket server. T5 is complete with
`literals.blood`, `table.blood` plus the generated 256-cell map,
`line.blood`, `macros.blood`, `directives.blood` and `program.blood`'s
build directives/`.binf` (`986d632`, `3e1a8e6`, `997c924`, `2652f1a`,
`df34376`; 203 Blood tests green). The maintainer accepted the Blood
0.0.25 platform risk (toolchain later raised to 0.0.26); T6 has `modrm.blood`, `groups.blood` (generated 96-row table), `x87.blood`
and `addressing.blood` (`c24cd5b`, `dd4e892`; 214 Blood tests green);
T6 now also has `operands.blood`, `checks.blood` and `assemble.blood`
(`4f457bb`, `c7b8c20`); `disasm.blood` is ported (`c18bbda`); `program.blood` now has the full
`assemble_program` pipeline, and round-trip plus local 85-example assembly
gates pass (`eb30bba`, `7a4ceda`; 261 Blood tests green). T6 is done; T8
(debugger model: `source`, `expr`, `machine`, `breakpoints`, `console`,
plus initial `Register`/`Flag` in `panels.blood`) is now done in `f0b4721`
(301 Blood tests green in `--release`). T9 (`panels.blood` full model
and `debugger.blood` controller) is now done in `18cd2c4` (320 Blood
tests green in `--release`, zero lint findings in `emo8067.debug`).
T10 (`emo8067.cli`) is now done in `b337e65` (323 Blood tests green in
`--release`, `blood/cli` built, zero lint findings in `emo8067.cli`,
byte-for-byte differential match vs Rust on `run --golden` and
`disasm`). T11 (`emo8067.tui` state/runtime: `app.blood`, `theme.blood`, `main.blood`, 63 tests) is done in `4cfc886` under Blood 0.0.26 (386 Blood tests green, TUI binary builds); T12 (TUI views: `ui.blood` 1085 lines, 33 UI probes, theme/VGA tests re-enabled) is done in `7d1fdcc` (421 Blood tests green, TUI binary builds, lint clean); T13 (`emo8067.gui` shell: `app.blood`, `theme.blood`, `ui.blood` row model + `ui.View` window, `main.blood` via `ui.app`, 18 app + 14 UI tests, `ui`/`ui.app` manifest) is done in `c99203f` (453 Blood tests green, GUI binary builds, lint clean); T14 (`emo8067.gui` guest screen/framebuffer: `Screen`/`TextCell`/`text_cells`/`screen`/`screen_rgba`, guest panel, Runner image upload loop, 10 screen tests) is done in `fa00a50` (463 Blood tests green, GUI binary builds, lint clean); T15 (CI `.github/workflows/blood.yml` with pinned Blood 0.0.26/Clang/overflow/portability jobs, `blood/tools/differential.py` comparing CLI/asm `.binf`/GUI screen/TUI text grids against the Rust oracle, benchmarks and profile baseline, plus the `matrix[si][bx]` RMW/R-M fallback and TUI source-strip hard-clip fixes) is done in `178a1fb` (465 Blood tests green, 709 differential comparisons 0 mismatches locally, all six binaries build, lint clean); T16 (the cutover: Rust/Cargo/crates and Rust-only CI removed, `hardware_tests.blood` with the sample 2,689-case and full 646,000-case capture gates, `expected.json` recorded reference snapshots and Blood-only `differential.py`, README/HANDOFF updated) is done in `8383657` (468 Blood tests, 199 differential comparisons 0 mismatches, full capture gate green locally, lint clean). T17 (layout follow-up: analyzed `blood new`/workspace/`src:` conventions in `/tmp/opencode/blood-layout`; collapsed the six-package workspace into one root `emo8067` package under `src/{core,asm,debug,cli,tui,gui}` with one `package.blood`/`package.lock`, updated CI/tools/README and `blood-lint.json`) is in `8e19edb`; ruff/ty/Blood gates green. The rewrite is complete; PR #9 was merged into `main` at `e6fc1ef`
(2026-12-30) and `feat/blood-rewrite` was deleted. The historical branch had
carried the published `Cargo.toml` manifest normalization (`173df79`). PR #9 review
corrections (T18–T24) are in `6350939` + `f758cf6` + `6e57de6`: Clang
18+, clean-room artefacts untracked, stricter hardware/differential/extraction
gates, and 108 ported parity tests (576 Blood tests green, lint 0 findings,
199 differential comparisons, full 646,000-case capture gate green).
Sections below this point are the historical pre-rewrite (Rust) handoff.

## Where the 2026-12-01 work is

**The history carries no trailers, and the hashes moved.** The maintainer
audited the commits on 2026-12-01 and chose to strip the `Co-Authored-By`
and the `Signed-off-by` trailer from the whole history. The older rule
said a commit never carries a `Co-Authored-By` -- not even one that says
"none" -- and the newer one said the trailer names the model that wrote
the change. The older rule stands, and the `Signed-off-by` joins it: it
duplicates the author's identity and asserts a sign-off nobody asked for.

- **Fifty-four commits carried a trailer** -- forty-nine with both, five
  with only the `Signed-off-by` -- and **fifty-six were recreated**: those
  fifty-four and the descendants that had to be re-created because their
  parents moved. The other **190 keep their hash and their signature**,
  untouched.
- **The trees did not move.** Every branch's content is byte for byte
  what it was, so a clone of this history shares its whole past with a
  clone of the old one up to 2026-11-24, where the trailers started.
- **The pointers in the plans and here were fixed** -- forty-five of them,
  in four files -- and the three commit messages that named a hash the
  rewrite kills now name the thing in words, because a message cannot
  carry the hash of a commit that does not exist yet.
- **The branches were force-pushed** to GitHub and Codeberg with an
  explicit lease, and the tips are `main` 78dcb3a, `feat/bios-keyboard`
  c03097b, `feat/graphics-modes` 0daaa4a, `feat/gui` be629d2, `feat/ci`
  56c3037 and `feat/tui-memory-window` 8d404e4.
- **The CI is green on the rewritten history**, Windows included.
- **T5a landed in the same stretch**: the debugger's actions moved out of
  the TUI's `App` and into `emo8067-debug` as a shared `Debugger` that the
  TUI reaches through a `Deref`. The independent verifier found **no
  blocker**, the TUI's own tests passed (ten pre-existing test files:
  eight byte-identical, two edited with mechanical field-path renames),
  and the native assessment left the unit under budget, so no native
  review was due.
  Two advisories stay open and both are latent: a field of the same name
  on the TUI's `App` would shadow the controller's field through the
  `Deref` **without any compiler warning** (the tree catches it — six of
  the TUI's tests fail — and the new test says so in the durable form),
  and `app.clone()` now resolves to the controller's clone, where the
  baseline had no `clone` at all. **T5b** is in too: the GUI holds the
  same controller the TUI holds and derefs to it the same way, so it can
  drive the machine — every action is a delegation and a rebuild of the
  snapshot, never a second implementation — and they are buttons in the
  header, with the TUI's own keys kept beside them. The independent
  verifier found **two blockers** in it — the `X` key was handled before
  the guard that lets a text field keep the keyboard, and the scanner
  that watches the GUI's source had been weakened — and both are fixed,
  with the verifier's six probes (eleven tests) now in the tree.
  **T5c** closed the unit: the guest's keys reach the guest through the
  BIOS's own door, the controller's `push_key`, and the TUI's
  `forward_to_guest` calls that same door, so the two front ends fill the
  guest's keyboard one way and not two. `design/DESIGN.md` is the
  debugger's design now, and it says that the panel model is the product.
  **The GUI unit (T18) is closed.** What is left of it: the GUI's
  cursor, which decides where the breakpoint and the watchpoint land,
  and the keys the two front ends must agree on and do not — the arrows
  are the one that matters, because the TUI's takeover sends them to the
  guest and the GUI's cursor unit is what settles it.

## Where the 2026-11-26 work is

**The history carries no trailers, and the hashes moved.** The maintainer
audited the commits on 2026-12-01 and chose to strip the `Co-Authored-By`
and the `Signed-off-by` trailer from the whole history. The older rule
said a commit never carries a `Co-Authored-By` -- not even one that says
"none" -- and the newer one said the trailer names the model that wrote
the change. The older rule stands, and the `Signed-off-by` joins it: it
duplicates the author's identity and asserts a sign-off nobody asked for.

- **Fifty-four commits carried a trailer** -- forty-nine with both, five
  with only the `Signed-off-by` -- and **fifty-six were recreated**: those
  fifty-four and the descendants that had to be re-created because their
  parents moved. The other **190 keep their hash and their signature**,
  untouched.
- **The trees did not move.** Every branch's content is byte for byte
  what it was, so a clone of this history shares its whole past with a
  clone of the old one up to 2026-11-24, where the trailers started.
- **The pointers in the plans and here were fixed** -- forty-five of them,
  in four files -- and the three commit messages that named a hash the
  rewrite kills now name the thing in words, because a message cannot
  carry the hash of a commit that does not exist yet.
- **The branches were force-pushed** to GitHub and Codeberg with an
  explicit lease, and the tips are `main` 78dcb3a, `feat/bios-keyboard`
  c03097b, `feat/graphics-modes` 0daaa4a, `feat/gui` be629d2, `feat/ci`
  56c3037 and `feat/tui-memory-window` 8d404e4.
- **The CI is green on the rewritten history**, Windows included.
- **T5a landed in the same stretch**: the debugger's actions moved out of
  the TUI's `App` and into `emo8067-debug` as a shared `Debugger` that the
  TUI reaches through a `Deref`. It is verified by an independent
  verifier, and the native assessment left it under budget, so no native
  review was due. **T5b** (the GUI's actions on that controller) and
  **T5c** (the guest's keys through the BIOS's `push_key` door, and the
  docs) are what follow.

## Where the 2026-11-25 work is

**The BIOS has a keyboard.** The unit the maintainer chose on 2026-11-25
is closed: `INT 16h`, the BIOS's other half, in the core, with the host's
door, the TUI's forwarding and the runner's `--keys` script. Branch
`feat/bios-keyboard`, cut from `main` at `a4b155f`. The plan is
`odd/tasks/video-bios.md` (T2, S12-S21, L5-L6).

- **The `INT 16h` is the 8086's `INT`**, like the `INT 10h`: it pushes
  FLAGS, CS and IP, it clears TF and IF, and it loads `CS:IP` from the
  vector table. The BIOS is a handler at `F400:01C0` — the entry the
  reference's own map gives for the keyboard (`memory.txt:66`, "16 16x4 =
  58 F400:01C0 - keyboard functions"), the mirror of the video's
  `F400:0190`. The ROM is this project's own; the byte at the entry is the
  `IRET` that comes out of the service.
- **The two services are the reference's own two**, with its own register
  contracts quoted from `re/docs-txt/8086_bios_and_dos_interrupts.txt`:
  `AH = 00h` gets a keystroke without echo and removes it, `AH = 01h`
  checks for one, sets `ZF = 1` when there is none, and leaves it there.
- **The buffer is the BIOS data area**, at the offsets the maintainer
  approved: the head at `0040:001A`, the tail at `0040:001C`, the start
  at `0040:001E`, the size at `0040:0030` — `0040:001A`-`:0031` and
  nothing outside it. The head and the tail hold the absolute offsets of
  the entries to read and to write, the IBM's way. The body is
  `0040:001E`-`:002F`: nine two-byte entries, and **eight keystrokes fit**,
  because one slot stays free so that "the head equals the tail" is
  unambiguously empty. The reference's own map documents none of it, so
  the shape is the IBM PC's and the offsets are this project's own.
- **The scan code is the IBM PC's set 1**, and the oracle is published:
  the table at `https://www.marjorie.de/ps2/scancode-set1.htm`, the one
  Wikipedia's "Scancode" article cites. **The letters are not contiguous
  in it** — `Q = 10h`, `E = 12h`, `I = 17h`, `Z = 2Ch`, `M = 32h` — and the
  corpus is local gold, not committed: `snake.asm:37`-`:41` calls `4Bh`,
  `4Dh`, `48h` and `50h` "bios key codes".
- **`AH = 00h` waits**, one step at a time: the service stays at the
  entry, the machine comes back to it on the next step, and the step
  budget still bounds the run. `AH = 01h` never waits and never removes.
- **The keys come from the host.** The TUI forwards the terminal's keys —
  a key the debugger binds is the debugger's, and in the takeover every
  key but `Ctrl-C` and the four that run the machine (`F5`, `F6`, `F7`,
  `F8`) reaches the guest as well, without taking the debugger's keys
  away: `q` and `:` are the guest's keys there, and the console is reached
  by closing the takeover first. A key is forwarded only while the guest
  is **asking for one** — the machine sits at `F400:01C0` with nothing in
  the buffer — so a key typed while browsing never reaches the buffer, and
  the workflow is to run with `F5` until the guest blocks in `INT 16h` and
  then type. The headless runner takes a script: `--keys SCRIPT`, where
  the text is the keys and `\n`, `\r`, `\e`, `\b`, `\t`, `\\`, `\up`,
  `\down`, `\left` and `\right` name the ones a character cannot.
- **The tree is 821 passed, 0 failed**, the clippy run is clean in every
  crate, `cargo fmt --all --check` exits 0, and the full gate over all
  646 000 captures passes with no family added.
- **It was verified independently, and the verification was worth it.** The
  verifier found the blocker: `set_zero_flag` added four to the stack
  pointer without wrapping, and a guest whose `SP` starts at 2..5 killed
  the emulator with "attempt to add with overflow". The parent's own
  reading of the diff found three more — the size word sat inside the
  ring, the head and the tail were ring-relative, and the CLI's `\r` meant
  the right arrow. One verdict did not stand: the verifier's own set 1
  table had the same mistake the code had, and confirmed the table it was
  meant to check. **A verifier that builds its own oracle from the same
  intuition as the code confirms the code's bug.**
- **The native review of the unit is closed and its authority burned.**
  Four lenses, a refuter and a targeted validator. It found one CRITICAL —
  the size word the guest writes could take the ring's end out of the
  segment and overflow the `u16` addition, which killed the emulator the
  same way the stack pointer had — and it is fixed in `36f2a3f`, with the
  targeted validator passing both its criteria. The acknowledgement was
  the exact one the bound STATUS named. The advisories are not corrections:
  the review says so itself, and the follow-up commit took the ones that
  are this project's own errors.

**The BIOS has a graphics mode.** The unit the maintainer chose on
2026-11-25 is closed too: `INT 10h`'s graphical mode `13h`, the two pixel
functions, and the screen panel that draws the framebuffer. Branch
`feat/graphics-modes`, cut from `main`. The plan is
`odd/tasks/video-bios.md` (T3, S22-S29, L9-L11).

- **The mode `13h` is a mode the machine has.** `AH = 00h` with `AL = 13h`
  sets it: the data area's columns become 40 and its rows 25 — the mode's
  own cell grid, whose cells are eight pixels wide and eight pixels tall —
  the active page becomes zero, because the mode has one page, and the
  machine's mode is **one byte at `0040:0049`**, the IBM's own "40:49 byte
  current CRT mode (hex value)". The **value** this project stores there is
  its own convention: `13h` is the code it chose for 320x200x256. The BIOS
  keeps no state of its own: the mode is read out of the data area every
  time, the way the geometry is.
- **The framebuffer is the published one**: 320 pixels of **one byte**
  each at `A000:0000`, two hundred rows of them, and the pixel at the
  column and the row is at the offset `row * 320 + column`.
- **The two pixel functions are the reference's own**: `AH = 0Ch` writes a
  pixel (`AL` the colour, `CX` the column, `DX` the row) and `AH = 0Dh`
  reads one into `AL`. There is **no page register**, and they answer
  only in the graphical mode: a coordinate outside the framebuffer writes
  nothing and reads zero.
- **The panel shows the graphics page**, drawn **scaled**: each cell of
  the takeover's area is a block of the framebuffer's pixels, the blocks
  tile the framebuffer, and the cell's colour is the **average** of the
  block's colours. The palette is the **VGA's own 256-colour DAC**,
  transcribed from the published table, and the sixteen the project
  already had are that table's first sixteen exactly — they are now
  *defined* as it, so the two cannot drift.
- **The recorded states move, and here is exactly how.** **Seventy-nine of
  the eighty-five move.** **Seventy-four differ in the `00440` line
  alone** — the mode byte, `00` → `03` — and in nothing else. **Five
  differ in more**: `0_sample_vga_graphics` (the rectangle's pixels at
  `A1960`), `pixel` (`AX 0000` → `AX 000F`, the colour it read back), and
  `paramexe`, `z01` and `z02`, which fall into the interrupt vector table
  and **execute memory as code**, so the mode byte's change alters the
  byte they execute. **Six do not move at all**: `Calculator`, `float`,
  `mouse`, `simplest`, `sort` and `writebin`. **`mouse2.asm` never reaches
  its pixels**: it takes `INT 33h` after seven instructions, at the
  baseline too, because the mouse device is out of scope.
- **It was verified independently**, and the verifier's own probes are in
  the tree — `crates/core/tests/verify_graphics.rs` and
  `crates/tui/tests/verify_graphics.rs` — written against the published
  sources and not against the implementation.
- **The tree is 862 passed, 0 failed**, the clippy run is clean in every
  crate, `cargo fmt --all --check` exits 0, and the full gate over all
  646 000 captures passes with no family added.

## Where the 2026-11-24 work is

**The branch is merged.** `feat/tui-memory-window` went into `main` through
pull request #1 on GitHub (merge commit `73aa208`), and **both remotes
carry the same `main`** — GitHub and Codeberg, at `73aa208`. The merge
changed nothing in the tree: `main` and the branch have the same tree
(`8af53ca2`). The branch itself is still on both remotes, as the record
of the work; the next unit takes a fresh branch from `main`.

The TUI has **the guest's screen**: a passive viewer of the emulated
VGA text page, so a program that prints to video memory can be seen.

- **The panel grew.** `Panels.screen` is a `ScreenView` — the page is
  eighty columns by twenty-five rows, two bytes a cell, the character
  and the attribute — and it is read out of the machine's own memory
  through the segment the UI says, the way every other panel is read.
  The core needed **nothing** for that: its memory is flat RAM, so
  `B800:0000` is ordinary memory at physical `0xB8000`.
- **The machine has a video BIOS.** `crates/core/src/bios.rs` implements
  the reference's own **thirteen text-mode services** for `INT 10h`,
  with the register contracts quoted from
  `re/docs-txt/8086_bios_and_dos_interrupts.txt`. The `INT` is the
  8086's `INT`: it pushes FLAGS, CS and IP, clears TF and IF, and loads
  `CS:IP` from the vector table — the two `CD 10` captures of the
  646 000 agree with the chip on the stack, the flags, the landing
  place and the memory. The BIOS is a **handler at an address**: the
  machine installs the vector for `10h` at boot, and the reference's
  own map gives the video functions' entry as `F400:0190`. The ROM is
  this project's own; the reference's `BIOS_ROM` is its code and is
  never copied.
- **The BIOS keeps no state of its own.** Everything it knows lives in
  the BIOS data area at `0040:0000`, at the offsets the reference's
  map gives: the columns at `0040:004A`, the current page's start at
  `0040:004E`, the eight cursors at `0040:0050`, the current page at
  `0040:0062`, the rows minus one at `0040:0084`. The guest can read
  them back, and the panel reads them through the same door.
- **The page is bounded.** The hardware has eight pages of text memory,
  four kilobytes apart, and a page past the last one is the last one.
  The page is read through the segment, so it cannot run off the bus
  whatever segment the UI names.
- **The attribute is drawn.** The foreground is the low three bits and
  the background the high nibble, in the VGA's own sixteen DAC values:
  the guest's colours are the guest's and not the debugger's. The
  background's bright bit is the eighth background and not a shade of
  the seventh, and a blinking cell carries the terminal's blink, so that
  no state is colour alone.
- **The takeover.** `x` takes the terminal over with the page: every
  row but the status bar, where the machine's state is and nowhere
  else. The page is drawn from its top-left corner and what the
  terminal cannot hold is cut. The debugger's own keys keep working
  while it is open, and the keys that act on the listing do not, because
  the listing's cursor is not on the screen while the takeover holds
  it.
- **The plan is `odd/tasks/tui.md`** (T15, S37-S42, L20-L21) and
  `odd/tasks/video-bios.md` (T1, S1-S11, L1-L2). The tree is
  **751 passed, 0 failed** and the clippy run is clean in every crate.
- **It was verified independently, twice.** The native review ran three
  lenses, a refuter and a targeted validator: it found one CRITICAL —
  the window scroll repeated the first cell of the row across the whole
  row instead of moving the cells — and it is fixed. The project's own
  verifier checked S1-S11 against the specs and the silicon: all
  eleven met, and it found three more defects — the guest-writable
  geometry is computed with unchecked, which panics the emulator and
  makes the panel allocate without bound. Those are being fixed.
- **What this slice cannot do.** The graphics modes are not here: `13h`
  and the pixel functions `0Ch`/`0Dh` belong to their own unit, and the
  page of graphics is `A0000:B1000`. The reference's own `1_sample`
  writes "Hello, World!" straight to `B800:0002`, but only after two
  `INT 10h` calls, and the BIOS answers them now — so the corpus's
  programs reach their text.
  corpus's BIOS-using programs need the BIOS slice before their output
  is on the page.

## Where the 2026-11-21 work is

The TUI has a **memory window**: a window over the machine's memory, with
the cursor on a byte and a goto to jump to an address.

- **The model grew.** `Ui.memory_at` is the address the memory panel's
  cursor is at, `Ui.memory_len` is how many bytes the window holds (256),
  and `MemoryView` carries `window_at` and `cursor`. The window is built
  around the cursor, so the UI holds no megabyte of memory.
- **The pane** is the middle column of the bottom band, between the
  registers and the flags: the row address in the gutter, the bytes as
  hex, and the printable side beside them when the panel is wide enough.
- **The keys.** `3` takes the pane, `Tab` cycles the three, the arrows move
  the cursor a byte and a row at a time, `PageUp` and `PageDown` move a
  page, and `g` opens the goto.
- **The address is hexadecimal**, the way the reference types a memory
  address: `0100` and `100h` are the same address, and a text that cannot
  be read is refused with "bad syntax" — the evaluator's own word.
- **The stack is a pane you open**, not a fourth column: `4` opens it where
  the listing is, and `4` again closes it. The window shows the segment,
  the `SP` and the words around it, so a push and a pop are visible as a
  region and not as a number.
- **The source strip** is the context of the current instruction: the
  program's own lines, under the listing, with the line the machine is
  stopped at marked. The assembler records where every source line landed
  (`Program.lines`), and the debug crate's `SourceView` reads them, the way
  every other panel is read.
- **The panes write.** `e` writes the byte under the memory cursor and
  the flag under the flags cursor, in the reference's own expression
  language, and the model's write doors are `Register::write` and
  `Flag::write`.
- **The goto takes a label and a segment**: a name of the program's own
  names first, then a memory reference `SSSS:OOOO`, and then a bare
  hexadecimal offset; the segment the goto named is the one the memory
  pane looks through.
- **The panes have the research's own numbers**: `1` the disassembly, `2`
  the registers, `3` the memory, `4` the flags. The stack is a window
  and opens with `5`.
- **The conditions are a pane**: `b` opens it where the listing is, and
  it draws every breakpoint and every watchpoint with its segment, its
  offset and its condition; the condition under the cursor is edited in
  place.
- **The debug console**: `:` opens it where the listing is, with the
  command line at the bottom and the log above it. The commands are the
  reference's own ten words (`re/docs-txt/debug.txt`), every parameter is
  hexadecimal and every value is printed in hexadecimal, and the text it
  prints is this project's — the reference documents the commands and not
  their output. `p`, the effective addresses and the symbols are refused
  honestly.
- **The design's pass is done**, and so is its polish: the panels are
  not cards, the sections are separated by thin rules, every state
  carries a glyph and not only a colour, and the tokens live in
  `crates/tui/src/theme.rs`. The listing keeps what it needs (five rows
  at 80x24), the strip takes the rest, the memory window's width follows
  its bytes, and the console's caret is the terminal's own. The design's
  document is `design/DESIGN.md`, and the TUI can be captured as an
  image with `crates/tui/examples/screenshot.rs`.
- **The plan is `odd/tasks/tui.md`** (L5-L14). The tree is **601 passed,
  0 failed** and the clippy run is clean in every crate.

## Where the 2026-11-19 work is

The TUI has a **registers panel and a flags panel**, and the register under
the cursor is **editable in place**:

- **The model grew and the renderer did not.** `panels::Register` names the
  thirteen registers the panel shows and `panels::Flag` the nine flags;
  `Registers::cells` is the ordered list the renderer draws, and
  `Registers::flag` reads the flags word. The write is `Register::write`,
  the other side of the same door.
- **The value is typed in the reference's own language**: `1234h`, `4660`
  and `101b` are the same value, `BX+1` is an expression, and a value that
  does not fit in sixteen bits is refused with "value out of range" — a
  truncation would be a lie about what the register holds.
- **The focus**: `Tab` moves it, `1` and `2` take the disassembly and the
  registers, and the arrows move the cursor of the pane that has it.
- **The suite**: 491 passed, 0 failed. The only clippy warning in the tree
  is pre-existing and lives in `crates/asm`.

The plan is `odd/tasks/tui.md` (L5, L6).

## Where the 2026-11-10 work is

The three families the full gate left are **closed**, and the gate over every
capture is green with **no disagreement at all**:

- **The tens correction of `DAA` and `DAS`** — the chip applies it when the
  carry was set, or when the old `AL` was over `99h` **and** the `AF` flag
  was clear or the old `AL` was over `9Fh`. The 4000 `DAA`/`DAS` captures
  cover every one of the 256 values of `AL` with the flag set and with it
  clear, and the rule fits all 4000 of them with no mismatch. The manual's
  prose is looser than the chip, and the chip wins.
- **`AAD` with a zero immediate** — the chip does **not** fault: it computes
  the result, leaves `AH` clear and the low byte untouched, and clears `CF`
  and `AF`. `AAM` with a zero immediate still faults, as the manual says.
- **`IDIV r/m8`** — the **magnitude** of the quotient has to fit in seven
  bits, so a quotient of `-128h` takes the type 0 interrupt. The guide's print ("does not fit in
  the destination") is an erratum for the byte form, and the guide now says
  so. **`IDIV r/m16`** follows the same rule one width up (fifteen bits, so
  `-32768h` faults): no capture covers it, but the chip's division microcode
  does (Shirriff, from Jenner's disassembly), and `odd/tasks/full-capture-gate.md`
  L18 records the change and its two tests.

The gate's three family pins are at **zero**, so a family that grows again
fails the gate the way the count it had did. The push is still the
maintainer's decision.

## Where the 2026-11-10 TUI work is

The TUI has a face now: `crates/tui` (`emo8067-tui`), with ratatui 0.30.2.
It draws the panel model and holds nothing of its own:

- **The shell**: the title with the program and whether it is running, the
  disassembly with the cursor and the colours the research settled (cyan is
  the current `IP`, grey is what has run, yellow is a breakpoint, red is a
  watchpoint), the status line and the help overlay.
- **The keys**: `F5` runs to the next breakpoint, `F8` steps, `F9` sets a
  breakpoint at the cursor, the arrows move the cursor, `?` is the help and
  `q` quits — the reference's own keys where the reference has them.
- **The loader** lives in the debugger's crate: a program is loaded at its
  origin in the segment 0000, the reference's own boot template.

The plan is `odd/tasks/tui.md` (L1). **Still open**: the memory window, the
stack, the source strip, the guest's screen, the debug console and the
reference's command vocabulary, the prompts (`g`, `b`, `w`, `e`), and the
step-back and step-over.

## Where the 2026-11-10 debugger work is

The debugger's core — the part that is not a picture — is a library now,
`crates/debug` (`emo8067-debug`):

- **The expression evaluator** is the reference's own language: a literal in
  decimal, in binary (`101b`) or in hexadecimal with its `h` suffix (`34h`),
  the registers of the 8086, a word of memory written `SSSS:OOOO`, and the
  operators `~ - * / % + - << >> & ^ |`. Its five refusals are the
  reference's words, out of `diasm.dll`.
- **The panel model** is a pure function of the machine's state and of a UI
  state struct: the disassembly, the registers with their flags, the memory
  as hex and characters, and the stack. The TUI and the GUI are two
  renderers of it.
- **The breakpoints** take an expression (`b AX==0x1234 && CS==0x0200`) and
  the watchpoints fire on a write; the memory says where its last write
  landed, because a write of the value that was already there is still a
  write.

## Where the 2026-11-10 assembler work is

The debt the assembler plan left is closed, and the length table has the
three families it was missing:

- **The glued segment override** (`cs:mov ax,1`) keeps its prefix. It was
  worse than refused: the single-line assembler dropped the override
  silently, so the program read `DS:` where it wrote `CS:`.
- **The operand's own segment override** (`mov cs:temp1, si`) is a prefix
  too. It was parsed and thrown away, and the bytes came out without the
  `2Eh` — the reference's own documentation says the manual attachment is
  required when the data is not in `DS`, and three of its examples and its
  own macro library write it.
- **`PUSHA` and `POPA`** are the eight-word sequences the reference's own
  documentation gives. They were seven words each way, so the `SP` was
  never on the stack and the stack was two bytes off after a `POPA`.
- **The second `LOCK`** needed no code: the reference's own binary carries
  the string `LOCK-OPCODE:F0`, so its assembler writes `F0h` twice over,
  exactly as this one does.
- **The register initialisers** (`#cs=1234#` and the rest) are read, and
  the program starts where it says. Three of the reference's own examples
  declare one, and they were running in the wrong state.
- **The length table** has `8F`, `C4`/`C5` and `FF /2`-`FF /5`: fourteen
  rows, 191 encodings in all.

## Where the 2026-10-23 work is

Two units landed, both routed through a worker and an independent verifier,
and both decided by the captures of a real P80C86A-2:

- **The two silicon questions** — `odd/tasks/silicon-questions.md`, closed in
  `49b9d27`. The `8C`/`8E` forms with a displacement, which the chip runs as
  ordinary word-memory forms, and the carry of a rotate by more than one,
  which the chip takes from the edge of the final result. The oracle grew to
  2689 cases and the known-divergence list is empty.
- **The gate over every capture** — `odd/tasks/full-capture-gate.md`, closed in
  `f3a216f`. The gate compares the chip's **memory** as well as its registers
  and flags, and a research gate runs all 646 000 captures. It found
  `PUSH SP` pushing the wrong value — the chip pushes the pointer it had
  already decremented — and it left **36** disagreements in three families,
  which are in "Still open" below with the chip's rule for each.

The verification was in two rounds and it earned its keep: the first round
found a family that was misclassified and a silicon rule that was simply
false, both written with total confidence by the implementer.

**The four commits of 2026-10-23 are not pushed.** `main` is four commits
ahead of `origin/main`, and the push is the maintainer's decision.

**The next unit is not chosen.** The open work is in "Still open" below and in
the two plans above.

## What the project is

`emo8067` — a clean-room, free-software Intel 8086/8088 emulator, assembler and debugger in Rust, intended for Linux/macOS/Windows. Licence: The Unlicense. Pure-Rust core with no dependencies and `#![forbid(unsafe_code)]`.

**Clean-room rule:** reverse engineering establishes *observable behaviour and specifications* only. No code is ever copied or transliterated from another emulator. When this project's own research and the silicon disagree, **silicon wins**, and the manual's own print is preserved and marked as an erratum.

## Where the tree stands

```
cargo nextest run --workspace            1048 passed, 0 failed
cargo clippy --workspace --all-targets   0 warnings, 0 errors
cargo fmt --all --check                 exit 0
python3 odd/research/verify_opcodes.py   OK: 16 rows x 16 cells
the examples' gate      85 of 85 assemble; the runner's gate pins the state
                         each of the 85 leaves behind
the full capture gate  646000 captures, no disagreement; the two CD 10
                         captures among them agree with the chip on the
                         stack, the flags, the landing place and the memory
the front ends         the TUI (ratatui) and the GUI (egui) are two
                         renderers of ONE panel model, in emo8067-debug,
                         and they drive ONE controller: the machine, the
                         breakpoints, the console, the actions and the
                         BIOS's own door into the guest's keyboard
HEAD                   the four pull requests' review-correction commits
                         on feat/gui (see odd/tasks/pr-reviews.md Log);
                         every commit is GPG-signed and every one is pushed
the delivery           four stacked pull requests, one unit each, all
                         mergeable: #2 the BIOS's keyboard (feat/bios-keyboard
                         -> main), #4 the graphics modes (feat/graphics-modes
                         -> feat/bios-keyboard), #5 the GUI (feat/gui ->
                         feat/graphics-modes), #3 the CI (feat/ci ->
                         feat/gui). The merge order is bottom-up. CodeRabbit
                         is installed and evaluates them; the CI gates only
                         #3, because GitHub runs a pull request's workflow
                         from its merge commit and only feat/ci carries the
                         workflows -- that hole is the maintainer's call and
                         it stands
```

Eight gates. Seven run in the everyday tree; the eighth is the research gate
over every capture, and it stands aside when its generated oracle is absent.
The first two are the ones that were proved to fail when broken:

| Gate | Covers |
|---|---|
| `every_first_opcode_byte_the_8086_defines_decodes` | all 256 first opcode bytes, `probed == 256` literal, no exclusions |
| `every_modrm_digit_of_the_8086_is_an_instruction_or_a_named_hole` | 96 `(opcode, /digit)` pairs, `96`, `5` and `91` as literals, cross-checked in both directions |
| `the_word_register_field_names_the_register_intel_table_4_9_says` | all eight `B8`..`BF` encodings, plus the same field in a ModR/M byte. Written against instruction bytes, not the API, because the API is where the encoding mistake hid |
| `every_encoding_consumes_exactly_what_the_manual_says` | 177 encodings: 55 that carry an immediate and 122 that carry a displacement, each with the length the manual's operand format implies, stated by hand. Plain instructions by where `IP` lands, relative jumps by their displacement, `INT`/far `CALL` by the pushed return address, `RET` by how far the stack moved. Phase 1 of `odd/tasks/decode-geometry-gate.md` |
| `an_instruction_touches_only_what_it_is_documented_to_touch` | one instruction of every family, in `crates/core/tests/touched.rs`: the registers it writes, the memory it writes, and every other register, every other byte of the megabyte and every flag the guide marks `—` checked not to have changed. The flags it may change are read out of §1.4, not typed by hand |
| `the_flags_come_out_the_way_a_real_8086_leaves_them` | 2689 cases from 245 opcodes, out of `SingleStepTests/8086`, a real Intel P80C86A-2: the machine state, the instruction, the memory the chip left, and the flags the chip left. Every address in the oracle's `finalmem` line is compared, so both the bytes the chip wrote and the bytes it left alone have to hold the chip's values. The one exception is the undefined flags word a divide fault pushes. The flags the chip leaves undefined are masked out of both sides, because "undefined" means the chip left whatever was there; the flags of a divide fault are not compared — the cause is the divide, not the interrupt — while `INT 0` keeps its defined flags and is compared. The count is pinned exactly, and the known-divergence list is empty: no case in this committed sample disagrees with the emulator |
| `every_capture_comes_out_the_way_the_chip_leaves_it` | every one of the 646000 captures, from the generated 214 MB `capture_oracle_full.txt`: the memory, the registers and the flags. It is a research gate, not a unit test: it stands aside when the generated file is absent, so `cargo test --workspace` never depends on a file outside the repository. The 36 disagreements are pinned in three families, and a divergence outside those families fails the gate |
| `every_flag_the_guide_says_is_untouched_really_is` | one representative instruction per §1.4 row, run with all nine flags set and again cleared; asserts `—` stays, `0` clears, `1` sets. Expectations read out of the document at compile time, so code and oracle cannot drift apart silently. Found the `LAHF`/`SAHF` transposition on its first run |

Plus `python3 odd/research/verify_opcodes.py`, which guards the transcription of the manual into `documentation-guide.md` §1.3 and §1.4: exactly sixteen cells per opcode row, every flag cell inside the Table 2-18 legend. Verified by mutation, not just by passing. **It cannot check whether a cell says the right thing** — see "A second cause" below.

## Completed units

`U1` opcode map re-transcribed · `F10` flag-contract gate, and the `LAHF`/`SAHF` transposition it found · `U2` reject 80186-only encodings · `U3` repair the shipped core (6 defects) · `U4` group 1 on memory · `U5` segment and stack group · `U6` the remaining opcodes · `U7` segment override prefixes · `AUDIT-1` word wrap · `AUDIT-3` `8F` mod · `AUDIT-5` prefix recursion · `AUDIT-7` `BP` → `SS` · `F5` `REP` as a latch · `F1` string-source segment override · `F8` `REP` negates `MUL`/`IMUL`/`IDIV` · `F9` `A8`/`A9` are `TEST` · `F4` four research briefs marked superseded.

The core covers the whole 8086 instruction set including 24 undocumented opcodes the manual prints as `(not used)`. The 8086 has **no opcode holes**: all 256 first bytes decode.

## Open items, in the order they should be taken

### 1. CLOSED — string operations now honour the segment override on their source side

**Closed in `fe16b6c`.** `string_op_once` in `crates/core/src/exec.rs` read the `SI` side through `DS` unconditionally; it now reads `operand_seg(cpu)`, and the `shortcut:` comment that admitted the divergence is gone. The manual is explicit that the *only* thing a segment override cannot reach is the **destination** of a string instruction: Vol. 1, "the only exception is the destination operand of a string instruction which must be in the extra segment", and Vol. 2 p. 2-112 uses `REP MOVS DESTINATION, ES:SOURCE` as its worked example. `STOS` and `SCAS` are still ES-only; `MOVS`, `CMPS`, `LODS` now obey the override.

Introduced by `5bdb235` (U7), before the F5 baseline, and fixed after the F5 baseline.

The vacuous `every_permutation_of_the_prefix_bytes_reaches_the_same_state` is gone. It permuted all four segment overrides and still agreed, because the override could not influence anything. In its place: a test that puts one override on the `SI` side of `MOVS`/`CMPS`/`LODS`, a test that pins last-override-wins, a guard that `STOS`/`SCAS` stay in `ES`, and the order-independence claim kept over `F0 F1 F2 F3` only, the four bytes whose latches come from independent decode columns. Suite after the fix: 215 green (5 + 114 + 96).

### 2. CLOSED — `CX = 0` with `REP`: the manual was right, and it is not an erratum

The code runs **zero** iterations, following the printed manual, Vol. 2 p. 2-41. Microcode settles it in the manual's favour: the `RPTS` sub-routine at ROM address `0x112` is the **first** micro-instruction of all four string routines and jumps straight to `RNI` on a zero count — before any memory access, and without decrementing `CX` (Shirriff, *The microcode and hardware in the 8086 processor that perform string operations*). No source was found for the "silicon runs one iteration" folklore. `rep_with_a_zero_count_runs_no_iterations` stays as it is.

The second test this item said would have to flip alongside it, `a_rep_string_op_with_a_zero_count_executes_nothing`, **does not exist**; there is only one.

### 3. CLOSED except one item — the four gaps, checked against the microcode

- **`POP rmw` / `8F mod`.** The `mod=00/01/10` behaviour was already right, but the *reason* recorded in `pop_to_memory` was wrong: it credited a per-routine table that does not exist. The real reason is structural — the Translation ROM dispatches `mod`/`rm` and computes the effective address before any instruction microcode starts, and the `POP rmw` entry at `0x040` has no branch at all, so no instruction can reject a `mod` value. Rewritten in the code. **`mod=11` and `reg != 0` stay refused and are now marked OPEN**, not settled: the microcode's `M` pseudo-register predicts a register destination, but the only source that appeared to confirm it never mentions `8F` (see item 4a).
- **Intel errata for `A8`/`A9`.** None exists — Intel published no errata for the 8086/8088 family, so there was never an erratum to file. **The question is now settled against us, by silicon.** `SingleStepTests/8086` (`v1/metadata.json`), captured on a real **Intel P80C86A-2 782003 J20 (C)1978**, records `A8`/`A9` with `AF` and only `AF` undefined — the signature of an `AND` — while `3C`/`3D`, the documented `CMP AL/AX, imm`, are recorded with no undefined flags at all. The 8088 capture agrees. That matches the 1979 manual, the 1983 ASM-86 manual, and Jenner's routine table, where `alu r,i` is full at sixteen and a dedicated two-opcode `TEST A,i` exists. **This project ran `A8`/`A9` as `CMP` for two units and was wrong**; see item 3b.
- **The `FF` group's latch interactions.** No defect. Jenner: the group opcodes `F6`/`F7`/`FE`/`FF` have no top-level microcode instruction at all, so nothing in that group reads the `REP` latch — the project's "read by nobody" answer was right *for this group*, and the code comment claiming it generally has been corrected, because `MUL`/`IMUL`/`IDIV` do read it.
- **Silicon `REP` with `CX = 0`.** See item 2. Closed, and the manual is correct.

### 3a. NEW, and it reverses a decision this project had already made

**`REP`/`REPNE` negates the product of `MUL`/`IMUL` and the quotient of `IDIV`.** Jenner, from microcode extracted off an 8086 die: *"Using the REP or REPNE prefix with a MUL or IMUL instruction negates the product. Using the REP or REPNE prefix with an IDIV instruction negates the quotient."* The multiply and divide microcode flips its internal `F1` flag once per negative sign in the inputs, and a `REP` prefix is what loads that flag.

This is the item the F5 brief got **right** and this project dismissed as fiction. The dismissal rested on `mul_group` "reading no flags" — which confuses *the FLAGS register* with *the internal `F1` latch*. Implemented in `ab12c21`. Two banners that called the claim void were themselves wrong and are corrected in the same commit.

**`ab12c21` shipped two defects, both found by independent verification, not by the suite.** `u16::overflowing_neg`'s overflow flag is set exactly when the value is *not* zero, while the carry out of `!lo + 1` is 1 exactly when it *is* zero — the two are opposites, so every product with a zero low half came back un-negated (769 of 65,536 byte-sized cases). And `/7` returns `(quotient, remainder)` from one path, so the shared two-word negation complemented the remainder in every non-zero case (24,256 of 32,768). The four tests that commit added used `3 * 5` and asserted only `AX` for `IDIV`, so **not one of them caught either bug**, and a claim that three of four fail on revert was false: two do. Corrected in the next commit, with the exhaustive byte-sized multiplies and every non-faulting byte-sized `IDIV` that caught both.

The lesson is this project's sixth instance of the same shape, and the sharpest yet: the suite was green over 458,753 wrong word-sized products and 24,256 wrong remainders. What caught it was a verifier building its own probes against an independent reference.

### 4. CLOSED — stale briefs, marked rather than rewritten

Each contained a claim this work overturned. Reading one as current guidance would reintroduce a defect, so each file now carries one banner at the top naming the superseded claims, what is actually true, and the commit where it was settled. **The bodies are unchanged** — the stale claims stay as the record of what was believed, which is why the banners exist instead of edits. Four files, 21 inserted lines, 0 deletions:

- `odd/research/_brief-f5-rep-latch.md` — `CX = 0` does one iteration (manual and microcode say zero); `F3` negates an `IDIV` result (**the project had this backwards**: it negates the *product* of `MUL`/`IMUL` and the *quotient* of `IDIV` — see item 3a); the eight-prefix-byte permutation claim.
- `odd/research/_brief-u6-remaining-opcodes.md:33-35` — silicon does not agree with the "80186 extension" reading of `84`/`85`; both are real 8086 instructions.
- `odd/research/_brief-u7-segment-prefixes.md` — `F2`/`F3` are prefix latches now, not dispatcher arms; `8F` takes `mod=00`, `01` and `10`.
- `odd/research/_brief-verify-f5-and-debt.md` — **not in the list above when this item was written**: the same three false claims appear again at ~lines 11-13. A worker found it while doing the other three.

Still open, and named by the work that did the banners: `documentation-guide.md` §1.3 footnote ‡3 and log entry L14 are marked "now the wrong documents" by `ec669a4`. Untouched.

### 4a. A Deep Research report that over-claimed, and what survived it

`odd/research/_prompt-microcode-closure.md` asked six questions and labelled almost every answer **(a) verified**. Three of its claims were checked by hand; two did not survive:

- **Q6 was a method check for self-consistent arithmetic, and it failed its own check**: it wrote `208 + 7 + 8 + 32 = 256`. It is **255**.
- **Q2's load-bearing citation does not contain the claim.** The report cited Shirriff's *Undocumented 8086 instructions* as the source for "`8F C0` executes `POP AX`" and "`reg != 0` is ignored". The article has no section on `8F` at all. Its structural argument is in there — the hardware substitutes the pseudo-register `M` with a register when there is no effective address — but that is an inference, not a verified statement.
- The same author's own caveat, dropped by the report: *"my analysis is based on transistor-level simulation and examining the microcode; I haven't verified the behavior on a physical 8086 processor."* Everything labelled (a) from that work inherits it.

What did survive is the one link the `A8`/`A9` decision needed: Jenner's **public** routine table lists `alu r,i 16` and `TEST A,i 2`. Eight ALU operations times two widths is exactly sixteen, and `A8`/`A9` are the only accumulator-against-immediate pair left over, so the manual and the microcode agree and this project was the divergent one. The chain then went to an independent refutation, which could not break it and turned up hardware captures that settle it outright. See item 3b.

### 3b. `A8`/`A9` are `TEST`, decided by silicon, after this project ran them as `CMP` for two units

`SingleStepTests/8086` is single-step captures taken on a real **Intel P80C86A-2 782003 J20 (C)1978**, and its `v1/metadata.json` records which flags each opcode leaves undefined. It records `A8`/`A9` with `"flags": ".....a.."`, `AF` and nothing else — the signature of an `AND` — and `3C`/`3D`, the documented `CMP AL/AX, imm`, with **no** undefined flags, because a subtraction defines all six. The 8088 captures (Harris 80C88) agree. I fetched that file and read those entries directly.

So the 1979 manual printed the truth, the 1983 ASM-86 manual printed the truth, the microcode agrees, and **the only thing that ever said otherwise was a source this project adopted without checking.** `cmp_accumulator` is now `test_accumulator`: CF and OF cleared, `AF` left alone, and nothing written to `AL`/`AX`.

Two things make this the most instructive defect in the file. First, it is the same shape as the REP negation — a true claim dismissed by reasoning where a citation was required — and it happened **twice in one session**, in opposite directions. Second, this project's own record says a reviewer once reported `A8`/`A9` as `TEST` and the parent filed it as false; that reviewer was right, and the ground rule that every external finding is a hypothesis to reproduce had already been violated when the rejection was not reproduced, only argued.

The generalisable lesson: when two projects of evidence disagree and one of them is a named individual's measurement on real silicon, the measurement wins, no matter how well the other side is argued.

The lesson matches every other one in this file. The report was *more* confident than the sources allowed, and the two places to check a research output are its arithmetic and its citations — both of which were checkable in under a minute.

### 5. `odd/research/_prompt-audit7-and-friends.md` is the single most valuable document here

A research prompt whose answers closed **four** audit items, two of which reversed decisions the parent had already committed. Reuse it as the template for any future architecture question to another model: it demanded a source hierarchy, asked claims to be labelled by how they were verified, and explicitly made *"not decidable from available sources"* a valid answer. That framing is why it found two things the parent and two verifiers had both missed.

## Eight defects, one cause — and a second cause that arrived with them

Every architecture bug this project shipped came from the same place — **reasoning where a citation was required**:

| Defect | What was assumed |
|---|---|
| word wrap | the 8086 carries from the offset into the segment base |
| `PUSH`/`POP` following `DF` | if string operations move one way, the stack does too |
| `LEA` width | `8D` is odd, so bit 0 means byte |
| `CA`/`CB` immediate | the pairing was swapped |
| `BP` default segment | one default segment for every base |
| string-source segment override | a prefix that reaches a memory operand reaches every one of them |
| `LAHF`/`SAHF` transposed | `9E` and `9F` are adjacent, so swapping them changes nothing structurally — and two unit tests asserted the wrong opcode's behaviour, so code and test agreed |
| the 16-bit REG field | `Reg16`'s discriminants run in the order `words` wants, not the order Intel assigns the field, and `from_bits` was the identity on them. Five of eight registers were named wrong, and **twenty-one tests encoded the wrong table**, so the wrong answer was confirmed from both sides |

That last one is the shape worth remembering. It is not a slip in one place: a project's tests are usually written in the same vocabulary as its code, so when a shared assumption is wrong, the tests do not merely fail to catch it — they **assert it**. Twenty-one tests agreed with each other and with the emulator about a register encoding that no 8086 has ever used. Only running a whole program, whose bytes came from a table rather than from the API, could break that agreement.
| `REP` negates `MUL`/`IMUL`/`IDIV` | dismissed, because "the multiply reads no flags" conflated FLAGS with the internal `F1` latch |
| `A8`/`A9` | the same claim in reverse: a source said silicon runs `CMP` and that was adopted with no citation |

Not one was found by the test suite. Every one was found by a verifier, a microcode disassembly, a hardware capture, or a sourced research answer. **The green suite proves the tests pass, not that the emulator is right.**

The last two are the same mistake pointing opposite ways, in one session: a true claim rejected, then a false claim accepted. Both times the missing ingredient was a citation, and both times the deciding evidence was a **named individual's measurement on real silicon** that nobody had looked for.

## A second cause: the oracle was allowed to disagree with the code

`A8`/`A9` changed behaviour, the footnote changed, and the §1.3 opcode grid did not. Independent verification caught it: the grid is the project's declared oracle for everything built on top of it, so the next unit built against it would have reintroduced `CMP`.

**A behaviour change and the document that is this project's oracle for that behaviour are one unit of work.** A green suite cannot catch this, because the grid is not code: `verify_opcodes.py` checks that every row has sixteen cells and every flag cell is inside the legend, and its own docstring says it cannot tell whether a cell says the *right* thing. A transcription gate can only ever check structure.

Three ways to stop it, in increasing order of cost and decreasing order of independence:

1. **Cheapest, and worth doing now: make the cell and the behaviour one commit.** Every mnemonic change edits the §1.3 cell in the same commit. It is a convention, not a check, and conventions are what this project has already broken once.
2. **DONE — a semantic gate over the flag table.** `crates/core/tests/flag_contract.rs` reads the §1.4 rows out of the document and runs one representative instruction per row, asserting that a row marked untouched really is untouched, that `0` clears and `1` sets. Each case runs twice, all flags set and all cleared, so a write in either direction is caught. **It paid for itself on its first run: it found that `0x9E` and `0x9F` were swapped, so every `LAHF` and `SAHF` in every program was inverted, and 228 tests had missed it because the two unit tests covering those opcodes asserted the wrong opcode's behaviour.** Proved by mutation: three mutants killed (LAHF writing a flag, CLC no longer clearing CF, INC writing CF).
3. **DONE, and it is phase 2 of the plan: gate against silicon.** `SingleStepTests/8086` ships per-opcode captures from a real P80C86A-2 and a per-opcode `metadata.json` naming the flags each opcode leaves undefined. The gate is `crates/core/tests/hardware_flags.rs`: it takes each opcode's undefined-flag mask out of `metadata.json`, runs the case, compares the flags the chip defined, and checks the document in the other direction too - a §1.4 row marked `—` must be a flag the chip left alone. 2689 cases from 245 opcodes, the count pinned exactly, the known-divergence list empty. **What was deliberately not done is the last part of the original claim:** §1.3 is still an authority and not a derived document, because the manual stays the second witness and the gate checks it instead of replacing it. That is the weighing the decision was about, and it landed on keeping the manual. `odd/tasks/hardware-capture-oracle.md`, T6.

## Three tooling hazards

1. **Do not splice Rust source with a Python script that counts braces.** Three attempts in this repo corrupted the file; one deleted an entire function body and left a signature with no parameter list. Use the `edit` tool, or a single targeted replacement whose `old` text was just read from disk, and run `cargo build` immediately.
2. **`edit` silently reverts six pre-existing lines** in `crates/core/src/exec.rs` to pre-rustfmt style. Run `cargo fmt` before every commit and confirm `cargo fmt --check` exits 0.
3. **Never `git checkout` a file a delegated agent just wrote but has not committed.** It destroyed a unit once; recovery meant resuming the agent's session. The agent now commits in stages, and each stage leaves the tree green.

## How this project got its findings

Every external finding arrived as a hypothesis to reproduce, never an instruction to execute — and each reviewer has reported at least one false claim:

- `A8`/`A9` reported as `TEST` — dismissed as **false**, on the reasoning that a later source said silicon runs `CMP`. **That dismissal was itself the error**: the source had no citation, and a real P80C86A-2 disagrees with it. Applied in the end, after silicon confirmed it.
- My own U5 brief's `LAHF`/`SAHF` formulas — **false**. The implementer deviated deliberately and was right.
- My own F5 brief's `CX = 0` and `F3`-negates-`IDIV` — **both false**, caught by the implementer and the verifier.

Subagent discipline that worked: brief by file path, allowed edit surfaces enumerated, atomic commits with the gate in the same commit, and "report defects outside your scope, do not fix them".

## Still open, and what each one would take

| Question | State | What would close it |
|---|---|---|
| `8F` with `mod=11` | **CLOSED — the chip pops into the register** | The captures name the forms "pop dx", "pop si", "pop bp" and "pop bx", and they pop with every `/digit`. The refusal and the `/digit` check are both withdrawn |
| `8F` with `reg != 0` | refused | **settled in our favour**: the captures record `8F` `/1`–`/7` as `"status": "undefined"`, so refusing matches hardware rather than contradicting it |
| Does unsigned `DIV` (`/6`) negate under `REP`? | left alone as a policy | the captures do not cover prefixes. Needs a `F3 F6 /6` case, or the `8086_microcode_v2.zip` listing |
| Is the microcode ROM identical across 8086 steppings? | not decidable | needs a 1978 Stepping 1 die, which is a collector item. Affects all five microcode findings if the ROM changed |
| `SHL`/`SHR`: does silicon update S, Z, P or preserve them? | **CLOSED — silicon updates them** | The captures show the shifts writing the arithmetic flags from the result, and the project had already believed the manual's prose over the table. The captures' `metadata.json` records the *undefined* flags, and the per-opcode files carry the initial and final state, which is what settled it |
| `AAA`/`DAA` against the manual's pseudocode | **CLOSED — the core was wrong twice** | The manual (Oct 1979, page 2-35) says `AAA` zeroes the high-order half-byte of `AL`, and Intel's SDM (Vol 2A, page 3-19) writes the mask as its own step, outside the branch. The core masked only inside the branch, and `DAA`/`DAS` never wrote `AF` at all, although Table 2-21 gives both an `X` in that column. Both fixed in `8dcc9da`, with the mutants shown to fail |
| Does `DAA`'s second rule test the old `AL` or the adjusted one? | **CLOSED — the chip says the old one** | The hardware settles it: `DAA` on `AL = FAh` leaves `AL = 60h` with the carry set, which is the old value testing true. Intel's SDM writes the same (`IF ((old_AL > 99H) or (old_CF = 1))`). The 1979 manual has no rule text and the classic pseudocode says the adjusted value; the captures in `crates/core/tests/hardware_flags.rs` decide it |
| `PUSH SP` | **CLOSED — the chip pushes the stack pointer it had already decremented** | The 1979 manual says to push the pointer before the push; the P80C86A-2 pushes the decremented pointer. `push sp` with `SS:SP = A291:6068` leaves `6066h` at physical `A8976h`. The print is an erratum against the silicon. Fixed in `f3a216f`, in both the `50h`-`57h` dispatch and the `FF /6`/`FF /7` push |
| `DAA`/`DAS` tens correction | **CLOSED — the chip's rule, and it is stricter than the manual's** | The chip applies the tens correction when the carry was set, or when the old `AL` was over `99h` **and** the `AF` flag was clear or the old `AL` was over `9Fh`. The 4000 `DAA`/`DAS` captures cover every one of the 256 values of `AL` with the flag set and with it clear, and this rule fits all 4000 with no mismatch. `daa()` in `crates/core/src/exec.rs` runs it, and the family pin is at zero |
| `AAD` with a zero immediate | **CLOSED — the chip does not fault** | It computes the result, leaves `AH` clear and the low byte untouched, and clears `CF` and `AF`. `AAM` with a zero immediate still faults, as the manual says. `aad()` in `crates/core/src/exec.rs` runs it, and the family pin is at zero |
| `IDIV r/m8` | **CLOSED — the magnitude of the quotient has to fit in seven bits** | A quotient of `-128h` takes the type 0 interrupt, although it fits in the signed byte the quotient goes to. The guide's "does not fit in the destination" is an erratum for the byte form |
| `IDIV r/m16` | **CLOSED — fifteen bits, by the microcode** | No capture has a dividend that can produce a quotient of `-32768h`, but the 8086's division microcode (`POSTIDIV`, Shirriff from Jenner's disassembly) rejects a quotient whose top bit is set, restricting the word quotient to `-32767..32767`. `-32768h` takes the type 0 interrupt. Fixed in `mul_group()` and pinned in `crates/core/tests/regression.rs`; `odd/tasks/full-capture-gate.md` L18 |
| The 16-bit `REG` field | **CLOSED — the 80186's order had been implemented** | The 8086's Table 4-9 gives `AX CX DX BX SP BP SI DI`; the 80186 moved the 16-bit registers to make room for `AH CH DH BH` in the 8-bit field, and every modern reference quotes that later table. The 1979 manual's own table and a real P80C86A-2 agree with each other: `MOV SP,AX` is `8B E0`. The core, the guide's note and every hand-assembled program had followed the later order. Fixed in `98fc6f3`, with thirty-eight hand-assembled tests re-encoded |
| `8C` with a register destination | **CLOSED — it is an 8086 instruction** | The project refused it as an 80186 encoding, on the strength of the manual printing `(not used)`. The chip runs it: `8C DF` is `MOV DI,DS`, with the segment landing in the register. The refusal is withdrawn, and so is the guide's claim that `8C` and `8E` take `MOD=000` only — the chip runs all four `MOD` values for both |
| `8C`/`8E` with a displacement | **CLOSED — the chip runs both forms** | The manual prints `(not used)` and §1.3's note says so; the core executes every `MOD`. The captures have `8C` and `8E`, and the set's README says the `reg` field's high bit is ignored — the `mod` field is another question, and the hardware can answer it. **It answered in `49b9d27`:** the P80C86A-2 runs `8C` and `8E` with `MOD=01` and `MOD=10` as ordinary word-memory forms. `8C` writes the selected segment as a little-endian word at the effective address, `8E` reads that word into the selected segment, the `reg` field's high bit is ignored, no flag changes, and the displacement is consumed. The 1979 print's `(not used)` is an erratum for those two forms. `odd/tasks/silicon-questions.md` |
| `8C`/`8E` with a displacement | **CLOSED — and the core was right to run them** | The manual prints `(not used)` for `8C MOD 1--` and `8E MOD 1--`, and §1.3's note says so; the core executes every `MOD`. Refusing them would be a change on a document's print rather than on evidence about the chip, and `MOV DS,AX` is a bread-and-butter 8086 instruction. The microcode's `MOV Sreg` entry would say whether the address unit computes an effective address for them. **The captures answered it instead, in `49b9d27`: the chip runs them, the core already did, and the print is the erratum** — see `odd/tasks/silicon-questions.md` |
| The length table's missing families | **CLOSED — fourteen rows, 191 encodings** | `8F` (`POP r/m16`), `C4`/`C5` (`LES`/`LDS`, which read a far pointer through the R/M field) and `FF /2`–`FF /5` (the indirect calls and jumps) are in the gate's table now. The indirect ones needed what the gate did not have: their length is not in `IP`, which is where they went — the near call is measured through the return address it pushes, and the jumps through the address the pointer was read from. `9e2252b` |
| The flag rows marked `X` and `U` | **CLOSED — the captures are the oracle now** | `X` is value-dependent and `U` is undefined, so the flag contract asserts nothing for them: for `ADD`, `ADC`, `SUB`, `SBB`, `CMP`, `DAA`, `DAS`, `CMPS` and `SCAS` it proves only that `D`, `I` and `T` are untouched. Two of the eight defects from the last session lived in that hole. The touches gate claims which flags *may* change, not what they become. Closing it means asserting values, which means the operand values, which means the gate has to become a specification rather than a consistency check. **That is what phase 2 became:** the oracle gate asserts the chip's own flag values for every opcode it covers, and checks the document in the other direction. `odd/tasks/hardware-capture-oracle.md`, T6 |

## The hardware oracle

`SingleStepTests/8086` — Daniel Balsom's hardware-generated suite for the
Intel P80C86A-2 — is now the project's oracle for what a flag *becomes*. It
is 160 MB of gzipped JSON, so it is not vendored: a script in
`odd/research/extract_capture_oracle.py` takes it apart into text files.
The committed oracle, `odd/research/capture_oracle.txt`, holds **2689** cases
from **245** opcodes, and `crates/core/tests/hardware_flags.rs` runs that
sample against the emulator. The full capture set is a separate generated
oracle, `odd/research/capture_oracle_full.txt`, with **646000** cases:
`python3 odd/research/extract_capture_oracle.py --all` writes it, it is
**214 MB**, and it is gitignored rather than committed.
`crates/core/tests/hardware_full.rs` is the research gate over it. It
stands aside when the generated file is absent, so the everyday test run
never depends on a file outside the repository. The first slice was the
eight ALU groups: 400 cases, 58 opcodes.

By the end of the silicon unit it had already paid for itself seven times,
and every one of them by disagreeing with this project:

- the 16-bit `REG` field was the 80186's order, not the 8086's;
- `DAA`'s second rule tests the old `AL`, not the adjusted one;
- `8C` with a register destination is an 8086 instruction;
- `INC`/`DEC` overflowed on the wrong side, and so did the rotates;
- `POP r/m16` pops into a register, and ignores its `/digit`;
- `XLAT` indexes with an unsigned `AL`;
- `C6`/`C7` ignore their `/digit`.

Ten more came out of closing the two families that were open: the shift
group's overflow, the count of `CL` (the 8086 does not mask it to five
bits, which is what the later processors do), and the I/O bus (a port is
not a memory address; with nothing attached to it a read returns all
ones). **Six of the 1533 cases still disagree, all of them the carry of a
rotate by more than one, and all of them unexplained — that was the state
at `6e28bc8`, and it is wrong now.** The committed sample holds 2689 cases
from 245 opcodes instead of 1533, and **no case in that sample disagrees
with the emulator any more**: the six cases are explained, and the chip's rule is
the one the emulator runs. A rotate by more than one takes its carry from
the edge of the **final result** — `ROL` from bit 0, `ROR` from bit 15,
and `RCL`/`RCR` carry on through the extra bit — and its overflow is the
sign change of the final one-bit step. The old "the bit that left" rule is
wrong in 516 of 30687 rotate cases. A count of zero is a complete no-op.
The suspicion that the extraction writes the wrong memory for those cases
was tried, and **the audit is dead**: an audit of the effective address
against the chip's own bus cycles is wrong itself, since it disagrees with
the chip in the files that pass the gate too. **The stronger conclusion
that the extraction's memory agrees with the chip's own RAM list was
wrong, though.** The old recovery read a byte at an odd address from the
low half of the sixteen-lane bus field and put it one address too high,
and it recovered a write-only byte as if it had been read. A write carries
the value the chip wrote, not the value that was there before it, so that
byte must not be handed to the emulator as the answer. The corrected
recovery matches every capture's own `ram` list; against it, the old
recovery differed in **118778** of the **646000** initial-memory cases and
in **55796** of the final-memory ones.
`odd/research/test_extraction_contract.py` pins both rules. The plan is
`odd/tasks/full-capture-gate.md`.

**The other question the same captures closed.** The P80C86A-2 runs `8C` and
`8E` with `MOD=01` and `MOD=10` as ordinary word-memory forms: `8C` writes
the selected segment as a little-endian word at the effective address,
`8E` reads that word into the selected segment, the `reg` field's high bit
is ignored, no flag changes, and the displacement is consumed. The 1979
manual's `(not used)` print for those two forms is an erratum. The plan
is `odd/tasks/silicon-questions.md`.

The `X` and `U` rows of §1.4 are no longer a hole. The oracle gate
compares every flag the chip defined, and it checks the document in the
other direction too: a row that marks a flag with an em dash says the
instruction does not touch it, and the captures say whether the chip
agreed. That check passes on all 2689 cases, so every flag the document
calls untouched is one the chip left alone.

`odd/tasks/hardware-capture-oracle.md` is the plan for the committed sample:
T5 covers the whole opcode space, T6 makes the captures the flag oracle and
checks the guide against them, and T7 closes the rotate carry. The gate
pins the sample's count exactly and names no divergence.
`odd/tasks/full-capture-gate.md` is its companion: it owns the final-memory
comparison, the research gate over all **646000** captures, and the findings
that gate leaves. **The full set agrees with the emulator in every case**: the
36 disagreements the three families held are closed, and a divergence outside
those families still fails the research gate.

## The I/O bus

A port is not a memory address. The 8086 has a separate I/O bus, and the
reference implementation made it a 64 KB file at `C:\emu8086.io` with byte N
of the file behind port N, so reaching a device meant a writable file at the
root of the drive. The core now has the bus in the process: a `Device` trait,
a bus that hands each port to the device that owns it, and a shared handle so
a device can be watched from outside the emulator while it runs. A port
nobody owns reads as all ones and swallows writes, which is what the bare
chip does and what the captures confirm.

The three devices with a documented port map are in: traffic lights on 4,
stepper motor on 7, robot on 9/10/11, with their protocols in
`re/docs-txt/io.txt`. The bus also speaks a framed protocol over a unix
socket, so a device can live in another process: the CLI takes
`--device-socket PATH`, and the frame is `type(1) port(2) value(1)` with a
one-byte reply. The server is served between the emulator's instructions. A
`SPACE` frame returns the flat 64 KB view of the port space, the way the
old file showed it — but it is a view and not the bus's storage: the chip
wins, so a device that writes a port byte does not reach the program.

## Decisions of 2026-10-19, and what they settle

| Question | Decision | Why it matters |
|---|---|---|
| What is the oracle for the flags? | **The manual first; the hardware captures come in phase 2** | The captures record flags and not operand formats, so they cannot close the geometry half of the phase. `documentation-guide.md` §1.4 stays the oracle until phase 2 says otherwise |
| What happens to the 86 example programs? | **Local gold, never committed** | They live under `re/extracted*/`, which is gitignored because it is derived from a proprietary binary. Running them is allowed; versioning them is not |
| `8F` with `mod=11` | **CLOSED — the chip pops into the register** | The captures name the forms "pop dx", "pop si", "pop bp" and "pop bx", and they pop with every `/digit`. The refusal and the `/digit` check are both withdrawn |
| `AAA`/`DAA` against the manual | **The core is corrected, not the manual** | Two defects: the mask was conditional and `AF` was never written. The manual's page 2-35 and the SDM's Volume 2A agree, and the SDM's `AL := AL AND 0FH` sits outside the branch |

## Next session, in order

1. ~~Fix the string-source segment override (item 1)~~ — done in `fe16b6c`; its replacement permutation test had to be written from scratch, because the F5 verification report it referred to is in neither memory nor the repo.
2. ~~Decide item 2 with a primary source~~ — done; microcode settles `CX = 0`, and it is not an erratum.
3. ~~Correct the five stale briefs (item 4)~~ — done; four files carry banners, and a sixth document turned out to be wrong.
4. ~~Decide the oracle question~~ — decided 2026-10-19: the manual stays the oracle and the hardware captures come in phase 2. See "Decisions of 2026-10-19" above. ~~**Phase 2 is now the next unit of the plan**~~ — **phase 2 is done**: the captures are the oracle now (see "The hardware oracle" below), and the plan is `odd/tasks/hardware-capture-oracle.md`.
5. **Keep growing the program corpus.** `crates/core/tests/programs.rs` has thirty programs — the two BCD ones landed with the `AAA`/`DAA` fix — and twenty-eight and found the REG-field defect on its first execution, which is the highest yield per line of anything in this repo. Batches two and three added: the direction flag moving pointers backwards, `INT`/`IRET`, a far `CALL`/`RET`, a signed `XLAT` index, writing a segment register and indexing through it, `LOOP`'s counting rule, `CBW`/`CWD`, an overflowing byte multiply, a shift loop, an XOR checksum, a program reading its own instruction stream, `REP` with a zero count, nested `CALL`s, self-modifying code written through `DS` and executed through `CS`, two segments at one offset, a linear search in both outcomes, and `REPE CMPSB` over two buffers. **Two rules for every new program.** Mutate the exact rule its name claims — one of the twenty-eight proved nothing until a mutation survived it. And never write an expected value from memory: the packed-BCD program was cut rather than guessed, which is how the `AAA` masking question in "Still open" was found, and it is written now — the touches gate found four of its own expectations wrong the same way, every one of them a sentence remembered rather than computed. Hand-assembly errors so far, all caught because the emulator disagreed: `BE` for `SI`, `BB` for `BX`, `46` for `INC SI`, `5E` for `POP SI`, `disp16` byte order, `89 C6` read as a memory store when `mod=11` makes it a register move, and a program one byte short.
6. ~~**`T13`, the assembler.**~~ — **DONE and verified.** The crate `crates/asm` (no dependencies) reads §1.3 of `documentation-guide.md` at compile time, the way the flag contract reads §1.4, so the instruction table exists once in the project instead of twice. The plan is `odd/tasks/assembler.md` (ten specs, seven tasks, log L1-L8).
   - **The examples.** The gate `crates/asm/tests/examples.rs` assembles the reference's own eighty-five examples — local gold, gitignored, never committed — and **all eighty-five assemble**. What it took: four dialect defects (a word's trailing edge is the *first* character of what follows it; `ENDM` is read as a word, because the reference writes `<name> ENDM`; `offset` is a *term* of an expression; and there was no `include`), the reference's own workaround for a conditional jump that is too far (the opposite instruction and a big jump, five bytes; `JCXZ` becomes `OR CX,CX` and two jumps, seven bytes), and the emission of the prefixes the source writes (the bytes come out of the map, not out of a list).
   - **Verified independently.** A read-only verifier rebuilt the differential from scratch at every commit and checked all 284 conditional jumps itself: 270 in reach, 14 rewritten, every rewrite landing exactly on its label. No blockers; three advisories, all named in `odd/tasks/assembler.md`'s L8.
   - **The goldens cannot be had yet.** The reference is a PE32 Windows program and there is no wine here, so its assembler cannot be run to produce the bytes to compare against. The gate is therefore "they assemble"; the byte-for-byte comparison waits for a way to run the reference.
   - **Still open in the assembler**, all named in L7 and L8: the glued form `cs:mov ax,1` is still refused; `PUSHA`/`POPA` carry the prefix but the reference's own expansion does not; the map's second `LOCK` cell is `F1h` and the assembler writes `F0h` twice; the `E9h` displacement is sixteen-bit signed and the reference past 32767 bytes is unknown.
   - **A finding from the captures.** The 8086's 8-bit R/M field reaches all eight byte registers — the captures show `88 F4` running `MOV AH,DL` — and the 1979 print says otherwise. The chip wins; the guide's legend is marked in `odd/tasks/assembler.md`'s log.
7. ~~**`T12`**~~ - **DONE.** The runner assembles and runs a `.asm` (the reference's own load model, from its boot template: the load segment `0000`, the load offset the program's `ORG`), and the harness runs the eighty-five local examples and pins the state each one leaves behind. The goldens live in `re/extracted/app/goldens/`, gitignored with the examples they come from.
8. ~~**The unit chosen by the maintainer on 2026-10-22: emit the prefixes.**~~ — **DONE and closed, and it had already landed on 2026-10-21, the day before this item was written.** `0a4ae80` emits the prefix bytes out of the guide's own map — `REP/REPE/REPZ` is `F3`, `REPNE/REPNZ` is `F2`, the first `LOCK` is `F0` — before the opcode, and `fdaea50` pins the bytes of every prefix the map gives, in the order the source wrote them. **The claim that the assembler parsed a prefix and threw it away is true of 2026-10-21 and wrong now**: `rep movsb` assembles to `F3h A4h`, and six of the eighty-five examples carry a prefix, eleven instructions in all. The plan is `odd/tasks/assembler.md` (S10, L7 and L8).
9. ~~**The unit chosen by the maintainer on 2026-10-23: the two silicon questions.**~~ — **DONE and closed in `49b9d27`**: the `8C`/`8E` displacement forms and the carry of a rotate by more than one, both settled by the P80C86A-2's own captures. The oracle holds 2689 cases from 245 opcodes, the gate pins that count exactly, and the known-divergence list is empty. The plan is `odd/tasks/silicon-questions.md`.
10. ~~**The unit chosen by the maintainer on 2026-10-23: the gate over every capture.**~~ — **DONE and closed in `f3a216f`.** The oracle now carries the chip's final memory and the gate compares it; the corrected extraction recovery matches every capture's own `ram` list; and `crates/core/tests/hardware_full.rs` runs all **646000** captures. The same commit fixes `PUSH SP`: the chip pushes the stack pointer it had already decremented, so the 1979 manual's print is an erratum against the silicon. The full gate leaves **36** disagreements in three families — `DAA`/`DAS` (**28**), zero-immediate `AAD` (**6**) and `IDIV r/m8` (**2**) — all named in "Still open" above. The plan is `odd/tasks/full-capture-gate.md`.
11. ~~**The unit chosen by the maintainer on 2026-11-10: the three families the full gate left.**~~ — **DONE and closed.** The tens correction of `DAA`/`DAS`, the zero-immediate `AAD` and the seven-bit quotient of `IDIV r/m8` are all the chip's rule now, the family pins are at zero, and the gate over all 646000 captures has **no disagreement left**. The plan is `odd/tasks/full-capture-gate.md` (L17).
12. ~~**The unit chosen by the maintainer on 2026-11-10: the assembler's debt and the length table.**~~ — **DONE and closed.** The glued segment override keeps its prefix (`21099ac`), `PUSHA`/`POPA` are the eight-word sequences the reference's own documentation gives (`d7c1cd8`), the second `LOCK` needed no code because the reference's own string says `LOCK-OPCODE:F0` (`re/FINDINGS.md`), the register initialisers are read and the program starts where it says (`ed2e4b6`), and the length table got the three families it was missing (`9e2252b`). The plan is `odd/tasks/assembler.md` (L9).
13. ~~**The unit chosen by the maintainer on 2026-11-10: the panels the TUI
    still lacks**~~ — **they are DONE**: the registers panel with its
    editing in place and the flags (2026-11-19), the memory window with
    its goto (2026-11-21), and the stack pane and the source strip
    (2026-11-21, later the same day). The plan is `odd/tasks/tui.md` (L5
    to L13). **The guest's screen is done too** (2026-11-24, `735f224`),
    and with it the TUI has every panel the research's layout draws. The
    design pass the maintainer asked for — functions first, design last
    — is done. What is left of the TUI is T17 (packaging and CI) and
    T18 (the GUI, the last stage).
14. **The GUI is in flight** (T18), on the branch `feat/gui`, cut from
    `feat/graphics-modes`. The maintainer chose it on 2026-11-25 with
    three decisions: **"La GUI de depuración, al lado de la TUI"**,
    **"egui 0.36.2 y el MSRV sube a 1.95"**, and **"La GUI primero"**
    (T17, packaging and CI, after). The shape is the research's own
    rule, already implemented: "the panel model is the product; ratatui
    and egui are two renderers of it" — `emo8067-debug` re-exports
    `Panels`, `ScreenView` and `Ui`, and `Panels::of` reads "Nothing
    here reads a terminal: the same call serves the TUI and the GUI".
    **T1, T2, T3 and T4 are closed, each with a commit and each with the
    native review's approval and its authority burned** (`de50120`,
    `b686c0e`, `e4f1944`, `22fccb7`, plus the follow-ups `d2ecc5a` and the
    bounded correction `d991236`): the crate `emo8067-gui` with egui/eframe
    0.36.2, the Vulkan-then-OpenGL fallback, the logger, the console's
    parser moved into the debug crate, the shared cursors in the `Ui`, the
    seven panels' widgets, the model's contract, and **the guest's screen
    drawn as real pixels** — the framebuffer's 320×200 as one texture with
    the DAC's own colours, and the text modes as the character grid. **943
    passed, 0 failed**, clippy clean, fmt clean, the 646 000-capture gate
    green. **T5 is next** (the actions and the guest's keys). The plan is
    `odd/tasks/gui.md` (S1-S13, T1-T5, L1-L8), and the plan's log says what
    each unit still owes. The unit's open advisories are in that log too,
    and the native review's one CRITICAL — the egui grids that never ended a
    row, so the registers and the flags panels could show nothing — is
    fixed and proved by a headless layout test. **T4's review** found no
    blocker either: the risk lens found nothing at all, and the other three
    lenses' advisories are fixed (the attribute byte's rule is the model's
    own, the picture is mapped only while the window is open, the texture's
    picture is behind an `Arc`, the grid is found by its rows and proved by
    the guest's character in it) or named as T5's (the blink, the snapshot's
    invalidation, the window's way back).
    **The unit is verified.** The independent verifier the unit owed has
    run, and it found **two blockers**. **B1**: the right panel stacked
    the memory window's thirty-two rows, the stack and the conditions with
    **no scroll area**, and the window opened at 960×640, so the two
    sections fell under the panel's clip rect and were **never painted** —
    the specs S4 and S6 name, and no test of the repo's own could see it,
    because that test checked the row builders and not the layout. **B2**:
    S3 said eframe's features were "exactly" four and `glow` was on; the
    log and the native review had the OpenGL fallback deliberate, so the
    **spec** was the stale half, and S3 and S12 are amended to say what the
    code does. Both are fixed and re-verified, with the **RED at the
    baseline** to prove it: the verifier's own probe fails three of five
    at the pre-correction code. **Eight probe files and thirty-nine tests
    are in the tree**: the DAC against the published VGA palette, the
    DAC's move out of the TUI's theme, the framebuffer's row-major layout,
    the shared state's move into the debug crate, the guest's pixels, the
    panels on the screen, the GUI's single reading of the machine, and the
    verifier's own layout probe. The plan's log says all of it (L8).
15. **What is left besides that.** **The keyboard of the BIOS
    (`INT 16h`)** is **done**: closed on 2026-11-25 on the branch
    `feat/bios-keyboard`, cut from `main` at `a4b155f`. The reference
    documents exactly two functions — `00h` gets a keystroke and removes
    it from the buffer, `01h` checks for one and leaves it — and its own
    memory map gives the keyboard buffer **no** home, but it **does** name
    the keyboard's entry: `F400:01C0` (`memory.txt:66`). The maintainer
    settled the two open decisions on 2026-11-25: the buffer lives in the
    BIOS data area at the offsets the maintainer approved, and the
    keystrokes come from the host's injection (the TUI forwards the
    terminal's keys, the headless runner takes a `--keys` script).
    `INT 16h/00h` waits when the buffer is empty, and the scan code is
    the IBM's set 1 — the corpus is local gold, not committed, `snake.asm`
    calls `4Bh`, `4Dh`, `48h` and `50h` "bios key codes". The specs are
    S12-S21 of `odd/tasks/video-bios.md` (T2, L5-L6), and the state is in
    "Where the 2026-11-25 work is" above.
    **The graphics modes of the video BIOS** — `13h`, the page of graphics
    at `A0000:B1000`, and the pixel functions `0Ch`/`0Dh` — **are in**:
    they are their own unit, the screen panel draws the framebuffer
    scaled, and the unit was chosen by the maintainer on 2026-11-25 ("Una
    unidad: el BIOS y el panel", "Bloques escalados, con el color
    promedio"). Its specs are **S22-S29** of `odd/tasks/video-bios.md`
    (T3, L9-L11), and its research corrected three things the brief had
    wrong: the framebuffer is **one byte per pixel**, the palette is the
    **VGA's own DAC** (not the `{0, 51, 102, …}` cube of Windows 3.x),
    and the mode's word is **`0040:0049`**, one byte — not `0040:0063`,
    which holds the 6845's base port. **See "Where the 2026-11-25 work is"
    above.**
    T12 a fondo, the eighty-five examples run with their own baseline pinned;
    the two load models (the headless runner's and the debugger crate's
    loader), which agree today and should be one; and `#MEM=`, the memory
    the reference's `.binf` file can carry, which both frontends ignore.
    The assembler now parses the build directives (`#make_bin#`,
    `#make_com#`, `#make_boot#`, `#make_exe#`, `#mem=…#`), refuses an
    unknown `#directive=` with the reference's `wrong assembler
    directive:`, and `Program::binf()` renders the positional `.binf`
    content; its `#make_exe#` MZ header and the `.binf` file writer in a
    build command are still open (`odd/tasks/assembler.md` T8, L11).

## Files worth reading first

| Path | What |
|---|---|
| `odd/tasks/emu8067-foss.md` | specs, every decision, the U1..U8 plan, audit items, and the log |
| `odd/tooling.md` | environment facts: Ghidra paths, what `analyzeHeadless` needs, `innoextract` |
| `odd/research/_prompt-audit7-and-friends.md` | the research prompt template |
| `odd/research/_prompt-microcode-closure.md` | the second use of that template; its answer over-claimed, see item 4a |
| `SingleStepTests/8086`, `v1/metadata.json` | **not in the repo, and the source the hardware oracle is built on.** Single-step captures from a real Intel P80C86A-2, recording per opcode which flags end up undefined. Free, no hardware, and it settles flag questions a transcription cannot. See "A second cause" above |
| `re/FINDINGS.md` | the behavioural contract recovered from the reference implementation |
| `odd/research/feature*`, `softonic-build-comparison.md` | feature inventory and the repack analysis |