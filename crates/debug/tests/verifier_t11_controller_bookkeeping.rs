//! S11 — the controller's bookkeeping survives rewinds and loads.
//!
//! A load resets the controller's run state after it succeeds and leaves
//! the old machine intact when it fails; execution marks track every visit
//! and a rewind removes only the last occurrence; a faulted step is not a
//! counted step; and a condition prompt is bound to the breakpoint it was
//! opened on.

use emo8067_asm::program::{Program, assemble_program};
use emo8067_core::regs::Seg;
use emo8067_debug::breakpoints::{Access, ConditionError};
use emo8067_debug::debugger::Debugger;

/// A debugger with raw bytes loaded at `0000:0000`.
fn debugger_with(code: &[u8]) -> Debugger {
    let mut debugger = Debugger::new();
    debugger
        .cpu
        .mem
        .load_at(0, code)
        .expect("the code loads at zero");
    debugger.cpu.regs.set_segment(Seg::Cs, 0x0000);
    debugger.cpu.regs.set_segment(Seg::Es, 0x0000);
    debugger.cpu.regs.set_segment(Seg::Ds, 0x0000);
    debugger.cpu.regs.set_segment(Seg::Ss, 0x0000);
    debugger.cpu.regs.ip = 0x0000;
    debugger
}

#[test]
fn a_successful_load_resets_the_execution_state_and_status() {
    let mut debugger = Debugger::new();
    let first = assemble_program("org 100h\nhlt\n").expect("the first program assembles");
    debugger.load(first).expect("the first program loads");
    debugger.step();
    assert!(debugger.finished, "the halt finished the first program");
    assert_eq!(debugger.steps, 1);
    debugger.status = Some("an old stop".to_string());

    let second = assemble_program("org 100h\nnop\nhlt\n").expect("the second program assembles");
    debugger.load(second).expect("the second program loads");

    assert!(!debugger.finished, "the new program has not halted");
    assert_eq!(debugger.steps, 0, "no instruction of the new program ran");
    assert!(debugger.executed.is_empty(), "no old address is marked");
    assert!(debugger.last_ran.is_none(), "nothing ran last");
    assert!(debugger.status.is_none(), "the old status is gone");

    let before = debugger.cpu.regs.ip;
    debugger.step();
    assert_eq!(
        debugger.steps, 1,
        "the new program's first instruction runs"
    );
    assert_ne!(debugger.cpu.regs.ip, before, "and the machine moves");
}

#[test]
fn a_failed_load_leaves_the_old_machine_and_state_intact() {
    let mut debugger = Debugger::new();
    let program = assemble_program("org 100h\nnop\nhlt\n").expect("the program assembles");
    debugger.load(program.clone()).expect("the program loads");
    debugger.step();
    debugger.status = Some("the old status".to_string());

    let too_big = Program {
        origin: 0xFFF0,
        bytes: vec![0x90; 0x100000],
        ..Program::default()
    };
    assert!(debugger.load(too_big).is_err(), "the image does not fit");

    assert_eq!(debugger.program, Some(program), "the old program stays");
    assert_eq!(debugger.steps, 1, "the old step stays counted");
    assert_eq!(debugger.executed, vec![0x0100], "the old mark stays");
    assert_eq!(debugger.last_ran, Some(0x0100));
    assert_eq!(debugger.status.as_deref(), Some("the old status"));
    assert_eq!(debugger.cpu.regs.ip, 0x0101, "the old machine stays");
    assert!(!debugger.finished);
}

#[test]
fn execution_marks_track_every_visit_and_a_rewind_removes_only_the_last() {
    let mut debugger = debugger_with(&[0x90, 0x90]);
    debugger.step();
    debugger.step();
    assert_eq!(
        debugger.executed,
        vec![0x0000, 0x0001],
        "both instructions are marked"
    );
    debugger.step_back();
    assert_eq!(
        debugger.executed,
        vec![0x0000],
        "the rewind removes the second instruction's mark"
    );
    debugger.step_back();
    assert!(
        debugger.executed.is_empty(),
        "and the rewind before it removes the first"
    );
}

#[test]
fn a_loop_visit_rewinds_only_its_own_mark() {
    // EB FE  jmp short -2: the same address is visited twice.
    let mut debugger = debugger_with(&[0xEB, 0xFE]);
    debugger.step();
    debugger.step();
    assert_eq!(debugger.executed, vec![0x0000, 0x0000]);
    debugger.step_back();
    assert_eq!(
        debugger.executed,
        vec![0x0000],
        "the earlier visit still justifies the mark"
    );
    debugger.step_back();
    assert!(debugger.executed.is_empty());
}

#[test]
fn a_refused_rewind_leaves_the_marks_and_steps_unchanged() {
    let mut debugger = Debugger::new();
    debugger.executed = vec![0x1234];
    debugger.steps = 2;

    debugger.step_back();

    assert_eq!(debugger.executed, vec![0x1234], "the marks stay");
    assert_eq!(debugger.steps, 2, "the count stays");
    assert_eq!(
        debugger.status.as_deref(),
        Some("There are no recorded back steps ....")
    );
}

