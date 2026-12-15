//! The GUI's shadows behave like the controller's actions.
//!
//! S7 (the state the two front ends share lives in the debug crate) and
//! S9 (the GUI's actions reach the machine through the shared controller).
//!
//! The GUI's `App` shadows the controller's methods with its own one-line
//! delegations. Rather than reading the GUI's source, each test calls the
//! GUI's action and the controller's action on identical copies and
//! compares what moved: the controller's state and the panels' snapshot.

use emo8067_core::regs::Reg16;
use emo8067_debug::debugger::Debugger;
use emo8067_debug::panels::{Edit, Goto, Register};
use emo8067_gui::app::App;

/// The code the machine runs: `MOV AX, 1234h` and a `NOP`.
const CODE: [u8; 4] = [0xB8, 0x34, 0x12, 0x90];

/// Where the code is.
const AT: u32 = 0x0100;

/// The GUI, with that code in its machine.
fn app() -> App {
    let mut app = App::new(None).expect("the machine is empty");
    app.cpu.mem.load_at(AT, &CODE).expect("the code loads");
    app.cpu.regs.ip = AT as u16;
    app
}

/// The controller state a shadow must leave as the controller leaves it.
fn state(debugger: &Debugger) -> String {
    format!(
        "ip={:04X} ax={:04X} steps={} executed={:?} last_ran={:?} finished={} halted={} status={:?} breakpoints={:?} watchpoints={:?} edit={:?} memory_at={:04X} goto={:?}",
        debugger.cpu.regs.ip,
        debugger.cpu.regs.word(Reg16::Ax),
        debugger.steps,
        debugger.executed,
        debugger.last_ran,
        debugger.finished,
        debugger.cpu.halted,
        debugger.status,
        debugger.breakpoints.listing(),
        debugger.breakpoints.watchpoints(),
        debugger.ui.edit,
        debugger.ui.memory_at,
        debugger.ui.goto,
    )
}

fn assert_delegated(app: &App, expected: &Debugger, what: &str) {
    assert_eq!(
        state(&app.debugger),
        state(expected),
        "the GUI's {what} leaves the controller where the controller leaves it"
    );
    assert_eq!(
        app.panels,
        app.debugger.panels_with(app.ui.disassembly_len),
        "and the GUI's {what} rebuilds the panels' snapshot"
    );
}

#[test]
fn the_gui_s_step_is_a_delegation() {
    let mut app = app();
    let mut expected = app.debugger.clone();
    assert_eq!(app.step(), expected.step());
    assert_delegated(&app, &expected, "step");
}

#[test]
fn the_gui_s_step_back_is_a_delegation() {
    let mut app = app();
    app.debugger.step();
    app.panels = app.debugger.panels_with(app.ui.disassembly_len);
    let mut expected = app.debugger.clone();
    app.step_back();
    expected.step_back();
    assert_delegated(&app, &expected, "step back");
}

#[test]
fn the_gui_s_step_over_is_a_delegation() {
    let mut app = app();
    let mut expected = app.debugger.clone();
    app.step_over();
    expected.step_over();
    assert_delegated(&app, &expected, "step over");
}

#[test]
fn the_gui_s_run_is_a_delegation() {
    let mut app = app();
    app.breakpoints
        .add(0x0000, 0x0103, None)
        .expect("the breakpoint is added");
    let mut expected = app.debugger.clone();
    app.run_to_the_next_breakpoint();
    expected.run_to_the_next_breakpoint();
    assert_delegated(&app, &expected, "run");
}

#[test]
fn the_gui_s_breakpoint_and_watchpoint_are_delegations() {
    let mut app = app();
    app.ui.cursor = 0;
    let mut expected = app.debugger.clone();
    app.toggle_breakpoint();
    expected.toggle_breakpoint();
    assert_delegated(&app, &expected, "breakpoint");

    app.ui.memory_at = 0x0010;
    expected.ui.memory_at = 0x0010;
    app.toggle_watchpoint();
    expected.toggle_watchpoint();
    assert_delegated(&app, &expected, "watchpoint");
}

#[test]
fn the_gui_s_edit_and_goto_are_delegations() {
    let mut app = app();
    app.ui.edit = Some(Edit::Register {
        register: Register::ALL[0],
        text: "1234h".to_string(),
    });
    let mut expected = app.debugger.clone();
    app.commit_edit();
    expected.commit_edit();
    assert_delegated(&app, &expected, "edit");

    app.ui.goto = Some(Goto {
        text: "0200".to_string(),
    });
    expected.ui.goto = Some(Goto {
        text: "0200".to_string(),
    });
    app.commit_goto();
    expected.commit_goto();
    assert_delegated(&app, &expected, "goto");
}
