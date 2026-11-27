// belongs in: crates/gui/tests/guest_pixels_are_the_dac_s_own.rs
// Covers: S5 (the guest's screen is drawn as real pixels, one pixel to a
// pixel, with the DAC's own colours) and item 3 (the DAC is the core's
// own table).
//
// **The oracle is the published table and not the implementation.** The
// entries below are the "IBM VGA palette" of the *Encyclopedia of Graphics
// File Formats*, chapter 2
// (`https://www.fileformat.info/mirror/egff/ch02_02.htm`), fetched and
// parsed on 2026-11-26.

use emo8067_core::Cpu;
use emo8067_debug::panels::{Panels, Ui};
use emo8067_gui::ui::{Screen, screen};

/// The segment the graphics page lives in.
const GRAPHICS: u16 = 0xA000;

/// The segment the BIOS data area lives in.
const DATA: u16 = 0x0040;

/// The offset of the machine's video mode.
const MODE: u16 = 0x0049;

/// The framebuffer's width, in pixels.
const WIDTH: usize = 320;

/// The framebuffer's height, in pixels.
const HEIGHT: usize = 200;

/// One pixel the guest drew.
struct Spot {
    /// The byte the guest wrote: the DAC's own index.
    index: u8,
    /// The DAC's own colour for that index.
    colour: (u8, u8, u8),
    /// The column the pixel is at.
    column: usize,
    /// The row the pixel is at.
    row: usize,
}

/// Some entries of the published table, and the places the guest's bytes
/// are put.
const SPOTS: [Spot; 8] = [
    Spot {
        index: 0x00,
        colour: (0x00, 0x00, 0x00),
        column: 0,
        row: 0,
    },
    Spot {
        index: 0x01,
        colour: (0x00, 0x00, 0xaa),
        column: 1,
        row: 0,
    },
    Spot {
        index: 0x04,
        colour: (0xaa, 0x00, 0x00),
        column: 2,
        row: 0,
    },
    Spot {
        index: 0x0a,
        colour: (0x55, 0xff, 0x55),
        column: 3,
        row: 0,
    },
    Spot {
        index: 0x0e,
        colour: (0xff, 0xff, 0x55),
        column: 4,
        row: 0,
    },
    Spot {
        index: 0x1f,
        colour: (0xff, 0xff, 0xff),
        column: 5,
        row: 0,
    },
    Spot {
        index: 0x40,
        colour: (0xff, 0x7d, 0x7d),
        column: 0,
        row: 1,
    },
    Spot {
        index: 0xff,
        colour: (0x00, 0x00, 0x00),
        column: 319,
        row: 199,
    },
];

/// A machine in the graphical mode, with the spots' bytes in its page.
fn machine() -> Cpu {
    let mut cpu = Cpu::new();
    cpu.mem.write_u8(DATA, MODE, 0x13);
    for spot in &SPOTS {
        let offset = (spot.row * WIDTH + spot.column) as u16;
        cpu.mem.write_u8(GRAPHICS, offset, spot.index);
    }
    cpu
}

/// The picture the window draws.
fn picture() -> (usize, usize, Vec<egui::Color32>) {
    let view = &Panels::of(&machine(), &Ui::default()).screen;
    match screen(view) {
        Screen::Graphics {
            width,
            height,
            pixels,
        } => (width, height, pixels),
        Screen::Text { .. } => panic!("the graphical mode shows the framebuffer"),
    }
}

/// The picture is the framebuffer's own size, one byte to a pixel.
#[test]
fn the_picture_is_the_framebuffer_s_own_size() {
    let (width, height, pixels) = picture();
    assert_eq!((width, height), (WIDTH, HEIGHT), "320 by 200");
    assert_eq!(
        pixels.len(),
        WIDTH * HEIGHT,
        "and one pixel for every byte of it"
    );
}

/// Every spot is the DAC's own colour for its index.
///
/// The picture is not blended and not approximated: the pixel at the
/// column and the row is the colour the DAC names for the byte the guest
/// wrote there.
#[test]
fn every_spot_is_the_dac_s_own_colour() {
    let (_, _, pixels) = picture();
    for spot in &SPOTS {
        assert_eq!(
            pixels[spot.row * WIDTH + spot.column],
            egui::Color32::from_rgb(spot.colour.0, spot.colour.1, spot.colour.2),
            "the pixel at the column {} and the row {} is the DAC's own colour for {:02X}",
            spot.column,
            spot.row,
            spot.index
        );
    }
}

