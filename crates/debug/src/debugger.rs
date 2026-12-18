//! The debugger's controller: the machine, and the actions that move it.
//!
//! The actions are the debugger's and not the TUI's: the TUI and the GUI
//! are two renderers of the same model, and both of them drive the same
//! machine. So the state and the actions live here, **moved and not
//! duplicated** (`odd/tasks/gui.md` S7), and each front end holds one of
//! these and calls it.
//!
//! Nothing here draws. The panels are the model's own
//! ([`crate::panels::Panels`]), and the front ends draw them.

use emo8067_asm::program::Program;
use emo8067_core::Cpu;
use emo8067_core::regs::Seg;

use crate::breakpoints::{Access, Breakpoints, ConditionError, Kind};
use crate::console::{self, Console};
use crate::expr;
use crate::machine::{self, Machine};
use crate::panels::{Cell, Edit, Flag, Line, Panels, Register, Ui};
use crate::source::SourceView;

/// What the console says when the machine has stopped for good.
const HALTED: &str = "the machine is halted";

/// How many instructions the machine may run before the budget is out.
///
/// The budget bounds the run to the next breakpoint and the step over:
/// both of them may run the machine for a long while, and neither may run
/// it for ever.
const BUDGET: u64 = 100_000;

/// The message the budget's end is said in.
///
/// The run and the step over say it the same way.
fn out_of_budget() -> String {
    format!("the budget of {BUDGET} instructions ran out")
}

/// The debugger: the machine, the state around it, and the actions.
///
/// The state here is the debugger's own: which addresses the machine has
/// been at, and the breakpoints. Everything the panels show is drawn from
/// the model in this crate, which is a pure function of the machine and
/// the UI state struct — and the cursors, the choices and the prompts are
/// in that struct too, because the GUI holds them as well.
#[derive(Clone, Debug)]
pub struct Debugger {
    /// The machine.
    pub cpu: Cpu,
    /// The name of the program, for the title.
    pub name: String,
    /// The program that was opened, when there is one.
    ///
    /// The program carries the source: the assembler writes down where
    /// every line landed, and the source strip is drawn from those lines.
    /// Without a program there is no source and no strip.
    pub program: Option<Program>,
    /// The breakpoints and the watchpoints.
    pub breakpoints: Breakpoints,
    /// The addresses the machine has been at, in order.
    pub executed: Vec<u16>,
    /// The address of the instruction that ran last.
    ///
    /// The step back takes it off the list of what has run: the
    /// instruction is not executed any more. It is the address of the
    /// instruction that ran, and not the address the machine was at when
    /// the step back was pressed — that is the next instruction, which
    /// never ran.
    pub last_ran: Option<u16>,
    /// How many instructions have run.
    pub steps: u64,
    /// The console: its command line, its log and where its next dump
    /// begins.
    ///
    /// The console's commands are the reference's own, and the words it
    /// says are this project's.
    pub console: Console,
    /// The UI's state, which the panels are drawn from.
    ///
    /// The cursors, the choices and the prompts live here: the state is
    /// the debug crate's, because the GUI holds it too.
    pub ui: Ui,
    /// Whether the program has stopped for good.
    pub finished: bool,
    /// What the status line says, when there is something to say.
    pub status: Option<String>,
}

impl Debugger {
    /// The debugger, with an empty machine and no program.
    ///
    /// Without a file the machine is empty: the listing has nothing to show
    /// and the actions still work.
    #[must_use]
    pub fn new() -> Debugger {
        let mut debugger = Debugger {
            cpu: Cpu::new(),
            name: "no program".to_string(),
            program: None,
            breakpoints: Breakpoints::new(),
            executed: Vec::new(),
            last_ran: None,
            steps: 0,
            console: Console::default(),
            ui: Ui::default(),
            finished: false,
            status: None,
        };
        // The journal is on: the step back is one of the actions, and the
        // machine keeps the steps it can undo.
        debugger.cpu.enable_history();
        debugger
    }

