//! The verifier's own layout probe.
//!
//! It measures, at three window sizes, whether each of the plan's eight
//! panels is painted inside its own clip rect, whether the memory window
//! still carries the model's whole 256-byte window eight to a row, and
//! whether a long console log squeezes the panels off the screen.

use emo8067_gui::app::App;
use emo8067_gui::ui::{memory_rows, window};

/// The eight panels the plan names.
const PANELS: [&str; 8] = [
    "disassembly",
    "registers",
    "flags",
    "memory",
    "stack",
    "conditions",
    "console",
    "source",
];

/// The thirteen registers and the nine flags.
const REGISTERS: [&str; 13] = [
    "AX", "BX", "CX", "DX", "SI", "DI", "BP", "SP", "CS", "DS", "ES", "SS", "IP",
];
const FLAGS: [&str; 9] = ["CF", "PF", "AF", "ZF", "SF", "TF", "OF", "IF", "DF"];

/// The size the window opens at, from the window's own options.
fn opening_size() -> (f32, f32) {
    let options = emo8067_gui::window::options(emo8067_gui::window::BACKENDS[0]);
    let size = options
        .viewport
        .inner_size
        .expect("the window opens at a size of its own");
    (size[0], size[1])
}

/// The shapes of a headless run at the given size.
fn run(app: &mut App, size: (f32, f32)) -> Vec<egui::epaint::ClippedShape> {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(size.0, size.1),
        )),
        predicted_dt: 1.0 / 60.0,
        ..egui::RawInput::default()
    };
    let mut shapes = Vec::new();
    for _ in 0..3 {
        let output = ctx.run_ui(input.clone(), |ui| window(ui, &mut *app));
        shapes = output.shapes.clone();
        output.drop_without_applying_deltas();
    }
    shapes
}

/// One painted label: its text, the rect it was painted in, and the clip
/// rect it was painted under.
#[derive(Clone, Debug)]
struct Painted {
    text: String,
    rect: egui::Rect,
    clip: egui::Rect,
}

/// Every text the run painted.
fn painted(shapes: &[egui::epaint::ClippedShape]) -> Vec<Painted> {
    shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => {
                let row = text.galley.rows.first()?;
                let origin = egui::pos2(text.pos.x, text.pos.y);
                Some(Painted {
                    text: text.galley.text().to_string(),
                    rect: row.rect().translate(origin.to_vec2()),
                    clip: clipped.clip_rect,
                })
            }
            _ => None,
        })
        .collect()
}

/// The label whose text begins with the given word.
fn find<'a>(labels: &'a [Painted], word: &str) -> Option<&'a Painted> {
    labels.iter().find(|label| label.text.starts_with(word))
}

/// Assert that a panel is painted and that its own clip rect keeps it.
fn assert_on_screen(labels: &[Painted], panel: &str, size: (f32, f32)) {
    let label = find(labels, panel)
        .unwrap_or_else(|| panic!("the {panel} panel is not painted at all, at {size:?}"));
    assert!(
        label.rect.width() > 0.0 && label.rect.height() > 0.0,
        "the {panel} panel is painted with no size: {:?}",
        label.rect
    );
    assert!(
        label.clip.intersects(label.rect),
        "the {panel} panel is painted at {:?} and its clip {:?} cuts it away, at {size:?}",
        label.rect,
        label.clip
    );
    assert!(
        label.clip.contains(label.rect.center()),
        "the {panel} panel's centre {:?} is outside its clip {:?}, at {size:?}",
        label.rect.center(),
        label.clip
    );
    let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(size.0, size.1));
    assert!(
        screen.contains(label.rect.center()),
        "the {panel} panel is painted at {:?}, outside the screen {screen:?}",
        label.rect
    );
}

/// Every panel is on the screen, at the window's real size and at two
/// others.
#[test]
fn every_panel_is_on_the_screen_at_three_sizes() {
    let mut app = App::new(None).expect("the machine is empty");
    app.breakpoints
        .add(0x0200, 0x0100, None)
        .expect("the breakpoint is added");
    app.console.text = "r".to_string();

    let opening = opening_size();
    assert_eq!(opening, (960.0, 640.0), "the window opens at 960x640");

    for size in [opening, (800.0, 600.0), (1400.0, 1000.0)] {
        let labels = painted(&run(&mut app, size));
        for panel in PANELS {
            assert_on_screen(&labels, panel, size);
        }
    }
}

