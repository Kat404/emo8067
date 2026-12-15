//! The window's drawing.
//!
//! The drawing is a pure function of the panel model: the rows come from
//! `Panels`, and the widget only draws them. A window that needs a display
//! is not a test, so the part that can be tested is the part that is pure.
//!
//! **Every panel is in the window and none of them is behind a key.** The
//! GUI's own argument for existing is that a panel is one click away, and a
//! panel that is always on the screen is nearer than that.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use egui::containers::Panel;
use egui::{CentralPanel, RichText, ScrollArea};
use emo8067_debug::breakpoints::{Entry, Kind, detail_of, kind_of};
use emo8067_debug::bytes_of;
use emo8067_debug::console::Console;
use emo8067_debug::panels::{Edit, Flag, Panels, ScreenView, Ui as State};
use emo8067_debug::source::SourceView;

use crate::app::{App, EditTarget};
use crate::theme;

/// The marker of a breakpoint.
const BREAKPOINT: &str = "◆";

/// The marker of a watchpoint.
const WATCHPOINT: &str = "◇";

/// The bytes a row of the memory window holds.
const BYTES_PER_ROW: usize = 8;

/// Where the machine is: the address the listing is anchored on, and the
/// instruction that carries the marker.
///
/// The machine's `CS:IP` is read once, and both the listing's start and
/// the marker of the current row come from it, so the two cannot disagree.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Here {
    /// The segment the machine is in.
    pub segment: u16,
    /// The offset the instruction pointer holds.
    pub offset: u16,
}

/// One row of the listing: what the window shows of one instruction.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Row {
    /// The address the instruction is at.
    pub address: String,
    /// The instruction's bytes, in hex.
    pub bytes: String,
    /// The instruction's text.
    pub text: String,
    /// Whether the machine is at this instruction.
    pub here: bool,
}

/// One register, as the panel shows it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RegisterRow {
    /// The name of the register.
    pub name: &'static str,
    /// The value the machine holds in it, or what is being typed over it.
    pub value: String,
    /// Whether the cursor is on it.
    pub cursor: bool,
}

/// One flag, as the panel shows it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FlagRow {
    /// The name of the flag.
    pub name: &'static str,
    /// The value the flag holds, or what is being typed over it.
    pub value: String,
    /// Whether the cursor is on it.
    pub cursor: bool,
}

/// One row of the memory window.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MemoryRow {
    /// The address the row is at.
    pub address: String,
    /// The bytes of the row, as hex.
    pub bytes: Vec<String>,
    /// The same bytes as characters.
    pub printable: String,
    /// The byte the cursor is on, if it is in this row.
    pub cursor: Option<usize>,
}

/// One row of the stack panel.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct StackRow {
    /// The offset the word is at.
    pub address: String,
    /// The value of the word.
    pub value: String,
    /// Whether the stack pointer is at it.
    pub pointer: bool,
}

/// One row of the conditions listing.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ConditionRow {
    /// The marker of the kind: a breakpoint or a watchpoint.
    pub glyph: &'static str,
    /// The address the entry is at.
    pub address: String,
    /// What the entry is called.
    pub kind: &'static str,
    /// What the entry carries.
    pub detail: String,
    /// Whether the cursor is on it.
    pub cursor: bool,
}

/// One row of the source strip.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SourceRow {
    /// The number the source gave the line.
    pub number: usize,
    /// The line's own text.
    pub text: String,
    /// Whether the machine is stopped at it.
    pub current: bool,
}

/// The console's panel: the log of what the commands said, and the command
/// line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ConsoleView {
    /// The log: one line at a time, the oldest first.
    pub log: Vec<String>,
    /// The command line: what has been typed.
    pub line: String,
}

/// The listing: the panel model's own disassembly, one row per instruction.
///
/// The rows are the model's own: the GUI reads the machine nowhere else,
/// and it reads the model for everything it shows.
#[must_use]
pub fn listing(panels: &Panels, here: Here) -> Vec<Row> {
    panels
        .disassembly
        .iter()
        .map(|line| Row {
            address: format!("{:04X}:{:04X}", line.segment, line.offset),
            bytes: bytes_of(line),
            text: line.text.clone(),
            here: line.offset == here.offset && line.segment == here.segment,
        })
        .collect()
}

/// The registers panel's rows: the machine's registers, in the order the
/// panel shows them.
#[must_use]
pub fn registers_rows(panels: &Panels, state: &State) -> Vec<RegisterRow> {
    panels
        .registers
        .cells()
        .iter()
        .enumerate()
        .map(|(index, cell)| RegisterRow {
            name: cell.register.name(),
            // The value that is being typed over the register is shown in
            // place of the one the machine holds.
            value: match state.edit.as_ref() {
                Some(Edit::Register { register, text }) if *register == cell.register => {
                    text.clone()
                }
                _ => format!("{:04X}", cell.value),
            },
            cursor: index == state.register_cursor,
        })
        .collect()
}

