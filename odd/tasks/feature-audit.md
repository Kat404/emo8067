# Feature audit — emo8067 against emu8086 4.08

Objective: compare the current Blood emulator/assembler/debugger with the
reference emu8086 4.08 user-facing capabilities, list the real gaps with
evidence, and prioritize follow-up units before implementing any of them.
Branch: `docs/feature-audit`, from `main` at `107678c` (PR #15 merged).
Status: plan only; P0, P1 and P2 are implemented on PR #16
(`feat/build-pipeline`); P3 (IDE shell) is deferred by maintainer choice.

## Sources checked

- Reference local documentation: `re/extracted/app/documentation/`
  (`8086_bios_and_dos_interrupts.html`, `compiler.html`, `debug.html`,
  `emulator.html`, `io.html`, `memory.html`, `custom_memory_map.html`,
  `editor.html`), `re/extracted/app/version.txt`, `re/FINDINGS.md`, and the
  local `re/extracted/app/DEVICES/` sources.
- Current tree: `README.md`, `odd/HANDOFF.md`, `src/core/{bios,dos,mouse,devices,lib}.blood`,
  `src/asm/{directives,program}.blood`, `src/debug/{console,debugger}.blood`,
  `src/cli/main.blood`, `src/tui/app.blood`, `gui/src/app.blood`, and the
  tests/gates.

## Feature matrix

### CPU, BIOS and interrupts

| Reference capability | Current state | Evidence / gap |
|---|---|---|
| Full 8086/8088 instruction set including undocumented opcodes, exact flags | Complete | 646,000-case silicon gate; `src/core/exec.blood` and tests are green |
| 8087 instructions displayed by disassembler, not executed by the 8086 core | Parity | `src/asm/x87.blood`; reference is display-only per `re/FINDINGS.md` |
| `INT 10h` listed functions (`00,01,02,03,05,06,07,08,09,0A,0C,0D,0E,1003,13`) | Complete | `src/core/bios.blood` service dispatch; examples/goldens |
| `INT 16h/00h,01h` keyboard | Complete | `src/core/bios.blood` keyboard service; `--keys` and TUI/GUI guest input |
| `INT 20h`, `INT 21h`, `INT 33h` vectors | Complete (lazy) | `src/core/lib.blood`, `dos.blood`, `mouse.blood` |
| `INT 11h` equipment list | Missing | Reference quick list and `memory.html` |
| `INT 12h` memory size | Missing | Reference quick list and `memory.html` (`0280h`, 640 KiB) |
| `INT 13h/00h,02h,03h` floppy reset/read/write | Missing | Reference docs; virtual floppy drives (`FLOPPY_0..3`) not modeled |
| `INT 15h/86h` BIOS wait | Missing | Reference docs and `timer.asm` example |
| `INT 19h` reboot | Missing | Reference docs and `timer.asm` |
| `INT 1Ah/00h` system time | Missing | Reference docs and `robot.asm` |
| ROM/vector layout and default `F400:0100` stub | Partial | Current `init` installs 10h/16h and lazy 20h/21h/33h; reference table also lists 00h,04h,11h,12h,13h,15h,19h,1Ah,1Eh,17h and the default stub |

### DOS and mouse

| Reference capability | Current state | Evidence / gap |
|---|---|---|
| Documented `INT 21h` list (`01,02,05,06,07,09,0A,0B,0C,0E,19,25,2A,2C,35,39,3A,3B,3C,3D,3E,3F,40,41,42,47,4C,56`) plus `08h` and `43h` | Complete | `src/core/dos.blood` dispatch; DOS/mouse tests |
| `INT 21h/48h` allocate memory | Missing | `re/extracted/app/version.txt` ("More interrupts enabled") |
| `INT 21h/4Eh,4Fh` find first/next | Missing | `version.txt` |
| `INT 21h/57h` get/set file date/time | Missing | `version.txt` |
| Host-backed virtual drive (`vdrive/x`) persistence | CLI host-backed | `--vdrive DIR` / `EMU8067_VDRIVE` load/save `Cpu.dos` through `src/debug/persistence.blood` (`odd/tasks/dos-robot-persistence.md`); GUI/TUI remain in-memory |
| `INT 33h/0000..0003` mouse API | Complete (+`0004`) | `src/core/mouse.blood`; reference documents 0000–0003 |
| Host mouse input wired to `INT 33h` | Not wired | `set_mouse` is called only in mouse tests; CLI `--keys` is keyboard-only; TUI/GUI do not forward pointer events |

### Virtual devices and I/O

| Reference capability | Current state | Evidence / gap |
|---|---|---|
| Custom ports `0..0FFFFh` | Partial | `DeviceBus` + port space exist; CLI `--device-socket` serves a bus |
| `emu8086.io` / `emu8086.hw` file bus | Intentionally replaced | Unix socket protocol in `src/core/transport.blood`; documented FOSS divergence |
| Hardware interrupt request bus (`IF=1`, first 256 bytes of `.hw`) | Missing | No host/device interrupt injection API in core or front ends |
| Traffic lights (port 4), stepper motor (port 7), robot (ports 9–11) | Core models only | `src/core/devices.blood` has models, but CLI/TUI/GUI never attach them; only tests attach manually |
| `#start=device.exe#` auto-launch/routing | Ignored | `src/asm/program.blood` accepts and ignores `#start=`; `odd/tasks/assembler.md` L11 |
| LED display (port 199), thermometer (ports 125/127), printer (port 130), VGA_STATE, simple device | Built-in models | `src/core/devices.blood`; robot 9x6 map persistence/collision added in `odd/tasks/dos-robot-persistence.md` |
| Custom memory map (`custom_memory_map.inf`, `NO_SYS_INFO`) | Missing | Reference `custom_memory_map.html`; CLI loads only one image |

### Assembler, build outputs and sidecars

| Reference capability | Current state | Evidence / gap |
|---|---|---|
| Build directives `#make_bin#`, `#make_com#`, `#make_boot#`, `#make_exe#`, `#mem=`, register initialisers | Parsed and stored | `src/asm/program.blood`; tests in `program_tests.blood` |
| `#make_exe#` MZ header | Image bytes available | `Program.exe_image()` added in PR #15; flat model has 0 relocations and default SS/SP |
| CLI `build` command writing `.bin/.com/.exe/.binf` | Missing | No build command; CLI has only `run` and `disasm` |
| Apply `#MEM=` before execution in CLI and debugger | Missing | `MemoryWrite` parsed/rendered to `.binf`, but both loaders ignore it |
| Auto output type (COM with `ORG 100h`, EXE with stack segment) | Missing | `validate_build` checks only explicitly set `Output`; reference auto-selects |
| `.symbol`, `.debug`, `.list`, `*.~asm` sidecar files | `.symbol`/`.debug`/`*.~asm` complete | `src/asm/sidecar.blood`, CLI `build` (`odd/tasks/sidecars.md`); `.list` remains unemitted |
| `.RADIX` directive | Unsupported | Reference `version.txt`; current `directives.blood` DOTTED list omits RADIX |
| External FASM/MASM integration (`#fasm#`, `#masm#`) | Parsed as no-ops | Reference invokes external assemblers; probably out of scope for FOSS parity |
| Reference assembler byte goldens | Unavailable | Reference is PE32 with no wine/dosbox/dosemu; local `goldens/` are emulator state snapshots |

### Debugger and front ends

| Reference capability | Current state | Evidence / gap |
|---|---|---|
| Debug console `r`, `rf`, `t`, `p`, `d`, `c`, `i/iw`, `o/ow` | Complete | `src/debug/console.blood`; matches `debug.html` command list |
| Registers/flags/memory edit, stack, conditions, breakpoints/watchpoints, step/step-back/step-over/run, console, guest screen takeover | Complete | `src/debug/{debugger,panels}.blood`, `src/tui/`, `gui/src/` |
| Headless runner + disassembler + CLI flags | Complete (beyond reference) | `src/cli/main.blood`; `--golden`, `--trace`, `--dump`, `--device-socket`, `--keys` |
| Source editor, syntax highlighting, editor hotkeys, undo/bookmarks/find-replace | Missing | Reference `editor.html`; project is a runner/debugger, not an IDE |
| File menu, recent files, templates, examples browser, export HTML, base converter, ASCII charmap, variable/symbol viewer, split views | Missing | Reference UI shell; optional if drop-in IDE parity is a goal |
| Virtual floppy menu (`FLOPPY_0..3`, write boot sector, boot from floppy) | Missing | Reference `emulator.html`; depends on `INT 13h`/floppy image model |
| External `debug.exe`/F12, Windows-only options (`emu8086.ini`) | Not applicable | Intentional cross-platform FOSS divergence |

## Prioritized follow-up plan

1. **P0 — Build and load pipeline (next unit).** Add a `build` command
   (`run`/`disasm` stay), apply `#MEM=` in CLI and debugger loaders, unify the
   two load models, auto-select COM/EXE/BIN/BOOT where the reference does, and
   write `.bin/.com/.exe/.binf`; emit `.symbol`/`.debug`/`.list` sidecars when
   the format is settled. This turns already-parsed assembler features into
   usable output and closes the `#MEM=`/EXE/`.binf` open items.
2. **P1 — BIOS compatibility pack.** Install the full reference vector layout
   and default stub at `F400:0100`; implement `INT 11h`, `INT 12h`,
   `INT 15h/86h`, `INT 19h`, `INT 1Ah/00h`; add focused tests and make
   `timer.asm`/`robot.asm` progress past their missing calls.
3. **P1 — Virtual devices and hardware interrupts.** Wire the existing
   traffic-light/stepper/robot models into CLI/TUI/GUI, honor `#start=` for
   the port map, add the small LED (199), thermometer (125/127), printer (130)
   and simple/VGA_STATE behaviors, add a host IRQ trigger API for the
   hardware-interrupt bus, and decide the FOSS file/socket replacement
   contract. Then add robot map persistence.
4. **P2 — DOS extras and virtual drives.** Add `INT 21h/48h`, `4Eh`/`4Fh`,
   `57h`; implement virtual floppy images (`FLOPPY_0..3`), `INT 13h`
   reset/read/write and boot-sector write/boot flows; decide whether DOS VFS
   stays in-memory or persists to a host directory.
5. **P2 — Assembler polish.** Add `.RADIX`, `#fasm#`/`#masm#` behavior
   (explicit external-tool contract or refusal), optional byte-golden gate if
   a reference runner becomes available; keep MZ header flat-model limits
   documented.
6. **P3 — IDE shell (optional, only if drop-in parity is desired).** Source
   editor/syntax highlighting, templates/examples browser, symbol/variable
   viewer, export HTML, base converter/ASCII charmap, split views. These are
   outside the emulator/debugger core and can stay deferred.

## Deliberate divergences to preserve unless the maintainer says otherwise

- Unix socket device transport instead of `emu8086.io`/`.hw` files.
- In-memory DOS filesystem until host persistency is decided.
- Deterministic DOS date/time (`1980-01-01`, `00:00:00.00`) and deterministic
  tests.
- Linux x86-64 as the gated platform, macOS arm64 on main pushes; Windows
  experimental/not gated.
- External FASM/MASM not bundled; x87 remains display-only as in the
  reference core.