    /// Load a program into the machine, and keep it.
    ///
    /// The program carries the source: the assembler writes down where
    /// every line landed, and the source strip is drawn from those lines.
    /// Without a program there is no source and no strip.
    ///
    /// The name of the program is the front end's own: the file's name is
    /// what the title says, and the front end is what knows it.
    pub fn load(&mut self, program: Program) -> Result<(), String> {
        let cpu = machine::load(&program)?;
        self.cpu = cpu;
        // The journal is on, as it is on an empty machine: the step back
        // is one of the actions, and the machine keeps the steps it can
        // undo.
        self.cpu.enable_history();
        self.program = Some(program);
        // The load succeeded: the run state belongs to the new machine
        // and not to the one that was halted before it.
        self.finished = false;
        self.steps = 0;
        self.executed.clear();
        self.last_ran = None;
        self.status = None;
        Ok(())
    }

    /// The panels, drawn from the machine and the UI's state.
    #[must_use]
    pub fn panels(&self) -> Panels {
        self.panels_with(self.ui.disassembly_len)
    }

    /// The panels, with the listing as long as the band that holds it.
    ///
    /// The listing asks the model for as many instructions as the band
    /// holds: the model reads a window of bytes and gives the
    /// instructions it finds in it, and the band says how many of them
    /// are shown.
    #[must_use]
    pub fn panels_with(&self, disassembly_len: usize) -> Panels {
        // The UI's state holds the prompts, so it is copied and not moved.
        let mut ui = self.ui.clone();
        // The listing is as long as the band that holds it.
        ui.disassembly_len = disassembly_len;
        // The screen follows the machine's active video page: the guest
        // draws on the page the BIOS has active, and that is the page the
        // panel shows.
        ui.screen_page = self.cpu.video().page;
        // The listing's anchor, the memory window's segment and the stack
        // window's address are the model's own now: it says where each of
        // them comes from, and both front ends fill them the same way.
        Panels::of(&self.cpu, &ui)
    }

    /// The segment the memory window looks through.
    ///
    /// The goto may name a segment, and the choice is kept: the window
    /// looks through it until another goto names another one. Without one
    /// the window looks through the data segment, the way it always has.
    #[must_use]
    pub fn memory_segment(&self) -> u16 {
        self.ui.memory_segment(&self.cpu)
    }

    /// Where the stack window starts: the stack pointer and the scroll.
    ///
    /// The window follows the pointer, the way the listing follows the
    /// instruction pointer, and the scroll is how far the user has moved it
    /// from there.
    #[must_use]
    pub fn stack_at(&self) -> u16 {
        self.ui.stack_at(&self.cpu)
    }

    /// The source view: the program's own lines, and the machine's place
    /// in them.
    ///
    /// The view is a pure function of the program and of the machine, the
    /// way every other panel is a pure function of the machine and of the
    /// UI's state. `count` is how many lines the strip shows.
    ///
    /// The view is asked again on every draw, so the mark moves with the
    /// machine: a step moves the machine, and the strip follows it.
    #[must_use]
    pub fn source_view(&self, count: usize) -> SourceView {
        let Some(program) = &self.program else {
            return SourceView {
                lines: Vec::new(),
                current: None,
            };
        };
        SourceView::of(program, &self.cpu, count)
    }

    /// Put a keystroke into the guest's keyboard, through the BIOS's door.
    ///
    /// The door is the core's own: the keystroke goes into the buffer the
    /// BIOS keeps in its data area, and never into the machine's memory by
    /// another way. The scan code is the IBM PC's set 1, and the ASCII
    /// character is what the guest reads.
    ///
    /// Both front ends put their keys in through here, so the guest's
    /// keyboard is filled the same way whichever face the user is looking
    /// at.
    ///
    /// The answer says whether the keystroke was taken: a full ring drops
    /// the keystroke, and so does a buffer whose ends the guest scribbled
    /// on.
    pub fn push_key(&mut self, scan_code: u8, ascii: u8) -> bool {
        self.cpu.push_key(scan_code, ascii)
    }

