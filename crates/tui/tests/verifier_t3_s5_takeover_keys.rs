//! The verifier's own probes for T3 / S5 advisories 1 and 2: which keys the
//! takeover gives the guest, which still quit, and that nothing is doubled.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use emo8067_core::regs::Seg;
use emo8067_tui::app::App;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

const DATA: u16 = 0x0040;

struct Directory {
    path: PathBuf,
}

impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn directory(name: &str) -> Directory {
    let path = std::env::temp_dir().join(format!(
        "emo8067-tui-vt3-{}-{}-{name}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed),
    ));
    std::fs::create_dir(&path).expect("the directory");
    Directory { path }
}

fn app_of(name: &str, source: &str) -> App {
    let dir = directory(name);
    let path = dir.path.join("program.asm");
    std::fs::write(&path, source).expect("the program");
    App::new(Some(path.to_string_lossy().to_string())).expect("the program loads")
}

fn press(app: &mut App, keys: &[KeyCode]) {
    for key in keys {
        app.key(KeyEvent::new(*key, KeyModifiers::NONE));
    }
}

fn at_head(app: &App) -> (u8, u8) {
    let head = app.cpu.mem.read_u16(DATA, 0x001A);
    (
        app.cpu.mem.read_u8(DATA, head),
        app.cpu.mem.read_u8(DATA, head + 1),
    )
}

/// A machine that is asking for a key, so it takes keys.
fn asking(name: &str) -> App {
    let mut app = app_of(name, "org 100h\nmov ah, 0\nint 16h\nhlt\n");
    press(&mut app, &[KeyCode::F(8), KeyCode::F(8)]);
    assert_eq!(
        app.cpu.regs.segment(Seg::Cs),
        0xF400,
        "the machine is in the BIOS's own segment"
    );
    assert_eq!(app.cpu.regs.ip, 0x01C0, "at the keyboard's own entry");
    assert_eq!(app.cpu.keys_waiting(), 0, "and nothing is waiting");
    app
}

#[test]
fn vt3_q_reaches_the_guest_once_in_the_takeover() {
    let mut app = asking("q");
    press(&mut app, &[KeyCode::Char('x')]);
    assert!(app.screen_open, "the takeover is open");
    press(&mut app, &[KeyCode::Char('q')]);
    assert!(!app.quit, "q does not quit in the takeover");
    assert_eq!(app.cpu.keys_waiting(), 1, "it reached the guest once");
    assert_eq!(at_head(&app), (b'q', 0x10), "with the set 1 code of q");
}

#[test]
fn vt3_colon_reaches_the_guest_once_in_the_takeover() {
    let mut app = asking("colon");
    press(&mut app, &[KeyCode::Char('x')]);
    assert!(app.screen_open, "the takeover is open");
    press(&mut app, &[KeyCode::Char(':')]);
    assert!(!app.console_open, "the console does not open");
    assert_eq!(app.cpu.keys_waiting(), 1, "the key reached the guest once");
    assert_eq!(at_head(&app), (b':', 0x27), "with the set 1 code of :");
}

#[test]
fn vt3_ctrl_c_quits_in_the_takeover_and_never_reaches_the_guest() {
    let mut app = asking("ctrl-c");
    press(&mut app, &[KeyCode::Char('x')]);
    assert!(app.screen_open, "the takeover is open");
    app.key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert!(app.quit, "Ctrl-C quits");
    assert_eq!(app.cpu.keys_waiting(), 0, "and never reaches the guest");
}

#[test]
fn vt3_outside_the_takeover_q_quits_and_colon_opens_the_console() {
    let mut app = asking("outside-q");
    press(&mut app, &[KeyCode::Char('q')]);
    assert!(app.quit, "q quits outside the takeover");
    assert_eq!(app.cpu.keys_waiting(), 0, "and never reaches the guest");

    let mut app = asking("outside-colon");
    press(&mut app, &[KeyCode::Char(':')]);
    assert!(app.console_open, ": opens the console outside it");
    assert_eq!(app.cpu.keys_waiting(), 0, "and never reaches the guest");
}