#[test]
fn rewinding_a_faulted_step_leaves_the_counted_steps_and_marks_alone() {
    // 90        nop
    // C4 C0     les ax, ax — an encoding the 8086 does not have
    let mut debugger = debugger_with(&[0x90, 0xC4, 0xC0]);
    debugger.step();
    assert_eq!(debugger.steps, 1);
    assert_eq!(debugger.executed, vec![0x0000]);

    debugger.step();
    assert!(debugger.finished, "the bad encoding stopped the machine");
    assert_eq!(debugger.steps, 1, "the faulted step is not counted");
    assert_eq!(debugger.executed, vec![0x0000], "nor marked");

    debugger.step_back();
    assert_eq!(
        debugger.steps, 1,
        "the rewind of the faulted step does not decrement the counted step"
    );
    assert_eq!(debugger.executed, vec![0x0000], "the nop stays marked");
    assert_eq!(
        debugger.cpu.regs.ip, 0x0001,
        "the machine is back at the fault"
    );
    assert!(!debugger.finished, "and the debugger follows the machine");
}

#[test]
fn a_condition_prompt_edits_the_selected_breakpoint_and_not_the_first() {
    let mut debugger = Debugger::new();
    debugger
        .breakpoints
        .add(0x1000, 0x0100, Some("AX"))
        .expect("the first breakpoint is added");
    debugger
        .breakpoints
        .add(0x1000, 0x0100, Some("BX"))
        .expect("the second breakpoint is added");

    let edit = debugger
        .condition_edit_at(1)
        .expect("the second breakpoint is editable");
    debugger.ui.edit = Some(edit);
    debugger
        .ui
        .edit
        .as_mut()
        .expect("the prompt is open")
        .text_mut()
        .push_str("CX");
    debugger.commit_edit();

    let listing = debugger.breakpoints.listing();
    assert_eq!(listing[0].condition.as_deref(), Some("AX"));
    assert_eq!(
        listing[1].condition.as_deref(),
        Some("CX"),
        "the selected breakpoint got the condition"
    );
}

#[test]
fn a_watchpoint_has_no_condition_prompt() {
    let mut debugger = Debugger::new();
    debugger.breakpoints.watch(0x1000, 0x0200, Access::Write);

    let error = debugger.condition_edit_at(0).unwrap_err();
    assert_eq!(error, ConditionError::NoBreakpoint);
}

#[test]
fn a_removed_breakpoint_rejects_the_condition_commit() {
    let mut debugger = Debugger::new();
    debugger
        .breakpoints
        .add(0x1000, 0x0100, Some("AX"))
        .expect("the first breakpoint is added");
    debugger
        .breakpoints
        .add(0x1000, 0x0110, Some("BX"))
        .expect("the second breakpoint is added");
    let edit = debugger
        .condition_edit_at(1)
        .expect("the second breakpoint is editable");
    debugger.ui.edit = Some(edit);
    debugger
        .breakpoints
        .remove(0x1000, 0x0110)
        .expect("the selected breakpoint is removed");

    debugger
        .ui
        .edit
        .as_mut()
        .expect("the prompt is open")
        .text_mut()
        .push_str("CX");
    debugger.commit_edit();

    assert!(debugger.ui.edit.is_some(), "the prompt stays open");
    assert_eq!(
        debugger.breakpoints.listing()[0].condition.as_deref(),
        Some("AX"),
        "nothing else is edited"
    );
    assert_eq!(
        debugger.status.as_deref(),
        Some("no breakpoint there"),
        "the model's refusal names the missing breakpoint"
    );
}

#[test]
fn a_replaced_breakpoint_rejects_the_condition_commit() {
    let mut debugger = Debugger::new();
    debugger
        .breakpoints
        .add(0x1000, 0x0100, None)
        .expect("the breakpoint is added");
    let edit = debugger
        .condition_edit_at(0)
        .expect("the breakpoint is editable");
    debugger.ui.edit = Some(edit);
    debugger
        .breakpoints
        .remove(0x1000, 0x0100)
        .expect("the breakpoint is removed");
    debugger
        .breakpoints
        .add(0x1000, 0x0100, None)
        .expect("a new breakpoint at the same address is added");

    debugger
        .ui
        .edit
        .as_mut()
        .expect("the prompt is open")
        .text_mut()
        .push_str("CX");
    debugger.commit_edit();

    assert!(debugger.ui.edit.is_some(), "the prompt stays open");
    assert_eq!(
        debugger.breakpoints.listing()[0].condition,
        None,
        "the replacement breakpoint is not edited"
    );
    assert_eq!(debugger.status.as_deref(), Some("no breakpoint there"));
}

#[test]
fn an_unchanged_breakpoint_still_commits_its_condition() {
    let mut debugger = Debugger::new();
    debugger
        .breakpoints
        .add(0x1000, 0x0100, Some("AX"))
        .expect("the breakpoint is added");
    let edit = debugger
        .condition_edit_at(0)
        .expect("the breakpoint is editable");
    debugger.ui.edit = Some(edit);
    debugger
        .ui
        .edit
        .as_mut()
        .expect("the prompt is open")
        .text_mut()
        .push_str("CX");
    debugger.commit_edit();

    assert!(debugger.ui.edit.is_none(), "the prompt closes");
    assert_eq!(
        debugger.breakpoints.listing()[0].condition.as_deref(),
        Some("CX")
    );
}