    /// One instruction.
    ///
    /// It is `true` when the machine stopped at a watchpoint: the write
    /// the instruction left hit one, and the machine waits there. Every
    /// path a step goes through — the `F8` key, the `F5` run, the `F7`
    /// step over and the console's `t` and `p` — goes through here, so
    /// they all see it.
    pub fn step(&mut self) -> bool {
        if self.finished {
            return false;
        }
        let at = self.cpu.regs.ip;
        match self.cpu.step() {
            Ok(info) => {
                self.steps += 1;
                self.executed.push(at);
                self.last_ran = Some(at);
                self.ui.cursor = 0;
                if info.opcode == 0xF4 {
                    self.finished = true;
                }
                self.watchpoint_hit()
            }
            Err(error) => {
                self.finished = true;
                self.status = Some(format!("the machine stopped: {error:?}"));
                false
            }
        }
    }

    /// Whether the write the last instruction left hit a watchpoint.
    ///
    /// The watchpoint is the model's own, and the model says whether the
    /// write hit it. The machine stops where it fired, and the status
    /// names the address that was written, the way the console prints its
    /// addresses. An instruction that wrote nothing fires nothing: the
    /// core clears the last write at the start of every instruction, so
    /// the write of the step before is not this step's.
    fn watchpoint_hit(&mut self) -> bool {
        let write = self.cpu.mem.last_write;
        let hit = write.is_some_and(|write| !self.breakpoints.written(Some(write)).hit.is_empty());
        match (hit, write) {
            (true, Some((segment, offset, _))) => {
                self.status = Some(format!("the machine wrote {segment:04X}:{offset:04X}"));
                true
            }
            _ => {
                self.status = None;
                false
            }
        }
    }

    /// Run until a breakpoint, a halt or the end of the budget.
    pub fn run_to_the_next_breakpoint(&mut self) {
        let budget = BUDGET;
        for _ in 0..budget {
            if self.at_breakpoint() {
                self.ui.cursor = 0;
                return;
            }
            let stopped = self.step();
            if stopped || self.finished {
                return;
            }
        }
        self.status = Some(out_of_budget());
    }

    /// Rewind the machine one instruction.
    ///
    /// The core keeps the journal — the registers, the flags and the bytes
    /// the instruction wrote — and this puts them back, so the machine is
    /// where it was before that instruction. The listing's cursor goes
    /// back with it: the listing is anchored at `CS:IP`.
    pub fn step_back(&mut self) {
        let Some(undo) = self.cpu.rewind() else {
            self.status = Some(if self.cpu.history.is_broken() {
                // A step that wrote too much cannot be undone, and the
                // machine's memory has moved past it.
                "the step was too big to undo".to_string()
            } else if self.cpu.history.discarded_by_a_host_write() {
                // A key the host wrote landed outside the journal: undoing
                // the guest's read would leave that key, and the buffer
                // would read as empty with the unread keys hidden.
                "the history was discarded by a key the host wrote".to_string()
            } else if self.cpu.history.is_discarded() {
                // A step that wrote too much threw the recorded steps
                // away: they cannot be undone either.
                "the history was discarded by a step that wrote too much".to_string()
            } else {
                "There are no recorded back steps ....".to_string()
            });
            return;
        };
        self.ui.cursor = 0;
        if undo.counted {
            // The mark this visit contributed goes; an earlier visit to
            // the same instruction keeps the mark it justified.
            let at = undo.regs.ip;
            if let Some(index) = self.executed.iter().rposition(|address| *address == at) {
                self.executed.remove(index);
            }
            self.steps = self.steps.saturating_sub(1);
            self.last_ran = self.executed.last().copied();
        }
        // The debugger follows the machine: the machine is not halted any
        // more, so the debugger is not finished either.
        self.finished = self.cpu.halted;
        self.status = None;
    }

