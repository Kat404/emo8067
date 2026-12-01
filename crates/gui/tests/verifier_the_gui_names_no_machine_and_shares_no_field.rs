//! The GUI names no machine, and shares no field with the controller.
//!
//! S1 (the machine is read for the screen in exactly one place) and S7
//! (the state the two front ends share lives in the debug crate).
//!
//! The machine is the controller's: the GUI reaches it through the
//! controller's actions, and the GUI's source must not name the machine
//! itself — not the field and not the type. A name of it in the GUI's
//! own source is a second door, whatever it is used for.
//!
//! And a field of the same name on the GUI's `App` would shadow the
//! controller's field through the deref **without any compiler warning**:
//! the write would go to a different machine than the one the keys drive.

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

/// The GUI names no machine at all.
///
/// The needle is the machine's name in any spelling: the field is `cpu`
/// and the type is `Cpu`, and the GUI's source must hold neither. The
/// controller's own step is not the machine's, so it is not forbidden.
#[test]
fn the_gui_names_no_machine_at_all() {
    for (name, text) in sources() {
        let lower = text.to_lowercase();
        assert!(
            !lower.contains("cpu"),
            "{name} names the machine itself: it holds a name of it"
        );
    }
}

/// The field names of the struct in the given source.
fn fields_of(path: &Path, name: &str) -> Vec<String> {
    let text = std::fs::read_to_string(path).expect("the source is there");
    let mut lines = text
        .lines()
        .skip_while(|line| !line.contains(&format!("struct {name} {{")));
    lines.next();
    let mut fields = Vec::new();
    for line in lines {
        let trimmed = line.trim();
        if trimmed.starts_with('}') {
            break;
        }
        let Some(field) = trimmed.strip_prefix("pub ") else {
            continue;
        };
        let field = field.split(':').next().unwrap_or_default().trim();
        if !field.is_empty() {
            fields.push(field.to_string());
        }
    }
    assert!(!fields.is_empty(), "the struct {name} has fields");
    fields
}

/// The GUI's own field and the controller's own field never share a name.
///
/// The names are read from the sources and not written out here, so the
/// test cannot go stale: a field the controller grows is caught the day
/// it is grown.
#[test]
fn the_gui_s_own_fields_and_the_controllers_never_share_a_name() {
    let gui = fields_of(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src/app.rs"),
        "App",
    );
    let controller = fields_of(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../debug/src/debugger.rs"),
        "Debugger",
    );
    for name in &gui {
        assert!(
            !controller.contains(name),
            "the GUI's field `{name}` would shadow the controller's"
        );
    }
    for name in &controller {
        assert!(
            !gui.contains(name),
            "the controller's field `{name}` is shadowed by the GUI's"
        );
    }
}