/// The flags panel's rows: the nine flags and their values.
#[must_use]
pub fn flags_rows(panels: &Panels, state: &State) -> Vec<FlagRow> {
    Flag::ALL
        .iter()
        .enumerate()
        .map(|(index, flag)| FlagRow {
            name: flag.name(),
            value: match state.edit.as_ref() {
                Some(Edit::Flag { flag: edited, text }) if edited == flag => text.clone(),
                _ => {
                    if panels.registers.flag(*flag) {
                        "1".to_string()
                    } else {
                        "0".to_string()
                    }
                }
            },
            cursor: index == state.flag_cursor,
        })
        .collect()
}

/// The memory window's rows: the bytes around the cursor, and the printable
/// side beside them.
#[must_use]
pub fn memory_rows(panels: &Panels, state: &State, per_row: usize) -> Vec<MemoryRow> {
    let view = &panels.memory;
    let per_row = per_row.max(1);
    let mut rows = Vec::new();
    for index in (0..view.bytes.len()).step_by(per_row) {
        let end = (index + per_row).min(view.bytes.len());
        let bytes = view.bytes[index..end]
            .iter()
            .enumerate()
            .map(|(offset, byte)| {
                // The byte that is being edited shows what has been typed
                // over it, the way the register under the cursor does.
                let at = view.window_at.wrapping_add((index + offset) as u16);
                match state.edit.as_ref() {
                    Some(Edit::Byte {
                        segment,
                        offset: edited,
                        text,
                    }) if *segment == view.segment && *edited == at => text.clone(),
                    _ => format!("{byte:02X}"),
                }
            })
            .collect::<Vec<String>>();
        let printable: String = view.ascii.chars().skip(index).take(per_row).collect();
        rows.push(MemoryRow {
            address: format!("{:04X}", view.window_at.wrapping_add(index as u16)),
            bytes,
            printable,
            cursor: (index..end).position(|at| at == view.cursor),
        });
    }
    rows
}

/// The stack panel's rows: the words on the stack, and the pointer among
/// them.
///
/// The stack window starts where the controller says it starts, and the
/// rows are the words from there: the GUI does not ask the machine where
/// the window begins.
#[must_use]
pub fn stack_rows(panels: &Panels, at: u16) -> Vec<StackRow> {
    let view = &panels.stack;
    view.words
        .iter()
        .enumerate()
        .map(|(index, word)| {
            let offset = at.wrapping_add(2u16.wrapping_mul(index as u16));
            StackRow {
                address: format!("{offset:04X}"),
                value: format!("{word:04X}"),
                pointer: offset == view.sp,
            }
        })
        .collect()
}

/// The conditions listing's rows: the breakpoints and the watchpoints, and
/// what each one carries.
#[must_use]
pub fn condition_rows(entries: &[Entry], state: &State) -> Vec<ConditionRow> {
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            // The entry under the cursor is edited in place, and it shows
            // what has been typed over it, the way the register under the
            // cursor does.
            let detail = match state.edit.as_ref() {
                Some(Edit::Condition {
                    index: edited,
                    segment,
                    offset,
                    text,
                    ..
                }) if *edited == index && *segment == entry.segment && *offset == entry.offset => {
                    text.clone()
                }
                _ => detail_of(entry),
            };
            ConditionRow {
                glyph: match entry.kind {
                    Kind::Breakpoint => BREAKPOINT,
                    Kind::Watchpoint(_) => WATCHPOINT,
                },
                address: format!("{:04X}:{:04X}", entry.segment, entry.offset),
                kind: kind_of(entry.kind),
                detail,
                cursor: index == state.condition_cursor,
            }
        })
        .collect()
}

/// The source strip's rows: the program's own lines, and the one the
/// machine is stopped at.
#[must_use]
pub fn source_rows(view: &SourceView) -> Vec<SourceRow> {
    view.lines
        .iter()
        .enumerate()
        .map(|(index, line)| SourceRow {
            number: line.number,
            // The model keeps the truth: the drawing tidies the line, and
            // the space at its end is not part of the source.
            text: line.text.trim_end().to_string(),
            current: view.current == Some(index),
        })
        .collect()
}

/// The console's panel: the log and the command line.
#[must_use]
pub fn console_view(console: &Console) -> ConsoleView {
    ConsoleView {
        log: console.output.clone(),
        line: console.text.clone(),
    }
}

