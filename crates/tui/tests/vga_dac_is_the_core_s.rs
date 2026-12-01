// belongs in: crates/tui/tests/vga_dac_is_the_core_s.rs
// Covers: item 3 (the DAC moved out of the TUI's theme into the core) and
// S5 (the guest's pixels are the DAC's own colours).
//
// The TUI must hold **no second copy** of the palette: the table is the
// core's own, and the TUI's table is built from it. A copy that held the
// same values would pass a value check, so this test also reads the TUI's
// own source and holds it to the construction.

use ratatui::style::Color;

/// The core's own table.
const CORE: [(u8, u8, u8); 256] = emo8067_core::bios::VGA_DAC;

/// The TUI's table is the core's table, entry by entry.
#[test]
fn the_tui_s_table_is_the_core_s_table() {
    for (index, (red, green, blue)) in CORE.iter().enumerate() {
        assert_eq!(
            emo8067_tui::ui::theme::VGA_DAC[index],
            Color::Rgb(*red, *green, *blue),
            "the TUI's entry {index} is the core's own"
        );
    }
}

/// The sixteen colours of the guest's text page are the DAC's first
/// sixteen.
#[test]
fn the_guest_s_sixteen_colours_are_the_dac_s_own_first_sixteen() {
    for (index, (red, green, blue)) in CORE.iter().enumerate().take(16) {
        assert_eq!(
            emo8067_tui::ui::theme::VGA[index],
            Color::Rgb(*red, *green, *blue),
            "the guest's colour {index} is the DAC's own"
        );
    }
}

/// The TUI's own `pixel` reads the core's table.
#[test]
fn the_tui_s_pixel_is_the_core_s_own() {
    for index in 0..=255u8 {
        assert_eq!(
            emo8067_tui::ui::theme::pixel(index),
            CORE[usize::from(index)],
            "the pixel {index} is the core's own"
        );
    }
}

/// The TUI's theme builds its table from the core's table, and does not
/// hold a table of its own.
///
/// The table was moved into the core in T4 (`emo8067_core::bios::VGA_DAC`),
/// and the TUI's own table is a `const` built from it. A second literal
/// table in the TUI's theme would be a second copy of the palette, and
/// the two could drift: this test fails the moment one is written.
#[test]
fn the_tui_s_theme_holds_no_table_of_its_own() {
    let theme = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/theme.rs"),
    )
    .expect("the TUI's theme is there");

    // A table of its own would be a literal of two hundred and fifty-six
    // triples: the theme may name the core's table and build from it, and
    // it may not write the entries down.
    let literals = theme.matches("(0x").count();
    assert!(
        literals < 64,
        "the theme writes no palette of its own: it found {literals} channel literals"
    );
    assert!(
        theme.contains("emo8067_core::bios::VGA_DAC"),
        "and the table it uses is the core's own"
    );
}
