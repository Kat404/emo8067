//! The guest's keys take the BIOS's own door.
//!
//! S9: the guest's keys reach the guest through the BIOS's own `push_key`
//! door — the same one the TUI uses — and not by writing the machine's
//! memory. The probe reads the BIOS's own data area and nothing else:
//! the head and the tail the BIOS keeps, the ring the BIOS owns, and the
//! pair the guest's `INT 16h` reads.
//!
//! The door is proved three ways: the keystroke lands in the ring the
//! BIOS keeps, the tail moves past it (a hand-written buffer would not
//! move it), and the guest's own `INT 16h` reads the pair back.

use std::path::PathBuf;

use emo8067_core::regs::Reg8;
use emo8067_gui::app::App;
use emo8067_gui::ui::window;

/// The segment the BIOS data area lives in.
const DATA: u16 = 0x0040;

/// The offset of the keyboard buffer's head: the entry to read.
const HEAD: u16 = 0x001A;

/// The offset of the keyboard buffer's tail: the entry to write.
const TAIL: u16 = 0x001C;

/// The offset of the keyboard buffer's first entry: the ring's start.
const BUFFER: u16 = 0x001E;

/// The offset of the keyboard buffer's size word: the ring's own size.
const SIZE: u16 = 0x0030;

/// The app, with an empty machine.
fn app() -> App {
    App::new(None).expect("the machine is empty")
}

