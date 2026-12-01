//! The GUI's shadows keep the controller's signatures.
//!
//! S7 (the state the two front ends share lives in the debug crate) and
//! S9 (the GUI's actions reach the machine through the shared controller).
//!
//! The GUI's `App` shadows the controller's methods with its own
//! one-line delegations: the same signature, the same action, and the
//! panels' snapshot rebuilt after it. A shadow that changed the
//! signature, or that did the work itself, would be a second
//! implementation of the action.

use std::path::Path;

/// The GUI's own source.
fn gui() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/app.rs");
    std::fs::read_to_string(&path).expect("the GUI's source is there")
}

/// The controller's own source.
fn controller() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../debug/src/debugger.rs");
    std::fs::read_to_string(&path).expect("the controller's source is there")
}

/// The methods of the `impl` block that holds the given name.
///
/// Every method is returned with its signature and with its body.
fn methods_of(text: &str, name: &str) -> Vec<(String, String, String)> {
    let mut lines = text
        .lines()
        .skip_while(|line| !line.contains(&format!("impl {name} {{")));
    lines.next();
    let mut methods = Vec::new();
    let mut signature = String::new();
    let mut body: Vec<String> = Vec::new();
    let mut impl_depth = 1usize;
    let mut method_depth = 0usize;
    let mut inside = false;
    for line in lines {
        let trimmed = line.trim();
        if inside {
            method_depth += trimmed.matches('{').count();
            method_depth -= trimmed.matches('}').count();
            body.push(trimmed.to_string());
            if method_depth == 0 {
                inside = false;
                let name = signature
                    .strip_prefix("pub fn ")
                    .and_then(|rest| rest.split('(').next())
                    .unwrap_or_default()
                    .to_string();
                methods.push((name, signature.clone(), body.join("\n")));
            }
            continue;
        }
        if trimmed.starts_with("pub fn ") {
            inside = true;
            signature = trimmed.trim_end_matches('{').trim().to_string();
            body.clear();
            method_depth = 1;
            continue;
        }
        impl_depth += trimmed.matches('{').count();
        impl_depth -= trimmed.matches('}').count();
        if impl_depth == 0 {
            break;
        }
    }
    methods
}

/// The shadows: the GUI's own methods that carry the controller's name.
const SHADOWS: [&str; 8] = [
    "step",
    "step_back",
    "step_over",
    "run_to_the_next_breakpoint",
    "toggle_breakpoint",
    "toggle_watchpoint",
    "commit_edit",
    "commit_goto",
];

/// Every shadow keeps the controller's signature and is a delegation.
#[test]
fn every_shadow_keeps_the_controllers_signature_and_is_a_delegation() {
    let gui = methods_of(&gui(), "App");
    let controller = methods_of(&controller(), "Debugger");
    for name in SHADOWS {
        let own = gui
            .iter()
            .find(|(method, _, _)| method == name)
            .unwrap_or_else(|| panic!("the GUI has no {name}"));
        let theirs = controller
            .iter()
            .find(|(method, _, _)| method == name)
            .unwrap_or_else(|| panic!("the controller has no {name}"));
        assert_eq!(
            own.1, theirs.1,
            "the GUI's {name} keeps the controller's signature"
        );
        assert!(
            own.2.contains(&format!("self.debugger.{name}(")),
            "the GUI's {name} is a delegation to the controller: {}",
            own.2
        );
        assert_eq!(
            own.2.matches("self.debugger.").count(),
            1,
            "and it is the only call it makes: {}",
            own.2
        );
        assert!(
            own.2.contains("self.refresh()"),
            "and the panels' snapshot is rebuilt after it: {}",
            own.2
        );
    }
}

/// The GUI's constructor is the GUI's own.
///
/// The controller's `new` builds a `Debugger` and the GUI's `new` builds an
/// `App`: they are two constructors and not a shadow of one another.
#[test]
fn the_gui_s_constructor_is_the_gui_s_own() {
    let gui = methods_of(&gui(), "App");
    let controller = methods_of(&controller(), "Debugger");
    let own = gui
        .iter()
        .find(|(name, _, _)| name == "new")
        .expect("the GUI has a new");
    let theirs = controller
        .iter()
        .find(|(name, _, _)| name == "new")
        .expect("the controller has a new");
    assert!(
        own.1.contains("-> Result<App, String>"),
        "the GUI's new builds an App: {}",
        own.1
    );
    assert!(
        theirs.1.contains("-> Debugger"),
        "and the controller's new builds a Debugger: {}",
        theirs.1
    );
}
