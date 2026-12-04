//! The RED for the two advisories: the prompts and the letters.
//!
//! This file is the measurement of the two defects the independent
//! verifier found, and it is kept as the regression test that holds them
//! closed:
//!
//! * **A1** — a prompt that does not take the keyboard when it opens leaks
//!   every key the user types into it to the guest's keyboard.
//! * **A2** — the debugger's letters are decided by the *key* here and by
//!   the *character* in the TUI, so a shifted letter does both: it acts as
//!   a debugger's key **and** it reaches the guest.
//!
//! The window cannot be opened here, so the keys are driven the way the
//! window's own loop drives them: egui's raw input goes in, `App::logic`
//! reads it, and the frame is drawn. **One context for the whole run** —
//! the keyboard lives in egui's memory, and a window has one context for
//! its whole life.

use emo8067_gui::app::App;
use emo8067_gui::ui::window;

/// The app, with an empty machine.
fn app() -> App {
    App::new(None).expect("the machine is empty")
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

/// The context the window runs in, and the frames it has drawn.
struct Window {
    /// egui's context: the keyboard lives in its memory.
    ctx: egui::Context,
}

impl Window {
    /// A window with a context of its own.
    fn new() -> Window {
        Window {
            ctx: egui::Context::default(),
        }
    }

    /// The input of a frame with the given events.
    fn raw(&self, events: Vec<egui::Event>) -> egui::RawInput {
        let mut raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(960.0, 640.0),
            )),
            predicted_dt: 1.0,
            ..egui::RawInput::default()
        };
        raw.events = events;
        raw
    }

    /// Run a frame with the given events, the way the window's own loop
    /// does: the keys are read in `App::logic`, before the frame is
    /// drawn.
    fn press(&self, app: &mut App, events: Vec<egui::Event>) {
        let mut frame = eframe::Frame::_new_kittest();
        let output = self.ctx.run_ui(self.raw(events), |ui| {
            <App as eframe::App>::logic(app, ui.ctx(), &mut frame);
            window(ui, app);
        });
        output.drop_without_applying_deltas();
    }
}

/// A prompt takes the keyboard the moment it opens.
///
/// The keystrokes go to the field, and not to the guest: a prompt that
/// does not take the keyboard leaks every key the user types into it into
/// the guest's keyboard, and the field stays empty.
#[test]
fn a_prompt_takes_the_keyboard_when_it_opens() {
    let mut app = app();
    let window = Window::new();

    // The edit is opened, the way the user opens it.
    window.press(&mut app, vec![text("e")]);
    // And the user types, without clicking the field.
    window.press(&mut app, vec![text("1234")]);

    assert_eq!(
        app.ui
            .edit
            .as_ref()
            .map(|edit| edit.text().to_string())
            .as_deref(),
        Some("1234"),
        "the field has what was typed"
    );
    assert_eq!(
        app.debugger.cpu.keys_waiting(),
        0,
        "and the guest's keyboard is empty"
    );
}

/// A shifted letter is the guest's character, and not the debugger's key.
///
/// The TUI decides its debugger's letters by the **character**: `w` is the
/// watchpoint and `W` is the guest's. A key that decides by the key does
/// both: the debugger's action and a keystroke for the guest.
#[test]
fn a_shifted_letter_is_the_guest_s_character_and_not_the_debugger_s_key() {
    let mut app = app();
    let window = Window::new();

    // Shift and `w`: the key, and the character it made.
    window.press(&mut app, vec![key(egui::Key::W), text("W")]);

    assert_eq!(
        app.debugger.breakpoints.watchpoints().len(),
        0,
        "the watchpoint is not set: `W` is not the debugger's `w`"
    );
    assert_eq!(
        app.debugger.cpu.keys_waiting(),
        1,
        "and the character is the guest's"
    );
}
