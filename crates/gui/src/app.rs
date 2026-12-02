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

use emo8067_core::bios::{
    SCAN_BACKSPACE, SCAN_DELETE, SCAN_DOWN, SCAN_END, SCAN_ENTER, SCAN_ESCAPE, SCAN_FUNCTION_FIRST,
    SCAN_HOME, SCAN_INSERT, SCAN_LEFT, SCAN_PAGE_DOWN, SCAN_PAGE_UP, SCAN_RIGHT, SCAN_TAB, SCAN_UP,
    scan_code,
};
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
    /// function keys. The debugger's **letters** are decided by the
    /// character, the way the TUI decides them, and they are not here:
    /// egui delivers them as text.
    ///
    /// **Every other key is the guest's**, the way it is in the TUI: the
    /// guest's keyboard gets every key the debugger does not want.
    ///
    /// The guest's screen is egui's own window and its flag lives in
    /// egui's memory, so the `X` key is read where the character is read,
    /// in [`eframe::App::logic`], where the context is.
    pub fn key(&mut self, key: egui::Key) {
        match key {
            egui::Key::F5 => self.run_to_the_next_breakpoint(),
            egui::Key::F6 => self.step_back(),
            egui::Key::F7 => self.step_over(),
            egui::Key::F8 => {
                self.step();
            }
            egui::Key::F9 => self.toggle_breakpoint(),
            // Every other key is the guest's.
            _ => self.guest_key(key),
        }
    }

    /// The debugger's own letter, and what it does.
    fn letter(&mut self, letter: Letter, ctx: &egui::Context) {
        match letter {
            Letter::Watchpoint => self.toggle_watchpoint(),
            Letter::Edit => self.open_edit(),
            Letter::Goto => self.open_goto(),
            Letter::Screen => self.toggle_screen(ctx),
        }
    }

    /// Open the guest's screen, or close it again.
    ///
    /// The TUI's `x` toggles the guest's screen, and the GUI's `X` does
    /// the same: the window is egui's own, its close button closes it,
    /// and its flag lives in egui's memory, between the frames.
    pub fn toggle_screen(&mut self, ctx: &egui::Context) {
        if crate::ui::screen_window_open(ctx) {
            crate::ui::close_screen_window(ctx);
        } else {
            crate::ui::open_screen_window(ctx);
        }
    }

    /// Put the key into the guest's keyboard.
    ///
    /// The door is the debugger's, and the door is the BIOS's own: the
    /// keystroke goes into the buffer the BIOS keeps in its data area,
    /// with the scan code of the IBM PC's set 1 and the ASCII character
    /// the guest reads.
    ///
    /// A key the set has no code for is not a keystroke: it would reach
    /// the guest as a NUL, and the guest cannot tell it from a real one.
    fn guest_key(&mut self, key: egui::Key) {
        let Some((scan_code, ascii)) = key_of(key) else {
            return;
        };
        self.debugger.push_key(scan_code, ascii);
    }

    /// Put the character into the guest's keyboard.
    ///
    /// The scan code is the core's own table: the code of the key the
    /// character is on, so that a character the shift made carries the
    /// code of the key it was made on.
    ///
    /// A character that is not ASCII is not a keystroke.
    fn guest_character(&mut self, character: char) {
        if !character.is_ascii() {
            return;
        }
        let Ok(ascii) = u8::try_from(character) else {
            return;
        };
        let scan = scan_code(ascii);
        self.debugger.push_key(scan, ascii);
    }

    /// Whether a prompt is open.
    ///
    /// The edit and the goto are the debugger's prompts, and they are the
    /// TUI's: they take every key while they are open, and the guest's
    /// keyboard does not get a word of it.
    fn prompt_is_up(&self) -> bool {
        self.ui.edit.is_some() || self.ui.goto.is_some()
    }

    /// Put the character into the prompt that is open.
    ///
    /// The prompt holds the text the user is typing, and the text is the
    /// prompt's and not the guest's.
    fn prompt_character(&mut self, character: char) {
        if let Some(edit) = self.ui.edit.as_mut() {
            edit.text_mut().push(character);
            return;
        }
        if let Some(goto) = self.ui.goto.as_mut() {
            goto.text.push(character);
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

/// The debugger's own letters, and what each of them does.
///
/// The letters are the TUI's, and the TUI decides them by the
/// **character**: `w` is the watchpoint, `e` the edit, `g` the goto and
/// `x` the guest's screen. A shifted letter is another character and
/// another key: it is the guest's, the way it is in the TUI.
///
/// **The list is the one the whole GUI keeps.** The keymap and the text
/// path are both derived from it, so a letter the debugger binds cannot
/// be one thing here and another there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Letter {
    /// The watchpoint on the byte under the memory cursor.
    Watchpoint,
    /// The edit of the register, the flag or the byte under the cursor.
    Edit,
    /// The goto to an address.
    Goto,
    /// The guest's screen.
    Screen,
}

impl Letter {
    /// Every letter, and what it does.
    const ALL: [(char, Letter); 4] = [
        ('w', Letter::Watchpoint),
        ('e', Letter::Edit),
        ('g', Letter::Goto),
        ('x', Letter::Screen),
    ];

    /// The letter's action, when the character is one of the debugger's.
    fn of(character: char) -> Option<Letter> {
        Self::ALL
            .iter()
            .find(|(letter, _)| *letter == character)
            .map(|(_, letter)| *letter)
    }
}

/// The scan code and the ASCII character of a key.
///
/// The scan code is the IBM PC's set 1 — the core's own table — and the
/// ASCII character is what the guest reads. The letters are not here: they
/// arrive as text, and the text carries them.
///
/// A key the set has no code for is not a keystroke: it would reach the
/// guest as a NUL, and the guest cannot tell it from a real one.
fn key_of(key: egui::Key) -> Option<(u8, u8)> {
    match key {
        egui::Key::Enter => Some((SCAN_ENTER, b'\r')),
        egui::Key::Escape => Some((SCAN_ESCAPE, 0x1B)),
        egui::Key::Backspace => Some((SCAN_BACKSPACE, 0x08)),
        egui::Key::Tab => Some((SCAN_TAB, b'\t')),
        egui::Key::ArrowUp => Some((SCAN_UP, 0)),
        egui::Key::ArrowDown => Some((SCAN_DOWN, 0)),
        egui::Key::ArrowLeft => Some((SCAN_LEFT, 0)),
        egui::Key::ArrowRight => Some((SCAN_RIGHT, 0)),
        egui::Key::Home => Some((SCAN_HOME, 0)),
        egui::Key::End => Some((SCAN_END, 0)),
        egui::Key::PageUp => Some((SCAN_PAGE_UP, 0)),
        egui::Key::PageDown => Some((SCAN_PAGE_DOWN, 0)),
        egui::Key::Insert => Some((SCAN_INSERT, 0)),
        egui::Key::Delete => Some((SCAN_DELETE, 0)),
        _ => {
            let number = function_number(key)?;
            Some((function_scan_code(number), 0))
        }
    }
}

/// The number of a function key, when the key is one.
///
/// The set names `F1` through `F12`: the ten of the original keyboard and
/// the two the enhanced one added. A key past them is not a keystroke, and
/// neither is the key before the first.
fn function_number(key: egui::Key) -> Option<u8> {
    match key {
        egui::Key::F1 => Some(1),
        egui::Key::F2 => Some(2),
        egui::Key::F3 => Some(3),
        egui::Key::F4 => Some(4),
        egui::Key::F5 => Some(5),
        egui::Key::F6 => Some(6),
        egui::Key::F7 => Some(7),
        egui::Key::F8 => Some(8),
        egui::Key::F9 => Some(9),
        egui::Key::F10 => Some(10),
        egui::Key::F11 => Some(11),
        egui::Key::F12 => Some(12),
        _ => None,
    }
}

/// The scan code of a function key: the ten the IBM's keyboard has, and
/// the two the enhanced one added.
fn function_scan_code(number: u8) -> u8 {
    match number {
        1..=10 => SCAN_FUNCTION_FIRST + number - 1,
        11 => 0x57,
        12 => 0x58,
        _ => 0,
    }
}

impl eframe::App for App {
    /// The state update, once before every frame.
    ///
    /// eframe 0.36 replaced `App::update` with this method and `App::ui`,
    /// and the widely copied form does not compile there
    /// (`odd/research/documentation-guide.md:834`-`:851`).
    ///
    /// The keys are read here, and they are the TUI's: the five function
    /// keys and the four letters. **Every key the debugger does not bind
    /// is the guest's**, the way it is in the TUI, and the guest's
    /// keyboard is filled through the BIOS's own door.
    ///
    /// A text field that has the keyboard keeps its keys: the console's
    /// command line, the edit and the goto. The function keys are the
    /// debugger's own, and they are taken even then.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let events: Vec<egui::Event> = ctx.input(|input| input.events.clone());
        // A text field that has the keyboard keeps its keys.
        let typing = ctx.egui_wants_keyboard_input();
        for event in events {
            match event {
                egui::Event::Key {
                    key, pressed: true, ..
                } => {
                    if typing && !is_function_key(key) {
                        continue;
                    }
                    self.key(key);
                }
                egui::Event::Text(text) => {
                    if typing {
                        continue;
                    }
                    for character in text.chars() {
                        // The text is the prompt's when a prompt is up: the
                        // user is typing into it, and the guest's keyboard
                        // does not get a word of it.
                        if self.prompt_is_up() {
                            self.prompt_character(character);
                            continue;
                        }
                        // The debugger's own letters are decided by the
                        // character, the way the TUI decides them: a
                        // shifted letter is the guest's.
                        if let Some(letter) = Letter::of(character) {
                            self.letter(letter, ctx);
                            continue;
                        }
                        self.guest_character(character);
                    }
                }
                _ => {}
            }
        }
    }

    /// The window: the debugger's panels, drawn from the rows.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        crate::ui::window(ui, self);
    }
}
