//! The scan codes are the IBM PC's set 1, and they come from the core.
//!
//! S9: the guest's keys reach the guest with the scan code of the IBM
//! PC's set 1 and the ASCII character the guest reads, and a key the set
//! has no code for is not a keystroke at all.
//!
//! The probe does not read the core's table to learn the answer: it
//! writes the published set 1 down here, one value at a time, and asks
//! the GUI for the same value. A second test asks the core's own table
//! the same question, so the two cannot drift apart silently.

use emo8067_core::bios::scan_code;
use emo8067_gui::app::App;
use emo8067_gui::ui::window;

/// The segment the BIOS data area lives in.
const DATA: u16 = 0x0040;

/// The offset of the keyboard buffer's first entry.
const BUFFER: u16 = 0x001E;

/// The app, with an empty machine.
fn app() -> App {
    App::new(None).expect("the machine is empty")
}

/// The event of a key that was pressed.
fn key_event(key: egui::Key) -> egui::Event {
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

/// Run a frame with the given events, the way the window's own loop does.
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

/// The character and the scan code the guest's keyboard holds.
fn keystroke(app: &App) -> (u8, u8) {
    (
        app.debugger.cpu.mem.read_u8(DATA, BUFFER),
        app.debugger.cpu.mem.read_u8(DATA, BUFFER + 1),
    )
}

/// The special keys carry the set 1 codes, and the character the guest reads.
#[test]
fn the_special_keys_carry_the_set_1_codes() {
    let keys: [(egui::Key, u8, u8); 19] = [
        (egui::Key::Enter, 0x1C, b'\r'),
        (egui::Key::Escape, 0x01, 0x1B),
        (egui::Key::Backspace, 0x0E, 0x08),
        (egui::Key::Tab, 0x0F, b'\t'),
        (egui::Key::ArrowUp, 0x48, 0x00),
        (egui::Key::ArrowDown, 0x50, 0x00),
        (egui::Key::ArrowLeft, 0x4B, 0x00),
        (egui::Key::ArrowRight, 0x4D, 0x00),
        (egui::Key::Home, 0x47, 0x00),
        (egui::Key::End, 0x4F, 0x00),
        (egui::Key::PageUp, 0x49, 0x00),
        (egui::Key::PageDown, 0x51, 0x00),
        (egui::Key::Insert, 0x52, 0x00),
        (egui::Key::Delete, 0x53, 0x00),
        (egui::Key::F1, 0x3B, 0x00),
        (egui::Key::F4, 0x3E, 0x00),
        (egui::Key::F10, 0x44, 0x00),
        (egui::Key::F11, 0x57, 0x00),
        (egui::Key::F12, 0x58, 0x00),
    ];
    for (key, scan, ascii) in keys {
        let mut app = app();
        press(&mut app, vec![key_event(key)]);
        assert_eq!(
            app.debugger.cpu.keys_waiting(),
            1,
            "{key:?} is one keystroke"
        );
        assert_eq!(
            keystroke(&app),
            (ascii, scan),
            "{key:?} carries the set 1 code {scan:02X}"
        );
    }
}

/// A character carries the code of the key it is on, and the shift does
/// not change it.
#[test]
fn a_character_carries_the_code_of_the_key_it_is_on() {
    let characters: [(char, u8); 10] = [
        ('a', 0x1E),
        ('A', 0x1E),
        ('1', 0x02),
        ('!', 0x02),
        ('?', 0x35),
        (':', 0x27),
        ('|', 0x2B),
        (' ', 0x39),
        ('z', 0x2C),
        ('Z', 0x2C),
    ];
    for (character, scan) in characters {
        let mut app = app();
        press(&mut app, vec![text(&character.to_string())]);
        assert_eq!(
            app.debugger.cpu.keys_waiting(),
            1,
            "{character:?} is one keystroke"
        );
        assert_eq!(
            keystroke(&app),
            (character as u8, scan),
            "{character:?} carries the set 1 code {scan:02X}"
        );
    }
}

/// The core's own table says the same thing the probe wrote down.
#[test]
fn the_core_s_table_says_the_same_thing() {
    for (character, scan) in [
        ('a', 0x1Eu8),
        ('A', 0x1E),
        ('1', 0x02),
        ('!', 0x02),
        ('?', 0x35),
        (':', 0x27),
        ('|', 0x2B),
        (' ', 0x39),
        ('z', 0x2C),
        ('Z', 0x2C),
    ] {
        assert_eq!(
            scan_code(character as u8),
            scan,
            "the core's table says {character:?} is {scan:02X}"
        );
    }
}

/// The debugger's own function keys are the debugger's.
///
/// `F5` to `F9` are the debugger's five, and they do not reach the guest:
/// the guest's keyboard would get a keystroke for a key the debugger
/// consumed.
#[test]
fn the_debugger_s_own_function_keys_do_not_reach_the_guest() {
    for key in [
        egui::Key::F5,
        egui::Key::F6,
        egui::Key::F7,
        egui::Key::F8,
        egui::Key::F9,
    ] {
        let mut app = app();
        press(&mut app, vec![key_event(key)]);
        assert_eq!(
            app.debugger.cpu.keys_waiting(),
            0,
            "{key:?} is the debugger's, and it is not the guest's"
        );
    }
}

/// A key the set has no code for is not a keystroke.
///
/// It would reach the guest as a NUL, and the guest cannot tell it from
/// a real one: so the key is skipped, and the guest's keyboard stays as
/// it was.
#[test]
fn a_key_the_set_has_no_code_for_is_not_a_keystroke() {
    let mut app = app();
    press(&mut app, vec![key_event(egui::Key::F13)]);
    assert_eq!(
        app.debugger.cpu.keys_waiting(),
        0,
        "F13 is not a key the set names"
    );
    assert_eq!(
        keystroke(&app),
        (0x00, 0x00),
        "and nothing was written: not even a NUL"
    );
}

/// A character that is not ASCII is not a keystroke either.
#[test]
fn a_character_that_is_not_ascii_is_not_a_keystroke() {
    let mut app = app();
    press(&mut app, vec![text("ñ")]);
    assert_eq!(
        app.debugger.cpu.keys_waiting(),
        0,
        "a character that is not ASCII is not a keystroke"
    );
}
