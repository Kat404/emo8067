// belongs in: crates/debug/tests/framebuffer_is_row_major.rs
// Covers: S5 (the guest's screen is drawn as real pixels, one pixel to a
// pixel, in the graphical mode's own layout).
//
// **The oracle is the published layout and not the implementation.** The
// mode `13h` framebuffer is at `A000:0000`: "the screen is an array of
// 64000 contiguous bytes, arranged as 200 rows of 320 bytes, with one byte
// per pixel, located in memory at absolute address $A000:$0000" (Dr Bill
// Verts, *Notes on VGA 320x200 256-Color Mode*,
// `https://people.cs.umass.edu/~verts/cs32/vga_320.html`), and "In mode 13h
// the screen buffer is simply the bytes in segment 0xA000 from offset 0 to
// 63,999" (`https://en.wikipedia.org/wiki/Mode_13h`).
//
// The pixel at the column and the row is therefore at the offset
// `row * 320 + column`: the row is the outer index and the column the
// inner one. The test writes one byte per corner and per middle and finds
// it at that offset and at no other.

use emo8067_core::Cpu;
use emo8067_debug::panels::{Panels, Ui};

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

/// A machine in the graphical mode, with the given bytes in its page.
fn machine(pixels: &[(usize, usize, u8)]) -> Cpu {
    let mut cpu = Cpu::new();
    cpu.mem.write_u8(DATA, MODE, 0x13);
    for (column, row, byte) in pixels {
        cpu.mem
            .write_u8(GRAPHICS, (row * WIDTH + column) as u16, *byte);
    }
    cpu
}

/// The framebuffer the model shows.
fn pixels_of(cpu: &Cpu) -> Vec<u8> {
    let view = &Panels::of(cpu, &Ui::default()).screen;
    view.graphics
        .as_ref()
        .expect("the graphical mode shows the framebuffer")
        .pixels
        .clone()
}

/// The framebuffer is the page's own bytes: sixty-four thousand of them.
#[test]
fn the_framebuffer_is_the_page_s_own_sixty_four_thousand_bytes() {
    let pixels = pixels_of(&machine(&[]));
    assert_eq!(
        pixels.len(),
        WIDTH * HEIGHT,
        "the framebuffer is 320 by 200 pixels of one byte each"
    );
}

/// A pixel is at the offset `row * 320 + column`.
///
/// The row is the outer index and the column the inner one, the way the
/// published mode `13h` layout says the page is arranged.
#[test]
fn a_pixel_is_at_the_offset_row_times_320_plus_column() {
    let places = [
        (0usize, 0usize),
        (1, 0),
        (319, 0),
        (0, 1),
        (1, 1),
        (10, 20),
        (319, 199),
    ];
    let bytes: Vec<(usize, usize, u8)> = places
        .iter()
        .enumerate()
        .map(|(index, (column, row))| (*column, *row, 0x40 + index as u8))
        .collect();
    let pixels = pixels_of(&machine(&bytes));

    for (index, (column, row, byte)) in bytes.iter().enumerate() {
        assert_eq!(
            pixels[row * WIDTH + column],
            *byte,
            "the pixel at the column {column} and the row {row} is the byte the guest wrote"
        );
        let _ = index;
    }
}

/// The layout is the row's and not the column's.
///
/// The pixel at column 7 and row 3 is at the row-major offset
/// `3 * 320 + 7 = 967` and at no other: a column-major layout would put it
/// at `7 * 200 + 3 = 1403`. The whole picture is compared with the
/// zero-filled image that carries the marker only at the row-major offset,
/// so a marker at both offsets cannot pass.
#[test]
fn the_layout_is_the_row_s_and_not_the_column_s() {
    let column = 7usize;
    let row = 3usize;
    let pixels = pixels_of(&machine(&[(column, row, 0x5A)]));
    let mut expected = vec![0u8; WIDTH * HEIGHT];
    expected[row * WIDTH + column] = 0x5A;

    assert_eq!(
        pixels, expected,
        "the picture carries the marker at the row-major offset only"
    );
    let column_major = column * HEIGHT + row;
    assert_ne!(row * WIDTH + column, column_major);
    assert_eq!(
        pixels[column_major], 0x00,
        "and the column-major offset is zero"
    );
}

/// The picture is read at `A000:0000` and nowhere else.
///
/// The segment is the mode's own page: a byte written elsewhere is not in
/// the picture, and a byte written at `A000:0000` is.
#[test]
fn the_picture_is_read_at_the_mode_s_own_page() {
    let mut cpu = Cpu::new();
    cpu.mem.write_u8(DATA, MODE, 0x13);
    // The same offset in another segment: not the page.
    cpu.mem.write_u8(0xB800, 0, 0x77);
    // And one byte of the page itself.
    cpu.mem.write_u8(GRAPHICS, 0, 0x33);

    let pixels = pixels_of(&cpu);

    assert_eq!(pixels[0], 0x33, "the page's own byte is in the picture");
    assert!(
        !pixels.contains(&0x77),
        "and the other segment's byte is not"
    );
}
