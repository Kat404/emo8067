#!/usr/bin/env python3
"""Differential gate: the Blood tree against the Rust oracle, byte for byte.

The Rust workspace stays the executable oracle until the cutover. This script
builds both trees' release binaries and compares every surface where they can
be observed without a display:

  * assembler oracle: assembled bytes, initialisers and `.binf` text;
  * CLI: `run --golden`/`--trace`/`--dump`, `disasm`, keys, exit codes and
    diagnostics (including the usage/error paths);
  * GUI guest screen model: text cells with DAC colours and cursor, or the
    raw 320x200 RGBA framebuffer;
  * TUI headless screenshot: the exact text grid at 80x24 and 120x30.

The checked-in corpus lives in `blood/tests/differential/`. When the local
golden examples (`re/extracted/app/examples`, gitignored) are present they
are exercised too; in CI they are absent and only the corpus runs.
"""

from __future__ import annotations

import argparse
import difflib
import os
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
BLOOD_DIR = ROOT / "blood"
CORPUS = BLOOD_DIR / "tests" / "differential"
CORPUS_INC = CORPUS / "inc"
EXAMPLES = ROOT / "re" / "extracted" / "app" / "examples"
EXAMPLES_INC = ROOT / "re" / "extracted" / "app" / "inc"
GOLDENS = ROOT / "re" / "extracted" / "app" / "goldens"


def run(cmd: list[str], cwd: pathlib.Path | None = None) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run(
        cmd,
        cwd=cwd,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=False,
    )


def build(blood: str, temp: pathlib.Path) -> dict[str, pathlib.Path]:
    bins: dict[str, pathlib.Path] = {}
    targets = {
        "cli": ("emo8067.cli.main", "blood-cli"),
        "asm": ("emo8067.cli.oracle.main", "blood-asm-oracle"),
        "screen": ("emo8067.gui.oracle.main", "blood-screen-oracle"),
        "tui": ("emo8067.tui.screenshot.main", "blood-tui-screenshot"),
    }
    for key, (entry, name) in targets.items():
        out = temp / name
        proc = run([blood, "build", entry, "-o", str(out), "--release"], cwd=BLOOD_DIR)
        if proc.returncode != 0:
            sys.stderr.write(proc.stderr.decode("utf-8", "replace"))
            sys.stderr.write(proc.stdout.decode("utf-8", "replace"))
            raise SystemExit(f"blood build {entry} failed")
        bins[key] = out

    cargo = os.environ.get("CARGO", "cargo")
    commands = [
        [cargo, "build", "--release", "-p", "emo8067-cli"],
        [cargo, "build", "--release", "-p", "emo8067-cli", "--example", "oracle"],
        [cargo, "build", "--release", "-p", "emo8067-gui", "--example", "screen_oracle"],
        [cargo, "build", "--release", "-p", "emo8067-tui", "--example", "screenshot"],
    ]
    for cmd in commands:
        proc = run(cmd, cwd=ROOT)
        if proc.returncode != 0:
            sys.stderr.write(proc.stderr.decode("utf-8", "replace"))
            raise SystemExit(f"{' '.join(cmd)} failed")
    bins["rust-cli"] = ROOT / "target" / "release" / "emo8067"
    bins["rust-asm"] = ROOT / "target" / "release" / "examples" / "oracle"
    bins["rust-screen"] = ROOT / "target" / "release" / "examples" / "screen_oracle"
    bins["rust-tui"] = ROOT / "target" / "release" / "examples" / "screenshot"
    return bins


class Checker:
    def __init__(self) -> None:
        self.total = 0
        self.failures = 0

    def compare(self, label: str, rust: list[str], blood: list[str]) -> None:
        self.total += 1
        r = run(rust)
        b = run(blood)
        if (r.returncode, r.stdout, r.stderr) == (b.returncode, b.stdout, b.stderr):
            return
        self.failures += 1
        print(f"FAIL {label}")
        print(f"  rust:  {' '.join(rust[1:])} -> exit {r.returncode}")
        print(f"  blood: {' '.join(blood[1:])} -> exit {b.returncode}")
        if r.stdout != b.stdout:
            rtext = r.stdout.decode("utf-8", "replace").splitlines()
            btext = b.stdout.decode("utf-8", "replace").splitlines()
            diff = list(difflib.unified_diff(rtext, btext, "rust", "blood", lineterm="", n=1))
            for line in diff[:24]:
                print("   ", line)
            if not diff:
                print(f"    stdout differs ({len(r.stdout)} vs {len(b.stdout)} bytes)")
        if r.stderr != b.stderr:
            print("    rust stderr:", r.stderr[:400].decode("utf-8", "replace"))
            print("    blood stderr:", b.stderr[:400].decode("utf-8", "replace"))


def asm_args(bins: dict[str, pathlib.Path], side: str, source: pathlib.Path, includes: pathlib.Path) -> list[str]:
    return [
        str(bins["rust-asm" if side == "rust" else "asm"]),
        "asm",
        str(source),
        "--include",
        str(includes),
    ]


def screen_args(bins: dict[str, pathlib.Path], side: str, source: pathlib.Path, steps: int) -> list[str]:
    exe = bins["rust-screen" if side == "rust" else "screen"]
    return [str(exe), str(source), str(steps)]


def tui_args(
    bins: dict[str, pathlib.Path],
    side: str,
    cols: str,
    rows: str,
    out: pathlib.Path,
    source: pathlib.Path | None,
) -> list[str]:
    exe = bins["rust-tui" if side == "rust" else "tui"]
    args = [str(exe), "--text", cols, rows, str(out)]
    if source is not None:
        args.append(str(source))
    return args


