// belongs in: crates/debug/tests/the_shared_state_is_the_debug_crate_s.rs
// Covers: S7 (the state the two front ends share moves into
// `emo8067-debug`, moved and not duplicated) and S8 (the console is the
// reference's: its ten words and its five refusals).
//
// The state is the debug crate's own, and the front ends fill none of it:
// the model resolves its three machine-derived inputs itself. The console's
// words are the debug crate's too, and the refusals are the words the
// TUI's own console tests recorded before the parser moved.

use emo8067_core::Cpu;
use emo8067_core::regs::{Reg16, Seg};
use emo8067_debug::console::{self, Address, Command, Refusal};
use emo8067_debug::expr;
use emo8067_debug::panels::{Edit, Flag, Goto, Panels, Register, Ui};

/// The UI's state, as the two front ends hold it.
#[test]
fn the_cursors_and_the_prompts_are_the_debug_crate_s_own() {
    // The four cursors, the stack window's scroll, the segment a goto
    // named, and the edit and the goto prompts.
    let ui = Ui {
        cursor: 3,
        register_cursor: 2,
        flag_cursor: 4,
        condition_cursor: 1,
        stack_scroll: 6,
        goto_segment: Some(0x0200),
        edit: Some(Edit::Register {
            register: Register::Word(Reg16::Ax),
            text: "1234".to_string(),
        }),
        goto: Some(Goto {
            text: "0100".to_string(),
        }),
        ..Ui::default()
    };

    assert_eq!(ui.cursor, 3, "the listing's cursor is here");
    assert_eq!(ui.register_cursor, 2, "and the registers'");
    assert_eq!(ui.flag_cursor, 4, "and the flags'");
    assert_eq!(ui.condition_cursor, 1, "and the conditions'");
    assert_eq!(ui.stack_scroll, 6, "and the stack window's scroll");
    assert_eq!(ui.goto_segment, Some(0x0200), "and the goto's segment");
    assert_eq!(
        ui.edit.as_ref().map(Edit::text),
        Some("1234"),
        "and the edit"
    );
    assert_eq!(
        ui.goto.as_ref().map(|goto| goto.text.as_str()),
        Some("0100"),
        "and the goto"
    );
}

/// The model resolves its three inputs itself, and the front ends fill
/// none of them.
#[test]
fn the_model_resolves_its_three_inputs_from_the_machine() {
    let mut cpu = Cpu::new();
    cpu.regs.ip = 0x0123;
    cpu.regs.set_segment(Seg::Ds, 0x0456);
    cpu.regs.set_word(Reg16::Sp, 0x1000);

    let ui = Ui::default();

    assert_eq!(
        ui.anchored_at(&cpu),
        0x0123,
        "the listing's anchor is the machine's own instruction pointer"
    );
    assert_eq!(
        ui.memory_segment(&cpu),
        0x0456,
        "the memory window looks through the data segment"
    );
    assert_eq!(
        ui.stack_at(&cpu),
        0x1000,
        "the stack window starts at the machine's own stack pointer"
    );

    // And the scroll and the goto's segment move them.
    let ui = Ui {
        stack_scroll: 0x0010,
        goto_segment: Some(0x0200),
        ..Ui::default()
    };
    assert_eq!(ui.stack_at(&cpu), 0x1010, "the scroll moves the window");
    assert_eq!(
        ui.memory_segment(&cpu),
        0x0200,
        "and the goto's segment moves the memory window"
    );
}

/// The listing's anchor is the machine's, and the panels follow it.
///
/// The front end fills none of the model's inputs: the listing starts at
/// the machine's own instruction pointer.
#[test]
fn the_listing_follows_the_machine_s_instruction_pointer() {
    let mut cpu = Cpu::new();
    cpu.regs.set_segment(Seg::Cs, 0x0200);
    cpu.regs.ip = 0x0100;
    cpu.mem
        .load_at(0x02000, &[0xB8, 0x34, 0x12, 0xCD, 0x21, 0x90])
        .expect("the code is there");

    let panels = Panels::of(&cpu, &Ui::default());

    assert_eq!(
        panels.disassembly.first().map(|line| line.offset),
        Some(0x0100),
        "the listing starts where the machine is"
    );
    assert_eq!(
        panels.disassembly.first().map(|line| line.segment),
        Some(0x0200),
        "and in the machine's own segment"
    );
}

