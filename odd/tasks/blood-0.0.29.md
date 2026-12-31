# Upgrade the workspace to Blood 0.0.29

Objective: move the pinned Blood toolchain from 0.0.28 to 0.0.29, refresh the
workspace lock and CI action pin, apply the 0.0.29 migration and capability
changes, and record the evidence. Branch: `feat/ide-shell` (rebased on merged
PR #16 at `main` `440e05b`). Test runner: `blood check`, `blood lint`,
`blood test --all-reaching --release`, `blood build`,
`python3 tools/differential.py`.

## Specs

**S1 — Toolchain and lock.** `workspace.blood` pins `toolchain: "0.0.29"`;
`blood pkg update` refreshes all 15 locked dependencies to v0.0.29 commit
`e81cbcb1b714fe58b5f7105029795fb684385674`, and CI pins the setup-blood
action and version label to the same v0.0.29 release.

**S2 — Migration audit.** Read `~/.blood/toolchains/v0.0.29/share/migrations/
UPGRADE.md`, `api-diff.txt`, `guide/upgrading.md` and `skill/SKILL.md`. Run
`blood rewrite --to 0.0.29 --from 0.0.29` preview/apply: only `workspace.blood`
changes and the five `std.os.from_raw` notes are resolved by owning
`std.os.Fd` handles in the device server instead of raw descriptor integers.

**S3 — Gates and docs.** `blood check --frozen` (workspace, `src`, `gui/src`),
`blood lint` (0 findings), `blood test --all-reaching --release` (642 passed),
the hardware gate (6/6), differential (199 comparisons, 0 mismatches) and
release builds of CLI/TUI/GUI/asm-oracle stay green; README,
`.coderabbit.yaml`, `odd/tooling.md`, `odd/HANDOFF.md` and both workflows
state 0.0.29 and the v0.0.29 action pin.

## Tasks

| ID | Spec | Scope | Route | Status | Commit |
|---|---|---|---|---|---|
| T1 | S1 | Bump `workspace.blood`, refresh `package.lock`, update CI pins/versions | inline | done | this commit |
| T2 | S2 | Run rewrite and fix the `std.os.from_raw` transport notes with owned `std.os.Fd` | inline | done | this commit |
| T3 | S3 | Run all gates, update live docs and record evidence | inline | done | this commit |

## Log

**L1 — maintainer request, 2026-12-31, verbatim:**

> Nueva actualización de Blood a 0.0.29 con muchísimos cambios, verifica en
> ~/.blood/ todos los docs necesario para upgradear, ya actualicé a 0.0.29
> (latest) así que no hace falta que lo hagas:
> [blood update + pkg update + rewrite preview output showing workspace.blood
> 0.0.28 -> 0.0.29 and 5 std.os.from_raw notes in src/core/transport.blood]

**L2 — upgrade evidence, 2026-12-31.** Active toolchain: `blood 0.0.29
(#60aab0c7, store vintage #0a10e4f8)`. `BLOOD_TOOLCHAIN=local blood pkg update`
refreshed `package.lock` from v0.0.28 commit
`c3b7430d145ebedb7248e0b92a86780d14c8c211` to v0.0.29 commit
`e81cbcb1b714fe58b5f7105029795fb684385674`; `blood pkg fetch` verifies all 15
dependencies. `blood rewrite --to 0.0.29 --from 0.0.28 --apply` bumped
`workspace.blood` and reported only five `std.os.from_raw` notes in
`src/core/transport.blood`; the device server now stores owned `std.os.Fd`
handles (listener and clients), uses `std.sys.Unix.accept`/`std.sys.Net`
directly and closes them explicitly, so no `std.os.Libc` capability is
needed; the re-run reports **0 files would change** and `blood lint --fix
--dry-run` reports 0 findings. The 0.0.29 upgrade notes for `ui`/`tui`
(`View.editor` signatures, `Theme.from`, etc.) do not touch this tree;
`std.sys.MemFs` virtual-fd behavior is compatible with the existing Fs-only
tests. Gates: workspace/root/GUI check ok; workspace/root/GUI lint 0;
`blood test --all-reaching --release` 642/642; hardware gate 6/6 (2,689
sample + 646,000 full); differential 199 comparisons / 0 mismatches; release
builds of CLI/TUI/GUI/asm-oracle ok and CLI `--help` smoke ok. CI action pins
and version labels now name v0.0.29 (`e81cbcb1b714fe58b5f7105029795fb684385674`).
