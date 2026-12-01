//! The GUI's state, and the frame it draws.
//!
//! The state here is the GUI's own: the panels it draws, the rows it
//! draws from them, and the choice of what an edit is about. The
//! machine, the breakpoints, the console and the actions are the
//! debugger's, and they live in `emo8067-debug`: the TUI and the GUI are
//! two front ends of one debugger, so the actions are **moved and not
//! duplicated** (`odd/tasks/gui.md` S7). The GUI holds one [`Debugger`]
//! and calls it.
//!
//! **The panels are a snapshot.** The machine moves, and the snapshot is
//! rebuilt when it does: the window draws the panels of the machine that
//! is there now, and never the one that was.

use std::path::PathBuf;

use emo8067_debug::breakpoints::Entry;
use emo8067_debug::debugger::Debugger;
use emo8067_debug::panels::{Edit, Flag, Goto, Panels, Register};

use crate::ui::{Here, Row, listing};

/// What the GUI knows.
#[derive(Clone, Debug)]
pub struct App {
    /// The debugger: the machine, the breakpoints, the console and the
    /// actions.
    ///
    /// The state and the actions are the debug crate's, because the TUI
    /// holds them too. The GUI calls them through this one field, and the
    /// field is the only way in.
    pub debugger: Debugger,
    /// The panels, drawn from the machine and the UI's state.
    ///
    /// The panels are a snapshot of the model, and the snapshot is
    /// rebuilt every time the machine moves.
    pub panels: Panels,
    /// The listing's rows, drawn from the panels.
    pub rows: Vec<Row>,
    /// What the edit prompt is about.
    ///
    /// The GUI shows every panel at once, so there is no focus to say
    /// what the user is editing: the choice is the GUI's own.
    pub edit_target: EditTarget,
}

/// What an edit is about.
///
/// The TUI says it with the pane that has the focus; the GUI shows every
/// pane at once, and the user says it with this.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum EditTarget {
    /// The register under the cursor.
    #[default]
    Register,
    /// The flag under the cursor.
    Flag,
    /// The byte under the memory cursor.
    Byte,
    /// The condition under the conditions' cursor.
    Condition,
}

impl EditTarget {
    /// Every target, and what the GUI calls it.
    pub const ALL: [(EditTarget, &'static str); 4] = [
        (EditTarget::Register, "register"),
        (EditTarget::Flag, "flag"),
        (EditTarget::Byte, "byte"),
        (EditTarget::Condition, "condition"),
    ];

    /// What the target is called.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            EditTarget::Register => "register",
            EditTarget::Flag => "flag",
            EditTarget::Byte => "byte",
            EditTarget::Condition => "condition",
        }
    }
}

/// The GUI's state is the debugger's state, and the GUI reaches it.
///
/// The machine, the breakpoints, the console and the actions are the
/// debugger's own, and the TUI holds the same ones. The GUI keeps its own
/// surface — its panels, its rows and its choice of what an edit is about
/// — and the debugger's state and actions are one deref away: the machine
/// is the debugger's, and `app.debugger.step()` is the debugger's step.
impl std::ops::Deref for App {
    type Target = Debugger;

    fn deref(&self) -> &Debugger {
        &self.debugger
    }
}

/// The debugger's state is the GUI's state too, and it is written through
/// the same deref.
impl std::ops::DerefMut for App {
    fn deref_mut(&mut self) -> &mut Debugger {
        &mut self.debugger
    }
}

