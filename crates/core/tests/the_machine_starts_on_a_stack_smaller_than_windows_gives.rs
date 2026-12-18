//! The machine starts on a stack smaller than Windows gives a main thread.
//!
//! Windows gives a main thread one mebibyte of stack and Linux gives it
//! eight, so a constructor that puts the machine's one-mebibyte address
//! space on the stack overflows the smaller of the two and only the
//! smaller of the two: the tree passes on the machine it was written on
//! and dies on Windows with STATUS_STACK_OVERFLOW. That is what the CI's
//! Windows job found, and no test of this repository could see it, because
//! every test of it ran on Linux, where the stack is eight times bigger.
//!
//! This probe runs the machine on a thread with a sixteenth of the stack
//! Windows gives a main thread. The machine needs a few kilobytes of it,
//! so the budget is generous to the machine and still a sixteenth of
//! Windows': any address space of a mebibyte or more that lands on the
//! stack aborts the process here, and the test says so.

use std::thread;

use emo8067_core::Cpu;
use emo8067_core::regs::{Reg16, Seg};

/// A sixteenth of the stack Windows gives a main thread.
const SIXTEENTH_OF_WINDOWS: usize = 64 * 1024;

#[test]
fn the_machine_starts_and_runs_on_a_stack_smaller_than_windows_gives() {
    let machine = thread::Builder::new()
        .stack_size(SIXTEENTH_OF_WINDOWS)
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
