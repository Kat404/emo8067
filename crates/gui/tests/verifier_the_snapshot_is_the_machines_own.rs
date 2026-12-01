//! Every action that moves the machine rebuilds the panels' snapshot.
//!
//! S1 (the GUI is a second renderer of the same panel model) and S9 (the
//! GUI's actions reach the machine through the shared controller).
//!
//! The panels are a snapshot: the window draws the panels of the machine
//! that is there now. A path that moves the machine and leaves the
//! snapshot alone is a window drawing a machine that is not there.

use emo8067_gui::app::App;
use emo8067_gui::ui::{Here, listing};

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

/// The panels the app draws are the panels of the machine that is there
/// now, and the rows are the panels' own.
fn assert_the_snapshot_is_fresh(app: &App, what: &str) {
    assert_eq!(
        app.panels,
        app.debugger.panels_with(app.ui.disassembly_len),
        "the snapshot after {what} is the model's own"
    );
    assert_eq!(
        app.rows,
        listing(
            &app.panels,
            Here {
                segment: app.panels.registers.cs,
                offset: app.panels.registers.ip,
            }
        ),
        "and the rows after {what} are the panels' own"
    );
}

/// Every action that moves the machine rebuilds the snapshot.
///
/// The actions are the controller's, and each of them is a delegation and
/// a rebuild: the window never draws a machine that is not there.
#[test]
fn every_action_that_moves_the_machine_rebuilds_the_snapshot() {
    let mut app = app();

    app.step();
    assert_the_snapshot_is_fresh(&app, "the step");

    app.step_back();
    assert_the_snapshot_is_fresh(&app, "the step back");

    app.step_over();
    assert_the_snapshot_is_fresh(&app, "the step over");

    app.run_to_the_next_breakpoint();
    assert_the_snapshot_is_fresh(&app, "the run");

    app.toggle_breakpoint();
    assert_the_snapshot_is_fresh(&app, "the breakpoint");

    app.toggle_watchpoint();
    assert_the_snapshot_is_fresh(&app, "the watchpoint");

    // The edit writes the machine: the register the edit is about.
    app.open_edit();
    if let Some(edit) = app.ui.edit.as_mut() {
        *edit.text_mut() = "1234h".to_string();
    }
    app.commit_edit();
    assert_the_snapshot_is_fresh(&app, "the edit");

    // The goto moves the memory window.
    app.open_goto();
    if let Some(goto) = app.ui.goto.as_mut() {
        goto.text = "0100".to_string();
    }
    app.commit_goto();
    assert_the_snapshot_is_fresh(&app, "the goto");

    // The console's own step moves the machine too, and it is the one
    // path that moves it without the GUI's own action being pressed.
    app.console.text = "t".to_string();
    app.run_console();
    assert_the_snapshot_is_fresh(&app, "the console's command");
}

/// The console's commands move the controller's machine.
///
/// The ten words and the five refusals are the debug crate's: the GUI
/// runs the console's own commands through the controller, and the log
/// says what the command said.
#[test]
fn the_console_runs_the_debug_crate_s_commands() {
    let mut app = app();

    app.console.text = "r AX".to_string();
    app.run_console();

    assert_eq!(
        app.debugger.console.output.last().map(String::as_str),
        Some("AX 0000"),
        "the console said what the command said"
    );

    // A command the console does not know is refused in the console's own
    // words, and the machine is left exactly as it was.
    let before = app.debugger.cpu.regs.word(emo8067_core::regs::Reg16::Ax);
    app.console.text = "zz".to_string();
    app.run_console();
    assert_eq!(
        app.debugger.console.output.last().map(String::as_str),
        Some("the console does not know the command: zz"),
        "the refusal is the console's own"
    );
    assert_eq!(
        app.debugger.cpu.regs.word(emo8067_core::regs::Reg16::Ax),
        before,
        "and the machine is where it was"
    );
}
