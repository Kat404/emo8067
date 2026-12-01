//! The machine starts on a Windows-sized stack.
//!
//! Windows gives a main thread one mebibyte of stack and Linux gives it
//! eight, so a constructor that put the machine's one-mebibyte address
//! space on the stack overflows the smaller of the two and only the
//! smaller of the two: the tree passes on the machine it was written on
//! and dies on Windows with STATUS_STACK_OVERFLOW. That is what the CI's
//! Windows job found, and no test of this repository could see it, because
//! every test of it ran on Linux, where the stack is eight times bigger.
//!
//! The probe runs the machine on a thread with exactly the stack Windows
//! gives a main thread. On the tree before the fix the process aborts; on
//! the tree after it, the machine starts, runs its program and halts.

use std::thread;

use emo8067_core::Cpu;
use emo8067_core::regs::{Reg16, Seg};

/// The stack Windows gives a main thread: one mebibyte.
const WINDOWS_MAIN_THREAD_STACK: usize = 1024 * 1024;

#[test]
fn the_machine_starts_and_runs_on_a_windows_sized_stack() {
    let machine = thread::Builder::new()
        .stack_size(WINDOWS_MAIN_THREAD_STACK)
        .spawn(|| {
            let mut cpu = Cpu::new();
            // `mov ax, 1234h` and `hlt`, at 0100h of segment zero.
            cpu.mem.load_at(0x0100, &[0xB8, 0x34, 0x12, 0xF4]).unwrap();
            cpu.regs.set_segment(Seg::Cs, 0);
            cpu.regs.ip = 0x0100;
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
        "the machine ran the program"
    );
}