/// One cell of the guest's text page, as the window draws it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TextCell {
    /// The character the guest wrote.
    pub character: char,
    /// The colour of the character: the DAC's own.
    pub foreground: egui::Color32,
    /// The colour of the cell's ground: the DAC's own.
    pub background: egui::Color32,
    /// Whether the cursor is on this cell.
    pub cursor: bool,
}

/// The guest's screen, as the window draws it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Screen {
    /// The graphical mode: the framebuffer's pixels, one to a pixel.
    Graphics {
        /// The framebuffer's width, in pixels.
        width: usize,
        /// The framebuffer's height, in pixels.
        height: usize,
        /// The colour of every pixel, row by row: the DAC's own.
        pixels: Vec<egui::Color32>,
    },
    /// A text mode: the page's character grid.
    Text {
        /// The columns the page has.
        columns: usize,
        /// The rows the page has.
        rows: usize,
        /// The cells of the page, row by row.
        cells: Vec<TextCell>,
    },
}

/// The guest's screen, drawn from the model.
///
/// The model is the product: the framebuffer's bytes are the pixels and
/// the page's cells are the characters. The GUI reads the model and
/// nothing else — not the machine's memory, and not the framebuffer
/// again.
///
/// The picture is mapped on every frame it is drawn: the graphical mode's
/// sixty-four thousand pixels, one colour each. The model is a snapshot,
/// so the picture is as fresh as the snapshot is — the panels' own
/// invalidation is T5's.
#[must_use]
pub fn screen(view: &ScreenView) -> Screen {
    match &view.graphics {
        Some(graphics) => Screen::Graphics {
            width: graphics.width,
            height: graphics.height,
            // Every byte of the framebuffer is a colour the DAC names.
            pixels: graphics
                .pixels
                .iter()
                .map(|index| theme::pixel(*index))
                .collect(),
        },
        None => Screen::Text {
            columns: view.columns,
            rows: view.rows,
            cells: text_cells(view),
        },
    }
}

/// The text page's cells, as the panel draws them.
///
/// The character is the guest's own, the colours are the DAC's, and the
/// cursor is where the BIOS says it is.
#[must_use]
pub fn text_cells(view: &ScreenView) -> Vec<TextCell> {
    view.cells
        .iter()
        .enumerate()
        .map(|(index, cell)| {
            let (foreground, background) = theme::guest(cell.foreground(), cell.background());
            TextCell {
                character: cell.character,
                foreground,
                background,
                cursor: view
                    .cursor
                    .is_some_and(|cursor| cursor.row * view.columns + cursor.column == index),
            }
        })
        .collect()
}

/// The Id the guest screen's window keeps its open flag under.
#[must_use]
pub fn screen_window_id() -> egui::Id {
    egui::Id::new("guest screen")
}

/// Whether the guest screen's window is open.
///
/// The window is open until it is closed, and it is closed by its own close
/// button: the flag lives in egui's memory, between the frames.
pub fn screen_window_open(ctx: &egui::Context) -> bool {
    let id = screen_window_id();
    ctx.memory_mut(|memory| *memory.data.get_temp_mut_or_insert_with(id, || true))
}

/// The guest's screen, in its own window.
///
/// The window is the GUI's mirror of the TUI's takeover: it draws the page
/// over the debugger's panels. It is open by default and it can be closed;
/// the action that opens it again is T5's.
pub fn screen_window(ctx: &egui::Context, screen: &Screen) {
    screen_window_with(ctx, |ui| draw_screen(ui, screen));
}

/// The guest's screen, drawn from the panel model's view directly.
fn screen_window_view(ctx: &egui::Context, view: &ScreenView) {
    screen_window_with(ctx, |ui| draw_screen_view(ui, view));
}

/// The guest screen's window around whatever draws its picture.
fn screen_window_with(ctx: &egui::Context, mut draw: impl FnMut(&mut egui::Ui)) {
    let id = screen_window_id();
    let mut open = ctx.memory_mut(|memory| *memory.data.get_temp_mut_or_insert_with(id, || true));
    egui::Window::new("guest screen")
        .open(&mut open)
        .show(ctx, |ui| draw(ui));
    // The window's own close button has the say, and the flag is the
    // window's state: it lives between the frames.
    ctx.memory_mut(|memory| memory.data.insert_temp(id, open));
}

/// The screen, as it is drawn: the framebuffer's pixels, or the character
/// grid.
fn draw_screen(ui: &mut egui::Ui, screen: &Screen) {
    match screen {
        Screen::Graphics {
            width,
            height,
            pixels,
        } => {
            let texture = screen_texture(ui.ctx(), *width, *height, pixels);
            draw_texture(ui, &texture);
        }
        Screen::Text { columns, cells, .. } => {
            let key = text_cells_key(ui, *columns, cells);
            let galley = cached_galley(ui, "guest screen galley", key, || {
                text_galley(ui, *columns, cells)
            });
            ui.label(galley);
        }
    }
}

