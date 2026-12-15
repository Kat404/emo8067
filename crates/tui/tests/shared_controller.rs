//! The debugger's actions are the shared controller's actions.
//!
//! The TUI and the GUI are two front ends of one debugger: the machine,
//! the breakpoints, the console and the actions live in `emo8067-debug`,
//! and each front end holds one controller and calls it. The TUI keeps
//! only its own surface — its keymap, its panes and its windows — and the
//! debugger's state and actions are one deref away.
//!
//! **The copy is the failure this file watches for.** The TUI's keys must
//! land on the one controller's machine and on its counters, and not on a
//! copy's; and a field of the same name on the TUI's own struct would
//! shadow the controller's field through the deref, silently, without a
//! compiler's word about it. The last test is the guard for that.

use emo8067_core::regs::Reg16;
use emo8067_debug::debugger::Debugger;
use emo8067_tui::app::App;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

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

/// The keys, one at a time.
fn press(app: &mut App, keys: &[KeyCode]) {
    for key in keys {
        app.key(KeyEvent::new(*key, KeyModifiers::NONE));
    }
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

/// Every action the TUI's keys reach is the controller's action.
///
/// The keys are the TUI's own, and the state they move is the
/// controller's: the step, the step back, the step over and the run all
/// land on the one controller's machine and on its counters.
#[test]
fn every_key_reaches_the_one_controller() {
    let mut app = App::new(None).expect("the app");
    app.cpu.mem.load_at(AT, &CODE).expect("the code loads");
    app.cpu.regs.ip = AT as u16;

    // `F8` steps.
    press(&mut app, &[KeyCode::F(8)]);
    assert_eq!(app.debugger.steps, 1, "`F8` counted on the controller");
    assert_eq!(
        app.debugger.cpu.regs.word(Reg16::Ax),
        0x1234,
        "and moved the controller's machine"
    );

    // `F6` steps back, and the counter goes with it.
    press(&mut app, &[KeyCode::F(6)]);
    assert_eq!(app.debugger.steps, 0, "`F6` counted on the controller");
    assert_eq!(
        app.debugger.cpu.regs.word(Reg16::Ax),
        0,
        "and put the controller's machine back"
    );

    // `F9` puts a breakpoint on the controller's breakpoints.
    press(&mut app, &[KeyCode::F(9)]);
    assert_eq!(
        app.debugger.breakpoints.breakpoints().len(),
        1,
        "`F9` set it on the controller's breakpoints"
    );

    // `w` puts a watchpoint on the controller's watchpoints.
    press(&mut app, &[KeyCode::Char('w')]);
    assert_eq!(
        app.debugger.breakpoints.watchpoints().len(),
        1,
        "`w` set it on the controller's watchpoints"
    );

    // The console's `t` steps the controller's machine.
    press(&mut app, &[KeyCode::Char(':')]);
    for character in "t".chars() {
        press(&mut app, &[KeyCode::Char(character)]);
    }
    press(&mut app, &[KeyCode::Enter]);
    assert_eq!(
        app.debugger.steps, 1,
        "the console's `t` counted on the controller"
    );
}

/// The fields of a `pub struct <name>` in the given source.
///
/// Only the top-level fields of the struct are collected: nested blocks
/// and comments are not fields. The source is read so the guard follows
/// the structs as they grow instead of a list that is written by hand.
fn fields_of(source: &str, name: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut lines = source
        .lines()
        .skip_while(|line| line.trim() != format!("pub struct {name} {{"));
    lines.next();
    let mut depth = 1usize;
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        if depth == 1
            && let Some(rest) = trimmed.strip_prefix("pub ")
            && let Some((field, _)) = rest.split_once(':')
        {
            fields.push(field.trim().to_string());
        }
        depth += trimmed.matches('{').count();
        depth -= trimmed.matches('}').count();
        if depth == 0 {
            break;
        }
    }
    fields
}

/// The shared names between the two field lists.
fn shadowing_fields(tui: &str, controller: &str) -> Vec<String> {
    let tui = fields_of(tui, "App");
    let controller = fields_of(controller, "Debugger");
    tui.into_iter()
        .filter(|field| controller.contains(field))
        .collect()
}

/// The TUI's own field and the controller's own field never share a name.
///
/// A field of the same name on `App` would shadow the controller's field
/// through the `Deref`, silently: the compiler does not warn about it.
/// The fields are read out of both structs' own source, so a field added
/// to `App` tomorrow is checked too.
#[test]
fn the_tuis_own_fields_and_the_controllers_never_share_a_name() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let tui = std::fs::read_to_string(root.join("src/app.rs")).expect("the TUI's app.rs");
    let controller =
        std::fs::read_to_string(root.join("../debug/src/debugger.rs")).expect("debugger.rs");
    let shared = shadowing_fields(&tui, &controller);
    assert!(
        shared.is_empty(),
        "the TUI's fields shadow the controller's: {shared:?}"
    );
}

/// The guard catches a real shadowing field when one exists.
#[test]
fn the_shadow_guard_detects_a_real_shadowing_field() {
    let tui = "pub struct App {\n    /// A field.\n    pub debugger: Debugger,\n        pub steps: u64,\n}\n";
    let controller =
        "pub struct Debugger {\n    pub steps: u64,\n    pub status: Option<String>,\n}\n";
    assert_eq!(
        shadowing_fields(tui, controller),
        vec!["steps".to_string()],
        "the guard names the field that would shadow the controller's"
    );
}