def cli_args(bins: dict[str, pathlib.Path], side: str, args: list[str]) -> list[str]:
    exe = bins["rust-cli" if side == "rust" else "cli"]
    return [str(exe)] + args


def check_source(
    checker: Checker,
    bins: dict[str, pathlib.Path],
    temp: pathlib.Path,
    source: pathlib.Path,
    includes: pathlib.Path,
    *,
    run_command: bool,
    tui_sizes: list[tuple[str, str]],
) -> None:
    name = source.name
    if run_command:
        args = ["run", str(source), "--include", str(includes), "--golden", "--max", "5000"]
        checker.compare(f"cli run {name}", cli_args(bins, "rust", args), cli_args(bins, "blood", args))
    args = ["disasm", str(source), "--include", str(includes)]
    checker.compare(f"cli disasm {name}", cli_args(bins, "rust", args), cli_args(bins, "blood", args))
    checker.compare(
        f"asm oracle {name}",
        asm_args(bins, "rust", source, includes),
        asm_args(bins, "blood", source, includes),
    )
    for steps in (0, 200):
        checker.compare(
            f"gui screen {name} steps={steps}",
            screen_args(bins, "rust", source, steps),
            screen_args(bins, "blood", source, steps),
        )
    for cols, rows in tui_sizes:
        checker.compare(
            f"tui screenshot {name} {cols}x{rows}",
            tui_args(bins, "rust", cols, rows, temp / "rust.svg", source),
            tui_args(bins, "blood", cols, rows, temp / "blood.svg", source),
        )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--no-examples", action="store_true", help="skip the local gitignored 85 examples")
    parser.add_argument("--keep-binaries", action="store_true", help="print the temporary binary directory")
    opts = parser.parse_args()

    blood = os.environ.get("BLOOD", "blood")
    checker = Checker()
    with tempfile.TemporaryDirectory(prefix="emo8067-diff-") as tmp:
        temp = pathlib.Path(tmp)
        bins = build(blood, temp)
        if opts.keep_binaries:
            print(f"binaries: {temp}")

        # Usage and diagnostics: they are contracts too.
        simple_cases = [
            ["--help"],
            [],
            ["bogus"],
            ["run"],
            ["disasm"],
            ["run", "--bogus"],
            ["run", "missing.asm"],
            ["disasm", "missing.asm"],
        ]
        for args in simple_cases:
            checker.compare(
                f"cli {' '.join(args) or '(no args)'}",
                cli_args(bins, "rust", args),
                cli_args(bins, "blood", args),
            )

        arith = CORPUS / "arith.asm"
        keys = CORPUS / "keys.asm"
        extra_cases = [
            ["run", str(arith), "--max", "nope"],
            ["run", str(arith), "--dump", "bad"],
            ["run", str(arith), "--dump", "0000"],
            ["run", str(arith), "--load", "zz"],
            ["run", str(arith), "--org", "1:2:3"],
            ["disasm", str(arith), "--at", "0000:0000"],
            ["disasm", str(arith), "--at", "0100:0100"],
            ["disasm", str(arith), "--count", "3"],
            ["run", str(arith), "--include", str(CORPUS_INC), "--trace", "--max", "20"],
            ["run", str(arith), "--include", str(CORPUS_INC), "--dump", "0000:0100", "--max", "10"],
            ["run", str(keys), "--include", str(CORPUS_INC), "--keys", "y", "--golden", "--max", "100"],
            ["run", str(keys), "--include", str(CORPUS_INC), "--keys", "", "--max", "5"],
            [
                "run",
                str(arith),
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
        for args in extra_cases:
            checker.compare(
                f"cli {' '.join(args)}",
                cli_args(bins, "rust", args),
                cli_args(bins, "blood", args),
            )

        # The empty TUI grid is a screen too.
        for cols, rows in (("80", "24"), ("120", "30")):
            checker.compare(
                f"tui screenshot (empty) {cols}x{rows}",
                tui_args(bins, "rust", cols, rows, temp / "rust.svg", None),
                tui_args(bins, "blood", cols, rows, temp / "blood.svg", None),
            )

        corpus = sorted(CORPUS.glob("*.asm"))
        if not corpus:
            raise SystemExit("no differential corpus sources found")
        for source in corpus:
            check_source(
                checker,
                bins,
                temp,
                source,
                CORPUS_INC,
                run_command=True,
                tui_sizes=[("80", "24"), ("120", "30")],
            )

        examples = [] if opts.no_examples or not EXAMPLES.is_dir() else sorted(EXAMPLES.glob("*.asm"))
        if examples:
            print(f"local examples: {len(examples)}")
            for source in examples:
                check_source(
                    checker,
                    bins,
                    temp,
                    source,
                    EXAMPLES_INC,
                    run_command=True,
                    tui_sizes=[("80", "24")],
                )
                golden = GOLDENS / f"{source.stem}.txt"
                if golden.exists():
                    checker.total += 1
                    blood_run = run(cli_args(bins, "blood", ["run", str(source), "--include", str(EXAMPLES_INC), "--golden"]))
                    expected = golden.read_bytes()
                    if blood_run.stdout != expected:
                        checker.failures += 1
                        print(
                            f"FAIL golden {source.name}: exit {blood_run.returncode}, "
                            f"{len(blood_run.stdout)} vs {len(expected)} bytes"
                        )
        else:
            print("local examples: absent (skipped)")

        print(f"differential: {checker.total} comparisons, {checker.failures} mismatches")
        if opts.keep_binaries:
            return 1 if checker.failures else 0
    return 1 if checker.failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
