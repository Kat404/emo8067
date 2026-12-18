//! The guest's keys reach the guest, through the BIOS's own door.
//!
//! S9: the guest's keys reach the guest through the BIOS's own `push_key`
//! door — the same one the TUI uses — and not by writing the machine's
//! memory. The tests read what the guest can see: the buffer the BIOS
//! keeps in its data area, and the pair the guest's `INT 16h` reads.
//!
//! The window cannot be opened here, so the keys are driven the way the
//! window's own loop drives them: egui's raw input goes in, `App::logic`
//! reads it, and the frame is drawn.

use std::path::PathBuf;

use emo8067_core::bios::{SCAN_ENTER, scan_code};
use emo8067_core::regs::Reg8;
use emo8067_gui::app::App;
use emo8067_gui::ui::window;

/// The segment the BIOS data area lives in.
const DATA: u16 = 0x0040;

/// The offset of the keyboard buffer's first entry: the ring's start.
const BUFFER: u16 = 0x001E;

/// The offset of the keyboard buffer's tail.
const TAIL: u16 = 0x001C;

/// The app, with an empty machine.
fn app() -> App {
    App::new(None).expect("the machine is empty")
}

/// The app, with a program of the test's own words open.
///
/// The directory goes when the program is dropped, so a test leaves
/// nothing behind.
fn app_with(name: &str, source: &str) -> App {
    let directory = std::env::temp_dir().join(format!("emo8067-gui-keys-{name}"));
    std::fs::create_dir_all(&directory).expect("the directory");
    let path: PathBuf = directory.join("program.asm");
    std::fs::write(&path, source).expect("the program");
    let app = App::new(Some(path.to_string_lossy().to_string())).expect("the program loads");
    let _ = std::fs::remove_dir_all(&directory);
    app
}

/// The event of a key that was pressed.
fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::default(),
    }
}

/// The event of some text that was typed.
fn text(text: &str) -> egui::Event {
    egui::Event::Text(text.to_string())
}

/// Run a frame with the given events, the way the window's own loop does:
/// the keys are read in `App::logic`, before the frame is drawn.
fn press(app: &mut App, events: Vec<egui::Event>) {
    let ctx = egui::Context::default();
    let mut raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(960.0, 640.0),
        )),
        predicted_dt: 1.0,
        ..egui::RawInput::default()
    };
    raw.events = events;
    let mut frame = eframe::Frame::_new_kittest();
    let output = ctx.run_ui(raw, |ui| {
        <App as eframe::App>::logic(app, ui.ctx(), &mut frame);
        window(ui, app);
    });
    output.drop_without_applying_deltas();
}

/// A key the debugger does not bind reaches the guest's keyboard.
///
/// The door is the BIOS's own: the keystroke is in the buffer the BIOS
/// keeps in its data area, and the tail has moved past it — which is what
/// a write of the buffer's bytes by hand would not do.
#[test]
fn a_key_the_debugger_does_not_bind_reaches_the_guest() {
    let mut app = app();

    press(&mut app, vec![key(egui::Key::Enter)]);

    assert_eq!(
        app.debugger.cpu.keys_waiting(),
        1,
        "the keystroke is waiting in the BIOS's buffer"
    );
    assert_eq!(
        app.debugger.cpu.mem.read_u8(DATA, BUFFER),
        b'\r',
        "the character is in the buffer"
    );
    assert_eq!(
        app.debugger.cpu.mem.read_u8(DATA, BUFFER + 1),
        SCAN_ENTER,
        "and the scan code is the second byte"
    );
    assert_eq!(
        app.debugger.cpu.mem.read_u16(DATA, TAIL),
        BUFFER + 2,
        "and the door moved the tail: the buffer was not written by hand"
    );
}

/// The guest reads the keystroke the door put in.
///
/// The guest's `INT 16h` reads the pair the door wrote: the scan code in
/// `AH` and the character in `AL`.
#[test]
fn the_guest_reads_the_keystroke_the_door_put_in() {
    let mut app = app_with("read", "org 100h\nint 16h\nhlt\n");

    press(&mut app, vec![key(egui::Key::Enter)]);
    for _ in 0..4 {
        app.step();
    }

    assert_eq!(
        app.debugger.cpu.regs.byte(Reg8::Ah),
        SCAN_ENTER,
        "AH is the scan code"
    );
    assert_eq!(
        app.debugger.cpu.regs.byte(Reg8::Al),
        b'\r',
        "and AL is the character the guest reads"
    );
}

/// A character reaches the guest, with the set 1 scan code.
///
/// The characters arrive as text, and the scan code is the core's own
/// table: the code of the key the character is on.
#[test]
fn a_character_reaches_the_guest_with_the_set_1_scan_code() {
    let mut app = app();

    press(&mut app, vec![text("a")]);

    assert_eq!(
        app.debugger.cpu.keys_waiting(),
        1,
        "the character is waiting in the BIOS's buffer"
    );
    assert_eq!(
        app.debugger.cpu.mem.read_u8(DATA, BUFFER),
        b'a',
        "and the character is the one that was typed"
    );
    assert_eq!(
        app.debugger.cpu.mem.read_u8(DATA, BUFFER + 1),
        scan_code(b'a'),
        "with the scan code of the key it is on"
    );
}

/// The debugger's own keys are the debugger's, and not the guest's.
///
/// The step is the debugger's action, and the key does not reach the
/// guest: the guest's keyboard would get a keystroke for a key the
/// debugger consumed.
#[test]
fn the_debugger_s_own_keys_do_not_reach_the_guest() {
    let mut app = app();

    press(
        &mut app,
        vec![key(egui::Key::F8), key(egui::Key::W), text("w")],
    );

    assert_eq!(
        app.debugger.cpu.keys_waiting(),
        0,
        "the guest's keyboard is empty"
    );
    assert_eq!(app.debugger.steps, 1, "and the key stepped the machine");
    assert_eq!(
        app.debugger.breakpoints.watchpoints().len(),
        1,
        "and the letter set the watchpoint"
    );
}