/// The screen's picture, drawn from the panel model's view.
///
/// The view is the model's own: the framebuffer bytes become colours only
/// when the bytes change, and the character grid becomes a galley only
/// when the cells change.
fn draw_screen_view(ui: &mut egui::Ui, view: &ScreenView) {
    match &view.graphics {
        Some(graphics) => {
            let texture = view_texture(ui.ctx(), graphics.width, graphics.height, &graphics.pixels);
            draw_texture(ui, &texture);
        }
        None => {
            let key = view_text_key(ui, view);
            let galley = cached_galley(ui, "guest screen galley view", key, || {
                let cells = text_cells(view);
                text_galley(ui, view.columns, &cells)
            });
            ui.label(galley);
        }
    }
}

/// Draw a texture as the guest's picture, one guest pixel to a point.
fn draw_texture(ui: &mut egui::Ui, texture: &egui::TextureHandle) {
    // The image is the framebuffer's own size — a guest pixel to a point —
    // and the nearest of neighbours, so that a scaled picture keeps the
    // DAC's own colours and never a blend.
    ui.add(egui::Image::new(texture).texture_options(egui::TextureOptions::NEAREST));
}

/// The cache of the screen's texture: the hash of what it shows and the
/// uploaded texture.
#[derive(Clone)]
struct TextureCache {
    key: u64,
    texture: egui::TextureHandle,
}

/// The cache of the character grid: the hash of its contents and the
/// laid-out galley.
#[derive(Clone)]
struct GalleyCache {
    key: u64,
    galley: std::sync::Arc<egui::text::Galley>,
}

/// Hash the width, height and pixels of a picture.
fn picture_key<T: Hash>(width: usize, height: usize, pixels: &[T]) -> u64 {
    let mut hasher = DefaultHasher::new();
    width.hash(&mut hasher);
    height.hash(&mut hasher);
    pixels.hash(&mut hasher);
    hasher.finish()
}

/// Hash the font the character grid is laid out with.
fn font_key(ui: &egui::Ui, hasher: &mut DefaultHasher) {
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    font.size.to_bits().hash(hasher);
    match font.family {
        egui::FontFamily::Proportional => 0u8.hash(hasher),
        egui::FontFamily::Monospace => 1u8.hash(hasher),
        egui::FontFamily::Name(name) => {
            2u8.hash(hasher);
            name.hash(hasher);
        }
    }
    ui.ctx().pixels_per_point().to_bits().hash(hasher);
}

/// Hash the characters and colours of a text screen.
fn text_cells_key(ui: &egui::Ui, columns: usize, cells: &[TextCell]) -> u64 {
    let mut hasher = DefaultHasher::new();
    columns.hash(&mut hasher);
    for cell in cells {
        cell.character.hash(&mut hasher);
        cell.foreground.hash(&mut hasher);
        cell.background.hash(&mut hasher);
        cell.cursor.hash(&mut hasher);
    }
    font_key(ui, &mut hasher);
    hasher.finish()
}

/// Hash the panel model's text view.
fn view_text_key(ui: &egui::Ui, view: &ScreenView) -> u64 {
    let mut hasher = DefaultHasher::new();
    view.columns.hash(&mut hasher);
    for cell in &view.cells {
        cell.character.hash(&mut hasher);
        cell.attribute.hash(&mut hasher);
    }
    view.cursor
        .map(|cursor| (cursor.row, cursor.column))
        .hash(&mut hasher);
    font_key(ui, &mut hasher);
    hasher.finish()
}

/// The texture of the guest's screen.
///
/// The framebuffer is cached by the hash of its pixels: an unchanged
/// picture is the same texture and nothing is compared or uploaded again.
/// A changed picture is mapped and uploaded once. Its size and bytes are
/// one thing: the image is width by height pixels.
pub fn screen_texture(
    ctx: &egui::Context,
    width: usize,
    height: usize,
    pixels: &[egui::Color32],
) -> egui::TextureHandle {
    let key = picture_key(width, height, pixels);
    let id = egui::Id::new("guest screen texture");
    if let Some(cache) = ctx.memory(|memory| memory.data.get_temp::<TextureCache>(id))
        && cache.key == key
    {
        return cache.texture;
    }
    debug_assert_eq!(
        pixels.len(),
        width * height,
        "the framebuffer's pixels and its size agree"
    );
    let image = egui::ColorImage::new([width, height], pixels.to_vec());
    let texture = ctx.load_texture("guest screen", image, egui::TextureOptions::NEAREST);
    ctx.memory_mut(|memory| {
        memory.data.insert_temp(
            id,
            TextureCache {
                key,
                texture: texture.clone(),
            },
        );
    });
    texture
}

