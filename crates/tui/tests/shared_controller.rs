//! The debugger's actions are the shared controller's actions.
//!
//! The TUI and the GUI are two front ends of one debugger: the machine,
//! the breakpoints, the console and the actions live in `emo8067-debug`,
//! and each front end holds one controller and calls it. The TUI keeps
//! only its own surface — its keymap, its panes and its windows — and the
//! debugger's state and actions are one deref away.

use emo8067_core::regs::Reg16;
use emo8067_debug::debugger::Debugger;
use emo8067_tui::app::App;

/// The code the machine runs: `MOV AX, 1234h` and a `NOP`.
const CODE: [u8; 4] = [0xB8, 0x34, 0x12, 0x90];

/// Where the code is.
const AT: u32 = 0x0100;

/// The controller, with that code in its machine.
fn controller() -> Debugger {
    let mut debugger = Debugger::new();
    debugger.cpu.mem.load_at(AT, &CODE).expect("the code loads");
    debugger.cpu.regs.ip = AT as u16;
    debugger
}

/// The controller drives the machine on its own: this is the path the GUI
/// takes, and the path the TUI's keys reach through.
#[test]
fn the_controller_drives_the_machine_on_its_own() {
    let mut debugger = controller();

    debugger.step();

    assert_eq!(debugger.steps, 1, "the controller counted the step");
    assert_eq!(
        debugger.cpu.regs.word(Reg16::Ax),
        0x1234,
        "and the machine it holds moved"
    );
}

/// The TUI's step is the controller's step, and not a copy of it.
///
/// The controller's counters and its machine are the ones the TUI's key
/// reaches: a copy would leave the controller's own state where it was.
#[test]
fn the_tui_drives_the_shared_controller_and_not_a_copy_of_it() {
    let mut app = App::new(None).expect("the app");
    app.cpu.mem.load_at(AT, &CODE).expect("the code loads");
    app.cpu.regs.ip = AT as u16;

    app.step();

    assert_eq!(app.steps, 1, "the step was counted");
    assert_eq!(
        app.debugger.steps, 1,
        "by the shared controller, and not by a copy of it"
    );
    assert_eq!(
        app.debugger.cpu.regs.word(Reg16::Ax),
        0x1234,
        "and the machine it holds is the machine that moved"
    );
}
