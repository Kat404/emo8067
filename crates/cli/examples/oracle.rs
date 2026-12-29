//! Differential oracle for the assembler: bytes, initials and `.binf`.
//!
//! The Blood oracle prints the same lines, and `blood/tools/differential.py`
//! compares the two byte for byte while both trees coexist.

use std::path::PathBuf;
use std::process::ExitCode;

use emo8067_asm::program::{Register, assemble_file};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) != Some("asm") || args.len() < 2 {
        eprintln!("oracle asm <file> [--include DIR]...");
        return ExitCode::from(2);
    }
    let path = PathBuf::from(&args[1]);
    let mut includes = Vec::new();
    let mut i = 2;
    while i < args.len() {
        if args[i] == "--include" && i + 1 < args.len() {
            includes.push(PathBuf::from(&args[i + 1]));
            i += 2;
        } else {
            eprintln!("oracle asm <file> [--include DIR]...");
            return ExitCode::from(2);
        }
    }
    match assemble_file(&path, &includes) {
        Ok(program) => {
            println!("origin {:04X}", program.origin);
            print!("bytes");
            for byte in &program.bytes {
                print!(" {byte:02X}");
            }
            println!();
            for (register, value) in &program.initial {
                println!("initial {}={value:04X}", name_of(*register));
            }
            match program.binf() {
                Some(text) => {
                    println!("binf begin");
                    print!("{text}");
                    println!("binf end");
                }
                None => println!("binf none"),
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn name_of(register: Register) -> &'static str {
    match register {
        Register::LoadSegment => "LoadSegment",
        Register::LoadOffset => "LoadOffset",
        Register::Al => "Al",
        Register::Ah => "Ah",
        Register::Bl => "Bl",
        Register::Bh => "Bh",
        Register::Cl => "Cl",
        Register::Ch => "Ch",
        Register::Dl => "Dl",
        Register::Dh => "Dh",
        Register::Ds => "Ds",
        Register::Es => "Es",
        Register::Si => "Si",
        Register::Di => "Di",
        Register::Bp => "Bp",
        Register::Cs => "Cs",
        Register::Ip => "Ip",
        Register::Ss => "Ss",
        Register::Sp => "Sp",
    }
}