/// The ten words of the reference's console are the debug crate's.
///
/// The reference documents ten commands in its debug console: `c`, `i`,
/// `iw`, `o`, `ow`, `d`, `t`, `p`, `r` and `rf`.
#[test]
fn the_ten_words_of_the_console_are_the_debug_crate_s_own() {
    let cpu = Cpu::new();

    assert_eq!(console::parse("r", &cpu), Ok(Command::Registers), "`r`");
    assert_eq!(console::parse("rf", &cpu), Ok(Command::Flags), "`rf`");
    assert_eq!(console::parse("t", &cpu), Ok(Command::Step), "`t`");
    assert_eq!(console::parse("p", &cpu), Ok(Command::StepOver), "`p`");
    assert_eq!(
        console::parse("d 0100", &cpu),
        Ok(Command::Dump {
            address: Some(Address {
                segment: None,
                offset: 0x0100
            }),
            count: 128,
        }),
        "`d`"
    );
    assert_eq!(
        console::parse("i 3C8", &cpu),
        Ok(Command::ReadPort {
            port: 0x3C8,
            word: false
        }),
        "`i`"
    );
    assert_eq!(
        console::parse("iw 3C8", &cpu),
        Ok(Command::ReadPort {
            port: 0x3C8,
            word: true
        }),
        "`iw`"
    );
    assert_eq!(
        console::parse("o 3C8 01", &cpu),
        Ok(Command::WritePort {
            port: 0x3C8,
            value: 1,
            word: false
        }),
        "`o`"
    );
    assert_eq!(
        console::parse("ow 3C8 0100", &cpu),
        Ok(Command::WritePort {
            port: 0x3C8,
            value: 0x0100,
            word: true
        }),
        "`ow`"
    );
    assert_eq!(
        console::parse("c 0100 0200", &cpu),
        Ok(Command::Compare {
            first: Address {
                segment: None,
                offset: 0x0100
            },
            count: 8,
            second: Address {
                segment: None,
                offset: 0x0200
            },
        }),
        "`c`"
    );
}

/// The five refusals this test checks, and where one differs from the
/// reference.
///
/// The reference's evaluator says five things when it cannot read an
/// expression (`re/FINDINGS.md`): "stack overflow", "expression too
/// complex", "bad operator in stack!", "bad syntax" and "bad expression".
/// The project's evaluator says four of them by name and says "missing an
/// operand" where the reference says "stack overflow": this test checks
/// the project's "missing an operand" message and does not cover the
/// reference's "stack overflow" wording.
#[test]
fn the_five_refusals_are_the_reference_s_own_words() {
    assert_eq!(
        expr::Error::TooComplex.to_string(),
        "expression too complex",
        "the evaluator's own first refusal"
    );
    assert_eq!(
        expr::Error::BadOperator.to_string(),
        "bad operator in stack!",
        "the evaluator's own second refusal"
    );
    assert_eq!(
        expr::Error::BadSyntax.to_string(),
        "bad syntax",
        "the evaluator's own third refusal"
    );
    assert_eq!(
        expr::Error::MissingOperand.to_string(),
        "missing an operand",
        "the evaluator's own fourth refusal"
    );
    assert_eq!(
        expr::Error::BadExpression.to_string(),
        "bad expression",
        "the evaluator's own fifth refusal"
    );
}

/// The console's refusals are the ones the TUI's console tests recorded.
///
/// The parser moved out of the TUI's crate and into the debug crate's, and
/// the words it says did not move with it: these are the very strings the
/// TUI's own console tests pinned before the move
/// (`crates/tui/tests/console.rs`).
#[test]
fn the_console_s_refusals_are_the_words_the_tui_recorded() {
    let cpu = Cpu::new();

    let unknown = console::parse("x", &cpu).expect_err("the command is not known");
    assert_eq!(unknown, Refusal::UnknownCommand("x".to_string()));
    assert!(
        unknown
            .to_string()
            .contains("the console does not know the command: x"),
        "the refusal is the console's own: {unknown}"
    );

    let hex = console::parse("d 12ZZ", &cpu).expect_err("the address is not a number");
    assert_eq!(hex, Refusal::NotHexadecimal("12ZZ".to_string()));
    assert!(
        hex.to_string().contains("not a hexadecimal number: 12ZZ"),
        "the refusal is the console's own: {hex}"
    );

    let range = console::parse("r AX 12345", &cpu).expect_err("the value does not fit");
    assert!(
        range.to_string().contains("value out of range"),
        "the refusal is the project's own: {range}"
    );

    let effective = console::parse("d bx+5", &cpu).expect_err("the address is not implemented");
    assert!(
        effective
            .to_string()
            .contains("not implemented: effective addresses"),
        "the effective addresses are not implemented: {effective}"
    );

    let symbols = console::parse("d lion L 10", &cpu).expect_err("the symbols are not implemented");
    assert!(
        symbols.to_string().contains("not implemented: symbols"),
        "the symbols are not implemented: {symbols}"
    );
    assert!(
        symbols.to_string().contains("no symbol table"),
        "and it says why: {symbols}"
    );

    // And the flags and the registers are named in the model's own words.
    assert_eq!(
        console::parse("r ZZ", &cpu),
        Err(Refusal::UnknownRegister("ZZ".to_string())),
        "the register is the model's own"
    );
    assert_eq!(
        console::parse("rf ZZ", &cpu),
        Err(Refusal::UnknownFlag("ZZ".to_string())),
        "and so is the flag"
    );
    assert_eq!(
        console::parse("", &cpu),
        Err(Refusal::MissingArgument("a command")),
        "and an empty line is refused"
    );
    assert_eq!(
        console::parse("r AX 1 2", &cpu),
        Err(Refusal::TooManyArguments),
        "and too many arguments are refused"
    );
}

/// The console's flags are the model's own flags.
#[test]
fn the_console_s_flags_are_the_model_s_own() {
    let cpu = Cpu::new();
    assert_eq!(
        console::parse("rf CF", &cpu),
        Ok(Command::ReadFlag(Flag::Cf)),
        "the carry flag is the model's own"
    );
    assert_eq!(
        console::parse("rf CF 1", &cpu),
        Ok(Command::WriteFlag {
            flag: Flag::Cf,
            value: true
        }),
        "and so is the writing of it"
    );
}
