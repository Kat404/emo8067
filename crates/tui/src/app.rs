//! The TUI's state, and the keys that move it.
//!
//! The state here is the TUI's own: which pane has the focus, which
//! windows are open, and the keymap that moves them. The machine and the
//! actions are the debugger's, and they live in `emo8067-debug`: the TUI
//! and the GUI are two front ends of one debugger, so the actions are
//! **moved and not duplicated**. The TUI holds one
//! [`Debugger`](emo8067_debug::Debugger) and calls it, and reaches its
//! state through it.

use std::path::PathBuf;

use emo8067_core::bios::{
    SCAN_BACKSPACE, SCAN_DELETE, SCAN_DOWN, SCAN_END, SCAN_ENTER, SCAN_ESCAPE, SCAN_FUNCTION_FIRST,
    SCAN_HOME, SCAN_INSERT, SCAN_LEFT, SCAN_PAGE_DOWN, SCAN_PAGE_UP, SCAN_RIGHT, SCAN_TAB, SCAN_UP,
    scan_code,
};
use emo8067_debug::breakpoints::Entry;
use emo8067_debug::debugger::Debugger;
use emo8067_debug::panels::{Edit, Flag, Goto, Register};
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// Which pane has the cursor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Focus {
    /// The disassembly.
    Disassembly,
    /// The registers.
    Registers,
    /// The memory window.
    Memory,
    /// The flags.
    Flags,
}

/// The bytes a row of the memory window holds.
const ROW: i32 = 16;

/// The bytes a page of the memory window holds.
const PAGE: i32 = 0x100;

/// The flags the panel shows on a row.
///
/// The flags are drawn three to a row, and their cursor moves on that
/// grid: a flag to the left or to the right, and a row up or down.
pub const FLAGS_COLUMNS: usize = 3;

/// The keys the help must name.
///
/// The handler binds these, and the help names them: a key that is bound
/// and not named is a key the user does not know about. The quit shortcut
/// `Ctrl-C` is bound and named beside `q`: it is a shortcut and not a key
/// of the screen.
pub const BOUND_KEYS: [&str; 28] = [
    "F5",
    "F6",
    "F7",
    "F8",
    "F9",
    "Tab",
    "1",
    "2",
    "3",
    "4",
    "5",
    "b",
    ":",
    "e",
    "g",
    "w",
    "x",
    "↑",
    "↓",
    "←",
    "→",
    "PgUp",
    "PgDn",
    "Enter",
    "Backspace",
    "Esc",
    "?",
    "q",
];

/// What the TUI knows.
#[derive(Debug)]
pub struct App {
    /// The debugger: the machine, the breakpoints, the console and the
    /// actions.
    ///
    /// The state and the actions are the debug crate's, because the GUI
    /// holds them too. The TUI calls them through this one field, and the
    /// field is the only way in.
    pub debugger: Debugger,
    /// Which pane has the cursor.
    pub focus: Focus,
    /// Whether the stack pane is open where the listing is.
    ///
    /// The stack is a pane you open and not a fourth column: it takes the
    /// listing's place in the main band.
    pub stack_open: bool,
    /// Whether the conditions pane is open where the listing is.
    ///
    /// The conditions are a pane you open and not a fifth column: it takes
    /// the listing's place in the main band, the way the stack does, and
    /// only one of the two holds that place at a time.
    pub conditions_open: bool,
    /// Whether the console is open where the listing is.
    ///
    /// The console is a window and not a sixth column: it takes the
    /// listing's place in the main band, the way the stack and the
    /// conditions do, and only one of the three holds that place at a
    /// time.
    pub console_open: bool,
    /// Whether the guest's screen takes the terminal over.
    ///
    /// The screen is a takeover and not a window in the listing's place:
    /// it takes every row of the screen but the status bar, and it shows
    /// the page the guest wrote to and not a copy of it.
    pub screen_open: bool,
    /// Whether the help overlay is up.
    pub help: bool,
    /// Whether the user asked to quit.
    pub quit: bool,
}

