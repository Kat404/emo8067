//! The two front ends agree on the keys.
//!
//! S9 (the GUI's actions mirror the TUI's) and S6 (the GUI keeps the
//! TUI's keyboard shortcuts as well).
//!
//! The TUI and the GUI are two front ends of one debugger, so the keys
//! they take are the same keys and they do the same thing.
//!
//! **The probe compares what the keys do, and not what the source
//! says.** A probe that reads the source pins the shape of the
//! implementation and breaks when the implementation is right and the
//! shape is different: the debugger's letters are decided by the
//! *character* in the TUI, and no reading of a source can tell that from
//! the same behaviour written another way.
//!
//! The two front ends live in two crates, and the GUI does not depend on
//! the TUI, so the probe drives the GUI here. The TUI's own half is
//! pinned by the TUI's suite and by the TUI's baseline probe
//! (`verifier_t5c_the_tui_s_keys_are_the_baseline_s.rs`), which prints
//! the state of the guest's keyboard for the same keys.

use emo8067_gui::app::App;
use emo8067_gui::ui::{screen_window_id, screen_window_open, window};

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
///
/// The keyboard lives in egui's memory, and a window has one context for
/// its whole life.
struct Window {
    /// egui's context.
    ctx: egui::Context,
}

impl Window {
    /// A window with a context of its own.
    fn new() -> Window {
        Window {
            ctx: egui::Context::default(),
        }
    }

    /// Run a frame with the given events, the way the window's own loop
    /// does: the keys are read in `App::logic`, before the frame is
    /// drawn.
    fn press(&self, app: &mut App, events: Vec<egui::Event>) {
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
        let output = self.ctx.run_ui(raw, |ui| {
            <App as eframe::App>::logic(app, ui.ctx(), &mut frame);
            window(ui, app);
        });
        output.drop_without_applying_deltas();
    }
}

/// The keys the two front ends share do the same thing in both.
///
/// The five function keys and the four letters are the debugger's, and
/// they act on the controller — the step counts, the step back counts
/// back, the breakpoint is set, the watchpoint is set, the edit opens and
/// the goto opens — and none of them reaches the guest: the guest's
/// keyboard would get a keystroke for a key the debugger consumed.
#[test]
fn the_shared_keys_do_the_same_thing_in_both_front_ends() {
    // `F8` steps, and `F6` steps back.
    let mut keys = app();
    let window = Window::new();
    window.press(&mut keys, vec![key(egui::Key::F8)]);
    assert_eq!(keys.debugger.steps, 1, "`F8` steps the machine");
    window.press(&mut keys, vec![key(egui::Key::F6)]);
    assert_eq!(keys.debugger.steps, 0, "`F6` steps it back");

    // `F9` is a breakpoint.
    window.press(&mut keys, vec![key(egui::Key::F9)]);
    assert_eq!(
        keys.debugger.breakpoints.breakpoints().len(),
        1,
        "`F9` sets a breakpoint"
    );

    // And none of them reached the guest.
    assert_eq!(
        keys.debugger.cpu.keys_waiting(),
        0,
        "the debugger's own keys are not the guest's"
    );

    // The letters are the debugger's too, and they are the characters.
    let mut letters = app();
    let window = Window::new();
    window.press(&mut letters, vec![text("w")]);
    assert_eq!(
        letters.debugger.breakpoints.watchpoints().len(),
        1,
        "`w` sets a watchpoint"
    );
    window.press(&mut letters, vec![text("e")]);
    assert!(letters.ui.edit.is_some(), "`e` opens the edit");

    assert_eq!(
        letters.debugger.cpu.keys_waiting(),
        0,
        "and the debugger's own letters are not the guest's"
    );

    // The goto is opened from a fresh app: a prompt that is up takes
    // every key, the way the TUI's prompts do.
    let mut goto = app();
    let window = Window::new();
    window.press(&mut goto, vec![text("g")]);
    assert!(goto.ui.goto.is_some(), "`g` opens the goto");
    assert_eq!(
        goto.debugger.cpu.keys_waiting(),
        0,
        "and it is not the guest's"
    );
}

/// The guest's screen is an action of both front ends.
///
/// The TUI's `x` opens and closes the guest's screen, and the GUI's `x`
/// does the same: the window is egui's own, and the key opens it again.
#[test]
fn the_guest_s_screen_is_an_action_of_both_front_ends() {
    let mut app = app();
    let window = Window::new();

    // The screen window is closed, so that the key can open it.
    window
        .ctx
        .memory_mut(|memory| memory.data.insert_temp(screen_window_id(), false));
    assert!(
        !screen_window_open(&window.ctx),
        "the screen window is closed"
    );

    window.press(&mut app, vec![text("x")]);

    assert!(
        screen_window_open(&window.ctx),
        "the key opened the guest's screen"
    );
    assert_eq!(
        app.debugger.cpu.keys_waiting(),
        0,
        "and the guest's keyboard did not get it"
    );
}