    /// Run a procedure or an interrupt call to its end.
    ///
    /// The core keeps the depth of the calls, and this asks it how deep the
    /// machine is: an instruction that is not a call is stepped once, the
    /// way `F8` does, and a call is run until the depth is back where it
    /// was — which is where the call returns.
    ///
    /// A breakpoint inside the procedure stops it, the way the run does:
    /// the step over may not run past a breakpoint. The place the user
    /// started from is not reached by the step over, and the instruction
    /// there runs as it does under `F8`.
    pub fn step_over(&mut self) {
        let depth = self.cpu.call_depth;
        for _ in 0..BUDGET {
            let stopped = self.step();
            if stopped || self.finished {
                return;
            }
            if self.cpu.call_depth <= depth {
                return;
            }
            if self.at_breakpoint() {
                self.status = Some("the machine stopped at a breakpoint".to_string());
                return;
            }
        }
        self.status = Some(out_of_budget());
    }

    /// Whether the machine is at an address a breakpoint sits on.
    ///
    /// The run asks the same question before every instruction it runs,
    /// and the step over asks it too.
    fn at_breakpoint(&self) -> bool {
        self.breakpoints.stops_at(
            &Machine::new(&self.cpu),
            self.cpu.regs.segment(Seg::Cs),
            self.cpu.regs.ip,
        )
    }

    /// Put a watchpoint on the byte under the memory cursor, or take it
    /// away.
    ///
    /// The watchpoint is the model's own: the conditions pane draws the
    /// model's listing, and the debugger holds no copy of it. It watches
    /// the writes, because a write of the value that was already there is
    /// still a write.
    pub fn toggle_watchpoint(&mut self) {
        let segment = self.memory_segment();
        let offset = self.ui.memory_at;
        if self.breakpoints.unwatch(segment, offset).is_some() {
            return;
        }
        self.breakpoints.watch(segment, offset, Access::Write);
    }

    /// Set a breakpoint at the cursor, or take it away.
    pub fn toggle_breakpoint(&mut self) {
        let panels = self.panels();
        let Some(line) = panels.disassembly.get(self.ui.cursor) else {
            return;
        };
        let address = line.offset;
        let segment = line.segment;
        if self.breakpoints.remove(segment, address).is_some() {
            return;
        }
        let _ = self.breakpoints.add(segment, address, None);
    }

    /// Write the value that was typed into the machine.
    ///
    /// The value is in the reference's own expression language, so the
    /// evaluator that reads the breakpoint conditions reads this one too:
    /// `1234h`, `4660` and `101b` are the same value, and `BX+1` is an
    /// expression.
    ///
    /// What is written depends on what is being edited: a register holds
    /// sixteen bits, a flag holds one bit, and a byte holds eight. A
    /// value that does not fit is refused and the machine is left as it
    /// was. A condition is not a value at all: it is written through the
    /// model's own door.
    pub fn commit_edit(&mut self) {
        let Some(edit) = self.ui.edit.clone() else {
            return;
        };
        let text = edit.text().trim().to_string();
        // A condition that is typed empty takes the condition away, and
        // the breakpoint then always stops: an empty text is not a
        // condition. A value that is typed empty is nothing at all.
        if text.is_empty() {
            if let Edit::Condition { index, id, .. } = &edit {
                self.commit_condition_at(*index, *id, None);
                return;
            }
            self.ui.edit = None;
            self.status = None;
            return;
        }
        let outcome = expr::evaluate(&text, &Machine::new(&self.cpu));
        let value = match outcome {
            Ok(value) => value,
            Err(error) => {
                self.status = Some(error.to_string());
                return;
            }
        };
        match &edit {
            Edit::Register { register, .. } => {
                if !(0..=0xFFFF).contains(&value) {
                    self.status = Some(format!("value out of range: {value}"));
                    return;
                }
                register.write(&mut self.cpu, value as u16);
            }
            Edit::Flag { flag, .. } => {
                if !matches!(value, 0 | 1) {
                    self.status = Some(format!("value out of range: {value}"));
                    return;
                }
                flag.write(&mut self.cpu, value == 1);
            }
            Edit::Byte {
                segment, offset, ..
            } => {
                if !(0..=0xFF).contains(&value) {
                    self.status = Some(format!("value out of range: {value}"));
                    return;
                }
                self.cpu.mem.write_u8(*segment, *offset, value as u8);
            }
            // A condition is not a value: the value was only read to know
            // that the condition reads, and the condition itself is
            // written through the model's own door.
            Edit::Condition { index, id, .. } => {
                self.commit_condition_at(*index, *id, Some(&text));
                return;
            }
        }
        self.ui.edit = None;
        self.status = None;
    }