/// The app, with a program of the probe's own words open.
fn app_with(name: &str, source: &str) -> App {
    let directory = std::env::temp_dir().join(format!("emo8067-tui-t5c-door-{name}"));
    std::fs::create_dir_all(&directory).expect("the directory");
    let path: PathBuf = directory.join("program.asm");
    std::fs::write(&path, source).expect("the program");
    let app = App::new(Some(path.to_string_lossy().to_string())).expect("the program loads");
    let _ = std::fs::remove_dir_all(&directory);
    app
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

/// Run a frame with the given events, the way the window's own loop does.
fn press(app: &mut App, events: Vec<egui::Event>) {
    let ctx = egui::Context::default();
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
    let output = ctx.run_ui(raw, |ui| {
        <App as eframe::App>::logic(app, ui.ctx(), &mut frame);
        window(ui, app);
    });
    output.drop_without_applying_deltas();
}

/// The whole of one segment, as bytes: the probe's own snapshot.
///
/// The two segments the probe reads are the physical `0x0000`-`0xFFFF` and
/// the physical `0x10000`-`0x1FFFF`: they do not overlap, and the BIOS's
/// data area (the physical `0x0400`) is inside the first.
fn bytes_of_segment(app: &App, segment: u16) -> Vec<u8> {
    (0..0x1_0000u32)
        .map(|offset| app.debugger.cpu.mem.read_u8(segment, offset as u16))
        .collect()
}

/// The physical address of a `segment:offset` pair.
fn physical(segment: u16, offset: u16) -> u32 {
    ((u32::from(segment) << 4) + u32::from(offset)) & 0xF_FFFF
}

/// The keystroke is in the BIOS's own buffer, and the BIOS's own tail moved.
#[test]
fn the_keystroke_is_in_the_bios_s_buffer_and_the_tail_moved() {
    let mut app = app();

    // The BIOS's own ring: the size word says how big it is, and the head
    // and the tail say where it starts and where it ends.
    assert_eq!(
        app.debugger.cpu.mem.read_u16(DATA, SIZE),
        0x0012,
        "the BIOS's own size word says how big the ring is"
    );
    assert_eq!(
        app.debugger.cpu.mem.read_u16(DATA, HEAD),
        BUFFER,
        "and the head starts at the ring's first entry"
    );
    assert_eq!(
        app.debugger.cpu.mem.read_u16(DATA, TAIL),
        BUFFER,
        "and the tail is there too"
    );

    press(&mut app, vec![key(egui::Key::Enter)]);

    assert_eq!(
        app.debugger.cpu.mem.read_u8(DATA, BUFFER),
        b'\r',
        "the character is in the buffer the BIOS keeps"
    );
    assert_eq!(
        app.debugger.cpu.mem.read_u8(DATA, BUFFER + 1),
        0x1C,
        "and the scan code is the second byte"
    );
    assert_eq!(
        app.debugger.cpu.mem.read_u16(DATA, TAIL),
        BUFFER + 2,
        "and the door moved the tail: a buffer written by hand would not"
    );
    assert_eq!(
        app.debugger.cpu.mem.read_u16(DATA, HEAD),
        BUFFER,
        "and the head did not move: the guest has not read it yet"
    );
    assert_eq!(
        app.debugger.cpu.keys_waiting(),
        1,
        "and the BIOS says one keystroke is waiting"
    );
}

/// The door touches the BIOS's ring and nothing else in the machine.
///
/// A keystroke that was faked by writing the machine's memory would leave
/// a mark somewhere else: the probe reads the machine's memory before and
/// after and asks which physical bytes moved. The answer is the BIOS's
/// own ring: the tail's byte and the two bytes of the entry.
#[test]
fn the_door_touches_the_bios_s_ring_and_nothing_else() {
    let mut app = app();
    // The physical `0x0000`-`0xFFFF` (the BIOS's data area is at the
    // physical `0x0400`) and the physical `0x10000`-`0x1FFFF`.
    let segments = [0x0000u16, 0x1000u16];
    let before: Vec<Vec<u8>> = segments
        .iter()
        .map(|segment| bytes_of_segment(&app, *segment))
        .collect();

    press(&mut app, vec![key(egui::Key::Enter)]);

    let after: Vec<Vec<u8>> = segments
        .iter()
        .map(|segment| bytes_of_segment(&app, *segment))
        .collect();
    let mut moved: Vec<u32> = Vec::new();
    for (index, segment) in segments.iter().enumerate() {
        for offset in 0..0x10000usize {
            if before[index][offset] != after[index][offset] {
                moved.push(physical(*segment, offset as u16));
            }
        }
    }
    assert_eq!(
        moved,
        vec![
            physical(DATA, TAIL),
            physical(DATA, BUFFER),
            physical(DATA, BUFFER + 1)
        ],
        "only the tail and the entry moved, and they are the BIOS's own"
    );
}

/// The guest reads the keystroke the door put in.
///
/// The guest's own `INT 16h` reads the pair the door wrote: the scan code
/// in `AH` and the character in `AL`.
#[test]
fn the_guest_reads_the_keystroke_the_door_put_in() {
    let mut app = app_with("read", "org 100h\nint 16h\nhlt\n");

    press(&mut app, vec![key(egui::Key::Enter)]);
    for _ in 0..4 {
        app.step();
    }

    assert_eq!(
        app.debugger.cpu.regs.byte(Reg8::Ah),
        0x1C,
        "AH is the scan code the door put in"
    );
    assert_eq!(
        app.debugger.cpu.regs.byte(Reg8::Al),
        b'\r',
        "and AL is the character the guest reads"
    );
}

/// The ring is the BIOS's own, and it wraps.
///
/// Nine slots and one of them stays free: eight keystrokes fit and the
/// ninth is dropped, and the tail comes back to the head.
#[test]
fn the_ring_is_the_bios_s_own_and_it_wraps() {
    let mut app = app();

    for _ in 0..8 {
        press(&mut app, vec![key(egui::Key::Enter)]);
    }
    assert_eq!(
        app.debugger.cpu.keys_waiting(),
        8,
        "eight keystrokes fit in the ring"
    );
    assert_eq!(
        app.debugger.cpu.mem.read_u16(DATA, TAIL),
        BUFFER + 16,
        "and the tail is at the last entry"
    );

    press(&mut app, vec![key(egui::Key::Enter)]);
    assert_eq!(
        app.debugger.cpu.keys_waiting(),
        8,
        "and the ninth is dropped: the ring is full"
    );
    assert_eq!(
        app.debugger.cpu.mem.read_u16(DATA, TAIL),
        BUFFER + 16,
        "and the tail did not move"
    );
}

/// The GUI writes the machine's memory nowhere.
///
/// The door is the BIOS's, and the GUI's own source holds no write of the
/// machine's memory at all: the probe reads the crate's source and says so.
#[test]
fn the_gui_writes_the_machines_memory_nowhere() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sources: Vec<(String, String)> = std::fs::read_dir(&directory)
        .expect("the GUI's source is there")
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.extension().and_then(|extension| extension.to_str()) != Some("rs") {
                return None;
            }
            let name = path.file_name()?.to_string_lossy().to_string();
            let text = std::fs::read_to_string(&path).ok()?;
            Some((name, text))
        })
        .collect();
    sources.sort();
    for (name, text) in sources {
        for needle in [
            "mem.read_u8",
            "mem.write_u8",
            "mem.read_u16",
            "mem.write_u16",
            "write_u8(",
            "write_u16(",
            "set_data",
        ] {
            assert!(
                !text.contains(needle),
                "{name} writes the machine's memory: it holds `{needle}`"
            );
        }
    }
}