/// The texture of a framebuffer view, mapped from the guest's bytes only
/// when the bytes change.
fn view_texture(
    ctx: &egui::Context,
    width: usize,
    height: usize,
    pixels: &[u8],
) -> egui::TextureHandle {
    let key = picture_key(width, height, pixels);
    let id = egui::Id::new("guest screen texture view");
    if let Some(cache) = ctx.memory(|memory| memory.data.get_temp::<TextureCache>(id))
        && cache.key == key
    {
        return cache.texture;
    }
    debug_assert_eq!(
        pixels.len(),
        width * height,
        "the framebuffer's pixels and its size agree"
    );
    let colors: Vec<egui::Color32> = pixels.iter().map(|byte| theme::pixel(*byte)).collect();
    let image = egui::ColorImage::new([width, height], colors);
    let texture = ctx.load_texture("guest screen", image, egui::TextureOptions::NEAREST);
    ctx.memory_mut(|memory| {
        memory.data.insert_temp(
            id,
            TextureCache {
                key,
                texture: texture.clone(),
            },
        );
    });
    texture
}

/// The galley under a cache id, or the one built and kept on a miss.
fn cached_galley(
    ui: &egui::Ui,
    name: &str,
    key: u64,
    build: impl FnOnce() -> std::sync::Arc<egui::text::Galley>,
) -> std::sync::Arc<egui::text::Galley> {
    let id = egui::Id::new(name);
    if let Some(cache) = ui
        .ctx()
        .memory(|memory| memory.data.get_temp::<GalleyCache>(id))
        && cache.key == key
    {
        return cache.galley;
    }
    let galley = build();
    ui.ctx().memory_mut(|memory| {
        memory.data.insert_temp(
            id,
            GalleyCache {
                key,
                galley: galley.clone(),
            },
        );
    });
    galley
}

/// The character grid, laid out as one galley.
///
/// Every cell is a section of its own, so the character keeps its own
/// colour and its own ground, and the cursor's cell is underlined — the
/// TUI's own drawing, in egui's own way.
fn text_galley(
    ui: &egui::Ui,
    columns: usize,
    cells: &[TextCell],
) -> std::sync::Arc<egui::text::Galley> {
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let mut job = egui::text::LayoutJob::default();
    // The grid is a grid: the rows are not wrapped, and the spaces among
    // the cells keep their ground.
    job.wrap.max_width = f32::INFINITY;
    job.keep_trailing_whitespace = true;
    let columns = columns.max(1);
    for (index, cell) in cells.iter().enumerate() {
        let format = egui::text::TextFormat {
            font_id: font.clone(),
            color: cell.foreground,
            background: cell.background,
            underline: if cell.cursor {
                egui::Stroke::new(1.0, cell.foreground)
            } else {
                egui::Stroke::NONE
            },
            ..egui::text::TextFormat::default()
        };
        if index > 0 && index % columns == 0 {
            // The end of the row: the next cell is on the next line.
            job.append("\n", 0.0, format.clone());
        }
        let mut bytes = [0u8; 4];
        job.append(cell.character.encode_utf8(&mut bytes), 0.0, format);
    }
    ui.painter().fonts_mut(|fonts| fonts.layout_job(job))
}

/// The window: the debugger's panels, all of them at once.
pub fn window(ui: &mut egui::Ui, app: &mut App) {
    Panel::top("header").show(ui, |ui| {
        header(ui, app);
    });
    Panel::left("registers").show(ui, |ui| {
        registers_panel(ui, app);
    });
    Panel::right("memory").show(ui, |ui| {
        memory_panel(ui, app);
    });
    Panel::bottom("console").show(ui, |ui| {
        console_panel(ui, app);
    });
    CentralPanel::default().show(ui, |ui| {
        disassembly_panel(ui, app);
    });
    // The guest's screen is a window of its own, over the panels: the
    // GUI's mirror of the TUI's takeover. The picture is mapped only
    // while the window is open: a closed window draws nothing, and the
    // graphical mode's picture is sixty-four thousand pixels.
    if screen_window_open(ui.ctx()) {
        screen_window_view(ui.ctx(), &app.panels.screen);
    }
}

