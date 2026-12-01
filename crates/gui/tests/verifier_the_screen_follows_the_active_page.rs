//! The GUI's screen follows the machine's active video page.
//!
//! S1 (the GUI is a second renderer of the same panel model) and the unit's
//! own change on purpose: the panels are built through `panels_with`, so
//! the screen follows the page the machine has active, the way the TUI's
//! does. The raw call the GUI used before — `Panels::of(&cpu, &ui)` —
//! keeps the page at zero, and that is what this pins.

use emo8067_debug::panels::{Panels, Ui};
use emo8067_gui::app::App;

/// The BIOS data area's segment.
const DATA: u16 = 0x0040;

/// The offset of the number of the page the machine is on.
const PAGE: u16 = 0x0062;

/// The GUI's screen follows the machine's active video page.
#[test]
fn the_gui_s_screen_follows_the_machines_active_page() {
    let mut app = App::new(None).expect("the machine is empty");

    // The machine is on the second page.
    app.cpu.mem.write_u8(DATA, PAGE, 2);
    // An action rebuilds the panels' snapshot.
    app.step();

    assert_eq!(
        app.panels.screen.page, 2,
        "the GUI's screen shows the page the machine has active"
    );
    assert_eq!(
        app.debugger.panels().screen.page,
        2,
        "and the controller's panels agree with it"
    );
    assert_eq!(
        Panels::of(&app.cpu, &Ui::default()).screen.page,
        0,
        "while the raw call the GUI used before keeps the page at zero"
    );
}