    /// The edit prompt for the register at the given index.
    #[must_use]
    pub fn register_edit(&self, index: usize) -> Option<Edit> {
        let register = Register::ALL.get(index).copied()?;
        Some(Edit::Register {
            register,
            text: String::new(),
        })
    }

    /// The edit prompt for the flag at the given index.
    #[must_use]
    pub fn flag_edit(&self, index: usize) -> Option<Edit> {
        let flag = Flag::ALL.get(index).copied()?;
        Some(Edit::Flag {
            flag,
            text: String::new(),
        })
    }

    /// The edit prompt for the byte under the memory cursor.
    #[must_use]
    pub fn byte_edit(&self) -> Edit {
        Edit::Byte {
            segment: self.memory_segment(),
            offset: self.ui.memory_at,
            text: String::new(),
        }
    }

    /// The condition prompt for the breakpoint at a listing index.
    ///
    /// Only a breakpoint has a condition: a watchpoint carries none and
    /// the model refuses it. The prompt is bound to the breakpoint's
    /// identity, so a breakpoint removed or replaced while the prompt is
    /// open is refused when the prompt commits.
    ///
    /// # Errors
    /// Returns [`ConditionError::NoBreakpoint`] when the entry is a
    /// watchpoint or there is no breakpoint at that index.
    pub fn condition_edit_at(&self, index: usize) -> Result<Edit, ConditionError> {
        let id = self
            .breakpoints
            .identity(index)
            .ok_or(ConditionError::NoBreakpoint)?;
        let listing = self.breakpoints.listing();
        let entry = listing.get(index).ok_or(ConditionError::NoBreakpoint)?;
        if entry.kind != Kind::Breakpoint {
            return Err(ConditionError::NoBreakpoint);
        }
        Ok(Edit::Condition {
            index,
            id,
            segment: entry.segment,
            offset: entry.offset,
            text: String::new(),
        })
    }

    /// Write the condition into the breakpoint the prompt was opened on.
    fn commit_condition_at(&mut self, index: usize, id: u64, condition: Option<&str>) {
        match self.breakpoints.set_condition_at(index, id, condition) {
            Ok(_) => {
                self.ui.edit = None;
                self.status = None;
            }
            Err(error) => {
                self.status = Some(error.to_string());
            }
        }
    }

    /// Write the condition into the breakpoint.
    ///
    /// The condition goes through the model's own door, `set_condition`, so
    /// the pane holds no second opinion about what a condition is: the
    /// evaluator that reads the breakpoint's condition is the one the
    /// breakpoints use.
    ///
    /// The door has the last word: a watchpoint carries no condition, and
    /// the model says so in its own words. A condition that does not read
    /// was refused before the door was reached, and the old condition
    /// stays where it was.
    pub fn commit_condition(&mut self, segment: u16, offset: u16, condition: Option<&str>) {
        match self.breakpoints.set_condition(segment, offset, condition) {
            Ok(_) => {
                self.ui.edit = None;
                self.status = None;
            }
            Err(error) => {
                self.status = Some(error.to_string());
            }
        }
    }

    /// Jump the memory window to the address that was typed.
    ///
    /// The text is read in the reference's own order: a name of the
    /// program's own names, then a memory reference `SSSS:OOOO`, and then
    /// a bare hexadecimal offset. A text that cannot be read is refused
    /// in the evaluator's own words, the prompt stays open, and the window
    /// does not move.
    pub fn commit_goto(&mut self) {
        let Some(goto) = self.ui.goto.clone() else {
            return;
        };
        let text = goto.text.trim();
        if text.is_empty() {
            self.ui.goto = None;
            self.status = None;
            return;
        }
        match self.target_of(text) {
            Ok(target) => {
                self.ui.memory_at = target.offset;
                // The segment the goto named is kept: the window looks
                // through it until another goto names another one.
                if let Some(segment) = target.segment {
                    self.ui.goto_segment = Some(segment);
                }
                self.ui.goto = None;
                self.status = None;
            }
            Err(error) => {
                self.status = Some(error);
            }
        }
    }

