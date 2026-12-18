//! The TUI's keys are the baseline's keys.
//!
//! S9 and S12: the TUI's behaviour must not change. The probe drives the
//! TUI's own key path and writes down what the guest's keyboard holds, so
//! the same file can be produced by the baseline's tree and by the changed
//! one and compared byte for byte.
//!
//! The file is a probe, not a verdict: it prints what it saw, and the
//! comparison is the reader's.

use std::path::PathBuf;

use emo8067_tui::app::App;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// The segment the BIOS data area lives in.
const DATA: u16 = 0x0040;

/// The app, with a program of the probe's own words open.
fn app_of(name: &str) -> App {
    let directory = std::env::temp_dir().join(format!("emo8067-tui-t5c-{name}"));
    std::fs::create_dir_all(&directory).expect("the directory");
    let path: PathBuf = directory.join("program.asm");
    std::fs::write(&path, "org 100h\nhlt\n").expect("the program");
    let app = App::new(Some(path.to_string_lossy().to_string())).expect("the program loads");
    let _ = std::fs::remove_dir_all(&directory);
    app
}

/// The keys, one at a time.
fn press(app: &mut App, keys: &[KeyCode]) {
    for key in keys {
        app.key(KeyEvent::new(*key, KeyModifiers::NONE));
    }
}

/// The whole of the BIOS's keyboard buffer, as one line of hex.
///
/// The head and the tail are the BIOS's own, and the ring is the BIOS's
/// own: the probe writes them all down so that a difference of a single
/// byte is visible.
fn state(app: &App) -> String {
    let mut line = format!(
        "head={:04X} tail={:04X} waiting={} ring=",
        app.cpu.mem.read_u16(DATA, 0x001A),
        app.cpu.mem.read_u16(DATA, 0x001C),
        app.cpu.keys_waiting()
    );
    for offset in 0x001Eu16..0x0030 {
        line.push_str(&format!("{:02X}", app.cpu.mem.read_u8(DATA, offset)));
    }
    line
}

/// The baseline's keyboard state: the probe's six values.
const BASELINE: &str = "head=001E tail=001E waiting=0 ring=000000000000000000000000000000000000";

/// The TUI's keys reach the guest the way they always did.
#[test]
fn the_tui_s_keys_are_the_baseline_s_keys() {
    // The keys the TUI does not bind: they are the guest's.
    let mut app = app_of("unbound");
    press(
        &mut app,
        &[
            KeyCode::Char('a'),
            KeyCode::Char('B'),
            KeyCode::Char('9'),
            KeyCode::Char(' '),
            KeyCode::Enter,
            KeyCode::Esc,
            KeyCode::Backspace,
            KeyCode::Tab,
            KeyCode::Up,
            KeyCode::Down,
            KeyCode::Left,
            KeyCode::Right,
            KeyCode::Home,
            KeyCode::End,
            KeyCode::PageUp,
            KeyCode::PageDown,
            KeyCode::Insert,
            KeyCode::Delete,
            KeyCode::F(1),
            KeyCode::F(5),
            KeyCode::F(10),
            KeyCode::F(11),
            KeyCode::F(12),
        ],
    );
    assert_eq!(state(&app), BASELINE, "unbound keys");

    // The keys the TUI binds: they are the debugger's, and they do not
    // reach the guest.
    let mut app = app_of("bound");
    press(
        &mut app,
        &[
            KeyCode::Char('w'),
            KeyCode::Char('e'),
            KeyCode::Char('g'),
            KeyCode::Char('1'),
            KeyCode::Char('5'),
            KeyCode::Char('b'),
            KeyCode::Char(':'),
        ],
    );
    assert_eq!(state(&app), BASELINE, "bound keys");

    // The takeover: the guest's screen took the terminal over, and the
    // keys go to the guest.
    let mut app = app_of("takeover");
    press(&mut app, &[KeyCode::Char('x')]);
    assert_eq!(state(&app), BASELINE, "takeover open");
    press(
        &mut app,
        &[
            KeyCode::Char('w'),
            KeyCode::Char('a'),
            KeyCode::Up,
            KeyCode::Enter,
        ],
    );
    assert_eq!(state(&app), BASELINE, "takeover keys");

    // The help: it takes every key but the one that closes it.
    let mut app = app_of("help");
    press(&mut app, &[KeyCode::Char('?')]);
    assert_eq!(state(&app), BASELINE, "help open");
    press(&mut app, &[KeyCode::Char('a')]);
    assert_eq!(state(&app), BASELINE, "help typed");
}