impl App {
    /// The GUI, with a program loaded.
    ///
    /// Without a file the machine is empty: the listing has nothing to show
    /// and the window still opens.
    pub fn new(path: Option<String>) -> Result<App, String> {
        let mut debugger = Debugger::new();
        if let Some(path) = path {
            let file = PathBuf::from(&path);
            let program = emo8067_asm::program::assemble_file(&file, &[])
                .map_err(|error| format!("{path}: {error}"))?;
            debugger.name = file
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| path.clone());
            // The load is refused with the file's name as well: the
            // refusal names the program and not only the reason.
            debugger
                .load(program)
                .map_err(|error| format!("{path}: {error}"))?;
        }
        // The panels are the model's own, read once here and rebuilt every
        // time the machine moves.
        let panels = debugger.panels_with(debugger.ui.disassembly_len);
        let rows = listing(&panels, here_of(&panels));
        Ok(App {
            debugger,
            panels,
            rows,
            edit_target: EditTarget::default(),
        })
    }

    /// Rebuild the panels' snapshot from the controller.
    ///
    /// The panels are a snapshot of the model, and the machine moves:
    /// every action that moves it rebuilds the snapshot, or the window
    /// would draw a machine that is not there any more.
    fn refresh(&mut self) {
        let panels = self.debugger.panels_with(self.ui.disassembly_len);
        let rows = listing(&panels, here_of(&panels));
        self.panels = panels;
        self.rows = rows;
    }

    /// One instruction.
    ///
    /// The step is the controller's, and the panels are rebuilt after it:
    /// the window draws the machine that is there now.
    pub fn step(&mut self) -> bool {
        let stopped = self.debugger.step();
        self.refresh();
        stopped
    }

    /// One instruction back.
    pub fn step_back(&mut self) {
        self.debugger.step_back();
        self.refresh();
    }

    /// A procedure or an interrupt call, to its end.
    pub fn step_over(&mut self) {
        self.debugger.step_over();
        self.refresh();
    }

    /// Run until a breakpoint, a halt or the end of the budget.
    pub fn run_to_the_next_breakpoint(&mut self) {
        self.debugger.run_to_the_next_breakpoint();
        self.refresh();
    }

    /// A breakpoint at the listing's cursor, or take it away.
    pub fn toggle_breakpoint(&mut self) {
        self.debugger.toggle_breakpoint();
        self.refresh();
    }

    /// A watchpoint on the byte under the memory cursor, or take it away.
    pub fn toggle_watchpoint(&mut self) {
        self.debugger.toggle_watchpoint();
        self.refresh();
    }

    /// Open the edit, for what the GUI's own choice says.
    ///
    /// The prompt is the shared one, and the value that is typed into it
    /// is written by the controller.
    pub fn open_edit(&mut self) {
        let edit = match self.edit_target {
            EditTarget::Register => {
                let Some(register) = Register::ALL.get(self.ui.register_cursor).copied() else {
                    return;
                };
                Edit::Register {
                    register,
                    text: String::new(),
                }
            }
            EditTarget::Flag => {
                let Some(flag) = Flag::ALL.get(self.ui.flag_cursor).copied() else {
                    return;
                };
                Edit::Flag {
                    flag,
                    text: String::new(),
                }
            }
            EditTarget::Byte => Edit::Byte {
                segment: self.memory_segment(),
                offset: self.ui.memory_at,
                text: String::new(),
            },
            EditTarget::Condition => {
                let Some(entry) = self.condition_entry() else {
                    return;
                };
                Edit::Condition {
                    segment: entry.segment,
                    offset: entry.offset,
                    text: String::new(),
                }
            }
        };
        self.ui.edit = Some(edit);
        self.status = None;
    }

    /// The entry the conditions' cursor is on.
    ///
    /// The listing is the model's own: the pane reads the rows out of the
    /// breakpoints and holds none of its own.
    fn condition_entry(&self) -> Option<Entry> {
        self.breakpoints
            .listing()
            .get(self.ui.condition_cursor)
            .cloned()
    }

    /// Open the goto, to jump the memory window to an address.
    pub fn open_goto(&mut self) {
        self.ui.goto = Some(Goto {
            text: String::new(),
        });
        self.status = None;
    }

    /// Write the value that was typed into the machine.
    pub fn commit_edit(&mut self) {
        self.debugger.commit_edit();
        self.refresh();
    }

    /// Jump the memory window to the address that was typed.
    pub fn commit_goto(&mut self) {
        self.debugger.commit_goto();
        self.refresh();
    }

    /// Close the prompt that is open, and say nothing about it.
    pub fn cancel(&mut self) {
        self.ui.edit = None;
        self.ui.goto = None;
        self.status = None;
    }

    /// Run what is on the console's command line.
    ///
    /// The command is the console's own — the ten words and the five
    /// refusals are the debug crate's — and the controller runs it.
    pub fn run_console(&mut self) {
        let text = std::mem::take(&mut self.console.text);
        self.debugger.run_console_command(&text);
        self.refresh();
    }

    /// What a key does.
    ///
    /// The keys are the debugger's own, and they are the TUI's: the five
    /// function keys and the three letters. The GUI keeps them beside the
    /// buttons, and it does not replace them (S6).
    ///
    /// The guest's screen is egui's own window and its flag lives in
    /// egui's memory, so its key is read in [`eframe::App::logic`], where
    /// the context is.
    pub fn key(&mut self, key: egui::Key) {
        match key {
            egui::Key::F5 => self.run_to_the_next_breakpoint(),
            egui::Key::F6 => self.step_back(),
            egui::Key::F7 => self.step_over(),
            egui::Key::F8 => {
                self.step();
            }
            egui::Key::F9 => self.toggle_breakpoint(),
            egui::Key::W => self.toggle_watchpoint(),
            egui::Key::E => self.open_edit(),
            egui::Key::G => self.open_goto(),
            _ => {}
        }
    }
}

