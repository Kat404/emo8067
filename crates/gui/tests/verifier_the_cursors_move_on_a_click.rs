//! The GUI's panels move their cursors on a click.
//!
//! The GUI shows every panel at once, so the shared cursors are what an
//! edit targets: a click on a register, a flag or a condition row sets
//! the matching cursor to that row's index, and the existing edit paths
//! then target that row.

use emo8067_core::regs::Reg16;
use emo8067_debug::panels::{Edit, Flag, Register};
use emo8067_gui::app::{App, EditTarget};
use emo8067_gui::ui::{close_screen_window, window};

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

/// A context with the guest screen's floating window closed, so the
/// panels are not covered by it.
fn context() -> egui::Context {
    let ctx = egui::Context::default();
    close_screen_window(&ctx);
    ctx
}

/// A click on a register row moves the register cursor and the edit
/// targets that row.
#[test]
fn a_click_on_a_register_row_edits_that_register() {
    let mut app = App::new(None).expect("the machine is empty");
    let ctx = context();

    let shapes = draw(&ctx, &mut app);
    let at = rect_of(&shapes, "DX").center();
    click(&ctx, &mut app, at);
    assert_eq!(
        app.ui.register_cursor, 3,
        "the click moved the cursor to DX"
    );

    app.edit_target = EditTarget::Register;
    app.open_edit();
    match app.ui.edit {
        Some(Edit::Register { register, ref text }) => {
            assert_eq!(register, Register::ALL[3], "the edit is for DX");
            assert!(text.is_empty(), "the prompt starts empty");
        }
        ref other => panic!("the edit is not a register prompt: {other:?}"),
    }
    app.ui
        .edit
        .as_mut()
        .expect("the prompt is open")
        .text_mut()
        .push_str("0x1234");
    app.commit_edit();
    assert_eq!(
        app.cpu.regs.word(Reg16::Dx),
        0x1234,
        "the edit wrote the row the click selected"
    );
}

/// A click on a flag row moves the flag cursor and the edit targets that
/// flag.
#[test]
fn a_click_on_a_flag_row_edits_that_flag() {
    let mut app = App::new(None).expect("the machine is empty");
    let ctx = context();

    let shapes = draw(&ctx, &mut app);
    let at = rect_of(&shapes, "SF").center();
    click(&ctx, &mut app, at);
    assert_eq!(app.ui.flag_cursor, 4, "the click moved the cursor to SF");

    app.edit_target = EditTarget::Flag;
    app.open_edit();
    match app.ui.edit {
        Some(Edit::Flag { flag, .. }) => {
            assert_eq!(flag, Flag::ALL[4], "the edit is for SF");
        }
        ref other => panic!("the edit is not a flag prompt: {other:?}"),
    }
}

/// A click on a condition row moves the condition cursor and the edit
/// targets that condition.
#[test]
fn a_click_on_a_condition_row_edits_that_condition() {
    let mut app = App::new(None).expect("the machine is empty");
    app.breakpoints
        .add(0x1000, 0x0100, None)
        .expect("the first breakpoint is added");
    app.breakpoints
        .add(0x1000, 0x0110, None)
        .expect("the second breakpoint is added");
    let ctx = context();

    let shapes = draw(&ctx, &mut app);
    let at = rect_of(&shapes, "1000:0110").center();
    click(&ctx, &mut app, at);
    assert_eq!(
        app.ui.condition_cursor, 1,
        "the click moved the cursor to the second condition"
    );

    app.edit_target = EditTarget::Condition;
    app.open_edit();
    match app.ui.edit {
        Some(Edit::Condition {
            segment, offset, ..
        }) => {
            assert_eq!((segment, offset), (0x1000, 0x0110));
        }
        ref other => panic!("the edit is not a condition prompt: {other:?}"),
    }
}
