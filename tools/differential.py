#!/usr/bin/env python3
"""Reference gate: the Blood tree against the recorded Rust oracle outputs.

The Rust workspace was the executable oracle until the T16 cutover. Before it
was removed, every observable surface of the checked-in corpus was recorded in
`tests/differential/expected.json` as the exit code and SHA-256 of stdout
and stderr. This script builds the Blood release binaries and compares them
against that record:

  * assembler oracle: assembled bytes, initialisers and `.binf` text;
  * CLI: `run --golden`/`--trace`/`--dump`, `disasm`, keys, exit codes and
    diagnostics (including the usage/error paths);
  * GUI guest screen model: text cells with DAC colours and cursor, or the
    raw 320x200 RGBA framebuffer;
  * TUI headless screenshot: the exact text grid at 80x24 and 120x30.

The local gitignored 85 examples are compared against their recorded golden
states (`re/extracted/app/goldens`) when present; in CI they are absent and
only the corpus runs. The proprietary examples/goldens are never committed.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
CORPUS = pathlib.Path("tests/differential")
CORPUS_INC = "tests/differential/inc"
EXPECTED = ROOT / CORPUS / "expected.json"
EXAMPLES = ROOT / "re" / "extracted" / "app" / "examples"
EXAMPLES_INC = ROOT / "re" / "extracted" / "app" / "inc"
GOLDENS = ROOT / "re" / "extracted" / "app" / "goldens"


def run(cmd: list[str], cwd: pathlib.Path = ROOT) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run(cmd, cwd=cwd, capture_output=True, check=False)


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def waiting_for_input(text: str) -> bool:
    """Mirror Cpu.asking_for_a_key() from the recorded final state."""
    states = list(re.finditer(r"CS:IP\s+([0-9A-Fa-f]{4}):([0-9A-Fa-f]{4})", text))
    for state in reversed(states):
        if state.group(1).upper() != "F400":
            continue
        try:
            ip = int(state.group(2), 16)
        except ValueError:
            continue
        ax_match = re.search(r"^AX\s+([0-9A-Fa-f]{4})", text[state.end():], re.MULTILINE)
        if ax_match is None:
            continue
        ax = int(ax_match.group(1), 16)
        ah = (ax >> 8) & 0xFF
        al = ax & 0xFF
        if ip == 0x01C0:
            return ah == 0
        if ip == 0x0200:
            if ah in (0x01, 0x07, 0x08, 0x0A):
                return True
            if ah == 0x0C and al in (0x01, 0x06, 0x07, 0x08, 0x0A):
                return True
    return False


def expected_exit(golden: bytes) -> int:
    """The exit code the recorded state implies for the CLI runner."""
    text = golden.decode("utf-8", "replace")
    if "STOP  took INT " in text:
        return 1
    if "step budget exhausted" in text and waiting_for_input(text):
        return 3
    return 0


def build(blood: str, temp: pathlib.Path) -> dict[str, str]:
    bins: dict[str, str] = {}
    targets = {
        "cli": ("emo8067.cli.main", "blood-cli"),
        "asm": ("emo8067.cli.oracle.main", "blood-asm-oracle"),
        "screen": ("emo8067.gui.oracle.main", "blood-screen-oracle"),
        "tui": ("emo8067.tui.screenshot.main", "blood-tui-screenshot"),
    }
    for key, (entry, name) in targets.items():
        out = temp / name
        proc = run([blood, "build", entry, "-o", str(out), "--release"])
        if proc.returncode != 0:
            sys.stderr.write(proc.stderr.decode("utf-8", "replace"))
            sys.stderr.write(proc.stdout.decode("utf-8", "replace"))
            raise SystemExit(f"blood build {entry} failed")
        bins[key] = str(out)
    return bins


class Checker:
    def __init__(self) -> None:
        self.total = 0
        self.failures = 0
        self.seen: set[str] = set()

    def check(self, label: str, cmd: list[str], want: dict[str, object]) -> None:
        self.total += 1
        self.seen.add(label)
        result = run(cmd)
        got = {
            "rc": result.returncode,
            "stdout": digest(result.stdout),
            "stderr": digest(result.stderr),
        }
        if got == want:
            return
        self.failures += 1
        print(f"FAIL {label}")
        print(f"  command: {' '.join(cmd)}")
        for field in ("rc", "stdout", "stderr"):
            if got[field] != want[field]:
                print(f"  {field}: got {got[field]} want {want[field]}")
        if result.stdout:
            print("  stdout:", result.stdout[:400].decode("utf-8", "replace"))
        if result.stderr:
            print("  stderr:", result.stderr[:400].decode("utf-8", "replace"))


def cli(exe: str, args: list[str]) -> list[str]:
    return [exe] + args


def asm(exe: str, source: str) -> list[str]:
    return [exe, "asm", source, "--include", CORPUS_INC]


def screen(exe: str, source: str, steps: int) -> list[str]:
    return [exe, source, str(steps)]


def tui(
    exe: str, cols: str, rows: str, out: pathlib.Path, source: str | None
) -> list[str]:
    args = [exe, "--text", cols, rows, str(out)]
    if source is not None:
        args.append(source)
    return args


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--no-examples",
        action="store_true",
        help="skip the local gitignored 85 examples",
    )
    opts = parser.parse_args()

    if not EXPECTED.exists():
        raise SystemExit(f"missing reference record: {EXPECTED}")
    record = json.loads(EXPECTED.read_text())
    cases: dict[str, dict[str, object]] = record["cases"]
    blood = os.environ.get("BLOOD", "blood")
    checker = Checker()

    with tempfile.TemporaryDirectory(prefix="emo8067-diff-") as tmp:
        temp = pathlib.Path(tmp)
        bins = build(blood, temp)
        out = temp / "shot.svg"

        # Usage and diagnostics: they are contracts too.
        for args in [
            ["--help"],
            [],
            ["bogus"],
            ["run"],
            ["disasm"],
            ["run", "--bogus"],
            ["run", "missing.asm"],
            ["disasm", "missing.asm"],
        ]:
            label = "cli " + " ".join(args) if args else "cli (no args)"
            checker.check(label, cli(bins["cli"], args), cases[label])

        arith = "tests/differential/arith.asm"
        keys = "tests/differential/keys.asm"
        extra = [
            ["run", arith, "--max", "nope"],
            ["run", arith, "--dump", "bad"],
            ["run", arith, "--dump", "0000"],
            ["run", arith, "--load", "zz"],
            ["run", arith, "--org", "1:2:3"],
            ["disasm", arith, "--at", "0000:0000"],
            ["disasm", arith, "--at", "0100:0100"],
            ["disasm", arith, "--count", "3"],
            ["run", arith, "--include", CORPUS_INC, "--trace", "--max", "20"],
            [
                "run",
                arith,
                "--include",
                CORPUS_INC,
                "--dump",
                "0000:0100",
                "--max",
                "10",
            ],
            [
                "run",
                keys,
                "--include",
                CORPUS_INC,
                "--keys",
                "y",
                "--golden",
                "--max",
                "100",
            ],
            ["run", keys, "--include", CORPUS_INC, "--keys", "", "--max", "5"],
            [
                "run",
                arith,
                "--ss",
                "2000",
                "--sp",
                "fffe",
                "--ds",
                "2000",
                "--org",
                "1000:0000",
                "--load",
                "0100:0000",
                "--max",
                "10",
            ],
        ]
        for args in extra:
            label = "cli " + " ".join(args)
            checker.check(label, cli(bins["cli"], args), cases[label])

        # The empty TUI grid is a screen too.
        for cols, rows in (("80", "24"), ("120", "30")):
            label = f"tui screenshot (empty) {cols}x{rows}"
            checker.check(label, tui(bins["tui"], cols, rows, out, None), cases[label])

        corpus = sorted((ROOT / CORPUS).glob("*.asm"))
        if not corpus:
            raise SystemExit("no differential corpus sources found")
        for source in corpus:
            name = source.name
            srel = source.relative_to(ROOT).as_posix()
            checker.check(
                f"cli run {name}",
                cli(
                    bins["cli"],
                    ["run", srel, "--include", CORPUS_INC, "--golden", "--max", "5000"],
                ),
                cases[f"cli run {name}"],
            )
            checker.check(
                f"cli disasm {name}",
                cli(bins["cli"], ["disasm", srel, "--include", CORPUS_INC]),
                cases[f"cli disasm {name}"],
            )
            checker.check(
                f"asm oracle {name}",
                asm(bins["asm"], srel),
                cases[f"asm oracle {name}"],
            )
            for steps in (0, 200):
                label = f"gui screen {name} steps={steps}"
                checker.check(label, screen(bins["screen"], srel, steps), cases[label])
            for cols, rows in (("80", "24"), ("120", "30")):
                label = f"tui screenshot {name} {cols}x{rows}"
                checker.check(
                    label, tui(bins["tui"], cols, rows, out, srel), cases[label]
                )

        missing = set(cases) - checker.seen
        if missing:
            checker.failures += 1
            print(
                f"FAIL reference record has {len(missing)} unexercised case(s): {sorted(missing)[:5]}"
            )

        if opts.no_examples or not EXAMPLES.is_dir():
            examples = []
            print("local examples: absent (skipped)")
        else:
            examples = sorted(EXAMPLES.glob("*.asm"))
            if not examples:
                checker.failures += 1
                print(f"FAIL local examples directory has no .asm files: {EXAMPLES}")
        golden_total = 0
        golden_failures = 0
        golden_superseded = 0
        if examples:
            print(f"local examples: {len(examples)}")
            for source in examples:
                golden = GOLDENS / f"{source.stem}.txt"
                if not golden.exists():
                    golden_failures += 1
                    print(f"FAIL golden {source.name}: missing {golden}")
                    continue
                golden_bytes = golden.read_bytes()
                golden_text = golden_bytes.decode("utf-8", "replace")
                if any(
                    marker in golden_text
                    for marker in (
                        "STOP  took INT 0x20",
                        "STOP  took INT 0x21",
                        "STOP  took INT 0x33",
                    )
                ):
                    # These recorded stops were unhandled DOS/mouse interrupts;
                    # the services are implemented now, so the old snapshot is
                    # intentionally superseded (see odd/tasks/dos-mouse.md).
                    golden_superseded += 1
                    continue
                golden_total += 1
                srel = source.relative_to(ROOT).as_posix()
                inc = EXAMPLES_INC.relative_to(ROOT).as_posix()
                result = run([bins["cli"], "run", srel, "--include", inc, "--golden"])
                want_exit = expected_exit(golden_bytes)
                if result.returncode != want_exit:
                    golden_failures += 1
                    print(
                        f"FAIL golden {source.name}: exit {result.returncode}, "
                        f"expected {want_exit}: "
                        f"{result.stderr[:200].decode('utf-8', 'replace')}"
                    )
                    continue
                if result.stdout != golden_bytes:
                    golden_failures += 1
                    print(
                        f"FAIL golden {source.name}: exit {result.returncode}, "
                        f"{len(result.stdout)} vs {len(golden_bytes)} bytes"
                    )
            if golden_total == 0:
                golden_failures += 1
                print("FAIL local examples present but zero goldens were compared")
            print(
                f"local goldens: {golden_total} compared, {golden_superseded} "
                f"superseded by DOS/mouse services, {golden_failures} mismatches"
            )

        total = checker.total + golden_total
        failures = checker.failures + golden_failures
        print(f"differential: {total} comparisons, {failures} mismatches")
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