/// The TUI's state is the debugger's state, and the TUI reaches it.
///
/// The machine, the breakpoints, the console and the actions are the
/// debugger's own, and the GUI holds the same ones. The TUI keeps its own
/// surface — its keymap, its panes and its windows — and the debugger's
/// state and actions are one deref away: `app.cpu` is the machine, and
/// `app.step()` is the debugger's step.
impl std::ops::Deref for App {
    type Target = Debugger;

    fn deref(&self) -> &Debugger {
        &self.debugger
    }
}

/// The debugger's state is the TUI's state too, and it is written through
/// the same deref.
impl std::ops::DerefMut for App {
    fn deref_mut(&mut self) -> &mut Debugger {
        &mut self.debugger
    }
}

impl App {
    /// The TUI, with a program loaded.
    ///
    /// Without a file the machine is empty: the listing has nothing to show
    /// and the keys still work.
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
            // The program is kept: the source strip is drawn from the source
            // the program carries.
            debugger.load(program)?;
        }
        Ok(App {
            debugger,
            focus: Focus::Disassembly,
            stack_open: false,
            conditions_open: false,
            console_open: false,
            screen_open: false,
            help: false,
            quit: false,
        })
    }

    /// The loop: draw, then wait for a key.
    pub fn run(&mut self, terminal: &mut ratatui::DefaultTerminal) -> std::io::Result<()> {
        while !self.quit {
            terminal.draw(|frame| {
                crate::ui::draw(self, frame);
            })?;
            if event::poll(std::time::Duration::from_millis(100))?
                && let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
            {
                self.key(key);
            }
        }
        Ok(())
    }

    /// What a key does.
    pub fn key(&mut self, key: KeyEvent) {
        // The help overlay takes every key but the one that closes it.
        if self.help {
            if key.code == KeyCode::Char('?') || key.code == KeyCode::Esc {
                self.help = false;
            }
            return;
        }
        // An open edit takes every key but the ones that end it.
        if self.ui.edit.is_some() {
            self.edit_key(key);
            return;
        }
        // The goto takes every key too, while it is open.
        if self.ui.goto.is_some() {
            self.goto_key(key);
            return;
        }
        // The console takes every key too, while it is open: it is a
        // window with a command line in it, and the keys go there.
        if self.console_open {
            self.console_key(key);
            return;
        }
        // And the takeover has the focus: the keyboard is the guest's.
        let takeover = self.screen_open;
        // The quit keys are the TUI's own. `q` quits, and so does `Ctrl-C`
        // — and in the takeover `q` is the guest's key instead, for a guest
        // reading a line of text needs that letter, and `Ctrl-C` is the way
        // out.
        let quitting = match key.code {
            KeyCode::Char('q') => !takeover,
            KeyCode::Char('c') => key.modifiers.contains(KeyModifiers::CONTROL),
            _ => false,
        };
        match key.code {
            KeyCode::Char('q') if !takeover => self.quit = true,
            KeyCode::Char('?') => self.help = true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => self.quit = true,
            KeyCode::Char('1') => self.take_listing(),
            KeyCode::Char('2') => self.focus = Focus::Registers,
            KeyCode::Char('3') => self.focus = Focus::Memory,
            KeyCode::Char('4') => self.focus = Focus::Flags,
            KeyCode::Char('5') => self.toggle_stack(),
            KeyCode::Char('b') => self.toggle_conditions(),
            // The console is not opened in the takeover: `:` is the guest's
            // key there, and closing the takeover is how the console is
            // reached.
            KeyCode::Char(':') if !takeover => self.toggle_console(),
            KeyCode::Char('x') => self.toggle_screen(),
            KeyCode::Char('e') => self.open_edit(),
            KeyCode::Char('g') => self.open_goto(),
            KeyCode::Char('w') => self.toggle_watchpoint(),
            KeyCode::Esc => self.close_window(),
            KeyCode::Tab => self.focus = self.other_focus(),
            KeyCode::F(6) => self.step_back(),
            KeyCode::F(7) => self.step_over(),
            KeyCode::F(8) => {
                self.step();
            }
            KeyCode::F(5) => self.run_to_the_next_breakpoint(),
            // A breakpoint goes at the cursor, and the cursor is not on the
            // screen while a window holds the listing's place.
            KeyCode::F(9) if !self.window_open() => self.toggle_breakpoint(),
            KeyCode::PageUp if self.focus == Focus::Memory => self.move_memory_page(-1),
            KeyCode::PageDown if self.focus == Focus::Memory => self.move_memory_page(1),
            KeyCode::Up => self.move_cursor(0, -1),
            KeyCode::Down => self.move_cursor(0, 1),
            KeyCode::Left => self.move_cursor(-1, 0),
            KeyCode::Right => self.move_cursor(1, 0),
            // A key the TUI does not bind is the guest's — and in the
            // takeover the key below is the one that reaches it.
            _ if !takeover => self.forward_to_guest(key),
            _ => {}
        }
        // And in the takeover the keys go to the guest, all of them but
        // `Ctrl-C` and the four that run the machine: `F5`, `F6`, `F7` and
        // `F8` act on the machine, and a keystroke written after a step
        // would throw the journal's records away, so the next `F6` could
        // not undo the step.
        let runs_the_machine = matches!(key.code, KeyCode::F(5..=8));
        if takeover && !quitting && !runs_the_machine {
            self.forward_to_guest(key);
        }
        // The cursor never leaves the listing.
        let lines = self.panels().disassembly.len();
        if lines == 0 {
            self.ui.cursor = 0;
        } else {
            self.ui.cursor = self.ui.cursor.min(lines - 1);
        }
    }

    /// Put the key into the guest's keyboard.
    ///
    /// The scan code is the IBM PC's set 1, and the ASCII character is what
    /// the guest reads. A character that is not ASCII is not a keystroke:
    /// it is skipped.
    ///
    /// The key goes to a guest that is asking for one, and only then: a key
    /// typed while the machine is anywhere else would wait in the buffer
    /// until the guest's next `INT 16h`, and the user typed it to browse
    /// the listing. A ring that is full drops the keystroke, and the status
    /// line says so — the door answers whether it took the key, and the TUI
    /// reads the answer.
    ///
    /// The door is the debugger's, and the door is the BIOS's own: both
    /// front ends put their keys into the guest's keyboard the same way.
    fn forward_to_guest(&mut self, key: KeyEvent) {
        if !self.cpu.asking_for_a_key() {
            return;
        }
        let Some((scan_code, ascii)) = key_of(key.code) else {
            return;
        };
        if !self.debugger.push_key(scan_code, ascii) {
            self.status =
                Some("the guest's keyboard buffer is full: the key was dropped".to_string());
        }
    }

    /// The other pane, for `Tab`.
    fn other_focus(&self) -> Focus {
        match self.focus {
            Focus::Disassembly => Focus::Registers,
            Focus::Registers => Focus::Memory,
            Focus::Memory => Focus::Flags,
            Focus::Flags => Focus::Disassembly,
        }
    }

    /// Move the cursor of the pane that has it.
    ///
    /// A window holds the listing's place while it is open, so the arrows
    /// move the window's own cursor and not the listing's cursor.
    fn move_cursor(&mut self, horizontal: i32, vertical: i32) {
        if self.conditions_open {
            self.move_condition_cursor(vertical);
            return;
        }
        if self.stack_open {
            self.move_stack_window(vertical);
            return;
        }
        // The takeover has no cursor of its own: the listing's cursor is
        // not on the screen while the guest's screen holds it, and the
        // keys that act on the listing have nothing to act on.
        if self.screen_open {
            return;
        }
        match self.focus {
            Focus::Disassembly => self.move_listing_cursor(vertical),
            Focus::Registers => self.move_register_cursor(horizontal, vertical),
            Focus::Memory => self.move_memory_cursor(horizontal, vertical),
            Focus::Flags => self.move_flag_cursor(horizontal, vertical),
        }
    }

    /// The conditions pane's cursor: an entry at a time.
    ///
    /// The cursor stays on the listing: it never leaves the entries, and
    /// the listing's own cursor does not move while the pane holds its
    /// place.
    fn move_condition_cursor(&mut self, vertical: i32) {
        let count = self.breakpoints.listing().len();
        if count == 0 {
            self.ui.condition_cursor = 0;
            return;
        }
        let at = self.ui.condition_cursor as i32 + vertical;
        self.ui.condition_cursor = at.clamp(0, count as i32 - 1) as usize;
    }

    /// The stack window, a word at a time.
    ///
    /// The window moves over the stack and the pointer stays where it is,
    /// so the words above the pointer come into view.
    fn move_stack_window(&mut self, vertical: i32) {
        if vertical < 0 {
            self.ui.stack_scroll = self.ui.stack_scroll.wrapping_sub(2);
        } else if vertical > 0 {
            self.ui.stack_scroll = self.ui.stack_scroll.wrapping_add(2);
        }
    }

    /// Open the stack pane where the listing is, or close it again.
    fn toggle_stack(&mut self) {
        if self.stack_open {
            self.close_window();
            return;
        }
        self.stack_open = true;
        // Only one window holds the listing's place: the conditions pane,
        // the console and the guest's screen give way to the stack.
        self.conditions_open = false;
        self.console_open = false;
        self.screen_open = false;
        // The window starts at the pointer: the scroll is the user's own,
        // and it begins at the top of the stack.
        self.ui.stack_scroll = 0;
    }

    /// Open the conditions pane where the listing is, or close it again.
    ///
    /// The conditions are a window and not a fifth column: they take the
    /// listing's place in the main band, the way the stack does.
    fn toggle_conditions(&mut self) {
        if self.conditions_open {
            self.close_window();
            return;
        }
        self.conditions_open = true;
        // Only one window holds the listing's place: the stack, the console
        // and the guest's screen give way to the conditions.
        self.stack_open = false;
        self.console_open = false;
        self.screen_open = false;
        // The cursor starts at the first entry of the listing.
        self.ui.condition_cursor = 0;
    }

    /// Open the console where the listing is, or close it again.
    ///
    /// The console is a window and not a sixth column: it takes the
    /// listing's place in the main band, the way the stack and the
    /// conditions do.
    fn toggle_console(&mut self) {
        if self.console_open {
            self.close_console();
            return;
        }
        self.console_open = true;
        // Only one window holds the listing's place: the stack, the
        // conditions and the guest's screen give way to the console.
        self.stack_open = false;
        self.conditions_open = false;
        self.screen_open = false;
    }

    /// Open the guest's screen, or close it again.
    ///
    /// The screen is a takeover and not a window in the listing's place:
    /// it takes every row of the screen but the status bar, and it shows
    /// the guest's own text page.
    fn toggle_screen(&mut self) {
        if self.screen_open {
            self.close_window();
            return;
        }
        self.screen_open = true;
        // Only one window holds the screen: the stack, the conditions and
        // the console give way to the guest's screen.
        self.stack_open = false;
        self.conditions_open = false;
        self.console_open = false;
    }

    /// Close the console.
    ///
    /// The command line goes with it: a command that was half typed is
    /// abandoned, and the log stays where it is.
    fn close_console(&mut self) {
        self.console_open = false;
        self.console.text.clear();
    }

    /// Close the window that holds the listing's place, whichever it is.
    ///
    /// The stack, the conditions, the console and the guest's screen are
    /// four windows over the same screen, and the listing comes back when
    /// they close.
    fn close_window(&mut self) {
        self.stack_open = false;
        self.conditions_open = false;
        self.screen_open = false;
        self.close_console();
    }

    /// Whether a window holds the listing's place.
    ///
    /// The listing's cursor is not on the screen while a window holds its
    /// place, and the keys that act on the listing have nothing to act on.
    ///
    /// The guest's screen holds the screen itself, and it holds the
    /// listing's place with it: the takeover takes the listing's place
    /// and every other row of the screen with it.
    fn window_open(&self) -> bool {
        self.stack_open || self.conditions_open || self.console_open || self.screen_open
    }

    /// Take the listing, and the window that holds its place gives way to
    /// it.
    fn take_listing(&mut self) {
        self.focus = Focus::Disassembly;
        self.close_window();
    }

    /// The listing's cursor, one line up or down.
    fn move_listing_cursor(&mut self, vertical: i32) {
        if vertical < 0 {
            self.ui.cursor = self.ui.cursor.saturating_sub(1);
        } else if vertical > 0 {
            self.ui.cursor += 1;
        }
    }

    /// The registers panel's cursor, on its two-column grid.
    fn move_register_cursor(&mut self, horizontal: i32, vertical: i32) {
        let last = Register::ALL.len() - 1;
        let row = (self.ui.register_cursor / 2) as i32 + vertical;
        let column = ((self.ui.register_cursor % 2) as i32 + horizontal).clamp(0, 1);
        if row < 0 {
            return;
        }
        self.ui.register_cursor = ((row * 2 + column) as usize).min(last);
    }

    /// The flags panel's cursor, on its three-column grid.
    ///
    /// The flags are drawn three to a row, so the arrows move the cursor
    /// the way the panel is drawn: a flag to the left or to the right, and
    /// a row of three up or down.
    fn move_flag_cursor(&mut self, horizontal: i32, vertical: i32) {
        let last = Flag::ALL.len() - 1;
        let columns = FLAGS_COLUMNS as i32;
        let row = (self.ui.flag_cursor / FLAGS_COLUMNS) as i32 + vertical;
        let column =
            ((self.ui.flag_cursor % FLAGS_COLUMNS) as i32 + horizontal).clamp(0, columns - 1);
        if row < 0 {
            return;
        }
        self.ui.flag_cursor = ((row * columns + column) as usize).min(last);
    }

    /// The memory window's cursor: a byte at a time, or a row of sixteen.
    fn move_memory_cursor(&mut self, horizontal: i32, vertical: i32) {
        let at = i32::from(self.ui.memory_at) + horizontal + vertical * ROW;
        self.ui.memory_at = at.clamp(0, 0xFFFF) as u16;
    }

    /// The memory window's cursor, a page at a time.
    fn move_memory_page(&mut self, pages: i32) {
        let at = i32::from(self.ui.memory_at) + pages * PAGE;
        self.ui.memory_at = at.clamp(0, 0xFFFF) as u16;
    }

    /// Open what is under the cursor for editing.
    ///
    /// A register, a flag or a byte: each of them is edited in place, with
    /// the value typed over it. The conditions pane edits the condition
    /// under its own cursor, the same way.
    fn open_edit(&mut self) {
        if self.conditions_open {
            self.open_condition_edit();
            return;
        }
        let edit = match self.focus {
            Focus::Registers => {
                let Some(register) = Register::ALL.get(self.ui.register_cursor).copied() else {
                    return;
                };
                Edit::Register {
                    register,
                    text: String::new(),
                }
            }
            Focus::Flags => {
                let Some(flag) = Flag::ALL.get(self.ui.flag_cursor).copied() else {
                    return;
                };
                Edit::Flag {
                    flag,
                    text: String::new(),
                }
            }
            Focus::Memory => Edit::Byte {
                segment: self.memory_segment(),
                offset: self.ui.memory_at,
                text: String::new(),
            },
            Focus::Disassembly => return,
        };
        self.ui.edit = Some(edit);
        self.status = None;
    }

    /// Open the condition under the cursor for editing.
    ///
    /// The condition is a text and not a value: it is read by the
    /// evaluator, and it is written through the model's own door.
    fn open_condition_edit(&mut self) {
        let Some(entry) = self.condition_entry() else {
            return;
        };
        self.ui.edit = Some(Edit::Condition {
            segment: entry.segment,
            offset: entry.offset,
            text: String::new(),
        });
        self.status = None;
    }

    /// The entry the conditions cursor is on.
    ///
    /// The listing is the model's own: the pane reads the rows out of the
    /// breakpoints and holds none of its own.
    fn condition_entry(&self) -> Option<Entry> {
        self.breakpoints
            .listing()
            .get(self.ui.condition_cursor)
            .cloned()
    }

    /// A key, while an edit is open.
    fn edit_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.ui.edit = None;
                self.status = None;
            }
            KeyCode::Enter => self.commit_edit(),
            KeyCode::Backspace => {
                if let Some(edit) = &mut self.ui.edit {
                    edit.text_mut().pop();
                }
            }
            KeyCode::Char(character) => {
                if let Some(edit) = &mut self.ui.edit {
                    edit.text_mut().push(character);
                }
            }
            _ => {}
        }
    }

    /// Open the goto, to jump the memory window to an address.
    fn open_goto(&mut self) {
        if self.focus != Focus::Memory {
            return;
        }
        self.ui.goto = Some(Goto {
            text: String::new(),
        });
        self.status = None;
    }

    /// A key, while the goto is open.
    fn goto_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.ui.goto = None;
                self.status = None;
            }
            KeyCode::Enter => self.commit_goto(),
            KeyCode::Backspace => {
                if let Some(goto) = &mut self.ui.goto {
                    goto.text.pop();
                }
            }
            KeyCode::Char(character) => {
                if let Some(goto) = &mut self.ui.goto {
                    goto.text.push(character);
                }
            }
            _ => {}
        }
    }

    /// A key, while the console is open.
    ///
    /// The console takes every key, the way the edit and the goto do: the
    /// characters go on the command line and `Enter` runs what is there.
    ///
    /// The `:` closes the console when the command line is empty; with
    /// text on the line it is a character, because a memory reference is
    /// written `SSSS:OOOO`.
    fn console_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.close_console(),
            KeyCode::Enter => {
                let text = std::mem::take(&mut self.console.text);
                self.run_console_command(&text);
            }
            KeyCode::Backspace => {
                self.console.text.pop();
            }
            KeyCode::Char(':') if self.console.text.is_empty() => self.close_console(),
            KeyCode::Char(character) => self.console.text.push(character),
            _ => {}
        }
    }
}