/// The header: the program's name, the machine's state, and the actions.
///
/// **Every action is a button, and the keys beside it do the same.** The
/// panel model is the product and the window is its renderer, and the
/// user reaches every action of the debugger without a keymap (S6).
fn header(ui: &mut egui::Ui, app: &mut App) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(&app.name)
                .strong()
                .color(theme::TEXT_SECONDARY),
        );
        let (glyph, word, colour) = if app.finished {
            ("○", "HALTED", theme::TEXT_MUTED)
        } else {
            ("●", "RUNNING", theme::ACCENT)
        };
        ui.label(RichText::new(format!("{glyph} {word}")).color(colour));
        ui.separator();
        if ui.button("step (F8)").clicked() {
            app.step();
        }
        if ui.button("step back (F6)").clicked() {
            app.step_back();
        }
        if ui.button("step over (F7)").clicked() {
            app.step_over();
        }
        if ui.button("run (F5)").clicked() {
            app.run_to_the_next_breakpoint();
        }
        if ui.button("breakpoint (F9)").clicked() {
            app.toggle_breakpoint();
        }
        if ui.button("watchpoint (W)").clicked() {
            app.toggle_watchpoint();
        }
        if ui.button("screen").clicked() {
            app.toggle_screen(ui.ctx());
        }
    });
    ui.horizontal(|ui| {
        // What an edit is about: the GUI shows every panel at once, and
        // the user says which one the edit is for.
        egui::ComboBox::from_label("edit")
            .selected_text(app.edit_target.name())
            .show_ui(ui, |ui| {
                for (target, name) in EditTarget::ALL {
                    ui.selectable_value(&mut app.edit_target, target, name);
                }
            });
        if ui.button("edit (E)").clicked() {
            app.open_edit();
        }
        if ui.button("goto (G)").clicked() {
            app.open_goto();
        }
        // What the debugger says: the status is the controller's own.
        if let Some(status) = &app.status {
            ui.label(RichText::new(status).color(theme::TEXT_PRIMARY));
        }
    });
    // The prompts: the edit and the goto are the shared ones, and the
    // value that is typed into them is written by the controller.
    edit_prompt(ui, app);
    goto_prompt(ui, app);
}

/// The edit prompt: what is being edited, what was typed, and the two
/// buttons that end it.
fn edit_prompt(ui: &mut egui::Ui, app: &mut App) {
    let Some(edit) = app.ui.edit.as_ref() else {
        return;
    };
    let label = edit_label(edit);
    // The text is a copy: the widget edits the copy, and the copy goes
    // back into the prompt before the prompt is committed.
    let mut text = edit.text().to_string();
    let mut commit = false;
    let mut cancel = false;
    let mut field = None;
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(theme::TEXT_SECONDARY));
        field = Some(
            ui.add(
                egui::TextEdit::singleline(&mut text)
                    .id_salt("edit")
                    .desired_width(160.0),
            ),
        );
        commit = ui.button("commit").clicked();
        cancel = ui.button("cancel").clicked();
    });
    // The prompt takes the keyboard the moment it is up: the keys go to
    // the field, and not to the guest. The TUI's prompts are modal, and
    // this one is too.
    if let Some(field) = field {
        field.request_focus();
    }
    // The text goes back into the prompt every frame: the widget edits a
    // copy, and the copy is the prompt's. A copy that went back only when
    // the prompt was committed would lose what was typed.
    if let Some(edit) = app.ui.edit.as_mut() {
        *edit.text_mut() = text;
    }
    if commit {
        app.commit_edit();
    }
    if cancel {
        app.cancel();
    }
}

/// The goto prompt: the address, and the two buttons that end it.
fn goto_prompt(ui: &mut egui::Ui, app: &mut App) {
    let Some(goto) = app.ui.goto.as_ref() else {
        return;
    };
    let mut text = goto.text.clone();
    let mut go = false;
    let mut cancel = false;
    let mut field = None;
    ui.horizontal(|ui| {
        ui.label(RichText::new("goto").color(theme::TEXT_SECONDARY));
        field = Some(
            ui.add(
                egui::TextEdit::singleline(&mut text)
                    .id_salt("goto")
                    .desired_width(160.0),
            ),
        );
        go = ui.button("go").clicked();
        cancel = ui.button("cancel").clicked();
    });
    // The prompt takes the keyboard the moment it is up: the keys go to
    // the field, and not to the guest.
    if let Some(field) = field {
        field.request_focus();
    }
    // The address goes back into the prompt every frame: the widget edits
    // a copy, and the copy is the prompt's.
    if let Some(goto) = app.ui.goto.as_mut() {
        goto.text = text;
    }
    if go {
        app.commit_goto();
    }
    if cancel {
        app.cancel();
    }
}

/// What the edit prompt says it is about.
fn edit_label(edit: &Edit) -> String {
    match edit {
        Edit::Register { register, .. } => register.name().to_string(),
        Edit::Flag { flag, .. } => flag.name().to_string(),
        Edit::Byte {
            segment, offset, ..
        } => format!("{segment:04X}:{offset:04X}"),
        Edit::Condition {
            segment, offset, ..
        } => format!("{segment:04X}:{offset:04X}"),
    }
}

