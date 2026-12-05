//! The verifier's own probes for T3 / S5 advisory 3: the runner's exit codes.

use std::path::PathBuf;
use std::process::Command;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("emo8067-cli-vt3-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(args: &[&str]) -> (String, String, i32) {
    let output = Command::new(env!("CARGO_BIN_EXE_emo8067"))
        .args(args)
        .output()
        .expect("the runner runs");
    (
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
        output.status.code().unwrap_or(-1),
    )
}

#[test]
fn vt3_a_budget_spent_waiting_for_a_key_is_3() {
    let dir = scratch("waiting");
    let source = dir.join("program.asm");
    std::fs::write(&source, "org 100h\nmov ah, 0\nint 16h\nhlt\n").unwrap();
    let (out, err, code) = run(&["run", "--max", "5", source.to_str().unwrap()]);
    assert_eq!(code, 3, "waiting for a key: {out}{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn vt3_a_budget_spent_waiting_after_other_work_is_3() {
    let dir = scratch("waiting-later");
    let source = dir.join("program.asm");
    std::fs::write(
        &source,
        "org 100h\nmov cx, 3\nagain: loop again\nmov ah, 0\nint 16h\nhlt\n",
    )
    .unwrap();
    let (out, err, code) = run(&["run", "--max", "50", source.to_str().unwrap()]);
    assert_eq!(code, 3, "waiting after other work: {out}{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn vt3_a_budget_spent_spinning_is_0() {
    let dir = scratch("spinning");
    let source = dir.join("program.asm");
    std::fs::write(&source, "org 100h\nagain:\njmp again\n").unwrap();
    let (out, _err, code) = run(&["run", "--max", "10", source.to_str().unwrap()]);
    assert_eq!(code, 0, "not waiting for a key: {out}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn vt3_a_halted_program_is_0_and_a_failed_run_is_1_and_a_bad_command_line_is_2() {
    let dir = scratch("codes");
    let halted = dir.join("halted.asm");
    std::fs::write(&halted, "org 100h\nmov ax, 1234h\nhlt\n").unwrap();
    let (out, _, code) = run(&["run", halted.to_str().unwrap()]);
    assert_eq!(code, 0, "the program halted: {out}");

    let failed = dir.join("failed.asm");
    std::fs::write(&failed, "org 100h\nmov ax, 1111h\nint 21h\nhlt\n").unwrap();
    let (out, _, code) = run(&["run", failed.to_str().unwrap()]);
    assert_eq!(code, 1, "the run failed: {out}");

    let (_, _, code) = run(&["run", "--no-such-option", halted.to_str().unwrap()]);
    assert_eq!(code, 2, "the command line is wrong");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn vt3_a_budget_spent_at_the_entry_with_a_key_waiting_is_0() {
    // The machine is at the keyboard's entry, but a key is waiting: the
    // guest is not blocked, so the documented `3` does not apply.
    let dir = scratch("entry-with-key");
    let source = dir.join("program.asm");
    std::fs::write(&source, "org 100h\nmov ah, 0\nint 16h\nhlt\n").unwrap();
    let (out, err, code) = run(&[
        "run",
        "--keys",
        "ab",
        "--max",
        "2",
        source.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "a key is waiting: {out}{err}");
    assert!(
        err.contains("2 of the script's keys never reached the guest"),
        "{err}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn vt3_a_guest_that_gets_its_key_halts_and_is_0() {
    let dir = scratch("gets-key");
    let source = dir.join("program.asm");
    std::fs::write(&source, "org 100h\nmov ah, 0\nint 16h\nhlt\n").unwrap();
    let (out, err, code) = run(&["run", "--keys", "a", source.to_str().unwrap()]);
    assert_eq!(code, 0, "the program halted: {out}{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn vt3_the_help_names_the_four_exit_codes() {
    let (out, _, code) = run(&["--help"]);
    assert_eq!(code, 0, "the help ends well: {out}");
    assert!(out.contains("EXIT CODES:"), "{out}");
    assert!(
        out.contains("0  the run ended (halted, or the budget ran out)"),
        "{out}"
    );
    assert!(out.contains("1  the run failed"), "{out}");
    assert!(out.contains("2  the command line is wrong"), "{out}");
    assert!(
        out.contains("3  the step budget ran out while the guest waited for a key"),
        "{out}"
    );
}

#[test]
fn vt3_a_budget_spent_waiting_for_a_second_key_is_3() {
    // A script the guest consumed, and then it asks for a key that never
    // comes: the ring is empty and the machine sits at the entry.
    let dir = scratch("second-key");
    let source = dir.join("program.asm");
    std::fs::write(
        &source,
        "org 100h\nmov ah, 0\nint 16h\nmov ah, 0\nint 16h\nhlt\n",
    )
    .unwrap();
    let (out, err, code) = run(&[
        "run",
        "--keys",
        "a",
        "--max",
        "50",
        source.to_str().unwrap(),
    ]);
    assert_eq!(code, 3, "waiting for a second key: {out}{err}");
    assert!(err.is_empty(), "the script was consumed whole: {err}");
    std::fs::remove_dir_all(&dir).unwrap();
}
