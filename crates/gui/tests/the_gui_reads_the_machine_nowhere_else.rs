// belongs in: crates/gui/tests/the_gui_reads_the_machine_nowhere_else.rs
// Covers: S1 (the machine is read for the screen in exactly one place) and
// S10 (the GUI reads the machine through `Cpu`'s public surface and
// nothing else).
//
// The panel model is the product: the GUI draws what the model holds and
// reads the machine nowhere else. The test reads the GUI's own source and
// holds it to that: a second disassembly, a second evaluator or a second
// reading of the machine's memory would show up here.

use std::path::Path;

/// The GUI's own source files.
fn sources() -> Vec<(String, String)> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files: Vec<(String, String)> = std::fs::read_dir(&directory)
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
    files.sort();
    files
}

/// The GUI reads the machine nowhere else.
///
/// The forbidden names are the doors of a second reading: the
/// disassembler, the evaluator, the decoder, the machine's memory and
/// the machine itself. **The machine is the controller's**: the GUI
/// reaches it through the controller's own actions, and a name of the
/// machine in the GUI's own source is a second door, whatever it is used
/// for — so the machine's name is forbidden **in any spelling**, the
/// field's and the type's alike. The controller's own step is not the
/// machine's, and it is not forbidden. A panel model's own names are not
/// forbidden, and the GUI's own rows are built from the model's own
/// lines.
#[test]
fn the_gui_reads_the_machine_nowhere_else() {
    let forbidden = [
        "disassemble",
        "evaluate",
        "expr::",
        "decode",
        "mem.read",
        "mem.write",
        "exec(",
        "run(",
    ];
    for (name, text) in sources() {
        for needle in forbidden {
            assert!(
                !text.contains(needle),
                "{name} reads the machine itself: it holds `{needle}`"
            );
        }
        // The machine's name, in any spelling: the field is `cpu` and the
        // type is `Cpu`, and the GUI's source must hold neither. A machine
        // held under another name is caught by the type as well.
        assert!(
            !text.to_lowercase().contains("cpu"),
            "{name} names the machine itself: it holds a name of it"
        );
    }
}

/// The GUI's rows are the model's own lines.
///
/// The listing is built from the panel model's own disassembly, and the
/// address of a row is the model's own segment and offset.
#[test]
fn the_gui_s_rows_are_the_model_s_own_lines() {
    use emo8067_core::regs::Seg;
    use emo8067_debug::panels::{Panels, Ui};
    use emo8067_gui::app::App;
    use emo8067_gui::ui::{Here, listing};

    let mut app = App::new(None).expect("the machine is empty");
    app.cpu.regs.set_segment(Seg::Cs, 0x0200);
    app.cpu.regs.ip = 0x0100;
    let panels = Panels::of(&app.cpu, &Ui::default());

    let rows = listing(
        &panels,
        Here {
            segment: 0x0200,
            offset: 0x0100,
        },
    );

    assert_eq!(
        rows.len(),
        panels.disassembly.len(),
        "the GUI has a row for every line of the model's own"
    );
    for (row, line) in rows.iter().zip(panels.disassembly.iter()) {
        assert_eq!(row.text, line.text, "the row says what the model says");
        assert_eq!(
            row.address,
            format!("{:04X}:{:04X}", line.segment, line.offset),
            "and it is at the model's own address"
        );
    }
}

/// The GUI's own panels are the model's own panels.
///
/// The application builds them with the model's own call, and the model
/// resolves its own three inputs: the listing's anchor, the memory
/// window's segment and the stack window's address.
#[test]
fn the_app_s_panels_are_the_model_s_own() {
    use emo8067_gui::app::App;

    let app = App::new(None).expect("the machine is empty");

    assert_eq!(
        app.panels,
        app.debugger.panels_with(app.ui.disassembly_len),
        "the app's panels are the model's own"
    );
}