    /// Read the text of a goto, and say where it points.
    ///
    /// The text is read in the reference's own order:
    ///
    /// * a name of the program's own names wins,
    /// * then a memory reference `SSSS:OOOO`,
    /// * and then a bare hexadecimal offset.
    ///
    /// The name comes first because it is the most specific of the three:
    /// the user typed a name and not a number, and the program's own
    /// names are where the program's own things are. The memory reference
    /// comes next because it carries a segment as well as an offset, and
    /// the bare offset comes last because it says nothing but an offset.
    fn target_of(&self, text: &str) -> Result<Target, String> {
        // A name of the program's own names: the address it is at is an
        // offset in the segment the window looks through.
        if let Some(program) = &self.program
            && let Some((_, at)) = program
                .names
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case(text))
        {
            return Ok(Target {
                offset: *at,
                segment: None,
            });
        }
        // A memory reference: `SSSS:OOOO`. The left half may be the name
        // of a segment, and then it is the machine's own value of it.
        if let Some((left, right)) = text.split_once(':') {
            return Ok(Target {
                offset: hexadecimal(right)?,
                segment: Some(self.segment_of(left)?),
            });
        }
        // A bare hexadecimal offset, in the segment the window looks
        // through.
        Ok(Target {
            offset: offset_of(text)?,
            segment: None,
        })
    }

    /// The segment a memory reference names.
    ///
    /// The four segment registers have names, and the machine's own value
    /// of the one that is named is the segment: `DS:0100` is the data
    /// segment the machine holds and not the number thirteen.
    fn segment_of(&self, text: &str) -> Result<u16, String> {
        let segment = match text.trim().to_ascii_uppercase().as_str() {
            "CS" => Seg::Cs,
            "DS" => Seg::Ds,
            "ES" => Seg::Es,
            "SS" => Seg::Ss,
            _ => return hexadecimal(text),
        };
        Ok(self.cpu.regs.segment(segment))
    }

    /// Run the command that was typed, and put what it says in the log.
    ///
    /// The command is read first, and a command that cannot be read is
    /// refused before anything is touched: the machine, the breakpoints and
    /// the counters are left exactly as they were.
    pub fn run_console_command(&mut self, text: &str) {
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        // The console's own message is the last one in the status line.
        self.status = None;
        // The log says what was run, the way a console's own log does, and
        // it says it before the answer: a command that is refused is in
        // the log too.
        self.console.output.push(format!("> {text}"));
        let command = match console::parse(text, &self.cpu) {
            Ok(command) => command,
            Err(refusal) => {
                self.refuse(refusal);
                return;
            }
        };
        match self.run_command(command) {
            Ok(lines) => {
                self.console.output.extend(lines);
                self.trim_console_output();
            }
            Err(refusal) => self.refuse(refusal),
        }
    }

    /// Say that the console cannot do what it was asked.
    ///
    /// The refusal is in the console's own words, and it is in the log and
    /// in the status line. Nothing else is touched: the machine, the
    /// breakpoints and the counters are left as they were.
    fn refuse(&mut self, refusal: console::Refusal) {
        let text = refusal.to_string();
        self.console.output.push(text.clone());
        self.trim_console_output();
        self.status = Some(text);
    }

    /// Keep the log from growing without end.
    ///
    /// The log holds the last thousand lines: the oldest are the ones that
    /// go, because a long session must not grow the UI's memory.
    fn trim_console_output(&mut self) {
        let extra = self
            .console
            .output
            .len()
            .saturating_sub(console::OUTPUT_LINES);
        if extra > 0 {
            self.console.output.drain(0..extra);
        }
    }

    /// Run a command against the machine, and say what it says.
    ///
    /// The commands act on the machine: they read it, they write it and
    /// they step it. The registers and the flags are said as the panels
    /// draw them, so the project grows one format and not two.
    fn run_command(&mut self, command: console::Command) -> Result<Vec<String>, console::Refusal> {
        match command {
            console::Command::Registers => {
                let panels = self.panels();
                let cells = panels.registers.cells();
                let mut lines: Vec<String> = cells.iter().map(register_text).collect();
                // The instruction at `CS:IP` is the listing's own first
                // line: the listing follows the instruction pointer.
                if let Some(line) = panels.disassembly.first() {
                    lines.push(line_text(line));
                }
                Ok(lines)
            }
            console::Command::ReadRegister(register) => {
                let panels = self.panels();
                let cells = panels.registers.cells();
                Ok(cells
                    .iter()
                    .filter(|cell| cell.register == register)
                    .map(register_text)
                    .collect())
            }
            console::Command::WriteRegister { register, value } => {
                // The write goes through the model's own door.
                register.write(&mut self.cpu, value);
                let panels = self.panels();
                let cells = panels.registers.cells();
                Ok(cells
                    .iter()
                    .filter(|cell| cell.register == register)
                    .map(register_text)
                    .collect())
            }
            console::Command::Flags => {
                let panels = self.panels();
                Ok(Flag::ALL
                    .iter()
                    .map(|flag| flag_text(*flag, panels.registers.flag(*flag)))
                    .collect())
            }
            console::Command::ReadFlag(flag) => {
                let panels = self.panels();
                Ok(vec![flag_text(flag, panels.registers.flag(flag))])
            }
            console::Command::WriteFlag { flag, value } => {
                // The write goes through the model's own door.
                flag.write(&mut self.cpu, value);
                let panels = self.panels();
                Ok(vec![flag_text(flag, panels.registers.flag(flag))])
            }
            console::Command::Step => {
                if self.finished {
                    return Ok(vec![HALTED.to_string()]);
                }
                self.step();
                if self.finished {
                    return Ok(vec![
                        self.status.clone().unwrap_or_else(|| HALTED.to_string()),
                    ]);
                }
                let panels = self.panels();
                Ok(panels
                    .disassembly
                    .first()
                    .map(|line| vec![line_text(line)])
                    .unwrap_or_default())
            }
            console::Command::StepOver => {
                if self.finished {
                    return Ok(vec![HALTED.to_string()]);
                }
                self.step_over();
                if self.finished {
                    return Ok(vec![
                        self.status.clone().unwrap_or_else(|| HALTED.to_string()),
                    ]);
                }
                let panels = self.panels();
                Ok(panels
                    .disassembly
                    .first()
                    .map(|line| vec![line_text(line)])
                    .unwrap_or_default())
            }
            console::Command::Dump { address, count } => {
                let (segment, offset) = match address {
                    Some(address) => (self.segment_of_address(address.segment), address.offset),
                    None => match self.console.dump {
                        Some(dump) => (dump.segment, dump.next()),
                        None => (self.cpu.regs.segment(Seg::Cs), self.cpu.regs.ip),
                    },
                };
                let bytes: Vec<u8> = (0..count)
                    .map(|index| {
                        self.cpu
                            .mem
                            .read_u8(segment, offset.wrapping_add(index as u16))
                    })
                    .collect();
                let mut lines = Vec::new();
                for (row, chunk) in bytes.chunks(16).enumerate() {
                    let at = offset.wrapping_add((row * 16) as u16);
                    lines.push(console::dump_row(segment, at, chunk));
                }
                // The console keeps where its last dump was, so that a
                // bare `d` shows the next block.
                self.console.dump = Some(console::Dump {
                    segment,
                    offset,
                    count,
                });
                Ok(lines)
            }
            console::Command::ReadPort { port, word } => {
                let mut bus = self.cpu.bus.borrow_mut();
                Ok(vec![if word {
                    let value = bus.read_word(port);
                    format!("port {port:04X} = {value:04X}")
                } else {
                    let value = bus.read(port);
                    format!("port {port:04X} = {value:02X}")
                }])
            }
            console::Command::WritePort { port, value, word } => {
                {
                    let mut bus = self.cpu.bus.borrow_mut();
                    if word {
                        bus.write_word(port, value);
                    } else {
                        bus.write(port, value as u8);
                    }
                }
                Ok(vec![if word {
                    format!("wrote {value:04X} to port {port:04X}")
                } else {
                    format!("wrote {value:02X} to port {port:04X}")
                }])
            }
            console::Command::Compare {
                first,
                count,
                second,
            } => {
                let first_segment = self.segment_of_address(first.segment);
                let second_segment = self.segment_of_address(second.segment);
                let mut lines = Vec::new();
                for index in 0..count {
                    let at = index as u16;
                    let one = self
                        .cpu
                        .mem
                        .read_u8(first_segment, first.offset.wrapping_add(at));
                    let other = self
                        .cpu
                        .mem
                        .read_u8(second_segment, second.offset.wrapping_add(at));
                    // Only the bytes that differ are said: "The command
                    // outputs only those addresses with values that are
                    // different. Equal bytes are not printed out."
                    if one != other {
                        lines.push(console::compare_row(
                            first_segment,
                            first.offset.wrapping_add(at),
                            one,
                            second_segment,
                            second.offset.wrapping_add(at),
                            other,
                        ));
                    }
                }
                Ok(lines)
            }
        }
    }

    /// The segment an address of the console is in.
    ///
    /// The segment is the one the address named, and the code segment when
    /// it named none: "If no segment is specified CS is used by default."
    fn segment_of_address(&self, segment: Option<console::Segment>) -> u16 {
        match segment {
            Some(console::Segment::Register(seg)) => self.cpu.regs.segment(seg),
            Some(console::Segment::Number(number)) => number,
            None => self.cpu.regs.segment(Seg::Cs),
        }
    }
}

