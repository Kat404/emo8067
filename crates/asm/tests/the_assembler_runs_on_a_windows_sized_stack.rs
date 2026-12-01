//! The assembler runs on a Windows-sized stack.
//!
//! The assembler is on the runner's hot path: every program the runner
//! loads is assembled first. Windows gives a main thread exactly one
//! mebibyte of stack, so anything the assembler keeps on the stack has to
//! fit in that, or the runner dies on Windows before it runs anything.
//!
//! The probe assembles a program on a thread with exactly the stack
//! Windows gives a main thread.

use std::thread;

use emo8067_asm::program::assemble_program;

/// The stack Windows gives a main thread: one mebibyte.
const WINDOWS_MAIN_THREAD_STACK: usize = 1024 * 1024;

#[test]
fn the_assembler_assembles_a_program_on_a_windows_sized_stack() {
    let assembled = thread::Builder::new()
        .stack_size(WINDOWS_MAIN_THREAD_STACK)
        .spawn(|| {
            let program =
                assemble_program("org 100h\nmov ax, 1234h\nmov bx, 5678h\nadd ax, bx\nhlt\n")
                    .expect("the program assembles");
            (program.origin, program.bytes.clone())
        })
        .expect("the thread starts");

    let (origin, bytes) = assembled.join().expect("the thread ends");
    assert_eq!(origin, 0x0100, "the program starts where it says");
    assert_eq!(
        bytes.last().copied(),
        Some(0xF4),
        "the program ends in a halt"
    );
}
