# DOS vdrive and robot map persistence

Objective: close the P2 persistence gaps of the feature audit — host-backed
DOS `INT 21h` filesystem and the reference robot 9x6 map (walls, lamps,
collisions, load/save). Branch: `feat/dos-robot-persistence` from `main`
`d741cc4`. Test runner: `blood check`, `blood lint`,
`blood test --all-reaching --release src`,
`blood test --all-reaching --release gui/src`, `blood build`,
`python3 tools/differential.py`.

## Specs

**S1 — Host-backed vdrive.** `src/debug/persistence.blood` loads a host
directory tree into `Cpu.dos` before a CLI run and writes it back after:
`--vdrive DIR` or `EMU8067_VDRIVE` selects the root; without either the DOS
filesystem stays in-memory. Loading mirrors host directories and files into
lowercase DOS paths; saving creates directories, writes alive files, and
removes host files whose DOS entry was deleted. Nested paths and missing
roots are handled; an absent root loads as empty and an empty DOS state writes
nothing.

**S2 — Robot map.** `Robot` carries an optional 54-byte 9x6 map matching the
reference `robot_map.dat` layout (`ID_ROBOT_0..270` = 1..4, wall = 7,
lamp on = 10, lamp off = 11). With a map loaded, commands 1-6 enforce
bounds/walls on move (error bit), examine returns wall/on-lamp/off-lamp/
nothing, lamp-on/off mutate the front cell, and turn/move keep the robot's
cell id current. `Robot.load_map`, `Robot.use_default_map` (reference default
layout: robot at 3,3 facing up, walls and off lamps) and `Robot.map_bytes`
expose the state. The CLI loads `--robot-map FILE` (default `robot_map.dat`
when present) only when the robot device is attached, falls back to the
default map for an explicitly named missing file, and saves the map after the
run. Without a map the existing open-grid behavior is unchanged.

**S3 — Tests, docs and gates.** Core tests cover map walls/lamps/collisions
and the default map; persistence tests cover vdrive load/save/delete and
robot map load/save/refusal; CLI tests cover `--vdrive` and `--robot-map`
(including a fresh default map file). README/feature-audit/HANDOFF and the
`--help` differential hashes record the new options. All Blood check/lint,
suites, differential/golden gates and release builds stay green.

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1 | `src/debug/persistence.blood` vdrive load/save + CLI `--vdrive`/env | inline | done | this commit |
| T2 | S2 | Core Robot map + CLI `--robot-map` load/save/default | inline | done | this commit |
| T3 | S3 | Tests, README/HANDOFF/feature-audit, differential help refresh | inline | done | this commit |

## Log

**L1 — maintainer choice, 2026-12-31 (question tool):**

> Persistencia DOS/robot (Recommended)

**L2 — implementation evidence, 2026-12-31.** Added the persistence module,
robot map model/default layout and CLI flags; updated the three CLI help
differential hashes for the new options. Default vdrive stays in-memory so
the recorded example goldens remain deterministic. Gates: check/lint 0,
root 601/601, GUI 59/59, differential 199/0, local goldens 85/85, release
builds CLI/TUI/asm-oracle/GUI ok.

**L3 — assessment, 2026-12-31.** `gentle-ai review assess --base-ref
d741cc4 --committed-only` on this commit: risk `medium`, `review_due` false
(`under_budget`), left unreviewed.