impl Default for Debugger {
    fn default() -> Self {
        Self::new()
    }
}

/// Where a goto's text points: the offset, and the segment when the text
/// named one.
struct Target {
    /// The offset the window goes to.
    offset: u16,
    /// The segment the window looks through, when the text named one.
    segment: Option<u16>,
}

/// The text of a register cell: the name of the register and its value.
///
/// The console prints the registers as the panel draws them, so the text
/// is made here and used in both places: the project grows one format and
/// not two.
#[must_use]
pub fn register_text(cell: &Cell) -> String {
    format!("{} {:04X}", cell.register.name(), cell.value)
}

/// The text of a flag: the name of the flag and its value.
///
/// The console prints the flags as the panel draws them, so the text is
/// made here and used in both places.
#[must_use]
pub fn flag_text(flag: Flag, value: bool) -> String {
    format!("{} {}", flag.name(), if value { "1" } else { "0" })
}

/// The text of a line of the disassembly: the address, the bytes and the
/// instruction.
///
/// The console says the instruction at `CS:IP` as the listing draws it,
/// so the text is made here and used in both places.
#[must_use]
pub fn line_text(line: &Line) -> String {
    format!(
        "{:04X}:{:04X}  {:<12}  {}",
        line.segment,
        line.offset,
        bytes_of(line),
        line.text
    )
}

/// The bytes of an instruction, as hex.
///
/// The listing draws the bytes of an instruction and the console says
/// them, and both of them say them the same way.
#[must_use]
pub fn bytes_of(line: &Line) -> String {
    line.bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Read a hexadecimal offset, the way the reference types one.
///
/// The reference types an address in hexadecimal and needs no suffix for
/// it: `0100` is the same address as `100h`. A text that cannot be read
/// is refused in the evaluator's own words.
fn offset_of(text: &str) -> Result<u16, String> {
    let trimmed = text.trim();
    let digits = trimmed.strip_suffix(['h', 'H']).unwrap_or(trimmed);
    hexadecimal(digits)
}

/// Read a plain hexadecimal number, with no suffix.
///
/// The two halves of a memory reference are written the way the reference
/// writes them: `SSSS:OOOO`, with no suffix at all.
fn hexadecimal(text: &str) -> Result<u16, String> {
    u16::from_str_radix(text.trim(), 16).map_err(|_| bad_syntax())
}

/// The refusal of a text that cannot be read, in the evaluator's own
/// words.
fn bad_syntax() -> String {
    expr::Error::BadSyntax.to_string()
}
