//! The reference's build directives: output type, register initialisers,
//! `#mem=` and the `.binf` load-state file they produce.

use emo8067_asm::program::{Error, MemoryTarget, Output, Register, assemble_program};

/// The positional values of a `.binf` file, comments stripped, without the
/// trailing `MEM=` line.
fn binf_values(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with("MEM="))
        .map(|line| line.split(';').next().unwrap_or("").trim().to_string())
        .collect()
}

fn built(source: &str) -> emo8067_asm::program::Program {
    assemble_program(source).expect("the program assembles")
}

#[test]
fn make_bin_writes_every_register_initialiser_to_the_binf() {
    let program = built(
        "#make_bin#\n\
         #load_segment=1234#\n\
         #load_offset=0100#\n\
         #al=12#\n#ah=34#\n#bl=56#\n#bh=78#\n\
         #cl=9a#\n#ch=bc#\n#dl=de#\n#dh=f0#\n\
         #ds=ddee#\n#es=abcd#\n#si=aaaa#\n#di=cccc#\n#bp=dddd#\n\
         #cs=1234#\n#ip=0100#\n#ss=3000#\n#sp=ffff#\n\
         nop\n",
    );
    assert_eq!(program.output, Some(Output::Bin));
    let binf = program.binf().expect("a BIN program has a .binf");
    assert_eq!(
        binf_values(&binf),
        vec![
            "1234", "0100", "12", "34", "56", "78", "9A", "BC", "DE", "F0", "DDEE", "ABCD", "AAAA",
            "CCCC", "DDDD", "1234", "0100", "3000", "FFFF",
        ]
    );
}

#[test]
fn make_bin_without_initialisers_uses_the_reference_defaults() {
    let program = built("#make_bin#\nnop\n");
    let binf = program.binf().expect("a BIN program has a .binf");
    assert_eq!(
        binf_values(&binf),
        vec![
            "0100", "0000", "00", "00", "00", "00", "00", "00", "00", "00", "0100", "0100", "0000",
            "0000", "0000", "0100", "0000", "0100", "FFFE",
        ]
    );
}

#[test]
fn make_boot_defaults_to_0000_7c00() {
    let program = built("org 7c00h\n#make_boot#\nnop\n");
    assert_eq!(program.output, Some(Output::Boot));
    let binf = program.binf().expect("a boot program has a .binf");
    let values = binf_values(&binf);
    assert_eq!(values[0], "0000", "the load segment");
    assert_eq!(values[1], "7C00", "the load offset");
    assert_eq!(values[15], "0000", "CS");
    assert_eq!(values[16], "7C00", "IP");
}

#[test]
fn make_com_is_recorded_requires_org_100h_and_has_no_binf() {
    let program = built("org 100h\n#make_com#\nnop\n");
    assert_eq!(program.output, Some(Output::Com));
    assert_eq!(program.binf(), None);

    let error = assemble_program("#make_com#\nnop\n").unwrap_err();
    assert_eq!(
        error.to_string(),
        "COM file not built, aborted - ORG 100h not found!"
    );

    let error =
        assemble_program("org 100h\nstack segment\nstack ends\n#make_com#\nnop\n").unwrap_err();
    assert_eq!(
        error.to_string(),
        "Cannot generate a COM file. Remove the stack segment."
    );
}

#[test]
fn make_boot_requires_org_7c00h() {
    let error = assemble_program("#make_boot#\nnop\n").unwrap_err();
    assert_eq!(
        error.to_string(),
        "boot record file not built, aborted - \"org 7c00h\" not found!"
    );
}

#[test]
fn make_exe_is_recorded_and_refuses_org_100h() {
    let program = built("#make_exe#\n#ss=1000#\nnop\n");
    assert_eq!(program.output, Some(Output::Exe));
    assert_eq!(program.binf(), None);

    let error = assemble_program("org 100h\n#make_exe#\nnop\n").unwrap_err();
    assert_eq!(
        error.to_string(),
        "EXE file not built, aborted - ORG 100h found!"
    );
}

