//! The verifier's own probes for the TUI's half of the keyboard unit:
//! S18 (the host injects the keys) and S21 (the help moves with it).

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use emo8067_core::regs::Seg;
use emo8067_tui::app::App;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// The counter that tells the directories of one run apart.
static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// The segment the BIOS data area lives in.
const DATA: u16 = 0x0040;

/// A directory of this run's own, and the guard that takes it away again.
struct Directory {
    path: PathBuf,
}

impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// A directory of this run's own.
fn directory(name: &str) -> Directory {
    let path = std::env::temp_dir().join(format!(
        "emo8067-tui-verify-{}-{}-{name}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed),
    ));
    std::fs::create_dir(&path).expect("the directory");
    Directory { path }
}

/// The app, with that program of the test's own words open.
fn app_of(name: &str, source: &str) -> App {
    let dir = directory(name);
    let path = dir.path.join("program.asm");
    std::fs::write(&path, source).expect("the program");
    App::new(Some(path.to_string_lossy().to_string())).expect("the program loads")
}

/// The keys, one at a time.
fn press(app: &mut App, keys: &[KeyCode]) {
    for key in keys {
        app.key(KeyEvent::new(*key, KeyModifiers::NONE));
    }
}

/// The ASCII character and the scan code of the keystroke at the head of
/// the guest's keyboard buffer.
///
/// The head holds the absolute offset of the entry to read.
fn at_head(app: &App) -> (u8, u8) {
    let head = app.cpu.mem.read_u16(DATA, 0x001A);
    (
        app.cpu.mem.read_u8(DATA, head),
        app.cpu.mem.read_u8(DATA, head + 1),
    )
}

/// A machine that is asking for a key: it ran into `INT 16h` and the
/// keyboard's service is waiting at its own entry with nothing in the
/// buffer. That is the only state a key is forwarded in.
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

/// S18 - a key the TUI does not bind is the guest's while the guest is
/// asking for one, and it carries the IBM's set 1 scan code.
#[test]
fn s18_an_unbound_key_is_the_guests() {
    let mut app = asking("unbound");
    press(&mut app, &[KeyCode::Char('a')]);
    assert_eq!(app.cpu.keys_waiting(), 1, "the key reached the guest");
    assert_eq!(
        at_head(&app),
        (b'a', 0x1E),
        "and it carries the set 1 scan code of 'a'"
    );
}

/// S18 - a key the TUI binds to a debugger command is the debugger's, and
/// it does not reach the guest: not even while the guest is asking for one.
#[test]
fn s18_a_bound_key_is_the_debuggers() {
    let mut app = asking("bound");
    press(&mut app, &[KeyCode::Char('?')]);
    assert!(app.help, "the help is up");
    assert_eq!(
        app.cpu.keys_waiting(),
        0,
        "and the key did not reach the guest"
    );
    press(&mut app, &[KeyCode::Char('?')]);
    assert!(!app.help, "and the help closes again");
    press(&mut app, &[KeyCode::Char('x')]);
    assert!(app.screen_open, "the guest's screen took the terminal over");
    assert_eq!(
        app.cpu.keys_waiting(),
        0,
        "and the bound key did not reach the guest either"
    );
}

/// S18 - in the takeover the keys go to the guest that is asking for one:
/// the arrows are the guest's most wanted key, and the corpus reads 48h,
/// 4Bh, 4Dh and 50h.
#[test]
fn s18_in_the_takeover_the_keys_go_to_the_guest() {
    for (key, scan) in [
        (KeyCode::Up, 0x48),
        (KeyCode::Left, 0x4B),
        (KeyCode::Right, 0x4D),
        (KeyCode::Down, 0x50),
    ] {
        let mut app = asking(&format!("takeover-{scan:02X}"));
        press(&mut app, &[KeyCode::Char('x')]);
        assert!(app.screen_open, "the takeover is open");
        press(&mut app, &[key]);
        assert_eq!(app.cpu.keys_waiting(), 1, "the arrow reached the guest");
        assert_eq!(
            at_head(&app),
            (0, scan),
            "and it carries the set 1 scan code of the arrow"
        );
    }

    // And a key the TUI does not bind reaches the guest once, and not
    // twice.
    let mut app = asking("takeover-z");
    press(&mut app, &[KeyCode::Char('x')]);
    press(&mut app, &[KeyCode::Char('z')]);
    assert_eq!(
        app.cpu.keys_waiting(),
        1,
        "the key reached the guest's keyboard once"
    );
}

