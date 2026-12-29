//! Differential oracle for the GUI's guest screen model.
//!
//! Prints the same canonical text cells or raw RGBA bytes as the Blood
//! oracle in `blood/tools/oracle/main.blood`.

use std::io::Write;
use std::process::ExitCode;

use emo8067_gui::app::App;
use emo8067_gui::ui::{Screen, screen};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.len() > 2 {
        eprintln!("screen_oracle <file> [steps]");
        return ExitCode::from(2);
    }
    let steps: u64 = match args.get(1) {
        Some(word) => match word.parse() {
            Ok(value) => value,
            Err(_) => {
                eprintln!("screen_oracle <file> [steps]");
                return ExitCode::from(2);
            }
        },
        None => 0,
    };
    let mut app = match App::new(Some(args[0].clone())) {
        Ok(app) => app,
        Err(message) => {
            eprintln!("oracle: {message}");
            return ExitCode::from(2);
        }
    };
    for _ in 0..steps {
        if app.step() {
            break;
        }
    }
    match screen(&app.panels.screen) {
        Screen::Text {
            columns,
            rows,
            cells,
        } => {
            println!("screen text {columns} {rows} {}", cells.len());
            for cell in &cells {
                let cursor = u8::from(cell.cursor);
                println!(
                    "cell {:02X} {:02X}{:02X}{:02X} {:02X}{:02X}{:02X} {cursor}",
                    u32::from(cell.character),
                    cell.foreground.r(),
                    cell.foreground.g(),
                    cell.foreground.b(),
                    cell.background.r(),
                    cell.background.g(),
                    cell.background.b(),
                );
            }
        }
        Screen::Graphics {
            width,
            height,
            pixels,
        } => {
            println!("screen graphics {width} {height}");
            let mut stdout = std::io::stdout().lock();
            for pixel in &pixels {
                if stdout
                    .write_all(&[pixel.r(), pixel.g(), pixel.b(), 255])
                    .is_err()
                {
                    return ExitCode::from(1);
                }
            }
            if stdout.flush().is_err() {
                return ExitCode::from(1);
            }
        }
    }
    ExitCode::SUCCESS
}