#[test]
fn vt3_no_key_both_quits_and_reaches_the_guest_and_none_is_doubled() {
    let keys = [
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char(':'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::F(8), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Up, KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
    ];
    for takeover in [false, true] {
        for (n, key) in keys.iter().enumerate() {
            let mut app = asking(&format!("matrix-{takeover}-{n}"));
            if takeover {
                press(&mut app, &[KeyCode::Char('x')]);
                assert!(app.screen_open);
            }
            let before = app.cpu.keys_waiting();
            let quit_before = app.quit;
            app.key(*key);
            let after = app.cpu.keys_waiting();
            assert!(
                !(app.quit && after > before),
                "takeover={takeover} {key:?} both quit and reached the guest"
            );
            assert!(
                after - before <= 1,
                "takeover={takeover} {key:?} reached the guest {} times",
                after - before
            );
            assert!(!quit_before, "the app starts unquit");
        }
    }
}

#[test]
fn vt3_the_debugger_keys_still_act_in_the_takeover() {
    let mut app = asking("debugger-keys");
    press(&mut app, &[KeyCode::Char('x')]);
    assert!(app.screen_open, "the takeover is open");

    press(&mut app, &[KeyCode::F(8)]);
    assert_eq!(app.steps, 3, "F8 still steps the machine");
    assert_eq!(
        app.cpu.keys_waiting(),
        0,
        "and the key that runs the machine is not forwarded"
    );
    press(&mut app, &[KeyCode::Char('?')]);
    assert!(app.help, "? is still the help");
    press(&mut app, &[KeyCode::Char('?')]);
    assert!(!app.help, "and closes it again");
    // Only one window holds the screen: `b` opens the conditions and the
    // takeover gives way, and `x` opens the takeover again.
    press(&mut app, &[KeyCode::Char('b')]);
    assert!(app.conditions_open, "b still opens the conditions");
    assert!(!app.screen_open, "and the takeover gives way to them");
    press(&mut app, &[KeyCode::Char('x')]);
    assert!(app.screen_open, "and x opens the takeover again");
    press(&mut app, &[KeyCode::Char('x')]);
    assert!(!app.screen_open, "and closes it");
}

#[test]
fn vt3_q_in_the_takeover_of_a_machine_that_takes_no_keys_neither_quits_nor_arrives() {
    // The machine has not started: S3 says it takes no keys.
    let mut app = app_of("not-started", "org 100h\nnop\nhlt\n");
    press(&mut app, &[KeyCode::Char('x')]);
    assert!(app.screen_open, "the takeover is open");
    press(&mut app, &[KeyCode::Char('q')]);
    assert!(!app.quit, "q does not quit");
    assert_eq!(app.cpu.keys_waiting(), 0, "and does not reach the guest");

    // And a machine that has stopped for good.
    let mut app = app_of("halted", "org 100h\nhlt\n");
    press(&mut app, &[KeyCode::F(8)]);
    assert!(app.finished, "the machine halted");
    press(&mut app, &[KeyCode::Char('x')]);
    press(&mut app, &[KeyCode::Char('q')]);
    assert!(!app.quit, "q does not quit");
    assert_eq!(app.cpu.keys_waiting(), 0, "and does not reach the guest");
}

#[test]
fn vt3_closing_the_takeover_also_delivers_its_key_to_a_guest_that_is_asking() {
    // The documented route to the console is closing the takeover with `x`
    // or `Esc`; both keys are also the guest's while the takeover is open
    // and the guest is asking for one.
    for key in [KeyCode::Char('x'), KeyCode::Esc] {
        let mut app = asking("closing");
        press(&mut app, &[KeyCode::Char('x')]);
        assert!(app.screen_open);
        press(&mut app, &[key]);
        assert!(!app.screen_open, "{key:?} closed the takeover");
        assert_eq!(
            app.cpu.keys_waiting(),
            1,
            "{key:?} also reached the guest that is asking once"
        );
    }
}
