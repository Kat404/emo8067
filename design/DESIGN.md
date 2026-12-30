# emo8067 — the debugger's design

The design of the debugger: the tokens, the shape and the rules. There
are **two faces** of it — the terminal one and the windowed one — and they
draw the same model. The colours' **meanings** are the research's
(`features-and-ux.md` §4.4); this document settles the **values**.

## Overview

The debugger for an 8086 machine: the product's primary face is the
terminal one, and the second is a window. Both are drawn from the panel
model `src/debug` (`emo8067.debug`) holds. The people who use it are reading an old
machine's memory, and the north star is **a debugger that reads like an
IDE**: dense, calm, and every fact in one place.

## The panel model is the product

The debugger's panels — the disassembly, the registers and the flags, the
memory window, the stack, the conditions, the console and the source strip
— are **one model**, and the model lives in `src/debug` (`emo8067.debug`). It is a pure
function of the machine's state and of a small state struct beside it, and
**nothing in it reads a terminal**.

The research settled the shape: the GUI "should be built as a *view layer
over the same panel model the TUI defines*, not as a separate design. If
the panel model is wrong, a GUI makes it wrong twice as expensively.
**The panel model is the product; `pkg/tui` and `pkg/ui` are two renderers of
it**" (`features-and-ux.md` §4.3).

So there are two faces and one debugger:

- **The terminal one** (`src/tui`) — `pkg/tui`/`pkg/terminal`, the product's primary
  face, and the one that works over SSH and in CI.
- **The windowed one** (`src/gui`) — `pkg/ui`/`pkg/ui.app`, the same panels in a window
  a person can click, with the guest's screen drawn as real pixels.

**Neither of them owns the machine.** The machine, the breakpoints, the
console and the actions live in the **controller** (`Debugger`, in
`src/debug`), and both faces hold one and call it. The actions are
**moved, not duplicated**: a defect in the shared contract shows in both
faces at once, and the guest's keys reach the guest through one door —
the BIOS's own — whichever face the user is looking at.

## Colors

The roles, and where each one appears. The values are the tokens in
`src/tui/theme.blood` and `src/gui/theme.blood`: the two faces
share the roles and the values, and only the toolkit's own type differs.

| Role | Value | Where |
|---|---|---|
| canvas | `#11141a` | the screen's ground |
| surface | `#161b22` | the header's and the bottom band's ground |
| rule | `#2b3138` | the thin rules between the sections |
| text primary | `#c3ccdc` | the values, the instruction's text |
| text secondary | `#8b95a5` | the labels, the addresses |
| text muted | `#616b7a` | what has run, the gutter's addresses |
| accent | `#56b6c2` | the focus, and the instruction the machine is at |
| warning | `#d6b352` | a breakpoint |
| error | `#e06c75` | a watchpoint, and a refusal |
| success | `#98c379` | a value that was written |

**The One Fact Rule.** A fact is on the screen once: the program's name is
in the header and nowhere else, and the machine's state is in the status
bar and nowhere else.

**The Colour Rule.** The research's meanings are kept: cyan is the current
`IP`, grey is what has run, yellow is a breakpoint and red is a
watchpoint. The values are the calm ones above, not the terminal's own
ANSI ones.

**The Guest's Palette.** The guest's screen has a palette of its own: the
sixteen colours the VGA's palette holds. The first eight are the
foreground's and the last eight the background's — the bright half of the
first eight, not a shade of the seventh. They are the guest's colours and
not the debugger's, and they appear on the guest's screen and nowhere
else.

| | Colour | Value | | Colour | Value |
|---|---|---|---|---|---|
| 0 | black | `#000000` | 8 | dark grey | `#555555` |
| 1 | blue | `#0000AA` | 9 | light blue | `#5555FF` |
| 2 | green | `#00AA00` | 10 | light green | `#55FF55` |
| 3 | cyan | `#00AAAA` | 11 | light cyan | `#55FFFF` |
| 4 | red | `#AA0000` | 12 | light red | `#FF5555` |
| 5 | magenta | `#AA00AA` | 13 | light magenta | `#FF55FF` |
| 6 | brown | `#AA5500` | 14 | yellow | `#FFFF55` |
| 7 | light grey | `#AAAAAA` | 15 | white | `#FFFFFF` |