/// Open the guest's screen window again.
///
/// The window is open until it is closed, and its own close button closes
/// it: the flag lives in egui's memory, between the frames, and this is
/// the action that opens it again.
pub fn open_screen_window(ctx: &egui::Context) {
    let id = screen_window_id();
    ctx.memory_mut(|memory| memory.data.insert_temp(id, true));
}

/// Close the guest's screen window.
///
/// The window is closed by its own close button and by the `X` key, which
/// toggles it the way the TUI's `x` does: the flag lives in egui's
/// memory, between the frames.
pub fn close_screen_window(ctx: &egui::Context) {
    let id = screen_window_id();
    ctx.memory_mut(|memory| memory.data.insert_temp(id, false));
}

/// A clickable text label: a row of a panel that a click selects.
fn selectable_label(ui: &mut egui::Ui, text: RichText) -> bool {
    ui.add(egui::Label::new(text).sense(egui::Sense::click()))
        .clicked()
}

/// The registers and the flags.
fn registers_panel(ui: &mut egui::Ui, app: &mut App) {
    section(ui, "registers");
    let registers = registers_rows(&app.panels, &app.ui);
    let mut chosen_register = None;
    egui::Grid::new("registers").num_columns(2).show(ui, |ui| {
        for (index, row) in registers.iter().enumerate() {
            let name =
                selectable_label(ui, RichText::new(row.name).color(label_colour(row.cursor)));
            let value = selectable_label(
                ui,
                RichText::new(&row.value).color(value_colour(row.cursor)),
            );
            if name || value {
                chosen_register = Some(index);
            }
            // A grid row ends only when the user ends it.
            ui.end_row();
        }
    });
    if let Some(index) = chosen_register {
        app.ui.register_cursor = index;
    }
    ui.separator();
    section(ui, "flags");
    let flags = flags_rows(&app.panels, &app.ui);
    let mut chosen_flag = None;
    egui::Grid::new("flags").num_columns(2).show(ui, |ui| {
        for (index, row) in flags.iter().enumerate() {
            let name =
                selectable_label(ui, RichText::new(row.name).color(label_colour(row.cursor)));
            let value = selectable_label(
                ui,
                RichText::new(&row.value).color(value_colour(row.cursor)),
            );
            if name || value {
                chosen_flag = Some(index);
            }
            ui.end_row();
        }
    });
    if let Some(index) = chosen_flag {
        app.ui.flag_cursor = index;
    }
}

/// The memory window, the stack and the conditions.
fn memory_panel(ui: &mut egui::Ui, app: &mut App) {
    section(
        ui,
        &format!(
            "memory · {:04X}:{:04X}",
            app.panels.memory.segment, app.panels.memory.at
        ),
    );
    // The stack and the conditions come under the memory window, so the
    // memory takes the room they leave: every byte of the window is
    // reachable by scrolling, and the two sections under it get their own
    // bounded scroll area, so a long list stays inside the panel instead
    // of running past its clip rect.
    let stack = stack_rows(&app.panels, app.stack_at());
    let conditions = condition_rows(&app.breakpoints.listing(), &app.ui);
    let row_height = ui.spacing().interact_size.y;
    let below = (stack.len() + conditions.len() + 4) as f32 * row_height;
    let height = (ui.available_height() - below).max(MEMORY_MINIMUM);
    ScrollArea::vertical().max_height(height).show(ui, |ui| {
        for row in memory_rows(&app.panels, &app.ui, BYTES_PER_ROW) {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&row.address)
                        .monospace()
                        .color(theme::TEXT_MUTED),
                );
                for (index, byte) in row.bytes.iter().enumerate() {
                    let marked = row.cursor == Some(index);
                    ui.label(RichText::new(byte).monospace().color(if marked {
                        theme::ACCENT
                    } else {
                        theme::TEXT_PRIMARY
                    }));
                }
                ui.label(
                    RichText::new(&row.printable)
                        .monospace()
                        .color(theme::TEXT_MUTED),
                );
            });
        }
    });
    ui.separator();
    let remaining = ui.available_height().max(row_height);
    let mut chosen_condition = None;
    ScrollArea::vertical()
        .id_salt("stack-and-conditions")
        .max_height(remaining)
        .show(ui, |ui| {
            section(
                ui,
                &format!(
                    "stack · {:04X}:{:04X}",
                    app.panels.stack.segment, app.panels.stack.sp
                ),
            );
            for row in stack {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&row.address)
                            .monospace()
                            .color(theme::TEXT_SECONDARY),
                    );
                    ui.label(RichText::new(&row.value).monospace().color(if row.pointer {
                        theme::ACCENT
                    } else {
                        theme::TEXT_PRIMARY
                    }));
                });
            }
            ui.separator();
            section(ui, "conditions");
            for (index, row) in conditions.iter().enumerate() {
                let mut clicked = false;
                ui.horizontal(|ui| {
                    let colour = if row.kind == "watchpoint" {
                        theme::ERROR
                    } else {
                        theme::WARNING
                    };
                    clicked |= selectable_label(ui, RichText::new(row.glyph).color(colour));
                    clicked |= selectable_label(
                        ui,
                        RichText::new(&row.address)
                            .monospace()
                            .color(theme::TEXT_SECONDARY),
                    );
                    clicked |= selectable_label(ui, RichText::new(row.kind).color(colour));
                    clicked |=
                        selectable_label(ui, RichText::new(&row.detail).color(theme::TEXT_PRIMARY));
                });
                if clicked {
                    chosen_condition = Some(index);
                }
            }
        });
    if let Some(index) = chosen_condition {
        app.ui.condition_cursor = index;
    }
}

