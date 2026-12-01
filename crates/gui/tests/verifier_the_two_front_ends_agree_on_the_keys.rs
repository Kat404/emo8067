//! The two front ends agree on the keys.
//!
//! S9 (the GUI's actions mirror the TUI's) and S6 (the GUI keeps the
//! TUI's keyboard shortcuts as well).
//!
//! The TUI and the GUI are two front ends of one debugger, so the keys
//! they take are the same keys and they do the same thing. The TUI's
//! keymap lives in the TUI's crate and the GUI's in the GUI's, so the
//! probe reads both and compares them.

use std::path::Path;

/// The TUI's own source.
fn tui() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tui/src/app.rs");
    std::fs::read_to_string(&path).expect("the TUI's source is there")
}

/// The GUI's own source.
fn gui() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/app.rs");
    std::fs::read_to_string(&path).expect("the GUI's source is there")
}

/// The lines that follow the one that holds the needle.
///
/// The needle is looked for in the arm of the match that binds it: an arm
/// is a line that holds the key and an arrow, and the arm is what says
/// what the key does.
fn after(text: &str, needle: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut chosen = None;
    for (index, line) in lines.iter().enumerate() {
        if !line.contains(needle) {
            continue;
        }
        if line.contains("=>") {
            chosen = Some(index);
            break;
        }
        if chosen.is_none() {
            chosen = Some(index);
        }
    }
    let Some(index) = chosen else {
        panic!("{needle} is nowhere in the source");
    };
    lines[index..]
        .iter()
        .take(4)
        .copied()
        .collect::<Vec<&str>>()
        .join("\n")
}

/// The keys the two front ends take, and the action each of them does.
///
/// The GUI's key and the TUI's key are spelled the way each of them
/// spells it, and the action is the one both of them call.
const KEYS: [(&str, &str, &str); 8] = [
    (
        "egui::Key::F5",
        "KeyCode::F(5)",
        "run_to_the_next_breakpoint",
    ),
    ("egui::Key::F6", "KeyCode::F(6)", "step_back"),
    ("egui::Key::F7", "KeyCode::F(7)", "step_over"),
    ("egui::Key::F8", "KeyCode::F(8)", "step"),
    ("egui::Key::F9", "KeyCode::F(9)", "toggle_breakpoint"),
    ("egui::Key::W", "KeyCode::Char('w')", "toggle_watchpoint"),
    ("egui::Key::E", "KeyCode::Char('e')", "open_edit"),
    ("egui::Key::G", "KeyCode::Char('g')", "open_goto"),
];

/// Every key the two front ends take does the same thing in both.
#[test]
fn the_two_front_ends_take_the_same_keys_and_do_the_same_with_them() {
    let gui = gui();
    let tui = tui();
    for (gui_key, tui_key, action) in KEYS {
        let gui_arm = after(&gui, gui_key);
        assert!(
            gui_arm.contains(action),
            "the GUI's {gui_key} does {action}: {gui_arm}"
        );
        let tui_arm = after(&tui, tui_key);
        assert!(
            tui_arm.contains(action),
            "the TUI's {tui_key} does {action}: {tui_arm}"
        );
    }
}

/// The guest's screen is the GUI's own action, and the TUI's own too.
///
/// The TUI's `x` opens and closes the guest's screen. The GUI's screen is
/// a window of egui's own, and its close button closes it: the GUI's `x`
/// opens it again.
#[test]
fn the_guest_s_screen_is_an_action_of_both_front_ends() {
    let gui = gui();
    let tui = tui();
    assert!(
        after(&gui, "egui::Key::X").contains("open_screen_window"),
        "the GUI's X opens the guest's screen"
    );
    assert!(
        after(&tui, "KeyCode::Char('x')").contains("toggle_screen"),
        "and the TUI's x opens and closes it"
    );
}
