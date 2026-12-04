//! The debugger starts on a Windows-sized stack.
//!
//! The debugger's machine is the core's machine, and the core's machine
//! builds a one-mebibyte address space. On the tree before the fix that
//! address space was built on the stack, and a Windows main thread has
//! exactly one mebibyte of stack, so the debugger died on Windows with
//! STATUS_STACK_OVERFLOW before it drew anything.
//!
//! The probe runs the debugger's own startup on a thread with exactly the
//! stack Windows gives a main thread: the program is assembled, loaded
//! into a machine and stepped. On the tree before the fix the process
//! aborts; on the tree after it, the program runs and halts.

use std::thread;

use emo8067_asm::program::assemble_program;
use emo8067_core::regs::Reg16;
use emo8067_debug::machine::load;

/// The stack Windows gives a main thread: one mebibyte.
const WINDOWS_MAIN_THREAD_STACK: usize = 1024 * 1024;

#[test]
fn the_debugger_loads_and_runs_a_program_on_a_windows_sized_stack() {
    let machine = thread::Builder::new()
        .stack_size(WINDOWS_MAIN_THREAD_STACK)
        .spawn(|| {
            let program =
                assemble_program("org 100h\nmov ax, 1234h\nhlt\n").expect("the program assembles");
            let mut cpu = load(&program).expect("the program loads into a machine");
            for _ in 0..8 {
                if cpu.halted {
                    break;
                }
                cpu.step().expect("the program must not fault");
            }
            assert!(cpu.halted, "the program halted");
            cpu.regs.word(Reg16::Ax)
        })
        .expect("the thread starts");

    assert_eq!(
        machine.join().expect("the thread ends"),
        0x1234,
        "the debugger ran the program"
    );
}
