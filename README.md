# emo8067

A clean-room, free-software Intel 8086/8088 emulator, assembler and debugger
written in [Blood](https://blood-lang.org/), with a headless runner, a terminal
debugger (TUI) and a windowed debugger (GUI).

The original [emu8086](http://www.emu8086.com) is a capable 8086 teaching
emulator, but it is Windows-only, closed-source shareware behind a 14-day
trial, and there is no clear answer to where a Windows user should download
it from. This project exists to provide the same capability as free software
on the supported platforms, and then to go beyond it.

## Clean-room

Nothing in this repository is derived from decompiled third-party code.

Reverse engineering of the reference implementation was used **only** to
establish observable behaviour: which instructions exist, what the operand
syntax is, how flags are defined, what the device and interrupt buses do,
and what the user interface actually offers. The emulation core is written
from the public Intel 8086/8088 architecture documentation and from
executable tests.

The full reverse-engineering report, including the reference binary's
module map and behavioural contracts, lives in
[`re/FINDINGS.md`](re/FINDINGS.md). It is a specification document, not a
source of code. That report is the only committed deliverable under `re/`;
Ghidra databases, decompiled output, extracted reference examples/goldens and
the reference's help text are local, gitignored research inputs and are not
part of the repository.

The opcode and flag tables in `odd/research/documentation-guide.md` are
transcribed from the Intel 8086 Family User's Manual. Where the printed
manual and real silicon disagree, silicon wins and the manual's own print
is kept and marked as an erratum — most visibly at `0F`, which the 1979
printing lists as unused and the hardware executes as `POP CS`.

## Layout

| Path | What it is |
|---|---|
| `workspace.blood` | Blood workspace pinning `0.0.29` and the root package plus the `gui/` member. |
| `package.blood` | Root Blood package (`emo8067`, entry `emo8067.cli.main`): core/asm/debug/CLI/TUI and their dependencies (`terminal`, `tui`, `ui.tokens`), with no `pkg/ui`. |
| `gui/package.blood` | GUI workspace member (`emo8067.gui`): `pkg/ui`/`pkg/ui.app` plus the root package. |
| `src/core` | The emulator core: memory/registers/flags/execution, history/rewind, VGA BIOS and keyboard, devices, transport. |
| `src/asm` | Opcode tables generated from `documentation-guide.md`, literals, lines, macros, directives, assembler, disassembler, `.binf` and MZ EXE headers. |
| `src/debug` | Expression evaluator, machine loader, breakpoints/watchpoints, console commands, panel model and debugger controller. |
| `src/cli` | Headless `run`/`disasm` runner, flags, exit codes and device socket. |
| `src/tui` | Terminal debugger over `pkg/tui`/`pkg/terminal`. |
| `gui/src` | Windowed debugger over `pkg/ui`/`pkg/ui.app`. |
| `tools` | Opcode-table generator, transcription helpers and the reference gate (`differential.py`). |
| `tests/differential` | Authored differential corpus and the recorded Rust-oracle reference outputs. |
| `design/DESIGN.md` | Design tokens, layout, glyphs and interaction rules. |
| `odd/tasks/blood-rewrite.md` | Completed rewrite plan, specifications, task table and log (historical record). |
| `odd/research` | Opcode/capture research sources and historical research notes; `documentation-guide.md` is the canonical opcode table source. |
| `odd/HANDOFF.md` | Current session state and historical context. |
| `re/FINDINGS.md` | Reverse-engineering report on the reference implementation (the only tracked `re/` deliverable; local artifacts are gitignored). |

## Building and running

Requires [Blood](https://blood-lang.org/) `0.0.29` (pinned in
`workspace.blood`). The root package (core/asm/debug/CLI/TUI) uses Blood's
normal linker requirement (Clang 16+ per Blood's guide). The GUI's `pkg/ui`
C sources use `-std=c23`, so the GUI package requires **Clang 18+**; on Linux
it also links against Wayland and xkbcommon (`pkg-config`, `libwayland-dev`,
`libwayland-bin`, `libxkbcommon-dev`). Core/CLI/TUI-only gates do not link
`pkg/ui`.

```sh
blood pkg fetch
blood check
blood test --all-reaching --release
blood lint

# Core/CLI/TUI only (no pkg/ui link):
blood check --frozen src
blood test --all-reaching --release src

# GUI package only (Clang 18+ and Wayland/xkbcommon):
blood check --frozen gui/src
blood test --all-reaching --release gui/src

blood build emo8067.cli.main -o emo8067-cli --release
blood build emo8067.tui.main -o emo8067-tui --release
blood build emo8067.gui.main -o emo8067-gui --release
```

The binaries run as:

```sh
emo8067-cli run program.asm --golden
emo8067-cli disasm program.asm
emo8067-cli build program.asm -o program.com
emo8067-tui program.asm
emo8067-gui program.asm
```

The GUI is built on the native Blood `ui`/`ui.app` packages
(`gui/package.blood`). Its header provides the New-menu templates (COM, EXE,
BIN, BOOT), a source editor with split views and assemble/assemble & run, a
syntax-highlighted source strip, a base converter with an ASCII charmap, a
parsed-program symbol viewer, HTML export of the loaded source next to the
source file, a virtual-drive panel (FLOPPY_0..3 mount/new/eject, write boot,
boot) and a local examples browser.

`build` writes raw bytes for `.com`/`.bin`/`.boot`, the 512-byte DOS MZ
header plus image for `.exe`, and a sibling `.binf` when the program has
directives that ask for one; without `-o` the output path is the source path
with `.com`, `.bin` or `.exe`. It also writes `<output>.symbol` (the
emu8086-style plain-text symbol table), `<output>.debug` (24-byte
little-endian records mapping source lines to machine address ranges) and
`<output>.~asm` (the assembled source). `write-boot <floppy-image> <boot-file>` installs
a 512-byte boot sector; `--floppy N:PATH` attaches a 1.44 MiB floppy image
(`FLOPPY_0..3` are auto-loaded from the working directory when present),
`--vdrive DIR` (or `EMU8067_VDRIVE`) backs the `INT 21h` filesystem with a
host directory, `--robot-map FILE` loads/saves the 54-byte robot map
(`robot_map.dat` is used when present), and `--memory-map FILE` applies a
custom `address - file` memory map (with `NO_SYS_INFO`).

The generated opcode tables are checked with
`python3 tools/gen_opcode_table.py --check`; the transcription gates are
`python3 odd/research/verify_opcodes.py` and
`python3 odd/research/test_extraction_contract.py`. The reference gate
`python3 tools/differential.py` compares the Blood binaries with the
recorded Rust-oracle outputs and, when the local gitignored examples and
goldens are present, the 85-example state gate. The committed hardware sample
oracle runs with the test suite; the full 646,000-case oracle
(`odd/research/capture_oracle_full.txt`, generated by
`python3 odd/research/extract_capture_oracle.py --all`) is a separate deep gate.

## Platforms

Blood 0.0.29 ships prebuilt toolchains for Linux x86-64 and macOS 15+ arm64
(Linux arm64 toolchains are also published). CI runs Linux x86-64 on every
push and pull request for both the default `x86-64-v3` target and the portable
`BLOOD_CPU=generic` target; macOS arm64 runs only on main pushes and manual
dispatch (the workflow has no schedule trigger; hosted arm64 runners can sit
queued past GitHub's acquisition timeout, so they are not a pull-request gate). Windows x86-64 is
experimental in Blood and is not a gate or a supported target for this
project (maintainer decision, 2026-12-28). Release builds keep Blood's
checked arithmetic (overflow checks on).

## Status

The project is 100% Blood on `main`; PR #9 merged the Rust-to-Blood rewrite
at `e6fc1ef` (2026-12-30) and the old Rust tree is gone. The workspace keeps
the CLI/TUI/core in the root `emo8067` package and the GUI in `emo8067.gui`
so core gates do not link `pkg/ui`. The core covers the 20-bit
address space, registers, FLAGS, ModR/M decoding, the 8086/8088 instruction
set with exact flag semantics, the BIOS video/keyboard services, devices and
the return-to-BIOS interrupt path, history/rewind, the assembler and
disassembler, the debugger controller and both front ends. The assembler
accepts the build directives (`#make_bin#`, `#make_com#`, `#make_boot#`,
`#make_exe#`, `#mem=…`) and emits `.binf` text; `#make_exe#` produces a
512-byte DOS MZ header followed by the image (`Program.exe_image()`), and
near `JMP`/rewritten conditional jumps encode 16-bit displacements modulo
65536 across the segment. The CLI `build` command emits the selected output
(and `.binf` when asked), and both the CLI and debugger loaders share one
load model that applies `#MEM=` writes before execution. The Blood suite,
the transcription gates and the recorded reference gate are green in CI.

### DOS and mouse services

`INT 21h` implements DOS console I/O (`01h`, `02h`, `05h`, `06h`, `07h`, `08h`,
`09h`, `0Ah`, `0Bh`, `0Ch`), drive/vector/date-time (`0Eh`, `19h`, `25h`, `2Ah`,
`2Ch`, `35h`), termination (`4Ch`; `INT 20h`), and a DOS filesystem
(`39h`, `3Ah`, `3Bh`, `3Ch`, `3Dh`, `3Eh`, `3Fh`, `40h`, `41h`, `42h`, `43h`,
`47h`, `56h`) that stays in memory by default and is backed by a host
directory through `--vdrive DIR` / `EMU8067_VDRIVE` (loaded before the run
and written back after it). `INT 33h` implements the mouse driver (`0000h`–`0004h`). The
ROM entries for `INT 20h`, `INT 21h` and `INT 33h` are installed lazily on
first use, so programs that never call them keep the original reset layout.
DOS console bytes are emitted by `run` under a `--- dos output ---` section;
`INT 21h/4Ch` prints `EXIT  <code>` and maps code 0 to CLI exit 0 and nonzero
to CLI exit 1. The virtual date/time is deterministic (`1980-01-01`,
`00:00:00.00`). The BIOS also installs the reference's full vector table and
BDA equipment/memory words and implements `INT 11h`, `12h`, `13h` (floppy
read/write over optional images), `15h/86h`, `17h` (printer), `19h` and
`1Ah/00h`; DOS adds `48h`, `4Eh/4Fh`, `57h` and DTA support. `#start=<device.exe>#` attaches the
built-in traffic-light, stepper/robot, LED, thermometer, printer, VGA-state
and simple device port models; the robot honours the reference's 9x6 map
(walls, lamps, collisions, examine/switch commands) and loads/saves it
through `--robot-map` (default `robot_map.dat` when present).
`Cpu.raise_hardware_interrupt` delivers host interrupts only when IF is set.

## Licence

This project is released into the public domain under
[The Unlicense](https://unlicense.org/). See [`LICENSE`](LICENSE).

### Note on FASM

If this distribution bundles the FASM assembler binary (`fasm/FASM.EXE`),
FASM is covered by its own license, Copyright (c) 1999-2010 Tomasz
Grysztar. That license permits redistribution in binary form provided the
copyright notice and conditions are reproduced in the documentation, and
forbids relicensing FASM's own code under different terms (explicitly
including the GPL). FASM is redistributed here unmodified and separate
from this project's source; this Unlicense applies only to the emu8067
source code, not to FASM.