/// S18 - the quit keys: `q` quits outside the takeover and is the guest's
/// inside it, and `Ctrl-C` quits in every mode and never reaches the guest.
#[test]
fn s18_q_quits_outside_the_takeover_and_is_the_guests_inside_it() {
    let mut app = app_of("quit", "org 100h\nhlt\n");
    press(&mut app, &[KeyCode::Char('q')]);
    assert!(app.quit, "the user asked to quit");
    assert_eq!(
        app.cpu.keys_waiting(),
        0,
        "and the quit key did not reach the guest"
    );

    // In the takeover `q` is the guest's key: a guest reading a line of
    // text needs that letter, and `Ctrl-C` is the way out.
    let mut app = asking("quit-takeover");
    press(&mut app, &[KeyCode::Char('x')]);
    assert!(app.screen_open, "the takeover is open");
    press(&mut app, &[KeyCode::Char('q')]);
    assert!(!app.quit, "and q does not quit in the takeover");
    assert_eq!(app.cpu.keys_waiting(), 1, "it is the guest's key");
    assert_eq!(
        at_head(&app),
        (b'q', 0x10),
        "and it carries the set 1 scan code of 'q'"
    );
    app.key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert!(app.quit, "the user asked to quit with Ctrl-C");
    assert_eq!(
        app.cpu.keys_waiting(),
        1,
        "and the quit key did not reach the guest either"
    );
}

/// S18 - in the takeover `:` is the guest's key: the console is not opened
/// there, and closing the takeover is how the console is reached.
#[test]
fn s18_in_the_takeover_the_console_key_is_the_guests() {
    let mut app = asking("takeover-console");
    press(&mut app, &[KeyCode::Char('x')]);
    assert!(app.screen_open, "the takeover is open");

    press(&mut app, &[KeyCode::Char(':')]);
    assert!(
        !app.console_open,
        "the console does not open in the takeover"
    );
    assert_eq!(app.cpu.keys_waiting(), 1, "the key is the guest's");
    assert_eq!(
        at_head(&app),
        (b':', 0x27),
        "and it carries the set 1 scan code of ':'"
    );

    // And closing the takeover gives the console back.
    press(&mut app, &[KeyCode::Char('x')]);
    assert!(!app.screen_open, "the takeover is closed");
    press(&mut app, &[KeyCode::Char(':')]);
    assert!(app.console_open, "and the console opens outside it");
}

/// S18 - the takeover keeps the debugger's own keys: the tree's own
/// behaviour, which this unit does not change.
#[test]
fn s18_the_debugger_keys_keep_working_in_the_takeover() {
    let mut app = app_of("keep-working", "org 100h\nhlt\n");
    press(&mut app, &[KeyCode::Char('x')]);
    assert!(app.screen_open, "the takeover is open");

    press(&mut app, &[KeyCode::F(8)]);
    assert_eq!(app.steps, 1, "F8 still steps the machine");
    press(&mut app, &[KeyCode::Char('?')]);
    assert!(app.help, "and ? is still the help");
    press(&mut app, &[KeyCode::Char('?')]);

    press(&mut app, &[KeyCode::Char('x')]);
    assert!(!app.screen_open, "and x closes the takeover again");
}

