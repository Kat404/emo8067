//! The letter keys wait while a text field has the keyboard.
//!
//! S9 (the GUI's actions mirror the TUI's) and S3 (the keys are read in
//! `App::logic` and never in `App::update`).
//!
//! The TUI's console takes every key while it is open: a character typed
//! there is a character, and not a command of the debugger. The GUI's
//! console is a text field, so the same rule holds: while that field has
//! the keyboard, the letter keys are letters.

use emo8067_gui::app::App;
use emo8067_gui::ui::{screen_window_id, screen_window_open, window};

/// The raw input of a frame with no events.
fn input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(960.0, 640.0),
        )),
        predicted_dt: 1.0,
        ..egui::RawInput::default()
    }
}

/// The rect of the painted text whose text is the given one.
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
        .unwrap_or_else(|| panic!("the text {text} is not painted"))
}

/// The GUI, with a word on the console's command line.
fn app() -> App {
    let mut app = App::new(None).expect("the machine is empty");
    app.console.text = "probe".to_string();
    app
}

/// Draw a frame with no events.
fn draw(ctx: &egui::Context, app: &mut App) -> Vec<egui::epaint::ClippedShape> {
    let output = ctx.run_ui(input(), |ui| window(ui, app));
    let shapes = output.shapes.clone();
    output.drop_without_applying_deltas();
    shapes
}

/// Click at the given point.
fn click(ctx: &egui::Context, app: &mut App, at: egui::Pos2) {
    let mut raw = input();
    raw.events = vec![
        egui::Event::PointerMoved(at),
        egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::default(),
        },
        egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::default(),
        },
    ];
    let output = ctx.run_ui(raw, |ui| window(ui, app));
    output.drop_without_applying_deltas();
}

/// Press a key, the way the window's own loop does: the keys are read in
/// `App::logic`, before the frame is drawn.
fn press(ctx: &egui::Context, app: &mut App, key: egui::Key, text: &str) {
    let mut raw = input();
    raw.events = vec![
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        },
        egui::Event::Text(text.to_string()),
    ];
    let mut frame = eframe::Frame::_new_kittest();
    let output = ctx.run_ui(raw, |ui| {
        <App as eframe::App>::logic(app, ui.ctx(), &mut frame);
        window(ui, app);
    });
    output.drop_without_applying_deltas();
}

/// The console's command line has the keyboard.
fn focus_the_console(ctx: &egui::Context, app: &mut App) {
    let shapes = draw(ctx, app);
    let field = rect_of(&shapes, "probe");
    click(ctx, app, field.center());
    assert!(
        ctx.egui_wants_keyboard_input(),
        "the console's command line has the keyboard"
    );
}

/// A letter typed in the console is a letter, and not a watchpoint.
#[test]
fn a_letter_typed_in_the_console_is_a_letter_and_not_a_watchpoint() {
    let mut app = app();
    let ctx = egui::Context::default();
    focus_the_console(&ctx, &mut app);

    press(&ctx, &mut app, egui::Key::W, "w");

    assert!(
        app.console.text.contains('w'),
        "the letter is on the command line: {:?}",
        app.console.text
    );
    assert_eq!(
        app.debugger.breakpoints.watchpoints().len(),
        0,
        "and it is not a watchpoint"
    );
}

/// A letter typed in the console is a letter, and not the guest's screen.
///
/// The guest's screen is opened by the `X` key, and the key is a letter
/// like any other: while the console's command line has the keyboard, the
/// letter waits.
#[test]
fn a_letter_typed_in_the_console_is_a_letter_and_not_the_guest_s_screen() {
    let mut app = app();
    let ctx = egui::Context::default();
    focus_the_console(&ctx, &mut app);

    // The screen window is closed, so that the `X` key can open it.
    ctx.memory_mut(|memory| memory.data.insert_temp(screen_window_id(), false));
    assert!(!screen_window_open(&ctx), "the screen window is closed");

    press(&ctx, &mut app, egui::Key::X, "x");

    assert!(
        app.console.text.contains('x'),
        "the letter is on the command line: {:?}",
        app.console.text
    );
    assert!(
        !screen_window_open(&ctx),
        "and it did not open the guest's screen"
    );
}
