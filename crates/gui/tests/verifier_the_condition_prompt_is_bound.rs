//! S11 — the GUI's condition prompt is bound to the selected breakpoint.
//!
//! A watchpoint has no condition prompt; the prompt edits the breakpoint
//! it was opened on, even when two breakpoints share its address; and the
//! row preview stays scoped to that breakpoint.

use emo8067_debug::breakpoints::Access;
use emo8067_gui::app::{App, EditTarget};
use emo8067_gui::ui::condition_rows;

#[test]
fn the_row_preview_stays_on_the_selected_breakpoint() {
    let mut app = App::new(None).expect("the machine is empty");
    app.breakpoints
        .add(0x1000, 0x0100, Some("AX"))
        .expect("the first breakpoint is added");
    app.breakpoints
        .add(0x1000, 0x0100, Some("BX"))
        .expect("the second breakpoint is added");
    let mut edit = app
        .condition_edit_at(1)
        .expect("the second breakpoint is editable");
    edit.text_mut().push_str("CX");
    app.ui.edit = Some(edit);

    let rows = condition_rows(&app.breakpoints.listing(), &app.ui);
    assert_eq!(rows[0].detail, "AX", "the first row keeps its own text");
    assert_eq!(rows[1].detail, "CX", "the selected row shows the prompt");
}

#[test]
fn a_replaced_breakpoint_or_watchpoint_does_not_show_the_old_prompt() {
    let mut app = App::new(None).expect("the machine is empty");
    app.breakpoints
        .add(0x1000, 0x0100, Some("AX"))
        .expect("the breakpoint is added");
    let mut edit = app
        .condition_edit_at(0)
        .expect("the breakpoint is editable");
    edit.text_mut().push_str("CX");
    app.ui.edit = Some(edit);

    app.breakpoints
        .remove(0x1000, 0x0100)
        .expect("the breakpoint is removed");
    app.breakpoints
        .add(0x1000, 0x0100, None)
        .expect("a replacement is added");
    app.breakpoints.watch(0x1000, 0x0100, Access::Write);

    let rows = condition_rows(&app.breakpoints.listing(), &app.ui);
    assert_eq!(
        rows[0].detail, "no condition",
        "the replacement breakpoint shows its own condition"
    );
    assert_eq!(
        rows[1].detail, "write",
        "and the watchpoint at the address does not show the prompt"
    );
    assert!(
        rows.iter().all(|row| row.detail != "CX"),
        "no row shows the old prompt's text"
    );
}

#[test]
fn opening_a_condition_prompt_on_a_watchpoint_is_refused() {
    let mut app = App::new(None).expect("the machine is empty");
    app.breakpoints.watch(0x1000, 0x0200, Access::Write);
    app.ui.condition_cursor = 0;
    app.edit_target = EditTarget::Condition;

    app.open_edit();

    assert!(app.ui.edit.is_none(), "no condition prompt opens");
    assert_eq!(app.status.as_deref(), Some("no breakpoint there"));
}