/// A long console log does not squeeze the panels off the screen.
#[test]
fn a_long_console_log_does_not_hide_the_panels() {
    let mut app = App::new(None).expect("the machine is empty");
    app.breakpoints
        .add(0x0200, 0x0100, None)
        .expect("the breakpoint is added");
    app.console.output = (0..500)
        .map(|index| format!("line {index} of a very long log"))
        .collect();

    let opening = opening_size();
    for size in [opening, (800.0, 600.0), (1400.0, 1000.0)] {
        let labels = painted(&run(&mut app, size));
        for panel in ["disassembly", "stack", "conditions", "console", "source"] {
            assert_on_screen(&labels, panel, size);
        }
    }
}

/// The memory window is still the model's whole window: 256 bytes, eight
/// to a row, and the rows below the fold reachable by scrolling.
#[test]
fn the_memory_window_is_the_models_whole_window() {
    let app = App::new(None).expect("the machine is empty");
    assert_eq!(
        app.panels.memory.bytes.len(),
        256,
        "the model offers 256 bytes"
    );
    let rows = memory_rows(&app.panels, &app.ui, 8);
    assert_eq!(rows.len(), 32, "256 bytes eight to a row is 32 rows");
    for row in &rows {
        assert_eq!(row.bytes.len(), 8, "every row holds eight bytes");
    }
    let total: usize = rows.iter().map(|row| row.bytes.len()).sum();
    assert_eq!(total, 256, "the rows carry the whole window");
}

/// The rows under the fold are reachable: the wheel moves the memory
/// window's content.
#[test]
fn the_memory_window_scrolls_to_its_last_rows() {
    let mut app = App::new(None).expect("the machine is empty");
    let ctx = egui::Context::default();
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(opening_size().0, opening_size().1),
        )),
        predicted_dt: 1.0 / 60.0,
        ..egui::RawInput::default()
    };
    let mut first: Vec<String> = Vec::new();
    for frame in 0..4 {
        input.events = match frame {
            1 => vec![egui::Event::PointerMoved(egui::pos2(800.0, 120.0))],
            2 => vec![
                egui::Event::PointerMoved(egui::pos2(800.0, 120.0)),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -3000.0),
                    modifiers: egui::Modifiers::default(),
                    phase: egui::TouchPhase::Move,
                },
            ],
            _ => vec![egui::Event::PointerMoved(egui::pos2(800.0, 120.0))],
        };
        let output = ctx.run_ui(input.clone(), |ui| window(ui, &mut app));
        let mut addresses: Vec<String> = Vec::new();
        for clipped in &output.shapes {
            if let egui::Shape::Text(text) = &clipped.shape {
                let galley = text.galley.text();
                if galley.len() == 4
                    && galley.chars().all(|c| c.is_ascii_hexdigit())
                    && text.pos.x > 600.0
                    && u32::from_str_radix(galley, 16).is_ok_and(|value| value % 8 == 0)
                {
                    addresses.push(galley.to_string());
                }
            }
        }
        output.drop_without_applying_deltas();
        if frame == 0 {
            first = addresses.clone();
            assert_eq!(
                first.first().map(String::as_str),
                Some("0000"),
                "the memory window starts at the first byte: {first:?}"
            );
        }
        if frame == 3 {
            assert_ne!(
                first.first(),
                addresses.first(),
                "the wheel did not move the memory window: {addresses:?}"
            );
            assert!(
                addresses.iter().any(|address| address == "00F8"),
                "the last row of the window is reachable by scrolling: {addresses:?}"
            );
        }
    }
}