#[test]
fn mem_parses_physical_entries_and_writes_them_to_the_binf() {
    let program = built("#MEM=1000,01ABCDEF0122-0200,1233#\nnop\n");
    assert_eq!(program.memory.len(), 2);
    assert_eq!(program.memory[0].target, MemoryTarget::Physical(0x1000));
    assert_eq!(
        program.memory[0].bytes,
        vec![0x01, 0xAB, 0xCD, 0xEF, 0x01, 0x22]
    );
    assert_eq!(program.memory[1].target, MemoryTarget::Physical(0x0200));
    assert_eq!(program.memory[1].bytes, vec![0x12, 0x33]);
    let binf = program.binf().expect("a #mem= program has a .binf");
    assert!(binf.contains("MEM=1000,01ABCDEF0122-0200,1233"), "{binf}");
}

#[test]
fn mem_parses_logical_entries_and_ignores_spaces_in_the_bytes() {
    let program = built("#mem=0100:FFFE, 00 FF-0100:FF00,F4#\nnop\n");
    assert_eq!(
        program.memory[0].target,
        MemoryTarget::Logical {
            segment: 0x0100,
            offset: 0xFFFE,
        }
    );
    assert_eq!(program.memory[0].target.physical(), 0x10FFE);
    assert_eq!(program.memory[0].bytes, vec![0x00, 0xFF]);
    assert_eq!(program.memory[1].bytes, vec![0xF4]);
    let binf = program.binf().expect("a #mem= program has a .binf");
    assert!(binf.contains("MEM=0100:FFFE,00FF-0100:FF00,F4"), "{binf}");
}

#[test]
fn a_malformed_mem_directive_is_refused_at_its_line() {
    for bad in [
        "#mem=1000,0#",
        "#mem=zzzz,00#",
        "#mem=100000,00#",
        "#mem=1000#",
        "#mem=1000,#",
        "#mem=1000,+1#",
        "#mem=1000,+A#",
        "#mem=1000,0g#",
    ] {
        let error = assemble_program(&format!("{bad}\nnop\n")).unwrap_err();
        let Error::AtLine { line, error } = error else {
            panic!("expected a line error, got {error:?}");
        };
        assert_eq!(line, 1, "{bad}");
        assert!(
            matches!(*error, Error::Directive { .. }),
            "{bad}: {error:?}"
        );
    }
}

#[test]
fn an_unknown_hash_directive_is_refused_in_the_reference_words() {
    for bad in ["#bogus=1#", "#bogus#", "#make_bin=1#", "#cs#"] {
        let error = assemble_program(&format!("{bad}\nnop\n")).unwrap_err();
        let Error::AtLine { line, error } = error else {
            panic!("expected a line error, got {error:?}");
        };
        assert_eq!(line, 1, "{bad}");
        let Error::Directive { message } = *error else {
            panic!("expected a directive error, got {error:?}");
        };
        assert!(
            message.starts_with("wrong assembler directive:"),
            "{bad}: {message}"
        );
    }
}

#[test]
fn start_fasm_masm_and_word_initialisers_are_accepted() {
    let program = built("#fasm#\n#masm#\n#start=robot.exe#\n#AX=1234h#\n#bX=5678#\nnop\n");
    assert_eq!(program.output, None);
    assert_eq!(
        program.initial,
        vec![
            (Register::Al, 0x34),
            (Register::Ah, 0x12),
            (Register::Bl, 0x78),
            (Register::Bh, 0x56),
        ]
    );
    assert!(
        program.binf().is_some(),
        "initialisers still ask for a .binf"
    );
}

#[test]
fn the_first_output_type_directive_wins() {
    let program = built("#make_bin#\n#make_com#\nnop\n");
    assert_eq!(program.output, Some(Output::Bin));
}