/// Where the machine is, as the model says it.
///
/// The model read the machine, and the model says where the machine is:
/// the listing's start and the marker of the current row both come from
/// that one reading, so the two cannot disagree.
fn here_of(panels: &Panels) -> Here {
    Here {
        segment: panels.registers.cs,
        offset: panels.registers.ip,
    }
}

/// Whether the key is one of the five function keys the debugger takes.
///
/// The function keys are the debugger's own, and they are taken even while
/// a text field has the keyboard: a letter typed in the console's command
/// line is a letter, and not a command.
fn is_function_key(key: egui::Key) -> bool {
    matches!(
        key,
        egui::Key::F5 | egui::Key::F6 | egui::Key::F7 | egui::Key::F8 | egui::Key::F9
    )
}

impl eframe::App for App {
    /// The state update, once before every frame.
    ///
    /// eframe 0.36 replaced `App::update` with this method and `App::ui`,
    /// and the widely copied form does not compile there
    /// (`odd/research/documentation-guide.md:834`-`:851`).
    ///
    /// The debugger's keys are read here, and they are the TUI's: the
    /// five function keys and the three letters. One key per press, the
    /// way the TUI's keymap does it, and the letters wait while a text
    /// field has the keyboard.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let pressed = ctx.input(|input| {
            input.events.iter().find_map(|event| match event {
                egui::Event::Key {
                    key, pressed: true, ..
                } => Some(*key),
                _ => None,
            })
        });
        let Some(key) = pressed else {
            return;
        };
        // A letter typed in a text field is a letter, and not a command:
        // the text field has the keyboard, and the debugger waits. The
        // function keys are the debugger's own, and they are taken even
        // then.
        if ctx.egui_wants_keyboard_input() && !is_function_key(key) {
            return;
        }
        // The guest's screen is a window of egui's own, and its flag lives
        // in egui's memory: it is the one action that needs the context.
        // The TUI's `x` toggles it, and the GUI's `X` does the same.
        if key == egui::Key::X {
            let open = crate::ui::screen_window_open(ctx);
            if !open {
                crate::ui::open_screen_window(ctx);
            } else {
                crate::ui::close_screen_window(ctx);
            }
            return;
        }
        self.key(key);
    }

    /// The window: the debugger's panels, drawn from the rows.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        crate::ui::window(ui, self);
    }
}