/// The function keys the set names: the ten of the original keyboard and
/// the two the enhanced one added.
///
/// **They are numbered from one**, so the keys the set names are `F1`
/// through `F12`: a key past them is not a keystroke, and neither is the
/// key before the first.
const FUNCTION_KEYS: u8 = 12;

/// The scan code and the ASCII character of a key.
///
/// The scan code is the IBM PC's set 1. The corpus is local gold, not
/// committed — `re/extracted/` is gitignored — and
/// `re/extracted/app/examples/snake.asm:37`-`:41` names the four arrow
/// codes "bios key codes" and compares the returned `AH` against them.
///
/// A character that is not ASCII is not a keystroke: there is none.
fn key_of(code: KeyCode) -> Option<(u8, u8)> {
    match code {
        KeyCode::Char(character) => {
            if !character.is_ascii() {
                return None;
            }
            let ascii = u8::try_from(character).ok()?;
            Some((scan_code(ascii), ascii))
        }
        KeyCode::Enter => Some((SCAN_ENTER, b'\r')),
        KeyCode::Esc => Some((SCAN_ESCAPE, 0x1B)),
        KeyCode::Backspace => Some((SCAN_BACKSPACE, 0x08)),
        KeyCode::Tab => Some((SCAN_TAB, b'\t')),
        KeyCode::Up => Some((SCAN_UP, 0)),
        KeyCode::Down => Some((SCAN_DOWN, 0)),
        KeyCode::Left => Some((SCAN_LEFT, 0)),
        KeyCode::Right => Some((SCAN_RIGHT, 0)),
        KeyCode::Home => Some((SCAN_HOME, 0)),
        KeyCode::End => Some((SCAN_END, 0)),
        KeyCode::PageUp => Some((SCAN_PAGE_UP, 0)),
        KeyCode::PageDown => Some((SCAN_PAGE_DOWN, 0)),
        KeyCode::Insert => Some((SCAN_INSERT, 0)),
        KeyCode::Delete => Some((SCAN_DELETE, 0)),
        KeyCode::F(number) if (1..=FUNCTION_KEYS).contains(&number) => {
            Some((function_scan_code(number), 0))
        }
        // A key the set has no code for is not a keystroke: it would reach
        // the guest as a NUL, and the guest cannot tell it from a real one.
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The function keys are numbered from one.
    ///
    /// `F(0)` is not a key the set names, and it is not a keystroke: it
    /// would reach the guest as a NUL, and the guest cannot tell it from
    /// a real one.
    #[test]
    fn the_function_keys_are_numbered_from_one() {
        assert_eq!(
            key_of(KeyCode::F(1)),
            Some((SCAN_FUNCTION_FIRST, 0)),
            "F1 is the first function key"
        );
        assert_eq!(
            key_of(KeyCode::F(12)),
            Some((0x58, 0)),
            "and F12 is the last one the set names"
        );
        assert_eq!(key_of(KeyCode::F(0)), None, "F0 is not a key");
        assert_eq!(key_of(KeyCode::F(13)), None, "and F13 is not a key");
    }
}