/// The console: the log of what the commands said, and the command line.
fn console_panel(ui: &mut egui::Ui, app: &mut App) {
    section(ui, "console");
    let view = console_view(&app.console);
    // The log is bounded: a log that grows without end would take the
    // bottom band with it, and the panels over it would be squeezed off
    // the screen. The lines it does not show are reachable by scrolling.
    let row_height = ui.spacing().interact_size.y;
    ScrollArea::vertical()
        .max_height(CONSOLE_LOG_ROWS as f32 * row_height)
        .show(ui, |ui| {
            for line in &view.log {
                ui.label(RichText::new(line).monospace().color(theme::TEXT_PRIMARY));
            }
        });
    // The command line is a field, and the console's commands are the
    // shared ones: the controller runs what is typed there.
    let mut text = app.console.text.clone();
    let mut run = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(":").color(theme::TEXT_SECONDARY));
        ui.add(
            egui::TextEdit::singleline(&mut text)
                .id_salt("console")
                .desired_width(200.0),
        );
        run = ui.button("run").clicked();
    });
    // The command line goes back into the console's own field every frame:
    // the widget edits a copy, and the copy is the command line.
    app.console.text = text;
    if run {
        app.run_console();
    }
}

/// The disassembly, and the source strip under it.
fn disassembly_panel(ui: &mut egui::Ui, app: &App) {
    let source = source_rows(&app.source_view(SOURCE_LINES));
    let row_height = ui.spacing().interact_size.y;
    // The source strip keeps its own room below the disassembly, so the
    // disassembly scrolls inside what is left instead of pushing the strip
    // out of the central panel.
    let source_height = (source.len() + 2) as f32 * row_height;
    let disassembly_height = (ui.available_height() - row_height - source_height).max(row_height);
    section(ui, "disassembly");
    ScrollArea::vertical()
        .id_salt("disassembly")
        .max_height(disassembly_height)
        .show(ui, |ui| {
            for row in &app.rows {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(if row.here { "▸" } else { " " }).color(theme::ACCENT));
                    ui.label(
                        RichText::new(&row.address)
                            .monospace()
                            .color(theme::TEXT_SECONDARY),
                    );
                    ui.label(
                        RichText::new(&row.bytes)
                            .monospace()
                            .color(theme::TEXT_MUTED),
                    );
                    ui.label(RichText::new(&row.text).color(if row.here {
                        theme::ACCENT
                    } else {
                        theme::TEXT_PRIMARY
                    }));
                });
            }
        });
    ui.separator();
    section(ui, "source");
    for row in source {
        ui.horizontal(|ui| {
            ui.label(RichText::new(if row.current { "▸" } else { " " }).color(theme::ACCENT));
            ui.label(
                RichText::new(format!("{:>4}", row.number))
                    .monospace()
                    .color(theme::TEXT_MUTED),
            );
            ui.label(RichText::new(&row.text).monospace().color(if row.current {
                theme::ACCENT
            } else {
                theme::TEXT_PRIMARY
            }));
        });
    }
}

/// The lines the source strip shows.
const SOURCE_LINES: usize = 8;

/// The rows the console's log shows before it scrolls.
const CONSOLE_LOG_ROWS: usize = 10;

/// The smallest height the memory window's own area takes.
const MEMORY_MINIMUM: f32 = 120.0;

/// The name of a panel.
fn section(ui: &mut egui::Ui, name: &str) {
    ui.label(RichText::new(name).strong().color(theme::TEXT_SECONDARY));
}

/// The colour of a name under the cursor.
fn label_colour(cursor: bool) -> egui::Color32 {
    if cursor {
        theme::ACCENT
    } else {
        theme::TEXT_SECONDARY
    }
}

/// The colour of a value under the cursor.
fn value_colour(cursor: bool) -> egui::Color32 {
    if cursor {
        theme::ACCENT
    } else {
        theme::TEXT_PRIMARY
    }
}
