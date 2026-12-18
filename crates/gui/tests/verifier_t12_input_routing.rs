//! S12 — the GUI's input routing is correct.
//!
//! Guest keys refresh the panels' snapshot; a hidden logic-only pass does
//! not dispatch the previous pass's events again; a prompt that opens in
//! the middle of a batch keeps the non-function keys out of the guest; and
//! the memory cursor is row-relative so the byte a goto selects is
//! highlighted.

use emo8067_core::regs::Seg;
use emo8067_debug::panels::Goto;
use emo8067_gui::app::App;
use emo8067_gui::ui::{memory_rows, window};

fn input(events: Vec<egui::Event>) -> egui::RawInput {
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

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::default(),
    }
}

fn text(text: &str) -> egui::Event {
    egui::Event::Text(text.to_string())
}

fn press(app: &mut App, events: Vec<egui::Event>) {
    let ctx = egui::Context::default();
    let mut frame = eframe::Frame::_new_kittest();
    let output = ctx.run_ui(input(events), |ui| {
        <App as eframe::App>::logic(app, ui.ctx(), &mut frame);
        window(ui, app);
    });
    output.drop_without_applying_deltas();
}

fn assert_snapshot_is_fresh(app: &App, what: &str) {
    assert_eq!(
        app.panels,
        app.debugger.panels_with(app.ui.disassembly_len),
        "the snapshot after {what} is the model's own"
    );
}

/// The app with its memory panel looking at the BIOS keyboard buffer.
fn app_observing_the_buffer() -> App {
    let mut app = App::new(None).expect("the machine is empty");
    app.cpu.regs.set_segment(Seg::Ds, 0x0040);
    app.ui.memory_at = 0x001E;
    app.ui.goto = Some(Goto {
        text: "001E".to_string(),
    });
    app.commit_goto();
    assert_snapshot_is_fresh(&app, "the setup");
    app
}

#[test]
fn a_guest_key_refreshes_the_snapshot() {
    let mut app = app_observing_the_buffer();
    press(&mut app, vec![key(egui::Key::Enter)]);
    assert_eq!(app.cpu.keys_waiting(), 1, "the guest got the key");
    assert_snapshot_is_fresh(&app, "a guest key");
}

#[test]
fn a_guest_character_refreshes_the_snapshot() {
    let mut app = app_observing_the_buffer();
    press(&mut app, vec![text("a")]);
    assert_eq!(app.cpu.keys_waiting(), 1, "the guest got the character");
    assert_snapshot_is_fresh(&app, "a guest character");
}

#[test]
fn a_hidden_logic_pass_does_not_dispatch_the_retained_key_again() {
    let mut app = App::new(None).expect("the machine is empty");
    let ctx = egui::Context::default();
    let mut frame = eframe::Frame::_new_kittest();

    // Leave the last shown frame's F8 in egui's input state, the way a
    // visible pass leaves what update_logic_only can still read.
    ctx.begin_pass(input(vec![key(egui::Key::F8)]));
    ctx.end_pass().drop_without_applying_deltas();
    assert_eq!(
        ctx.input(|input| input.events.len()),
        1,
        "the retained event is in egui's input"
    );

    let mut hidden = egui::RawInput::default();
    hidden
        .viewports
        .get_mut(&egui::ViewportId::ROOT)
        .expect("the root viewport")
        .minimized = Some(true);
    let _ = ctx.run_logic(&hidden, |ctx| {
        <App as eframe::App>::logic(&mut app, ctx, &mut frame);
    });
    assert_eq!(
        app.debugger.steps, 0,
        "the hidden logic-only pass did not replay the retained F8"
    );

    let output = ctx.run_ui(input(vec![key(egui::Key::F8)]), |ui| {
        <App as eframe::App>::logic(&mut app, ui.ctx(), &mut frame);
        window(ui, &mut app);
    });
    output.drop_without_applying_deltas();
    assert_eq!(
        app.debugger.steps, 1,
        "and the next visible pass handles its new F8 exactly once"
    );
}

#[test]
fn a_prompt_opened_in_the_batch_keeps_the_non_function_key_from_the_guest() {
    let mut app = App::new(None).expect("the machine is empty");
    press(
        &mut app,
        vec![text("g"), key(egui::Key::ArrowLeft), key(egui::Key::F8)],
    );

    assert!(app.ui.goto.is_some(), "the goto prompt is up");
    assert_eq!(
        app.cpu.keys_waiting(),
        0,
        "the arrow key did not reach the guest"
    );
    assert_eq!(
        app.debugger.steps, 1,
        "the function key still acted on the machine"
    );
}

#[test]
fn after_a_goto_the_selected_byte_is_row_relative_and_highlighted() {
    let mut app = App::new(None).expect("the machine is empty");
    app.ui.goto = Some(Goto {
        text: "0013".to_string(),
    });
    app.commit_goto();

    let rows = memory_rows(&app.panels, &app.ui, 8);
    assert_eq!(
        rows[2].cursor,
        Some(3),
        "the byte at 0013 is column three of its row"
    );
    assert_eq!(rows[0].cursor, None, "and no other row carries the cursor");
}
