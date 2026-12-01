// belongs in: crates/gui/tests/every_panel_is_on_screen.rs
// Covers: S4 (the window carries every panel the plan names) and S6 (every
// panel is one click away: no keymap reaches them and none of them
// hides).
//
// The probe is a headless layout run: egui lays the window out and hands
// back the shapes it would have painted, so the panels can be counted
// without a display. A panel that is in the window is a label that was
// painted **inside its own clip rect**: a label that the panel's clip
// rect cuts away is a panel that is not on the screen, whatever the row
// builders say.
//
// **The window is laid out at the size the window opens at**, taken from
// the app's own options: a panel that is off the screen at the size the
// window really opens at is a panel that is not in the window.

use emo8067_gui::app::App;
use emo8067_gui::ui::window;

/// The panels the plan names, and the first word of the label each of them
/// draws.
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

/// The thirteen registers, and the nine flags.
const REGISTERS: [&str; 13] = [
    "AX", "BX", "CX", "DX", "SI", "DI", "BP", "SP", "CS", "DS", "ES", "SS", "IP",
];
const FLAGS: [&str; 9] = ["CF", "PF", "AF", "ZF", "SF", "TF", "OF", "IF", "DF"];

/// The size the window opens at.
fn window_size() -> (f32, f32) {
    let options = emo8067_gui::window::options(emo8067_gui::window::BACKENDS[0]);
    let size = options
        .viewport
        .inner_size
        .expect("the window opens at a size of its own");
    (size[0], size[1])
}

/// The shapes a headless run drew.
///
/// The run needs no display. Two frames are drawn: the first loads the
/// fonts, and a window fades in, so a frame with no time in it would paint
/// nothing at all.
fn headless(app: &mut App, screen: (f32, f32)) -> Vec<egui::epaint::ClippedShape> {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(screen.0, screen.1),
        )),
        predicted_dt: 1.0,
        ..egui::RawInput::default()
    };
    let mut shapes = Vec::new();
    for _ in 0..2 {
        let output = ctx.run_ui(input.clone(), |ui| window(ui, &mut *app));
        shapes = output.shapes.clone();
        // The textures of the run are nobody's: the probe reads the shapes
        // and paints nothing.
        output.drop_without_applying_deltas();
    }
    shapes
}

/// The labels the run drew, with the rect each of them was drawn in and
/// the clip rect they were drawn under.
fn labels(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, egui::Rect, egui::Rect)> {
    shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => {
                let row = text.galley.rows.first()?;
                // The row's own rect, moved to where the galley is drawn.
                let origin = egui::vec2(text.pos.x, text.pos.y);
                let rect = row.rect().translate(origin);
                Some((text.galley.text().to_string(), rect, clipped.clip_rect))
            }
            _ => None,
        })
        .collect()
}

/// The label whose text begins with the given word.
fn find(
    labels: &[(String, egui::Rect, egui::Rect)],
    word: &str,
) -> Option<(egui::Rect, egui::Rect)> {
    labels
        .iter()
        .find(|(text, _, _)| text.starts_with(word))
        .map(|(_, rect, clip)| (*rect, *clip))
}

/// Every panel of the plan is in the window, and it is painted.
#[test]
fn every_panel_of_the_plan_is_painted_in_the_window() {
    let mut app = App::new(None).expect("the machine is empty");
    app.breakpoints
        .add(0x0200, 0x0100, None)
        .expect("the breakpoint is added");
    app.console.text = "r".to_string();

    let screen = window_size();
    let shapes = headless(&mut app, screen);
    let labels = labels(&shapes);

    for panel in PANELS {
        let (rect, clip) = find(&labels, panel).unwrap_or_else(|| {
            panic!(
                "the {panel} panel is not in the window at all, at the size {screen:?} the window opens at"
            )
        });
        assert!(
            clip.intersects(rect),
            "the {panel} panel is drawn at {rect:?} and its clip rect {clip:?} cuts it away"
        );
        assert!(
            rect.width() > 0.0 && rect.height() > 0.0,
            "the {panel} panel is drawn with no size at all: {rect:?}"
        );
    }
}

/// The panels are laid out apart from one another.
///
/// Eight panels that share one place are one panel, and a panel that is
/// laid out over another is a panel that cannot be read.
#[test]
fn the_panels_are_laid_out_apart_from_one_another() {
    let mut app = App::new(None).expect("the machine is empty");
    let screen = window_size();
    let shapes = headless(&mut app, screen);
    let labels = labels(&shapes);

    let mut places: Vec<(f32, f32)> = Vec::new();
    for panel in PANELS {
        let (rect, _) = find(&labels, panel).unwrap_or_else(|| {
            panic!("the {panel} panel is not in the window at all, at the size {screen:?}")
        });
        places.push((rect.top(), rect.left()));
    }
    let mut sorted = places.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).expect("the positions are numbers"));
    sorted.dedup();
    assert_eq!(
        sorted.len(),
        PANELS.len(),
        "the eight panels are eight places: {places:?}"
    );
}

/// The registers panel lays its thirteen registers out in thirteen rows,
/// and every one of them is painted.
#[test]
fn the_registers_are_thirteen_painted_rows() {
    let mut app = App::new(None).expect("the machine is empty");
    let shapes = headless(&mut app, window_size());
    let labels = labels(&shapes);

    let mut tops: Vec<f32> = Vec::new();
    for name in REGISTERS {
        let (rect, clip) = find(&labels, name)
            .unwrap_or_else(|| panic!("the register {name} is not in the window at all"));
        assert!(
            clip.intersects(rect),
            "the register {name} is cut away by its clip rect"
        );
        tops.push(rect.top());
    }
    tops.sort_by(f32::total_cmp);
    tops.dedup();
    assert_eq!(tops.len(), 13, "the thirteen registers are thirteen rows");
}

/// The flags panel lays its nine flags out in nine rows, and every one of
/// them is painted.
#[test]
fn the_flags_are_nine_painted_rows() {
    let mut app = App::new(None).expect("the machine is empty");
    let shapes = headless(&mut app, window_size());
    let labels = labels(&shapes);

    let mut tops: Vec<f32> = Vec::new();
    for name in FLAGS {
        let (rect, clip) = find(&labels, name)
            .unwrap_or_else(|| panic!("the flag {name} is not in the window at all"));
        assert!(clip.intersects(rect), "the flag {name} is cut away");
        tops.push(rect.top());
    }
    tops.sort_by(f32::total_cmp);
    tops.dedup();
    assert_eq!(tops.len(), 9, "the nine flags are nine rows");
}

/// No panel hides behind a key.
///
/// The window is drawn with no input at all: no key is pressed, no panel
/// is opened, and every panel of the plan is on the screen anyway.
#[test]
fn no_panel_hides_behind_a_key() {
    let mut app = App::new(None).expect("the machine is empty");
    let screen = window_size();
    let shapes = headless(&mut app, screen);
    let labels = labels(&shapes);

    for panel in PANELS {
        assert!(
            find(&labels, panel).is_some(),
            "the {panel} panel needs a key to be seen, at the size {screen:?}"
        );
    }
}