/// Twenty conditions in the listing all stay inside the right panel's
/// clip rect and are reachable by scrolling the stack-and-conditions area.
#[test]
fn twenty_conditions_are_inside_the_panel_and_reachable_by_scrolling() {
    let mut addresses: Vec<(u16, u16)> = Vec::new();
    for index in 0..10u16 {
        addresses.push((0x1000, 0x0100 + index * 2));
        addresses.push((0x2000, 0x0200 + index * 2));
    }
    let texts: Vec<String> = addresses
        .iter()
        .map(|(segment, offset)| format!("{segment:04X}:{offset:04X}"))
        .collect();

    for size in [(960.0, 640.0), (800.0, 600.0)] {
        let mut app = App::new(None).expect("the machine is empty");
        for index in 0..10u16 {
            app.breakpoints
                .add(0x1000, 0x0100 + index * 2, None)
                .expect("the breakpoint is added");
            app.breakpoints
                .watch(0x2000, 0x0200 + index * 2, emo8067_debug::Access::Write);
        }
        assert_eq!(app.breakpoints.listing().len(), 20);

        let ctx = egui::Context::default();
        let pointer = egui::pos2(size.0 - 10.0, 300.0);
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        for frame in 0..40 {
            let events = if frame == 0 {
                Vec::new()
            } else if frame % 2 == 0 {
                vec![
                    egui::Event::PointerMoved(pointer),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0.0, -120.0),
                        modifiers: egui::Modifiers::default(),
                        phase: egui::TouchPhase::Move,
                    },
                ]
            } else {
                vec![egui::Event::PointerMoved(pointer)]
            };
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::pos2(0.0, 0.0),
                    egui::vec2(size.0, size.1),
                )),
                predicted_dt: 1.0 / 60.0,
                events,
                ..egui::RawInput::default()
            };
            let mut shapes = Vec::new();
            for _ in 0..2 {
                let output = ctx.run_ui(input.clone(), |ui| window(ui, &mut app));
                shapes = output.shapes.clone();
                output.drop_without_applying_deltas();
            }
            let labels = painted(&shapes);
            for text in &texts {
                if let Some(label) = find(&labels, text)
                    && label.clip.contains(label.rect.center())
                {
                    seen.insert(text.clone());
                }
            }
        }
        assert_eq!(
            seen.len(),
            texts.len(),
            "not every condition was reachable at {size:?}: missing {:?}",
            texts
                .iter()
                .filter(|text| !seen.contains(*text))
                .collect::<Vec<_>>()
        );
    }
}

/// A short conditions list stays visible without scrolling.
#[test]
fn a_short_conditions_list_is_visible_without_scrolling() {
    for size in [opening_size(), (800.0, 600.0)] {
        let mut app = App::new(None).expect("the machine is empty");
        app.breakpoints
            .add(0x1000, 0x0100, None)
            .expect("the breakpoint is added");
        let labels = painted(&run(&mut app, size));
        let label = find(&labels, "1000:0100")
            .unwrap_or_else(|| panic!("the condition is not painted at {size:?}"));
        assert!(
            label.clip.contains(label.rect.center()),
            "the condition is outside its clip rect at {size:?}: {:?} vs {:?}",
            label.rect,
            label.clip
        );
    }
}

/// The registers are thirteen painted rows and the flags nine.
#[test]
fn the_registers_are_thirteen_rows_and_the_flags_nine() {
    let mut app = App::new(None).expect("the machine is empty");
    let labels = painted(&run(&mut app, opening_size()));
    let groups: [(&[&str], usize); 2] = [(REGISTERS.as_slice(), 13), (FLAGS.as_slice(), 9)];
    for (names, count) in groups {
        let mut tops: Vec<f32> = Vec::new();
        for name in names {
            let label =
                find(&labels, name).unwrap_or_else(|| panic!("the {name} is not painted at all"));
            assert!(
                label.clip.intersects(label.rect),
                "the {name} is cut away by its clip {:?}",
                label.clip
            );
            tops.push(label.rect.top());
        }
        tops.sort_by(f32::total_cmp);
        tops.dedup();
        assert_eq!(tops.len(), count, "the {count} rows are {count} places");
    }
}

/// The source strip stays visible under the disassembly at the window's
/// sizes when a program has source lines.
#[test]
fn the_source_strip_is_inside_the_central_panel() {
    // A program whose source lines have distinct text.
    let directory = std::env::temp_dir().join("emo8067-gui-layout-source");
    std::fs::create_dir_all(&directory).expect("the directory");
    let path = directory.join("program.asm");
    let source = format!(
        "org 100h\n{}\n",
        (1..=10)
            .map(|line| format!("mov ax, {line}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    std::fs::write(&path, source).expect("the source is written");
    let mut app = App::new(Some(path.to_string_lossy().to_string())).expect("the program loads");
    let _ = std::fs::remove_dir_all(&directory);
    app.console.output = (0..500)
        .map(|index| format!("line {index} of a very long log"))
        .collect();

    for size in [(960.0, 640.0), (800.0, 600.0)] {
        let labels = painted(&run(&mut app, size));
        let row = find(&labels, "mov ax, 8")
            .unwrap_or_else(|| panic!("the last source row is not painted at {size:?}"));
        assert!(
            row.clip.contains(row.rect.center()),
            "the source row is cut away at {size:?}: {:?} vs {:?}",
            row.rect,
            row.clip
        );
    }
}