**The Guest's DAC.** The graphical mode's pixels name the VGA's own
256-colour DAC, and that table is the published one: the sixteen colours
above, then the sixteen greys of the VGA's own ladder (`00`, `14`, `20`,
`2c`, `38`, `45`, `51`, `61`, `71`, `82`, `92`, `a2`, `b6`, `cb`, `e3`,
`ff`), then the 216 hue-saturation-intensity colours, then eight unused
blacks. It is **not** the `{0, 51, 102, 153, 204, 255}` cube, which is
Windows 3.x's and xterm's: the VGA's own steps are `00`, `55`, `aa` and
`ff`. The sixteen above are that table's first sixteen, exactly.

## Type roles

| Role | Attribute | Where |
|---|---|---|
| title | bold + accent | the focused section's header |
| value | normal | the register's value, the instruction's text |
| label | dim (text secondary) | the register's name, the flag's name |
| meta | dim italic | the file and the line in the source strip |

**The Role Rule.** A label is dim and a value is not, everywhere, and the
one thing that matters in a section is the only bright thing in it.

## Layout

The terminal's bands, top to bottom:

1. **The header** — one row: the product, the program's name, and the
   state.
2. **The main band** — the listing, or the window that takes its place
   (the stack, the conditions, the console). Under it, the source strip.
3. **The bottom band** — three sections side by side: the registers, the
   memory window and the flags.
4. **The status bar** — one row.

The registers take 22 columns, the memory window takes the width its
bytes need, and the flags take what is left. The bytes a row of the
memory window holds follow the width the band gives it, in powers of two
so the row addresses stay the memory's own: eight at eighty columns,
sixteen at a hundred and twenty, thirty-two at a hundred and forty. The
printable side is drawn beside them when the columns are there for both.

**The Takeover.** The guest's screen takes the screen: `x` opens it, and
it takes every row but the status bar, where the machine's state is and
nowhere else. The page is drawn from its top-left corner, and the part of
it the terminal cannot hold is cut. It is a takeover and not a section:
no header of its own. The debugger's own keys keep working while it is
open — the machine still runs, still steps and still halts. The keys that
act on the listing do not: the takeover holds the whole screen and the
listing's cursor is not on it, and a cursor nobody can see is not one to
move or to set a breakpoint at. The takeover **adds** the guest's keys and
does not take the debugger's away: every key but `Ctrl-C` and the four that
run the machine reaches the guest's keyboard, the arrows most of all, for
the guest is the one that wants them. `F5`, `F6`, `F7` and `F8` act on the
machine and are not forwarded: a keystroke written after a step would throw
the journal's records away, and the next `F6` could not undo the step. `q`
and `:` are the guest's keys in the takeover — a guest reading a line of
text needs the first, and a console opened behind the guest's back would
swallow every key after it — so the console is reached by closing the
takeover first, and `Ctrl-C` is the way out of it. Outside the takeover `q`
quits and `:` opens the console. The guest's keys reach a guest that is
**asking for one**, and only then: the machine sits at the BIOS keyboard's
entry `F400:01C0` with nothing in the buffer. A key typed anywhere else —
browsing the listing, or after a step that did not reach the entry — never
reaches the buffer, so browsing never leaves keystrokes waiting in it, and
the guest reads one key at a time. The workflow is therefore to run with
`F5` until the guest blocks in `INT 16h` and then type. The page carries the
cursor the machine's BIOS set, and the cursor is drawn where the BIOS says
it is.

**The Graphics Page.** The graphical mode has a page of its own: 320 by
200 pixels at `A000:0000`, and they do not fit a terminal's cells. The
takeover draws it **scaled**: each cell of the area is a block of the
framebuffer's pixels, the framebuffer's size is divided over the area's
size, and the blocks **tile** it — so the whole picture is drawn, and the
cell's colour is the average of the block's colours. The colours are the
DAC's own. The page has no text cursor: the cursor belongs to the text
page.

## The window