/// The picture is the DAC's own and not the cube Windows 3.x uses.
///
/// The DAC's own steps are `00`, `55`, `aa` and `ff`: the cube's are `00`,
/// `33`, `66`, `99`, `cc` and `ff`, and a cube would put `33` where the
/// DAC has `aa`.
#[test]
fn the_picture_is_not_the_windows_cube() {
    let (_, _, pixels) = picture();
    // The index 4 is the DAC's own red: `aa 00 00`.
    assert_eq!(
        pixels[2],
        egui::Color32::from_rgb(0xaa, 0x00, 0x00),
        "the red is the DAC's own red"
    );
    assert_ne!(
        pixels[2],
        egui::Color32::from_rgb(0x99, 0x00, 0x00),
        "and not the cube's"
    );
}

/// The texture holds the framebuffer's own pixels, and the picture is
/// drawn one guest pixel to a point.
///
/// The texture's size is the framebuffer's size, and the nearest of
/// neighbours is what the drawing asks for: a scaled picture keeps the
/// DAC's own colours and never a blend of two.
#[test]
fn the_texture_is_the_framebuffer_s_own_pixels() {
    let ctx = egui::Context::default();
    let (_, _, pixels) = picture();
    let texture = emo8067_gui::ui::screen_texture(&ctx, WIDTH, HEIGHT, &pixels);
    assert_eq!(
        texture.size(),
        [WIDTH, HEIGHT],
        "the texture holds the framebuffer's own pixels"
    );

    // The drawing asks for the nearest of neighbours: the source of the
    // drawing is read, because the sampler is what decides whether a
    // scaled picture blends two colours or keeps the DAC's own.
    let source =
        std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui.rs"))
            .expect("the GUI's drawing is there");
    assert!(
        source.contains("egui::TextureOptions::NEAREST"),
        "the picture is drawn with the nearest of neighbours"
    );
}

/// The framebuffer is drawn one guest pixel to a point.
///
/// The picture is the framebuffer's own size, and the nearest of
/// neighbours is what keeps a scaled picture from blending two colours.
#[test]
fn the_framebuffer_is_drawn_one_guest_pixel_to_a_point() {
    let mut cpu = Cpu::new();
    cpu.mem.write_u8(DATA, MODE, 0x13);
    cpu.mem.write_u8(GRAPHICS, 0, 0x0A);
    let view = &Panels::of(&cpu, &Ui::default()).screen;

    let ctx = egui::Context::default();
    let input = egui::RawInput {
        predicted_dt: 1.0,
        ..egui::RawInput::default()
    };
    let mut shapes = Vec::new();
    for _ in 0..2 {
        let output = ctx.run_ui(input.clone(), |ui| {
            emo8067_gui::ui::screen_window(ui.ctx(), &screen(view));
        });
        shapes = output.shapes.clone();
        output.drop_without_applying_deltas();
    }

    let image = shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape) => shape.brush.as_ref().map(|brush| (shape.rect, brush.uv)),
            _ => None,
        })
        .expect("the framebuffer is drawn as a textured rectangle");
    assert_eq!(
        image.0.size(),
        egui::vec2(WIDTH as f32, HEIGHT as f32),
        "the framebuffer is drawn one guest pixel to a point"
    );
    assert_eq!(
        image.1,
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        "and the whole of it is shown"
    );
}

/// The text modes draw the character grid.
///
/// The character is the guest's own, the colours are the DAC's own, and
/// the grid is the page's own geometry: eighty columns by twenty-five
/// rows.
#[test]
fn the_text_modes_draw_the_character_grid() {
    /// The segment the text page lives in.
    const PAGE: u16 = 0xB800;
    /// The offset of the cursors of the pages in the data area.
    const CURSORS: u16 = 0x0050;

    let mut cpu = Cpu::new();
    // The character and the attribute of the first cell: 'A', brown on
    // blue. The attribute's low three bits are the foreground and its
    // high four the background.
    cpu.mem.write_u8(PAGE, 0x0000, b'A');
    cpu.mem.write_u8(PAGE, 0x0001, 0x16);
    // The cursor is where the BIOS says it is: the row 3 and the column 7.
    cpu.mem.write_u16(DATA, CURSORS, (3 << 8) | 7);

    let view = &Panels::of(&cpu, &Ui::default()).screen;
    let Screen::Text {
        columns,
        rows,
        cells,
    } = screen(view)
    else {
        panic!("a text mode shows the character grid");
    };

    assert_eq!(
        (columns, rows),
        (80, 25),
        "the page is eighty by twenty-five"
    );
    assert_eq!(cells.len(), columns * rows, "and it holds that many cells");
    assert_eq!(cells[0].character, 'A', "the character is the guest's own");
    assert_eq!(
        cells[0].foreground,
        egui::Color32::from_rgb(0xaa, 0x55, 0x00),
        "the foreground is the DAC's own brown"
    );
    assert_eq!(
        cells[0].background,
        egui::Color32::from_rgb(0x00, 0x00, 0xaa),
        "and the background is the DAC's own blue"
    );
    assert!(cells[3 * columns + 7].cursor, "the cursor is where it is");
    assert!(!cells[0].cursor, "and on no other cell");
}