/// S21 - in the takeover the keys that run the machine are the debugger's:
/// they act on the machine and write nothing into the guest's buffer, so
/// the journal keeps its records and `F6` rewinds again and again.
#[test]
fn s21_the_takeover_does_not_forward_the_keys_that_run_the_machine() {
    let mut app = app_of("exec-keys", "org 100h\nnop\nnop\nhlt\n");
    press(&mut app, &[KeyCode::Char('x')]);
    assert!(app.screen_open, "the takeover is open");

    press(&mut app, &[KeyCode::F(8)]);
    assert_eq!(app.steps, 1, "F8 steps the machine");
    assert_eq!(app.cpu.keys_waiting(), 0, "and writes no keystroke");
    press(&mut app, &[KeyCode::F(7)]);
    assert_eq!(app.steps, 2, "F7 steps over");
    assert_eq!(app.cpu.keys_waiting(), 0, "and writes no keystroke");

    // The journal kept its records: the rewinds undo the steps, one after
    // the other, with the takeover open.
    press(&mut app, &[KeyCode::F(6)]);
    assert_eq!(app.steps, 1, "the first rewind took the last step back");
    assert_eq!(app.status, None, "and it was not refused");
    press(&mut app, &[KeyCode::F(6)]);
    assert_eq!(app.steps, 0, "and the second took the one before it");
    assert_eq!(app.cpu.keys_waiting(), 0, "and no keystroke was written");

    // `F5` runs to the next breakpoint — the program's `HLT` — and writes
    // nothing either.
    press(&mut app, &[KeyCode::F(5)]);
    assert!(app.finished, "F5 ran the program to its halt");
    assert_eq!(app.cpu.keys_waiting(), 0, "and wrote no keystroke");
}

/// S21 - the help says which keys reach the guest.
#[test]
fn s21_the_help_says_the_keys_go_to_the_guest() {
    assert!(
        emo8067_tui::ui::KEYS
            .iter()
            .any(|line| line.contains("the guest's screen") && line.contains("keys")),
        "the help says the keys go to the guest: {:?}",
        emo8067_tui::ui::KEYS
    );
}

/// S18 - a key the set has no code for is not a keystroke: it reaches the
/// guest nowhere, and the guest's buffer stays as it was.
#[test]
fn s18_a_key_the_set_has_no_code_for_is_not_a_keystroke() {
    let mut app = app_of("no-code", "org 100h\nhlt\n");
    press(&mut app, &[KeyCode::CapsLock]);
    assert_eq!(
        app.cpu.keys_waiting(),
        0,
        "the guest's buffer is empty: an unnamed key is not a keystroke"
    );
}

/// S18 - a key typed while the guest is not asking for one does not reach
/// the guest: it would wait in the buffer until the guest's next `INT
/// 16h`, and the user typed it to browse the listing. The machine asks
/// only when it sits at the keyboard's own entry with nothing waiting, so
/// a step is not enough to make it ask.
#[test]
fn s18_a_key_typed_while_the_guest_is_not_asking_does_not_reach_it() {
    let mut app = app_of("not-asking", "org 100h\nmov ah, 0\nint 16h\nhlt\n");
    press(&mut app, &[KeyCode::Char('a')]);
    assert_eq!(
        app.cpu.keys_waiting(),
        0,
        "the guest has not run: the key is not its own"
    );
    press(&mut app, &[KeyCode::F(8)]);
    assert_eq!(app.steps, 1, "the guest ran its first instruction");
    press(&mut app, &[KeyCode::Char('a')]);
    assert_eq!(
        app.cpu.keys_waiting(),
        0,
        "and it is not asking for a key yet: the key is still not its own"
    );

    // The machine asks once it is at the keyboard's entry with nothing
    // waiting, and then the key is its own.
    press(&mut app, &[KeyCode::F(8)]);
    assert_eq!(app.cpu.regs.ip, 0x01C0, "the machine is at the entry");
    press(&mut app, &[KeyCode::Char('a')]);
    assert_eq!(app.cpu.keys_waiting(), 1, "and now the key reaches it");
    assert_eq!(
        at_head(&app),
        (b'a', 0x1E),
        "with the set 1 scan code of 'a'"
    );
}

/// S18 - the guest is asking for one key at a time: a key typed while a
/// key is already waiting does not reach the buffer, for the guest is not
/// asking any more.
#[test]
fn s18_a_key_typed_while_a_key_is_waiting_does_not_reach_the_guest() {
    let mut app = asking("one-at-a-time");
    press(&mut app, &[KeyCode::Char('a')]);
    assert_eq!(app.cpu.keys_waiting(), 1, "the first key is the guest's");
    press(&mut app, &[KeyCode::Char('z')]);
    assert_eq!(
        app.cpu.keys_waiting(),
        1,
        "and the second one is not: the guest is not asking"
    );
    assert_eq!(at_head(&app), (b'a', 0x1E), "the first key is still there");
}