The windowed face (`src/gui`) is one window with the panels laid out
around it, and **every panel is on the screen at once**: the disassembly
in the middle, the registers and the flags on the left, the memory
window, the stack and the conditions on the right, the console at the
bottom, and the source strip under the listing.

**The header** carries the program's name, the machine's state and the
**actions as buttons**: step, step back, step over, run to the next
breakpoint, the breakpoint, the watchpoint and the guest's screen. Every
action is one click away, and the TUI's own keys are kept beside the
buttons and not instead of them — `F5` to `F9`, `W`, `E`, `G` and `X`.

**The prompts** are the TUI's own — the edit and the goto — and they are
text fields in the header, under the buttons. The console's command line
is a text field too, at the bottom, and the words it takes are the
reference's own: the same ten commands and the same five refusals.

**The guest's screen** is a window of its own, over the panels: the
windowed face's mirror of the TUI's takeover. It is open by default, it
can be closed, and the `X` key opens it again. In the graphical mode the
picture is the framebuffer's own pixels, one to a pixel, with the DAC's
colours; in the text modes it is the character grid, as the TUI draws it.

**The keys the debugger does not bind are the guest's**, the way they are
in the TUI: every key the debugger does not want goes into the guest's
keyboard through the BIOS's own door, with the scan code of the IBM PC's
set 1 and the ASCII character the guest reads. A text field that has the
keyboard keeps its keys, and the debugger waits.

## Surfaces

The terminal's canvas is the ground. The header and the bottom band are
one step above it (the surface colour). The sections are separated by a
thin rule — a horizontal one between the bands, a vertical one between the
bottom band's sections — and by nothing else. **No panel is framed with a
box.**

**The Rule Rule.** Two sections are separated by a rule, and only by a
rule. A box is a card, and a card per fact is noise.

## Glyphs

One family, geometric:

| Glyph | Meaning |
|---|---|
| `▸` | here: the listing's cursor, and the source line the machine is at |
| `●` | the machine is running |
| `○` | the machine is halted |
| `◆` | a breakpoint |
| `◇` | a watchpoint |
| `─` `│` | the rules |

**The Glyph Rule.** One family, one meaning per glyph: `▸` always means
"here", and nothing else ever means "here".

## Components

The terminal's components:

- **The header**: the product dim, the program's name in the value
  colour, the state with its glyph. Nothing else.
- **The listing**: the address in the gutter (text secondary), the bytes
  muted, the instruction's text in the value colour, and the instruction
  the machine is at with `▸` and the accent. A breakpoint carries `◆` and
  a watchpoint `◇`.
- **The source strip**: the line's number in the gutter, the source's own
  text, and the machine's line with `▸` and the accent.
- **The registers**: the name dim, the value normal, and the register
  under the cursor with the accent.
- **The memory window**: the row address in the gutter, the bytes in hex,
  the printable side beside them, and the cursor's byte marked — always,
  and with the accent when the section has the focus.
- **The flags**: the name dim, the value normal, and the flag under the
  cursor with the accent.
- **The guest's screen**: the text page the guest wrote to, cell by
  cell — the character, and the foreground and the background its
  attribute byte carries, in the guest's own colours. The cursor is
  where the machine's BIOS says it is, and it is **underlined**: the
  cell under it is underlined, the way the VGA draws its own cursor.
  The underline is a mark and not a colour — the guest's colours are the
  guest's — and a cursor the guest hid is not drawn at all. The guest's
  screen has its own vocabulary, the guest's: the underline is not a
  glyph of the debugger's family, and `▸` is not drawn on it.
- **The guest's graphics page**: the framebuffer of the graphical mode,
  scaled — one cell of the area for each block of the framebuffer's
  pixels, and the cell's colour is the average of the block's colours,
  in the DAC's own colours.
- **The status bar**: the hints on the left, the volatile data on the
  right, divided by `·`.

## Do's and Don'ts

- **Do** keep the density: one row per fact, and a debugger shows many.
- **Do** mark a state with a glyph and a colour together.
- **Don't** frame a panel with a box.
- **Don't** spend a blank row on hierarchy.
- **Don't** show the same fact twice.
- **Don't** encode a state with colour alone.
- **Don't** mix glyph families.
- **Don't** wrap a value in a fixed rail: truncate it with `…`.
