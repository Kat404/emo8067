# P1 — BIOS compatibility pack and devices/IRQ wiring

Objective: close the P1 items of `odd/tasks/feature-audit.md`: the missing
reference BIOS services, the BIOS data defaults/vector entries, virtual
device models/wiring from `#start=`, and a host hardware-interrupt trigger.
Branch: `feat/build-pipeline` (PR #16). Test runner: `blood check`,
`blood lint`, `blood test --all-reaching --release`, `blood build`,
`python3 tools/differential.py`.

## Specs

**S1 — BIOS services.** Add `INT 11h` (return `0040:0010h` equipment word),
`INT 12h` (return `0040:0013h` memory size, 640 KiB), `INT 15h/86h` (clear CF
for an elapsed wait), `INT 1Ah/00h` (deterministic `CX:DX = 0`, leave AL
alone), `INT 19h` (stop execution like the reference), and `INT 13h`
`AH=00h/02h/03h` over optional floppy images (sector count/CHS validation,
512-byte sectors, CF/AH/AL contract). The reference equipment/memory words
are initialised in the BIOS data area, and the new vectors are installed during
reset in `init`, before any interrupt executes, at their reference entry offsets
(`F400:01D0`, `F400:01A0`, `F400:01B0`, `F400:01E0`, `F400:0160`).

**S2 — Virtual devices and IRQ.** `#start=<device.exe>#` is recorded in the
assembled `Program` and attached by the shared loader: `Traffic_Lights.exe`
(port 4), `Stepper_motor.exe` (port 7), `Robot.exe` (ports 9–11),
`LED_Display.exe` (port 199 word), `Thermometer.exe` (ports 125/127),
`Printer.exe` (port 130), `VGA_STATE.exe` (port 986 alternating status), and
`Simple.exe` (ports 110/112). Add a core `Cpu.raise_hardware_interrupt(n)`
that vectors only when `IF` is set (and clears `HALTED` when interrupting a
halt) and expose the printer/LED/thermometer state for tests. Custom memory
map files (`--memory-map FILE`, `NO_SYS_INFO`) load listed files at physical
or logical addresses after the machine's reset state.

**S3 — Tests/docs/gates.** Focused tests cover every new interrupt and device
port, `#start=` attachment through the loader, software/hardware interrupt
gating and CF/status contracts; the differential record/local goldens are
updated only for the intentional reset-memory/default changes; README/HANDOFF
and this task log record the evidence.

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1 | BIOS defaults/entries, extra interrupts, floppy state/INT 13h, tests | inline | done | this commit |
| T2 | S2 | Device models/wiring via `#start=`, host IRQ, custom memory map, tests | inline | done | this commit |
| T3 | S3 | Docs, golden/expected updates, all gates | inline | done | this commit |

## Log

**L1 — maintainer request, 2026-12-30, verbatim:**

> ¿Qué P's nos faltan? Pregúntame cómo proceder, quiero que completes completamente la auditoría sin interrupciones

The maintainer chose P1+P2 and push+PR without merge.

**L2 — P1 evidence, 2026-12-30.** The full reference vector table and BDA
equipment/memory words are installed in `init` (all vectors default to
`F400:0100`, special entries at the reference offsets; `INT 20h` entry
`0150`, `INT 33h` entry `0300`). New handlers implement `INT 11h`, `12h`,
`13h/00/02/03` (optional floppy images), `15h/86h`, `19h` and `1Ah/00h`;
tests cover vectors, BDA, wait/time/reboot and floppy read/write/refusal.
`#start=` is stored in `Program.start`, attached by the shared loader to the
traffic-light/stepper/robot/LED/thermometer/printer/VGA-state/simple models;
`Cpu.raise_hardware_interrupt` obeys IF and wakes HLT; `--memory-map FILE`
loads `address - file` entries and honours `NO_SYS_INFO`. Remaining
deliberate limits: exact reference 5-byte ROM entry bodies are represented by
the native entry byte, and robot map persistence/collision is not modeled.
Gates after the full P1/P2 tree: check/lint 0, tests 616/616, hardware 6/6,
differential 199/0 (85 local goldens), release builds ok.


**L3 — PR #16 review corrections, 2026-12-31.** Added the native `INT 17h`
printer entry at `F400:0400` (ROM entry byte plus service writing AL to port
130 and returning status `90h`), so the reference printer vector is a real
installed handler; `#start=` matching now uses the file stem so directory
text cannot select the wrong device; `INT 19h` still stops only on the reset
vector. Full matrix: check/lint 0, 633/633 tests, hardware 6/6, differential
199/0, release builds ok (`odd/tasks/pr16-review.md`).
