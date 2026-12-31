# Mouse driver and DOS services

Objective: implement the `INT 21h` console/vector/date/file services and the `INT 33h` mouse driver used by the shipped examples, with a documented output and exit-code contract and CLI/core tests. Branch: `feat/dos-mouse`, stacked on `feat/blood-0.0.27` (PR #11). Test runner: `blood check`, `blood lint`, `blood test --all-reaching --release`, `blood build`, `python3 tools/differential.py`.

## Specs

**S1 — DOS console and process services (`INT 21h`).** Implement `01h` read char with echo, `02h` write char, `05h` printer char, `06h` direct console I/O, `07h`/`08h` read char without echo, `09h` write `$`-terminated string, `0Ah` buffered line input, `0Bh` input status, `0Ch` flush-and-read, `0Eh`/`19h` default drive, `25h`/`35h` set/get interrupt vector, deterministic `2Ah`/`2Ch` date/time (1980-01-01 Tuesday, 00:00:00.00), and `4Ch` terminate with AL as exit code. `INT 20h` terminates with code zero. Blocking input waits at the DOS ROM entry one step at a time, like the keyboard BIOS service, and is recognized by `asking_for_a_key` for exit code 3.

**S2 — DOS virtual filesystem (`INT 21h`).** Implement an in-memory virtual filesystem with `39h` make directory, `3Ah` remove directory, `3Bh` change directory, `3Ch` create/truncate, `3Dh` open, `3Eh` close, `3Fh` read, `40h` write, `41h` delete, `42h` seek, `43h` get/set attributes, `47h` get current directory, and `56h` rename/move. Paths are normalized case-insensitively with `\` as `/`, drive letters stripped and relative paths resolved under the current directory; errors return CF set and a DOS error code in AX.

**S3 — Mouse driver (`INT 33h`).** Implement functions `0000h` reset/report (AX = `FFFFh`, BX = 2 buttons), `0001h` show, `0002h` hide, `0003h` status (BX buttons, CX x, DX y) and `0004h` set position; expose `Cpu.set_mouse` and `Cpu.mouse` for host/tests.

**S4 — Lazy ROM entries and output contract.** `INT 20h`, `INT 21h` and `INT 33h` vectors are installed on first use at `F400:0220`, `F400:0200` and `F400:0240`, so programs that do not call them keep the reset memory layout. `Cpu.dos.output` holds the DOS console bytes; CLI `run` prints a `--- dos output ---` section before the stop state when non-empty, prints `EXIT  <code>` for a DOS termination, and returns 0 for a zero DOS exit code and 1 for a nonzero one (existing 0/1/2/3 meanings stay).

**S5 — Tests and gates.** Core tests cover every implemented function, the mouse services and lazy vector/termination behavior; CLI tests cover DOS output + exit code, nonzero exit, file round trip, `INT 21h/01h` waiting with `--keys`, and mouse initialization. Existing gates stay green; local golden snapshots whose recorded stop is an unhandled `INT 0x20/0x21/0x33` are reported as intentionally superseded by `tools/differential.py`.

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1, S2, S3, S4 | Add `dos.blood`/`mouse.blood`, Cpu state, lazy vectors, exec/CLI integration | inline | done | this commit |
| T2 | S5 | Add core DOS/mouse tests and CLI output/exit/file/input/mouse tests; update affected existing tests | inline | done | this commit |
| T3 | S4, S5 | Update differential golden handling, README/HANDOFF and docs; verify all gates | inline | done | this commit |

## Log

**L1 — maintainer selection, 2026-12-30, verbatim:**

> Mouse y servicios DOS

(Selected from the block question after PR #10/#11; implementation follows the 0.0.27 upgrade work.)
