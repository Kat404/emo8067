//! The GUI's actions reach the one controller.
//!
//! The TUI and the GUI are two front ends of one debugger: the machine,
//! the breakpoints, the console and the actions live in `emo8067-debug`,
//! and each front end holds one controller and calls it. The GUI's
//! actions are the controller's actions — **moved and not duplicated**
//! (`odd/tasks/gui.md` S7) — and the panels the GUI draws after one of
//! them are the panels of the machine that moved.

use emo8067_core::regs::Reg16;
use emo8067_gui::app::App;
use emo8067_gui::ui::window;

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

/// The GUI's action is the controller's action, and not a copy of it.
///
/// The controller's counters and its machine are the ones the GUI's
/// button reaches: a copy would leave the controller's own state where it
/// was.
#[test]
fn the_gui_s_action_reaches_the_controller_s_machine_and_its_counters() {
    let mut app = app();

    app.step();

    assert_eq!(app.debugger.steps, 1, "the controller counted the step");
    assert_eq!(
        app.debugger.cpu.regs.word(Reg16::Ax),
        0x1234,
        "and the machine it holds moved"
    );
}

/// The panels the GUI draws are the panels of the machine that moved.
///
/// The snapshot is a copy of the model, and a copy that is not rebuilt
/// when the machine moves is a picture of a machine that is not there any
/// more.
#[test]
fn the_panels_the_gui_draws_are_the_panels_of_the_machine_that_moved() {
    let mut app = app();

    app.step();

    assert_eq!(
        app.panels,
        app.debugger.panels_with(app.ui.disassembly_len),
        "the snapshot is the model's own, of the machine that moved"
    );
    assert_eq!(
        app.rows.first().map(|row| row.address.as_str()),
        Some("0000:0103"),
        "and the listing follows the machine"
    );
}

/// Every key the GUI takes is the controller's action.
///
/// The keys are the TUI's own, and the state they move is the
/// controller's: the step, the step back and the breakpoint all land on
/// the one controller's machine and on its counters.
///
/// The debugger's **letters** are not keys here: they are decided by the
/// character, the way the TUI decides them, and they are driven through
/// the window's own loop — `crates/gui/tests/guest_keys.rs` and
/// `crates/gui/tests/prompts_and_letters.rs` cover them.
#[test]
fn every_key_reaches_the_one_controller() {
    let mut app = app();

    // `F8` steps.
    app.key(egui::Key::F8);
    assert_eq!(app.debugger.steps, 1, "`F8` counted on the controller");
    assert_eq!(
        app.debugger.cpu.regs.word(Reg16::Ax),
        0x1234,
        "and moved the controller's machine"
    );

    // `F6` steps back, and the counter goes with it.
    app.key(egui::Key::F6);
    assert_eq!(app.debugger.steps, 0, "`F6` counted on the controller");
    assert_eq!(
        app.debugger.cpu.regs.word(Reg16::Ax),
        0,
        "and put the controller's machine back"
    );

    // `F9` puts a breakpoint on the controller's breakpoints.
    app.key(egui::Key::F9);
    assert_eq!(
        app.debugger.breakpoints.breakpoints().len(),
        1,
        "`F9` set it on the controller's breakpoints"
    );
}

/// The console is the controller's, and it says the same words.
///
/// The ten words and the five refusals are the debug crate's, and the GUI
/// runs them through the controller: the log is the controller's log.
#[test]
fn the_console_runs_through_the_controller() {
    let mut app = app();
    app.console.text = "r AX".to_string();

    app.run_console();

    assert_eq!(
        app.debugger.console.output.last().map(String::as_str),
        Some("AX 0000"),
        "the console said what the command said"
    );
    assert!(
        app.console.text.is_empty(),
        "and the command line is empty again"
    );
    assert_eq!(
        app.debugger.console.output.len(),
        2,
        "the echo of the command and its answer are in the log"
    );
}

/// The GUI's own field and the controller's own field never share a name.
///
/// A field of the same name on the GUI's `App` would shadow the
/// controller's field through the deref, silently: the compiler does not
/// warn about it. The names are disjoint today, and this is the test that
/// says so.
#[test]
fn the_gui_s_own_fields_and_the_controllers_never_share_a_name() {
    // The GUI's own surface.
    let gui = ["debugger", "panels", "rows", "edit_target"];
    // The controller's own state.
    let controller = [
        "cpu",
        "name",
        "program",
        "breakpoints",
        "executed",
        "last_ran",
        "steps",
        "console",
        "ui",
        "finished",
        "status",
    ];
    for name in gui {
        assert!(
            !controller.contains(&name),
            "the GUI's field `{name}` would shadow the controller's"
        );
    }
    for name in controller {
        assert!(
            !gui.contains(&name),
            "the controller's field `{name}` is shadowed by the GUI's"
        );
    }
}

/// The rect of the painted label whose text is the given one.
fn rect_of(shapes: &[egui::epaint::ClippedShape], text: &str) -> egui::Rect {
    shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) => {
                if shape.galley.text() != text {
                    return None;
                }
                let row = shape.galley.rows.first()?;
                Some(row.rect().translate(shape.pos.to_vec2()))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("the label {text} is not painted"))
}

/// A button of the window drives the machine through the controller.
///
/// The button is the GUI's own way of reaching an action, and the action
/// is the controller's: a click on "step" moves the controller's machine
/// and counts on the controller's counters.
#[test]
fn a_button_drives_the_machine_through_the_controller() {
    let mut app = app();
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(960.0, 640.0),
        )),
        predicted_dt: 1.0,
        ..egui::RawInput::default()
    };
    // The first frame lays the window out, and the button's place is
    // read out of it.
    let output = ctx.run_ui(input.clone(), |ui| window(ui, &mut app));
    let shapes = output.shapes.clone();
    output.drop_without_applying_deltas();
    let button = rect_of(&shapes, "step (F8)");
    // The second frame carries the click.
    let mut clicked = input.clone();
    clicked.events = vec![
        egui::Event::PointerMoved(button.center()),
        egui::Event::PointerButton {
            pos: button.center(),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::default(),
        },
        egui::Event::PointerButton {
            pos: button.center(),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::default(),
        },
    ];
    let output = ctx.run_ui(clicked, |ui| window(ui, &mut app));
    output.drop_without_applying_deltas();

    assert_eq!(
        app.debugger.steps, 1,
        "the button stepped the controller's machine"
    );
    assert_eq!(
        app.debugger.cpu.regs.word(Reg16::Ax),
        0x1234,
        "and the machine it holds moved"
    );
}
